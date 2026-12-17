// Artifact-only external-caloric receipt preparation. Never called by Direct/runtime.
use openwepp_meteorology::precipitation_caloric::{ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput, PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance, produce};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use serde_json::{Value, json};

fn number(value: &Value, key: &str) -> f64 { value[key].as_f64().expect("complete finite preparation operand") }
fn main() {
    let input: Value = serde_json::from_slice(&std::fs::read(std::env::args().nth(1).expect("stage input")).expect("stage bytes")).expect("stage JSON");
    let mut output = Vec::new();
    for day in input["days"].as_array().expect("days") {
        for clock in day["cold_snow"]["clocks"].as_array().expect("clocks") {
            let receipt = &clock["right_endpoint_dry_snow"]; if receipt.is_null() { continue; }
            let request = &day["requests"][(number(clock, "clock_ordinal") as usize) / 2];
            let forcing = &request["forcing"]; let boundary = &request["boundary"];
            let q = number(forcing, "specific_humidity_kg_kg"); let p = number(boundary, "pressure_pa"); let vapor = p*q/(0.622+0.378*q);
            let provenance = &receipt["provenance"]; let text = |key| provenance[key].as_str().expect("provenance string");
            let PrecipitationCaloricResult::Receipt(actual) = produce(PrecipitationCaloricInput {
                phase: PrescribedPrecipitationPhase::DrySnow, mass: AreaMass::try_new(number(receipt,"mass_kg_m2")).expect("positive mass"),
                air_temperature: TemperatureKelvin::try_new(number(forcing,"boundary_temperature_k")).expect("air"),
                actual_vapor_pressure: ActualVaporPressurePascals::try_new(vapor).expect("vapor"),
                vapor_pressure_provenance: VaporPressureProvenance::try_new(HumidityConvention::DirectVaporPressure, text("conversion_method"), text("conversion_reference"), text("source_identity"), text("support"), text("units")).expect("provenance"),
            }).expect("canonical external producer") else { panic!("positive dry point must produce receipt") };
            let w = actual.convergence(); output.push(json!({"receipt_id": receipt["receipt_id"], "mass_kg_m2": actual.mass().as_kg_m2(), "enthalpy_j_m2": actual.enthalpy().as_j_m2(), "temperature_k": actual.temperature().as_kelvin(), "producer_input":{"air_temperature_k":number(forcing,"boundary_temperature_k"),"actual_vapor_pressure_pa":vapor}, "solver_witness":{"evaluations":w.evaluations,"midpoint_evaluations":w.midpoint_evaluations,"half_width_k":w.half_width_k,"absolute_residual_kg_m3":w.absolute_residual_kg_m3}}));
        }
    }
    println!("{}", serde_json::to_string_pretty(&json!({"status":"CANONICAL_EXTERNAL_DRY_SNOW_RECEIPT_PREPARATION_NOT_TRAJECTORY","receipts":output})).expect("finite evidence"));
}
