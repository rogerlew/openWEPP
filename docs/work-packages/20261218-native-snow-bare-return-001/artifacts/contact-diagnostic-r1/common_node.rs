//! Revision-45 finite common-node inventory projection.
//!
//! This module deliberately owns only the conservative raw-label update and
//! revision-19 projection. Radiation, vapor constitutive laws, RK control and
//! publication remain with their respective owners.

use super::{
    NativeGroundError, NativeGroundParameters, SnowContactEquilibrium, litter_inverse,
    snow_litter_contact_equilibrium,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CommonNodeState {
    pub(super) snow_ice: f64,
    pub(super) litter_total: f64,
    pub(super) litter_liquid: f64,
    pub(super) litter_ice: f64,
    /// Combined snow/litter enthalpy relative to the r19 phase reference.
    pub(super) enthalpy: f64,
    pub(super) temperature_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CommonNodeProjection {
    Surviving(CommonNodeState),
    Exhausted(CommonNodeState),
}

/// Apply the zero-duration r19 contact projection from distinct snow/litter
/// inventories. It has no external flux; callers retain the independent
/// pre-contact operands for ledger reconstruction.
pub(super) fn project_contact(
    snow_ice: f64,
    litter_total: f64,
    litter_liquid: f64,
    litter_enthalpy: f64,
    snow_enthalpy: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeProjection, NativeGroundError> {
    let enthalpy = litter_enthalpy + snow_enthalpy;
    match snow_litter_contact_equilibrium(
        snow_ice,
        litter_total,
        litter_liquid,
        enthalpy,
        parameters,
    )? {
        SnowContactEquilibrium::Surviving {
            snow_ice: survivor,
            total_liquid,
            temperature,
        } => {
            let litter_total = litter_total + snow_ice - survivor;
            let litter_ice = litter_total - total_liquid;
            if survivor <= 0.
                || !valid(litter_total)
                || !valid(total_liquid)
                || !valid(litter_ice)
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation(
                    "common-node contact projection",
                ));
            }
            Ok(CommonNodeProjection::Surviving(CommonNodeState {
                snow_ice: survivor,
                litter_total,
                litter_liquid: total_liquid,
                litter_ice,
                enthalpy,
                temperature_k: temperature,
            }))
        }
        SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } => {
            let litter_total = litter_total + snow_ice;
            let litter_ice = litter_total - litter_liquid;
            if !valid(litter_total)
                || !valid(litter_liquid)
                || !valid(litter_ice)
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation(
                    "common-node contact exhaustion",
                ));
            }
            Ok(CommonNodeProjection::Exhausted(CommonNodeState {
                snow_ice: 0.,
                litter_total,
                litter_liquid,
                litter_ice,
                enthalpy,
                temperature_k: temperature,
            }))
        }
    }
}

fn valid(value: f64) -> bool {
    value.is_finite() && value >= 0.
}

fn litter_capacity(parameters: &NativeGroundParameters) -> Result<f64, NativeGroundError> {
    let capacity = 1000. * 0.12 * parameters.litter_depth_m;
    if !valid(capacity) || capacity <= 0. {
        return Err(NativeGroundError::Invalid("common-node litter capacity"));
    }
    Ok(capacity)
}

fn validate_projected_state(
    state: CommonNodeState,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    let capacity = litter_capacity(parameters)?;
    if state.litter_total > capacity {
        return Err(NativeGroundError::Unsupported(
            "common-node litter capacity",
        ));
    }
    let SnowContactEquilibrium::Surviving {
        snow_ice,
        total_liquid,
        temperature,
    } = snow_litter_contact_equilibrium(
        state.snow_ice,
        state.litter_total,
        state.litter_liquid,
        state.enthalpy,
        parameters,
    )?
    else {
        return Err(NativeGroundError::Invalid(
            "common-node projected snow state",
        ));
    };
    let expected_ice = state.litter_total - total_liquid;
    if (state.snow_ice - snow_ice).abs() > 1e-9
        || (state.litter_liquid - total_liquid).abs() > 1e-9
        || (state.litter_ice - expected_ice).abs() > 1e-9
        || (state.temperature_k - temperature).abs() > 1e-9
    {
        return Err(NativeGroundError::Invalid("common-node state cache"));
    }
    Ok(())
}

