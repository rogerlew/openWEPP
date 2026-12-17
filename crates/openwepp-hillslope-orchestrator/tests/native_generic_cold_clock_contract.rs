//! RED controls for NG36/NP17 generic zero-shortwave cold ownership.

use openwepp_hillslope_orchestrator::{ColdRawBasis, GenericColdClock};

#[test]
fn generic_clock_is_not_selected_by_historical_date_or_ordinal() {
    let basis = ColdRawBasis::embedded().expect("engine-owned raw basis is valid");
    let clock = GenericColdClock::new(basis, 0.02, 213.7)
        .expect("actual longwave prepares a generic response");
    let colder_litter = clock
        .evaluate(7.5, 270.0, 268.0)
        .expect("Tl < Ts is a supported physical state");
    let warmer_litter = clock
        .evaluate(7.5, 270.0, 276.0)
        .expect("Tl > Ts is a supported physical state");
    assert_ne!(
        colder_litter.snow_lw_w_m2.to_bits(),
        warmer_litter.snow_lw_w_m2.to_bits(),
        "actual material temperatures must reach the solver response"
    );

    let altered_forcing = GenericColdClock::new(basis, 0.02, 205.0)
        .expect("different actual longwave prepares a response");
    let altered = altered_forcing
        .evaluate(7.5, 270.0, 276.0)
        .expect("same physical stage is supported");
    assert_ne!(
        warmer_litter.snow_lw_w_m2.to_bits(),
        altered.snow_lw_w_m2.to_bits(),
        "actual longwave, not a historical sky selector, changes the response"
    );
}
