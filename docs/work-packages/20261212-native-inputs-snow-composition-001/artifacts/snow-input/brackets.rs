// Independently test two prescribed-phase hypotheses for each positive hour.
// No fallback, phase selection, or native receipt publication.
use openwepp_meteorology::precipitation_caloric::*;
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

fn main() {
    let mut positives = 0;
    for (hour, line) in std::io::stdin().lines().enumerate() {
        let values: Vec<f64> = line
            .unwrap()
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        let [temperature, q, _, _, pressure, rate, _, _, _, _, _] = values[..] else {
            panic!("point shape")
        };
        if rate == 0. {
            continue;
        }
        positives += 1;
        let e = pressure * q / (0.622 + 0.378 * q);
        for phase in [
            PrescribedPrecipitationPhase::Rain,
            PrescribedPrecipitationPhase::DrySnow,
        ] {
            let outcome = produce(PrecipitationCaloricInput {
                phase,
                mass: AreaMass::try_new(rate * 3600.).unwrap(),
                air_temperature: TemperatureKelvin::try_new(temperature).unwrap(),
                actual_vapor_pressure: ActualVaporPressurePascals::try_new(e).unwrap(),
                vapor_pressure_provenance: VaporPressureProvenance::try_new(
                    HumidityConvention::DirectVaporPressure,
                    "External e=PS*q/(0.622+0.378*q)",
                    "NOAA flux handbook PSD-311v3 specific humidity",
                    "GFS sflux 2024050100 point 1230876",
                    format!("UTC hour ending {} prescribed right endpoint", hour + 1),
                    "Pa",
                )
                .unwrap(),
            });
            assert!(matches!(
                (&phase, &outcome),
                (
                    PrescribedPrecipitationPhase::Rain,
                    Err(PrecipitationCaloricError::IncompatibleBracket { .. })
                ) | (
                    PrescribedPrecipitationPhase::DrySnow,
                    Ok(PrecipitationCaloricResult::Receipt(_))
                )
            ));
            print!("{} {:?} {} ", hour + 1, phase, rate * 3600.);
            match outcome {
                Ok(PrecipitationCaloricResult::Receipt(r)) => {
                    println!("{} {:?}", r.temperature().as_kelvin(), r.enthalpy())
                }
                Ok(_) => panic!("positive mass"),
                Err(e) => println!("{e:?}"),
            }
        }
    }
    assert_eq!(positives, 12);
}
