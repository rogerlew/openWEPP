//! One existing fixture on an ordinary Rust thread, without stack enlargement.
use std::process::ExitCode;

use openwepp_hillslope_orchestrator::snow_stage3_v11_attachment::DirectSnowStage3V11InterruptionPostureV2;
use openwepp_hillslope_orchestrator::snow_stage3_v11_native_fixture::{
    NativeInitialTerminalFixtureCaseV1, restart_authority_native_initial_terminal_fixture_v1,
};
use openwepp_land_surface_energy::snow_accuracy_policy::Policy;

fn selected_case() -> ExitCode {
    eprintln!("CASE_START WarmReceiver cases=1 normal_default_thread_stack=true");
    if let Err(error) = Policy::B01.install() {
        eprintln!("FIRST_FAILURE policy_install {error:?}");
        return ExitCode::FAILURE;
    }
    let fixture = restart_authority_native_initial_terminal_fixture_v1(
        NativeInitialTerminalFixtureCaseV1::WarmReceiver,
    );
    eprintln!(
        "INPUT_READY day={} supports={}",
        fixture.prepared.day_index(),
        fixture.prepared.supports().len()
    );
    let mut attachment = fixture.attachment;
    match attachment.stage_prepared_day_until_posture_v2(
        &fixture.prepared,
        DirectSnowStage3V11InterruptionPostureV2::AfterTerminalReceiver,
    ) {
        Err(error) => {
            eprintln!("FIRST_FAILURE before_after_terminal_receiver {error:?}");
            ExitCode::FAILURE
        }
        Ok(true) => {
            eprintln!(
                "FIRST_FAILURE required_terminal_receiver_posture_not_observed day_staged=true"
            );
            ExitCode::FAILURE
        }
        Ok(false) => {
            eprintln!("AFTER_TERMINAL_RECEIVER reached=true");
            // Do not claim the intervening ordinary-route predicates from a
            // pause alone. Further evidence is required before continuation.
            eprintln!("FIRST_UNRESOLVED ordinary_covered_pair_and_inactive_litter_evidence");
            ExitCode::from(2)
        }
    }
}

fn main() -> ExitCode {
    if std::env::var_os("RUST_MIN_STACK").is_some() {
        eprintln!("REFUSED RUST_MIN_STACK must be unset");
        return ExitCode::FAILURE;
    }
    let compiled = env!("OPENWEPP_B01_SOURCE_SHA256");
    if std::env::var("OPENWEPP_B01_SOURCE_SHA256").as_deref() != Ok(compiled) {
        eprintln!("REFUSED compiled/invoked source identity mismatch");
        return ExitCode::FAILURE;
    }
    eprintln!("SOURCE {compiled}");
    // The standard thread default matches an ordinary test thread. No builder
    // stack_size override or RUST_MIN_STACK is used.
    match std::thread::spawn(selected_case).join() {
        Ok(code) => code,
        Err(_) => {
            eprintln!("FIRST_FAILURE selected_case_panicked");
            ExitCode::FAILURE
        }
    }
}