/// Apply one finite external increment before, and only before, r19 phase
/// allocation. All mass rates are signed inward kg m^-2 s^-1 and power is
/// signed inward W m^-2. `q_lw` is liquid-facing litter vapor; `q_li` is
/// ice-facing litter vapor. The projection is intentionally not a clipping
/// operator: invalid donor/capacity states fail before mutation.
pub(super) fn project_finite(
    state: CommonNodeState,
    dt_s: f64,
    q_si: f64,
    q_lw: f64,
    q_li: f64,
    power_w_m2: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeProjection, NativeGroundError> {
    if !valid(state.snow_ice)
        || !valid(state.litter_total)
        || !valid(state.litter_liquid)
        || !valid(state.litter_ice)
        || !state.enthalpy.is_finite()
        || !state.temperature_k.is_finite()
        || state.snow_ice <= 0.
        || (state.litter_liquid + state.litter_ice - state.litter_total).abs() > 1e-9
        || !dt_s.is_finite()
        || dt_s < 0.
        || [q_si, q_lw, q_li, power_w_m2]
            .iter()
            .any(|value| !value.is_finite())
    {
        return Err(NativeGroundError::Invalid("common-node raw state"));
    }
    validate_projected_state(state, parameters)?;
    let snow_raw = state.snow_ice + dt_s * q_si;
    let litter_raw = state.litter_total + dt_s * (q_lw + q_li);
    let liquid_raw = state.litter_liquid + dt_s * q_lw;
    let enthalpy_trial = state.enthalpy + dt_s * power_w_m2;
    if !valid(snow_raw)
        || !valid(litter_raw)
        || !valid(liquid_raw)
        || liquid_raw > litter_raw
        || !enthalpy_trial.is_finite()
    {
        return Err(NativeGroundError::Unsupported(
            "common-node donor or mass support",
        ));
    }
    if litter_raw > litter_capacity(parameters)? {
        return Err(NativeGroundError::Unsupported(
            "common-node litter capacity",
        ));
    }
    // Exact sublimation exhaustion has no positive snow store to pass to r19.
    // It is an event boundary, not a clipped negative mass or a fallback.
    if snow_raw == 0. {
        let (temperature_k, litter_liquid, litter_ice) =
            litter_inverse(enthalpy_trial, litter_raw, 0., parameters)?;
        return Ok(CommonNodeProjection::Exhausted(CommonNodeState {
            snow_ice: 0.,
            litter_total: litter_raw,
            litter_liquid,
            litter_ice,
            enthalpy: enthalpy_trial,
            temperature_k,
        }));
    }
    match snow_litter_contact_equilibrium(
        snow_raw,
        litter_raw,
        liquid_raw,
        enthalpy_trial,
        parameters,
    )? {
        SnowContactEquilibrium::Surviving {
            snow_ice,
            total_liquid,
            temperature,
        } => {
            let melt = snow_raw - snow_ice;
            let litter_total = litter_raw + melt;
            let litter_ice = litter_total - total_liquid;
            if !valid(snow_ice)
                || snow_ice <= 0.
                || !valid(litter_total)
                || !valid(total_liquid)
                || !valid(litter_ice)
                || (litter_ice + total_liquid - litter_total).abs() > 1e-9
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation("common-node projection"));
            }
            Ok(CommonNodeProjection::Surviving(CommonNodeState {
                snow_ice,
                litter_total,
                litter_liquid: total_liquid,
                litter_ice,
                enthalpy: enthalpy_trial,
                temperature_k: temperature,
            }))
        }
        SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } => {
            let litter_total = litter_raw + snow_raw;
            let litter_ice = litter_total - litter_liquid;
            if !valid(litter_total)
                || !valid(litter_liquid)
                || !valid(litter_ice)
                || (litter_ice + litter_liquid - litter_total).abs() > 1e-9
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation("common-node exhaustion"));
            }
            Ok(CommonNodeProjection::Exhausted(CommonNodeState {
                snow_ice: 0.,
                litter_total,
                litter_liquid,
                litter_ice,
                enthalpy: enthalpy_trial,
                temperature_k: temperature,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CommonNodeProjection, CommonNodeState, project_finite};
    use crate::native_ground::LF;
    use crate::native_ground::tests::parameters;

    fn state() -> CommonNodeState {
        let parameters = parameters();
        let snow_ice = 0.02;
        let litter_total = 0.04;
        let enthalpy = -100.;
        let dry = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        CommonNodeState {
            snow_ice,
            litter_total,
            litter_liquid: 0.,
            litter_ice: litter_total,
            enthalpy,
            temperature_k: 273.15 + enthalpy / (dry + 2100. * snow_ice + 2106. * litter_total),
        }
    }

    #[test]
    fn common_node_preserves_cold_surviving_ice_and_external_enthalpy() {
        let before = state();
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 10., -1e-5, 2e-6, 3e-6, -2., &parameters())
                .expect("cold projection")
        else {
            panic!("ice must survive");
        };
        assert!((after.enthalpy - (before.enthalpy - 20.)).abs() < 1e-12);
        assert!((after.snow_ice - 0.0199).abs() < 1e-12);
        assert!((after.litter_total - 0.04005).abs() < 1e-12);
        assert_eq!(after.litter_liquid.to_bits(), 0_f64.to_bits());
    }

    #[test]
    fn common_node_melts_snow_before_litter_ice() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 1., 0., 0., 0., LF * 0.01, &parameters())
                .expect("plateau projection")
        else {
            panic!("partial snow melt must survive");
        };
        assert!((after.snow_ice - 0.01).abs() < 1e-12);
        assert!((after.litter_total - 0.05).abs() < 1e-12);
        assert!((after.litter_liquid - 0.01).abs() < 1e-12);
        assert!((after.litter_ice - 0.04).abs() < 1e-12);
    }

    #[test]
    fn common_node_rejects_unfunded_liquid_withdrawal() {
        let result = project_finite(state(), 1., 0., -1., 0., 0., &parameters());
        assert!(result.is_err(), "no hidden liquid donor is permitted");
    }

    #[test]
    fn common_node_freezes_litter_before_any_snow_fabrication() {
        let mut before = state();
        before.enthalpy = 0.01 * LF;
        before.litter_liquid = 0.01;
        before.litter_ice = 0.03;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 1., 0., 0., 0., -0.005 * LF, &parameters())
                .expect("litter-first freeze")
        else {
            panic!("snow must survive");
        };
        assert_eq!(after.snow_ice.to_bits(), before.snow_ice.to_bits());
        assert!((after.litter_liquid - 0.005).abs() < 1e-12);
        assert!((after.litter_ice - 0.035).abs() < 1e-12);
        assert!((after.enthalpy - 0.005 * LF).abs() < 1e-9);
    }

    #[test]
    fn common_node_reports_full_melt_without_a_hidden_snow_store() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Exhausted(after) = project_finite(
            before,
            1.,
            0.,
            0.,
            0.,
            LF * (before.snow_ice + before.litter_total + 0.01),
            &parameters(),
        )
        .expect("full melt") else {
            panic!("full melt must exhaust snow");
        };
        assert_eq!(after.snow_ice.to_bits(), 0_f64.to_bits());
        assert!((after.litter_total - 0.06).abs() < 1e-12);
        assert!((after.litter_liquid - 0.06).abs() < 1e-12);
        assert!(after.temperature_k > 273.15);
    }

    #[test]
    fn common_node_sublimation_exhaustion_uses_the_bare_litter_inverse() {
        let before = state();
        let CommonNodeProjection::Exhausted(after) =
            project_finite(before, 1., -before.snow_ice, 0., 0., 0., &parameters())
                .expect("exact sublimation exhaustion")
        else {
            panic!("exact zero snow must become the exhaustion event");
        };
        assert_eq!(after.snow_ice.to_bits(), 0_f64.to_bits());
        assert_eq!(after.litter_total.to_bits(), before.litter_total.to_bits());
        assert_eq!(after.litter_liquid.to_bits(), 0_f64.to_bits());
        assert_eq!(after.litter_ice.to_bits(), before.litter_total.to_bits());
    }

    #[test]
    fn common_node_rejects_litter_capacity_before_projection() {
        let parameters = parameters();
        let mut before = state();
        before.litter_total = 1000. * 0.12 * parameters.litter_depth_m;
        before.litter_liquid = 0.;
        before.litter_ice = before.litter_total;
        let dry = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        before.temperature_k = 273.15
            + before.enthalpy / (dry + 2100. * before.snow_ice + 2106. * before.litter_total);
        let result = project_finite(before, 1., 0., 0., 1e-6, 0., &parameters);
        assert!(result.is_err(), "capacity excess cannot be projected away");
    }
}
