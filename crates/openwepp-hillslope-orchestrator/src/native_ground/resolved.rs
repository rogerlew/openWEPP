//! Custody transactions for resolved snow evolution and collapse.

mod coefficients;
mod fixed256;
mod radiation;
mod raw_optics;
mod solar_slab;
mod solver;

pub use radiation::{ColdRadiationGeometry, prepare as prepare_cold_radiation_geometry};
use raw_optics::ColdSolarPrepared;
pub(crate) use raw_optics::embedded_asset_identities;
pub use raw_optics::{
    ColdRawBasis, ColdRawOpticsError, ColdThermalForcing, ColdThermalOptics, ColdThermalPrepared,
    prepare_cold_thermal_optics,
};

use super::common_node::{CommonNodeIntegrals, CommonNodeState};
use super::{
    AreaEnergy, AreaMass, DirectSnowLayerState, LF, NativeGroundBinding, NativeGroundConsumer,
    NativeGroundDirectSourceIdentity, NativeGroundDrySnow, NativeGroundError,
    NativeGroundHourlyRainReceipt, NativeGroundIdentity, NativeGroundLedger,
    NativeGroundPendingHourly, NativeGroundReceipt, NativeGroundResolvedRequest,
    NativeGroundRunReport, NativeGroundRunRequest, NativeGroundSoilPhase, NativeGroundState,
    OccupiedSnowStage, SnowContactEquilibrium, SnowCoverMaterialObservation,
    SnowCoverStartObservation, SnowCoverState, SnowHistoryKind, SnowHistoryReceipt, SnowMassKgM2,
    SnowReceiptIdentity, SnowRepresentation, SnowfallTiming, begin_cover_clock,
    begin_cover_clock_with_timing, complete_cover_clock, complete_cover_clock_with_timing, energy,
    mass, project_native_ground_soil_phases, snow_litter_contact_equilibrium, validate_pretrial,
};
use openwepp_meteorology::precipitation_caloric::{
    PrecipitationCaloricReceipt, PrescribedPrecipitationPhase,
};
use serde_json::{Value, json};
use std::sync::Arc;

/// Separate signed integrated receipts from the selected resolved-volume clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundResolvedReport {
    pub warming_s: f64,
    pub final_ice: AreaMass,
    pub frost: AreaMass,
    pub condensation: AreaMass,
    pub melted: AreaMass,
    pub drainage: AreaMass,
    pub snow_sw: AreaEnergy,
    pub snow_lw: AreaEnergy,
    pub snow_sensible: AreaEnergy,
    pub snow_vapor: AreaEnergy,
    pub litter_sw: AreaEnergy,
    pub litter_lw: AreaEnergy,
    pub litter_sensible: AreaEnergy,
    pub litter_vapor: AreaEnergy,
    pub litter_condensation: AreaMass,
    pub litter_evaporation: AreaMass,
    pub litter_to_snow: AreaEnergy,
    pub soil_faces: Vec<AreaEnergy>,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
    /// Present only for the selected revision-25 two-volume remap.
    pub remap: Option<NativeGroundRemapReport>,
}

/// Zero-duration conservative conversion from two resolved volumes to one.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRemapReport {
    pub elapsed_s: f64,
    pub upper_mass: AreaMass,
    pub lower_mass: AreaMass,
    pub drainage: AreaMass,
    pub condensation: AreaMass,
    pub heat: AreaEnergy,
}

/// The bounded resolved prefix, common-node exhaustion, and bare remainder of
/// the third selected June clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundCollapseReport {
    pub prefix: NativeGroundResolvedReport,
    pub elapsed_s: f64,
    pub before_contact: NativeGroundState,
    pub intermediate: NativeGroundState,
    pub terminal_mass: AreaMass,
    pub paired_internal_heat: AreaEnergy,
    pub bare: NativeGroundRunReport,
    pub fraction: f64,
}

/// Signed receipts for the sealed cold May half-hour (SC-NATIVEGROUND-001 r30–34).
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundNightReport {
    pub snow_sw: AreaEnergy,
    pub litter_sw: AreaEnergy,
    pub sublimation: AreaMass,
    pub frost: AreaMass,
    pub vapor_in: AreaEnergy,
    pub vapor_out: AreaEnergy,
    pub age_days: f64,
    pub reversal_s: Option<f64>,
    pub snow_lw: AreaEnergy,
    pub snow_sensible: AreaEnergy,
    pub snow_vapor: AreaEnergy,
    pub litter_lw: AreaEnergy,
    pub litter_sensible: AreaEnergy,
    pub litter_to_snow: AreaEnergy,
    pub soil_faces: Vec<AreaEnergy>,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
}

/// Private NG40 phase carrier.  It deliberately does not reuse the cold-only
/// `NightReport` grammar: all vapor and liquid-facing operands remain gross.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundPhaseReport {
    pub pre_mass_kg_m2: f64,
    pub pre_enthalpy_j_m2: f64,
    pub onset_mass_kg_m2: f64,
    pub post_phase_mass_kg_m2: f64,
    pub onset_elapsed_s: f64,
    pub prefix_elapsed_s: f64,
    pub remainder_elapsed_s: f64,
    pub frost_kg_m2: f64,
    pub sublimation_kg_m2: f64,
    pub condensation_kg_m2: f64,
    pub evaporation_kg_m2: f64,
    pub melt_kg_m2: f64,
    pub drainage_kg_m2: f64,
    pub drainage_enthalpy_j_m2: f64,
    pub phase_heat_j_m2: f64,
    pub frost_vapor_in_j_m2: f64,
    pub sublimation_vapor_out_j_m2: f64,
    pub condensation_vapor_in_j_m2: f64,
    pub evaporation_vapor_out_j_m2: f64,
    pub snow_sw_j_m2: f64,
    pub snow_lw_j_m2: f64,
    pub snow_sensible_j_m2: f64,
    pub litter_to_snow_j_m2: f64,
    pub litter_sw_j_m2: f64,
    pub litter_lw_j_m2: f64,
    pub litter_sensible_j_m2: f64,
    pub litter_condensation_kg_m2: f64,
    pub litter_evaporation_kg_m2: f64,
    pub litter_condensation_energy_j_m2: f64,
    pub litter_evaporation_energy_j_m2: f64,
    pub soil_faces_j_m2: Vec<f64>,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
    pub pre_age_days: f64,
    pub onset_age_days: f64,
    pub post_age_days: f64,
}

/// Revision-45 common-node state retained as public custody rather than an
/// inverse-projected diagnostic.  Every store is tile-area based.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundCommonNodeStateReport {
    pub snow_ice_kg_m2: f64,
    pub litter_total_kg_m2: f64,
    pub litter_liquid_kg_m2: f64,
    pub litter_ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
}

impl From<CommonNodeState> for NativeGroundCommonNodeStateReport {
    fn from(value: CommonNodeState) -> Self {
        Self {
            snow_ice_kg_m2: value.snow_ice,
            litter_total_kg_m2: value.litter_total,
            litter_liquid_kg_m2: value.litter_liquid,
            litter_ice_kg_m2: value.litter_ice,
            enthalpy_j_m2: value.enthalpy,
            temperature_k: value.temperature_k,
        }
    }
}

/// Gross common-node receipts.  Directional custody is intentionally not
/// netted for publication or reconstruction.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct NativeGroundCommonNodeIntegralsReport {
    pub soil_faces_j_m2: [f64; 10],
    pub snow_ice_vapor_in_kg_m2: f64,
    pub snow_ice_vapor_out_kg_m2: f64,
    pub litter_liquid_vapor_in_kg_m2: f64,
    pub litter_liquid_vapor_out_kg_m2: f64,
    pub litter_ice_vapor_in_kg_m2: f64,
    pub litter_ice_vapor_out_kg_m2: f64,
    pub melt_kg_m2: f64,
    pub freeze_kg_m2: f64,
    pub snow_shortwave_j_m2: f64,
    pub snow_longwave_j_m2: f64,
    pub litter_shortwave_j_m2: f64,
    pub litter_longwave_j_m2: f64,
    pub snow_sensible_j_m2: f64,
    pub litter_sensible_j_m2: f64,
    pub sensible_j_m2: f64,
    pub soil_top_debit_j_m2: f64,
    pub soil_top_credit_j_m2: f64,
    pub ice_vapor_in_energy_j_m2: f64,
    pub ice_vapor_out_energy_j_m2: f64,
    pub liquid_vapor_in_energy_j_m2: f64,
    pub liquid_vapor_out_energy_j_m2: f64,
    pub litter_ice_vapor_in_energy_j_m2: f64,
    pub litter_ice_vapor_out_energy_j_m2: f64,
}

impl From<CommonNodeIntegrals> for NativeGroundCommonNodeIntegralsReport {
    fn from(value: CommonNodeIntegrals) -> Self {
        Self {
            soil_faces_j_m2: value.soil_faces,
            snow_ice_vapor_in_kg_m2: value.snow_ice_vapor_in,
            snow_ice_vapor_out_kg_m2: value.snow_ice_vapor_out,
            litter_liquid_vapor_in_kg_m2: value.litter_liquid_vapor_in,
            litter_liquid_vapor_out_kg_m2: value.litter_liquid_vapor_out,
            litter_ice_vapor_in_kg_m2: value.litter_ice_vapor_in,
            litter_ice_vapor_out_kg_m2: value.litter_ice_vapor_out,
            melt_kg_m2: value.melt,
            freeze_kg_m2: value.freeze,
            snow_shortwave_j_m2: value.snow_shortwave,
            snow_longwave_j_m2: value.snow_longwave,
            litter_shortwave_j_m2: value.litter_shortwave,
            litter_longwave_j_m2: value.litter_longwave,
            snow_sensible_j_m2: value.snow_sensible,
            litter_sensible_j_m2: value.litter_sensible,
            sensible_j_m2: value.sensible,
            soil_top_debit_j_m2: value.soil_top_debit,
            soil_top_credit_j_m2: value.soil_top_credit,
            ice_vapor_in_energy_j_m2: value.ice_vapor_in_energy,
            ice_vapor_out_energy_j_m2: value.ice_vapor_out_energy,
            liquid_vapor_in_energy_j_m2: value.liquid_vapor_in_energy,
            liquid_vapor_out_energy_j_m2: value.liquid_vapor_out_energy,
            litter_ice_vapor_in_energy_j_m2: value.litter_ice_vapor_in_energy,
            litter_ice_vapor_out_energy_j_m2: value.litter_ice_vapor_out_energy,
        }
    }
}

/// Segmented V4 custody for a common-node continuation.  It is optional on
/// the V2 record so existing V1/V2/V3 bytes and readers remain unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundCommonNodeReport {
    pub basis_id: String,
    pub basis_sha256: String,
    pub basis_primitive_sha256: String,
    pub basis_factor_sha256: String,
    pub basis_source_sha256: String,
    pub prefix_elapsed_s: f64,
    pub common_elapsed_s: f64,
    pub remainder_elapsed_s: f64,
    pub prefix_ground: NativeGroundState,
    pub prefix_ground_phase: Vec<NativeGroundSoilPhase>,
    pub prefix_receipt: NativeGroundReceipt,
    pub contact_ground: NativeGroundState,
    pub contact_ground_phase: Vec<NativeGroundSoilPhase>,
    pub contact_receipt: NativeGroundReceipt,
    pub common_ground: NativeGroundState,
    pub common_ground_phase: Vec<NativeGroundSoilPhase>,
    pub common_receipt: NativeGroundReceipt,
    pub bare: Option<NativeGroundRunReport>,
    pub bare_ground_phase: Option<Vec<NativeGroundSoilPhase>>,
    /// Gross resolved-prefix snow exchange; this is not an endpoint store.
    pub prefix_snow: NativeGroundNightReport,
    /// Actual one-sided resolved snow store immediately before contact.
    pub contact_snow: NativeGroundDrySnow,
    pub contact: NativeGroundCommonNodeStateReport,
    pub common: NativeGroundCommonNodeStateReport,
    pub integrals: NativeGroundCommonNodeIntegralsReport,
    pub contact_projection: NativeGroundCommonNodeContactProjection,
}

/// Canonical literal receipt mapping, shared by producer and publication admission.
pub(crate) fn common_node_receipt_from_integrals(
    integrals: &NativeGroundCommonNodeIntegralsReport,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    crate::native_energy_v4::validate_sensible_components(
        integrals.sensible_j_m2,
        integrals.snow_sensible_j_m2,
        integrals.litter_sensible_j_m2,
    )
    .map_err(|_| NativeGroundError::Conservation("SC48 sensible component custody"))?;
    let top = integrals.soil_faces_j_m2[0];
    let internal = integrals.soil_faces_j_m2[1..].to_vec();
    if !integrals
        .soil_faces_j_m2
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(NativeGroundError::Conservation("common-node soil faces"));
    }
    Ok(NativeGroundReceipt {
        energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::JointSurface,
        q_sw: integrals.litter_shortwave_j_m2,
        q_lw: integrals.litter_longwave_j_m2,
        sensible: -integrals.litter_sensible_j_m2,
        top_conduction: top,
        internal_conduction: internal.clone(),
        top_litter_debit: top,
        top_soil_credit: -top,
        internal_owner_debits: internal.clone(),
        internal_receiver_credits: internal.iter().map(|value| -value).collect(),
        soil_melt: vec![0.; 10],
        soil_freeze: vec![0.; 10],
        // SC47's positive-duration node has one joint energy owner.
        // Constituent snow/litter labels remain material custody only;
        // no residual-derived continuous contact receipt exists.
        snow_contact_out: 0.,
        ledger: NativeGroundLedger {
            liquid_in: integrals.litter_liquid_vapor_in_kg_m2,
            liquid_out: integrals.litter_liquid_vapor_out_kg_m2,
            ice_in: integrals.litter_ice_vapor_in_kg_m2,
            ice_out: integrals.litter_ice_vapor_out_kg_m2,
            melt: 0.,
            freeze: integrals.freeze_kg_m2,
            vapor_energy_in: integrals.liquid_vapor_in_energy_j_m2
                + integrals.litter_ice_vapor_in_energy_j_m2,
            vapor_energy_out: integrals.liquid_vapor_out_energy_j_m2
                + integrals.litter_ice_vapor_out_energy_j_m2,
            liquid_energy_in: integrals.liquid_vapor_in_energy_j_m2,
            liquid_energy_out: integrals.liquid_vapor_out_energy_j_m2,
            ice_energy_in: integrals.litter_ice_vapor_in_energy_j_m2,
            ice_energy_out: integrals.litter_ice_vapor_out_energy_j_m2,
            inward_snow_drain_mass: integrals.melt_kg_m2,
            inward_snow_drain_energy: LF * integrals.melt_kg_m2,
            ..NativeGroundLedger::default()
        },
        capacity_contacts: Vec::new(),
        accepted_steps: 0,
        warm_zero_ice_witness: false,
    })
}

/// SC47 alternate proof for the positive-duration joint epoch.  This is kept
/// beside the immutable common-node custody so callers cannot reinterpret the
/// joint segment as an ordinary litter receipt.
#[allow(clippy::float_cmp)] // Immutable labels and receipt aliases require exact custody.
pub(crate) fn validate_common_node_owner_epoch(
    report: &NativeGroundCommonNodeReport,
    parameters: &super::NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    if report.common_receipt != common_node_receipt_from_integrals(&report.integrals)? {
        return Err(NativeGroundError::Conservation(
            "SC47 common receipt aliases",
        ));
    }
    let litter = &report.prefix_ground.litter;
    super::validate_native_ground_common_node_contact_report(
        &report.contact,
        super::NativeGroundCommonNodeContactOperands {
            snow_mass_kg_m2: report.contact_snow.upper_mass().as_kg_m2(),
            snow_enthalpy_j_m2: report.contact_snow.upper_enthalpy().as_j_m2(),
            litter_total_kg_m2: litter.total_water.as_kg_m2(),
            litter_liquid_kg_m2: litter.liquid.as_kg_m2(),
            litter_enthalpy_j_m2: litter.enthalpy.as_j_m2(),
        },
        parameters,
    )?;
    super::validate_native_ground_common_node_state_report(&report.contact, parameters)?;
    super::validate_native_ground_common_node_state_report(&report.common, parameters)?;
    if report.prefix_ground.soil != report.contact_ground.soil {
        return Err(NativeGroundError::Conservation(
            "SC47 projection soil custody",
        ));
    }
    for (node, ground) in [
        (&report.contact, &report.contact_ground),
        (&report.common, &report.common_ground),
    ] {
        let litter = &ground.litter;
        if node.litter_total_kg_m2 != litter.total_water.as_kg_m2()
            || node.litter_liquid_kg_m2 != litter.liquid.as_kg_m2()
            || node.litter_ice_kg_m2 != litter.ice.as_kg_m2()
            || node.enthalpy_j_m2 != litter.enthalpy.as_j_m2()
            || node.temperature_k != litter.temperature.as_kelvin()
        {
            return Err(NativeGroundError::Conservation(
                "SC47 material owner custody",
            ));
        }
    }
    let i = &report.integrals;
    if report.common.snow_ice_kg_m2 != 0.
        || report.common_receipt.snow_contact_out != 0.
        || report.common_receipt.top_litter_debit != i.soil_top_debit_j_m2
        || report.common_receipt.top_soil_credit != i.soil_top_credit_j_m2
        || report.common_receipt.internal_owner_debits.as_slice() != &i.soil_faces_j_m2[1..]
        || report
            .common_receipt
            .internal_receiver_credits
            .iter()
            .zip(&i.soil_faces_j_m2[1..])
            .any(|(c, d)| *c != -*d)
    {
        return Err(NativeGroundError::Conservation("SC47 face custody"));
    }
    // Energy equations and thresholds are evaluated only by native_energy_v4.
    Ok(())
}

/// Gross zero-duration r19 contact operands.  They remain separate from
/// positive-duration common-node integrals and are never netted away.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct NativeGroundCommonNodeContactProjection {
    pub snow_to_litter_melt_kg_m2: f64,
    pub litter_freeze_kg_m2: f64,
    pub litter_to_snow_heat_j_m2: f64,
    pub meltwater_enthalpy_to_litter_j_m2: f64,
}

#[allow(clippy::large_enum_variant)] // The public outcome carries one atomic common-node ledger without heap indirection.
#[derive(Debug, Clone, PartialEq)]
pub enum GenericColdOutcome {
    /// Revision 58 accepted separate-litter history.  It remains an internal
    /// handoff until the record/receipt transaction validates every alias.
    LitterPhaseV7(Box<solver::LitterPhaseOutcome>),
    Cold {
        report: NativeGroundNightReport,
        litter_condensation_kg_m2: f64,
        litter_evaporation_kg_m2: f64,
        litter_condensation_energy_j_m2: f64,
        litter_evaporation_energy_j_m2: f64,
    },
    Phase(NativeGroundPhaseReport),
    /// Native r45 common-node continuation.  The mutable owner consumes the
    /// wet bare remainder before publishing any survivor/history state.
    CommonNode {
        /// Resolved one-sided state immediately before zero-duration contact.
        prefix_ground: NativeGroundState,
        /// Projected r19 contact state before positive-duration common-node time.
        contact_ground: NativeGroundState,
        /// Actual resolved snow store at the accepted suspension endpoint.
        contact_snow: NativeGroundDrySnow,
        /// Zero-duration r19 state before positive-duration common-node time.
        contact: CommonNodeState,
        contact_projection: NativeGroundCommonNodeContactProjection,
        /// Accepted resolved-snow gross operands up to the suspension event.
        /// They are carried directly from the accepted cold vector, never
        /// inferred from the endpoint stores.
        prefix_snow: NativeGroundNightReport,
        prefix_litter_condensation_kg_m2: f64,
        prefix_litter_evaporation_kg_m2: f64,
        prefix_litter_condensation_energy_j_m2: f64,
        prefix_litter_evaporation_energy_j_m2: f64,
        post_ground: NativeGroundState,
        node: CommonNodeState,
        integrals: CommonNodeIntegrals,
        prefix_elapsed_s: f64,
        common_elapsed_s: f64,
        remainder_s: f64,
    },
}

/// Prepared actual-forcing entrance to the canonical occupied cold-clock
/// solver.  Historical May diagnostic tables are not reachable from this API.
#[derive(Debug, Clone)]
pub struct GenericColdClock {
    prepared: ColdThermalPrepared,
    solar: ColdSolarPrepared,
}

impl GenericColdClock {
    /// Bind one explicitly supplied optical basis to this clock's actual downward longwave.
    ///
    /// This remains the stable single-basis constructor for callers that explicitly
    /// select a supported basis. Ordinary actual-forcing clocks use
    /// [`Self::with_shortwave`], which prepares the canonical V1/V2 composite.
    pub fn new(
        basis: ColdRawBasis,
        cover_fraction: f64,
        lw_down_w_m2: f64,
    ) -> Result<Self, ColdRawOpticsError> {
        Ok(Self {
            prepared: ColdThermalPrepared::from_actual_longwave(
                basis,
                cover_fraction,
                lw_down_w_m2,
            )?,
            solar: ColdSolarPrepared::from_actual_shortwave(basis, cover_fraction, [0.; 4], None)?,
        })
    }

    /// Bind actual clock shortwave and geometry to the thermal response.
    fn with_shortwave(
        cover_fraction: f64,
        lw_down_w_m2: f64,
        groups: [f64; 4],
        effective_mu: Option<f64>,
    ) -> Result<Self, ColdRawOpticsError> {
        Ok(Self {
            prepared: ColdThermalPrepared::continuous_actual_longwave(
                cover_fraction,
                lw_down_w_m2,
            )?,
            solar: ColdSolarPrepared::continuous_actual_shortwave(
                cover_fraction,
                groups,
                effective_mu,
            )?,
        })
    }

    /// Evaluate one supported cold clock without mutating its owner.
    pub fn solve(
        &self,
        owner: &NativeGroundConsumer,
        interval: &NativeGroundRunRequest,
        snow: &NativeGroundDrySnow,
        fraction: f64,
    ) -> Result<(NativeGroundState, f64, f64, GenericColdOutcome), NativeGroundError> {
        solver::generic_cold_clock(owner, interval, snow, fraction, &self.prepared, &self.solar)
    }

    /// Evaluate the prepared thermal response at a solver stage.
    pub fn evaluate(
        &self,
        covered_mass_kg_m2: f64,
        snow_temperature_k: f64,
        litter_temperature_k: f64,
    ) -> Result<ColdThermalOptics, ColdRawOpticsError> {
        self.prepared
            .evaluate(covered_mass_kg_m2, snow_temperature_k, litter_temperature_k)
    }
}

