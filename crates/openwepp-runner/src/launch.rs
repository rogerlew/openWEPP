use std::process::Command;

use crate::api::RunnerLaunchRequest;
use crate::errors::RunnerError;

#[must_use]
pub fn build_hillslope_argv(request: &RunnerLaunchRequest) -> Vec<String> {
    let mut argv = vec![
        "--run-dir".to_string(),
        request.run_dir.display().to_string(),
        "--run-file".to_string(),
        request.run_file.display().to_string(),
        "--output-dir".to_string(),
        request.output_dir.display().to_string(),
        "--policy".to_string(),
        request.sidecar_policy.as_str().to_string(),
    ];

    if request.legacy_sidecar_discovery {
        argv.push("--legacy-sidecar-discovery".to_string());
    }

    if let Some(path) = &request.manifest_path {
        argv.push("--manifest-path".to_string());
        argv.push(path.display().to_string());
    }

    if request.supplied_native_restart.stop_after_commit {
        argv.push("--supplied-native-stop-after-commit".to_string());
    }

    if let Some(resume) = &request.supplied_native_restart.resume {
        argv.push("--supplied-native-resume".to_string());
        argv.push(resume.checkpoint_path.display().to_string());
        argv.push("--supplied-native-checkpoint-sha256".to_string());
        argv.push(resume.checkpoint_sha256.clone());
    }

    argv
}

pub fn launch_hillslope(request: &RunnerLaunchRequest) -> Result<(), RunnerError> {
    if !request.hillslope_binary.is_file() {
        return Err(RunnerError::HillslopeBinaryMissing {
            path: request.hillslope_binary.clone(),
        });
    }

    let argv = build_hillslope_argv(request);
    let status = Command::new(&request.hillslope_binary)
        .args(&argv)
        .status()
        .map_err(|source| RunnerError::LaunchFailure { source })?;

    if !status.success() {
        return Err(RunnerError::NonZeroExit { status });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{SuppliedNativeRestart, SuppliedNativeResume};
    use crate::policy::SidecarPolicy;
    use std::path::PathBuf;

    #[test]
    fn launch_argv_contains_required_explicit_args() {
        let request = RunnerLaunchRequest {
            hillslope_binary: PathBuf::from("/tmp/openwepp-cli-hill"),
            run_dir: PathBuf::from("/tmp/run"),
            run_file: PathBuf::from("case.run"),
            output_dir: PathBuf::from("/tmp/out"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: true,
            manifest_path: Some(PathBuf::from("/tmp/out/manifest.json")),
            supplied_native_restart: SuppliedNativeRestart {
                stop_after_commit: true,
                resume: Some(SuppliedNativeResume {
                    checkpoint_path: PathBuf::from("/tmp/out/day-1.restart.json"),
                    checkpoint_sha256: "a".repeat(64),
                }),
            },
        };

        let argv = build_hillslope_argv(&request);
        assert_eq!(
            argv,
            vec![
                "--run-dir",
                "/tmp/run",
                "--run-file",
                "case.run",
                "--output-dir",
                "/tmp/out",
                "--policy",
                "compat",
                "--legacy-sidecar-discovery",
                "--manifest-path",
                "/tmp/out/manifest.json",
                "--supplied-native-stop-after-commit",
                "--supplied-native-resume",
                "/tmp/out/day-1.restart.json",
                "--supplied-native-checkpoint-sha256",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ]
        );
    }

    #[test]
    fn launch_argv_forwards_independent_stop_and_resume_controls() {
        let base_request = |supplied_native_restart| RunnerLaunchRequest {
            hillslope_binary: PathBuf::from("/tmp/openwepp-cli-hill"),
            run_dir: PathBuf::from("/tmp/run"),
            run_file: PathBuf::from("case.run"),
            output_dir: PathBuf::from("/tmp/out"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
            supplied_native_restart,
        };

        let stop = build_hillslope_argv(&base_request(SuppliedNativeRestart {
            stop_after_commit: true,
            resume: None,
        }));
        assert_eq!(&stop[8..], ["--supplied-native-stop-after-commit"]);

        let resume = build_hillslope_argv(&base_request(SuppliedNativeRestart {
            stop_after_commit: false,
            resume: Some(SuppliedNativeResume {
                checkpoint_path: PathBuf::from("/tmp/out/day-1.restart.json"),
                checkpoint_sha256: "not-a-canonical-digest".to_string(),
            }),
        }));
        assert_eq!(
            &resume[8..],
            [
                "--supplied-native-resume",
                "/tmp/out/day-1.restart.json",
                "--supplied-native-checkpoint-sha256",
                "not-a-canonical-digest",
            ]
        );
    }
}
