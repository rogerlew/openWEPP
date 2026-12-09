//! Isolated diagnostics and calibrated primitive timing; no trajectory engine.
use native_ground_radau_proof::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{hint::black_box, io::Write, path::Path, time::Instant};

#[derive(Debug, Serialize)]
enum Error {
    Input(String),
    Io(String),
    Numerical(RadauProofError),
    Clock(String),
}
impl From<RadauProofError> for Error {
    fn from(e: RadauProofError) -> Self {
        Self::Numerical(e)
    }
}
fn input(message: &str) -> Error {
    Error::Input(message.into())
}
fn read(path: &Path) -> Result<Value, Error> {
    let bytes = std::fs::read(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    serde_json::from_slice(&bytes).map_err(|e| Error::Input(e.to_string()))
}
fn parse<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, Error> {
    serde_json::from_value(v).map_err(|e| Error::Input(e.to_string()))
}
fn required<'a>(v: &'a Value, key: &str) -> Result<&'a Value, Error> {
    v.get(key)
        .ok_or_else(|| Error::Input(format!("missing {key}")))
}
fn emit<T: Serialize>(value: &T) -> Result<(), Error> {
    let mut bytes = serde_json::to_vec(value).map_err(|e| Error::Input(e.to_string()))?;
    bytes.push(b'\n');
    std::io::stdout()
        .lock()
        .write_all(&bytes)
        .map_err(|e| Error::Io(e.to_string()))
}
fn packet(v: &Value) -> Result<(GeometryInput, ForcingInput, StageCoordinate), Error> {
    let geometry = parse(required(v, "geometry")?.clone())?;
    let boundary = required(v, "boundary")?;
    if !required(boundary, "terminal_packet")?.is_null() {
        return Err(input(
            "terminal_packet is unsupported by this isolated primitive",
        ));
    }
    let mut forcing = required(v, "forcing")?.clone();
    let object = forcing
        .as_object_mut()
        .ok_or_else(|| input("forcing must be an object"))?;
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

#[derive(Deserialize)]
struct Protocol {
    repetitions: usize,
    minimum_batch_cpu_ns: u64,
    calibration_target_cpu_ns: u64,
    calibration_initial_iterations: u64,
    calibration_max_iterations: u64,
    sample_support_s: f64,
    operations: Vec<String>,
}
struct Case {
    g: GeometryInput,
    f: ForcingInput,
    z: StageCoordinate,
    pg: PreparedGeometry,
    pf: PreparedForcing,
    stage: StageOutput,
    residual: ResidualOutput,
}
fn prepare_cases(data: &Value, regime: &str, h: f64) -> Result<Vec<Case>, Error> {
    let samples = required(data, "samples")?
        .as_array()
        .ok_or_else(|| input("samples must be an array"))?;
    let mut cases = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for sample in samples {
        if required(sample, "regime")?.as_str() != Some(regime) {
            continue;
        }
        if !ids.insert(
            required(sample, "case_id")?
                .as_str()
                .ok_or_else(|| input("case_id"))?,
        ) {
            return Err(input("duplicate timing case"));
        }
        if required(sample, "role")?.as_str() != Some("smooth_timing_pool") {
            return Err(input("non-timing sample"));
        }
        let full = json!({"geometry":required(data,"geometry")?,"boundary":required(data,"boundary")?,"forcing":required(sample,"forcing")?,"z":required(sample,"z")?});
        let (g, f, z) = packet(&full)?;
        let pg = PreparedGeometry::new(g.clone())?;
        let pf = PreparedForcing::new(f.clone())?;
        let stage = ForwardStage::evaluate(&pg, &pf, z)?;
        let residual = RadauResidual::evaluate(stage.y, h, &stage, &stage)?;
        cases.push(Case {
            g,
            f,
            z,
            pg,
            pf,
            stage,
            residual,
        });
    }
    if cases.len() != 16 {
        return Err(input("exactly sixteen inputs per timing regime required"));
    }
    Ok(cases)
}
fn physical_filter(stage: &StageOutput, h: f64) -> Result<FilterOutput, Error> {
    let mut jac = stage.jacobian_by_z;
    let mut k = stage.passive_derivatives.clone();
    for c in 0..5 {
        let capacity = stage.dy_dz[c][c];
        if !capacity.is_finite() || capacity <= 0. {
            return Err(input("nonpositive caloric derivative"));
        }
        for row in &mut jac {
            row[c] /= capacity;
        }
        for row in &mut k {
            row[c] /= capacity;
        }
    }
    let da = vec![0.01; k.len()];
    Ok(AugmentedDoubleFilter::apply(
        h,
        jac,
        &k,
        [1e-6, 0.1, 0.1, 0.1, 0.1],
        &da,
    )?)
}
fn stage_checksum(s: &StageOutput) -> f64 {
    let litter = &s.projected.litter;
    let mut sum =
        s.y.iter()
            .chain(&s.f_y)
            .chain(s.dy_dz.iter().flatten())
            .chain(s.jacobian_by_z.iter().flatten())
            .chain(&s.receipts)
            .chain(s.passive_derivatives.iter().flatten())
            .sum::<f64>();
    sum += litter.liquid_kg_m2 + litter.ice_kg_m2 + litter.enthalpy_j_m2 + litter.temperature_k;
    for x in &s.projected.soil {
        sum += x.liquid_kg_m2 + x.ice_kg_m2 + x.enthalpy_j_m2 + x.temperature_k;
    }
    sum += f64::from(s.branches.litter as u8);
    for tag in s
        .branches
        .soil
        .iter()
        .chain(&s.branches.vapor)
        .chain(&s.branches.conductivity)
    {
        sum += f64::from(*tag as u8);
    }
    sum + s
        .receipt_names
        .iter()
        .chain(s.passive_derivative_names)
        .map(|name| name.bytes().map(f64::from).sum::<f64>())
        .sum::<f64>()
}
fn cpu() -> Result<u64, Error> {
    let text =
        std::fs::read_to_string("/proc/self/schedstat").map_err(|e| Error::Clock(e.to_string()))?;
    text.split_whitespace()
        .next()
        .ok_or_else(|| Error::Clock("empty schedstat".into()))?
        .parse()
        .map_err(|e: std::num::ParseIntError| Error::Clock(e.to_string()))
}
#[derive(Serialize)]
struct Row<'a> {
    schema_version: u8,
    regime: &'a str,
    operation: &'a str,
    kind: &'a str,
    repetition: i64,
    iterations: u64,
    cpu_ns: u64,
    wall_ns: u64,
    pool_counts: [u64; 16],
    checksum: f64,
}
fn batch<'a>(
    cases: &[Case],
    op: &'a str,
    regime: &'a str,
    kind: &'a str,
    repetition: i64,
    n: u64,
    h: f64,
) -> Result<Row<'a>, Error> {
    let mut counts = [0; 16];
    let mut checksum = 0.;
    let before = cpu()?;
    let wall = Instant::now();
    for i in 0..n {
        let index = (i % 16) as usize;
        counts[index] += 1;
        let case = black_box(&cases[index]);
        match op {
            "empty" => checksum += black_box(case.z.values[0]),
            "prepare" => {
                let result = (
                    PreparedGeometry::new(black_box(case.g.clone()))?,
                    PreparedForcing::new(black_box(case.f.clone()))?,
                );
                checksum +=
                    black_box(result.0.diagnostic_checksum() + result.1.diagnostic_checksum());
            }
            "stage" => {
                let result = ForwardStage::evaluate(
                    black_box(&case.pg),
                    black_box(&case.pf),
                    black_box(case.z),
                )?;
                checksum += black_box(stage_checksum(black_box(&result)));
            }
            "residual" => {
                let result = RadauResidual::evaluate(
                    black_box(case.stage.y),
                    h,
                    black_box(&case.stage),
                    black_box(&case.stage),
                )?;
                checksum += black_box(
                    result
                        .value
                        .iter()
                        .chain(result.jacobian.iter().flatten())
                        .sum::<f64>(),
                );
            }
            "block_factor_solve" => {
                let result = BlockBandedRadau10::factor_solve(
                    black_box(case.residual.jacobian),
                    black_box(case.residual.value),
                )?;
                checksum += black_box(result.x.iter().sum::<f64>());
            }
            "filter" => {
                let result = physical_filter(black_box(&case.stage), h)?;
                checksum += black_box(
                    result
                        .filtered_y
                        .iter()
                        .chain(&result.filtered_receipts)
                        .sum::<f64>(),
                );
            }
            _ => return Err(input("unknown benchmark operation")),
        }
    }
    let wall_ns = u64::try_from(wall.elapsed().as_nanos())
        .map_err(|_| Error::Clock("wall overflow".into()))?;
    let cpu_ns = cpu()?
        .checked_sub(before)
        .ok_or_else(|| Error::Clock("CPU clock went backwards".into()))?;
    if !checksum.is_finite() {
        return Err(input("nonfinite consumed checksum"));
    }
    Ok(Row {
        schema_version: 1,
        regime,
        operation: op,
        kind,
        repetition,
        iterations: n,
        cpu_ns,
        wall_ns,
        pool_counts: counts,
        checksum,
    })
}
fn benchmark(data: &Value, p: &Protocol) -> Result<(), Error> {
    if p.repetitions != 7
        || p.calibration_initial_iterations == 0
        || p.calibration_target_cpu_ns < p.minimum_batch_cpu_ns
        || p.minimum_batch_cpu_ns < 50_000_000
    {
        return Err(input("invalid benchmark protocol"));
    }
    let expected = [
        "empty",
        "prepare",
        "stage",
        "residual",
        "block_factor_solve",
        "filter",
    ];
    if p.operations.iter().map(String::as_str).collect::<Vec<_>>() != expected {
        return Err(input("benchmark operation inventory"));
    }
    for regime in ["warm", "frozen"] {
        let cases = prepare_cases(data, regime, p.sample_support_s)?;
        for op in &p.operations {
            let mut n = p.calibration_initial_iterations;
            loop {
                let row = batch(&cases, op, regime, "calibration", -1, n, p.sample_support_s)?;
                let enough = row.cpu_ns >= p.calibration_target_cpu_ns;
                emit(&row)?;
                if enough {
                    break;
                }
                n = n
                    .checked_mul(2)
                    .filter(|x| *x <= p.calibration_max_iterations)
                    .ok_or_else(|| input("calibration iteration limit"))?;
            }
            for repetition in 0..p.repetitions {
                let row = batch(
                    &cases,
                    op,
                    regime,
                    "measurement",
                    repetition as i64,
                    n,
                    p.sample_support_s,
                )?;
                let enough = row.cpu_ns >= p.minimum_batch_cpu_ns;
                emit(&row)?;
                if !enough {
                    return Err(input("measurement below CPU floor; raw batch retained"));
                }
            }
        }
    }
    Ok(())
}
fn run() -> Result<(), Error> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 4 || args[2] != "--input" {
        return Err(input("usage: MODE --input PATH [--protocol PATH]"));
    }
    let data = read(Path::new(&args[3]))?;
    match args[1].as_str() {
        "physical-eval" if args.len() == 4 => {
            let (g, f, z) = packet(&data)?;
            let out =
                ForwardStage::evaluate(&PreparedGeometry::new(g)?, &PreparedForcing::new(f)?, z)?;
            emit(&out)
        }
        "linear-eval" if args.len() == 4 => emit(&linear_eval(parse(data)?)?),
        "benchmark" if args.len() == 6 && args[4] == "--protocol" => {
            benchmark(&data, &parse(read(Path::new(&args[5]))?)?)
        }
        _ => Err(input("unknown command/arguments")),
    }
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            if let Err(write) = emit(&json!({"error":error})) {
                eprintln!("{write:?}");
            }
            std::process::ExitCode::FAILURE
        }
    }
}