#[allow(
    clippy::float_cmp,
    reason = "Reproduce the exact sealed arrival and partition."
)]
pub(super) fn eligible_material(snow: &NativeGroundDrySnow, fraction: f64) -> bool {
    let layer = snow.layer();
    let h0 = snow.receipt().enthalpy().as_j_m2();
    let s0 = snow.receipt().mass().as_kg_m2();
    let single = layer.density_kg_m3 == 150.0
        && layer.mass_swe_m * 1000.0 == s0
        && layer.thickness_m == s0 / 150.0
        && snow.lower_mass().is_none()
        && snow.lower_enthalpy().is_none()
        && snow.upper_mass().as_kg_m2() == s0
        && (265.0..273.15).contains(&(273.15 + h0 / (2100.0 * s0)));
    // Reproduce the same volume fractions as dry_snow_arrival_store.
    // Subtracting the rounded upper mass from s0 loses a bit in the lower store.
    let cut = 0.25 * fraction;
    let split_upper = s0 * (cut / layer.thickness_m);
    let split_lower = s0 * ((layer.thickness_m - cut) / layer.thickness_m);
    let split = h0 == 0.
        && layer.density_kg_m3 == 25.
        && layer.mass_swe_m * 1000.0 == s0
        && layer.thickness_m == s0 / 25.
        && layer.temperature_c == 0.
        && layer.cold_content_j_m2 == 0.
        && snow.upper_mass().as_kg_m2() == split_upper
        && snow.upper_enthalpy().as_j_m2() == 0.
        && snow
            .lower_mass()
            .is_some_and(|m| m.as_kg_m2() == split_lower)
        && snow.lower_enthalpy().is_some_and(|h| h.as_j_m2() == 0.);
    s0 == 0.125 && h0.is_finite() && (single || split)
}

#[allow(
    clippy::float_cmp,
    reason = "The prescribed June clock and sealed arrival require exact matches."
)]
fn resolved_lineage(
    owner: &NativeGroundConsumer,
    cover: &SnowCoverState,
    snow: &NativeGroundDrySnow,
    request: &NativeGroundResolvedRequest,
) -> Result<(), NativeGroundError> {
    let witness = owner
        .occupied_snow_event
        .as_deref()
        .ok_or(NativeGroundError::Invalid("resolved snow custody"))?;
    let clock = cover.next_clock();
    let expected_provider = format!("provider:{}", clock.provider);
    let expected_area = format!("tile:{}", clock.tile);
    if !matches!(witness.stage, OccupiedSnowStage::Arrival { eligible: true })
        || witness.cover != *cover
        || witness.snow != *snow
        || request.event_id == 0
        || request.interval.interval.interval_id == 0
        || request.event_id == request.interval.interval.interval_id
        || owner.consumed_interval_ids.contains(&request.event_id)
        || owner
            .consumed_interval_ids
            .contains(&request.interval.interval.interval_id)
        || request.source.clock != *clock
        || request.source.receipt_id.trim().is_empty()
        || request.interval.interval.provider_id != expected_provider
        || request.interval.interval.area_id != expected_area
        || request.interval.boundary.provider_id != expected_provider
        || request.interval.boundary.area_id != expected_area
        || request.interval.start_time_s != 1800.0
        || request.interval.duration_s != 1800.0
        || request.interval.forcing.rain_kg_m2_s != 0.0
        || request.interval.forcing.ground_snow_kg_m2 != 0.0
        || request.interval.forcing.terminal_packet
        || request.interval.boundary.pai != 0.0
        || !request.interval.boundary.neutral
        || clock.ordinal != 1
        || clock.exact_start_seconds != 1800
        || clock.exact_end_seconds != 3600
        || cover.fraction().get() != (0.0125_f64).tanh()
        || cover.site().tile != 1
        || cover.site().provider != 2
        || cover.site().sigma_topo_m != 25.0
        || cover.history().get() == 0.0
        || cover.prior_drainage().get() != 0.0
        || snow.event_id() == 0
        || !eligible_material(snow, cover.fraction().get())
        || owner.last_end_time_s != Some(1800.0)
        || owner.binding.as_ref().is_none_or(|binding| {
            binding.provider_id != expected_provider || binding.area_id != expected_area
        })
    {
        return Err(NativeGroundError::Invalid("resolved snow lineage"));
    }
    super::melt::validate_june_melt_forcing(&owner.state, &owner.parameters, &request.interval)?;
    Ok(())
}

#[allow(
    clippy::float_cmp,
    reason = "Revision 24 binds the selected archive packet exactly."
)]
fn collapse_lineage(
    owner: &NativeGroundConsumer,
    cover: &SnowCoverState,
    snow: &NativeGroundDrySnow,
    request: &NativeGroundResolvedRequest,
) -> Result<(), NativeGroundError> {
    let witness = owner
        .occupied_snow_event
        .as_deref()
        .ok_or(NativeGroundError::Invalid("resolved collapse custody"))?;
    let clock = cover.next_clock();
    let provider = format!("provider:{}", clock.provider);
    let area = format!("tile:{}", clock.tile);
    let b = &request.interval.boundary;
    let f = &request.interval.forcing;
    if witness.stage != OccupiedSnowStage::ResolvedClockOne
        || witness.cover != *cover
        || witness.snow != *snow
        || request.event_id == 0
        || request.interval.interval.interval_id == 0
        || request.event_id == request.interval.interval.interval_id
        || owner.consumed_interval_ids.contains(&request.event_id)
        || owner
            .consumed_interval_ids
            .contains(&request.interval.interval.interval_id)
        || request.source.clock != *clock
        || request.source.receipt_id.trim().is_empty()
        || clock.ordinal != 2
        || clock.exact_start_seconds != 3600
        || clock.exact_end_seconds != 5400
        || cover.site().tile != 1
        || cover.site().provider != 2
        || cover.site().sigma_topo_m != 25.
        || cover.prior_drainage().get() <= 0.
        || snow.event_id() == 0
        || snow.lower_mass().is_some()
        || snow.lower_enthalpy().is_some()
        || snow.upper_enthalpy().as_j_m2() != 0.
        || ![25., 150.].contains(&snow.layer().density_kg_m3)
        || snow.layer().temperature_c != 0.
        || snow.layer().cold_content_j_m2 != 0.
        || snow.layer().liquid_water_m != 0.
        || snow.layer().refrozen_liquid_m != 0.
        || snow.layer().settle_day_count != 1800. / 86_400.
        || (snow.layer().mass_swe_m * 1000. - snow.upper_mass().as_kg_m2()).abs() > 1e-9
        || snow.layer().thickness_m != snow.upper_mass().as_kg_m2() / snow.layer().density_kg_m3
        || owner.last_end_time_s != Some(3600.)
        || owner
            .binding
            .as_ref()
            .is_none_or(|x| x.provider_id != provider || x.area_id != area)
        || request.interval.interval.provider_id != provider
        || request.interval.interval.area_id != area
        || b.provider_id != provider
        || b.area_id != area
        || request.interval.start_time_s != 3600.
        || request.interval.duration_s != 1800.
        || f.rain_kg_m2_s != 0.
        || f.ground_snow_kg_m2 != 0.
        || f.terminal_packet
        || b.pai != 0.
        || !b.neutral
        || b.canopy_provider_id.is_some()
        || b.pressure_pa != 82_054.193_75
        || b.wind_m_s != (-2.300_000_000_000_000_3_f64).hypot(-1.98)
        || b.reference_height_m != 10.
        || b.displacement_m != 0.
        || b.momentum_roughness_m != 0.01
        || b.ground_roughness_m != 0.01
        || [b.vis_albedo, b.nir_albedo, b.emissivity] != [0.10, 0.18, 0.96]
        || f.boundary_temperature.as_kelvin() != 297.8
        || f.specific_humidity_kg_kg != 0.005_398_735_068_664_551_5
        || [
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
        ] != [81.416, 55.016, 118.192, 27.024, 327.4]
    {
        return Err(NativeGroundError::Invalid("resolved collapse lineage"));
    }
    validate_pretrial(&owner.state, &owner.parameters, b, f)?;
    Ok(())
}

fn melting_store(
    deposit: &NativeGroundDrySnow,
    final_ice: f64,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    let density = deposit.layer().density_kg_m3;
    let layer = DirectSnowLayerState::new(
        final_ice / 1000.0,
        final_ice / density,
        density,
        1800.0 / 86_400.0,
    )
    .with_stage3_thermal_liquid_state(0.0, 0.0, 0.0, 0.0);
    let readback = layer.mass_swe_m * 1000.0;
    if !density.is_finite()
        || density <= 0.
        || !final_ice.is_finite()
        || final_ice <= 0.0
        || (readback - final_ice).abs() > 1e-9
    {
        return Err(NativeGroundError::Conservation("resolved snow partition"));
    }
    let refreshed = NativeGroundDrySnow {
        event_id: deposit.event_id,
        source: deposit.source.clone(),
        receipt: deposit.receipt.clone(),
        layer,
        upper_mass: mass(final_ice)?,
        upper_enthalpy: energy(0.0)?,
        lower_mass: None,
        lower_enthalpy: None,
    };
    Ok(refreshed)
}

// Compare the live column endpoints against only external transfers. Snow
// conduction, resolved drainage and terminal melt are internal to this column.
fn close_collapse(
    pre: &NativeGroundState,
    initial_ice: f64,
    prefix: &NativeGroundResolvedReport,
    bare: &NativeGroundRunReport,
) -> Result<(), NativeGroundError> {
    let post = &bare.poststate;
    let r = &bare.receipt;
    let l = &r.ledger;
    let mut dh = post.litter.enthalpy.as_j_m2() - pre.litter.enthalpy.as_j_m2();
    let mut dm = post.litter.total_water.as_kg_m2() - pre.litter.total_water.as_kg_m2();
    for (after, before) in post.soil.iter().zip(&pre.soil) {
        dh += after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
        dm += after.total_water.as_kg_m2() - before.total_water.as_kg_m2();
    }
    let heat = prefix.snow_sw.as_j_m2()
        + prefix.snow_lw.as_j_m2()
        + prefix.snow_sensible.as_j_m2()
        + prefix.snow_vapor.as_j_m2()
        + prefix.litter_sw.as_j_m2()
        + prefix.litter_lw.as_j_m2()
        + prefix.litter_sensible.as_j_m2()
        + prefix.litter_vapor.as_j_m2()
        + r.q_sw
        + r.q_lw
        - r.sensible
        + l.vapor_energy_in
        - l.vapor_energy_out
        - l.drain_energy_out;
    let water =
        initial_ice + prefix.condensation.as_kg_m2() + prefix.litter_condensation.as_kg_m2()
            - prefix.litter_evaporation.as_kg_m2()
            + l.liquid_in
            - l.liquid_out
            + l.ice_in
            - l.ice_out
            - l.drain_mass_out;
    if !((dh - heat).abs() <= 1e-6 && (dm - water).abs() <= 1e-9) {
        return Err(NativeGroundError::Conservation("resolved collapse column"));
    }
    Ok(())
}

fn begin_resolved(
    cover: &SnowCoverState,
    deposit: &NativeGroundDrySnow,
    input: &NativeGroundResolvedRequest,
) -> Result<super::SnowCoverProposal, NativeGroundError> {
    begin_cover_clock(
        cover,
        SnowCoverStartObservation {
            representation: SnowRepresentation::ResolvedIceLiquid,
            snow: SnowMassKgM2::new(
                deposit.upper_mass().as_kg_m2()
                    + deposit.lower_mass().map_or(0., AreaMass::as_kg_m2),
            )
            .map_err(|_| NativeGroundError::Invalid("resolved snow mass"))?,
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("resolved snow snowfall"))?,
            snowfall_id: input.source.clone(),
        },
        input.event_id,
    )
    .map_err(|_| NativeGroundError::Invalid("resolved snow cover"))
}

fn finish_resolved(
    proposal: &super::SnowCoverProposal,
    input: &NativeGroundResolvedRequest,
    report: &NativeGroundResolvedReport,
    final_ice: f64,
) -> Result<super::SnowCoverCandidate, NativeGroundError> {
    let final_snow = SnowMassKgM2::new(final_ice)
        .map_err(|_| NativeGroundError::Invalid("resolved snow final mass"))?;
    let frost = SnowMassKgM2::new(report.frost.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow frost"))?;
    let condensation = SnowMassKgM2::new(report.condensation.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow condensation"))?;
    let drainage = SnowMassKgM2::new(report.drainage.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow drainage"))?;
    complete_cover_clock(
        proposal,
        SnowCoverMaterialObservation {
            proposal_id: input.event_id,
            end_representation: if final_ice == 0. {
                SnowRepresentation::Absent
            } else {
                SnowRepresentation::ResolvedIceLiquid
            },
            end_snow: final_snow,
            current_drainage: drainage,
            snowfall_id: input.source.clone(),
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("resolved snow snowfall"))?,
            history_receipts: vec![
                SnowHistoryReceipt {
                    kind: SnowHistoryKind::Frost,
                    amount: frost,
                    process_representation: SnowRepresentation::ResolvedIceLiquid,
                    identity: super::SnowReceiptIdentity {
                        clock: input.source.clock.clone(),
                        receipt_id: format!("{}:frost", input.source.receipt_id),
                    },
                },
                SnowHistoryReceipt {
                    kind: SnowHistoryKind::Condensation,
                    amount: condensation,
                    process_representation: SnowRepresentation::ResolvedIceLiquid,
                    identity: super::SnowReceiptIdentity {
                        clock: input.source.clock.clone(),
                        receipt_id: format!("{}:condensation", input.source.receipt_id),
                    },
                },
            ],
        },
    )
    .map_err(|_| NativeGroundError::Invalid("resolved snow cover"))
}

/// One sealed May half-hour before the enclosing hydraulic transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMayClock {
    pub ordinal: u64,
    pub report: NativeGroundNightReport,
    pub snow: NativeGroundDrySnow,
    pub cover: SnowCoverState,
    pub state: NativeGroundState,
}

/// Ordinary-V2 record for one generic cold source clock.  It is a complete
/// immutable transaction detail: the actual joined owner state before and
/// after elapsed exchange, the sealed clock identity, and the ground receipt.
/// In particular, a bare clock has no fabricated snow ledger: `pre_snow` is
/// absent and `post_snow` becomes present only after an endpoint arrival.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundGenericColdClock {
    pub identity: NativeGroundGenericColdClockIdentity,
    pub(crate) pre_ground: NativeGroundState,
    pub(crate) post_ground: NativeGroundState,
    // These are captured beside the accepted thermal endpoints.  A daily
    // renderer must never inverse-project phases from an evolved state.
    pub(crate) pre_ground_phase: Vec<NativeGroundSoilPhase>,
    pub(crate) post_ground_phase: Vec<NativeGroundSoilPhase>,
    pub(crate) request: NativeGroundRunRequest,
    pub(crate) pre_snow: Option<NativeGroundDrySnow>,
    pub(crate) post_snow: Option<NativeGroundDrySnow>,
    pub(crate) pre_cover: SnowCoverState,
    pub(crate) post_cover: SnowCoverState,
    pub(crate) ground_receipt: NativeGroundReceipt,
    pub(crate) radiation: Option<NativeGroundRadiationCustody>,
    // Retained transitional views for existing caller/test access; all are
    // exact aliases of the detailed fields above, never reconstructed.
    pub(crate) clock: SnowCoverState,
    pub(crate) report: Option<NativeGroundNightReport>,
    pub(crate) phase: Option<NativeGroundPhaseReport>,
    /// R58's owned raw phase history; this is deliberately distinct from the
    /// pre-existing lossy `phase` diagnostic view.
    pub(crate) litter_phase: Option<Box<solver::LitterPhaseOutcome>>,
    /// Present only for the V4 common-node continuation.  Its absence is
    /// authoritative for historic V1/V2/V3 clock records.
    pub(crate) common_node: Option<NativeGroundCommonNodeReport>,
    pub(crate) history_receipts: Vec<SnowHistoryReceipt>,
    pub(crate) bare: Option<NativeGroundRunReport>,
    pub(crate) snow: Option<NativeGroundDrySnow>,
    pub(crate) state: NativeGroundState,
}

impl NativeGroundGenericColdClock {
    /// Returns immutable Revision-58 publication custody; never a solver selector.
    #[must_use]
    pub fn litter_phase_history_json(&self) -> Option<Value> {
        litter_phase_history_json(self)
    }

    /// True only when this accepted clock retains Revision-58 history custody.
    #[must_use]
    pub const fn has_litter_phase_history(&self) -> bool {
        self.litter_phase.is_some()
    }

    #[must_use]
    pub const fn identity(&self) -> &NativeGroundGenericColdClockIdentity {
        &self.identity
    }
    #[must_use]
    pub const fn pre_ground(&self) -> &NativeGroundState {
        &self.pre_ground
    }
    #[must_use]
    pub const fn post_ground(&self) -> &NativeGroundState {
        &self.post_ground
    }
    #[must_use]
    pub fn pre_ground_phases(&self) -> &[NativeGroundSoilPhase] {
        &self.pre_ground_phase
    }
    #[must_use]
    pub fn post_ground_phases(&self) -> &[NativeGroundSoilPhase] {
        &self.post_ground_phase
    }
    #[must_use]
    pub const fn request(&self) -> &NativeGroundRunRequest {
        &self.request
    }
    #[must_use]
    pub const fn pre_snow(&self) -> Option<&NativeGroundDrySnow> {
        self.pre_snow.as_ref()
    }
    #[must_use]
    pub const fn post_snow(&self) -> Option<&NativeGroundDrySnow> {
        self.post_snow.as_ref()
    }
    #[must_use]
    pub const fn pre_cover(&self) -> &SnowCoverState {
        &self.pre_cover
    }
    #[must_use]
    pub const fn post_cover(&self) -> &SnowCoverState {
        &self.post_cover
    }
    #[must_use]
    pub const fn ground_receipt(&self) -> &NativeGroundReceipt {
        &self.ground_receipt
    }
    #[must_use]
    pub const fn radiation(&self) -> Option<&NativeGroundRadiationCustody> {
        self.radiation.as_ref()
    }
    #[must_use]
    pub const fn report(&self) -> Option<&NativeGroundNightReport> {
        self.report.as_ref()
    }
    #[must_use]
    pub const fn phase(&self) -> Option<&NativeGroundPhaseReport> {
        self.phase.as_ref()
    }
    #[must_use]
    pub const fn common_node(&self) -> Option<&NativeGroundCommonNodeReport> {
        self.common_node.as_ref()
    }
    #[must_use]
    pub fn history_receipts(&self) -> &[SnowHistoryReceipt] {
        &self.history_receipts
    }
}

