//! Explicit fixed-support evaluation and calibrated complete-call timing.
#![allow(clippy::large_enum_variant, clippy::result_large_err)] // CLI error values preserve typed trajectory evidence without hot-path allocation.
use native_ground_radau_proof::{ForwardStage, PreparedForcing, PreparedGeometry, StageCoordinate};
use native_ground_radau_support::*;
use serde::Serialize;
use serde_json::Value;
use std::{hint::black_box, io::Write, path::Path, time::Instant};
#[derive(Debug, Serialize)]
enum Error {
    Input(String),
    Io(String),
    Numerical(SupportError),
    NumericalTrajectory(TrajectoryError),
    Clock(String),
}
fn emit<T: Serialize>(value: &T) -> Result<(), Error> {
    let mut bytes = serde_json::to_vec(value).map_err(|e| Error::Input(e.to_string()))?;
    bytes.push(b'\n');
    std::io::stdout()
        .lock()
        .write_all(&bytes)
        .map_err(|e| Error::Io(e.to_string()))
}
fn parse<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, Error> {
    serde_json::from_value(v).map_err(|e| Error::Input(e.to_string()))
}
fn required<'a>(v: &'a Value, key: &str) -> Result<&'a Value, Error> {
    v.get(key)
        .ok_or_else(|| Error::Input(format!("missing {key}")))
}
fn physical_packet(v: &Value) -> Result<(GeometryInput, ForcingInput, StageCoordinate), Error> {
    let geometry = parse(required(v, "geometry")?.clone())?;
    let boundary = required(v, "boundary")?;
    if !required(boundary, "terminal_packet")?.is_null() {
        return Err(Error::Input(
            "terminal_packet is unsupported by this isolated primitive".into(),
        ));
    }
    let mut forcing = required(v, "forcing")?.clone();
    let object = forcing
        .as_object_mut()
        .ok_or_else(|| Error::Input("forcing must be an object".into()))?;
    for name in [
        "area_id",
        "pressure_pa",
        "wind_m_s",
        "reference_height_m",
        "displacement_m",
        "momentum_roughness_m",
        "ground_roughness_m",
        "pai",
        "vis_albedo",
        "nir_albedo",
        "emissivity",
        "rain_kg_m2_s",
        "ground_snow_kg_m2",
        "neutral",
    ] {
        object.insert(name.into(), required(boundary, name)?.clone());
    }
    object.insert(
        "provider_id".into(),
        required(boundary, "provider")?.clone(),
    );
    if let Some(value) = boundary.get("canopy_provider_id") {
        object.insert("canopy_provider_id".into(), value.clone());
    }
    Ok((
        geometry,
        parse(forcing)?,
        StageCoordinate {
            values: parse(required(v, "z")?.clone())?,
        },
    ))
}
fn cpu() -> Result<u64, Error> {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat")
        .map_err(|e| Error::Clock(e.to_string()))?;
    let Some(value) = text.split_whitespace().next() else {
        return Err(Error::Clock("empty schedstat".into()));
    };
    value.parse().map_err(|e| Error::Clock(format!("{e}")))
}
// Deterministic output check after both clocks stop. This is FNV-1a64,
// not a cryptographic custody hash (the freeze uses SHA256).
fn output_digest(bytes: &[u8]) -> String {
    let value = bytes.iter().fold(0xcbf29ce484222325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    });
    format!("{value:016x}")
}
fn add_work(total: &mut TrajectoryWork, add: &TrajectoryWork) -> Result<(), Error> {
    total.elementary_solves = total
        .elementary_solves
        .checked_add(add.elementary_solves)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.stage_evaluations = total
        .stage_evaluations
        .checked_add(add.stage_evaluations)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.residual_assemblies = total
        .residual_assemblies
        .checked_add(add.residual_assemblies)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.matrix_builds = total
        .matrix_builds
        .checked_add(add.matrix_builds)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.matrix_reuses = total
        .matrix_reuses
        .checked_add(add.matrix_reuses)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.linear_solves = total
        .linear_solves
        .checked_add(add.linear_solves)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.damping_trials = total
        .damping_trials
        .checked_add(add.damping_trials)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.correction_attempts = total
        .correction_attempts
        .checked_add(add.correction_attempts)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.predictor_domain_backoffs = total
        .predictor_domain_backoffs
        .checked_add(add.predictor_domain_backoffs)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.inherited_factor_uses = total
        .inherited_factor_uses
        .checked_add(add.inherited_factor_uses)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.matrix_refreshes = total
        .matrix_refreshes
        .checked_add(add.matrix_refreshes)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.accepted_branch_changes = total
        .accepted_branch_changes
        .checked_add(add.accepted_branch_changes)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.root_isolations = total
        .root_isolations
        .checked_add(add.root_isolations)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.root_brackets = total
        .root_brackets
        .checked_add(add.root_brackets)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.root_bisections = total
        .root_bisections
        .checked_add(add.root_bisections)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.scalar_probes = total
        .scalar_probes
        .checked_add(add.scalar_probes)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.inverse_calls = total
        .inverse_calls
        .checked_add(add.inverse_calls)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.inverse_iterations = total
        .inverse_iterations
        .checked_add(add.inverse_iterations)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.threshold_bisections = total
        .threshold_bisections
        .checked_add(add.threshold_bisections)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.accepted_macro_supports = total
        .accepted_macro_supports
        .checked_add(add.accepted_macro_supports)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.rejected_macro_supports = total
        .rejected_macro_supports
        .checked_add(add.rejected_macro_supports)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.event_brackets = total
        .event_brackets
        .checked_add(add.event_brackets)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.event_bisections = total
        .event_bisections
        .checked_add(add.event_bisections)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.event_replays = total
        .event_replays
        .checked_add(add.event_replays)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.completed_days = total
        .completed_days
        .checked_add(add.completed_days)
        .ok_or_else(|| Error::Input("work counter overflow".into()))?;
    total.committed_s += add.committed_s;
    if !total.committed_s.is_finite() {
        return Err(Error::Input("committed time overflow".into()));
    }
    Ok(())
}
fn checksum(output: &SupportOutput) -> f64 {
    let mut sum = 0.;
    let mut weight = 0.;
    let mut add = |x: f64| {
        weight += 1.;
        sum += x.abs() * (1. + weight / 1024.);
    };
    for byte in output.case_id.bytes() {
        add(f64::from(byte));
    }
    for x in output
        .initial_y
        .into_iter()
        .chain(output.stage_z.into_iter().flatten())
        .chain(output.endpoint_y)
        .chain(output.endpoint_z)
        .chain(output.residual.into_iter().flatten())
        .chain(output.raw_defect_y)
        .chain(output.filtered_estimate_y)
        .chain(output.endpoint_closure)
        .chain(output.dense_residual_bound)
        .chain(
            output
                .dense_construction_enclosure
                .into_iter()
                .flatten()
                .flatten(),
        )
    {
        add(x)
    }
    for x in output
        .receipt_integrals
        .iter()
        .chain(&output.raw_defect_receipts)
        .chain(&output.filtered_estimate_receipts)
    {
        add(*x)
    }
    for name in output.receipt_names {
        for byte in name.bytes() {
            add(f64::from(byte));
        }
    }
    for s in &output.stage_outputs {
        for x in
            s.y.into_iter()
                .chain(s.f_y)
                .chain(s.jacobian_by_z.into_iter().flatten())
                .chain(s.dy_dz.into_iter().flatten())
        {
            add(x)
        }
        for x in s
            .receipts
            .iter()
            .chain(s.passive_derivatives.iter().flatten())
        {
            add(*x)
        }
        let l = s.projected.litter;
        for x in [
            l.liquid_kg_m2,
            l.ice_kg_m2,
            l.enthalpy_j_m2,
            l.temperature_k,
        ] {
            add(x)
        }
        for soil in s.projected.soil {
            for x in [
                soil.liquid_kg_m2,
                soil.ice_kg_m2,
                soil.enthalpy_j_m2,
                soil.temperature_k,
            ] {
                add(x)
            }
        }
        for name in s.receipt_names.iter().chain(s.passive_derivative_names) {
            for byte in name.bytes() {
                add(f64::from(byte));
            }
        }
        for mode in s.vapor_modes {
            add(f64::from(mode));
        }
        add(s.branches.litter as u8 as f64);
        for tag in s
            .branches
            .soil
            .into_iter()
            .chain(s.branches.vapor)
            .chain(s.branches.conductivity)
        {
            add(tag as u8 as f64)
        }
    }
    for a in [output.gross_melt_kg_m2, output.gross_freeze_kg_m2] {
        if let Some(values) = a {
            add(1.);
            for x in values {
                add(x)
            }
        } else {
            add(0.)
        }
    }
    add(output.algebraic_status as u8 as f64);
    add(output.physical_admission as u8 as f64);
    add(u8::from(output.estimator_available) as f64);
    for reason in &output.physical_admission_reasons {
        add(*reason as u8 as f64)
    }
    for mode in output.vapor_modes.into_iter().flatten().flatten() {
        add(mode as u8 as f64)
    }
    let i = output.converted_indicators;
    for x in i
        .soil_temperature_k
        .into_iter()
        .chain(i.soil_phase_kg_m2)
        .chain([i.litter_temperature_k, i.litter_phase_kg_m2])
    {
        add(x)
    }
    let w = output.work;
    for x in [
        w.stage_evaluations as f64,
        w.residual_assemblies as f64,
        w.nonlinear_factor_solves as f64,
        w.damping_candidates as f64,
        w.filter_factorizations as f64,
        w.filter_solves as f64,
        w.filter_solve_upper_bound as f64,
        w.exceptional_soil_inversions as f64,
        w.soil_inverse_iterations as f64,
        w.vapor_mode_evaluations as f64,
    ] {
        add(x)
    }
    sum
}
#[derive(Serialize)]
struct Timing {
    iterations: u64,
    cpu_ns: u64,
    wall_ns: u128,
    checksum: f64,
    algebraic_status: AlgebraicStatus,
    physical_admission: PhysicalAdmission,
    work: WorkLedger,
    profile_phase_nanoseconds: [u64; 6],
}
fn run() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 || args[2] != "--input" {
        return Err(Error::Input(
            "physical-eval --input FILE | support-eval --input FILE | trajectory-eval --input FILE | trajectory-bench --input FILE --iterations N | bench-support --input FILE --iterations N".into(),
        ));
    }
    let bytes = std::fs::read(Path::new(&args[3])).map_err(|e| Error::Io(e.to_string()))?;
    match args[1].as_str() {
        "physical-eval" if args.len() == 4 => {
            let raw: Value =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            let (geometry, forcing, z) = physical_packet(&raw)?;
            emit(
                &ForwardStage::evaluate(
                    &PreparedGeometry::new(geometry)
                        .map_err(|error| Error::Numerical(SupportError::Primitive { error }))?,
                    &PreparedForcing::new(forcing)
                        .map_err(|error| Error::Numerical(SupportError::Primitive { error }))?,
                    z,
                )
                .map_err(|error| Error::Numerical(SupportError::Primitive { error }))?,
            )
        }
        "support-eval" if args.len() == 4 => {
            let input: SupportInput =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            emit(&solve_support(&input).map_err(Error::Numerical)?)
        }
        "trajectory-eval" if args.len() == 4 => {
            let input: TrajectoryInput =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            emit(&evaluate_trajectory(&input).map_err(Error::NumericalTrajectory)?)
        }
        "trajectory-bench" if args.len() == 6 && args[4] == "--iterations" => {
            let input: TrajectoryInput =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            let n: u64 = args[5]
                .parse()
                .map_err(|_| Error::Input("iterations integer".into()))?;
            if n == 0 || n > 1 << 26 {
                return Err(Error::Input("iterations outside 1..2^26".into()));
            }
            let start_cpu = cpu()?;
            let start = Instant::now();
            let mut last = None;
            let mut work = TrajectoryWork::default();
            let mut failure = None;
            for _ in 0..n {
                match evaluate_trajectory(black_box(&input)) {
                    Ok(output) => {
                        black_box(&output);
                        add_work(&mut work, &output.work)?;
                        last = Some(output);
                    }
                    Err(error) => {
                        match &error {
                            TrajectoryError::NumericalFailure { attempted_work, .. }
                            | TrajectoryError::WorkLimit { attempted_work, .. }
                            | TrajectoryError::RejectedAtMinimum { attempted_work, .. } => {
                                add_work(&mut work, attempted_work)?
                            }
                            TrajectoryError::InvalidInput { .. } => {}
                        }
                        failure = Some(error);
                        break;
                    }
                }
            }
            let wall_ns = start.elapsed().as_nanos();
            let cpu_ns = cpu()?
                .checked_sub(start_cpu)
                .ok_or_else(|| Error::Clock("CPU clock reversed".into()))?;
            let digest = last
                .as_ref()
                .map(|out| serde_json::to_vec(out).map(|bytes| output_digest(&bytes)))
                .transpose()
                .map_err(|e| Error::Input(e.to_string()))?;
            let success = failure.is_none();
            emit(
                &serde_json::json!({"case_id":input.case_id,"iterations":n,"cpu_ns":cpu_ns,"wall_ns":wall_ns,
                "completed_days":if success {work.completed_days}else{0},"status":if success {"SUCCESS"}else{"TYPED_FAILURE"},
                "failure":failure,"work":work,"output_digest":digest,"output_digest_algorithm":"FNV-1a64 of complete last output JSON after both clocks"}),
            )
        }

        "bench-core" | "bench-checksum" if args.len() == 6 && args[4] == "--iterations" => {
            let input: SupportInput =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            let n: u64 = args[5]
                .parse()
                .map_err(|_| Error::Input("iterations integer".into()))?;
            if n == 0 || n > 1 << 26 {
                return Err(Error::Input("iterations outside 1..2^26".into()));
            }
            let initial = solve_support(&input).map_err(Error::Numerical)?;
            let start_cpu = cpu()?;
            let start = Instant::now();
            let mut total = 0.;
            let mut last = None;
            for _ in 0..n {
                if args[1] == "bench-core" {
                    let out = solve_support(black_box(&input)).map_err(Error::Numerical)?;
                    // Opaque observation of the entire output forces complete
                    // materialization, including guards, receipts and diagnostics.
                    black_box(&out);
                    total += black_box(out.endpoint_y[0]);
                    last = Some(out);
                } else {
                    total += black_box(checksum(black_box(&initial)));
                }
            }
            let wall_ns = start.elapsed().as_nanos();
            let cpu_ns = cpu()?
                .checked_sub(start_cpu)
                .ok_or_else(|| Error::Clock("CPU clock reversed".into()))?;
            if !total.is_finite() {
                return Err(Error::Clock("nonfinite consumption".into()));
            }
            let out = last.as_ref().unwrap_or(&initial);
            emit(
                &serde_json::json!({"scope":if args[1]=="bench-core"{"full solve and materialization; no synthetic checksum"}else{"synthetic checksum only; no solve"},
                "iterations":n,"cpu_ns":cpu_ns,"wall_ns":wall_ns,"checksum":total,
                "algebraic_status":out.algebraic_status,"physical_admission":out.physical_admission,"work":out.work}),
            )
        }
        "bench-support" if args.len() == 6 && args[4] == "--iterations" => {
            let input: SupportInput =
                serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))?;
            let n: u64 = args[5]
                .parse()
                .map_err(|_| Error::Input("iterations integer".into()))?;
            if n == 0 || n > 1 << 26 {
                return Err(Error::Input("iterations outside 1..2^26".into()));
            }
            let start_cpu = cpu()?;
            let start = Instant::now();
            let mut total = 0.;
            let mut last = None;
            for _ in 0..n {
                let out = solve_support(black_box(&input)).map_err(Error::Numerical)?;
                total += black_box(checksum(&out));
                last = Some(out);
            }
            let wall_ns = start.elapsed().as_nanos();
            let end_cpu = cpu()?;
            let cpu_ns = end_cpu
                .checked_sub(start_cpu)
                .ok_or_else(|| Error::Clock("CPU clock reversed".into()))?;
            if !total.is_finite() {
                return Err(Error::Clock("nonfinite complete checksum".into()));
            }
            let out = last.ok_or_else(|| Error::Input("empty timing batch".into()))?;
            emit(&Timing {
                iterations: n,
                cpu_ns,
                wall_ns,
                checksum: total,
                algebraic_status: out.algebraic_status,
                physical_admission: out.physical_admission,
                work: out.work,
                profile_phase_nanoseconds: phase_nanoseconds(),
            })
        }
        _ => Err(Error::Input("invalid command/arguments".into())),
    }
}
fn main() {
    if let Err(error) = run() {
        let _ = emit(&serde_json::json!({"error":error}));
        std::process::exit(1);
    }
}
