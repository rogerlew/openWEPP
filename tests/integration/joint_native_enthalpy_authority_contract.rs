use std::{fs, process::Command};

const WP: &str = "docs/work-packages/20261208-joint-ownership-authority-refreeze-feasibility-001";

fn read(path: &str) -> String {
    fs::read_to_string(path).expect(path)
}

#[test]
fn reviewer_owned_independent_reconstruction_runs_unchanged() {
    for stem in [
        "independent_authority_reconstruction",
        "independent_receiver_reconstruction",
    ] {
        let script = format!("{WP}/artifacts/{stem}.py");
        let result = format!("{WP}/artifacts/{stem}.results.json");
        assert!(read(&script).contains("Reviewer") || read(&script).contains("reviewer"));
        let output = Command::new(".venv/bin/python")
            .arg(&script)
            .output()
            .expect("venv reviewer reconstruction");
        assert!(
            output.status.success(),
            "{stem}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout).expect("reviewer JSON stdout"),
            read(&result),
            "{stem} no longer reproduces its retained reviewer JSON"
        );
    }
}

#[test]
fn native_contract_bindings_units_and_scoping_are_explicit() {
    let cases = [
        (
            "SC-VEGETATION-001",
            "INV-VEGETATION-073",
            "VEGETATION-NATIVE-V6",
        ),
        (
            "SC-LANDSURFACEENERGY-001",
            "INV-LANDSURFACEENERGY-044",
            "LSE-NATIVE-ENTHALPY-V3",
        ),
        (
            "SC-SNOWENERGY-001",
            "INV-SNOWENERGY-035",
            "SNOWENERGY-NATIVE-V14",
        ),
        (
            "SC-SNOWFREEZE-001",
            "INV-SNOWFREEZE-102",
            "SNOWFREEZE-NATIVE-V139",
        ),
        ("SC-RESIDUE-001", "INV-RESIDUE-025", "RESIDUE-NATIVE-V27"),
        ("SC-EVAP-001", "INV-EVAP-030", "EVAP-NATIVE-V41"),
        ("SC-WATBAL-001", "INV-WATBAL-108", "WATBAL-NATIVE-V189"),
        ("SC-SED-001", "INV-SED-018", "SED-NATIVE-V64"),
        ("SC-SOIL-001", "INV-SOIL-031", "SOIL-E-031"),
        ("SC-CLIMATE-001", "INV-CLIMATE-019", "CLIMATE-NATIVE-V24"),
    ];
    for (id, inv, marker) in cases {
        let p = format!("docs/specifications/science-contracts/contracts/{id}.md");
        let c = read(&p);
        assert!(c.contains(inv), "{p} missing {inv}");
        assert!(c.contains(marker), "{p} missing {marker}");
        assert!(
            c.contains("Native") || c.contains("native"),
            "{p} lacks scoped native authority"
        );
    }
    let lse = read("docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md");
    for unit in ["kg m^-2", "J m^-2", "caloric_model_id", "G_l_to_soil"] {
        assert!(lse.contains(unit));
    }
    let climate = read("docs/specifications/science-contracts/contracts/SC-CLIMATE-001.md");
    for law in [
        "m_r=q_r h",
        "H_r=m_r",
        "no second phase partition",
        "never\ninferred from air temperature",
    ] {
        assert!(climate.contains(law));
    }
}

#[test]
fn native_draft_rejects_unselected_zero_snow_creation_regime() {
    let energy = read("docs/specifications/science-contracts/contracts/SC-SNOWENERGY-001.md");
    let freeze = read("docs/specifications/science-contracts/contracts/SC-SNOWFREEZE-001.md");
    let vegetation = read("docs/specifications/science-contracts/contracts/SC-VEGETATION-001.md");
    let lse = read("docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md");

    for (owner, contract) in [("SNOWENERGY", &energy), ("SNOWFREEZE", &freeze)] {
        assert!(
            contract.contains("`Mice_active>0`"),
            "{owner} lacks positive-ice division guard"
        );
        let prose = contract.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            prose
                .to_ascii_lowercase()
                .contains("positive active cold content is invalid"),
            "{owner} lacks zero-ice cold-content guard"
        );
    }

    for required in [
        "INV-SNOWENERGY-038",
        "T_source>=250.06595441595442 K",
        "`M=0,H<0` is invalid",
        "Genuine discrete packet creation does not authorize lumping\ncontinuous snowfall",
        "GAP-SNOWENERGY-011",
        "AUTHORITY_HOLD",
        "INV-SNOWFREEZE-103",
        "source-first chronology",
        "OBL-VEGETATION-P-014",
        "U=I_0[-expm1(-k_I h)]",
        "`min(I_0,k_I I_0 h)` is not an admissible silent clip",
        "GAP-LANDSURFACEENERGY-007",
    ] {
        assert!(
            energy.contains(required)
                || freeze.contains(required)
                || vegetation.contains(required)
                || lse.contains(required),
            "native draft missing rejection guard {required}"
        );
    }
}