/// Lossless Revision-58 history projection. The typed energy reducer is the
/// sole consumer; ordinary ground and snow records retain their pre-existing
/// canonical projections while this carries the distinct physical-H lineage.
pub(crate) fn litter_phase_history_json(clock: &NativeGroundGenericColdClock) -> Option<Value> {
    let outcome = clock.litter_phase.as_deref()?;
    let snapshot = |s: &solver::LitterPhaseOwnerSnapshot| {
        let capacity = match s.litter.capacity_state {
            super::NativeGroundCapacityState::Free => "Free",
            super::NativeGroundCapacityState::CapacityActive => "CapacityActive",
        };
        json!({
            "litter":{"total_kg_m2":s.litter.total_kg_m2,"liquid_kg_m2":s.litter.liquid_kg_m2,"ice_kg_m2":s.litter.ice_kg_m2,"caloric_enthalpy_j_m2":s.litter.caloric_enthalpy_j_m2,"physical_enthalpy_j_m2":s.litter.physical_enthalpy_j_m2,"temperature_k":s.litter.temperature_k,"capacity_state":capacity},
            "snow":{"mass_kg_m2":s.snow.mass_kg_m2,"enthalpy_j_m2":s.snow.enthalpy_j_m2,"temperature_k":s.snow.temperature_k,"age_days":s.snow.age_days},
            "soil":s.soil.iter().map(|x|json!({"total_water_kg_m2":x.total_water_kg_m2,"enthalpy_j_m2":x.enthalpy_j_m2,"temperature_k":x.temperature_k,"liquid_kg_m2":x.liquid_kg_m2,"ice_kg_m2":x.ice_kg_m2})).collect::<Vec<_>>(),
        })
    };
    let raw = |q: &[f64; 43], snow_sw: f64, litter_sw: f64, age: f64| {
        json!({
            "snow_frost_in_kg_m2":q[14],"snow_sublimation_out_kg_m2":q[15],"snow_vapor_energy_in_j_m2":q[20],"snow_vapor_energy_out_j_m2":q[21],"litter_liquid_vapor_in_kg_m2":q[16],"litter_liquid_vapor_out_kg_m2":q[17],"litter_liquid_vapor_energy_in_j_m2":q[22],"litter_liquid_vapor_energy_out_j_m2":q[23],"litter_ice_vapor_in_kg_m2":q[18],"litter_ice_vapor_out_kg_m2":q[19],"litter_ice_vapor_energy_in_j_m2":q[24],"litter_ice_vapor_energy_out_j_m2":q[25],"litter_gross_melt_kg_m2":q[41],"litter_gross_freeze_kg_m2":q[42],"snow_sw_j_m2":snow_sw,"snow_lw_j_m2":q[26],"snow_sensible_in_j_m2":q[28],"litter_sw_j_m2":litter_sw,"litter_lw_j_m2":q[27],"litter_sensible_in_j_m2":q[29],"litter_to_snow_j_m2":q[30],"soil_faces_down_j_m2":&q[31..41],"snow_age_increment_days":age
        })
    };
    let assertions = |a: &solver::LitterPhaseAssertions| {
        json!({
            "snow_mass_kg_m2":a.snow_mass_residual_kg_m2,"litter_mass_kg_m2":a.litter_mass_residual_kg_m2,"litter_liquid_kg_m2":a.litter_liquid_residual_kg_m2,"litter_ice_kg_m2":a.litter_ice_residual_kg_m2,"soil_water_kg_m2":a.soil_water_residual_kg_m2,"column_water_kg_m2":a.column_water_residual_kg_m2,"snow_energy_j_m2":a.snow_energy_residual_j_m2,"litter_physical_energy_j_m2":a.litter_physical_energy_residual_j_m2,"soil_energy_j_m2":a.soil_energy_residual_j_m2,"column_energy_j_m2":a.column_energy_residual_j_m2,"litter_caloric_projection_j_m2":a.litter_caloric_projection_j_m2,"snow_age_days":a.snow_age_residual_days
        })
    };
    let regime = |r| match r {
        solver::LitterPhaseRegime::Warm => "warm",
        solver::LitterPhaseRegime::Plateau => "plateau",
        solver::LitterPhaseRegime::UpperBoundary => "upper_boundary",
        solver::LitterPhaseRegime::LowerBoundary => "lower_boundary",
        solver::LitterPhaseRegime::Cold => "cold",
    };
    // Preserve a malformed producer witness as a malformed V7 object for the
    // typed reducer to reject; never erase a declared event during projection.
    let event = |kind: &str, value: &Option<(f64, [f64; 43])>| {
        value.as_ref().map(|(elapsed_s, _)| {
            let state = outcome
                .history
                .snapshots
                .iter()
                .find(|(time, _)| time.to_bits() == elapsed_s.to_bits());
            state.map_or(
                Value::Null,
                |(_, state)| json!({"kind":kind,"elapsed_s":elapsed_s,"state":snapshot(state)}),
            )
        })
    };
    let events = [
        event("upper", &outcome.event),
        event("lower", &outcome.lower_event),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let intervals = outcome.history.intervals.iter().enumerate().map(|(index, part)| {
        let start = outcome.history.snapshots.get(index);
        let end = outcome.history.snapshots.get(index.saturating_add(1));
        match (start, end) {
            (Some((_, start)), Some((_, end))) => json!({"phase":regime(part.regime),"start_elapsed_s":part.start_elapsed_s,"end_elapsed_s":part.end_elapsed_s,"start_state":snapshot(start),"end_state":snapshot(end),"raw":raw(&part.raw,part.snow_sw_j_m2,part.litter_sw_j_m2,part.snow_age_increment_days),"assertions":assertions(&part.assertions)}),
            _ => Value::Null,
        }
    }).collect::<Vec<_>>();
    let whole = &outcome.history.whole;
    Some(
        json!({"initial_regime":regime(outcome.history.initial_regime),"final_regime":regime(outcome.history.final_regime),"events":events,"intervals":intervals,"whole":{"start_state":snapshot(&whole.start_state),"end_state":snapshot(&whole.end_state),"raw":raw(&whole.raw,whole.snow_sw_j_m2,whole.litter_sw_j_m2,whole.snow_age_increment_days),"assertions":assertions(&whole.assertions)}}),
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRadiationCustody {
    geometry: ColdRadiationGeometry,
    clock_index: u8,
    lw_down_w_m2: f64,
    pre_carried_fraction: f64,
}

impl NativeGroundRadiationCustody {
    #[must_use]
    pub const fn geometry(&self) -> &ColdRadiationGeometry {
        &self.geometry
    }
    #[must_use]
    pub const fn clock_index(&self) -> u8 {
        self.clock_index
    }
    #[must_use]
    pub const fn lw_down_w_m2(&self) -> f64 {
        self.lw_down_w_m2
    }
    #[must_use]
    pub const fn pre_carried_fraction(&self) -> f64 {
        self.pre_carried_fraction
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NativeGroundRadiationInput {
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub utc_year: i32,
    pub utc_day_of_year: u16,
    pub utc_hour: u8,
}

/// Caller-validated identity allocation for one exact 1800-s cold source
/// clock.  These IDs are in the V2 global namespace, not date-derived IDs.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundGenericColdClockIdentity {
    /// Sealed admitted run binding for phase-history receipt identity only;
    /// it is deliberately not part of the public physical `ClockIdentity`.
    pub run_id: u64,
    pub thermal_interval_id: u64,
    pub cover_proposal_id: u64,
    pub clock: super::SnowCoverClockIdentity,
    pub endpoint: NativeGroundGenericColdEndpointSeal,
}

impl NativeGroundGenericColdClockIdentity {
    #[must_use]
    pub const fn thermal_interval_id(&self) -> u64 {
        self.thermal_interval_id
    }
    #[must_use]
    pub const fn cover_proposal_id(&self) -> u64 {
        self.cover_proposal_id
    }
    #[must_use]
    pub const fn clock(&self) -> &super::SnowCoverClockIdentity {
        &self.clock
    }
    #[must_use]
    pub const fn endpoint(&self) -> &NativeGroundGenericColdEndpointSeal {
        &self.endpoint
    }
}

/// One sealed dry-snow point receipt applied only after its clock's elapsed
/// exchange.  Its caloric receipt is copied verbatim into material custody.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundGenericColdEndpoint {
    pub event_id: u64,
    pub source: SnowReceiptIdentity,
    pub receipt: PrecipitationCaloricReceipt,
}

/// Sealed PC5 endpoint presence.  `Zero` is deliberately distinct from
/// `Null`: it advances the clock/receipt custody but has no material credit.
#[derive(Debug, Clone, PartialEq)]
pub enum NativeGroundGenericColdEndpointSeal {
    Null,
    Zero {
        event_id: u64,
        source: SnowReceiptIdentity,
    },
    // The admitted caloric receipt is substantially larger than the null and
    // zero endpoint identities. Keep the sealed material custody heap-owned
    // so the public endpoint discriminator remains compact without relaxing
    // any receipt or restore validation.
    Positive(Box<NativeGroundGenericColdEndpoint>),
}

impl NativeGroundGenericColdEndpointSeal {
    pub(crate) fn identity(&self) -> Option<(u64, &SnowReceiptIdentity)> {
        match self {
            Self::Null => None,
            Self::Zero { event_id, source } => Some((*event_id, source)),
            Self::Positive(value) => Some((value.event_id, &value.source)),
        }
    }
}

impl NativeGroundConsumer {
    /// Installs the single V2 cover cursor supplied at run admission.  A bare
    /// cursor is material custody too: later endpoint snowfall must not invent
    /// a cover/history owner from a calendar selector.
    pub fn install_generic_cold_cover(
        &mut self,
        cover: SnowCoverState,
    ) -> Result<(), NativeGroundError> {
        let clock = cover.next_clock();
        if self.generic_cold_cover.is_some()
            || self.occupied_snow_event.is_some()
            || clock.tile != 0
            || clock.provider != 0
            || cover.site().tile != 0
            || cover.site().provider != 0
            || clock.ordinal != 0
            || clock.exact_start_seconds != 0
            || clock.exact_end_seconds != 1800
        {
            return Err(NativeGroundError::Invalid(
                "generic cold cover installation",
            ));
        }
        self.generic_cold_cover = Some(cover);
        Ok(())
    }

    /// Propose both cold clocks behind one hourly hydraulic transaction.
    /// The live owner is never touched until Direct consumes the returned
    /// pending carrier, so an error in clock two is a complete rollback.
    #[allow(
        clippy::too_many_lines,
        clippy::needless_pass_by_value,
        clippy::float_cmp,
        clippy::cast_precision_loss,
        reason = "The two-clock proposal retains exact supplied identity, ordering, and rollback custody in one fail-closed transaction."
    )]
    pub(crate) fn propose_generic_cold_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
        clocks: [NativeGroundGenericColdClockIdentity; 2],
        radiation_input: NativeGroundRadiationInput,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundGenericColdClock; 2]), NativeGroundError>
    {
        let invalid = NativeGroundError::Invalid("generic cold hour custody");
        let requested_binding = super::NativeGroundBinding {
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        let ids = [
            clocks[0].thermal_interval_id,
            clocks[0].cover_proposal_id,
            clocks[1].thermal_interval_id,
            clocks[1].cover_proposal_id,
        ];
        let endpoint_ids = clocks
            .iter()
            .filter_map(|clock| {
                clock.endpoint.identity().map(|(event_id, source)| {
                    [
                        format!("event:{event_id}"),
                        format!("receipt:{}", source.receipt_id),
                    ]
                })
            })
            .flatten()
            .collect::<Vec<_>>();
        let fresh_bare = self.last.is_none()
            && self.last_end_time_s.is_none()
            && self.consumed_interval_ids.is_empty()
            && request.start_time_s == 0.
            && self.occupied_snow_event.is_none();
        if request.duration_s.to_bits() != 3600_f64.to_bits()
            || (self.last_end_time_s != Some(request.start_time_s) && !fresh_bare)
            || self
                .consumed_interval_ids
                .contains(&request.interval.interval_id)
            || self
                .binding
                .as_ref()
                .is_some_and(|binding| binding != &requested_binding)
            || request.boundary.provider_id != requested_binding.provider_id
            || request.boundary.area_id != requested_binding.area_id
            || rain.mass.as_kg_m2() != 0.
            || rain.enthalpy.as_j_m2() != 0.
            || ids.into_iter().any(|id| {
                id == 0
                    || id == request.interval.interval_id
                    || self.consumed_interval_ids.contains(&id)
            })
            || ids
                .iter()
                .enumerate()
                .any(|(index, id)| ids.iter().skip(index + 1).any(|other| other == id))
            || endpoint_ids.iter().enumerate().any(|(index, endpoint)| {
                endpoint_ids
                    .iter()
                    .skip(index + 1)
                    .any(|other| other == endpoint)
                    || self.generic_cold_endpoint_ids.contains(endpoint)
            })
            || clocks[0].clock.ordinal.checked_add(1) != Some(clocks[1].clock.ordinal)
            || clocks[0].clock.exact_end_seconds != clocks[1].clock.exact_start_seconds
            || clocks[0].clock.exact_start_seconds as f64 != request.start_time_s
            || clocks[1].clock.exact_end_seconds as f64 != request.start_time_s + request.duration_s
            || clocks.iter().any(|clock| {
                clock.clock.tile != 0
                    || clock.clock.provider != 0
                    || clock
                        .clock
                        .exact_end_seconds
                        .checked_sub(clock.clock.exact_start_seconds)
                        != Some(1800)
            })
        {
            return Err(invalid);
        }
        let geometry = prepare_cold_radiation_geometry(
            radiation_input.latitude_deg,
            radiation_input.longitude_deg,
            radiation_input.utc_year,
            radiation_input.utc_day_of_year,
            radiation_input.utc_hour,
            [
                request.forcing.sw_direct_vis_w_m2,
                request.forcing.sw_diffuse_vis_w_m2,
                request.forcing.sw_direct_nir_w_m2,
                request.forcing.sw_diffuse_nir_w_m2,
            ],
        )?;
        let mut candidate = self.clone();
        // The private owner is initially unbound in ordinary V2.  Seal the
        // checked request binding only on the speculative candidate so any
        // clock, solver, or hydraulic rejection leaves the live owner pristine.
        candidate.binding = Some(requested_binding);
        let first = candidate.generic_cold_clock(request, &clocks[0], &geometry, 0)?;
        let second = candidate.generic_cold_clock(request, &clocks[1], &geometry, 1)?;
        #[cfg(test)]
        let second = {
            let mut second = second;
            corrupt_second_generic_cold_receipt_for_rollback_test(&mut second);
            second
        };
        candidate.generic_cold_endpoint_ids.extend(endpoint_ids);
        let mut receipt = Self::generic_clock_receipt(&first);
        super::add(&mut receipt, &Self::generic_clock_receipt(&second));
        if first.common_node().is_some()
            || second.common_node().is_some()
            || first.litter_phase_history_json().is_some()
            || second.litter_phase_history_json().is_some()
        {
            for clock in [&first, &second] {
                if let Some(common) = clock.common_node() {
                    validate_common_node_owner_epoch(common, &self.parameters)?;
                    crate::native_energy_v4_typed::validate_thermal(clock, &self.parameters)?;
                } else if clock.litter_phase_history_json().is_some() {
                    crate::native_energy_v4_typed::validate_thermal(clock, &self.parameters)?;
                } else {
                    super::thermal_closure(
                        clock.pre_ground(),
                        clock.post_ground(),
                        &self.parameters,
                        clock.ground_receipt(),
                    )?;
                }
            }
        } else {
            super::thermal_closure(&self.state, &candidate.state, &self.parameters, &receipt)?;
        }
        let identity = NativeGroundIdentity {
            interval_id: request.interval.interval_id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        candidate.last = Some(identity.clone());
        candidate.consumed_interval_ids.insert(identity.interval_id);
        candidate.last_end_time_s = Some(request.start_time_s + request.duration_s);
        let poststate = candidate.state.clone();
        Ok((
            NativeGroundPendingHourly {
                consumer: candidate,
                report: NativeGroundRunReport {
                    receipt,
                    poststate,
                    trace: Vec::new(),
                },
                identity,
                request: request.clone(),
                rain: rain.clone(),
                source,
                capability: Arc::new(()),
            },
            [first, second],
        ))
    }

    fn generic_clock_receipt(clock: &NativeGroundGenericColdClock) -> NativeGroundReceipt {
        clock.ground_receipt.clone()
    }

    fn generic_occupied_receipt(
        report: &NativeGroundNightReport,
        litter_condensation_kg_m2: f64,
        litter_evaporation_kg_m2: f64,
        litter_condensation_energy_j_m2: f64,
        litter_evaporation_energy_j_m2: f64,
    ) -> Result<NativeGroundReceipt, NativeGroundError> {
        let zero = NativeGroundNightReport {
            snow_sw: energy(0.)?,
            snow_lw: energy(0.)?,
            snow_sensible: energy(0.)?,
            snow_vapor: energy(0.)?,
            litter_sw: energy(0.)?,
            litter_lw: energy(0.)?,
            litter_sensible: energy(0.)?,
            litter_to_snow: energy(0.)?,
            sublimation: mass(0.)?,
            frost: mass(0.)?,
            vapor_in: energy(0.)?,
            vapor_out: energy(0.)?,
            age_days: 0.,
            reversal_s: None,
            soil_faces: vec![energy(0.)?; report.soil_faces.len()],
            accepted_pairs: 0,
            rejected_pairs: 0,
        };
        let mut receipt = Self::occupied_receipt(report, &zero)?;
        receipt.ledger.liquid_in = litter_condensation_kg_m2;
        receipt.ledger.liquid_out = litter_evaporation_kg_m2;
        receipt.ledger.liquid_energy_in = litter_condensation_energy_j_m2;
        receipt.ledger.liquid_energy_out = litter_evaporation_energy_j_m2;
        receipt.ledger.vapor_energy_in = litter_condensation_energy_j_m2;
        receipt.ledger.vapor_energy_out = litter_evaporation_energy_j_m2;
        Ok(receipt)
    }

    /// Map the R58 raw phase-history fold once into the ordinary receipt.
    /// Its directional vapor and gross phase operands are never inferred from
    /// the snow report's endpoint fields.
    pub(super) fn generic_litter_phase_receipt(
        history: &solver::LitterPhaseOutcome,
    ) -> NativeGroundReceipt {
        let whole = &history.history.whole;
        let raw = whole.raw;
        let faces = raw[31..41].to_vec();
        let internal = faces[1..].to_vec();
        NativeGroundReceipt {
            energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
            q_sw: whole.litter_sw_j_m2,
            q_lw: raw[27],
            sensible: -raw[29],
            top_conduction: faces[0],
            internal_conduction: internal.clone(),
            top_litter_debit: faces[0],
            top_soil_credit: -faces[0],
            internal_owner_debits: internal.clone(),
            internal_receiver_credits: internal.iter().map(|value| -value).collect(),
            soil_melt: vec![0.; 10],
            soil_freeze: vec![0.; 10],
            snow_contact_out: raw[30],
            ledger: NativeGroundLedger {
                liquid_in: raw[16],
                liquid_out: raw[17],
                ice_in: raw[18],
                ice_out: raw[19],
                liquid_energy_in: raw[22],
                liquid_energy_out: raw[23],
                ice_energy_in: raw[24],
                ice_energy_out: raw[25],
                vapor_energy_in: raw[22] + raw[24],
                vapor_energy_out: raw[23] + raw[25],
                melt: raw[41],
                freeze: raw[42],
                ..NativeGroundLedger::default()
            },
            capacity_contacts: Vec::new(),
            accepted_steps: history.history.accepted_pairs,
            warm_zero_ice_witness: false,
        }
    }

    pub(super) fn generic_litter_phase_report(
        history: &solver::LitterPhaseOutcome,
    ) -> Result<NativeGroundNightReport, NativeGroundError> {
        let whole = &history.history.whole;
        let raw = whole.raw;
        Ok(NativeGroundNightReport {
            sublimation: mass(raw[15])?,
            frost: mass(raw[14])?,
            vapor_in: energy(raw[20])?,
            vapor_out: energy(raw[21])?,
            age_days: whole.end_state.snow.age_days,
            reversal_s: None,
            snow_sw: energy(whole.snow_sw_j_m2)?,
            snow_lw: energy(raw[26])?,
            snow_sensible: energy(raw[28])?,
            snow_vapor: energy(raw[20] - raw[21])?,
            litter_sw: energy(whole.litter_sw_j_m2)?,
            litter_lw: energy(raw[27])?,
            litter_sensible: energy(raw[29])?,
            litter_to_snow: energy(raw[30])?,
            soil_faces: raw[31..41]
                .iter()
                .copied()
                .map(energy)
                .collect::<Result<_, _>>()?,
            accepted_pairs: history.history.accepted_pairs,
            rejected_pairs: history.history.rejected_pairs,
        })
    }

    fn generic_phase_receipt(
        phase: &NativeGroundPhaseReport,
    ) -> Result<NativeGroundReceipt, NativeGroundError> {
        if phase.soil_faces_j_m2.len() != 10
            || !phase.drainage_kg_m2.is_finite()
            || !phase.drainage_enthalpy_j_m2.is_finite()
            || phase.drainage_kg_m2 < 0.
            || phase.drainage_enthalpy_j_m2.to_bits()
                != (super::LF * phase.drainage_kg_m2).to_bits()
        {
            return Err(NativeGroundError::Conservation("generic phase faces"));
        }
        let top = phase.soil_faces_j_m2[0];
        let internal = phase.soil_faces_j_m2[1..].to_vec();
        Ok(NativeGroundReceipt {
            energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
            q_sw: phase.litter_sw_j_m2,
            q_lw: phase.litter_lw_j_m2,
            sensible: -phase.litter_sensible_j_m2,
            top_conduction: top,
            internal_conduction: internal.clone(),
            top_litter_debit: top,
            top_soil_credit: -top,
            internal_owner_debits: internal.clone(),
            internal_receiver_credits: internal.iter().map(|value| -value).collect(),
            soil_melt: vec![0.; 10],
            soil_freeze: vec![0.; 10],
            snow_contact_out: phase.litter_to_snow_j_m2,
            ledger: NativeGroundLedger {
                liquid_in: phase.litter_condensation_kg_m2,
                liquid_out: phase.litter_evaporation_kg_m2,
                liquid_energy_in: phase.litter_condensation_energy_j_m2,
                liquid_energy_out: phase.litter_evaporation_energy_j_m2,
                vapor_energy_in: phase.litter_condensation_energy_j_m2,
                vapor_energy_out: phase.litter_evaporation_energy_j_m2,
                inward_snow_drain_mass: phase.drainage_kg_m2,
                inward_snow_drain_energy: phase.drainage_enthalpy_j_m2,
                ..NativeGroundLedger::default()
            },
            capacity_contacts: Vec::new(),
            accepted_steps: phase.accepted_pairs,
            warm_zero_ice_witness: false,
        })
    }

    /// Receipt for the finite-slab segment.  Its gross common-node integrals
    /// are the source of every term; endpoint stores are deliberately not
    /// used to reconstruct an exchange.
    fn generic_common_node_receipt(
        integrals: &CommonNodeIntegrals,
        _start: CommonNodeState,
        _end: CommonNodeState,
    ) -> Result<NativeGroundReceipt, NativeGroundError> {
        common_node_receipt_from_integrals(&NativeGroundCommonNodeIntegralsReport::from(*integrals))
    }

    fn generic_common_node_contact_receipt(
        projection: &NativeGroundCommonNodeContactProjection,
    ) -> NativeGroundReceipt {
        NativeGroundReceipt {
            energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
            snow_contact_out: projection.litter_to_snow_heat_j_m2,
            q_sw: 0.,
            q_lw: 0.,
            sensible: 0.,
            top_conduction: 0.,
            internal_conduction: vec![0.; 9],
            top_litter_debit: 0.,
            top_soil_credit: 0.,
            internal_owner_debits: vec![0.; 9],
            internal_receiver_credits: vec![0.; 9],
            soil_melt: vec![0.; 10],
            soil_freeze: vec![0.; 10],
            ledger: NativeGroundLedger {
                inward_snow_drain_mass: projection.snow_to_litter_melt_kg_m2,
                inward_snow_drain_energy: projection.meltwater_enthalpy_to_litter_j_m2,
                freeze: projection.litter_freeze_kg_m2,
                ..NativeGroundLedger::default()
            },
            capacity_contacts: Vec::new(),
            accepted_steps: 0,
            warm_zero_ice_witness: false,
        }
    }

    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        reason = "One cold clock owns its exact endpoint, thermal, cover, and receipt sequence."
    )]
    fn generic_cold_clock(
        &mut self,
        request: &NativeGroundRunRequest,
        identity: &NativeGroundGenericColdClockIdentity,
        geometry: &ColdRadiationGeometry,
        clock_index: u8,
    ) -> Result<NativeGroundGenericColdClock, NativeGroundError> {
        let invalid = NativeGroundError::Invalid("generic cold clock custody");
        let clock_shortwave = geometry
            .clock_shortwave_w_m2()
            .get(usize::from(clock_index))
            .copied()
            .ok_or_else(|| invalid.clone())?;
        let mut interval = request.clone();
        interval.interval.interval_id = identity.thermal_interval_id;
        interval.start_time_s = identity.clock.exact_start_seconds as f64;
        interval.duration_s = 1800.;
        [
            interval.forcing.sw_direct_vis_w_m2,
            interval.forcing.sw_diffuse_vis_w_m2,
            interval.forcing.sw_direct_nir_w_m2,
            interval.forcing.sw_diffuse_nir_w_m2,
        ] = clock_shortwave;
        if self.occupied_snow_event.is_none() {
            let cover = self
                .generic_cold_cover
                .clone()
                .ok_or_else(|| invalid.clone())?;
            let pre_ground = self.state.clone();
            if cover.next_clock() != &identity.clock {
                return Err(invalid);
            }
            let zero = SnowMassKgM2::new(0.).map_err(|_| invalid.clone())?;
            let (snowfall, snowfall_id) = match &identity.endpoint {
                NativeGroundGenericColdEndpointSeal::Positive(endpoint)
                    if endpoint.source.clock == identity.clock =>
                {
                    (
                        SnowMassKgM2::new(endpoint.receipt.mass().as_kg_m2())
                            .map_err(|_| invalid.clone())?,
                        endpoint.source.clone(),
                    )
                }
                NativeGroundGenericColdEndpointSeal::Positive(_)
                | NativeGroundGenericColdEndpointSeal::Zero { .. } => {
                    let (_, source) = identity
                        .endpoint
                        .identity()
                        .ok_or_else(|| invalid.clone())?;
                    if source.clock != identity.clock {
                        return Err(invalid);
                    }
                    (zero, source.clone())
                }
                NativeGroundGenericColdEndpointSeal::Null => (
                    zero,
                    SnowReceiptIdentity {
                        clock: identity.clock.clone(),
                        receipt_id: format!("cold:{}:zero", identity.clock.ordinal),
                    },
                ),
            };
            let proposal = begin_cover_clock_with_timing(
                &cover,
                SnowCoverStartObservation {
                    representation: SnowRepresentation::Absent,
                    snow: zero,
                    snowfall,
                    snowfall_id: snowfall_id.clone(),
                },
                identity.cover_proposal_id,
                SnowfallTiming::RightEndpoint,
            )
            .map_err(|_| invalid.clone())?;
            let mut inserted = Vec::new();
            let bare = self.consume_staged(&interval, &mut inserted)?;
            let snow = match &identity.endpoint {
                NativeGroundGenericColdEndpointSeal::Positive(endpoint) => {
                    super::generic_dry_snow_arrival_store(
                        endpoint.event_id,
                        &endpoint.source,
                        &endpoint.receipt,
                        100.,
                        &identity.clock,
                        proposal.f_pre_flux().get(),
                    )
                    .map(Some)?
                }
                NativeGroundGenericColdEndpointSeal::Null
                | NativeGroundGenericColdEndpointSeal::Zero { .. } => None,
            };
            let end_snow = SnowMassKgM2::new(
                snow.as_ref()
                    .map_or(0., |value| value.upper_mass().as_kg_m2()),
            )
            .map_err(|_| invalid.clone())?;
            let end_representation = if snow.is_some() {
                SnowRepresentation::ResolvedIceLiquid
            } else {
                SnowRepresentation::Absent
            };
            let next = complete_cover_clock_with_timing(
                &proposal,
                SnowCoverMaterialObservation {
                    proposal_id: identity.cover_proposal_id,
                    end_representation,
                    end_snow,
                    current_drainage: zero,
                    snowfall_id,
                    snowfall,
                    history_receipts: Vec::new(),
                },
                SnowfallTiming::RightEndpoint,
            )
            .map_err(|_| invalid.clone())?
            .state;
            self.generic_cold_cover = Some(next.clone());
            if let Some(snow) = &snow {
                self.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
                    snow: snow.clone(),
                    cover: next.clone(),
                    stage: OccupiedSnowStage::GenericCold,
                }));
            }
            self.consumed_interval_ids
                .insert(identity.cover_proposal_id);
            let pre_ground_phase =
                project_native_ground_soil_phases(&pre_ground, &self.parameters)?;
            let post_ground_phase =
                project_native_ground_soil_phases(&bare.poststate, &self.parameters)?;
            return Ok(NativeGroundGenericColdClock {
                identity: identity.clone(),
                pre_ground,
                post_ground: bare.poststate.clone(),
                pre_ground_phase,
                post_ground_phase,
                request: request.clone(),
                pre_snow: None,
                post_snow: snow.clone(),
                pre_cover: cover,
                post_cover: next.clone(),
                ground_receipt: bare.receipt.clone(),
                radiation: None,
                clock: next,
                report: None,
                phase: None,
                litter_phase: None,
                common_node: None,
                history_receipts: Vec::new(),
                bare: Some(bare.clone()),
                snow,
                state: bare.poststate,
            });
        }
        let event = self
            .occupied_snow_event
            .as_deref()
            .ok_or_else(|| invalid.clone())?;
        let carried_cover = self
            .generic_cold_cover
            .as_ref()
            .ok_or_else(|| invalid.clone())?;
        let pre_ground = self.state.clone();
        let pre_snow = event.snow.clone();
        let pre_cover = carried_cover.clone();
        let pre_carried_fraction = event.cover.fraction().get();
        if event.cover != *carried_cover || carried_cover.next_clock() != &identity.clock {
            return Err(invalid);
        }
        let zero = SnowMassKgM2::new(0.).map_err(|_| invalid.clone())?;
        let (snowfall, snowfall_id) = match &identity.endpoint {
            NativeGroundGenericColdEndpointSeal::Positive(endpoint)
                if endpoint.source.clock == identity.clock =>
            {
                (
                    SnowMassKgM2::new(endpoint.receipt.mass().as_kg_m2())
                        .map_err(|_| invalid.clone())?,
                    endpoint.source.clone(),
                )
            }
            NativeGroundGenericColdEndpointSeal::Positive(_)
            | NativeGroundGenericColdEndpointSeal::Zero { .. } => {
                let (_, source) = identity
                    .endpoint
                    .identity()
                    .ok_or_else(|| invalid.clone())?;
                if source.clock != identity.clock {
                    return Err(invalid);
                }
                (zero, source.clone())
            }
            NativeGroundGenericColdEndpointSeal::Null => (
                zero,
                SnowReceiptIdentity {
                    clock: identity.clock.clone(),
                    receipt_id: format!("cold:{}:zero", identity.clock.ordinal),
                },
            ),
        };
        let proposal = begin_cover_clock_with_timing(
            carried_cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(event.snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                snowfall,
                snowfall_id: snowfall_id.clone(),
            },
            identity.cover_proposal_id,
            SnowfallTiming::RightEndpoint,
        )
        .map_err(|_| invalid.clone())?;
        let cold = GenericColdClock::with_shortwave(
            event.cover.fraction().get(),
            interval.forcing.lw_down_w_m2,
            clock_shortwave,
            geometry.effective_cosine(),
        )
        .map_err(|_| invalid.clone())?;
        let (state, mass_end, heat_end, outcome) =
            cold.solve(self, &interval, &event.snow, event.cover.fraction().get())?;
        let (report, phase, litter_phase, ground_receipt, survivor_age) = match outcome {
            GenericColdOutcome::LitterPhaseV7(history) => {
                let report = Self::generic_litter_phase_report(&history)?;
                let receipt = Self::generic_litter_phase_receipt(&history);
                let survivor_age = history.history.whole.end_state.snow.age_days;
                (Some(report), None, Some(history), receipt, survivor_age)
            }
            GenericColdOutcome::Cold {
                report,
                litter_condensation_kg_m2,
                litter_evaporation_kg_m2,
                litter_condensation_energy_j_m2,
                litter_evaporation_energy_j_m2,
            } => {
                let receipt = Self::generic_occupied_receipt(
                    &report,
                    litter_condensation_kg_m2,
                    litter_evaporation_kg_m2,
                    litter_condensation_energy_j_m2,
                    litter_evaporation_energy_j_m2,
                )?;
                let age_days = report.age_days;
                (Some(report), None, None, receipt, age_days)
            }
            GenericColdOutcome::Phase(phase) => {
                let receipt = Self::generic_phase_receipt(&phase)?;
                (
                    None,
                    Some(phase.clone()),
                    None,
                    receipt,
                    phase.post_age_days,
                )
            }
            GenericColdOutcome::CommonNode {
                prefix_ground,
                contact_ground,
                contact_snow,
                contact,
                contact_projection,
                prefix_snow,
                prefix_litter_condensation_kg_m2,
                prefix_litter_evaporation_kg_m2,
                prefix_litter_condensation_energy_j_m2,
                prefix_litter_evaporation_energy_j_m2,
                post_ground,
                node,
                integrals,
                prefix_elapsed_s,
                common_elapsed_s,
                remainder_s,
            } => {
                // This branch is an all-or-nothing owner transaction.  The
                // original owner has not been touched; every mutation below
                // is on `candidate`, and a receiver failure is discarded by
                // returning before assignment to `self`.
                if node.snow_ice != 0. {
                    return Err(NativeGroundError::Unsupported(
                        "ordinary common-node surviving snow",
                    ));
                }
                if remainder_s < 0. || !remainder_s.is_finite() {
                    return Err(NativeGroundError::Conservation(
                        "ordinary common-node exhaustion",
                    ));
                }
                let elapsed = prefix_elapsed_s + common_elapsed_s;
                let bare_start = interval.start_time_s + elapsed;
                if !elapsed.is_finite()
                    || elapsed < 0.
                    || bare_start > interval.start_time_s + interval.duration_s
                    || (interval.start_time_s + interval.duration_s - bare_start - remainder_s)
                        .abs()
                        > 1e-6
                {
                    return Err(NativeGroundError::Conservation(
                        "ordinary common-node timing",
                    ));
                }
                let prefix_receipt = Self::generic_occupied_receipt(
                    &prefix_snow,
                    prefix_litter_condensation_kg_m2,
                    prefix_litter_evaporation_kg_m2,
                    prefix_litter_condensation_energy_j_m2,
                    prefix_litter_evaporation_energy_j_m2,
                )?;
                let common_receipt = Self::generic_common_node_receipt(&integrals, contact, node)?;
                let contact_receipt =
                    Self::generic_common_node_contact_receipt(&contact_projection);
                let mut receipt = prefix_receipt.clone();
                super::add(&mut receipt, &contact_receipt);
                super::add(&mut receipt, &common_receipt);

                let mut candidate = self.clone();
                // `post_ground` is the finite projection at exact S=0.  It
                // already contains the common enthalpy and the melt credit;
                // do not apply either a second contact projection or latent
                // debit while installing it.
                candidate.state = post_ground.clone();
                candidate.occupied_snow_event = None;
                candidate.last_end_time_s = Some(bare_start);
                let bare = if remainder_s == 0. {
                    None
                } else {
                    let mut remainder = interval.clone();
                    remainder.start_time_s = bare_start;
                    remainder.duration_s = remainder_s;
                    let report = candidate.consume(&remainder)?;
                    super::add(&mut receipt, &report.receipt);
                    Some(report)
                };
                let state = candidate.state.clone();
                let pre_ground_phase =
                    project_native_ground_soil_phases(&pre_ground, &self.parameters)?;
                let post_ground_phase =
                    project_native_ground_soil_phases(&state, &self.parameters)?;
                let snow = match &identity.endpoint {
                    NativeGroundGenericColdEndpointSeal::Positive(endpoint) => {
                        super::generic_dry_snow_arrival_store(
                            endpoint.event_id,
                            &endpoint.source,
                            &endpoint.receipt,
                            100.,
                            &identity.clock,
                            proposal.f_pre_flux().get(),
                        )
                        .map(Some)?
                    }
                    NativeGroundGenericColdEndpointSeal::Null
                    | NativeGroundGenericColdEndpointSeal::Zero { .. } => None,
                };
                let end_snow = SnowMassKgM2::new(
                    snow.as_ref()
                        .map_or(0., |value| value.upper_mass().as_kg_m2()),
                )
                .map_err(|_| invalid.clone())?;
                let end_representation = if snow.is_some() {
                    SnowRepresentation::ResolvedIceLiquid
                } else {
                    SnowRepresentation::Absent
                };
                // Retirement does not erase accepted snow-facing influx.
                // Consolidate the resolved-prefix frost and finite-slab ice
                // deposition into the one cover completion; litter refreeze
                // is intentionally not fabricated as snow history.
                let frost = prefix_snow.frost.as_kg_m2() + integrals.snow_ice_vapor_in;
                let mut history_receipts = Vec::new();
                if frost > 0. {
                    history_receipts.push(SnowHistoryReceipt {
                        kind: SnowHistoryKind::Frost,
                        amount: SnowMassKgM2::new(frost).map_err(|_| invalid.clone())?,
                        process_representation: SnowRepresentation::ResolvedIceLiquid,
                        identity: SnowReceiptIdentity {
                            clock: identity.clock.clone(),
                            receipt_id: format!("common-node:{}:frost", identity.clock.ordinal),
                        },
                    });
                }
                let cover = complete_cover_clock_with_timing(
                    &proposal,
                    SnowCoverMaterialObservation {
                        proposal_id: identity.cover_proposal_id,
                        end_representation,
                        end_snow,
                        // The cover owns the actual litter receipt, not just the
                        // finite-node portion: r19 contact melt and the accepted
                        // common-node melt both become next-clock drainage.
                        current_drainage: SnowMassKgM2::new(
                            contact_projection.snow_to_litter_melt_kg_m2 + integrals.melt,
                        )
                        .map_err(|_| invalid.clone())?,
                        snowfall_id,
                        snowfall,
                        history_receipts: history_receipts.clone(),
                    },
                    SnowfallTiming::RightEndpoint,
                )
                .map_err(|_| invalid.clone())?
                .state;
                candidate
                    .consumed_interval_ids
                    .extend([identity.thermal_interval_id, identity.cover_proposal_id]);
                candidate.generic_cold_cover = Some(cover.clone());
                if let Some(snow) = &snow {
                    candidate.occupied_snow_event =
                        Some(Box::new(super::NativeGroundOccupiedSnowEvent {
                            snow: snow.clone(),
                            cover: cover.clone(),
                            stage: OccupiedSnowStage::GenericCold,
                        }));
                }
                let (
                    basis_id,
                    basis_sha256,
                    basis_primitive_sha256,
                    basis_factor_sha256,
                    basis_source_sha256,
                ) = raw_optics::unresolved_basis_v4_identity();
                let prefix_ground_phase =
                    project_native_ground_soil_phases(&prefix_ground, &self.parameters)?;
                let contact_ground_phase =
                    project_native_ground_soil_phases(&contact_ground, &self.parameters)?;
                let common_ground_phase =
                    project_native_ground_soil_phases(&post_ground, &self.parameters)?;
                let bare_ground_phase = bare
                    .as_ref()
                    .map(|report| {
                        project_native_ground_soil_phases(&report.poststate, &self.parameters)
                    })
                    .transpose()?;
                let common_node = NativeGroundCommonNodeReport {
                    basis_id: basis_id.into(),
                    basis_sha256: basis_sha256.into(),
                    basis_primitive_sha256: basis_primitive_sha256.into(),
                    basis_factor_sha256: basis_factor_sha256.into(),
                    basis_source_sha256: basis_source_sha256.into(),
                    prefix_elapsed_s,
                    common_elapsed_s,
                    remainder_elapsed_s: remainder_s,
                    prefix_ground,
                    prefix_ground_phase,
                    prefix_receipt,
                    contact_ground,
                    contact_ground_phase,
                    contact_receipt,
                    common_ground: post_ground,
                    common_ground_phase,
                    common_receipt,
                    bare: bare.clone(),
                    bare_ground_phase,
                    prefix_snow: prefix_snow.clone(),
                    contact_snow,
                    contact: contact.into(),
                    common: node.into(),
                    integrals: integrals.into(),
                    contact_projection,
                };
                // All fallible work is complete.  Publish the fully advanced
                // candidate exactly once; every earlier return leaves the
                // enclosing speculative owner untouched.
                *self = candidate;
                return Ok(NativeGroundGenericColdClock {
                    identity: identity.clone(),
                    pre_ground,
                    post_ground: state.clone(),
                    pre_ground_phase,
                    post_ground_phase,
                    request: request.clone(),
                    pre_snow: Some(pre_snow),
                    post_snow: snow.clone(),
                    pre_cover,
                    post_cover: cover.clone(),
                    ground_receipt: receipt,
                    radiation: Some(NativeGroundRadiationCustody {
                        geometry: geometry.clone(),
                        clock_index,
                        lw_down_w_m2: interval.forcing.lw_down_w_m2,
                        pre_carried_fraction,
                    }),
                    clock: cover,
                    report: None,
                    phase: None,
                    litter_phase: None,
                    common_node: Some(common_node),
                    history_receipts,
                    bare,
                    snow,
                    state,
                });
            }
        };
        let survivor = Self::generic_cold_store(&event.snow, mass_end, heat_end, survivor_age)?;
        let snow = match &identity.endpoint {
            NativeGroundGenericColdEndpointSeal::Positive(endpoint) => {
                Self::generic_endpoint_mix(&survivor, endpoint, proposal.f_pre_flux().get())?
            }
            NativeGroundGenericColdEndpointSeal::Null
            | NativeGroundGenericColdEndpointSeal::Zero { .. } => survivor,
        };
        let mut history_receipts = Vec::new();
        let frost = phase.as_ref().map_or_else(
            || report.as_ref().map_or(0., |report| report.frost.as_kg_m2()),
            |phase| phase.frost_kg_m2,
        );
        let condensation = phase.as_ref().map_or(0., |phase| phase.condensation_kg_m2);
        if frost > 0. {
            history_receipts.push(SnowHistoryReceipt {
                kind: SnowHistoryKind::Frost,
                amount: SnowMassKgM2::new(frost).map_err(|_| invalid.clone())?,
                process_representation: SnowRepresentation::ResolvedIceLiquid,
                identity: SnowReceiptIdentity {
                    clock: identity.clock.clone(),
                    receipt_id: if phase.is_some() {
                        format!(
                            "phase-history:{}:{}:{}:{}:frost",
                            identity.run_id,
                            identity.clock.tile,
                            identity.clock.provider,
                            identity.clock.ordinal
                        )
                    } else {
                        format!("cold:{}:frost", identity.clock.ordinal)
                    },
                },
            });
        }
        if condensation > 0. {
            history_receipts.push(SnowHistoryReceipt {
                kind: SnowHistoryKind::Condensation,
                amount: SnowMassKgM2::new(condensation).map_err(|_| invalid.clone())?,
                process_representation: SnowRepresentation::ResolvedIceLiquid,
                identity: SnowReceiptIdentity {
                    clock: identity.clock.clone(),
                    receipt_id: format!(
                        "phase-history:{}:{}:{}:{}:condensation",
                        identity.run_id,
                        identity.clock.tile,
                        identity.clock.provider,
                        identity.clock.ordinal
                    ),
                },
            });
        }
        let cover = complete_cover_clock_with_timing(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: identity.cover_proposal_id,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                current_drainage: SnowMassKgM2::new(
                    phase.as_ref().map_or(0., |phase| phase.drainage_kg_m2),
                )
                .map_err(|_| invalid.clone())?,
                snowfall_id,
                snowfall,
                history_receipts: history_receipts.clone(),
            },
            SnowfallTiming::RightEndpoint,
        )
        .map_err(|_| invalid.clone())?
        .state;
        let pre_ground_phase = project_native_ground_soil_phases(&pre_ground, &self.parameters)?;
        let post_ground_phase = project_native_ground_soil_phases(&state, &self.parameters)?;
        let clock = NativeGroundGenericColdClock {
            identity: identity.clone(),
            pre_ground,
            post_ground: state.clone(),
            pre_ground_phase,
            post_ground_phase,
            request: request.clone(),
            pre_snow: Some(pre_snow),
            post_snow: Some(snow.clone()),
            pre_cover,
            post_cover: cover.clone(),
            ground_receipt,
            radiation: Some(NativeGroundRadiationCustody {
                geometry: geometry.clone(),
                clock_index,
                lw_down_w_m2: interval.forcing.lw_down_w_m2,
                pre_carried_fraction,
            }),
            clock: cover.clone(),
            report,
            phase,
            litter_phase,
            common_node: None,
            history_receipts: history_receipts.clone(),
            bare: None,
            snow: Some(snow.clone()),
            state: state.clone(),
        };
        // Reconstruct the cover transaction from the accepted source clock,
        // endpoint receipt, and retained raw history before exposing V7
        // custody.  This deliberately reuses the production RightEndpoint
        // constructors; it is not a second cover model.
        if clock.litter_phase.is_some() {
            validate_litter_phase_cover_checkpoint(&clock)?;
        }
        self.consumed_interval_ids
            .extend([identity.thermal_interval_id, identity.cover_proposal_id]);
        self.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            snow: snow.clone(),
            cover: cover.clone(),
            stage: OccupiedSnowStage::GenericCold,
        }));
        self.generic_cold_cover = Some(cover.clone());
        self.state = state;
        Ok(clock)
    }

    fn generic_cold_store(
        initial: &NativeGroundDrySnow,
        mass_end: f64,
        heat_end: f64,
        age_days: f64,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        let layer = generic_cold_snapshot_layer(mass_end, heat_end, age_days)?;
        Ok(NativeGroundDrySnow {
            layer,
            upper_mass: mass(mass_end)?,
            upper_enthalpy: energy(heat_end)?,
            ..initial.clone()
        })
    }

    fn generic_endpoint_mix(
        survivor: &NativeGroundDrySnow,
        endpoint: &NativeGroundGenericColdEndpoint,
        fraction: f64,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        // Use the same physical donor admission as bare arrival.  NP18
        // provenance is retained verbatim; only the legacy selector grammar
        // is deliberately inapplicable to ordinary V2 receipts.
        let _ = super::generic_dry_snow_arrival_store(
            endpoint.event_id,
            &endpoint.source,
            &endpoint.receipt,
            100.,
            &endpoint.source.clock,
            fraction,
        )?;
        let (final_mass, final_heat, layer) = generic_endpoint_snapshot_layer(
            survivor.upper_mass().as_kg_m2(),
            survivor.upper_enthalpy().as_j_m2(),
            survivor.layer().settle_day_count,
            endpoint.receipt.mass().as_kg_m2(),
            endpoint.receipt.enthalpy().as_j_m2(),
            fraction,
        )?;
        Ok(NativeGroundDrySnow {
            event_id: endpoint.event_id,
            source: endpoint.source.clone(),
            receipt: endpoint.receipt.clone(),
            layer,
            upper_mass: mass(final_mass)?,
            upper_enthalpy: energy(final_heat)?,
            lower_mass: None,
            lower_enthalpy: None,
        })
    }
}

