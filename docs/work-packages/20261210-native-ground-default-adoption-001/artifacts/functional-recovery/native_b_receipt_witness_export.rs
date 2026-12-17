// Evidence-only external input preparation. Never called by Direct/runtime.
use openwepp_meteorology::precipitation_caloric::{
    ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
    PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use serde_json::{Value, json};

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().expect("complete finite control operand")
}

fn main() {
    let path = std::env::args().nth(1).expect("control input path");
    let bytes = std::fs::read(path).expect("control input bytes");
    let input: Value = serde_json::from_slice(&bytes).expect("control JSON");
    let mut output = Vec::new();
    for day in input["days"].as_array().expect("days") {
        for (k, clock) in day["cold_snow"]["clocks"].as_array().expect("clocks").iter().enumerate() {
            let receipt = &clock["right_endpoint_dry_snow"];
            if receipt.is_null() { continue; }
            let request = &day["requests"][k / 2];
            let forcing = &request["forcing"];
            let q = number(forcing, "specific_humidity_kg_kg");
            let pressure = number(&request["boundary"], "pressure_pa");
            let vapor = pressure * q / (0.622 + 0.378 * q);
            let provenance = &receipt["provenance"];
            assert_eq!(provenance["humidity_convention"], "DirectVaporPressure");
            let text = |key: &str| provenance[key].as_str().expect("provenance string");
            let result = produce(PrecipitationCaloricInput {
                phase: PrescribedPrecipitationPhase::DrySnow,
                mass: AreaMass::try_new(number(receipt, "mass_kg_m2")).expect("mass"),
                air_temperature: TemperatureKelvin::try_new(number(forcing, "boundary_temperature_k")).expect("air"),
                actual_vapor_pressure: ActualVaporPressurePascals::try_new(vapor).expect("vapor"),
                vapor_pressure_provenance: VaporPressureProvenance::try_new(
                    HumidityConvention::DirectVaporPressure, text("conversion_method"),
                    text("conversion_reference"), text("source_identity"), text("support"), text("units"),
                ).expect("provenance"),
            }).expect("canonical external producer");
            let PrecipitationCaloricResult::Receipt(actual) = result else {
                panic!("frozen control endpoint has positive mass")
            };
            assert_eq!(actual.mass().as_kg_m2().to_bits(), number(receipt, "mass_kg_m2").to_bits());
            assert_eq!(actual.enthalpy().as_j_m2().to_bits(), number(receipt, "enthalpy_j_m2").to_bits(), "sealed H must remain unchanged");
            assert_eq!(actual.temperature().as_kelvin().to_bits(), number(receipt, "temperature_k").to_bits(), "sealed T must remain unchanged");
            let w = actual.convergence();
            output.push(json!({
                "receipt_id":receipt["receipt_id"], "physical_operands_bit_identical":true,
                "producer_input":{"air_temperature_k":number(forcing,"boundary_temperature_k"),"actual_vapor_pressure_pa":vapor},
                "mass_kg_m2":actual.mass().as_kg_m2(), "enthalpy_j_m2":actual.enthalpy().as_j_m2(),
                "temperature_k":actual.temperature().as_kelvin(),
                "solver_witness":{"evaluations":w.evaluations,"midpoint_evaluations":w.midpoint_evaluations,
                    "half_width_k":w.half_width_k,"absolute_residual_kg_m3":w.absolute_residual_kg_m3}
            }));
        }
    }
    println!("{}", serde_json::to_string_pretty(&json!({
        "status":"DETERMINISTIC_PRODUCER_REPLAY_NOT_ORIGINAL_WITNESS_OR_TRAJECTORY", "receipts":output
    })).expect("finite evidence"));
}
