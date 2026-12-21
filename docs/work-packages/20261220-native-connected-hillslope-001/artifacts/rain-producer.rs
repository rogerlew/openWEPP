//! External input preparation only; canonical SC-PRECIPCALORIC-001 producer.
use openwepp_meteorology::precipitation_caloric::{produce, ActualVaporPressurePascals,
    HumidityConvention, PrecipitationCaloricInput, PrecipitationCaloricResult,
    PrescribedPrecipitationPhase, VaporPressureProvenance};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
fn main() {
    if let Err(error) = run() { eprintln!("{error}"); std::process::exit(1); }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 { return Err("expected air_K actual_vapor_Pa mass_kg_m2 support".into()); }
    let number = |i: usize| args[i].parse::<f64>().map_err(|e| e.to_string());
    let result = produce(PrecipitationCaloricInput {
        phase: PrescribedPrecipitationPhase::Rain,
        mass: AreaMass::try_new(number(3)?).map_err(|e| e.to_string())?,
        air_temperature: TemperatureKelvin::try_new(number(1)?).map_err(|e| e.to_string())?,
        actual_vapor_pressure: ActualVaporPressurePascals::try_new(number(2)?).map_err(|e| e.to_string())?,
        vapor_pressure_provenance: VaporPressureProvenance::try_new(
            HumidityConvention::DirectVaporPressure,
            "external PMET dewpoint conversion: 1000*.6108*exp(17.27*Tdew/(Tdew+237.3))",
            "qualified vegetation source PMET relation; SC-PRECIPCALORIC-001 external acquisition",
            "p4.cli sha256 d8383269904154c75e1e2fb1180522ae33c2cbb11c0659112c5653d2343d5a49",
            args[4].clone(), "Pa").map_err(|e| e.to_string())?,
    }).map_err(|e| e.to_string())?;
    match result {
        PrecipitationCaloricResult::Receipt(receipt) => {
            let provenance = receipt.vapor_pressure_provenance();
            let convergence = receipt.convergence();
            println!("{}", serde_json::json!({
                "phase": format!("{:?}", receipt.phase()),
                "mass_kg_m2": receipt.mass().as_kg_m2(),
                "temperature_k": receipt.temperature().as_kelvin(),
                "enthalpy_j_m2": receipt.enthalpy().as_j_m2(),
                "producer_profile": format!("{:?}", receipt.producer_profile()),
                "caloric_model": format!("{:?}", receipt.caloric_model_id()),
                "vapor_pressure_provenance": {
                    "convention": format!("{:?}", provenance.convention()),
                    "conversion_method": provenance.conversion_method(),
                    "conversion_reference": provenance.conversion_reference(),
                    "source_identity": provenance.source_identity(),
                    "support": provenance.support(), "units": provenance.units()
                },
                "convergence": {"evaluations": convergence.evaluations,
                    "midpoint_evaluations": convergence.midpoint_evaluations,
                    "half_width_k": convergence.half_width_k,
                    "absolute_residual_kg_m3": convergence.absolute_residual_kg_m3},
                "external_dry_witness": null
            }));
        },
        PrecipitationCaloricResult::ZeroMass(_) => return Err("positive-mass preparation only".into()),
    }
    Ok(())
}