/// Replays the accepted Revision-58 cover custody from its complete retained
/// pre-cover checkpoint.  The phase solver has already validated the raw
/// history; this boundary proves that its snow-facing frost receipt and the
/// sealed right-endpoint deposition produce the recorded next cover state.
///
/// This is deliberately a cover transaction reconstruction, not a snow
/// projection: the thermal survivor is represented by `post_snow`, while the
/// authenticated endpoint remains a `RightEndpoint` proposal operand.
pub struct LitterPhaseCoverReplay {
    pub pre_cover: SnowCoverState,
    pub post_cover: SnowCoverState,
    pub clock: super::SnowCoverClockIdentity,
    pub proposal_id: u64,
    pub pre_snow: SnowMassKgM2,
    pub post_snow: SnowMassKgM2,
    /// `None` is canonical null; `Some` retains both positive and zero source custody.
    pub endpoint: Option<(SnowReceiptIdentity, SnowMassKgM2)>,
    pub frost_kg_m2: f64,
}

pub fn replay_litter_phase_cover(
    input: &LitterPhaseCoverReplay,
) -> Result<Vec<SnowHistoryReceipt>, NativeGroundError> {
    let invalid = NativeGroundError::Invalid("litter phase cover custody");
    let zero = SnowMassKgM2::new(0.).map_err(|_| invalid.clone())?;
    let (snowfall_id, snowfall) = input.endpoint.clone().unwrap_or((
        SnowReceiptIdentity {
            clock: input.clock.clone(),
            receipt_id: format!("cold:{}:zero", input.clock.ordinal),
        },
        zero,
    ));
    if snowfall_id.clock != input.clock {
        return Err(invalid);
    }
    if input.pre_cover.next_clock() != &input.clock {
        return Err(invalid);
    }
    let f = input.pre_cover.fraction().get();
    let covered = input.pre_snow.get() / f;
    if !(f > 0. && f <= 0.1 && covered > 1. && covered <= 11.) {
        return Err(NativeGroundError::Unsupported("litter phase snow support"));
    }
    if !input.frost_kg_m2.is_finite() || input.frost_kg_m2 < 0. {
        return Err(NativeGroundError::Conservation(
            "litter phase frost custody",
        ));
    }
    let receipts = if input.frost_kg_m2 == 0. {
        Vec::new()
    } else {
        vec![SnowHistoryReceipt {
            kind: SnowHistoryKind::Frost,
            amount: SnowMassKgM2::new(input.frost_kg_m2).map_err(|_| invalid.clone())?,
            process_representation: SnowRepresentation::ResolvedIceLiquid,
            identity: SnowReceiptIdentity {
                clock: input.clock.clone(),
                receipt_id: format!("cold:{}:frost", input.clock.ordinal),
            },
        }]
    };
    let proposal = begin_cover_clock_with_timing(
        &input.pre_cover,
        SnowCoverStartObservation {
            representation: SnowRepresentation::ResolvedIceLiquid,
            snow: input.pre_snow,
            snowfall,
            snowfall_id: snowfall_id.clone(),
        },
        input.proposal_id,
        SnowfallTiming::RightEndpoint,
    )
    .map_err(|_| invalid.clone())?;
    let complete = complete_cover_clock_with_timing(
        &proposal,
        SnowCoverMaterialObservation {
            proposal_id: input.proposal_id,
            end_representation: SnowRepresentation::ResolvedIceLiquid,
            end_snow: input.post_snow,
            current_drainage: zero,
            snowfall_id,
            snowfall,
            history_receipts: receipts.clone(),
        },
        SnowfallTiming::RightEndpoint,
    )
    .map_err(|_| invalid.clone())?;
    let actual = complete
        .state
        .checkpoint_v1()
        .map_err(|_| invalid.clone())?;
    let expected = input
        .post_cover
        .checkpoint_v1()
        .map_err(|_| invalid.clone())?;
    if actual.version != expected.version
        || actual.tile != expected.tile
        || actual.provider != expected.provider
        || actual.clock_ordinal != expected.clock_ordinal
        || actual.exact_start_seconds != expected.exact_start_seconds
        || actual.exact_end_seconds != expected.exact_end_seconds
        || actual.regime != expected.regime
        || actual.fraction.to_bits() != expected.fraction.to_bits()
        || actual.history_kg_m2.to_bits() != expected.history_kg_m2.to_bits()
        || actual.prior_drainage_kg_m2.to_bits() != expected.prior_drainage_kg_m2.to_bits()
        || actual.shape_exponent.to_bits() != expected.shape_exponent.to_bits()
        || actual.sigma_topo_m.to_bits() != expected.sigma_topo_m.to_bits()
    {
        return Err(NativeGroundError::Conservation(
            "litter phase cover checkpoint",
        ));
    }
    Ok(receipts)
}

fn validate_litter_phase_cover_checkpoint(
    clock: &NativeGroundGenericColdClock,
) -> Result<(), NativeGroundError> {
    let history = clock
        .litter_phase
        .as_deref()
        .ok_or(NativeGroundError::Invalid("litter phase cover custody"))?;
    let endpoint = match &clock.identity.endpoint {
        NativeGroundGenericColdEndpointSeal::Null => None,
        NativeGroundGenericColdEndpointSeal::Zero { source, .. } => Some((
            source.clone(),
            SnowMassKgM2::new(0.)
                .map_err(|_| NativeGroundError::Invalid("litter phase cover custody"))?,
        )),
        NativeGroundGenericColdEndpointSeal::Positive(value)
            if value.source.clock == clock.identity.clock =>
        {
            Some((
                value.source.clone(),
                SnowMassKgM2::new(value.receipt.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("litter phase cover custody"))?,
            ))
        }
        NativeGroundGenericColdEndpointSeal::Positive(_) => {
            return Err(NativeGroundError::Invalid("litter phase cover custody"));
        }
    };
    let receipts = replay_litter_phase_cover(&LitterPhaseCoverReplay {
        pre_cover: clock.pre_cover().clone(),
        post_cover: clock.post_cover().clone(),
        clock: clock.identity.clock.clone(),
        proposal_id: clock.identity.cover_proposal_id,
        pre_snow: SnowMassKgM2::new(
            clock
                .pre_snow()
                .ok_or(NativeGroundError::Invalid("litter phase cover custody"))?
                .upper_mass()
                .as_kg_m2(),
        )
        .map_err(|_| NativeGroundError::Invalid("litter phase cover custody"))?,
        post_snow: SnowMassKgM2::new(
            clock
                .post_snow()
                .ok_or(NativeGroundError::Invalid("litter phase cover custody"))?
                .upper_mass()
                .as_kg_m2(),
        )
        .map_err(|_| NativeGroundError::Invalid("litter phase cover custody"))?,
        endpoint,
        frost_kg_m2: history.history.whole.raw[14],
    })?;
    if clock.history_receipts != receipts {
        return Err(NativeGroundError::Conservation(
            "litter phase frost receipt",
        ));
    }
    Ok(())
}

/// Checks the public physical result of the canonical generic endpoint mix.
/// Source/receipt provenance is deliberately admitted by the caller first.
#[allow(
    clippy::too_many_arguments,
    reason = "Closed snow readback compares the six published scalars against survivor and receipt operands."
)]
pub fn validate_generic_endpoint_snapshot(
    survivor_mass: f64,
    survivor_enthalpy: f64,
    survivor_age: f64,
    receipt_mass: f64,
    receipt_enthalpy: f64,
    fraction: f64,
    post_mass: f64,
    post_enthalpy: f64,
    post_temperature_k: f64,
    post_thickness_m: f64,
    post_density_kg_m3: f64,
    post_age: f64,
) -> Result<(), NativeGroundError> {
    let (mass, enthalpy, layer) = generic_endpoint_snapshot_layer(
        survivor_mass,
        survivor_enthalpy,
        survivor_age,
        receipt_mass,
        receipt_enthalpy,
        fraction,
    )?;
    if ![
        post_mass,
        post_enthalpy,
        post_temperature_k,
        post_thickness_m,
        post_density_kg_m3,
        post_age,
    ]
    .iter()
    .all(|value| value.is_finite())
        || post_mass.to_bits() != mass.to_bits()
        || post_enthalpy.to_bits() != enthalpy.to_bits()
        || post_temperature_k.to_bits() != (273.15 + layer.temperature_c).to_bits()
        || post_thickness_m.to_bits() != layer.thickness_m.to_bits()
        || post_density_kg_m3.to_bits() != layer.density_kg_m3.to_bits()
        || post_age.to_bits() != layer.settle_day_count.to_bits()
    {
        return Err(NativeGroundError::Conservation(
            "generic endpoint snow readback",
        ));
    }
    Ok(())
}

fn generic_endpoint_snapshot_layer(
    prior_mass: f64,
    prior_heat: f64,
    prior_age: f64,
    receipt_mass: f64,
    receipt_heat: f64,
    fraction: f64,
) -> Result<(f64, f64, DirectSnowLayerState), NativeGroundError> {
    let final_mass = prior_mass + receipt_mass;
    let final_heat = prior_heat + receipt_heat;
    let covered_mass = final_mass / fraction;
    if !(final_mass > 0. && final_heat <= 0. && covered_mass > 1.0 && covered_mass <= 11.0) {
        return Err(NativeGroundError::Unsupported(
            "generic endpoint snow support",
        ));
    }
    let age = prior_age * prior_mass / final_mass;
    let layer = DirectSnowLayerState::new(final_mass / 1000., final_mass / 100., 100., age)
        .with_stage3_thermal_liquid_state(final_heat / (2100. * final_mass), 0., -final_heat, 0.);
    Ok((final_mass, final_heat, layer))
}

/// Canonical one-volume dry-cold snapshot construction shared by production
/// generic-cold storage and public R58 history validation.  It has no source
/// or receipt provenance and therefore cannot fabricate an endpoint receipt.
pub fn validate_generic_cold_snapshot(
    mass_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
    age_days: f64,
) -> Result<(), NativeGroundError> {
    let _layer = generic_cold_snapshot_layer(mass_kg_m2, enthalpy_j_m2, age_days)?;
    // This is the same dimensional cold-content readback used by the one-volume
    // snapshot constructor, expressed through the published temperature.  Do
    // not introduce a Kelvin epsilon or a bitwise inverse fixed point.
    let reconstructed_enthalpy = 2100. * mass_kg_m2 * (temperature_k - 273.15);
    if !temperature_k.is_finite()
        || !(265.0..273.15).contains(&temperature_k)
        || !reconstructed_enthalpy.is_finite()
        || (reconstructed_enthalpy - enthalpy_j_m2).abs() > 1e-6
    {
        return Err(NativeGroundError::Conservation(
            "generic cold snow temperature",
        ));
    }
    Ok(())
}

fn generic_cold_snapshot_layer(
    mass_end: f64,
    heat_end: f64,
    age_days: f64,
) -> Result<DirectSnowLayerState, NativeGroundError> {
    if !mass_end.is_finite()
        || mass_end <= 0.
        || !heat_end.is_finite()
        || heat_end > 0.
        || !age_days.is_finite()
        || age_days < 0.
    {
        return Err(NativeGroundError::Conservation(
            "generic cold snow endpoint",
        ));
    }
    let layer = DirectSnowLayerState::new(mass_end / 1000., mass_end / 100., 100., age_days)
        .with_stage3_thermal_liquid_state(heat_end / (2100. * mass_end), 0., -heat_end, 0.);
    if (layer.mass_swe_m * 1000. - mass_end).abs() > 1e-9
        || (layer.cold_content_j_m2 + heat_end).abs() > 1e-6
    {
        return Err(NativeGroundError::Conservation(
            "generic cold snow readback",
        ));
    }
    Ok(layer)
}

// Deliberately corrupts only a completed second-clock receipt for the
// transaction rollback regression. It is test-only, thread-local, and runs
// after both physical solves; it can neither select nor supply physics.
#[cfg(test)]
thread_local! {
    static CORRUPT_SECOND_GENERIC_COLD_RECEIPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) struct CorruptSecondGenericColdReceiptForRollbackTest {
    prior: bool,
    not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}

#[cfg(test)]
impl CorruptSecondGenericColdReceiptForRollbackTest {
    pub(crate) fn new() -> Self {
        Self {
            prior: CORRUPT_SECOND_GENERIC_COLD_RECEIPT.with(|active| active.replace(true)),
            not_send: std::marker::PhantomData,
        }
    }
}

#[cfg(test)]
impl Drop for CorruptSecondGenericColdReceiptForRollbackTest {
    fn drop(&mut self) {
        CORRUPT_SECOND_GENERIC_COLD_RECEIPT.with(|active| active.set(self.prior));
    }
}

#[cfg(test)]
fn corrupt_second_generic_cold_receipt_for_rollback_test(clock: &mut NativeGroundGenericColdClock) {
    if CORRUPT_SECOND_GENERIC_COLD_RECEIPT.with(std::cell::Cell::get) {
        // A finite nonzero alias perturbation must be rejected by the existing
        // typed reducer; history, states, and physical rates remain untouched.
        clock.ground_receipt.q_lw += 1.;
    }
}

impl NativeGroundConsumer {
    /// Called only from the validated Direct point packet, after hour six.
    pub(crate) fn propose_may_dark_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        self.propose_may_cold_hour(request, rain, source, None)
    }

    pub(crate) fn propose_may_daylight_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
        deposit: &PrecipitationCaloricReceipt,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
            PrecipitationCaloricResult, VaporPressureProvenance, produce,
        };
        let hour = request.interval.interval_id;
        let invalid = NativeGroundError::Invalid(if hour == 13 {
            "May sunrise endpoint"
        } else {
            "May daylight endpoint"
        });
        let rate = match hour {
            13..=15 => 4e-7,
            16 => 2e-6,
            _ => return Err(invalid),
        };
        let clock = 2 * hour - 1;
        let end = hour * 3600;
        let event = 31 + 2 * (clock - 12);
        // Reconstruct the expected receipt at the public Direct trust boundary.
        // Matching provenance alone cannot authenticate the caloric operands.
        let q = request.forcing.specific_humidity_kg_kg;
        let expected = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: mass(rate * 3600.)?,
            air_temperature: request.forcing.boundary_temperature,
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(
                request.boundary.pressure_pa * q / (0.622 + 0.378 * q),
            )
            .map_err(|_| invalid.clone())?,
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "External e=PS*q/(0.622+0.378*q)",
                "NOAA flux handbook PSD-311v3 specific humidity",
                format!("GFS-sflux-20240501T00Z-f{hour:03}-RME-dry-endpoint"),
                format!("tile:1:provider:2:clock:{clock}:end:{end}:event:{event}:kg_m2_tile"),
                "Pa",
            )
            .map_err(|_| invalid.clone())?,
        })
        .map_err(|_| invalid.clone())?;
        if !matches!(expected, PrecipitationCaloricResult::Receipt(ref value) if value == deposit) {
            return Err(invalid);
        }
        self.propose_may_cold_hour(request, rain, source, Some(deposit))
    }

    fn propose_may_cold_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
        deposit: Option<&PrecipitationCaloricReceipt>,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        let id = request.interval.interval_id;
        let invalid = NativeGroundError::Invalid("May cold hour custody");
        let hour = u32::try_from(id).map_err(|_| invalid.clone())?;
        let binding = self.binding.as_ref().ok_or_else(|| invalid.clone())?;
        if !(7..=16).contains(&hour)
            || (hour >= 13) != deposit.is_some()
            || self.last.as_ref().is_none_or(|last| {
                last.interval_id != id - 1
                    || last.provider_id != request.interval.provider_id
                    || last.area_id != request.interval.area_id
            })
            || binding.provider_id != request.interval.provider_id
            || binding.area_id != request.interval.area_id
            || request.boundary.provider_id != binding.provider_id
            || request.boundary.area_id != binding.area_id
            || self.consumed_interval_ids.contains(&id)
            || self.last_end_time_s != Some(request.start_time_s)
            || request.start_time_s.to_bits() != (3600. * f64::from(hour - 1)).to_bits()
            || request.duration_s.to_bits() != 3600_f64.to_bits()
            || request.forcing.rain_kg_m2_s != 0.
            || request.forcing.ground_snow_kg_m2 != 0.
            || request.forcing.terminal_packet
            || rain.mass.as_kg_m2() != 0.
            || rain.enthalpy.as_j_m2() != 0.
        {
            return Err(invalid);
        }
        let mut candidate = self.clone();
        let first = candidate.cold_clock(request, 2 * hour - 2, None)?;
        let second = candidate.cold_clock(request, 2 * hour - 1, deposit)?;
        let receipt = Self::occupied_receipt(&first.report, &second.report)?;
        super::thermal_closure(&self.state, &candidate.state, &self.parameters, &receipt)?;
        let identity = NativeGroundIdentity {
            interval_id: id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        candidate.last = Some(identity.clone());
        candidate.consumed_interval_ids.insert(id);
        candidate.last_end_time_s = Some(request.start_time_s + request.duration_s);
        let poststate = candidate.state.clone();
        Ok((
            NativeGroundPendingHourly {
                consumer: candidate,
                report: NativeGroundRunReport {
                    receipt,
                    poststate,
                    trace: Vec::new(),
                },
                identity,
                request: request.clone(),
                rain: rain.clone(),
                source,
                capability: Arc::new(()),
            },
            [first, second],
        ))
    }

    fn cold_interval(
        &self,
        request: &NativeGroundRunRequest,
        k: u32,
    ) -> Result<
        (
            &super::NativeGroundOccupiedSnowEvent,
            NativeGroundRunRequest,
        ),
        NativeGroundError,
    > {
        let invalid = NativeGroundError::Invalid("May cold interval");
        let event = self
            .occupied_snow_event
            .as_deref()
            .ok_or_else(|| invalid.clone())?;
        let clock = event.cover.next_clock();
        let ordinal = u64::from(k);
        let interval_id = 30 + 2 * (ordinal - 12);
        let proposal_id = interval_id + 1;
        let expected = if k == 12 {
            OccupiedSnowStage::MaySix
        } else {
            OccupiedSnowStage::MayDark
        };
        let preceding_event = match ordinal {
            12..=25 => 29,
            26..=31 => 57 + 4 * ((ordinal - 26) / 2),
            _ => return Err(invalid),
        };
        if event.stage != expected
            || event.snow.event_id() != preceding_event
            || clock.ordinal != ordinal
            || clock.exact_start_seconds != ordinal * 1800
            || clock.exact_end_seconds != (ordinal + 1) * 1800
            || !self.consumed_interval_ids.contains(&(interval_id - 1))
            || self.consumed_interval_ids.contains(&interval_id)
            || self.consumed_interval_ids.contains(&proposal_id)
        {
            return Err(invalid);
        }
        let mut interval = request.clone();
        interval.interval.interval_id = interval_id;
        interval.start_time_s = f64::from(k) * 1800.;
        interval.duration_s = 1800.;
        if matches!(k, 24 | 25) {
            // The authenticated hourly energy has daylight support only in clock 25.
            let factor = if k == 24 { 0. } else { 2. };
            let f = &mut interval.forcing;
            f.sw_direct_vis_w_m2 *= factor;
            f.sw_diffuse_vis_w_m2 *= factor;
            f.sw_direct_nir_w_m2 *= factor;
            f.sw_diffuse_nir_w_m2 *= factor;
        }
        Ok((event, interval))
    }

    fn cold_clock(
        &mut self,
        request: &NativeGroundRunRequest,
        k: u32,
        deposit: Option<&PrecipitationCaloricReceipt>,
    ) -> Result<NativeGroundMayClock, NativeGroundError> {
        let invalid = NativeGroundError::Invalid("May cold cover clock");
        let (event, interval) = self.cold_interval(request, k)?;
        let clock = event.cover.next_clock();
        let ordinal = clock.ordinal;
        let interval_id = interval.interval.interval_id;
        let proposal_id = interval_id + 1;
        if matches!(ordinal, 25 | 27 | 29 | 31) != deposit.is_some() {
            return Err(invalid);
        }
        let zero = SnowMassKgM2::new(0.).map_err(|_| invalid.clone())?;
        let (receipt_id, snowfall) = match deposit {
            None => (format!("May-clock-{ordinal}-no-snowfall"), zero),
            Some(d) => (
                d.vapor_pressure_provenance().source_identity().to_owned(),
                SnowMassKgM2::new(d.mass().as_kg_m2()).map_err(|_| invalid.clone())?,
            ),
        };
        let id = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id,
        };
        let proposal = begin_cover_clock(
            &event.cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(event.snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                snowfall,
                snowfall_id: id.clone(),
            },
            proposal_id,
        )
        .map_err(|_| invalid.clone())?;
        let (state, m, h, report) =
            solver::may_cold_clock(self, &interval, &event.snow, event.cover.fraction().get())?;
        let survivor = Self::cold_store(&event.snow, ordinal, m, h, &report)?;
        let snow = if let Some(d) = deposit {
            Self::mix_may_endpoint(
                &event.snow,
                d,
                id.clone(),
                &report,
                m,
                m + d.mass().as_kg_m2(),
                h + d.enthalpy().as_j_m2(),
            )?
        } else {
            survivor
        };
        let mut history_receipts = Vec::new();
        if report.frost.as_kg_m2() > 0. {
            history_receipts.push(SnowHistoryReceipt {
                kind: SnowHistoryKind::Frost,
                amount: SnowMassKgM2::new(report.frost.as_kg_m2()).map_err(|_| invalid.clone())?,
                process_representation: SnowRepresentation::ResolvedIceLiquid,
                identity: SnowReceiptIdentity {
                    clock: clock.clone(),
                    receipt_id: format!("May-clock-{ordinal}-frost"),
                },
            });
        }
        let cover = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                current_drainage: zero,
                snowfall_id: id,
                snowfall,
                history_receipts,
            },
        )
        .map_err(|_| invalid)?
        .state;
        if !(4.0..=11.0).contains(&(snow.upper_mass().as_kg_m2() / cover.fraction().get())) {
            return Err(NativeGroundError::Unsupported("May covered mass"));
        }
        self.consumed_interval_ids
            .extend([interval_id, proposal_id]);
        self.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            snow: snow.clone(),
            cover: cover.clone(),
            stage: OccupiedSnowStage::MayDark,
        }));
        self.state = state.clone();
        Ok(NativeGroundMayClock {
            ordinal,
            report,
            snow,
            cover,
            state,
        })
    }

    fn cold_store(
        initial: &NativeGroundDrySnow,
        k: u64,
        m: f64,
        h: f64,
        r: &NativeGroundNightReport,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        let gain = r.frost.as_kg_m2();
        let loss = r.sublimation.as_kg_m2();
        let incoming = r.vapor_in.as_j_m2();
        let outgoing = r.vapor_out.as_j_m2();
        if (gain > 0.) != (18..=25).contains(&k)
            || (loss > 0.) != (k <= 18 || k >= 26)
            || gain < 0.
            || loss < 0.
            || (incoming > 0.) != (gain > 0.)
            || (outgoing > 0.) != (loss > 0.)
            || incoming < 0.
            || outgoing < 0.
            || r.reversal_s.is_some() != (k == 18)
            || r.reversal_s.is_some_and(|t| !(0.0..1800.).contains(&t))
            || !r.age_days.is_finite()
            || r.age_days < 0.
        {
            return Err(NativeGroundError::Unsupported("May cold vapor trajectory"));
        }
        let density = initial.layer().density_kg_m3;
        let layer = DirectSnowLayerState::new(m / 1000., m / density, density, r.age_days)
            .with_stage3_thermal_liquid_state(h / (2100. * m), 0., -h, 0.);
        let stored = layer.mass_swe_m * 1000.;
        if (stored - initial.upper_mass().as_kg_m2() - gain + loss).abs() > 1e-9
            || (stored * 2100. * layer.temperature_c - h).abs() > 1e-6
            || (layer.cold_content_j_m2 + h).abs() > 1e-6
            || (incoming - outgoing - r.snow_vapor.as_j_m2()).abs() > 1e-6
        {
            return Err(NativeGroundError::Conservation("May cold snow readback"));
        }
        Ok(NativeGroundDrySnow {
            layer,
            upper_mass: mass(m)?,
            upper_enthalpy: energy(h)?,
            ..initial.clone()
        })
    }
}

#[cfg(test)]
#[allow(
    clippy::items_after_test_module,
    reason = "the existing resolved owner implementation continues below this focused seam test module"
)]
mod generic_clock_tests {
    use super::*;
    use crate::snow_cover::{
        SnowCoverClockIdentity, SnowCoverSiteIdentity, SnowCoverSourceRegime, SnowFraction,
        SnowMassKgM2, SnowReceiptIdentity,
    };
    use crate::{
        NativeGroundBoundary, NativeGroundForcing, NativeGroundInterval,
        produce_rme_modeled_native_initial_column,
    };
    use openwepp_meteorology::precipitation_caloric::{
        ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
        PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
    };
    use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

    fn radiation_input() -> NativeGroundRadiationInput {
        NativeGroundRadiationInput {
            latitude_deg: 43.068_584_402_488_334,
            longitude_deg: 243.241_106_655_292_16,
            utc_year: 2024,
            utc_day_of_year: 122,
            utc_hour: 4,
        }
    }

    fn fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundDrySnow,
        f64,
    ) {
        let f = 0.02;
        let clock = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let source = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "generic-cold-test".into(),
        };
        let result = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.16).expect("supported covered mass"),
            air_temperature: TemperatureKelvin::try_new(270.).expect("cold snow air"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(321.).expect("vapor"),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "test",
                "test",
                source.receipt_id.clone(),
                "tile:0:provider:0:clock:0:end:1800:event:1:kg_m2_tile",
                "Pa",
            )
            .expect("provenance"),
        })
        .expect("caloric receipt");
        let PrecipitationCaloricResult::Receipt(receipt) = result else {
            panic!("dry snow must produce a receipt")
        };
        let snow = super::super::dry_snow_arrival_store(1, &source, &receipt, 100., &clock, f)
            .expect("canonical dry store");
        let column = produce_rme_modeled_native_initial_column().expect("modeled column");
        let owner = NativeGroundConsumer::new(
            column.provider().parameters().clone(),
            column.state().clone(),
        )
        .expect("valid owner");
        let interval = NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: 9_999,
                provider_id: "provider:0".into(),
                area_id: "tile:0".into(),
            },
            start_time_s: 1_234_567.,
            duration_s: 1800.,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(271.8).expect("air"),
                specific_humidity_kg_kg: 0.002_776_960_001,
                sw_direct_vis_w_m2: 0.,
                sw_diffuse_vis_w_m2: 0.,
                sw_direct_nir_w_m2: 0.,
                sw_diffuse_nir_w_m2: 0.,
                lw_down_w_m2: 213.7,
                rain_kg_m2_s: 0.,
                ground_snow_kg_m2: 0.,
                terminal_packet: false,
            },
            boundary: NativeGroundBoundary {
                provider_id: "provider:0".into(),
                area_id: "tile:0".into(),
                pai: 0.,
                canopy_provider_id: None,
                pressure_pa: 81_973.203_125,
                wind_m_s: 4.41_f64.hypot(-0.27),
                reference_height_m: 10.,
                displacement_m: 0.,
                momentum_roughness_m: 0.01,
                ground_roughness_m: 0.01,
                vis_albedo: 0.10,
                nir_albedo: 0.18,
                emissivity: 0.96,
                neutral: true,
            },
            trace: false,
        };
        (owner, interval, snow, f)
    }

    fn occupied_hour_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundHourlyRainReceipt,
        [NativeGroundGenericColdClockIdentity; 2],
    ) {
        let (mut owner, mut request, snow, f) = fixture();
        request.start_time_s = 0.;
        request.duration_s = 3600.;
        request.interval.interval_id = 9_999;
        let clock = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let cover = SnowCoverState::new(
            SnowFraction::new(f).expect("fraction"),
            SnowMassKgM2::new(snow.upper_mass().as_kg_m2()).expect("history"),
            SnowMassKgM2::new(0.).expect("drainage"),
            SnowCoverSiteIdentity {
                tile: 0,
                provider: 0,
                sigma_topo_m: 25.,
            },
            clock.clone(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("cover");
        owner.binding = Some(super::super::NativeGroundBinding {
            provider_id: "provider:0".into(),
            area_id: "tile:0".into(),
        });
        owner.last = Some(NativeGroundIdentity {
            interval_id: 9_998,
            provider_id: "provider:0".into(),
            area_id: "tile:0".into(),
        });
        owner.last_end_time_s = Some(0.);
        owner.consumed_interval_ids.insert(9_998);
        owner.occupied_snow_event = Some(Box::new(super::super::NativeGroundOccupiedSnowEvent {
            snow,
            cover,
            stage: super::super::OccupiedSnowStage::GenericCold,
        }));
        owner.generic_cold_cover = owner
            .occupied_snow_event
            .as_ref()
            .map(|event| event.cover.clone());
        let rain = NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(0.).expect("zero"),
            enthalpy: openwepp_unit_boundary::AreaEnergy::try_new(0.).expect("zero"),
            temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            receiver_lineage: "test".into(),
        };
        let clocks = [
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_001,
                cover_proposal_id: 10_002,
                clock,
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_003,
                cover_proposal_id: 10_004,
                clock: SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal: 1,
                    exact_start_seconds: 1800,
                    exact_end_seconds: 3600,
                },
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
        ];
        (owner, request, rain, clocks)
    }

    fn zero_endpoint(
        clock: &SnowCoverClockIdentity,
        event_id: u64,
    ) -> NativeGroundGenericColdEndpointSeal {
        NativeGroundGenericColdEndpointSeal::Zero {
            event_id,
            source: SnowReceiptIdentity {
                clock: clock.clone(),
                receipt_id: format!("zero-{event_id}"),
            },
        }
    }

    fn cover_replay_input(
        fraction: f64,
        pre_mass_kg_m2: f64,
        endpoint: Option<(SnowReceiptIdentity, SnowMassKgM2)>,
    ) -> LitterPhaseCoverReplay {
        let clock = SnowCoverClockIdentity {
            tile: 7,
            provider: 11,
            ordinal: 19,
            exact_start_seconds: 34_200,
            exact_end_seconds: 36_000,
        };
        let pre_snow = SnowMassKgM2::new(pre_mass_kg_m2).expect("test snow");
        let pre_cover = SnowCoverState::new(
            SnowFraction::new(fraction).expect("test fraction"),
            pre_snow,
            SnowMassKgM2::new(0.).expect("zero drainage"),
            SnowCoverSiteIdentity {
                tile: clock.tile,
                provider: clock.provider,
                sigma_topo_m: 25.,
            },
            clock.clone(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("test cover");
        let zero = SnowMassKgM2::new(0.).expect("zero snowfall");
        let (snowfall_id, snowfall) = endpoint.clone().unwrap_or((
            SnowReceiptIdentity {
                clock: clock.clone(),
                receipt_id: format!("cold:{}:zero", clock.ordinal),
            },
            zero,
        ));
        let proposal_id = 91;
        let proposal = begin_cover_clock_with_timing(
            &pre_cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: pre_snow,
                snowfall,
                snowfall_id: snowfall_id.clone(),
            },
            proposal_id,
            SnowfallTiming::RightEndpoint,
        )
        .expect("canonical cover proposal");
        let post_snow = SnowMassKgM2::new(pre_mass_kg_m2 + snowfall.get()).expect("post snow");
        let post_cover = complete_cover_clock_with_timing(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: post_snow,
                current_drainage: zero,
                snowfall_id,
                snowfall,
                history_receipts: Vec::new(),
            },
            SnowfallTiming::RightEndpoint,
        )
        .expect("canonical cover completion")
        .state;
        LitterPhaseCoverReplay {
            pre_cover,
            post_cover,
            clock,
            proposal_id,
            pre_snow,
            post_snow,
            endpoint,
            frost_kg_m2: 0.,
        }
    }

    fn cover_support_input(fraction: f64, pre_mass_kg_m2: f64) -> LitterPhaseCoverReplay {
        let clock = SnowCoverClockIdentity {
            tile: 7,
            provider: 11,
            ordinal: 19,
            exact_start_seconds: 34_200,
            exact_end_seconds: 36_000,
        };
        let pre_cover = SnowCoverState::new(
            SnowFraction::new(fraction).expect("test fraction"),
            SnowMassKgM2::new(0.).expect("zero history"),
            SnowMassKgM2::new(0.).expect("zero drainage"),
            SnowCoverSiteIdentity {
                tile: clock.tile,
                provider: clock.provider,
                sigma_topo_m: 25.,
            },
            clock.clone(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("support cover");
        let snow = SnowMassKgM2::new(pre_mass_kg_m2).expect("test snow");
        LitterPhaseCoverReplay {
            post_cover: pre_cover.clone(),
            pre_cover,
            clock,
            proposal_id: 91,
            pre_snow: snow,
            post_snow: snow,
            endpoint: None,
            frost_kg_m2: 0.,
        }
    }

    #[test]
    fn litter_phase_cold_snapshot_support_boundaries_are_exact() {
        let mass = 2.;
        let enthalpy = 2100. * mass * (265. - 273.15);
        assert!(validate_generic_cold_snapshot(mass, enthalpy, 265., 4.).is_ok());
        assert!(matches!(
            validate_generic_cold_snapshot(
                mass,
                2100. * mass * (f64::from_bits(265_f64.to_bits() - 1) - 273.15),
                f64::from_bits(265_f64.to_bits() - 1),
                4.
            ),
            Err(NativeGroundError::Conservation(
                "generic cold snow temperature"
            ))
        ));
        assert!(matches!(
            validate_generic_cold_snapshot(mass, 0., 273.15, 4.),
            Err(NativeGroundError::Conservation(
                "generic cold snow temperature"
            ))
        ));
    }

    #[test]
    fn litter_phase_cover_support_boundaries_use_the_typed_replay() {
        let control = cover_replay_input(0.1, 1.1, None);
        assert!(replay_litter_phase_cover(&control).is_ok());
        for input in [
            cover_support_input(0., 1.1),
            cover_support_input(f64::from_bits(0.1_f64.to_bits() + 1), 1.1),
            cover_support_input(0.1, 0.1),
            cover_support_input(0.1, 1.100_000_000_000_000_3),
        ] {
            assert!(matches!(
                replay_litter_phase_cover(&input),
                Err(NativeGroundError::Unsupported("litter phase snow support"))
            ));
        }
    }

    #[test]
    fn litter_phase_positive_and_zero_endpoint_replays_retain_survivor_custody() {
        let clock = SnowCoverClockIdentity {
            tile: 7,
            provider: 11,
            ordinal: 19,
            exact_start_seconds: 34_200,
            exact_end_seconds: 36_000,
        };
        let positive = Some((
            SnowReceiptIdentity {
                clock: clock.clone(),
                receipt_id: "actual-positive-endpoint".into(),
            },
            SnowMassKgM2::new(0.05).expect("positive endpoint"),
        ));
        let positive_input = cover_replay_input(0.1, 1., positive);
        assert!(replay_litter_phase_cover(&positive_input).is_ok());
        let survivor_mass = 1.;
        let survivor_enthalpy = -2_100.;
        let survivor_age = 4.;
        let receipt_mass = 0.05;
        let receipt_enthalpy = -105.;
        let post_mass = survivor_mass + receipt_mass;
        let post_enthalpy = survivor_enthalpy + receipt_enthalpy;
        let post_age = survivor_age * survivor_mass / post_mass;
        assert!(
            validate_generic_endpoint_snapshot(
                survivor_mass,
                survivor_enthalpy,
                survivor_age,
                receipt_mass,
                receipt_enthalpy,
                0.1,
                post_mass,
                post_enthalpy,
                272.15,
                post_mass / 100.,
                100.,
                post_age,
            )
            .is_ok()
        );
        assert!(post_age > 0., "positive endpoint is not a bare arrival");
        assert_ne!(post_age.to_bits(), survivor_age.to_bits());
        assert!(
            validate_generic_endpoint_snapshot(
                survivor_mass,
                survivor_enthalpy,
                survivor_age,
                receipt_mass,
                receipt_enthalpy,
                0.1,
                post_mass,
                post_enthalpy,
                272.15,
                post_mass / 100.,
                100.,
                post_age + 1.,
            )
            .is_err()
        );
        let zero = Some((
            SnowReceiptIdentity {
                clock,
                receipt_id: "actual-zero-endpoint".into(),
            },
            SnowMassKgM2::new(0.).expect("zero endpoint"),
        ));
        let zero_input = cover_replay_input(0.1, 1.1, zero);
        assert!(replay_litter_phase_cover(&zero_input).is_ok());
        assert_eq!(zero_input.pre_snow, zero_input.post_snow);
    }

    fn bare_hour_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundHourlyRainReceipt,
        [NativeGroundGenericColdClockIdentity; 2],
    ) {
        let (mut owner, mut request, _, _f) = fixture();
        request.start_time_s = 0.;
        request.duration_s = 3600.;
        owner
            .install_generic_cold_cover(
                SnowCoverState::new(
                    SnowFraction::new(0.).expect("fraction"),
                    SnowMassKgM2::new(0.).expect("snow"),
                    SnowMassKgM2::new(0.).expect("drainage"),
                    SnowCoverSiteIdentity {
                        tile: 0,
                        provider: 0,
                        sigma_topo_m: 25.,
                    },
                    SnowCoverClockIdentity {
                        tile: 0,
                        provider: 0,
                        ordinal: 0,
                        exact_start_seconds: 0,
                        exact_end_seconds: 1800,
                    },
                    SnowCoverSourceRegime::SelectedNonlakeNonurban,
                )
                .expect("bare cover"),
            )
            .expect("install bare cover");
        let rain = NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(0.).expect("zero"),
            enthalpy: openwepp_unit_boundary::AreaEnergy::try_new(0.).expect("zero"),
            temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            receiver_lineage: "test".into(),
        };
        let clocks = [
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_001,
                cover_proposal_id: 10_002,
                clock: SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal: 0,
                    exact_start_seconds: 0,
                    exact_end_seconds: 1800,
                },
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_003,
                cover_proposal_id: 10_004,
                clock: SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal: 1,
                    exact_start_seconds: 1800,
                    exact_end_seconds: 3600,
                },
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
        ];
        (owner, request, rain, clocks)
    }

    #[test]
    fn generic_bare_null_and_zero_endpoints_have_identical_physics_and_custody_shape() {
        let (null_owner, request, rain, null_clocks) = bare_hour_fixture();
        let mut zero_clocks = null_clocks.clone();
        zero_clocks[0].endpoint = zero_endpoint(&zero_clocks[0].clock, 401);
        zero_clocks[1].endpoint = zero_endpoint(&zero_clocks[1].clock, 402);
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        let (null_pending, null_records) = null_owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                source.clone(),
                null_clocks,
                radiation_input(),
            )
            .expect("bare null");
        let (zero_pending, zero_records) = null_owner
            .propose_generic_cold_hour(&request, &rain, source, zero_clocks, radiation_input())
            .expect("bare zero");
        assert_eq!(null_pending.consumer.state(), zero_pending.consumer.state());
        assert_eq!(null_pending.thermal_report(), zero_pending.thermal_report());
        for (null, zero) in null_records.iter().zip(zero_records.iter()) {
            assert_eq!(null.post_snow, zero.post_snow);
            assert_eq!(null.post_cover, zero.post_cover);
            assert_eq!(null.ground_receipt, zero.ground_receipt);
        }
        assert!(
            null_records
                .iter()
                .all(|record| record.pre_snow.is_none() && record.post_snow.is_none())
        );
        assert!(null_pending.consumer.generic_cold_endpoint_ids.is_empty());
        assert!(
            zero_pending
                .consumer
                .generic_cold_endpoint_ids
                .contains("event:401")
        );
        assert!(
            zero_pending
                .consumer
                .generic_cold_endpoint_ids
                .contains("receipt:zero-401")
        );
        assert_eq!(zero_records[0].identity.clock.ordinal, 0);
        assert_eq!(zero_records[1].identity.clock.ordinal, 1);
    }

    #[test]
    fn generic_bare_sunrise_assigns_shortwave_only_to_the_illuminated_half_clock() {
        let (owner, mut request, rain, clocks) = bare_hour_fixture();
        let before = owner.clone();
        request.forcing.sw_direct_vis_w_m2 = 1.;
        request.forcing.sw_diffuse_vis_w_m2 = 2.;
        request.forcing.sw_direct_nir_w_m2 = 3.;
        request.forcing.sw_diffuse_nir_w_m2 = 4.;
        let (_, records) = owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "source".into(),
                    tile_id: "tile:0".into(),
                    day_index: 0,
                },
                clocks,
                NativeGroundRadiationInput {
                    utc_hour: 12,
                    ..radiation_input()
                },
            )
            .expect("sunrise bare proposal");
        assert_eq!(owner, before, "proposal remains atomic");
        assert!(records.iter().all(|record| record.bare.is_some()));
        assert!(
            records
                .iter()
                .all(|record| record.request.interval.interval_id == 9_999)
        );
        assert!(records[0].ground_receipt.q_sw.abs() <= 1e-12);
        assert!((records[1].ground_receipt.q_sw - 30_384.).abs() <= 1e-9);
    }

    #[test]
    fn generic_bare_sunrise_second_clock_failure_rolls_back_proposal() {
        let (owner, mut request, rain, mut clocks) = bare_hour_fixture();
        let before = owner.clone();
        request.forcing.sw_direct_vis_w_m2 = 1.;
        request.forcing.sw_diffuse_vis_w_m2 = 2.;
        request.forcing.sw_direct_nir_w_m2 = 3.;
        request.forcing.sw_diffuse_nir_w_m2 = 4.;
        clocks[1].endpoint = NativeGroundGenericColdEndpointSeal::Positive(Box::new(
            NativeGroundGenericColdEndpoint {
                event_id: 77,
                source: SnowReceiptIdentity {
                    clock: clocks[0].clock.clone(),
                    receipt_id: "foreign-second-endpoint".into(),
                },
                receipt: fixture().2.receipt().clone(),
            },
        ));
        assert!(
            owner
                .propose_generic_cold_hour(
                    &request,
                    &rain,
                    NativeGroundDirectSourceIdentity {
                        source_id: "source".into(),
                        tile_id: "tile:0".into(),
                        day_index: 0,
                    },
                    clocks,
                    NativeGroundRadiationInput {
                        utc_hour: 12,
                        ..radiation_input()
                    },
                )
                .is_err()
        );
        assert_eq!(owner, before, "second-clock failure cannot mutate owner");
    }

    #[test]
    fn generic_null_and_zero_endpoints_have_identical_physics_but_distinct_custody() {
        let (null_owner, request, rain, null_clocks) = occupied_hour_fixture();
        let mut zero_clocks = null_clocks.clone();
        zero_clocks[0].endpoint = zero_endpoint(&zero_clocks[0].clock, 101);
        zero_clocks[1].endpoint = zero_endpoint(&zero_clocks[1].clock, 102);
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        let (null_pending, null_records) = null_owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                source.clone(),
                null_clocks,
                radiation_input(),
            )
            .expect("null endpoints");
        let (zero_pending, zero_records) = null_owner
            .propose_generic_cold_hour(&request, &rain, source, zero_clocks, radiation_input())
            .expect("zero endpoints");
        assert_eq!(null_pending.consumer.state(), zero_pending.consumer.state());
        assert_eq!(null_pending.thermal_report(), zero_pending.thermal_report());
        for (null, zero) in null_records.iter().zip(zero_records.iter()) {
            assert_eq!(null.pre_ground, zero.pre_ground);
            assert_eq!(null.post_ground, zero.post_ground);
            assert_eq!(null.pre_snow, zero.pre_snow);
            assert_eq!(null.post_snow, zero.post_snow);
            assert_eq!(null.pre_cover, zero.pre_cover);
            assert_eq!(null.post_cover, zero.post_cover);
            assert_eq!(null.ground_receipt, zero.ground_receipt);
            assert_eq!(null.report, zero.report);
        }
        assert!(matches!(
            null_records[0].identity.endpoint,
            NativeGroundGenericColdEndpointSeal::Null
        ));
        assert!(matches!(
            zero_records[0].identity.endpoint,
            NativeGroundGenericColdEndpointSeal::Zero { event_id: 101, .. }
        ));
        assert!(null_pending.consumer.generic_cold_endpoint_ids.is_empty());
        assert!(
            zero_pending
                .consumer
                .generic_cold_endpoint_ids
                .contains("event:101")
        );
        assert!(
            zero_pending
                .consumer
                .generic_cold_endpoint_ids
                .contains("receipt:zero-101")
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The rollback/retry matrix keeps all immutable-owner controls together."
    )]
    fn generic_zero_second_clock_fault_rolls_back_and_valid_retry_matches_control() {
        let (owner, request, rain, clocks) = occupied_hour_fixture();
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        let mut valid = clocks.clone();
        valid[0].endpoint = zero_endpoint(&valid[0].clock, 201);
        valid[1].endpoint = zero_endpoint(&valid[1].clock, 202);
        let mut malformed = valid.clone();
        malformed[1].endpoint = zero_endpoint(&malformed[0].clock, 202);
        let before = owner.clone();
        assert!(matches!(
            owner.propose_generic_cold_hour(
                &request,
                &rain,
                source.clone(),
                malformed,
                radiation_input()
            ),
            Err(NativeGroundError::Invalid("generic cold clock custody"))
        ));
        assert_eq!(owner, before);
        let (retry, retry_records) = owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                source.clone(),
                valid.clone(),
                radiation_input(),
            )
            .expect("valid retry");
        let (control, control_records) = before
            .propose_generic_cold_hour(&request, &rain, source, valid.clone(), radiation_input())
            .expect("uninterrupted control");
        assert_eq!(retry.consumer, control.consumer);
        assert_eq!(retry.thermal_report(), control.thermal_report());
        assert_eq!(retry_records, control_records);
        assert!(
            retry
                .consumer
                .generic_cold_endpoint_ids
                .contains("event:201")
        );
        assert!(
            retry
                .consumer
                .generic_cold_endpoint_ids
                .contains("event:202")
        );
        let mut next_request = request.clone();
        next_request.start_time_s = 3600.;
        next_request.interval.interval_id = 10_000;
        let next_clock0 = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 2,
            exact_start_seconds: 3600,
            exact_end_seconds: 5400,
        };
        let next_clock1 = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 3,
            exact_start_seconds: 5400,
            exact_end_seconds: 7200,
        };
        let mut replay = [
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 11_001,
                cover_proposal_id: 11_002,
                clock: next_clock0.clone(),
                endpoint: zero_endpoint(&next_clock0, 201),
            },
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 11_003,
                cover_proposal_id: 11_004,
                clock: next_clock1.clone(),
                endpoint: zero_endpoint(&next_clock1, 202),
            },
        ];
        let replay_result = retry.consumer.propose_generic_cold_hour(
            &next_request,
            &rain,
            NativeGroundDirectSourceIdentity {
                source_id: "source".into(),
                tile_id: "tile:0".into(),
                day_index: 0,
            },
            replay.clone(),
            NativeGroundRadiationInput {
                utc_hour: 5,
                ..radiation_input()
            },
        );
        assert!(
            matches!(
                replay_result,
                Err(NativeGroundError::Invalid("generic cold hour custody"))
            ),
            "replay result: {replay_result:?}"
        );
        replay[0].endpoint = zero_endpoint(&next_clock0, 301);
        replay[1].endpoint = zero_endpoint(&next_clock1, 302);
        assert!(
            retry
                .consumer
                .propose_generic_cold_hour(
                    &next_request,
                    &rain,
                    NativeGroundDirectSourceIdentity {
                        source_id: "source".into(),
                        tile_id: "tile:0".into(),
                        day_index: 0
                    },
                    replay,
                    NativeGroundRadiationInput {
                        utc_hour: 5,
                        ..radiation_input()
                    }
                )
                .is_ok()
        );
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "The occupied-clock custody test asserts exact retained source values."
    )]
    fn generic_two_clock_proposal_is_atomic_and_carries_cover() {
        let (owner, request, rain, clocks) = occupied_hour_fixture();
        let before = owner.clone();
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        let (pending, records) = owner
            .propose_generic_cold_hour(&request, &rain, source, clocks, radiation_input())
            .expect("two clocks");
        assert_eq!(owner, before, "proposal cannot mutate live owner");
        assert_eq!(records[0].identity.clock.ordinal, 0);
        assert_eq!(records[1].identity.clock.ordinal, 1);
        assert_eq!(records[0].pre_cover.next_clock().ordinal, 0);
        assert_eq!(records[0].post_cover.next_clock().ordinal, 1);
        assert_eq!(records[1].pre_cover, records[0].post_cover);
        assert_eq!(records[1].post_cover.next_clock().ordinal, 2);
        assert_eq!(records[1].pre_ground, records[0].post_ground);
        assert_eq!(records[1].post_ground, records[1].state);
        let radiation = records[0].radiation().expect("occupied radiation custody");
        assert_eq!(radiation.clock_index(), 0);
        assert_eq!(radiation.lw_down_w_m2(), request.forcing.lw_down_w_m2);
        assert_eq!(
            radiation.pre_carried_fraction(),
            records[0].pre_cover.fraction().get()
        );
        assert_eq!(radiation.geometry().hourly_shortwave_w_m2(), [0.; 4]);
        assert_eq!(pending.thermal_report().poststate, records[1].post_ground);
        assert_eq!(
            records[0].ground_receipt,
            NativeGroundConsumer::generic_occupied_receipt(
                records[0].report.as_ref().expect("report"),
                0.,
                0.,
                0.,
                0.
            )
            .expect("receipt")
        );
    }

    #[test]
    fn generic_phase_endpoint_keeps_drainage_history_and_post_endpoint_age_distinct() {
        let (mut owner, mut request, _rain, mut clocks) = occupied_hour_fixture();
        request.forcing.boundary_temperature = TemperatureKelvin::try_new(300.).expect("warm air");
        request.forcing.specific_humidity_kg_kg = 0.003;
        request.forcing.sw_direct_vis_w_m2 = 1_000.;
        let pre_snow = owner
            .occupied_snow_event
            .as_ref()
            .expect("occupied snow")
            .snow
            .clone();
        clocks[0].endpoint = NativeGroundGenericColdEndpointSeal::Positive(Box::new(
            NativeGroundGenericColdEndpoint {
                event_id: 91,
                source: pre_snow.source.clone(),
                receipt: pre_snow.receipt().clone(),
            },
        ));
        let geometry = prepare_cold_radiation_geometry(
            43.068_584_402_488_334,
            243.241_106_655_292_16,
            2024,
            122,
            12,
            [1_000., 0., 0., 0.],
        )
        .expect("geometry");
        let record = owner
            .generic_cold_clock(&request, &clocks[0], &geometry, 0)
            .expect("phase endpoint clock");
        let phase = record.phase().expect("phase carrier");
        assert_eq!(record.identity().run_id, 20_240_501);
        assert!(phase.drainage_kg_m2 > 0.);
        assert!(record.post_cover().prior_drainage().get() > 0.);
        assert!(record.post_cover().history().get() >= record.pre_cover().history().get());
        let post = record.post_snow().expect("post endpoint snow");
        assert!(post.upper_enthalpy().as_j_m2() < 0.);
        assert!(post.upper_mass().as_kg_m2() > phase.post_phase_mass_kg_m2);
        assert!(post.layer().settle_day_count < phase.post_age_days);
        for receipt in record.history_receipts() {
            let kind = match receipt.kind {
                SnowHistoryKind::Frost => "frost",
                SnowHistoryKind::Condensation => "condensation",
                SnowHistoryKind::CoveredRain => panic!("phase history excludes covered rain"),
            };
            assert_eq!(
                receipt.identity.receipt_id,
                format!(
                    "phase-history:20240501:{}:{}:{}:{kind}",
                    receipt.identity.clock.tile,
                    receipt.identity.clock.provider,
                    receipt.identity.clock.ordinal
                )
            );
            assert!(receipt.amount.get() > 0.);
        }
    }

    #[test]
    fn generic_two_clock_second_clock_failure_rolls_back_full_original_owner() {
        let (owner, request, rain, mut clocks) = occupied_hour_fixture();
        let before = owner.clone();
        // The first clock is valid and is evaluated in the cloned candidate.
        // Make only clock two's sealed endpoint foreign, so this cannot be
        // rejected by the hour-level preflight before clock one runs.
        clocks[1].endpoint = NativeGroundGenericColdEndpointSeal::Positive(Box::new(
            NativeGroundGenericColdEndpoint {
                event_id: 77,
                source: SnowReceiptIdentity {
                    clock: clocks[0].clock.clone(),
                    receipt_id: "foreign-second-endpoint".into(),
                },
                receipt: owner
                    .occupied_snow_event
                    .as_ref()
                    .expect("occupied")
                    .snow
                    .receipt()
                    .clone(),
            },
        ));
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        assert!(
            owner
                .propose_generic_cold_hour(&request, &rain, source, clocks, radiation_input())
                .is_err()
        );
        assert_eq!(owner, before);
    }

    #[test]
    fn occupied_generic_cold_positive_shortwave_reaches_optical_handoff() {
        let (owner, mut request, rain, clocks) = occupied_hour_fixture();
        request.forcing.sw_direct_vis_w_m2 = 7.250_038_311_685_556;
        request.forcing.sw_diffuse_vis_w_m2 = 32.971_220_909_912_844;
        request.forcing.sw_direct_nir_w_m2 = 23.514_125_529_704_29;
        request.forcing.sw_diffuse_nir_w_m2 = 29.648_274_029_753_253;
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                source,
                clocks,
                NativeGroundRadiationInput {
                    // UTC hour is explicitly supplied here; the fixture's
                    // clock identity alone is relative time. This May geometry
                    // illuminates both clocks, each receiving Q once.
                    utc_hour: 0,
                    ..radiation_input()
                },
            )
            .expect("positive ordinary GenericCold reaches the optical handoff");
    }

    #[test]
    fn generic_first_bare_hour_seals_binding_only_in_pending_candidate() {
        let (mut owner, mut request, _, _) = fixture();
        request.start_time_s = 0.;
        request.duration_s = 3600.;
        owner
            .install_generic_cold_cover(
                SnowCoverState::new(
                    SnowFraction::new(0.).expect("fraction"),
                    SnowMassKgM2::new(0.).expect("history"),
                    SnowMassKgM2::new(0.).expect("drainage"),
                    SnowCoverSiteIdentity {
                        tile: 0,
                        provider: 0,
                        sigma_topo_m: 25.,
                    },
                    SnowCoverClockIdentity {
                        tile: 0,
                        provider: 0,
                        ordinal: 0,
                        exact_start_seconds: 0,
                        exact_end_seconds: 1800,
                    },
                    SnowCoverSourceRegime::SelectedNonlakeNonurban,
                )
                .expect("bare cover"),
            )
            .expect("install");
        let clocks = [
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_001,
                cover_proposal_id: 10_002,
                clock: SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal: 0,
                    exact_start_seconds: 0,
                    exact_end_seconds: 1800,
                },
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_003,
                cover_proposal_id: 10_004,
                clock: SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal: 1,
                    exact_start_seconds: 1800,
                    exact_end_seconds: 3600,
                },
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
        ];
        let rain = NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(0.).expect("zero"),
            enthalpy: AreaEnergy::try_new(0.).expect("zero"),
            temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            receiver_lineage: "test".into(),
        };
        let before = owner.clone();
        let (pending, _) = owner
            .propose_generic_cold_hour(
                &request,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "source".into(),
                    tile_id: "tile:0".into(),
                    day_index: 0,
                },
                clocks,
                radiation_input(),
            )
            .expect("fresh unbound bare hour");
        assert_eq!(owner, before, "proposal must not bind live owner");
        assert_eq!(
            pending
                .consumer
                .binding
                .as_ref()
                .expect("candidate binding")
                .provider_id,
            "provider:0"
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The endpoint-arrival test retains its complete clock custody reconstruction."
    )]
    fn generic_bare_endpoint_arrival_enters_the_next_occupied_clock() {
        let (mut owner, mut request, snow, _) = fixture();
        request.start_time_s = 0.;
        request.duration_s = 3600.;
        owner
            .install_generic_cold_cover(
                SnowCoverState::new(
                    SnowFraction::new(0.).expect("fraction"),
                    SnowMassKgM2::new(0.).expect("history"),
                    SnowMassKgM2::new(0.).expect("drainage"),
                    SnowCoverSiteIdentity {
                        tile: 0,
                        provider: 0,
                        sigma_topo_m: 25.,
                    },
                    SnowCoverClockIdentity {
                        tile: 0,
                        provider: 0,
                        ordinal: 0,
                        exact_start_seconds: 0,
                        exact_end_seconds: 1800,
                    },
                    SnowCoverSourceRegime::SelectedNonlakeNonurban,
                )
                .expect("bare cover"),
            )
            .expect("install");
        let endpoint = NativeGroundGenericColdEndpoint {
            event_id: snow.event_id(),
            source: snow.source().clone(),
            receipt: snow.receipt().clone(),
        };
        let second_clock = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 1,
            exact_start_seconds: 1800,
            exact_end_seconds: 3600,
        };
        let clocks = [
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_001,
                cover_proposal_id: 10_002,
                clock: endpoint.source.clock.clone(),
                endpoint: NativeGroundGenericColdEndpointSeal::Positive(Box::new(endpoint)),
            },
            NativeGroundGenericColdClockIdentity {
                run_id: 20_240_501,
                thermal_interval_id: 10_003,
                cover_proposal_id: 10_004,
                clock: second_clock,
                endpoint: NativeGroundGenericColdEndpointSeal::Null,
            },
        ];
        let rain = NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(0.).expect("zero"),
            enthalpy: openwepp_unit_boundary::AreaEnergy::try_new(0.).expect("zero"),
            temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            receiver_lineage: "test".into(),
        };
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source".into(),
            tile_id: "tile:0".into(),
            day_index: 0,
        };
        // A clock-two failure is after the first bare arrival has completed in
        // the candidate.  It must leave every original owner store, material,
        // cover cursor, and consumed-ID cursor unchanged.
        let before = owner.clone();
        let mut failing_clocks = clocks.clone();
        let foreign_clock = failing_clocks[0].clock.clone();
        failing_clocks[1].endpoint = NativeGroundGenericColdEndpointSeal::Positive(Box::new(
            NativeGroundGenericColdEndpoint {
                event_id: 2,
                source: SnowReceiptIdentity {
                    clock: foreign_clock,
                    receipt_id: "foreign-second-endpoint".into(),
                },
                receipt: snow.receipt().clone(),
            },
        ));
        assert!(
            owner
                .propose_generic_cold_hour(
                    &request,
                    &rain,
                    source.clone(),
                    failing_clocks,
                    NativeGroundRadiationInput {
                        utc_hour: 0,
                        ..radiation_input()
                    }
                )
                .is_err()
        );
        assert_eq!(
            owner, before,
            "late candidate failure rolls back all custody"
        );

        let daylight_input = radiation_input();
        let (_, records) = owner
            .propose_generic_cold_hour(&request, &rain, source, clocks, daylight_input)
            .expect("bare then occupied");
        assert!(records[0].bare.is_some());
        assert!(records[0].pre_snow.is_none());
        assert!(records[0].radiation().is_none());
        assert!(records[0].post_snow.is_some());
        assert!(records[1].report.is_some());
        assert!(records[1].radiation().is_some());
        assert_eq!(records[1].pre_snow, records[0].post_snow);
        assert_eq!(records[1].pre_cover, records[0].post_cover);
        assert_eq!(
            records[0].ground_receipt,
            records[0].bare.as_ref().expect("bare").receipt
        );

        assert!(matches!(
            records[0].identity.endpoint,
            NativeGroundGenericColdEndpointSeal::Positive(_)
        ));
        assert!(matches!(
            records[1].identity.endpoint,
            NativeGroundGenericColdEndpointSeal::Null
        ));
    }

    #[test]
    fn generic_cold_rejects_shortwave_without_mutating_owner() {
        let (owner, mut interval, snow, f) = fixture();
        let before = owner.clone();
        interval.forcing.sw_direct_vis_w_m2 = 1.;
        let clock = GenericColdClock::new(ColdRawBasis::embedded().expect("basis"), f, 213.7)
            .expect("prepared");
        assert!(matches!(
            clock.solve(&owner, &interval, &snow, f),
            Err(NativeGroundError::Unsupported("generic cold support"))
        ));
        assert_eq!(owner, before);
    }

    #[test]
    fn generic_cold_rejects_malformed_boundary_without_mutating_owner() {
        let (owner, mut interval, snow, f) = fixture();
        let before = owner.clone();
        interval.boundary.pressure_pa = 0.;
        let clock = GenericColdClock::new(ColdRawBasis::embedded().expect("basis"), f, 213.7)
            .expect("prepared");
        assert!(clock.solve(&owner, &interval, &snow, f).is_err());
        assert_eq!(owner, before);
    }

    #[test]
    fn generic_cold_solves_a_nonhistorical_interval_and_preserves_owner() {
        let (owner, interval, snow, f) = fixture();
        let before = owner.clone();
        let clock = GenericColdClock::new(ColdRawBasis::embedded().expect("basis"), f, 213.7)
            .expect("prepared");
        let (post, mass, heat, outcome) = clock
            .solve(&owner, &interval, &snow, f)
            .expect("supported generic cold clock");
        let GenericColdOutcome::Cold { report, .. } = outcome else {
            panic!("fixture must retain cold outcome");
        };
        assert!(mass > 0. && heat < 0.);
        assert_eq!(report.snow_sw.as_j_m2().to_bits(), 0_f64.to_bits());
        assert_eq!(owner, before, "solve is a proposal, not a commit");
        assert_ne!(post, *owner.state());
        let receipt = NativeGroundConsumer::generic_occupied_receipt(&report, 0.25, 0.1, 12., 5.)
            .expect("wet cold receipt");
        assert_eq!(receipt.ledger.liquid_in.to_bits(), 0.25_f64.to_bits());
        assert_eq!(receipt.ledger.liquid_out.to_bits(), 0.1_f64.to_bits());
        assert_eq!(receipt.ledger.liquid_energy_in.to_bits(), 12_f64.to_bits());
        assert_eq!(receipt.ledger.liquid_energy_out.to_bits(), 5_f64.to_bits());
    }

    #[test]
    fn generic_cold_wet_litter_carries_actual_receiver_gross_exchange() {
        let (mut owner, mut interval, mut snow, f) = fixture();
        interval.boundary.wind_m_s = 0.1;
        interval.forcing.sw_direct_vis_w_m2 = 100.;
        interval.forcing.sw_direct_nir_w_m2 = 100.;
        snow.upper_enthalpy = energy(2100. * snow.upper_mass().as_kg_m2() * (265. - 273.15))
            .expect("cold daylight snow");
        let w = 3.0;
        let t = 280.0;
        let p = &owner.parameters;
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let h = super::super::LF * w + (cd + super::super::CW * w) * (t - super::super::TF);
        owner.state.litter.total_water = mass(w).expect("wet litter mass");
        owner.state.litter.liquid = mass(w).expect("wet litter liquid");
        owner.state.litter.ice = mass(0.).expect("wet litter ice");
        owner.state.litter.enthalpy = energy(h).expect("wet litter heat");
        owner.state.litter.temperature = super::super::temp(t).expect("wet litter temperature");
        owner
            .state
            .validate(&owner.parameters)
            .expect("canonical wet litter");
        let before = owner.clone();
        let clock = GenericColdClock::with_shortwave(
            f,
            interval.forcing.lw_down_w_m2,
            [100., 0., 100., 0.],
            Some(0.5),
        )
        .expect("clock");
        let (post, _, _, outcome) = clock
            .solve(&owner, &interval, &snow, f)
            .expect("wet generic cold");
        let GenericColdOutcome::Cold {
            report,
            litter_condensation_kg_m2,
            litter_evaporation_kg_m2,
            litter_condensation_energy_j_m2,
            litter_evaporation_energy_j_m2,
        } = outcome
        else {
            panic!("cold outcome");
        };
        assert!(litter_condensation_kg_m2 > 0. || litter_evaporation_kg_m2 > 0.);
        let receipt = NativeGroundConsumer::generic_occupied_receipt(
            &report,
            litter_condensation_kg_m2,
            litter_evaporation_kg_m2,
            litter_condensation_energy_j_m2,
            litter_evaporation_energy_j_m2,
        )
        .expect("receipt");
        assert_eq!(
            receipt.ledger.liquid_in.to_bits(),
            litter_condensation_kg_m2.to_bits()
        );
        assert_eq!(
            receipt.ledger.liquid_out.to_bits(),
            litter_evaporation_kg_m2.to_bits()
        );
        assert!(
            (post.litter.total_water.as_kg_m2()
                - before.state.litter.total_water.as_kg_m2()
                - litter_condensation_kg_m2
                + litter_evaporation_kg_m2)
                .abs()
                < 1e-9
        );
        let h_residual = post.litter.enthalpy.as_j_m2()
            - before.state.litter.enthalpy.as_j_m2()
            - receipt.q_sw
            - receipt.q_lw
            + receipt.sensible
            + receipt.snow_contact_out
            + receipt.top_litter_debit
            - receipt.ledger.liquid_energy_in
            + receipt.ledger.liquid_energy_out;
        assert!(h_residual.abs() < 1e-6);
        assert_eq!(owner, before);
    }

    #[test]
    fn generic_cold_shortwave_preparation_enters_all_four_radiation_operands() {
        let (owner, mut interval, snow, f) = fixture();
        interval.forcing.sw_direct_vis_w_m2 = 1.;
        interval.forcing.sw_diffuse_vis_w_m2 = 1.;
        interval.forcing.sw_direct_nir_w_m2 = 1.;
        interval.forcing.sw_diffuse_nir_w_m2 = 1.;
        let clock =
            GenericColdClock::with_shortwave(f, interval.forcing.lw_down_w_m2, [1.; 4], Some(0.5))
                .expect("prepared response");
        let (_, _, _, outcome) = clock
            .solve(&owner, &interval, &snow, f)
            .expect("positive shortwave seam");
        let GenericColdOutcome::Cold { report, .. } = outcome else {
            panic!("fixture must retain cold outcome");
        };
        assert!(report.snow_sw.as_j_m2() > 0.);
        for operand in [
            report.snow_sw.as_j_m2(),
            report.snow_lw.as_j_m2(),
            report.litter_sw.as_j_m2(),
            report.litter_lw.as_j_m2(),
        ] {
            assert!(operand.is_finite());
        }
    }

    #[test]
    fn generic_cold_zero_shortwave_matches_dark_constructor() {
        let (owner, interval, snow, f) = fixture();
        let dark = GenericColdClock::new(
            ColdRawBasis::embedded().expect("basis"),
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("dark response");
        let bound =
            GenericColdClock::with_shortwave(f, interval.forcing.lw_down_w_m2, [0.; 4], None)
                .expect("zero shortwave response");
        assert_eq!(
            dark.solve(&owner, &interval, &snow, f).expect("dark clock"),
            bound
                .solve(&owner, &interval, &snow, f)
                .expect("bound zero clock")
        );
    }

    #[test]
    fn generic_cold_shortwave_binding_mismatches_reject() {
        let (owner, interval, snow, f) = fixture();
        let basis = ColdRawBasis::embedded().expect("basis");
        let thermal =
            ColdThermalPrepared::from_actual_longwave(basis, f, interval.forcing.lw_down_w_m2)
                .expect("thermal");
        let solar =
            ColdSolarPrepared::from_actual_shortwave(basis, f, [0.; 4], None).expect("solar");
        let mismatched_groups = NativeGroundRunRequest {
            forcing: NativeGroundForcing {
                sw_direct_vis_w_m2: 1.,
                ..interval.forcing.clone()
            },
            ..interval.clone()
        };
        assert!(matches!(
            solver::generic_cold_clock(&owner, &mismatched_groups, &snow, f, &thermal, &solar),
            Err(NativeGroundError::Unsupported("generic cold support"))
        ));
        let other_cover = ColdSolarPrepared::from_actual_shortwave(basis, 0.03, [0.; 4], None)
            .expect("other cover");
        assert!(matches!(
            solver::generic_cold_clock(&owner, &interval, &snow, f, &thermal, &other_cover),
            Err(NativeGroundError::Unsupported("generic cold support"))
        ));
        let other_lw =
            ColdThermalPrepared::from_actual_longwave(basis, f, interval.forcing.lw_down_w_m2 + 1.)
                .expect("other longwave");
        assert!(matches!(
            solver::generic_cold_clock(&owner, &interval, &snow, f, &other_lw, &solar),
            Err(NativeGroundError::Unsupported("generic cold support"))
        ));
    }
}

impl NativeGroundConsumer {
    #[allow(clippy::float_cmp, reason = "The sealed sixth request is exact.")]
    fn validate_may_six(
        &self,
        cover: &SnowCoverState,
        snow: &NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
        deposit: &PrecipitationCaloricReceipt,
        rain: &NativeGroundHourlyRainReceipt,
    ) -> Result<(), NativeGroundError> {
        let witness = self
            .occupied_snow_event
            .as_deref()
            .ok_or(NativeGroundError::Invalid("May six custody"))?;
        let clock = cover.next_clock();
        let binding = self
            .binding
            .as_ref()
            .ok_or(NativeGroundError::Invalid("May six binding"))?;
        let provenance = deposit.vapor_pressure_provenance();
        if !matches!(witness.stage, OccupiedSnowStage::MayNight)
            || witness.cover != *cover
            || witness.snow != *snow
            || self.last.as_ref().is_none_or(|id| id.interval_id!=26)
            || ![5,25,26,27].iter().all(|id| self.consumed_interval_ids.contains(id))
            || clock.ordinal != 11
            || clock.exact_start_seconds != 19_800
            || clock.exact_end_seconds != 21_600
            || self.last_end_time_s != Some(19_800.)
            || interval.interval.interval_id != 6
            || interval.start_time_s != 18_000.
            || interval.duration_s != 3600.
            || interval.interval.provider_id != binding.provider_id
            || interval.interval.area_id != binding.area_id
            || interval.boundary.provider_id != binding.provider_id
            || interval.boundary.area_id != binding.area_id
            || self.consumed_interval_ids.contains(&6)
            || self.consumed_interval_ids.contains(&28)
            || self.consumed_interval_ids.contains(&29)
            || deposit.phase() != PrescribedPrecipitationPhase::DrySnow
            || deposit.mass().as_kg_m2().to_bits() != 0.000_719_999_999_999_999_9_f64.to_bits()
            || deposit.temperature().as_kelvin().to_bits() != 269.834_926_908_870_67_f64.to_bits()
            || deposit.enthalpy().as_j_m2().to_bits() != (-5.026_711_629_541_189_6_f64).to_bits()
            || provenance.convention() != openwepp_meteorology::precipitation_caloric::HumidityConvention::DirectVaporPressure
            || provenance.conversion_method() != "External e=PS*q/(0.622+0.378*q)"
            || provenance.conversion_reference() != "NOAA flux handbook PSD-311v3 specific humidity"
            || provenance.source_identity() != "GFS-sflux-20240501T00Z-f006-RME-dry-endpoint"
            || provenance.support() != "tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile"
            || provenance.units() != "Pa"
            || rain.mass.as_kg_m2() != 0.
            || rain.enthalpy.as_j_m2() != 0.
        {
            return Err(NativeGroundError::Invalid("May six lineage"));
        }
        Ok(())
    }

    fn occupied_receipt(
        prior: &NativeGroundNightReport,
        report: &NativeGroundNightReport,
    ) -> Result<NativeGroundReceipt, NativeGroundError> {
        if prior.soil_faces.len() != 10 || report.soil_faces.len() != 10 {
            return Err(NativeGroundError::Conservation("May six face cardinality"));
        }
        let faces = prior
            .soil_faces
            .iter()
            .zip(&report.soil_faces)
            .map(|(a, b)| a.as_j_m2() + b.as_j_m2())
            .collect::<Vec<_>>();
        let top = faces[0];
        let internal = faces.into_iter().skip(1).collect::<Vec<_>>();
        let receipt = NativeGroundReceipt {
            energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
            q_sw: prior.litter_sw.as_j_m2() + report.litter_sw.as_j_m2(),
            q_lw: prior.litter_lw.as_j_m2() + report.litter_lw.as_j_m2(),
            sensible: -(prior.litter_sensible.as_j_m2() + report.litter_sensible.as_j_m2()),
            top_conduction: top,
            internal_conduction: internal.clone(),
            top_litter_debit: top,
            top_soil_credit: -top,
            internal_owner_debits: internal.clone(),
            internal_receiver_credits: internal.iter().map(|x| -x).collect(),
            soil_melt: vec![0.; 10],
            soil_freeze: vec![0.; 10],
            snow_contact_out: prior.litter_to_snow.as_j_m2() + report.litter_to_snow.as_j_m2(),
            ledger: super::NativeGroundLedger::default(),
            capacity_contacts: Vec::new(),
            accepted_steps: prior.accepted_pairs + report.accepted_pairs,
            warm_zero_ice_witness: false,
        };
        Ok(receipt)
    }

    fn mix_may_endpoint(
        snow: &NativeGroundDrySnow,
        deposit: &PrecipitationCaloricReceipt,
        source_receipt: SnowReceiptIdentity,
        report: &NativeGroundNightReport,
        survivor_mass: f64,
        final_mass: f64,
        final_heat: f64,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        let age = survivor_mass * report.age_days / final_mass;
        let event_id = match source_receipt.clock.ordinal {
            11 => 29,
            k @ (25 | 27 | 29 | 31) => 31 + 2 * (k - 12),
            _ => return Err(NativeGroundError::Invalid("May endpoint clock")),
        };
        let layer = DirectSnowLayerState::new(final_mass / 1000., final_mass / 100., 100., age)
            .with_stage3_thermal_liquid_state(
                final_heat / (2100. * final_mass),
                0.,
                -final_heat,
                0.,
            );
        let refreshed = NativeGroundDrySnow {
            event_id,
            source: source_receipt,
            receipt: deposit.clone(),
            layer,
            upper_mass: mass(final_mass)?,
            upper_enthalpy: energy(final_heat)?,
            lower_mass: None,
            lower_enthalpy: None,
        };
        let stored = 1000. * layer.mass_swe_m;
        if (stored - final_mass).abs() > 1e-9
            || (stored * 2100. * layer.temperature_c - final_heat).abs() > 1e-6
            || (layer.cold_content_j_m2 + final_heat).abs() > 1e-6
            || (stored + report.sublimation.as_kg_m2()
                - report.frost.as_kg_m2()
                - snow.upper_mass().as_kg_m2()
                - deposit.mass().as_kg_m2())
            .abs()
                > 1e-9
            || (final_heat
                - snow.upper_enthalpy().as_j_m2()
                - deposit.enthalpy().as_j_m2()
                - report.snow_sw.as_j_m2()
                - report.snow_lw.as_j_m2()
                - report.snow_sensible.as_j_m2()
                - report.snow_vapor.as_j_m2()
                - report.litter_to_snow.as_j_m2())
            .abs()
                > 1e-6
        {
            return Err(NativeGroundError::Conservation("May mixed ice closure"));
        }
        Ok(refreshed)
    }

    pub(crate) fn consume_may_six_direct_hourly(
        self,
        material: (&mut SnowCoverState, &mut NativeGroundDrySnow),
        hour: (&NativeGroundRunRequest, &NativeGroundState),
        deposit: &PrecipitationCaloricReceipt,
        prior: &NativeGroundNightReport,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
    ) -> Result<(NativeGroundPendingHourly, NativeGroundNightReport), NativeGroundError> {
        let (request, pre) = hour;
        let (cover, snow) = material;
        self.validate_may_six(cover, snow, request, deposit, rain)?;
        let clock = cover.next_clock();
        let mut interval = request.clone();
        interval.interval.interval_id = 28;
        interval.start_time_s = 19_800.;
        interval.duration_s = 1800.;
        let source_receipt = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "GFS-sflux-20240501T00Z-f006-RME-dry-endpoint".into(),
        };
        let proposal = begin_cover_clock(
            cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six snow"))?,
                snowfall: SnowMassKgM2::new(deposit.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six deposit"))?,
                snowfall_id: source_receipt.clone(),
            },
            29,
        )
        .map_err(|_| NativeGroundError::Invalid("May six cover"))?;
        let (state, survivor_mass, survivor_heat, report) =
            solver::may_cold_clock(&self, &interval, snow, cover.fraction().get())?;
        let final_mass = survivor_mass + deposit.mass().as_kg_m2();
        let final_heat = survivor_heat + deposit.enthalpy().as_j_m2();
        let completion = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 29,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(final_mass)
                    .map_err(|_| NativeGroundError::Invalid("May six final mass"))?,
                current_drainage: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May six drainage"))?,
                snowfall_id: source_receipt.clone(),
                snowfall: SnowMassKgM2::new(deposit.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six deposit"))?,
                history_receipts: Vec::new(),
            },
        )
        .map_err(|_| NativeGroundError::Invalid("May six cover"))?;
        let fraction = completion.state.fraction().get();
        if !final_mass.is_finite()
            || !final_heat.is_finite()
            || !(4.0..=11.0).contains(&(final_mass / fraction))
        {
            return Err(NativeGroundError::Conservation("May six snow closure"));
        }
        let refreshed = Self::mix_may_endpoint(
            snow,
            deposit,
            source_receipt,
            &report,
            survivor_mass,
            final_mass,
            final_heat,
        )?;
        let receipt = Self::occupied_receipt(prior, &report)?;
        super::thermal_closure(pre, &state, &self.parameters, &receipt)?;
        let mut candidate = self;
        candidate.state = state;
        candidate.last_end_time_s = Some(21_600.);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: 6,
            provider_id: interval.interval.provider_id.clone(),
            area_id: interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.extend([6, 28, 29]);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::MaySix,
        }));
        let identity = candidate
            .last
            .clone()
            .ok_or(NativeGroundError::Invalid("May six identity"))?;
        let poststate = candidate.state.clone();
        *cover = completion.state;
        *snow = refreshed;
        Ok((
            NativeGroundPendingHourly {
                consumer: candidate,
                report: NativeGroundRunReport {
                    receipt,
                    poststate,
                    trace: Vec::new(),
                },
                identity,
                request: request.clone(),
                rain: rain.clone(),
                source,
                capability: Arc::new(()),
            },
            report,
        ))
    }

    #[allow(clippy::float_cmp)]
    fn validate_may_night(
        &self,
        cover: &SnowCoverState,
        snow: &NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
    ) -> Result<(), NativeGroundError> {
        let witness = self
            .occupied_snow_event
            .as_deref()
            .ok_or(NativeGroundError::Invalid("May night custody"))?;
        let clock = cover.next_clock();
        let binding = self
            .binding
            .as_ref()
            .ok_or(NativeGroundError::Invalid("May night binding"))?;
        let provider = binding.provider_id.as_str();
        let area = binding.area_id.as_str();
        let fraction = cover.fraction().get();
        if !matches!(witness.stage, OccupiedSnowStage::CompletedClockArrival)
            || witness.cover != *cover
            || witness.snow != *snow
            || snow.event_id() != 25
            || snow.lower_mass().is_some()
            || snow.lower_enthalpy().is_some()
            || snow.layer().density_kg_m3 != 100.
            || clock.ordinal != 10
            || clock.exact_start_seconds != 18_000
            || clock.exact_end_seconds != 19_800
            || cover.site().tile != 1
            || cover.site().provider != 2
            || cover.site().sigma_topo_m != 25.
            || fraction != (0.00036_f64).tanh()
            || !(4.0..=11.0).contains(&(snow.upper_mass().as_kg_m2() / fraction))
            || self.last_end_time_s != Some(18_000.)
            || self.last.as_ref().is_none_or(|x| {
                x.interval_id != 5 || x.provider_id != provider || x.area_id != area
            })
            || !self.consumed_interval_ids.contains(&25)
            || self.consumed_interval_ids.contains(&26)
            || self.consumed_interval_ids.contains(&27)
            || interval.interval.interval_id != 26
            || interval.interval.provider_id != provider
            || interval.interval.area_id != area
            || interval.boundary.provider_id != provider
            || interval.boundary.area_id != area
            || interval.start_time_s != 18_000.
            || interval.duration_s != 1800.
            || interval.forcing.boundary_temperature.as_kelvin() != 271.8
            || interval.forcing.specific_humidity_kg_kg != 0.002_776_960_001_000_000_6
            || interval.forcing.lw_down_w_m2 != 213.7
            || [
                interval.forcing.sw_direct_vis_w_m2,
                interval.forcing.sw_diffuse_vis_w_m2,
                interval.forcing.sw_direct_nir_w_m2,
                interval.forcing.sw_diffuse_nir_w_m2,
            ] != [0.; 4]
            || interval.forcing.rain_kg_m2_s != 0.
            || interval.forcing.ground_snow_kg_m2 != 0.
            || interval.forcing.terminal_packet
            || interval.boundary.pai != 0.
            || !interval.boundary.neutral
            || interval.boundary.canopy_provider_id.is_some()
            || interval.boundary.pressure_pa != 81_973.203_125
            || interval.boundary.wind_m_s != 4.41_f64.hypot(-0.27)
            || interval.boundary.reference_height_m != 10.
            || interval.boundary.displacement_m != 0.
            || interval.boundary.momentum_roughness_m != 0.01
            || interval.boundary.ground_roughness_m != 0.01
            || [
                interval.boundary.vis_albedo,
                interval.boundary.nir_albedo,
                interval.boundary.emissivity,
            ] != [0.10, 0.18, 0.96]
        {
            return Err(NativeGroundError::Invalid("May night lineage"));
        }
        Ok(())
    }

    /// Advances the one sealed occupied May arrival through its cold night clock.
    pub(crate) fn advance_may_night(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
    ) -> Result<NativeGroundNightReport, NativeGroundError> {
        self.validate_may_night(cover, snow, interval)?;
        let clock = cover.next_clock();
        let fraction = cover.fraction().get();
        let source = super::SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "GFS-sflux-20240501T00Z-f006-clock-10-no-snowfall".into(),
        };
        let proposal = begin_cover_clock(
            cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May night snow mass"))?,
                snowfall: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night snowfall"))?,
                snowfall_id: source.clone(),
            },
            27,
        )
        .map_err(|_| NativeGroundError::Invalid("May night cover"))?;
        let (state, final_mass, final_heat, report) =
            solver::may_cold_clock(self, interval, snow, fraction)?;
        let completion = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 27,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(final_mass)
                    .map_err(|_| NativeGroundError::Invalid("May night final mass"))?,
                current_drainage: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night drainage"))?,
                snowfall_id: source,
                snowfall: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night snowfall"))?,
                history_receipts: Vec::new(),
            },
        )
        .map_err(|_| NativeGroundError::Invalid("May night cover"))?;
        let layer = DirectSnowLayerState::new(
            final_mass / 1000.,
            final_mass / snow.layer().density_kg_m3,
            snow.layer().density_kg_m3,
            snow.layer().settle_day_count + 1800. / 86_400.,
        )
        .with_stage3_thermal_liquid_state(
            final_heat / (2100. * final_mass),
            0.,
            -final_heat,
            0.,
        );
        let readback = layer.mass_swe_m * 1000.;
        if (readback - final_mass).abs() > 1e-9
            || (layer.cold_content_j_m2 + final_heat).abs() > 1e-6
            || (readback * 2100. * layer.temperature_c - final_heat).abs() > 1e-6
        {
            return Err(NativeGroundError::Conservation("May night snow readback"));
        }
        let refreshed = NativeGroundDrySnow {
            event_id: snow.event_id,
            source: snow.source.clone(),
            receipt: snow.receipt.clone(),
            layer,
            upper_mass: mass(final_mass)?,
            upper_enthalpy: energy(final_heat)?,
            lower_mass: None,
            lower_enthalpy: None,
        };
        let mut candidate = self.clone();
        candidate.state = state;
        candidate.last_end_time_s = Some(19_800.);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: 26,
            provider_id: interval.interval.provider_id.clone(),
            area_id: interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.insert(26);
        candidate.consumed_interval_ids.insert(27);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::MayNight,
        }));
        *self = candidate;
        *cover = completion.state;
        *snow = refreshed;
        Ok(report)
    }

    /// Advances only the live, sealed revision-20 arrival through its one
    /// authorized revision-23 or revision-25 resolved clock.
    #[allow(clippy::float_cmp)]
    pub fn consume_resolved_snow(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        request: &mut Option<NativeGroundResolvedRequest>,
    ) -> Result<NativeGroundResolvedReport, NativeGroundError> {
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved snow donor"))?;
        let deposit = snow
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved snow custody"))?;
        resolved_lineage(self, cover, deposit, input)?;

        let proposal = begin_resolved(cover, deposit, input)?;
        if proposal.f_pre_flux().get() != cover.fraction().get() {
            return Err(NativeGroundError::Invalid("resolved snow fraction"));
        }

        let (state, report) =
            solver::advance(self, &input.interval, deposit, proposal.f_pre_flux().get())?;
        let final_ice = report.final_ice.as_kg_m2();
        let completion = finish_resolved(&proposal, input, &report, final_ice)?;
        let refreshed = melting_store(deposit, final_ice)?;
        let mut candidate = self.clone();
        candidate.state = state;
        candidate.binding = Some(NativeGroundBinding {
            provider_id: input.interval.interval.provider_id.clone(),
            area_id: input.interval.interval.area_id.clone(),
        });
        candidate.last_end_time_s = Some(3600.0);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: input.interval.interval.interval_id,
            provider_id: input.interval.interval.provider_id.clone(),
            area_id: input.interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.insert(input.event_id);
        candidate
            .consumed_interval_ids
            .insert(input.interval.interval.interval_id);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::ResolvedClockOne,
        }));
        *self = candidate;
        *cover = completion.state;
        *snow = Some(refreshed);
        *request = None;
        Ok(report)
    }

    /// Carry the selected revision-23 survivor through one source-bound
    /// clock, exhaust it at the common node, then advance the bare remainder.
    #[allow(
        clippy::float_cmp,
        reason = "One atomic cover, thermal contact and remainder transaction."
    )]
    pub fn consume_resolved_collapse(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        request: &mut Option<NativeGroundResolvedRequest>,
    ) -> Result<NativeGroundCollapseReport, NativeGroundError> {
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved collapse donor"))?;
        let deposit = snow
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved collapse custody"))?;
        collapse_lineage(self, cover, deposit, input)?;
        let proposal = begin_resolved(cover, deposit, input)?;
        let fraction = proposal.f_pre_flux().get();
        let (before_contact, prefix, elapsed_s) =
            solver::collapse(self, &input.interval, deposit, fraction)?;
        let terminal = prefix.final_ice.as_kg_m2();
        if !(elapsed_s > 0. && elapsed_s < 1800.) || terminal != fraction {
            return Err(NativeGroundError::Conservation("resolved collapse prefix"));
        }
        if prefix.melted.as_kg_m2() <= 0.
            || prefix.drainage.as_kg_m2() <= prefix.condensation.as_kg_m2()
        {
            return Err(NativeGroundError::Conservation("resolved collapse prefix"));
        }
        let pre = &before_contact.litter;
        let joint_h = pre.enthalpy.as_j_m2();
        if joint_h >= LF * (pre.liquid.as_kg_m2() + terminal) {
            self.check_snow_litter_capacity(pre.total_water.as_kg_m2() + terminal, joint_h)?;
        }
        let SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } = snow_litter_contact_equilibrium(
            terminal,
            pre.total_water.as_kg_m2(),
            pre.liquid.as_kg_m2(),
            joint_h,
            &self.parameters,
        )?
        else {
            return Err(NativeGroundError::Unsupported(
                "resolved collapse surviving ice",
            ));
        };
        let terminal_mass = mass(terminal)?;
        let paired_internal_heat = energy(LF * terminal)?;
        let mut candidate = self.clone();
        candidate.state = before_contact.clone();
        let intermediate_litter = candidate.receive_snow_liquid(
            terminal,
            paired_internal_heat.as_j_m2(),
            -paired_internal_heat.as_j_m2(),
            joint_h,
            (
                temperature,
                litter_liquid,
                pre.total_water.as_kg_m2() + terminal - litter_liquid,
            ),
        )?;
        let completion = finish_resolved(&proposal, input, &prefix, 0.)?;
        let mut remainder = input.interval.clone();
        remainder.start_time_s = 3600. + elapsed_s;
        remainder.duration_s = 5400. - remainder.start_time_s;
        candidate.last_end_time_s = Some(remainder.start_time_s);
        candidate.consumed_interval_ids.insert(input.event_id);
        candidate.occupied_snow_event = None;
        let intermediate = NativeGroundState {
            litter: intermediate_litter.clone(),
            soil: before_contact.soil.clone(),
        };
        let bare = candidate.consume_bare_from_intermediate(intermediate_litter, &remainder)?;
        if candidate.last_end_time_s != Some(5400.) {
            return Err(NativeGroundError::Conservation("resolved collapse clock"));
        }
        close_collapse(&self.state, deposit.upper_mass().as_kg_m2(), &prefix, &bare)?;
        *self = candidate;
        *cover = completion.state;
        *snow = None;
        *request = None;
        Ok(NativeGroundCollapseReport {
            prefix,
            elapsed_s,
            before_contact,
            intermediate,
            terminal_mass,
            paired_internal_heat,
            bare,
            fraction,
        })
    }
}
