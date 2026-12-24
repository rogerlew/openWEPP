//! Receipt-derived V1 native daily JSON publication.
use openwepp_hillslope_orchestrator::{
    DirectNativeDailyInventory, DirectNativeGrossEdgeSnapshot, DirectNativeTransportEdgeSnapshot,
    DirectSuppliedNativeDailyResult, DirectVegetatedNativeDailyResult, NativeGroundCapacityState,
    NativeGroundLiquidCaloricModel, NativeGroundLiquidTransfer, NativeGroundSoilPhase,
    NativeGroundState,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeDailySinkError {
    Invalid { field: &'static str },
    Closure { field: &'static str },
    Serialize,
}
impl std::fmt::Display for NativeDailySinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { field } => write!(f, "native daily sink invalid: {field}"),
            Self::Closure { field } => write!(f, "native daily sink closure failed: {field}"),
            Self::Serialize => write!(f, "native daily sink serialization failed"),
        }
    }
}
impl std::error::Error for NativeDailySinkError {}
fn bad<T>(field: &'static str) -> Result<T, NativeDailySinkError> {
    Err(NativeDailySinkError::Invalid { field })
}
fn finite(v: f64) -> Result<(), NativeDailySinkError> {
    if v.is_finite() {
        Ok(())
    } else {
        bad("native_daily.nonfinite")
    }
}

pub use openwepp_hillslope_orchestrator::native_energy_v4::{
    ClockEnergyBalancesV4, EnergyAccountingScopeV4, EnergyAccountingV4, EnergyBalanceV4,
    EnergyClockIdentityV4, EnergyOwnershipTransferKindV4, EnergyOwnershipTransferV4,
    MaterialResidualsV4, OwnerEnergyBalancesV4,
};
pub fn reduce_native_daily_energy_v4(
    raw: &serde_json::Value,
) -> Result<EnergyAccountingV4, NativeDailySinkError> {
    openwepp_hillslope_orchestrator::native_energy_v4::reduce_native_daily_energy_v4(raw).map_err(
        |_| NativeDailySinkError::Invalid {
            field: "native_daily_v4.owner_energy",
        },
    )
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
// `sink_id` is the versioned public JSON field name.
#[allow(clippy::struct_field_names)]
struct Sink<'a>{schema:&'static str,version:u8,sink_id:SinkId,binding:&'a openwepp_hillslope_orchestrator::supplied_native_contract::Binding,identity:&'a openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity,requests:&'a [openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRequest;24],rain_receipts:&'a [openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRainReceipt;24],initial_state:State,final_state:State,authoritative:Auth,diagnostics:Diagnostics,residuals:Residuals,plant_free:&'a openwepp_hillslope_orchestrator::supplied_native_contract::PlantFreeDay}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct SinkId {
    run_id: u64,
    lane_id: u32,
    day_ordinal: u64,
    day_interval_id: u64,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct State {
    litter: Litter,
    soil: Vec<Soil>,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct Litter {
    total_water_kg_m2: f64,
    capacity_state: &'static str,
    liquid_kg_m2: f64,
    ice_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct Soil {
    total_water_kg_m2: f64,
    liquid_kg_m2: f64,
    ice_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
}
#[derive(Default, Serialize)]
#[serde(deny_unknown_fields)]
// Serialized unit suffixes are the public native-daily schema.
#[allow(clippy::struct_field_names)]
struct Auth {
    vapor_liquid_mass_in_kg_m2: f64,
    vapor_liquid_mass_out_kg_m2: f64,
    vapor_ice_mass_in_kg_m2: f64,
    vapor_ice_mass_out_kg_m2: f64,
    rain_mass_in_kg_m2: f64,
    floor_drain_mass_out_kg_m2: f64,
    external_ingress_mass_kg_m2: f64,
    external_egress_mass_kg_m2: f64,
    internal_debit_mass_kg_m2: f64,
    internal_credit_mass_kg_m2: f64,
    liquid_energy_in_j_m2: f64,
    liquid_energy_out_j_m2: f64,
    ice_energy_in_j_m2: f64,
    ice_energy_out_j_m2: f64,
    rain_energy_in_j_m2: f64,
    floor_drain_energy_out_j_m2: f64,
    external_ingress_energy_j_m2: f64,
    external_egress_energy_j_m2: f64,
    internal_debit_energy_j_m2: f64,
    internal_credit_energy_j_m2: f64,
    q_sw_j_m2: f64,
    q_lw_j_m2: f64,
    sensible_j_m2: f64,
    plant_export_mass_debit_kg_m2: f64,
    plant_export_mass_credit_kg_m2: f64,
    plant_export_energy_debit_j_m2: f64,
    plant_export_energy_credit_j_m2: f64,
    #[serde(skip)]
    top_conductive_j_m2: f64,
    #[serde(skip)]
    internal_conductive_j_m2: f64,
    #[serde(skip)]
    snow_contact_j_m2: f64,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct Diagnostics {
    hourly: Vec<Hour>,
    vapor_energy_in_j_m2: f64,
    vapor_energy_out_j_m2: f64,
    wb14_partitions: Vec<Wb>,
    gross_melt_kg_m2: f64,
    gross_freeze_kg_m2: f64,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
// `hour_ordinal` is the public native-daily schema field.
#[allow(clippy::struct_field_names)]
struct Hour {
    hour_ordinal: u8,
    interval_id: u64,
    receipt_id: String,
    pre_state: State,
    post_state: State,
    ledger: Ledger,
    top_litter_debit_j_m2: f64,
    top_soil_credit_j_m2: f64,
    internal_owner_debits_j_m2: Vec<f64>,
    internal_receiver_credits_j_m2: Vec<f64>,
    soil_melt_kg_m2: Vec<f64>,
    soil_freeze_kg_m2: Vec<f64>,
    transport_soil_melt_kg_m2: Vec<f64>,
    transport_soil_freeze_kg_m2: Vec<f64>,
    snow_contact_out_j_m2: f64,
    edges: Vec<Edge>,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
// Serialized unit suffixes are the public native-daily schema.
#[allow(clippy::struct_field_names)]
struct Ledger {
    liquid_in_kg_m2: f64,
    liquid_out_kg_m2: f64,
    ice_in_kg_m2: f64,
    ice_out_kg_m2: f64,
    rain_mass_in_kg_m2: f64,
    drain_mass_out_kg_m2: f64,
    liquid_energy_in_j_m2: f64,
    liquid_energy_out_j_m2: f64,
    ice_energy_in_j_m2: f64,
    ice_energy_out_j_m2: f64,
    rain_energy_in_j_m2: f64,
    drain_energy_out_j_m2: f64,
    vapor_energy_in_j_m2: f64,
    vapor_energy_out_j_m2: f64,
    litter_melt_kg_m2: f64,
    litter_freeze_kg_m2: f64,
    q_sw_j_m2: f64,
    q_lw_j_m2: f64,
    sensible_j_m2: f64,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct Wb {
    hour_ordinal: u8,
    ingress_kg_m2: f64,
    infiltration_kg_m2: f64,
    retention_kg_m2: f64,
    runoff_kg_m2: f64,
    ingress_j_m2: f64,
    infiltration_j_m2: f64,
    retention_j_m2: f64,
    runoff_j_m2: f64,
}
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Edge {
    ExternalIngress {
        receiver_layer: usize,
        donor_lineage: String,
        mass_kg_m2: f64,
        enthalpy_j_m2: f64,
        donor_debit_mass_kg_m2: Option<f64>,
        donor_debit_enthalpy_j_m2: Option<f64>,
        receiver_credit_mass_kg_m2: f64,
        receiver_credit_enthalpy_j_m2: f64,
    },
    ExternalEgress {
        donor_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        sink: &'static str,
        mass_kg_m2: f64,
        enthalpy_j_m2: f64,
        donor_debit_mass_kg_m2: f64,
        donor_debit_enthalpy_j_m2: f64,
        receiver_credit_mass_kg_m2: Option<f64>,
        receiver_credit_enthalpy_j_m2: Option<f64>,
    },
    Internal {
        donor_layer: usize,
        receiver_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        source: &'static str,
        mass_kg_m2: f64,
        enthalpy_j_m2: f64,
        donor_debit_mass_kg_m2: f64,
        receiver_credit_mass_kg_m2: f64,
        donor_debit_enthalpy_j_m2: f64,
        receiver_credit_enthalpy_j_m2: f64,
    },
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
// Serialized unit suffixes are the public native-daily schema.
#[allow(clippy::struct_field_names)]
struct Residuals {
    mass_kg_m2: f64,
    liquid_kg_m2: f64,
    ice_kg_m2: f64,
    energy_j_m2: f64,
    mass_scale_kg_m2: f64,
    liquid_scale_kg_m2: f64,
    ice_scale_kg_m2: f64,
    energy_scale_j_m2: f64,
}
#[derive(Default)]
struct Scales {
    m: f64,
    w: f64,
    i: f64,
    h: f64,
}

#[derive(Clone, Copy)]
struct PhaseClosure {
    melt: f64,
    freeze: f64,
    inward_snow: (f64, f64),
}

struct V3Publication {
    phase_ids: Vec<serde_json::Value>,
    phase_clocks: Vec<serde_json::Value>,
    daily: [f64; 16],
    daily_mass_residual: f64,
    daily_mass_scale: f64,
    daily_energy_residual: f64,
    daily_energy_scale: f64,
}

/// Receipt-derived values shared by the plant-free sink and the future
/// vegetated sink.  This remains private so the distinct public schemas keep
/// ownership of their respective final serialization fields.
struct NativeDailySinkAccumulation {
    initial_state: State,
    final_state: State,
    authoritative: Auth,
    diagnostics: Diagnostics,
    residuals: Residuals,
}

/// Immutable accounting controls kept together so every renderer supplies one
/// coherent scope/contact/material policy to the shared accumulator.
#[derive(Clone, Copy)]
struct NativeDailySinkContext<'a> {
    allow_snow_contact: bool,
    contact_scales: Option<&'a [f64; 24]>,
    inward_snow: Option<&'a [(f64, f64); 24]>,
    energy_scope: DailyEnergyScope,
    material_product_enthalpy_out_j_m2: Option<f64>,
    connected_lane: bool,
}

macro_rules! v3_phase_values {
    ($phase:expr) => {
        [
            $phase.frost_kg_m2,
            $phase.sublimation_kg_m2,
            $phase.condensation_kg_m2,
            $phase.evaporation_kg_m2,
            $phase.melt_kg_m2,
            $phase.drainage_kg_m2,
            $phase.drainage_enthalpy_j_m2,
            $phase.phase_heat_j_m2,
            $phase.frost_vapor_in_j_m2,
            $phase.sublimation_vapor_out_j_m2,
            $phase.condensation_vapor_in_j_m2,
            $phase.evaporation_vapor_out_j_m2,
            $phase.snow_sw_j_m2,
            $phase.snow_lw_j_m2,
            $phase.snow_sensible_j_m2,
            $phase.litter_to_snow_j_m2,
            $phase.pre_mass_kg_m2,
            $phase.pre_enthalpy_j_m2,
            $phase.onset_mass_kg_m2,
            $phase.onset_elapsed_s,
            $phase.prefix_elapsed_s,
            $phase.remainder_elapsed_s,
            $phase.pre_age_days,
            $phase.onset_age_days,
            $phase.post_age_days,
        ]
    };
}

// This is one ordered audit and serialization transaction; its accumulation
// order and validation sequence are part of the publication contract.
#[allow(clippy::many_single_char_names, clippy::too_many_lines)]
pub fn render_native_daily_sink(
    r: &DirectSuppliedNativeDailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    render_native_daily_sink_inner(
        r,
        openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin::V1,
        false,
        None,
        None,
        DailyEnergyScope::Separate,
    )
}

/// V5 is the public vegetated counterpart of the plant-free native sink.
/// It publishes the sealed biological witness and native PMET outcome without
/// fabricating a plant-free declaration or routing the result through legacy
/// ET output ownership.
pub fn render_native_vegetated_daily_sink_v5(
    result: &DirectVegetatedNativeDailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    render_native_vegetated_daily_sink_v5_inner(result, false)
}

pub fn render_native_connected_vegetated_lane_body(
    result: &DirectVegetatedNativeDailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    render_native_vegetated_daily_sink_v6_inner(result, true)
}

fn render_native_vegetated_daily_sink_v5_inner(
    result: &DirectVegetatedNativeDailyResult,
    connected_lane: bool,
) -> Result<Vec<u8>, NativeDailySinkError> {
    if connected_lane && result.lane_id() > 1 {
        return bad("native_connected_lane.identity");
    }
    let inventory = result.inventory();
    let packet = result.packet();
    if packet.identity.day_index != result.day_index() {
        return bad("native_daily_v5.identity");
    }
    let material = material_history_v5(result)?;
    let q = inventory
        .material_history()
        .and_then(|h| h.last())
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v5.material",
        })?
        .receivers
        .flat
        .signed_enthalpy_j_m2;
    let mut a = accumulate_native_daily_sink(
        result.envelope(),
        result.run_id(),
        result.lane_id(),
        result.day_index(),
        result.area_m2(),
        inventory,
        NativeDailySinkContext {
            allow_snow_contact: false,
            contact_scales: None,
            inward_snow: None,
            energy_scope: DailyEnergyScope::Separate,
            material_product_enthalpy_out_j_m2: Some(q),
            connected_lane,
        },
    )?;
    let plant_credits = result.plant_egress();
    a.authoritative.plant_export_mass_credit_kg_m2 =
        plant_credits.iter().map(|credit| credit.mass_kg_m2).sum();
    a.authoritative.plant_export_energy_credit_j_m2 = plant_credits
        .iter()
        .map(|credit| credit.enthalpy_j_m2)
        .sum();
    if a.authoritative.plant_export_mass_credit_kg_m2.to_bits()
        != a.authoritative.plant_export_mass_debit_kg_m2.to_bits()
        || a.authoritative.plant_export_energy_credit_j_m2.to_bits()
            != a.authoritative.plant_export_energy_debit_j_m2.to_bits()
    {
        return bad("native_daily_v5.plant_credit_parity");
    }
    let mut authoritative =
        serde_json::to_value(a.authoritative).map_err(|_| NativeDailySinkError::Serialize)?;
    authoritative
        .as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?
        .insert(
            "material_product_enthalpy_out_j_m2".to_owned(),
            serde_json::json!(q),
        );
    let post = result.biology().state_after();
    let ws = req(result.pmet_audit().water_stress(), "native_daily_v5.ws")?;
    let e = result.envelope();
    serde_json::to_vec(&serde_json::json!({"schema":"openwepp.native-daily-sink","version":5,"sink_id":{"run_id":result.run_id(),"lane_id":result.lane_id(),"day_ordinal":e.identity.day_ordinal,"day_interval_id":e.identity.day_interval_id},"binding":e.binding,"identity":e.identity,"requests":e.requests(),"rain_receipts":e.rain_receipts(),"initial_state":a.initial_state,"final_state":a.final_state,"authoritative":authoritative,"diagnostics":a.diagnostics,"residuals":a.residuals,"parameters_before":native_parameters_v5(&inventory.material_history().and_then(|h|h.last()).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v5.material"})?.event.parameters_before),"parameters_after":native_parameters_v5(&inventory.material_history().and_then(|h|h.last()).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v5.material"})?.event.parameters_after),"vegetation":vegetation_v5(result)?,"material":material,"next_day_seed":{"state":bio9(post),"water_stress":ws,"next_date":successor_date(&result.qualified_weather().calendar_date)?}})).map_err(|_|NativeDailySinkError::Serialize)
}

/// Closed V6 vegetated sink.  V5 is rendered first so its established field
/// order and arithmetic remain untouched; V6 adds only receipt-derived,
/// transient witness custody.
pub fn render_native_vegetated_daily_sink_v6(
    result: &DirectVegetatedNativeDailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    render_native_vegetated_daily_sink_v6_inner(result, false)
}

fn render_native_vegetated_daily_sink_v6_inner(
    result: &DirectVegetatedNativeDailyResult,
    connected_lane: bool,
) -> Result<Vec<u8>, NativeDailySinkError> {
    let v5 = render_native_vegetated_daily_sink_v5_inner(result, connected_lane)?;
    let mut value: serde_json::Value =
        serde_json::from_slice(&v5).map_err(|_| NativeDailySinkError::Serialize)?;
    let inventory = result.inventory();
    let mut hours = Vec::with_capacity(24);
    let mut uptake = None;
    for (ordinal, snapshot) in inventory.receipt_snapshots().enumerate() {
        let receipt = snapshot.thermal_receipt();
        let extra = openwepp_hillslope_orchestrator::NativeGroundV6BareReceiptExtra {
            energy_ownership: receipt.energy_ownership,
            inward_snow_drain_mass_kg_m2: receipt.ledger.inward_snow_drain_mass,
            inward_snow_drain_energy_j_m2: receipt.ledger.inward_snow_drain_energy,
        };
        if extra.energy_ownership
            != openwepp_hillslope_orchestrator::NativeGroundEnergyOwnership::SeparateLitter
            || extra.inward_snow_drain_mass_kg_m2.to_bits() != 0.0_f64.to_bits()
            || extra.inward_snow_drain_energy_j_m2.to_bits() != 0.0_f64.to_bits()
        {
            return bad("native_daily_v6.receipt_extra");
        }
        let physical =
            openwepp_hillslope_orchestrator::NativeGroundPhysicalOperandView::from(receipt);
        openwepp_hillslope_orchestrator::validate_v6_bare_physical_closure(
            snapshot.thermal_prestate(),
            snapshot.thermal_poststate(),
            inventory.admitted_parameters(),
            physical,
        )
        .map_err(|_| NativeDailySinkError::Closure {
            field: "native_daily_v6.physical_closure",
        })?;
        let post = state(
            snapshot.thermal_poststate(),
            &snapshot
                .thermal_post_soil_phases()
                .map_err(|_| NativeDailySinkError::Invalid {
                    field: "native_daily_v6.thermal_phase",
                })?,
        )?;
        let interval_id = snapshot.request().interval.interval_id;
        if ordinal == 23 {
            let demand = snapshot
                .v6_demand_scratch_m()
                .ok_or(NativeDailySinkError::Invalid {
                    field: "native_daily_v6.demand_scratch",
                })?;
            let pre = snapshot
                .v6_pre_swu_scratch_m()
                .ok_or(NativeDailySinkError::Invalid {
                    field: "native_daily_v6.pre_swu_scratch",
                })?;
            uptake = Some(
                serde_json::json!({"hour_ordinal":23,"interval_id":interval_id,"demand_scratch_m":demand,"pre_swu_scratch_m":pre}),
            );
        }
        hours.push(serde_json::json!({
            "hour_ordinal": ordinal,
            "interval_id": interval_id,
            "thermal_post_state": post,
            "receipt_extra": {"energy_ownership":"SeparateLitter","inward_snow_drain_mass_kg_m2":extra.inward_snow_drain_mass_kg_m2,"inward_snow_drain_energy_j_m2":extra.inward_snow_drain_energy_j_m2},
            "tile_drainage_after_m": snapshot.v6_tile_drainage_after_m(),
        }));
    }
    let top = value
        .as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?;
    if connected_lane {
        top.insert(
            "schema".to_owned(),
            serde_json::json!("openwepp.native-connected-lane"),
        );
        top.insert("version".to_owned(), serde_json::json!(1));
        let imports = result.packet().inter_ofe_liquid_receipts.iter().enumerate().map(|(hour, receipts)| {
            serde_json::json!({"hour_ordinal":hour,"interval_id":result.packet().requests[hour].interval.interval_id,"components":receipts.iter().map(|receipt| {
                let component = match receipt.component {
                    openwepp_hillslope_orchestrator::DirectNativeGroundInterOfeLiquidComponent::Wb14Runoff => "wb14_runoff",
                    openwepp_hillslope_orchestrator::DirectNativeGroundInterOfeLiquidComponent::TopSaturation => "top_saturation",
                    openwepp_hillslope_orchestrator::DirectNativeGroundInterOfeLiquidComponent::Lateral => "lateral",
                };
                serde_json::json!({"component":component,"mass_kg_m2":receipt.mass.as_kg_m2(),"enthalpy_j_m2":receipt.enthalpy.as_j_m2(),"receiver_lineage":receipt.receiver_lineage})
            }).collect::<Vec<_>>()})
        }).collect::<Vec<_>>();
        top.insert(
            "inter_ofe_liquid_receipts".to_owned(),
            serde_json::Value::Array(imports),
        );
    } else {
        top.insert("version".to_owned(), serde_json::json!(6));
    }
    top.insert("hydraulic_witness".to_owned(), serde_json::json!({"hours":hours,"uptake":uptake.ok_or(NativeDailySinkError::Invalid{field:"native_daily_v6.uptake"})?}));
    serde_json::to_vec(&value).map_err(|_| NativeDailySinkError::Serialize)
}

fn native_parameters_v5(
    p: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> serde_json::Value {
    serde_json::json!({"litter_depth_m":p.litter_depth_m,"litter_dry_density_kg_m3":p.litter_dry_density_kg_m3,"litter_specific_heat_j_kg_k":p.litter_specific_heat_j_kg_k,"soil_depth_m":p.soil_depth_m,"soil_porosity":p.soil_porosity,"soil_solid_heat_capacity_j_m3_k":p.soil_solid_heat_capacity_j_m3_k,"soil_suction_m":p.soil_suction_m,"soil_b":p.soil_b,"soil_solid_k_w_m_k":p.soil_solid_k_w_m_k,"soil_dry_k_w_m_k":p.soil_dry_k_w_m_k})
}

#[allow(dead_code)]
fn bio9(state: openwepp_hillslope_orchestrator::DirectGrowthStateSurface) -> serde_json::Value {
    serde_json::json!({"sumgdd":state.sumgdd,"live_biomass_kg_m2":state.live_biomass_kg_m2,"interception_live_biomass_kg_m2":state.interception_live_biomass_kg_m2,"canopy_height_m":state.canopy_height_m,"canopy_cover_fraction":state.canopy_cover_fraction,"leaf_area_index":state.leaf_area_index,"root_mass_kg_m2":state.root_mass_kg_m2,"root_depth_m":state.root_depth_m,"harvest_index":state.harvest_index})
}

#[allow(dead_code)]
fn successor_date(date: &str) -> Result<String, NativeDailySinkError> {
    let mut p = date.split('-').map(|x| x.parse::<u32>().ok());
    let (Some(y), Some(m), Some(d), None) = (
        p.next().flatten(),
        p.next().flatten(),
        p.next().flatten(),
        p.next(),
    ) else {
        return bad("native_daily_v5.date");
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return bad("native_daily_v5.date"),
    };
    if d == 0 || d > days {
        return bad("native_daily_v5.date");
    }
    Ok(if d < days {
        format!("{y:04}-{m:02}-{:02}", d + 1)
    } else if m < 12 {
        format!("{y:04}-{:02}-01", m + 1)
    } else {
        format!("{:04}-01-01", y + 1)
    })
}

fn validate_v5_plant_bijection(
    uptake: &[openwepp_hillslope_orchestrator::NativePmetLayerUptakeAudit],
    egress: &[openwepp_hillslope_orchestrator::DirectVegetatedPlantEgress],
) -> Result<(), NativeDailySinkError> {
    if egress.len()
        != uptake
            .iter()
            .filter(|row| row.actual_uptake_m() > 0.0)
            .count()
    {
        return bad("native_daily_v5.plant_bijection");
    }
    for (index, row) in uptake.iter().enumerate() {
        let actual = row.actual_uptake_m();
        if row.layer_index() != index || !actual.is_finite() || actual < 0.0 {
            return bad("native_daily_v5.plant_bijection");
        }
        let mut matches = egress.iter().filter(|edge| edge.donor_layer == index);
        let edge = matches.next();
        if matches.next().is_some() {
            return bad("native_daily_v5.plant_bijection");
        }
        match (actual > 0.0, edge) {
            (false, None) => {}
            (true, Some(edge))
                if edge.mass_kg_m2.to_bits() == (actual * 1000.0).to_bits()
                    && edge.enthalpy_j_m2.is_finite()
                    && edge.donor_id == format!("soil-layer:{index}")
                    && edge.receiver_id == "native-hydraulic-Plant" => {}
            _ => return bad("native_daily_v5.plant_bijection"),
        }
    }
    Ok(())
}

#[allow(dead_code)]
fn vegetation_v5(
    result: &DirectVegetatedNativeDailyResult,
) -> Result<serde_json::Value, NativeDailySinkError> {
    let biology = result.biology();
    let weather = result.qualified_weather();
    let initial = result.initial_biology();
    let source = result.pmet_source();
    let atmosphere = result.pmet_atmospheric();
    let audit = result.pmet_audit();
    let egress = result.plant_egress();
    let packet = result.packet();
    validate_v5_plant_bijection(audit.uptake(), &egress)?;
    let uptake = audit.uptake().iter().map(|layer| -> Result<serde_json::Value, NativeDailySinkError> {
        let donor_id = format!("soil-layer:{}", layer.layer_index());
        let edge = egress.iter().find(|edge| edge.donor_layer == layer.layer_index());
        if layer.actual_uptake_m() > 0.0 && edge.is_none() { return bad("native_daily_v5.plant_edge"); }
        Ok(serde_json::json!({"layer_index":layer.layer_index(),"root_overlap_m":layer.root_overlap_m(),"pre_liquid_kg_m2":layer.pre_liquid_kg_m2(),"pre_ice_kg_m2":layer.pre_ice_kg_m2(),"residual_water_m":layer.residual_water_m(),"field_capacity_m":layer.field_capacity_m(),"upper_limit_m":layer.upper_limit_m(),"potential_uptake_m":layer.potential_uptake_m(),"actual_uptake_m":layer.actual_uptake_m(),"plant_enthalpy_j_m2":edge.map_or(0.0, |x| x.enthalpy_j_m2),"donor_id":edge.map_or(donor_id.as_str(), |x| x.donor_id.as_str()),"receiver_id":edge.map_or("native-hydraulic-Plant", |x| x.receiver_id.as_str())}))
    }).collect::<Result<Vec<_>, _>>()?;
    let pmet = serde_json::json!({"source":{"sidecar_sha256":source.sidecar_sha256,"sidecar_utf8":source.sidecar_utf8,"management_crop_name":source.management_crop_name,"sidecar_crop_key":source.sidecar_crop_key,"latitude_degrees":source.latitude_degrees,"elevation_m":source.elevation_m,"dew_point_c":source.dew_point_c,"wind10m_m_s":source.wind10m_m_s,"provenance":{"producer_id":source.provenance_producer_id,"source_uri":source.provenance_source_uri,"method":source.provenance_method,"assumptions":source.provenance_assumptions}},"line_index":source.line_index,"source_kcb":source.kcb,"source_rawp":source.rawp,"source_label":source.source_label,"radiation_ly":weather.radiation_mj_m2/0.04184,"radpot_ly":atmosphere.radpot_ly,"pressure_kpa":atmosphere.pressure_kpa,"vapor_pressure_kpa":atmosphere.vapor_pressure_kpa,"relative_humidity_pct":atmosphere.relative_humidity_pct,"reference_wind_m_s":atmosphere.reference_wind_m_s,"eto_mm_day":req(audit.eto_mm_day(),"native_daily_v5.eto")?,"kcb_adjusted":req(audit.kcb_adjusted(),"native_daily_v5.kcb")?,"potential_demand_m":audit.demand_m(),"actual_transpiration_m":req(audit.ep_m(),"native_daily_v5.ep")?,"management_pltol":req(audit.management_pltol(),"native_daily_v5.pltol")?,"witness_id":packet.root_demand.source_lineage});
    let prior = biology.state_before();
    let post = biology.state_after();
    let initial_date =
        result
            .envelope()
            .binding
            .epoch_utc
            .get(..10)
            .ok_or(NativeDailySinkError::Invalid {
                field: "native_daily_v5.initial_date",
            })?;
    let management_sha256 =
        initial
            .v3_management_sha256()
            .ok_or(NativeDailySinkError::Invalid {
                field: "native_daily_v5.management_sha256",
            })?;
    Ok(
        serde_json::json!({"initial_source":{"mode":"MODELED_COLD_START","binding":result.envelope().binding,"date":initial_date,"management_sha256":management_sha256,"management_ofe_index":initial.management_ofe_index(),"management_crop_name":source.management_crop_name,"state":bio9(*initial.state()),"water_stress":initial.water_stress()},"prior":bio9(prior),"post":bio9(post),"weather":{"temperature_max_c":weather.temperature_max_c,"temperature_min_c":weather.temperature_min_c,"radiation_mj_m2":weather.radiation_mj_m2,"monthly_temperature_max_c":weather.monthly_temperature_max_c,"monthly_temperature_min_c":weather.monthly_temperature_min_c},"par_mj_m2":biology.par(),"potential_biomass_increment_kg_m2":biology.daily_biomass_increment_kg_m2(),"actual_biomass_delta_kg_m2":post.live_biomass_kg_m2-prior.live_biomass_kg_m2,"senescence_kg_m2":0.0,"prior_water_stress":biology.water_stress(),"temperature_stress":biology.temperature_stress(),"growth_regulator":biology.regulation_factor(),"pmet":pmet,"uptake":uptake,"final_water_stress":req(audit.water_stress(),"native_daily_v5.ws")?}),
    )
}

fn material_history_v5(
    result: &DirectVegetatedNativeDailyResult,
) -> Result<openwepp_hillslope_orchestrator::MaterialHistoryV5, NativeDailySinkError> {
    let inventory = result.inventory();
    let genesis = inventory
        .material_genesis()
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v5.material_genesis",
        })?;
    let history = inventory
        .material_history()
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v5.material_history",
        })?;
    openwepp_hillslope_orchestrator::project_material_history_v5(genesis, history).map_err(|_| {
        NativeDailySinkError::Invalid {
            field: "native_daily_v5.material_history",
        }
    })
}

#[allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "The sink renders one ordered receipt-derived custody record with its authoritative accumulators."
)]
fn accumulate_native_daily_sink(
    e: &openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope,
    run_id: u64,
    lane_id: u32,
    day_index: usize,
    area_m2: f64,
    inventory: &DirectNativeDailyInventory,
    context: NativeDailySinkContext<'_>,
) -> Result<NativeDailySinkAccumulation, NativeDailySinkError> {
    let NativeDailySinkContext {
        allow_snow_contact,
        contact_scales,
        inward_snow,
        energy_scope,
        material_product_enthalpy_out_j_m2,
        connected_lane,
    } = context;
    if (!connected_lane && lane_id != 0) || inventory.receipt_count() != 24 {
        return bad("native_daily.cardinality");
    }
    if let Some(inward) = inward_snow {
        for (mass, enthalpy) in inward {
            if !mass.is_finite() || !enthalpy.is_finite() || *mass < 0. {
                return bad("native_daily.inward_snow_drain");
            }
        }
    }
    if run_id != e.binding.run_id
        || area_m2.to_bits() != e.binding.area_m2.to_bits()
        || u64::try_from(day_index).ok() != Some(e.identity.day_ordinal)
        || e.identity.day_interval_id
            != e.identity
                .day_ordinal
                .checked_add(1)
                .ok_or(NativeDailySinkError::Invalid {
                    field: "native_daily.identity",
                })?
    {
        return bad("native_daily.identity");
    }
    let initial = state(inventory.initial_state(), inventory.initial_soil_phases())?;
    let final_state = state(inventory.final_state(), inventory.final_soil_phases())?;
    let mut a = Auth::default();
    let mut sc = Scales::default();
    let mut hs = Vec::with_capacity(24);
    let mut ws = Vec::with_capacity(24);
    let (mut melt, mut freeze) = (0., 0.);
    let (mut vapor_in, mut vapor_out) = (0., 0.);
    for (h, s) in inventory.receipt_snapshots().enumerate() {
        let h8 = u8::try_from(h).map_err(|_| NativeDailySinkError::Invalid {
            field: "native_daily.hour",
        })?;
        let req = &e.requests()[h];
        let rain = &e.rain_receipts()[h];
        if s.request().interval.interval_id != req.interval_id
            || rain.interval_id != req.interval_id
        {
            return bad("native_daily.interval_identity");
        }
        let rr = s.thermal_receipt();
        let l = &rr.ledger;
        if let Some(inward) = inward_snow
            && (l.inward_snow_drain_mass.to_bits() != inward[h].0.to_bits()
                || l.inward_snow_drain_energy.to_bits() != inward[h].1.to_bits())
        {
            return bad("native_daily.inward_snow_drain_pair");
        }
        // The native inventory has already closure-validated `l` as the raw
        // adaptive thermal integral.  Publication deliberately substitutes
        // only the sealed supplied-rain custody fields before accumulating
        // public/authenticated totals, avoiding a rounded add/subtract rebase.
        let mut public_ledger = l.clone();
        public_ledger.rain_mass_in = rain.mass_kg_m2;
        public_ledger.rain_energy_in = rain.enthalpy_j_m2;
        add(
            &mut a,
            &mut sc,
            &public_ledger,
            rr,
            allow_snow_contact,
            contact_scales.map_or(rr.snow_contact_out.abs(), |scales| scales[h]),
        )?;
        vapor_in += l.vapor_energy_in;
        vapor_out += l.vapor_energy_out;
        let (edges, p) = edges(&s, &mut a, &mut sc)?;
        a.plant_export_mass_debit_kg_m2 += p.0;
        a.plant_export_mass_credit_kg_m2 += p.1;
        a.plant_export_energy_debit_j_m2 += p.2;
        a.plant_export_energy_credit_j_m2 += p.3;
        let pre = state(
            s.thermal_prestate(),
            &s.thermal_pre_soil_phases()
                .map_err(|_| NativeDailySinkError::Invalid {
                    field: "native_daily.pre_phase",
                })?,
        )?;
        let post = state(
            s.transport_poststate(),
            &s.transport_post_soil_phases()
                .map_err(|_| NativeDailySinkError::Invalid {
                    field: "native_daily.post_phase",
                })?,
        )?;
        let sm = rr.soil_melt.clone();
        let sf = rr.soil_freeze.clone();
        let tm = s
            .transport_soil_melt()
            .iter()
            .map(|x| x.as_kg_m2())
            .collect::<Vec<_>>();
        let tf = s
            .transport_soil_freeze()
            .iter()
            .map(|x| x.as_kg_m2())
            .collect::<Vec<_>>();
        if [sm.len(), sf.len(), tm.len(), tf.len()]
            .iter()
            .any(|x| *x != initial.soil.len())
        {
            return bad("native_daily.phase_cardinality");
        }
        melt += l.melt + sm.iter().sum::<f64>() + tm.iter().sum::<f64>();
        freeze += l.freeze + sf.iter().sum::<f64>() + tf.iter().sum::<f64>();
        let w = s.wb14_partition();
        wb(&w, l)?;
        ws.push(Wb {
            hour_ordinal: h8,
            ingress_kg_m2: w.ingress_mass.as_kg_m2(),
            infiltration_kg_m2: w.infiltration_mass.as_kg_m2(),
            retention_kg_m2: w.retention_mass.as_kg_m2(),
            runoff_kg_m2: w.runoff_mass.as_kg_m2(),
            ingress_j_m2: w.ingress_energy.as_j_m2(),
            infiltration_j_m2: w.infiltration_energy.as_j_m2(),
            retention_j_m2: w.retention_energy.as_j_m2(),
            runoff_j_m2: w.runoff_energy.as_j_m2(),
        });
        hs.push(Hour {
            hour_ordinal: h8,
            interval_id: req.interval_id,
            receipt_id: rain.receipt_id.clone(),
            pre_state: pre,
            post_state: post,
            ledger: Ledger {
                liquid_in_kg_m2: l.liquid_in,
                liquid_out_kg_m2: l.liquid_out,
                ice_in_kg_m2: l.ice_in,
                ice_out_kg_m2: l.ice_out,
                rain_mass_in_kg_m2: rain.mass_kg_m2,
                drain_mass_out_kg_m2: l.drain_mass_out,
                liquid_energy_in_j_m2: l.liquid_energy_in,
                liquid_energy_out_j_m2: l.liquid_energy_out,
                ice_energy_in_j_m2: l.ice_energy_in,
                ice_energy_out_j_m2: l.ice_energy_out,
                rain_energy_in_j_m2: rain.enthalpy_j_m2,
                drain_energy_out_j_m2: l.drain_energy_out,
                vapor_energy_in_j_m2: l.vapor_energy_in,
                vapor_energy_out_j_m2: l.vapor_energy_out,
                litter_melt_kg_m2: l.melt,
                litter_freeze_kg_m2: l.freeze,
                q_sw_j_m2: rr.q_sw,
                q_lw_j_m2: rr.q_lw,
                sensible_j_m2: rr.sensible,
            },
            top_litter_debit_j_m2: rr.top_litter_debit,
            top_soil_credit_j_m2: rr.top_soil_credit,
            internal_owner_debits_j_m2: rr.internal_owner_debits.clone(),
            internal_receiver_credits_j_m2: rr.internal_receiver_credits.clone(),
            soil_melt_kg_m2: sm,
            soil_freeze_kg_m2: sf,
            transport_soil_melt_kg_m2: tm,
            transport_soil_freeze_kg_m2: tf,
            snow_contact_out_j_m2: rr.snow_contact_out,
            edges,
        });
    }
    let inward = inward_snow.map_or((0., 0.), |items| {
        items.iter().fold((0., 0.), |a, b| (a.0 + b.0, a.1 + b.1))
    });
    let residuals = closure_scoped(
        &initial,
        &final_state,
        &a,
        &mut sc,
        ClosureContext {
            allow_snow_contact,
            phase: PhaseClosure {
                melt,
                freeze,
                inward_snow: inward,
            },
            energy_scope,
            material_product_enthalpy_out_j_m2,
        },
    )?;
    if (vapor_in - (a.liquid_energy_in_j_m2 + a.ice_energy_in_j_m2)).abs()
        > 1e-6
            + 1e-8 * (vapor_in.abs() + a.liquid_energy_in_j_m2.abs() + a.ice_energy_in_j_m2.abs())
    {
        return Err(NativeDailySinkError::Closure {
            field: "vapor_energy_in",
        });
    }
    if (vapor_out - (a.liquid_energy_out_j_m2 + a.ice_energy_out_j_m2)).abs()
        > 1e-6
            + 1e-8
                * (vapor_out.abs() + a.liquid_energy_out_j_m2.abs() + a.ice_energy_out_j_m2.abs())
    {
        return Err(NativeDailySinkError::Closure {
            field: "vapor_energy_out",
        });
    }
    let d = Diagnostics {
        hourly: hs,
        vapor_energy_in_j_m2: vapor_in,
        vapor_energy_out_j_m2: vapor_out,
        wb14_partitions: ws,
        gross_melt_kg_m2: melt,
        gross_freeze_kg_m2: freeze,
    };
    Ok(NativeDailySinkAccumulation {
        initial_state: initial,
        final_state,
        authoritative: a,
        diagnostics: d,
        residuals,
    })
}

#[allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "V1 owns the origin seal and final plant-free serialization."
)]
fn render_native_daily_sink_inner(
    r: &DirectSuppliedNativeDailyResult,
    expected_origin: openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin,
    allow_snow_contact: bool,
    contact_scales: Option<&[f64; 24]>,
    inward_snow: Option<&[(f64, f64); 24]>,
    energy_scope: DailyEnergyScope,
) -> Result<Vec<u8>, NativeDailySinkError> {
    if r.origin() != expected_origin {
        return bad("native_daily.v2_origin");
    }
    let e = r.envelope();
    let accumulation = accumulate_native_daily_sink(
        e,
        r.run_id(),
        r.lane_id(),
        r.day_index(),
        r.area_m2(),
        r.inventory(),
        NativeDailySinkContext {
            allow_snow_contact,
            contact_scales,
            inward_snow,
            energy_scope,
            material_product_enthalpy_out_j_m2: None,
            connected_lane: false,
        },
    )?;
    serde_json::to_vec(&Sink {
        schema: "openwepp.native-daily-sink",
        version: 1,
        sink_id: SinkId {
            run_id: r.run_id(),
            lane_id: r.lane_id(),
            day_ordinal: e.identity.day_ordinal,
            day_interval_id: e.identity.day_interval_id,
        },
        binding: &e.binding,
        identity: &e.identity,
        requests: e.requests(),
        rain_receipts: e.rain_receipts(),
        initial_state: accumulation.initial_state,
        final_state: accumulation.final_state,
        authoritative: accumulation.authoritative,
        diagnostics: accumulation.diagnostics,
        residuals: accumulation.residuals,
        plant_free: r.qualified_plant_free().declaration(),
    })
    .map_err(|_| NativeDailySinkError::Serialize)
}

/// NG37 V2 cold-custody publication.  This never calls the V1 renderer:
/// origin separation is part of the public serialization boundary.
#[allow(
    clippy::too_many_lines,
    reason = "V2 rendering binds all 48 retained clocks before public serialization."
)]
pub fn render_native_daily_sink_v2(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    let result = joined.result();
    let clocks = joined.clocks();
    let custody = joined.custody();
    if result.origin() != openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin::V2Cold
        || clocks.len() != 48
        || joined.has_litter_phase_continuation()
        || result.receipt_count() != 24
        || custody.run_id != result.run_id()
        || custody.day_ordinal != result.day_index() as u64
        || clocks.first().is_none_or(|clock| {
            clock.identity().clock().ordinal != custody.day_ordinal.saturating_mul(48)
        })
    {
        return bad("native_daily_v2.custody");
    }
    // Reuse the ordered V1 audit transaction verbatim.  Its public V1 entry
    // point remains origin-sealed; only this V2 owner can request the shared
    // calculation for a V2 candidate.
    let contact_scales = v2_contact_scales(result, clocks)?;
    let bytes = render_native_daily_sink_inner(
        result,
        openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin::V2Cold,
        true,
        Some(&contact_scales),
        None,
        DailyEnergyScope::Separate,
    )?;
    let mut body: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| NativeDailySinkError::Serialize)?;
    let publication = custody;
    let records = clocks.iter().enumerate().map(|(index, record)| -> Result<serde_json::Value, NativeDailySinkError> {
        let identity = record.identity();
        let clock = identity.clock();
        let receipt = record.ground_receipt();
        let ground = serde_json::json!({
            "pre_state": state(record.pre_ground(), record.pre_ground_phases())?,
            "post_state": state(record.post_ground(), record.post_ground_phases())?,
            "ledger": ledger_value(&receipt.ledger, receipt),
            "top_litter_debit_j_m2": receipt.top_litter_debit,
            "top_soil_credit_j_m2": receipt.top_soil_credit,
            "internal_owner_debits_j_m2": receipt.internal_owner_debits,
            "internal_receiver_credits_j_m2": receipt.internal_receiver_credits,
            "soil_melt_kg_m2": receipt.soil_melt,
            "soil_freeze_kg_m2": receipt.soil_freeze,
            "snow_contact_out_j_m2": receipt.snow_contact_out,
        });
        let snow = record.report().map_or_else(|| serde_json::json!({
            "frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,
            "vapor_out_j_m2":0.0,"sw_j_m2":0.0,"lw_j_m2":0.0,
            "sensible_in_j_m2":0.0,"contact_in_j_m2":0.0,
        }), |report| serde_json::json!({
            "frost_kg_m2":report.frost.as_kg_m2(),
            "sublimation_kg_m2":report.sublimation.as_kg_m2(),
            "vapor_in_j_m2":report.vapor_in.as_j_m2(), "vapor_out_j_m2":report.vapor_out.as_j_m2(),
            "sw_j_m2":report.snow_sw.as_j_m2(), "lw_j_m2":report.snow_lw.as_j_m2(),
            "sensible_in_j_m2":report.snow_sensible.as_j_m2(),
            "contact_in_j_m2":report.litter_to_snow.as_j_m2(),
        }));
        let radiation = record.radiation().map_or(serde_json::Value::Null, |custody| {
            let geometry = custody.geometry();
            serde_json::json!({
                "raw_basis_sha256":publication.raw_basis_sha256,
                "latitude_deg":publication.latitude_deg,
                "longitude_deg":publication.longitude_deg,
                "utc_year":publication.utc_year,
                "utc_day_of_year":publication.utc_day_of_year,
                "hour_start_epoch_s":clock.exact_start_seconds - (index % 2) as u64 * 1800,
                "daylight_clock_mask":geometry.daylight_clock_mask(),
                "effective_cosine":geometry.effective_cosine(),
                "hourly_sw_w_m2":geometry.hourly_shortwave_w_m2(),
                "clock_sw_w_m2":geometry.clock_shortwave_w_m2()[usize::from(custody.clock_index())],
                "lw_down_w_m2":custody.lw_down_w_m2(),
                "carried_fraction":custody.pre_carried_fraction(),
            })
        });
        Ok(serde_json::json!({
            "identity":{"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds},
            "request_interval_id":record.request().interval.interval_id,
            "thermal_interval_id": identity.thermal_interval_id(),
            "cover_proposal_id": identity.cover_proposal_id(),
            "pre_snow": snow_state(record.pre_snow()),
            "post_snow": snow_state(record.post_snow()),
            "pre_cover":{"fraction":record.pre_cover().fraction().get(),"history_kg_m2":record.pre_cover().history().get(),"prior_drainage_kg_m2":record.pre_cover().prior_drainage().get(),"shape_exponent":record.pre_cover().shape_exponent(),"sigma_topo_m":record.pre_cover().site().sigma_topo_m,"next_clock":{"tile":record.pre_cover().next_clock().tile,"provider":record.pre_cover().next_clock().provider,"ordinal":record.pre_cover().next_clock().ordinal,"exact_start_seconds":record.pre_cover().next_clock().exact_start_seconds,"exact_end_seconds":record.pre_cover().next_clock().exact_end_seconds}},
            "post_cover":{"fraction":record.post_cover().fraction().get(),"history_kg_m2":record.post_cover().history().get(),"prior_drainage_kg_m2":record.post_cover().prior_drainage().get(),"shape_exponent":record.post_cover().shape_exponent(),"sigma_topo_m":record.post_cover().site().sigma_topo_m,"next_clock":{"tile":record.post_cover().next_clock().tile,"provider":record.post_cover().next_clock().provider,"ordinal":record.post_cover().next_clock().ordinal,"exact_start_seconds":record.post_cover().next_clock().exact_start_seconds,"exact_end_seconds":record.post_cover().next_clock().exact_end_seconds}},
            "endpoint_receipt":custody.endpoint_receipts_json[index].as_ref().map_or(Ok(serde_json::Value::Null), |raw| serde_json::from_str(raw).map_err(|_| NativeDailySinkError::Invalid { field:"native_daily_v2.endpoint" }))?,
            "ground":ground, "snow":snow, "radiation":radiation,
        }))
    }).collect::<Result<Vec<_>, _>>()?;
    let object = body
        .as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?;
    object.insert("version".to_string(), serde_json::json!(2));
    let first = records.first().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v2.clocks",
    })?;
    let last = records.last().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v2.clocks",
    })?;
    let initial_snow = first
        .get("pre_snow")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let final_snow = last
        .get("post_snow")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let initial_cover = first
        .get("pre_cover")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let final_cover = last
        .get("post_cover")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let snow_residuals = v2_snow_residuals(&records)?;
    let ground = object
        .get("residuals")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let combined_residuals = v2_combined_residuals(&ground, &snow_residuals)?;
    object.insert(
        "cold_snow".to_string(),
        serde_json::json!({
            "control":"ASSUMED_FOR_EXECUTION", "raw_basis_sha256":custody.raw_basis_sha256,
            "initial_snow":initial_snow, "final_snow":final_snow,
            "initial_cover":initial_cover, "final_cover":final_cover, "clocks":records,
            "snow_residuals":snow_residuals, "combined_residuals":combined_residuals,
        }),
    );
    serde_json::to_vec(&body).map_err(|_| NativeDailySinkError::Serialize)
}

/// NG40 phase-capable publication.  Its caller selects this only after the
/// sealed ordinary transaction reports an actual phase continuation; all-cold
/// days continue through `render_native_daily_sink_v2` unchanged.
fn render_cold_clock(
    record: &openwepp_hillslope_orchestrator::NativeGroundGenericColdClock,
    index: usize,
    custody: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
) -> Result<serde_json::Value, NativeDailySinkError> {
    let identity = record.identity();
    let clock = identity.clock();
    let receipt = record.ground_receipt();
    let ground = serde_json::json!({"pre_state":state(record.pre_ground(),record.pre_ground_phases())?,"post_state":state(record.post_ground(),record.post_ground_phases())?,"ledger":ledger_value(&receipt.ledger,receipt),"top_litter_debit_j_m2":receipt.top_litter_debit,"top_soil_credit_j_m2":receipt.top_soil_credit,"internal_owner_debits_j_m2":receipt.internal_owner_debits,"internal_receiver_credits_j_m2":receipt.internal_receiver_credits,"soil_melt_kg_m2":receipt.soil_melt,"soil_freeze_kg_m2":receipt.soil_freeze,"snow_contact_out_j_m2":receipt.snow_contact_out});
    let snow = record.report().map_or_else(|| serde_json::json!({"frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,"vapor_out_j_m2":0.0,"sw_j_m2":0.0,"lw_j_m2":0.0,"sensible_in_j_m2":0.0,"contact_in_j_m2":0.0}), |r| serde_json::json!({"frost_kg_m2":r.frost.as_kg_m2(),"sublimation_kg_m2":r.sublimation.as_kg_m2(),"vapor_in_j_m2":r.vapor_in.as_j_m2(),"vapor_out_j_m2":r.vapor_out.as_j_m2(),"sw_j_m2":r.snow_sw.as_j_m2(),"lw_j_m2":r.snow_lw.as_j_m2(),"sensible_in_j_m2":r.snow_sensible.as_j_m2(),"contact_in_j_m2":r.litter_to_snow.as_j_m2()}));
    let radiation = record.radiation().map_or(serde_json::Value::Null, |r| { let g=r.geometry(); serde_json::json!({"raw_basis_sha256":custody.raw_basis_sha256,"latitude_deg":custody.latitude_deg,"longitude_deg":custody.longitude_deg,"utc_year":custody.utc_year,"utc_day_of_year":custody.utc_day_of_year,"hour_start_epoch_s":clock.exact_start_seconds-(index%2)as u64*1800,"daylight_clock_mask":g.daylight_clock_mask(),"effective_cosine":g.effective_cosine(),"hourly_sw_w_m2":g.hourly_shortwave_w_m2(),"clock_sw_w_m2":g.clock_shortwave_w_m2()[usize::from(r.clock_index())],"lw_down_w_m2":r.lw_down_w_m2(),"carried_fraction":r.pre_carried_fraction()}) });
    Ok(
        serde_json::json!({"identity":{"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds},"request_interval_id":record.request().interval.interval_id,"thermal_interval_id":identity.thermal_interval_id(),"cover_proposal_id":identity.cover_proposal_id(),"pre_snow":snow_state(record.pre_snow()),"post_snow":snow_state(record.post_snow()),"pre_cover":{"fraction":record.pre_cover().fraction().get(),"history_kg_m2":record.pre_cover().history().get(),"prior_drainage_kg_m2":record.pre_cover().prior_drainage().get(),"shape_exponent":record.pre_cover().shape_exponent(),"sigma_topo_m":record.pre_cover().site().sigma_topo_m,"next_clock":{"tile":record.pre_cover().next_clock().tile,"provider":record.pre_cover().next_clock().provider,"ordinal":record.pre_cover().next_clock().ordinal,"exact_start_seconds":record.pre_cover().next_clock().exact_start_seconds,"exact_end_seconds":record.pre_cover().next_clock().exact_end_seconds}},"post_cover":{"fraction":record.post_cover().fraction().get(),"history_kg_m2":record.post_cover().history().get(),"prior_drainage_kg_m2":record.post_cover().prior_drainage().get(),"shape_exponent":record.post_cover().shape_exponent(),"sigma_topo_m":record.post_cover().site().sigma_topo_m,"next_clock":{"tile":record.post_cover().next_clock().tile,"provider":record.post_cover().next_clock().provider,"ordinal":record.post_cover().next_clock().ordinal,"exact_start_seconds":record.post_cover().next_clock().exact_start_seconds,"exact_end_seconds":record.post_cover().next_clock().exact_end_seconds}},"endpoint_receipt":custody.endpoint_receipts_json[index].as_ref().map_or(Ok(serde_json::Value::Null),|raw|serde_json::from_str(raw).map_err(|_|NativeDailySinkError::Invalid{field:"native_daily_v2.endpoint"}))?,"ground":ground,"snow":snow,"radiation":radiation}),
    )
}

pub fn render_native_daily_sink_v3(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    render_native_daily_sink_phase_inner(joined, false)
}

fn render_native_daily_sink_phase_inner(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
    permit_common_node: bool,
) -> Result<Vec<u8>, NativeDailySinkError> {
    if !joined.has_phase_continuation() || joined.has_litter_phase_continuation() {
        return bad("native_daily_v3.phase");
    }
    // V3 has no segmented common-node grammar.  Refuse rather than omit the
    // prefix/contact/common/bare ledgers or mislabel them as phase custody.
    if joined.has_common_node_continuation() && !permit_common_node {
        return bad("native_daily_v3.common_node_requires_v4");
    }
    let result = joined.result();
    let clocks = joined.clocks();
    let custody = joined.custody();
    v3_phase_preflight(result, clocks)?;
    let contact_scales = v2_contact_scales(result, clocks)?;
    let inward = v3_inward_drainage(clocks);
    // V2's snow residual grammar is deliberately cold-only, so phase days
    // start from the shared ground audit rather than attempting V2 emission.
    let bytes = render_native_daily_sink_inner(
        result,
        openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin::V2Cold,
        true,
        Some(&contact_scales),
        Some(&inward),
        DailyEnergyScope::Separate,
    )?;
    let mut body: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| NativeDailySinkError::Serialize)?;
    let mut phase_ids = Vec::new();
    let mut phase_clocks = Vec::with_capacity(48);
    let mut daily = [0.0_f64; 16];
    let (mut daily_mass_residual, mut daily_mass_scale) = (0.0, 0.0);
    let (mut daily_energy_residual, mut daily_energy_scale) = (0.0, 0.0);
    for (index, record) in clocks.iter().enumerate() {
        let Some(phase) = record.phase() else {
            phase_clocks.push(serde_json::json!({"kind":"cold_v2","cold":render_cold_clock(record,index,custody)?}));
            continue;
        };
        let values = v3_phase_values!(phase);
        let clock = record.identity().clock();
        let cold_record = render_cold_clock(record, index, custody)?;
        let history_receipts = v3_history_receipts(record, custody)?;
        let identity = serde_json::json!({
            "tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,
            "exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds,
        });
        phase_ids.push(identity.clone());
        for (slot, value) in values[..16].iter().copied().enumerate() {
            finite(value)?;
            daily[slot] += value;
        }
        let endpoint =
            custody.endpoint_receipts_json[index]
                .as_ref()
                .map_or(Ok((0., 0.)), |raw| {
                    let value: serde_json::Value =
                        serde_json::from_str(raw).map_err(|_| NativeDailySinkError::Invalid {
                            field: "native_daily_v3.endpoint",
                        })?;
                    Ok((
                        v2_number(&value, "mass_kg_m2")?,
                        v2_number(&value, "enthalpy_j_m2")?,
                    ))
                })?;
        let post = record.post_snow().ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.post_snow",
        })?;
        let post_mass = post.upper_mass().as_kg_m2();
        let post_energy = post.upper_enthalpy().as_j_m2();
        let (mass_residual, energy_residual, mass_scale, energy_scale) =
            v3_phase_residuals(values, endpoint, post_mass, post_energy);
        daily_mass_residual += mass_residual;
        daily_energy_residual += energy_residual;
        daily_mass_scale += mass_scale;
        daily_energy_scale += energy_scale;
        phase_clocks.push(v3_phase_clock(
            record,
            values,
            &identity,
            &history_receipts,
            &cold_record,
        )?);
    }
    v3_finish_publication(
        &mut body,
        clocks,
        custody,
        &V3Publication {
            phase_ids,
            phase_clocks,
            daily,
            daily_mass_residual,
            daily_mass_scale,
            daily_energy_residual,
            daily_energy_scale,
        },
    )?;
    serde_json::to_vec(&body).map_err(|_| NativeDailySinkError::Serialize)
}

/// Version-4 emission owns the common-node branch explicitly.  It starts from
/// the independently closed hourly audit, then replaces every common-node
/// clock with its retained segmented custody before serialization.
#[allow(clippy::too_many_lines)] // V4 rendering preserves all owner and gross-ledger fields in one schema transaction.
pub fn render_native_daily_sink_v4(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    if !joined.has_common_node_continuation() || joined.has_litter_phase_continuation() {
        return bad("native_daily_v4.common_node");
    }
    render_native_daily_sink_v4_or_v7(joined, false)
}

/// Revision-58 public wire.  V7 is selected only for a retained accepted
/// history; V4 never relabels or accepts that history.
pub fn render_native_daily_sink_v7(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
) -> Result<Vec<u8>, NativeDailySinkError> {
    if !joined.has_litter_phase_continuation() {
        return bad("native_daily_v7.litter_phase");
    }
    render_native_daily_sink_v4_or_v7(joined, true)
}

#[allow(clippy::too_many_lines)] // V4/V7 share one closed 48-clock transaction, selected before rendering.
fn render_native_daily_sink_v4_or_v7(
    joined: &openwepp_hillslope_orchestrator::DirectV2DailyResult,
    v7: bool,
) -> Result<Vec<u8>, NativeDailySinkError> {
    let inward_drainage = v3_inward_drainage(joined.clocks());
    let bytes = render_native_daily_sink_inner(
        joined.result(),
        openwepp_hillslope_orchestrator::DirectSuppliedNativeDailyOrigin::V2Cold,
        true,
        None,
        Some(&inward_drainage),
        DailyEnergyScope::OwnerEpochs,
    )?;
    let mut body: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| NativeDailySinkError::Serialize)?;
    let clocks = joined.clocks();
    let custody = joined.custody();
    let mut ids = Vec::new();
    let mut litter_ids = Vec::new();
    let mut basis = None;
    let mut rendered = Vec::with_capacity(clocks.len());
    let mut continuation = [0.0_f64; 4];
    for (index, record) in clocks.iter().enumerate() {
        if let Some(history) = record.litter_phase_history_json() {
            if !v7 {
                return bad("native_daily_v4.litter_phase");
            }
            let cold = render_cold_clock(record, index, custody)?;
            let clock = record.identity().clock();
            let identity = serde_json::json!({"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds});
            litter_ids.push(identity.clone());
            rendered.push(serde_json::json!({"kind":"litter_phase_v7","litter_phase":{"identity":identity,"request_interval_id":record.request().interval.interval_id,"thermal_interval_id":record.identity().thermal_interval_id(),"cover_proposal_id":record.identity().cover_proposal_id(),"pre_snow":cold["pre_snow"],"post_snow":cold["post_snow"],"pre_cover":cold["pre_cover"],"post_cover":cold["post_cover"],"endpoint_receipt":cold["endpoint_receipt"],"ground":cold["ground"],"snow":cold["snow"],"radiation":cold["radiation"],"phase_history":history}}));
        } else if let Some(common) = record.common_node() {
            let balance = common_node_balance(
                &common.contact,
                &common.common,
                &common.contact_ground,
                &common.common_ground,
                &common.integrals,
            )?;
            common_node_require_balance(balance)?;
            for (total, value) in continuation.iter_mut().zip(balance) {
                *total += value;
            }
            let clock = record.identity().clock();
            ids.push(serde_json::json!({"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds}));
            let clock_basis = serde_json::json!({"id":common.basis_id,"sha256":common.basis_sha256,"primitive_sha256":common.basis_primitive_sha256,"factor_sha256":common.basis_factor_sha256,"source_sha256":common.basis_source_sha256});
            basis = Some(clock_basis.clone());
            let cold = render_cold_clock(record, index, custody)?;
            let pre = serde_json::json!({"snow":snow_state(record.pre_snow()),"litter_total_kg_m2":record.pre_ground().litter.total_water.as_kg_m2(),"litter_liquid_kg_m2":record.pre_ground().litter.liquid.as_kg_m2(),"litter_ice_kg_m2":record.pre_ground().litter.ice.as_kg_m2(),"litter_enthalpy_j_m2":record.pre_ground().litter.enthalpy.as_j_m2(),"litter_temperature_k":record.pre_ground().litter.temperature.as_kelvin()});
            let event = common_node_state(&common.contact);
            let post = common_node_state(&common.common);
            let prefix_ground = segment_ground(
                record.pre_ground(),
                record.pre_ground_phases(),
                &common.prefix_ground,
                &common.prefix_ground_phase,
                &common.prefix_receipt,
            )?;
            let mut common_ground = segment_ground(
                &common.contact_ground,
                &common.contact_ground_phase,
                &common.common_ground,
                &common.common_ground_phase,
                &common.common_receipt,
            )?;
            common_ground
                .as_object_mut()
                .ok_or(NativeDailySinkError::Serialize)?
                .insert("energy_owner".into(), serde_json::json!("joint_surface"));
            let mut whole_ground = cold["ground"].clone();
            whole_ground
                .as_object_mut()
                .ok_or(NativeDailySinkError::Serialize)?
                .insert(
                    "energy_owner".into(),
                    serde_json::json!("composite_surface_epochs"),
                );
            let bare = match (&common.bare, &common.bare_ground_phase) {
                (Some(report), Some(phases)) => {
                    serde_json::json!({"elapsed_s":common.remainder_elapsed_s,"ground":segment_ground(&common.common_ground, &common.common_ground_phase, &report.poststate, phases, &report.receipt)?})
                }
                (None, None) => serde_json::Value::Null,
                _ => return bad("native_daily_v4.bare_phase"),
            };
            let litter_drainage = if common.integrals.melt_kg_m2 == 0.0 {
                serde_json::Value::Null
            } else {
                serde_json::json!({"receiver_id":"litter","mass_kg_m2":common.integrals.melt_kg_m2,"enthalpy_j_m2":333_600.0*common.integrals.melt_kg_m2})
            };
            rendered.push(serde_json::json!({"kind":"common_node_v4","common_node":{"identity":{"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds},"request_interval_id":record.request().interval.interval_id,"thermal_interval_id":record.identity().thermal_interval_id(),"cover_proposal_id":record.identity().cover_proposal_id(),"prefix_elapsed_s":common.prefix_elapsed_s,"common_elapsed_s":common.common_elapsed_s,"remainder_elapsed_s":common.remainder_elapsed_s,"pre":pre,"event":event,"post":post,"basis":clock_basis,"integrals":common_node_integrals(&common.integrals),"litter_drainage":litter_drainage,"ground":whole_ground,"prefix_ground":prefix_ground,"prefix_snow":night_report(&common.prefix_snow),"contact_snow":snow_state(Some(&common.contact_snow)),"event_ground":state(&common.contact_ground,&common.contact_ground_phase)?,"contact_projection":common.contact_projection,"common_ground":common_ground,"bare_remainder":bare,"radiation":cold["radiation"],"endpoint_receipt":cold["endpoint_receipt"],"pre_cover":cold["pre_cover"],"post_cover":cold["post_cover"]}}));
        } else if let Some(phase) = record.phase() {
            let values = v3_phase_values!(phase);
            let cold = render_cold_clock(record, index, custody)?;
            let clock = record.identity().clock();
            let identity = serde_json::json!({"tile":clock.tile,"provider":clock.provider,"ordinal":clock.ordinal,"exact_start_seconds":clock.exact_start_seconds,"exact_end_seconds":clock.exact_end_seconds});
            rendered.push(v3_phase_clock(
                record,
                values,
                &identity,
                &v3_history_receipts(record, custody)?,
                &cold,
            )?);
        } else {
            rendered.push(serde_json::json!({"kind":"cold_v2","cold":render_cold_clock(record,index,custody)?}));
        }
    }
    let object = body
        .as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?;
    object.insert("version".into(), serde_json::json!(if v7 { 7 } else { 4 }));
    let first_cold = render_cold_clock(&clocks[0], 0, custody)?;
    let last_cold = render_cold_clock(&clocks[clocks.len() - 1], clocks.len() - 1, custody)?;
    object.insert("cold_snow".into(), serde_json::json!({"control":"ASSUMED_FOR_EXECUTION","raw_basis_sha256":custody.raw_basis_sha256,"initial_snow":first_cold["pre_snow"],"final_snow":last_cold["post_snow"],"initial_cover":first_cold["pre_cover"],"final_cover":last_cold["post_cover"],"clocks":serde_json::Value::Null,"snow_residuals":serde_json::Value::Null,"combined_residuals":serde_json::Value::Null}));
    let ground = object
        .get("residuals")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    if let Some(cold) = object
        .get_mut("cold_snow")
        .and_then(serde_json::Value::as_object_mut)
    {
        cold.insert("clocks".into(), serde_json::Value::Array(rendered));
        cold.insert(
            "snow_residuals".into(),
            v4_snow_residuals(
                cold.get("clocks")
                    .and_then(serde_json::Value::as_array)
                    .ok_or(NativeDailySinkError::Serialize)?,
            )?,
        );
        let snow = cold
            .get("snow_residuals")
            .cloned()
            .ok_or(NativeDailySinkError::Serialize)?;
        cold.insert(
            "combined_residuals".into(),
            combined_material_v4(&ground, &snow)?,
        );
    }
    object.remove("phase_continuation");
    object.insert(
        "common_node_continuation".into(),
        if ids.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::json!({"clock_ids":ids,"basis":basis,"mass_residual_kg_m2":continuation[0],"mass_scale_kg_m2":continuation[1],"energy_residual_j_m2":continuation[2],"energy_scale_j_m2":continuation[3]})
        },
    );
    if v7 {
        if litter_ids.is_empty() {
            return bad("native_daily_v7.litter_phase");
        }
        object.insert(
            "litter_phase_continuation".into(),
            serde_json::json!({"clock_ids":litter_ids}),
        );
    }
    {
        let key = "residuals";
        let residual = object
            .get_mut(key)
            .and_then(serde_json::Value::as_object_mut)
            .ok_or(NativeDailySinkError::Serialize)?;
        residual.remove("energy_j_m2");
        residual.remove("energy_scale_j_m2");
    }
    for key in ["snow_residuals", "combined_residuals"] {
        let residual = object
            .get_mut("cold_snow")
            .and_then(|v| v.get_mut(key))
            .and_then(serde_json::Value::as_object_mut)
            .ok_or(NativeDailySinkError::Serialize)?;
        residual.remove("energy_j_m2");
        residual.remove("energy_scale_j_m2");
    }
    let hours = object
        .get_mut("diagnostics")
        .and_then(|v| v.get_mut("hourly"))
        .and_then(serde_json::Value::as_array_mut)
        .ok_or(NativeDailySinkError::Serialize)?;
    for (h, hour) in hours.iter_mut().enumerate() {
        let composite = clocks[h * 2..h * 2 + 2]
            .iter()
            .any(|c| c.common_node().is_some());
        hour.as_object_mut()
            .ok_or(NativeDailySinkError::Serialize)?
            .insert(
                "energy_scope".into(),
                serde_json::json!(if composite {
                    "composite_surface_epochs"
                } else {
                    "separate_litter"
                }),
            );
    }
    let accounting = reduce_native_daily_energy_v4(&body)?;
    if joined.result().inventory().owner_epoch_energy() != Some(&accounting) {
        return bad("native_daily_v4.precommit_accounting_parity");
    }
    body.as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?
        .insert(
            "energy_accounting".into(),
            serde_json::to_value(accounting).map_err(|_| NativeDailySinkError::Serialize)?,
        );
    serde_json::to_vec(&body).map_err(|_| NativeDailySinkError::Serialize)
}

/// Reconstruct the actual finite common-node update from its uncancelled
/// directional operands.  Melt/freeze and the r19 projection are internal
/// transfers and therefore deliberately do not enter this combined balance.
fn common_node_balance(
    contact: &openwepp_hillslope_orchestrator::NativeGroundCommonNodeStateReport,
    common: &openwepp_hillslope_orchestrator::NativeGroundCommonNodeStateReport,
    contact_ground: &NativeGroundState,
    common_ground: &NativeGroundState,
    i: &openwepp_hillslope_orchestrator::NativeGroundCommonNodeIntegralsReport,
) -> Result<[f64; 4], NativeDailySinkError> {
    let start_mass = contact.snow_ice_kg_m2 + state_mass(contact_ground);
    let end_mass = common.snow_ice_kg_m2 + state_mass(common_ground);
    let mass_in =
        i.snow_ice_vapor_in_kg_m2 + i.litter_liquid_vapor_in_kg_m2 + i.litter_ice_vapor_in_kg_m2;
    let mass_out =
        i.snow_ice_vapor_out_kg_m2 + i.litter_liquid_vapor_out_kg_m2 + i.litter_ice_vapor_out_kg_m2;
    // Node enthalpy is joint snow+litter H.  Only soil H is added here;
    // top and internal faces are paired internal transfers of this system.
    let start_energy = contact.enthalpy_j_m2 + soil_energy(contact_ground);
    let end_energy = common.enthalpy_j_m2 + soil_energy(common_ground);
    let energy_in = i.snow_shortwave_j_m2
        + i.snow_longwave_j_m2
        + i.litter_shortwave_j_m2
        + i.litter_longwave_j_m2
        + i.ice_vapor_in_energy_j_m2
        + i.liquid_vapor_in_energy_j_m2
        + i.litter_ice_vapor_in_energy_j_m2;
    let energy_out = i.ice_vapor_out_energy_j_m2
        + i.liquid_vapor_out_energy_j_m2
        + i.litter_ice_vapor_out_energy_j_m2
        - i.sensible_j_m2;
    for value in [
        start_mass,
        end_mass,
        mass_in,
        mass_out,
        start_energy,
        end_energy,
        energy_in,
        energy_out,
    ] {
        finite(value)?;
    }
    Ok(common_balance_terms(
        start_mass,
        end_mass,
        mass_in,
        mass_out,
        start_energy,
        end_energy,
        energy_in,
        energy_out,
    ))
}

#[allow(clippy::too_many_arguments)] // The balance explicitly names its distinct stores and gross receipts.
fn common_balance_terms(
    start_mass: f64,
    end_mass: f64,
    mass_in: f64,
    mass_out: f64,
    start_energy: f64,
    end_energy: f64,
    energy_in: f64,
    energy_out: f64,
) -> [f64; 4] {
    [
        (end_mass - start_mass) - (mass_in - mass_out),
        start_mass.abs() + end_mass.abs() + mass_in.abs() + mass_out.abs(),
        (end_energy - start_energy) - (energy_in - energy_out),
        start_energy.abs() + end_energy.abs() + energy_in.abs() + energy_out.abs(),
    ]
}

fn common_node_require_balance(balance: [f64; 4]) -> Result<(), NativeDailySinkError> {
    let [mass_residual, mass_scale, energy_residual, energy_scale] = balance;
    if mass_scale < 0.0
        || energy_scale < 0.0
        || mass_residual.abs() > 1e-9 + 1e-8 * mass_scale
        || energy_residual.abs() > 1e-6 + 1e-8 * energy_scale
    {
        return bad("native_daily_v4.common_node_closure");
    }
    Ok(())
}

fn state_mass(state: &NativeGroundState) -> f64 {
    state.litter.total_water.as_kg_m2()
        + state
            .soil
            .iter()
            .map(|layer| layer.total_water.as_kg_m2())
            .sum::<f64>()
}

fn soil_energy(state: &NativeGroundState) -> f64 {
    state
        .soil
        .iter()
        .map(|layer| layer.enthalpy.as_j_m2())
        .sum::<f64>()
}

fn common_node_state(
    value: &openwepp_hillslope_orchestrator::NativeGroundCommonNodeStateReport,
) -> serde_json::Value {
    serde_json::json!({"snow_ice_kg_m2":value.snow_ice_kg_m2,"litter_total_kg_m2":value.litter_total_kg_m2,"litter_liquid_kg_m2":value.litter_liquid_kg_m2,"litter_ice_kg_m2":value.litter_ice_kg_m2,"enthalpy_j_m2":value.enthalpy_j_m2,"temperature_k":value.temperature_k})
}

fn common_node_integrals(
    value: &openwepp_hillslope_orchestrator::NativeGroundCommonNodeIntegralsReport,
) -> serde_json::Value {
    serde_json::json!({"snow_ice_vapor_in_kg_m2":value.snow_ice_vapor_in_kg_m2,"snow_ice_vapor_out_kg_m2":value.snow_ice_vapor_out_kg_m2,"litter_liquid_vapor_in_kg_m2":value.litter_liquid_vapor_in_kg_m2,"litter_liquid_vapor_out_kg_m2":value.litter_liquid_vapor_out_kg_m2,"litter_ice_vapor_in_kg_m2":value.litter_ice_vapor_in_kg_m2,"litter_ice_vapor_out_kg_m2":value.litter_ice_vapor_out_kg_m2,"melt_kg_m2":value.melt_kg_m2,"freeze_kg_m2":value.freeze_kg_m2,"drainage_kg_m2":value.melt_kg_m2,"drainage_enthalpy_j_m2":333_600.0*value.melt_kg_m2,"snow_sw_j_m2":value.snow_shortwave_j_m2,"snow_lw_j_m2":value.snow_longwave_j_m2,"litter_sw_j_m2":value.litter_shortwave_j_m2,"litter_lw_j_m2":value.litter_longwave_j_m2,"sensible_j_m2":value.sensible_j_m2,"snow_sensible_j_m2":value.snow_sensible_j_m2,"litter_sensible_j_m2":value.litter_sensible_j_m2,"soil_top_debit_j_m2":value.soil_top_debit_j_m2,"soil_top_credit_j_m2":value.soil_top_credit_j_m2,"ice_vapor_in_j_m2":value.ice_vapor_in_energy_j_m2,"ice_vapor_out_j_m2":value.ice_vapor_out_energy_j_m2,"liquid_vapor_in_j_m2":value.liquid_vapor_in_energy_j_m2,"liquid_vapor_out_j_m2":value.liquid_vapor_out_energy_j_m2,"litter_ice_vapor_in_j_m2":value.litter_ice_vapor_in_energy_j_m2,"litter_ice_vapor_out_j_m2":value.litter_ice_vapor_out_energy_j_m2})
}

fn segment_ground(
    pre: &NativeGroundState,
    pre_phases: &[NativeGroundSoilPhase],
    post: &NativeGroundState,
    post_phases: &[NativeGroundSoilPhase],
    receipt: &openwepp_hillslope_orchestrator::NativeGroundReceipt,
) -> Result<serde_json::Value, NativeDailySinkError> {
    Ok(
        serde_json::json!({"pre_state":state(pre,pre_phases)?,"post_state":state(post,post_phases)?,"ledger":ledger_value(&receipt.ledger,receipt),"top_litter_debit_j_m2":receipt.top_litter_debit,"top_soil_credit_j_m2":receipt.top_soil_credit,"internal_owner_debits_j_m2":receipt.internal_owner_debits,"internal_receiver_credits_j_m2":receipt.internal_receiver_credits,"soil_melt_kg_m2":receipt.soil_melt,"soil_freeze_kg_m2":receipt.soil_freeze,"snow_contact_out_j_m2":receipt.snow_contact_out}),
    )
}

fn night_report(
    value: &openwepp_hillslope_orchestrator::NativeGroundNightReport,
) -> serde_json::Value {
    serde_json::json!({"frost_kg_m2":value.frost.as_kg_m2(),"sublimation_kg_m2":value.sublimation.as_kg_m2(),"vapor_in_j_m2":value.vapor_in.as_j_m2(),"vapor_out_j_m2":value.vapor_out.as_j_m2(),"sw_j_m2":value.snow_sw.as_j_m2(),"lw_j_m2":value.snow_lw.as_j_m2(),"sensible_in_j_m2":value.snow_sensible.as_j_m2(),"contact_in_j_m2":value.litter_to_snow.as_j_m2()})
}

fn v3_phase_residuals(
    values: [f64; 25],
    endpoint: (f64, f64),
    post_mass: f64,
    post_energy: f64,
) -> (f64, f64, f64, f64) {
    let mass = (post_mass - values[16]) - (endpoint.0 + values[0] - values[1] - values[4]);
    let energy = (post_energy - values[17])
        - (endpoint.1 + values[8] - values[9] + values[10] - values[11]
            + values[12]
            + values[13]
            + values[14]
            + values[15]
            - values[6]);
    let mass_scale = post_mass.abs()
        + values[16].abs()
        + endpoint.0.abs()
        + values[0].abs()
        + values[1].abs()
        + values[4].abs();
    let energy_scale = post_energy.abs()
        + values[17].abs()
        + endpoint.1.abs()
        + values[8].abs()
        + values[9].abs()
        + values[10].abs()
        + values[11].abs()
        + values[12].abs()
        + values[13].abs()
        + values[14].abs()
        + values[15].abs()
        + values[6].abs();
    (mass, energy, mass_scale, energy_scale)
}

fn v3_phase_clock(
    record: &openwepp_hillslope_orchestrator::NativeGroundGenericColdClock,
    values: [f64; 25],
    identity: &serde_json::Value,
    history_receipts: &[serde_json::Value],
    cold_record: &serde_json::Value,
) -> Result<serde_json::Value, NativeDailySinkError> {
    Ok(
        serde_json::json!({"kind":"phase_v3","phase":{"identity":identity,"request_interval_id":record.request().interval.interval_id,"thermal_interval_id":record.identity().thermal_interval_id(),"cover_proposal_id":record.identity().cover_proposal_id(),"phase_onset_elapsed_s":values[19],"prefix_elapsed_s":values[20],"remainder_elapsed_s":values[21],"pre_snow":v3_phase_snow(values[16], values[17], values[22]),"onset_snow":v3_phase_snow(values[18], 0., values[23]),"post_snow":snow_state(record.post_snow()),"integrals":{"frost_kg_m2":values[0],"sublimation_kg_m2":values[1],"condensation_kg_m2":values[2],"evaporation_kg_m2":values[3],"melt_kg_m2":values[4],"drainage_kg_m2":values[5],"frost_vapor_in_j_m2":values[8],"sublimation_vapor_out_j_m2":values[9],"condensation_vapor_in_j_m2":values[10],"evaporation_vapor_out_j_m2":values[11],"drainage_enthalpy_j_m2":values[6],"phase_heat_j_m2":values[7],"snow_sw_j_m2":values[12],"snow_lw_j_m2":values[13],"snow_sensible_j_m2":values[14],"litter_to_snow_j_m2":values[15]},"litter_drainage":if values[5] == 0. { serde_json::Value::Null } else { serde_json::json!({"receiver_id":"litter","mass_kg_m2":values[5],"enthalpy_j_m2":values[6]}) },"age_history":{"pre_age_days":values[22],"onset_age_days":values[23],"post_age_days":record.post_snow().ok_or(NativeDailySinkError::Invalid{field:"native_daily_v3.post_snow"})?.layer().settle_day_count,"history_receipts":history_receipts,"prior_drainage_next_clock_kg_m2":record.post_cover().prior_drainage().get()},"ground":cold_record["ground"],"radiation":cold_record["radiation"],"endpoint_receipt":cold_record["endpoint_receipt"],"pre_cover":cold_record["pre_cover"],"post_cover":cold_record["post_cover"]}}),
    )
}

fn v3_history_receipts(
    record: &openwepp_hillslope_orchestrator::NativeGroundGenericColdClock,
    custody: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
) -> Result<Vec<serde_json::Value>, NativeDailySinkError> {
    record.history_receipts().iter().map(|receipt| {
        let kind = match format!("{:?}", receipt.kind).as_str() { "Frost" => "frost", "Condensation" => "condensation", _ => return bad("native_daily_v3.history_kind") };
        let identity = &receipt.identity.clock;
        Ok(serde_json::json!({"kind":kind,"run_id":custody.run_id,"tile":identity.tile,"provider":identity.provider,"clock_ordinal":identity.ordinal,"receipt_id":format!("phase-history:{}:{}:{}:{}:{}",custody.run_id,identity.tile,identity.provider,identity.ordinal,kind),"mass_kg_m2":receipt.amount.get()}))
    }).collect()
}

fn v3_finish_publication(
    body: &mut serde_json::Value,
    clocks: &[openwepp_hillslope_orchestrator::NativeGroundGenericColdClock],
    custody: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
    publication: &V3Publication,
) -> Result<(), NativeDailySinkError> {
    if publication.phase_clocks.is_empty() {
        return bad("native_daily_v3.phase");
    }
    let first_cold = render_cold_clock(&clocks[0], 0, custody)?;
    let last_cold = render_cold_clock(&clocks[clocks.len() - 1], clocks.len() - 1, custody)?;
    let initial_cover = first_cold
        .get("pre_cover")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let final_cover = last_cold
        .get("post_cover")
        .cloned()
        .ok_or(NativeDailySinkError::Serialize)?;
    let snow_residuals = v3_snow_residuals(&publication.phase_clocks)?;
    let object = body
        .as_object_mut()
        .ok_or(NativeDailySinkError::Serialize)?;
    let residuals = object
        .get_mut("residuals")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or(NativeDailySinkError::Serialize)?;
    let ground_residuals = serde_json::Value::Object(residuals.clone());
    let combined_residuals = v2_combined_residuals(&ground_residuals, &snow_residuals)?;
    object.insert("version".into(), serde_json::json!(3));
    object.insert("cold_snow".into(), serde_json::json!({"control":"ASSUMED_FOR_EXECUTION","raw_basis_sha256":custody.raw_basis_sha256,"initial_snow":snow_state(clocks.first().and_then(|clock| clock.pre_snow())),"final_snow":snow_state(clocks.last().and_then(|clock| clock.post_snow())),"initial_cover":initial_cover,"final_cover":final_cover,"clocks":publication.phase_clocks.clone(),"snow_residuals":snow_residuals,"combined_residuals":combined_residuals}));
    object.insert("phase_continuation".into(), serde_json::json!({"phase_clocks":publication.phase_ids.clone(),"daily":{"phase_clock_ids":publication.phase_ids.clone(),"frost_kg_m2":publication.daily[0],"sublimation_kg_m2":publication.daily[1],"condensation_kg_m2":publication.daily[2],"evaporation_kg_m2":publication.daily[3],"melt_kg_m2":publication.daily[4],"drainage_kg_m2":publication.daily[5],"drainage_enthalpy_j_m2":publication.daily[6],"phase_heat_j_m2":publication.daily[7],"mass_residual_kg_m2":publication.daily_mass_residual,"mass_scale_kg_m2":publication.daily_mass_scale,"frost_vapor_in_j_m2":publication.daily[8],"sublimation_vapor_out_j_m2":publication.daily[9],"condensation_vapor_in_j_m2":publication.daily[10],"evaporation_vapor_out_j_m2":publication.daily[11],"snow_sw_j_m2":publication.daily[12],"snow_lw_j_m2":publication.daily[13],"snow_sensible_j_m2":publication.daily[14],"litter_to_snow_j_m2":publication.daily[15],"snow_energy_residual_j_m2":publication.daily_energy_residual,"snow_energy_scale_j_m2":publication.daily_energy_scale}}));
    Ok(())
}

fn v3_inward_drainage(
    clocks: &[openwepp_hillslope_orchestrator::NativeGroundGenericColdClock],
) -> [(f64, f64); 24] {
    let mut inward = [(0.0, 0.0); 24];
    for (index, record) in clocks.iter().enumerate() {
        if let Some(phase) = record.phase() {
            inward[index / 2].0 += phase.drainage_kg_m2;
            inward[index / 2].1 += phase.drainage_enthalpy_j_m2;
        } else if let Some(common) = record.common_node() {
            let melt = common.integrals.melt_kg_m2;
            inward[index / 2].0 += common.contact_projection.snow_to_litter_melt_kg_m2 + melt;
            inward[index / 2].1 +=
                common.contact_projection.meltwater_enthalpy_to_litter_j_m2 + 333_600. * melt;
        }
    }
    inward
}

fn v3_phase_snow(mass: f64, enthalpy: f64, age: f64) -> serde_json::Value {
    serde_json::json!({
        "mass_kg_m2":mass,"enthalpy_j_m2":enthalpy,
        "temperature_k":273.15 + enthalpy / (2100. * mass),
        "thickness_m":mass / 100.,"density_kg_m3":100.,"age_days":age,
    })
}

/// Reject an inconsistent NG40 carrier before any JSON bytes are constructed.
/// The shared V3 snow fold below checks every rendered all-clock residual and
/// prefix; this preflight binds the private phase carrier to those operands,
/// its clock/history/cursor, and the ground receiver before serialization.
fn v3_phase_preflight(
    result: &DirectSuppliedNativeDailyResult,
    clocks: &[openwepp_hillslope_orchestrator::NativeGroundGenericColdClock],
) -> Result<(), NativeDailySinkError> {
    if clocks.len() != 48 {
        return bad("native_daily_v3.cardinality");
    }
    let first_ordinal = u64::try_from(result.day_index())
        .map_err(|_| NativeDailySinkError::Invalid {
            field: "native_daily_v3.identity",
        })?
        .checked_mul(48)
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.identity",
        })?;
    let mut previous_end = None;
    for (index, record) in clocks.iter().enumerate() {
        let clock = record.identity().clock();
        v3_clock_identity_preflight(clock, index, first_ordinal, previous_end)?;
        previous_end = Some(clock.exact_end_seconds);
        let Some(phase) = record.phase() else {
            continue;
        };
        let values = v3_phase_values!(phase);
        v3_phase_scalars_preflight(
            [
                values[0], values[1], values[2], values[3], values[4], values[5], values[6],
                values[7], values[8], values[9], values[10], values[11],
            ],
            [
                values[16],
                values[17],
                values[18],
                phase.post_phase_mass_kg_m2,
                values[19],
                values[20],
                values[21],
                values[12],
                values[13],
                values[14],
                values[15],
                values[22],
                values[23],
                values[24],
            ],
            [
                values[4], values[2], values[3], values[5], values[6], values[7],
            ],
        )?;
        let pre = record.pre_snow().ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.pre_snow",
        })?;
        let post = record.post_snow().ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.post_snow",
        })?;
        let (endpoint_mass, endpoint_enthalpy) = match &record.identity().endpoint {
            openwepp_hillslope_orchestrator::NativeGroundGenericColdEndpointSeal::Positive(
                endpoint,
            ) => (
                endpoint.receipt.mass().as_kg_m2(),
                endpoint.receipt.enthalpy().as_j_m2(),
            ),
            openwepp_hillslope_orchestrator::NativeGroundGenericColdEndpointSeal::Null
            | openwepp_hillslope_orchestrator::NativeGroundGenericColdEndpointSeal::Zero {
                ..
            } => (0., 0.),
        };
        v3_phase_clock_bind(
            record,
            clock,
            (pre.upper_mass().as_kg_m2(), pre.upper_enthalpy().as_j_m2()),
            (
                post.upper_mass().as_kg_m2(),
                post.upper_enthalpy().as_j_m2(),
                post.layer().settle_day_count,
            ),
            (
                phase.pre_mass_kg_m2,
                phase.pre_enthalpy_j_m2,
                phase.post_phase_mass_kg_m2,
                phase.post_age_days,
                phase.drainage_kg_m2,
                phase.litter_to_snow_j_m2,
            ),
            endpoint_mass,
            endpoint_enthalpy,
        )?;
        v3_phase_history_preflight(record, phase.frost_kg_m2, phase.condensation_kg_m2, clock)?;
    }
    Ok(())
}

fn v3_phase_scalars_preflight(
    gross: [f64; 12],
    values: [f64; 14],
    closure: [f64; 6],
) -> Result<(), NativeDailySinkError> {
    if gross.iter().any(|value| !value.is_finite() || *value < 0.)
        || values.iter().any(|value| !value.is_finite())
        || values[0] <= 0.
        || values[2] <= 0.
        || values[3] <= 0.
        || values[4].to_bits() != values[5].to_bits()
        || (values[5] + values[6]).to_bits() != 1800.0f64.to_bits()
        || (closure[0] + closure[1] - closure[2] - closure[3]).abs() > 1e-9
        || closure[4].to_bits() != (333_600. * closure[3]).to_bits()
        || closure[5].to_bits() != (333_600. * closure[0]).to_bits()
    {
        return bad("native_daily_v3.phase");
    }
    Ok(())
}

fn v3_clock_identity_preflight(
    clock: &openwepp_hillslope_orchestrator::snow_cover::SnowCoverClockIdentity,
    index: usize,
    first_ordinal: u64,
    previous_end: Option<u64>,
) -> Result<(), NativeDailySinkError> {
    let expected_ordinal = first_ordinal
        .checked_add(
            u64::try_from(index).map_err(|_| NativeDailySinkError::Invalid {
                field: "native_daily_v3.identity",
            })?,
        )
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.identity",
        })?;
    if clock.ordinal != expected_ordinal
        || clock
            .exact_end_seconds
            .checked_sub(clock.exact_start_seconds)
            != Some(1800)
        || previous_end.is_some_and(|end| end != clock.exact_start_seconds)
    {
        return bad("native_daily_v3.identity");
    }
    Ok(())
}

fn v3_phase_clock_bind(
    record: &openwepp_hillslope_orchestrator::NativeGroundGenericColdClock,
    clock: &openwepp_hillslope_orchestrator::snow_cover::SnowCoverClockIdentity,
    pre: (f64, f64),
    post: (f64, f64, f64),
    phase: (f64, f64, f64, f64, f64, f64),
    endpoint_mass: f64,
    endpoint_enthalpy: f64,
) -> Result<(), NativeDailySinkError> {
    let expected_post_mass = phase.2 + endpoint_mass;
    let expected_post_age = if endpoint_mass == 0. {
        phase.3
    } else {
        phase.3 * phase.2 / expected_post_mass
    };
    if pre.0.to_bits() != phase.0.to_bits()
        || pre.1.to_bits() != phase.1.to_bits()
        || post.0.to_bits() != expected_post_mass.to_bits()
        || post.1.to_bits() != endpoint_enthalpy.to_bits()
        || post.2.to_bits() != expected_post_age.to_bits()
        || record.pre_cover().next_clock() != clock
        || record.post_cover().next_clock().tile != clock.tile
        || record.post_cover().next_clock().provider != clock.provider
        || record.post_cover().next_clock().ordinal != clock.ordinal + 1
        || record.post_cover().next_clock().exact_start_seconds != clock.exact_end_seconds
        || record.post_cover().prior_drainage().get().to_bits() != phase.4.to_bits()
        || record.ground_receipt().snow_contact_out.to_bits() != phase.5.to_bits()
    {
        return bad("native_daily_v3.clock_bind");
    }
    Ok(())
}

fn v3_phase_history_preflight(
    record: &openwepp_hillslope_orchestrator::NativeGroundGenericColdClock,
    frost: f64,
    condensation: f64,
    clock: &openwepp_hillslope_orchestrator::snow_cover::SnowCoverClockIdentity,
) -> Result<(), NativeDailySinkError> {
    let mut history = [false; 2];
    for receipt in record.history_receipts() {
        let slot = match format!("{:?}", receipt.kind).as_str() {
            "Frost" => 0,
            "Condensation" => 1,
            _ => return bad("native_daily_v3.history_kind"),
        };
        if history[slot]
            || receipt.identity.clock != *clock
            || receipt.amount.get().to_bits()
                != if slot == 0 { frost } else { condensation }.to_bits()
        {
            return bad("native_daily_v3.history");
        }
        history[slot] = true;
    }
    if history[0] != (frost > 0.)
        || history[1] != (condensation > 0.)
        || record.history_receipts().len() > 2
    {
        return bad("native_daily_v3.history");
    }
    Ok(())
}

fn v2_number(value: &serde_json::Value, key: &'static str) -> Result<f64, NativeDailySinkError> {
    let number = value
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .ok_or(NativeDailySinkError::Invalid { field: key })?;
    finite(number)?;
    Ok(number)
}

fn v2_contact_scales(
    result: &DirectSuppliedNativeDailyResult,
    clocks: &[openwepp_hillslope_orchestrator::NativeGroundGenericColdClock],
) -> Result<[f64; 24], NativeDailySinkError> {
    let hourly_contacts = result
        .receipt_snapshots()
        .map(|receipt| receipt.thermal_receipt().snow_contact_out)
        .collect::<Vec<_>>();
    if hourly_contacts.len() != 24 {
        return bad("native_daily_v2.contact_aggregate");
    }
    let mut scales = [0.0; 24];
    for hour in 0..24 {
        let first = clocks[2 * hour].ground_receipt().snow_contact_out;
        let second = clocks[2 * hour + 1].ground_receipt().snow_contact_out;
        scales[hour] = v2_hourly_contact_scale(hourly_contacts[hour], first, second)?;
    }
    Ok(scales)
}

fn v2_hourly_contact_scale(
    hourly: f64,
    first: f64,
    second: f64,
) -> Result<f64, NativeDailySinkError> {
    finite(hourly)?;
    finite(first)?;
    finite(second)?;
    let aggregate = first + second;
    finite(aggregate)?;
    if hourly.to_bits() != aggregate.to_bits() {
        return bad("native_daily_v2.contact_aggregate");
    }
    let scale = first.abs() + second.abs();
    finite(scale)?;
    Ok(scale)
}

#[allow(
    clippy::too_many_lines,
    reason = "The snow residual reconstruction preserves the ordered 48-clock operand custody."
)]
fn v2_snow_residuals(
    records: &[serde_json::Value],
) -> Result<serde_json::Value, NativeDailySinkError> {
    let first = records.first().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v2.clocks",
    })?;
    let last = records.last().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v2.clocks",
    })?;
    let snow = |record: &serde_json::Value,
                key: &'static str|
     -> Result<(f64, f64), NativeDailySinkError> {
        match record.get(key) {
            Some(serde_json::Value::Null) => Ok((0., 0.)),
            Some(value) => Ok((
                v2_number(value, "mass_kg_m2")?,
                v2_number(value, "enthalpy_j_m2")?,
            )),
            None => bad("native_daily_v2.snow_state"),
        }
    };
    let (s0, h0) = snow(first, "pre_snow")?;
    let (s1, h1) = snow(last, "post_snow")?;
    let (mut mass_operands, mut energy_operands) = (Vec::new(), Vec::new());
    let (mut prefix_mass, mut prefix_energy) = (Vec::new(), Vec::new());
    for (index, record) in records.iter().enumerate() {
        let (pre_s, pre_h) = snow(record, "pre_snow")?;
        let (post_s, post_h) = snow(record, "post_snow")?;
        let flux = record.get("snow").ok_or(NativeDailySinkError::Serialize)?;
        let endpoint = record
            .get("endpoint_receipt")
            .ok_or(NativeDailySinkError::Serialize)?;
        let p = if endpoint.is_null() {
            0.
        } else {
            v2_number(endpoint, "mass_kg_m2")?
        };
        let hp = if endpoint.is_null() {
            0.
        } else {
            v2_number(endpoint, "enthalpy_j_m2")?
        };
        let frost = v2_number(flux, "frost_kg_m2")?;
        let sublimation = v2_number(flux, "sublimation_kg_m2")?;
        let vin = v2_number(flux, "vapor_in_j_m2")?;
        let vout = v2_number(flux, "vapor_out_j_m2")?;
        let sw = v2_number(flux, "sw_j_m2")?;
        let lw = v2_number(flux, "lw_j_m2")?;
        let sensible = v2_number(flux, "sensible_in_j_m2")?;
        let contact = v2_number(flux, "contact_in_j_m2")?;
        if frost < 0. || sublimation < 0. || vin < 0. || vout < 0. {
            return bad("native_daily_v2.snow_flux");
        }
        let ground_contact = v2_number(
            record
                .get("ground")
                .ok_or(NativeDailySinkError::Serialize)?,
            "snow_contact_out_j_m2",
        )?;
        if contact.to_bits() != ground_contact.to_bits() {
            return bad("native_daily_v2.contact_pair");
        }
        if index > 0
            && (records[index - 1].get("post_snow") != record.get("pre_snow")
                || records[index - 1].get("post_cover") != record.get("pre_cover"))
        {
            return bad("native_daily_v2.clock_continuity");
        }
        // A present snow state is required for every nonzero snow operand.
        if record
            .get("post_snow")
            .is_some_and(serde_json::Value::is_null)
            && (p != 0.
                || frost != 0.
                || sublimation != 0.
                || hp != 0.
                || vin != 0.
                || vout != 0.
                || sw != 0.
                || lw != 0.
                || sensible != 0.
                || contact != 0.)
        {
            return bad("native_daily_v2.absent_snow_flux");
        }
        let mass_terms = [-p, -frost, sublimation];
        let energy_terms = [-hp, -vin, vout, -sw, -lw, -sensible, -contact];
        let clock_mass = post_s - pre_s + mass_terms.iter().sum::<f64>();
        let clock_energy = post_h - pre_h + energy_terms.iter().sum::<f64>();
        if clock_mass.abs() > 1e-9 || clock_energy.abs() > 1e-6 {
            return Err(NativeDailySinkError::Closure {
                field: "native_daily_v2.clock",
            });
        }
        mass_operands.extend(mass_terms);
        energy_operands.extend(energy_terms);
        prefix_mass.extend(mass_terms);
        prefix_energy.extend(energy_terms);
        let prefix_mass_residual = post_s - s0 + prefix_mass.iter().sum::<f64>();
        let prefix_energy_residual = post_h - h0 + prefix_energy.iter().sum::<f64>();
        if prefix_mass_residual.abs() > 1e-9 || prefix_energy_residual.abs() > 1e-6 {
            return Err(NativeDailySinkError::Closure {
                field: "native_daily_v2.prefix",
            });
        }
    }
    let mass = s1 - s0 + mass_operands.iter().sum::<f64>();
    let energy = h1 - h0 + energy_operands.iter().sum::<f64>();
    let mass_scale = s0.abs() + s1.abs() + mass_operands.iter().map(|x| x.abs()).sum::<f64>();
    let energy_scale = h0.abs() + h1.abs() + energy_operands.iter().map(|x| x.abs()).sum::<f64>();
    if mass.abs() > 1e-9 + 1e-8 * mass_scale || energy.abs() > 1e-6 + 1e-8 * energy_scale {
        return Err(NativeDailySinkError::Closure {
            field: "native_daily_v2.snow",
        });
    }
    Ok(
        serde_json::json!({"mass_kg_m2":mass,"liquid_kg_m2":0.0,"ice_kg_m2":mass,"energy_j_m2":energy,"mass_scale_kg_m2":mass_scale,"liquid_scale_kg_m2":0.0,"ice_scale_kg_m2":mass_scale,"energy_scale_j_m2":energy_scale}),
    )
}

/// NG40 all-clock reconstruction from the already-rendered public records.
/// Cold and phase members share the same ordered operand and closure grammar.
fn v3_record_body(record: &serde_json::Value) -> Result<&serde_json::Value, NativeDailySinkError> {
    record
        .get("cold")
        .or_else(|| record.get("phase"))
        .or_else(|| record.get("litter_phase"))
        .ok_or(NativeDailySinkError::Invalid {
            field: "native_daily_v3.clock",
        })
}

/// V4 retains three clock grammars.  This telescope deliberately consumes the
/// rendered gross operands, so public custody and the snow-only closure have
/// one ordered source of truth.
#[allow(clippy::too_many_lines)] // The V4 residual reconstructs every snow/common ledger term together.
fn v4_snow_residuals(
    records: &[serde_json::Value],
) -> Result<serde_json::Value, NativeDailySinkError> {
    serde_json::to_value(reduce_native_daily_snow_material_v4(records)?)
        .map_err(|_| NativeDailySinkError::Serialize)
}
/// Raw snow material telescope, independent of the SC47 energy owner partition.
#[allow(clippy::float_cmp)] // Material endpoints are exact retained custody.
pub fn reduce_native_daily_snow_material_v4(
    records: &[serde_json::Value],
) -> Result<MaterialResidualsV4, NativeDailySinkError> {
    let mut start = None;
    let mut end = 0.;
    let mut terms = Vec::new();
    for record in records {
        let (pre, post, mt) = if let Some(c) = record.get("common_node") {
            let pre = snow_wire(c.get("pre").ok_or(NativeDailySinkError::Serialize)?, "snow")?.0;
            let endpoint = snow_wire(c, "endpoint_receipt")?.0;
            if v2_number(
                c.get("post").ok_or(NativeDailySinkError::Serialize)?,
                "snow_ice_kg_m2",
            )? != 0.
            {
                return bad("native_daily_v4.common_surviving_snow");
            }
            let f = c
                .get("prefix_snow")
                .ok_or(NativeDailySinkError::Serialize)?;
            let i = c.get("integrals").ok_or(NativeDailySinkError::Serialize)?;
            let p = c
                .get("contact_projection")
                .ok_or(NativeDailySinkError::Serialize)?;
            (
                pre,
                endpoint,
                vec![
                    -endpoint,
                    -v2_number(f, "frost_kg_m2")?,
                    -v2_number(i, "snow_ice_vapor_in_kg_m2")?,
                    v2_number(f, "sublimation_kg_m2")?,
                    v2_number(i, "snow_ice_vapor_out_kg_m2")?,
                    v2_number(p, "snow_to_litter_melt_kg_m2")?,
                    v2_number(i, "melt_kg_m2")?,
                ],
            )
        } else {
            let b = v3_record_body(record)?;
            let pre = snow_wire(b, "pre_snow")?.0;
            let post = snow_wire(b, "post_snow")?.0;
            let endpoint = snow_wire(b, "endpoint_receipt")?.0;
            let f = b
                .get(if record.get("phase").is_some() {
                    "integrals"
                } else {
                    "snow"
                })
                .ok_or(NativeDailySinkError::Serialize)?;
            let mut t = vec![
                -endpoint,
                -v2_number(f, "frost_kg_m2")?,
                v2_number(f, "sublimation_kg_m2")?,
            ];
            if record.get("phase").is_some() {
                t.push(v2_number(f, "melt_kg_m2")?);
            }
            (pre, post, t)
        };
        if start.is_some() && pre != end {
            return bad("native_daily_v4.snow_continuity");
        }
        start.get_or_insert(pre);
        if (post - pre + mt.iter().sum::<f64>()).abs() > 1e-9 {
            return bad("native_daily_v4.snow_material_clock");
        }
        terms.extend(mt);
        end = post;
        if (end - start.ok_or(NativeDailySinkError::Serialize)? + terms.iter().sum::<f64>()).abs()
            > 1e-9
        {
            return bad("native_daily_v4.snow_material_prefix");
        }
    }
    let start = start.ok_or(NativeDailySinkError::Serialize)?;
    let mass = end - start + terms.iter().sum::<f64>();
    let scale = start.abs() + end.abs() + terms.iter().map(|x| x.abs()).sum::<f64>();
    finite(mass)?;
    finite(scale)?;
    if mass.abs() > 1e-9 + 1e-8 * scale {
        return bad("native_daily_v4.snow_material");
    }
    Ok(MaterialResidualsV4 {
        mass_kg_m2: mass,
        liquid_kg_m2: 0.,
        ice_kg_m2: mass,
        mass_scale_kg_m2: scale,
        liquid_scale_kg_m2: 0.,
        ice_scale_kg_m2: scale,
    })
}
fn combined_material_v4(
    ground: &serde_json::Value,
    snow: &serde_json::Value,
) -> Result<serde_json::Value, NativeDailySinkError> {
    let mut out = serde_json::Map::new();
    for key in [
        "mass_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "mass_scale_kg_m2",
        "liquid_scale_kg_m2",
        "ice_scale_kg_m2",
    ] {
        let value = v2_number(ground, key)? + v2_number(snow, key)?;
        finite(value)?;
        out.insert(key.into(), serde_json::json!(value));
    }
    Ok(serde_json::Value::Object(out))
}

fn snow_wire(
    value: &serde_json::Value,
    key: &'static str,
) -> Result<(f64, f64), NativeDailySinkError> {
    match value.get(key) {
        Some(serde_json::Value::Null) => Ok((0., 0.)),
        Some(v) => Ok((v2_number(v, "mass_kg_m2")?, v2_number(v, "enthalpy_j_m2")?)),
        None => bad("native_daily_v4.snow_state"),
    }
}

fn v3_snow_residuals(
    records: &[serde_json::Value],
) -> Result<serde_json::Value, NativeDailySinkError> {
    let first = records.first().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v3.clocks",
    })?;
    let last = records.last().ok_or(NativeDailySinkError::Invalid {
        field: "native_daily_v3.clocks",
    })?;
    let snow = |record: &serde_json::Value,
                key: &'static str|
     -> Result<(f64, f64), NativeDailySinkError> {
        match record.get(key) {
            Some(serde_json::Value::Null) => Ok((0., 0.)),
            Some(value) => Ok((
                v2_number(value, "mass_kg_m2")?,
                v2_number(value, "enthalpy_j_m2")?,
            )),
            None => bad("native_daily_v3.snow_state"),
        }
    };
    let (s0, h0) = snow(v3_record_body(first)?, "pre_snow")?;
    let (s1, h1) = snow(v3_record_body(last)?, "post_snow")?;
    let (mut mass_terms, mut energy_terms) = (Vec::new(), Vec::new());
    let (mut prefix_mass, mut prefix_energy) = (Vec::new(), Vec::new());
    for (index, record) in records.iter().enumerate() {
        let body = v3_record_body(record)?;
        let (pre_s, pre_h) = snow(body, "pre_snow")?;
        let (post_s, post_h) = snow(body, "post_snow")?;
        if index > 0 {
            let prior = v3_record_body(&records[index - 1])?;
            if prior.get("post_snow") != body.get("pre_snow")
                || prior.get("post_cover") != body.get("pre_cover")
            {
                return bad("native_daily_v3.clock_continuity");
            }
        }
        let endpoint = body
            .get("endpoint_receipt")
            .ok_or(NativeDailySinkError::Serialize)?;
        let (p, hp) = if endpoint.is_null() {
            (0., 0.)
        } else {
            (
                v2_number(endpoint, "mass_kg_m2")?,
                v2_number(endpoint, "enthalpy_j_m2")?,
            )
        };
        let (mt, et) = v3_snow_terms(record, body, p, hp)?;
        let mass_residual = post_s - pre_s + mt.iter().sum::<f64>();
        let energy_residual = post_h - pre_h + et.iter().sum::<f64>();
        if mass_residual.abs() > 1e-9 || energy_residual.abs() > 1e-6 {
            return Err(NativeDailySinkError::Closure {
                field: "native_daily_v3.clock",
            });
        }
        mass_terms.extend(&mt);
        energy_terms.extend(&et);
        prefix_mass.extend(&mt);
        prefix_energy.extend(&et);
        let prefix_mass_residual = post_s - s0 + prefix_mass.iter().sum::<f64>();
        let prefix_energy_residual = post_h - h0 + prefix_energy.iter().sum::<f64>();
        if prefix_mass_residual.abs() > 1e-9 || prefix_energy_residual.abs() > 1e-6 {
            return Err(NativeDailySinkError::Closure {
                field: "native_daily_v3.prefix",
            });
        }
    }
    let mass = s1 - s0 + mass_terms.iter().sum::<f64>();
    let energy = h1 - h0 + energy_terms.iter().sum::<f64>();
    let mass_scale = s0.abs() + s1.abs() + mass_terms.iter().map(|x| x.abs()).sum::<f64>();
    let energy_scale = h0.abs() + h1.abs() + energy_terms.iter().map(|x| x.abs()).sum::<f64>();
    if mass.abs() > 1e-9 + 1e-8 * mass_scale || energy.abs() > 1e-6 + 1e-8 * energy_scale {
        return Err(NativeDailySinkError::Closure {
            field: "native_daily_v3.snow",
        });
    }
    Ok(
        serde_json::json!({"mass_kg_m2":mass,"liquid_kg_m2":0.0,"ice_kg_m2":mass,"energy_j_m2":energy,"mass_scale_kg_m2":mass_scale,"liquid_scale_kg_m2":0.0,"ice_scale_kg_m2":mass_scale,"energy_scale_j_m2":energy_scale}),
    )
}

fn v3_snow_terms(
    record: &serde_json::Value,
    body: &serde_json::Value,
    p: f64,
    hp: f64,
) -> Result<(Vec<f64>, Vec<f64>), NativeDailySinkError> {
    if let Some(phase) = record.get("phase") {
        let flux = phase
            .get("integrals")
            .ok_or(NativeDailySinkError::Serialize)?;
        let f = v2_number(flux, "frost_kg_m2")?;
        let sub = v2_number(flux, "sublimation_kg_m2")?;
        let melt = v2_number(flux, "melt_kg_m2")?;
        let vin = v2_number(flux, "frost_vapor_in_j_m2")?
            + v2_number(flux, "condensation_vapor_in_j_m2")?;
        let vout = v2_number(flux, "sublimation_vapor_out_j_m2")?
            + v2_number(flux, "evaporation_vapor_out_j_m2")?;
        let sw = v2_number(flux, "snow_sw_j_m2")?;
        let lw = v2_number(flux, "snow_lw_j_m2")?;
        let sensible = v2_number(flux, "snow_sensible_j_m2")?;
        let contact = v2_number(flux, "litter_to_snow_j_m2")?;
        let ground = phase.get("ground").ok_or(NativeDailySinkError::Serialize)?;
        if contact.to_bits() != v2_number(ground, "snow_contact_out_j_m2")?.to_bits() {
            return bad("native_daily_v3.contact_pair");
        }
        let hd = v2_number(flux, "drainage_enthalpy_j_m2")?;
        Ok((
            vec![-p, -f, sub, melt],
            vec![-hp, -vin, vout, -sw, -lw, -sensible, -contact, hd],
        ))
    } else {
        let flux = body.get("snow").ok_or(NativeDailySinkError::Serialize)?;
        let ground = body.get("ground").ok_or(NativeDailySinkError::Serialize)?;
        let contact = v2_number(flux, "contact_in_j_m2")?;
        if contact.to_bits() != v2_number(ground, "snow_contact_out_j_m2")?.to_bits() {
            return bad("native_daily_v3.contact_pair");
        }
        let f = v2_number(flux, "frost_kg_m2")?;
        let sub = v2_number(flux, "sublimation_kg_m2")?;
        let vin = v2_number(flux, "vapor_in_j_m2")?;
        let vout = v2_number(flux, "vapor_out_j_m2")?;
        let sw = v2_number(flux, "sw_j_m2")?;
        let lw = v2_number(flux, "lw_j_m2")?;
        let sensible = v2_number(flux, "sensible_in_j_m2")?;
        Ok((
            vec![-p, -f, sub],
            vec![-hp, -vin, vout, -sw, -lw, -sensible, -contact],
        ))
    }
}

fn v2_combined_residuals(
    ground: &serde_json::Value,
    snow: &serde_json::Value,
) -> Result<serde_json::Value, NativeDailySinkError> {
    let keys = [
        ("mass_kg_m2", "mass_scale_kg_m2"),
        ("liquid_kg_m2", "liquid_scale_kg_m2"),
        ("ice_kg_m2", "ice_scale_kg_m2"),
        ("energy_j_m2", "energy_scale_j_m2"),
    ];
    let mut output = serde_json::Map::new();
    for (residual, scale) in keys {
        let combined_residual = v2_number(ground, residual)? + v2_number(snow, residual)?;
        let combined_scale = v2_number(ground, scale)? + v2_number(snow, scale)?;
        finite(combined_residual)?;
        finite(combined_scale)?;
        output.insert(residual.to_string(), serde_json::json!(combined_residual));
        output.insert(scale.to_string(), serde_json::json!(combined_scale));
    }
    Ok(serde_json::Value::Object(output))
}

fn state(
    s: &NativeGroundState,
    p: &[NativeGroundSoilPhase],
) -> Result<State, NativeDailySinkError> {
    if s.soil.len() != p.len() {
        return bad("native_daily.phase_cardinality");
    }
    let l = &s.litter;
    let litter = Litter {
        total_water_kg_m2: l.total_water.as_kg_m2(),
        capacity_state: match l.capacity_state {
            NativeGroundCapacityState::Free => "Free",
            NativeGroundCapacityState::CapacityActive => "CapacityActive",
        },
        liquid_kg_m2: l.liquid.as_kg_m2(),
        ice_kg_m2: l.ice.as_kg_m2(),
        enthalpy_j_m2: l.enthalpy.as_j_m2(),
        temperature_k: l.temperature.as_kelvin(),
    };
    let soil = s
        .soil
        .iter()
        .zip(p)
        .map(|(x, y)| Soil {
            total_water_kg_m2: x.total_water.as_kg_m2(),
            liquid_kg_m2: y.liquid.as_kg_m2(),
            ice_kg_m2: y.ice.as_kg_m2(),
            enthalpy_j_m2: x.enthalpy.as_j_m2(),
            temperature_k: x.temperature.as_kelvin(),
        })
        .collect::<Vec<_>>();
    for x in [
        litter.total_water_kg_m2,
        litter.liquid_kg_m2,
        litter.ice_kg_m2,
        litter.enthalpy_j_m2,
        litter.temperature_k,
    ] {
        finite(x)?;
    }
    for x in &soil {
        for v in [
            x.total_water_kg_m2,
            x.liquid_kg_m2,
            x.ice_kg_m2,
            x.enthalpy_j_m2,
            x.temperature_k,
        ] {
            finite(v)?;
        }
    }
    Ok(State { litter, soil })
}

fn ledger_value(
    l: &openwepp_hillslope_orchestrator::NativeGroundLedger,
    r: &openwepp_hillslope_orchestrator::NativeGroundReceipt,
) -> serde_json::Value {
    serde_json::json!({
        "liquid_in_kg_m2":l.liquid_in,"liquid_out_kg_m2":l.liquid_out,
        "ice_in_kg_m2":l.ice_in,"ice_out_kg_m2":l.ice_out,
        "rain_mass_in_kg_m2":l.rain_mass_in,"drain_mass_out_kg_m2":l.drain_mass_out,
        "liquid_energy_in_j_m2":l.liquid_energy_in,"liquid_energy_out_j_m2":l.liquid_energy_out,
        "ice_energy_in_j_m2":l.ice_energy_in,"ice_energy_out_j_m2":l.ice_energy_out,
        "rain_energy_in_j_m2":l.rain_energy_in,"drain_energy_out_j_m2":l.drain_energy_out,
        "vapor_energy_in_j_m2":l.vapor_energy_in,"vapor_energy_out_j_m2":l.vapor_energy_out,
        "litter_melt_kg_m2":l.melt,"litter_freeze_kg_m2":l.freeze,
        "q_sw_j_m2":r.q_sw,"q_lw_j_m2":r.q_lw,"sensible_j_m2":r.sensible,
    })
}

/// Project an optional admitted dry-snow store into its canonical public wire
/// state. This is pure serialization custody; it does not advance snow physics.
#[must_use]
pub fn project_native_daily_snow_state(
    snow: Option<&openwepp_hillslope_orchestrator::NativeGroundDrySnow>,
) -> serde_json::Value {
    snow.map_or(serde_json::Value::Null, |snow| {
        let layer = snow.layer();
        serde_json::json!({
            "mass_kg_m2":snow.upper_mass().as_kg_m2(),
            "enthalpy_j_m2":snow.upper_enthalpy().as_j_m2(),
            "temperature_k":273.15 + snow.upper_enthalpy().as_j_m2() / (2100.0 * snow.upper_mass().as_kg_m2()),
            "thickness_m":layer.thickness_m,"density_kg_m3":layer.density_kg_m3,
            "age_days":layer.settle_day_count,
        })
    })
}

fn snow_state(
    snow: Option<&openwepp_hillslope_orchestrator::NativeGroundDrySnow>,
) -> serde_json::Value {
    project_native_daily_snow_state(snow)
}
fn add(
    a: &mut Auth,
    s: &mut Scales,
    l: &openwepp_hillslope_orchestrator::NativeGroundLedger,
    r: &openwepp_hillslope_orchestrator::NativeGroundReceipt,
    allow_snow_contact: bool,
    snow_contact_scale: f64,
) -> Result<(), NativeDailySinkError> {
    for x in [
        l.liquid_in,
        l.liquid_out,
        l.ice_in,
        l.ice_out,
        l.rain_mass_in,
        l.drain_mass_out,
        l.liquid_energy_in,
        l.liquid_energy_out,
        l.ice_energy_in,
        l.ice_energy_out,
        l.rain_energy_in,
        l.drain_energy_out,
        l.vapor_energy_in,
        l.vapor_energy_out,
        r.q_sw,
        r.q_lw,
        r.sensible,
        r.top_litter_debit,
        r.top_soil_credit,
        r.snow_contact_out,
    ] {
        finite(x)?;
    }
    if !allow_snow_contact && r.snow_contact_out != 0. {
        return bad("native_daily.snow_contact");
    }
    a.vapor_liquid_mass_in_kg_m2 += l.liquid_in;
    a.vapor_liquid_mass_out_kg_m2 += l.liquid_out;
    a.vapor_ice_mass_in_kg_m2 += l.ice_in;
    a.vapor_ice_mass_out_kg_m2 += l.ice_out;
    a.rain_mass_in_kg_m2 += l.rain_mass_in;
    a.floor_drain_mass_out_kg_m2 += l.drain_mass_out;
    a.liquid_energy_in_j_m2 += l.liquid_energy_in;
    a.liquid_energy_out_j_m2 += l.liquid_energy_out;
    a.ice_energy_in_j_m2 += l.ice_energy_in;
    a.ice_energy_out_j_m2 += l.ice_energy_out;
    a.rain_energy_in_j_m2 += l.rain_energy_in;
    a.floor_drain_energy_out_j_m2 += l.drain_energy_out;
    a.q_sw_j_m2 += r.q_sw;
    a.q_lw_j_m2 += r.q_lw;
    a.sensible_j_m2 += r.sensible;
    a.top_conductive_j_m2 += r.top_litter_debit + r.top_soil_credit;
    a.internal_conductive_j_m2 += r.internal_owner_debits.iter().sum::<f64>()
        + r.internal_receiver_credits.iter().sum::<f64>();
    if allow_snow_contact {
        a.snow_contact_j_m2 += r.snow_contact_out;
    }
    s.m += l.liquid_in.abs()
        + l.liquid_out.abs()
        + l.ice_in.abs()
        + l.ice_out.abs()
        + l.rain_mass_in.abs()
        + l.drain_mass_out.abs();
    s.w += l.liquid_in.abs() + l.liquid_out.abs() + l.rain_mass_in.abs() + l.drain_mass_out.abs();
    s.i += l.ice_in.abs() + l.ice_out.abs();
    s.h += r.q_sw.abs()
        + r.q_lw.abs()
        + r.sensible.abs()
        + l.liquid_energy_in.abs()
        + l.liquid_energy_out.abs()
        + l.ice_energy_in.abs()
        + l.ice_energy_out.abs()
        + l.rain_energy_in.abs()
        + l.drain_energy_out.abs()
        + r.top_litter_debit.abs()
        + r.top_soil_credit.abs()
        + r.internal_owner_debits.iter().map(|x| x.abs()).sum::<f64>()
        + r.internal_receiver_credits
            .iter()
            .map(|x| x.abs())
            .sum::<f64>()
        + snow_contact_scale;
    Ok(())
}
fn req(v: Option<f64>, field: &'static str) -> Result<f64, NativeDailySinkError> {
    let x = v.ok_or(NativeDailySinkError::Invalid { field })?;
    finite(x)?;
    Ok(x)
}
type PlantExportTotals = (f64, f64, f64, f64);

fn edges(
    s: &openwepp_hillslope_orchestrator::DirectNativeHourlyReceiptSnapshot<'_>,
    a: &mut Auth,
    sc: &mut Scales,
) -> Result<(Vec<Edge>, PlantExportTotals), NativeDailySinkError> {
    let gs = s.gross_edges().collect::<Vec<_>>();
    let ts = s.transport_edges().collect::<Vec<_>>();
    if gs.len() != ts.len() {
        return bad("native_daily.edge_cardinality");
    }
    let mut plant = (0., 0., 0., 0.);
    let v = gs
        .iter()
        .zip(ts)
        .map(|(g, t)| edge(g, &t, a, sc, &mut plant))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((v, plant))
}
// Ordered edge auditing retains the authoritative debit/credit accumulation
// sequence. Unit methods cannot be named directly without a production
// dependency on their defining crate.
#[allow(
    clippy::many_single_char_names,
    clippy::redundant_closure_for_method_calls,
    clippy::too_many_lines
)]
fn edge(
    g: &DirectNativeGrossEdgeSnapshot,
    e: &DirectNativeTransportEdgeSnapshot<'_>,
    a: &mut Auth,
    s: &mut Scales,
    p: &mut PlantExportTotals,
) -> Result<Edge, NativeDailySinkError> {
    let m = e.mass().as_kg_m2();
    let h = e.enthalpy().as_j_m2();
    finite(m)?;
    finite(h)?;
    let dm = e.donor_debit_mass().map(|x| x.as_kg_m2());
    let cm = e.receiver_credit_mass().map(|x| x.as_kg_m2());
    let dh = e.donor_debit_enthalpy().map(|x| x.as_j_m2());
    let ch = e.receiver_credit_enthalpy().map(|x| x.as_j_m2());
    let gross_mass = match g {
        DirectNativeGrossEdgeSnapshot::ExternalIngress { amount_m, .. }
        | DirectNativeGrossEdgeSnapshot::Internal { amount_m, .. }
        | DirectNativeGrossEdgeSnapshot::ExternalEgress { amount_m, .. } => amount_m * 1000.0,
    };
    let transfer_mass = match e.transfer() {
        NativeGroundLiquidTransfer::ExternalIngress { mass, .. }
        | NativeGroundLiquidTransfer::Internal { mass, .. }
        | NativeGroundLiquidTransfer::ExternalEgress { mass, .. } => mass.as_kg_m2(),
    };
    if gross_mass.to_bits() != m.to_bits() || transfer_mass.to_bits() != m.to_bits() {
        return bad("native_daily.edge_mass_parity");
    }
    match (g, e.transfer()) {
        (
            DirectNativeGrossEdgeSnapshot::ExternalIngress { receiver_layer, .. },
            NativeGroundLiquidTransfer::ExternalIngress {
                receiver_layer: tr,
                donor_lineage,
                enthalpy: transfer_h,
                donor_temperature,
                caloric_model,
                ..
            },
        ) if receiver_layer == tr => {
            if dm.is_some() || dh.is_some() {
                return bad("native_daily.ingress_endpoint");
            }
            let cm = req(cm, "native_daily.ingress_credit")?;
            let ch = req(ch, "native_daily.ingress_credit")?;
            if cm.to_bits() != m.to_bits()
                || ch.to_bits() != h.to_bits()
                || transfer_h.as_j_m2().to_bits() != h.to_bits()
                || donor_lineage != "native-wb14-ingress"
                || *caloric_model != NativeGroundLiquidCaloricModel::V1
                || !matches!(openwepp_hillslope_orchestrator::native_liquid_temperature_from_supplied_enthalpy(m, h), Ok(expected) if expected == *donor_temperature)
            {
                return bad("native_daily.ingress_parity");
            }
            a.external_ingress_mass_kg_m2 += m;
            a.external_ingress_energy_j_m2 += h;
            s.m += m.abs();
            s.w += m.abs();
            s.h += h.abs();
            Ok(Edge::ExternalIngress {
                receiver_layer: *receiver_layer,
                donor_lineage: donor_lineage.clone(),
                mass_kg_m2: m,
                enthalpy_j_m2: h,
                donor_debit_mass_kg_m2: None,
                donor_debit_enthalpy_j_m2: None,
                receiver_credit_mass_kg_m2: cm,
                receiver_credit_enthalpy_j_m2: ch,
            })
        }
        (
            DirectNativeGrossEdgeSnapshot::ExternalEgress {
                donor_layer, sink, ..
            },
            NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: tr,
                donor_lineage,
                receiver_lineage,
                ..
            },
        ) if donor_layer == tr => {
            if cm.is_some() || ch.is_some() {
                return bad("native_daily.egress_endpoint");
            }
            let dm = req(dm, "native_daily.egress_debit")?;
            let dh = req(dh, "native_daily.egress_debit")?;
            if dm.to_bits() != m.to_bits() || dh.to_bits() != h.to_bits() {
                return bad("native_daily.egress_parity");
            }
            if donor_lineage != &format!("soil-layer:{donor_layer}")
                || receiver_lineage != &format!("native-hydraulic-{sink}")
            {
                return bad("native_daily.egress_lineage");
            }
            a.external_egress_mass_kg_m2 += m;
            a.external_egress_energy_j_m2 += h;
            s.m += m.abs();
            s.w += m.abs();
            s.h += h.abs();
            if *sink == "Plant" {
                p.0 += dm;
                p.2 += dh;
            }
            Ok(Edge::ExternalEgress {
                donor_layer: *donor_layer,
                donor_lineage: donor_lineage.clone(),
                receiver_lineage: receiver_lineage.clone(),
                sink,
                mass_kg_m2: m,
                enthalpy_j_m2: h,
                donor_debit_mass_kg_m2: dm,
                donor_debit_enthalpy_j_m2: dh,
                receiver_credit_mass_kg_m2: None,
                receiver_credit_enthalpy_j_m2: None,
            })
        }
        (
            DirectNativeGrossEdgeSnapshot::Internal {
                donor_layer,
                receiver_layer,
                source,
                ..
            },
            NativeGroundLiquidTransfer::Internal {
                donor_layer: td,
                receiver_layer: tr,
                donor_lineage,
                receiver_lineage,
                ..
            },
        ) if donor_layer == td && receiver_layer == tr => {
            let dm = req(dm, "native_daily.internal_debit")?;
            let cm = req(cm, "native_daily.internal_credit")?;
            let dh = req(dh, "native_daily.internal_debit")?;
            let ch = req(ch, "native_daily.internal_credit")?;
            if dm.to_bits() != m.to_bits()
                || cm.to_bits() != m.to_bits()
                || dh.to_bits() != h.to_bits()
                || ch.to_bits() != h.to_bits()
            {
                return bad("native_daily.internal_parity");
            }
            if donor_lineage != &format!("native-hydraulic-{source}-donor:{donor_layer}")
                || receiver_lineage
                    != &format!("native-hydraulic-{source}-receiver:{receiver_layer}")
            {
                return bad("native_daily.internal_lineage");
            }
            a.internal_debit_mass_kg_m2 += dm;
            a.internal_credit_mass_kg_m2 += cm;
            a.internal_debit_energy_j_m2 += dh;
            a.internal_credit_energy_j_m2 += ch;
            s.m += dm.abs() + cm.abs();
            s.w += dm.abs() + cm.abs();
            s.h += dh.abs() + ch.abs();
            Ok(Edge::Internal {
                donor_layer: *donor_layer,
                receiver_layer: *receiver_layer,
                donor_lineage: donor_lineage.clone(),
                receiver_lineage: receiver_lineage.clone(),
                source,
                mass_kg_m2: m,
                enthalpy_j_m2: h,
                donor_debit_mass_kg_m2: dm,
                receiver_credit_mass_kg_m2: cm,
                donor_debit_enthalpy_j_m2: dh,
                receiver_credit_enthalpy_j_m2: ch,
            })
        }
        _ => bad("native_daily.edge_topology"),
    }
}
// The residual equations retain their conventional compact symbols and exact
// accumulation order from the publication audit.
#[allow(clippy::many_single_char_names)]
#[allow(
    clippy::too_many_lines,
    reason = "The sink closure retains the complete coupled residual and scale proof."
)]
#[derive(Clone, Copy)]
enum DailyEnergyScope {
    Separate,
    OwnerEpochs,
}
#[derive(Clone, Copy)]
struct ClosureContext {
    allow_snow_contact: bool,
    phase: PhaseClosure,
    energy_scope: DailyEnergyScope,
    material_product_enthalpy_out_j_m2: Option<f64>,
}
#[cfg(test)]
fn closure(
    i: &State,
    f: &State,
    a: &Auth,
    s: &mut Scales,
    allow_snow_contact: bool,
    phase: PhaseClosure,
) -> Result<Residuals, NativeDailySinkError> {
    closure_scoped(
        i,
        f,
        a,
        s,
        ClosureContext {
            allow_snow_contact,
            phase,
            energy_scope: DailyEnergyScope::Separate,
            material_product_enthalpy_out_j_m2: None,
        },
    )
}
#[allow(clippy::many_single_char_names, clippy::too_many_lines)] // Preserve historical V1--V3 arithmetic and material accumulation order.
fn closure_scoped(
    i: &State,
    f: &State,
    a: &Auth,
    s: &mut Scales,
    context: ClosureContext,
) -> Result<Residuals, NativeDailySinkError> {
    let ClosureContext {
        allow_snow_contact,
        phase,
        energy_scope,
        material_product_enthalpy_out_j_m2,
    } = context;
    let PhaseClosure {
        melt,
        freeze,
        inward_snow,
    } = phase;
    let t = |x: &State| {
        (
            x.litter.total_water_kg_m2 + x.soil.iter().map(|z| z.total_water_kg_m2).sum::<f64>(),
            x.litter.liquid_kg_m2 + x.soil.iter().map(|z| z.liquid_kg_m2).sum::<f64>(),
            x.litter.ice_kg_m2 + x.soil.iter().map(|z| z.ice_kg_m2).sum::<f64>(),
            x.litter.enthalpy_j_m2 + x.soil.iter().map(|z| z.enthalpy_j_m2).sum::<f64>(),
        )
    };
    let (m0, w0, i0, h0) = t(i);
    let (m1, w1, i1, h1) = t(f);
    s.m += m0.abs() + m1.abs() + inward_snow.0.abs();
    s.w += w0.abs() + w1.abs() + melt.abs() + freeze.abs() + inward_snow.0.abs();
    s.i += i0.abs() + i1.abs() + melt.abs() + freeze.abs();
    s.h += i.litter.enthalpy_j_m2.abs()
        + i.soil
            .iter()
            .map(|layer| layer.enthalpy_j_m2.abs())
            .sum::<f64>()
        + f.litter.enthalpy_j_m2.abs()
        + f.soil
            .iter()
            .map(|layer| layer.enthalpy_j_m2.abs())
            .sum::<f64>()
        + inward_snow.1.abs()
        + material_product_enthalpy_out_j_m2.map_or(0.0, f64::abs);
    let r = Residuals {
        mass_kg_m2: m1
            - m0
            - a.vapor_liquid_mass_in_kg_m2
            - a.rain_mass_in_kg_m2
            - a.vapor_ice_mass_in_kg_m2
            + a.vapor_liquid_mass_out_kg_m2
            + a.vapor_ice_mass_out_kg_m2
            + a.floor_drain_mass_out_kg_m2
            - a.external_ingress_mass_kg_m2
            + a.external_egress_mass_kg_m2
            + a.internal_debit_mass_kg_m2
            - a.internal_credit_mass_kg_m2
            - inward_snow.0,

        liquid_kg_m2: w1 - w0 - a.vapor_liquid_mass_in_kg_m2 - a.rain_mass_in_kg_m2 - inward_snow.0
            + a.vapor_liquid_mass_out_kg_m2
            + a.floor_drain_mass_out_kg_m2
            - a.external_ingress_mass_kg_m2
            + a.external_egress_mass_kg_m2
            + a.internal_debit_mass_kg_m2
            - a.internal_credit_mass_kg_m2
            - melt
            + freeze,
        ice_kg_m2: i1 - i0 - a.vapor_ice_mass_in_kg_m2 + a.vapor_ice_mass_out_kg_m2 + melt - freeze,
        energy_j_m2: if allow_snow_contact {
            h1 - h0 - a.q_sw_j_m2 - a.q_lw_j_m2 + a.sensible_j_m2
                - inward_snow.1
                - a.liquid_energy_in_j_m2
                - a.rain_energy_in_j_m2
                + a.liquid_energy_out_j_m2
                - a.ice_energy_in_j_m2
                + a.ice_energy_out_j_m2
                + a.floor_drain_energy_out_j_m2
                + a.top_conductive_j_m2
                + a.internal_conductive_j_m2
                + a.snow_contact_j_m2
                - a.external_ingress_energy_j_m2
                + a.external_egress_energy_j_m2
                + a.internal_debit_energy_j_m2
                - a.internal_credit_energy_j_m2
                + material_product_enthalpy_out_j_m2.unwrap_or(0.0)
        } else {
            h1 - h0 - a.q_sw_j_m2 - a.q_lw_j_m2 + a.sensible_j_m2
                - inward_snow.1
                - a.liquid_energy_in_j_m2
                - a.rain_energy_in_j_m2
                + a.liquid_energy_out_j_m2
                - a.ice_energy_in_j_m2
                + a.ice_energy_out_j_m2
                + a.floor_drain_energy_out_j_m2
                + a.top_conductive_j_m2
                + a.internal_conductive_j_m2
                - a.external_ingress_energy_j_m2
                + a.external_egress_energy_j_m2
                + a.internal_debit_energy_j_m2
                - a.internal_credit_energy_j_m2
                + material_product_enthalpy_out_j_m2.unwrap_or(0.0)
        },
        mass_scale_kg_m2: s.m,
        liquid_scale_kg_m2: s.w,
        ice_scale_kg_m2: s.i,
        energy_scale_j_m2: s.h,
    };
    for x in [
        r.mass_kg_m2,
        r.liquid_kg_m2,
        r.ice_kg_m2,
        r.energy_j_m2,
        r.mass_scale_kg_m2,
        r.liquid_scale_kg_m2,
        r.ice_scale_kg_m2,
        r.energy_scale_j_m2,
    ] {
        finite(x)?;
    }
    if r.mass_kg_m2.abs() > 1e-9 + 1e-8 * r.mass_scale_kg_m2 {
        return Err(NativeDailySinkError::Closure { field: "mass" });
    }
    if r.liquid_kg_m2.abs() > 1e-9 + 1e-8 * r.liquid_scale_kg_m2 {
        return Err(NativeDailySinkError::Closure { field: "liquid" });
    }
    if r.ice_kg_m2.abs() > 1e-9 + 1e-8 * r.ice_scale_kg_m2 {
        return Err(NativeDailySinkError::Closure { field: "ice" });
    }
    if matches!(energy_scope, DailyEnergyScope::Separate)
        && r.energy_j_m2.abs() > 1e-6 + 1e-8 * r.energy_scale_j_m2
    {
        return Err(NativeDailySinkError::Closure { field: "energy" });
    }
    Ok(r)
}
fn wb(
    w: &openwepp_hillslope_orchestrator::DirectNativeWb14PartitionSnapshot,
    l: &openwepp_hillslope_orchestrator::NativeGroundLedger,
) -> Result<(), NativeDailySinkError> {
    let (im, inf, ret, run) = (
        w.ingress_mass.as_kg_m2(),
        w.infiltration_mass.as_kg_m2(),
        w.retention_mass.as_kg_m2(),
        w.runoff_mass.as_kg_m2(),
    );
    let (ih, infh, reth, runh) = (
        w.ingress_energy.as_j_m2(),
        w.infiltration_energy.as_j_m2(),
        w.retention_energy.as_j_m2(),
        w.runoff_energy.as_j_m2(),
    );
    let (runon_m, runon_h) = (
        w.inter_ofe_runon_mass.as_kg_m2(),
        w.inter_ofe_runon_energy.as_j_m2(),
    );
    for x in [im, inf, ret, run, ih, infh, reth, runh, runon_m, runon_h] {
        finite(x)?;
    }
    if (im - inf - ret).abs() > 1e-9 + 1e-8 * (im.abs() + inf.abs() + ret.abs())
        || (ih - infh - reth).abs() > 1e-6 + 1e-8 * (ih.abs() + infh.abs() + reth.abs())
    {
        return Err(NativeDailySinkError::Closure {
            field: "wb14_ingress",
        });
    }
    if (l.drain_mass_out + runon_m - im - run).abs()
        > 1e-9 + 1e-8 * (l.drain_mass_out.abs() + runon_m.abs() + im.abs() + run.abs())
        || (l.drain_energy_out + runon_h - ih - runh).abs()
            > 1e-6 + 1e-8 * (l.drain_energy_out.abs() + runon_h.abs() + ih.abs() + runh.abs())
    {
        return Err(NativeDailySinkError::Closure {
            field: "wb14_floor",
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn v5_plant_credit_bijection_rejects_missing_duplicate_unmatched_and_mass_aliases() {
        use openwepp_hillslope_orchestrator::{
            DirectVegetatedPlantEgress, NativePmetLayerUptakeAudit,
        };
        let row = |index, actual| NativePmetLayerUptakeAudit {
            layer_index: index,
            root_overlap_m: 0.05,
            pre_liquid_kg_m2: 10.0,
            pre_ice_kg_m2: 0.0,
            residual_water_m: 0.0025,
            field_capacity_m: 0.01,
            upper_limit_m: 0.02,
            potential_uptake_m: actual,
            actual_uptake_m: actual,
        };
        let rows = [row(0, 0.001), row(1, 0.002), row(2, 0.0)];
        let edge = |index, mass| DirectVegetatedPlantEgress {
            donor_layer: index,
            mass_kg_m2: mass,
            enthalpy_j_m2: mass * 350_000.0,
            donor_id: format!("soil-layer:{index}"),
            receiver_id: "native-hydraulic-Plant".to_owned(),
        };
        let valid = [edge(0, 1.0), edge(1, 2.0)];
        assert!(super::validate_v5_plant_bijection(&rows, &valid).is_ok());
        assert!(super::validate_v5_plant_bijection(&rows, &valid[..1]).is_err());
        assert!(
            super::validate_v5_plant_bijection(&rows, &[valid[0].clone(), valid[0].clone()])
                .is_err()
        );
        assert!(
            super::validate_v5_plant_bijection(&rows, &[valid[0].clone(), edge(2, 2.0)]).is_err()
        );
        assert!(
            super::validate_v5_plant_bijection(&rows, &[valid[0].clone(), edge(3, 2.0)]).is_err()
        );
        let mut wrong = valid.clone();
        wrong[1].mass_kg_m2 = f64::from_bits(2.0_f64.to_bits() + 1);
        assert!(super::validate_v5_plant_bijection(&rows, &wrong).is_err());
        wrong = valid.clone();
        wrong[1].donor_id = "soil-layer:0".to_owned();
        assert!(super::validate_v5_plant_bijection(&rows, &wrong).is_err());
        wrong = valid.clone();
        wrong[1].enthalpy_j_m2 = f64::NAN;
        assert!(super::validate_v5_plant_bijection(&rows, &wrong).is_err());
        assert!(super::validate_v5_plant_bijection(&[row(0, 0.0)], &[]).is_ok());
        assert!(super::validate_v5_plant_bijection(&[row(0, 0.0)], &[edge(0, 0.0)]).is_err());
    }

    fn v4_common_clock(contact_melt: f64, contact_heat: f64) -> serde_json::Value {
        serde_json::json!({"common_node":{"pre":{"snow":{"mass_kg_m2":1.0,"enthalpy_j_m2":0.0}},"post":{"snow_ice_kg_m2":0.0},"endpoint_receipt":null,"prefix_snow":{"frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,"vapor_out_j_m2":0.0,"sw_j_m2":0.0,"lw_j_m2":0.0,"sensible_in_j_m2":0.0,"contact_in_j_m2":0.0},"integrals":{"snow_ice_vapor_in_kg_m2":0.0,"snow_ice_vapor_out_kg_m2":0.0,"melt_kg_m2":0.0,"ice_vapor_in_j_m2":0.0,"ice_vapor_out_j_m2":0.0,"snow_sw_j_m2":0.0,"snow_lw_j_m2":0.0,"sensible_j_m2":0.0,"drainage_enthalpy_j_m2":0.0},"contact_projection":{"snow_to_litter_melt_kg_m2":contact_melt,"litter_to_snow_heat_j_m2":contact_heat,"meltwater_enthalpy_to_litter_j_m2":333_600.0},"common_ground":{"snow_contact_out_j_m2":0.0,"ledger":{"sensible_j_m2":0.0}}}})
    }

    #[test]
    fn v4_common_snow_material_telescope_rejects_melt_and_join_poison() {
        let valid = vec![v4_common_clock(1.0, 333_600.0)];
        assert!(super::v4_snow_residuals(&valid).is_ok());
        let mut duplicate = valid.clone();
        duplicate[0]["common_node"]["contact_projection"]["snow_to_litter_melt_kg_m2"] = 2.0.into();
        assert!(super::v4_snow_residuals(&duplicate).is_err());
        let mut join = valid.clone();
        join.push(v4_common_clock(0.0, 0.0));
        assert!(super::v4_snow_residuals(&join).is_err());
    }
    #[test]
    fn v4_common_node_report_balance_keeps_litter_and_soil_faces_internal() {
        // The node already owns litter enthalpy.  The nonzero paired top face
        // moves energy between that node and soil, so neither side is external.
        let contact = common_node_state(1.0, 2.0, 100.0);
        let common = common_node_state(0.5, 2.0, 120.0);
        let contact_ground = common_ground_state(2.0, 40.0, 3.0, 50.0);
        let common_ground = common_ground_state(2.0, 45.0, 3.5, 55.0);
        let mut integrals = common_node_integrals(25.0);
        integrals.soil_top_debit_j_m2 = 10.0;
        integrals.soil_top_credit_j_m2 = 10.0;

        let valid = super::common_node_balance(
            &contact,
            &common,
            &contact_ground,
            &common_ground,
            &integrals,
        )
        .expect("finite common-node report");
        assert_eq!(valid[0].to_bits(), 0_f64.to_bits());
        assert_eq!(valid[2].to_bits(), 0_f64.to_bits());
        assert!(valid[1] > 0.0 && valid[3] > 0.0);

        let external_energy = common_node_integrals(24.0);
        assert_ne!(
            super::common_node_balance(
                &contact,
                &common,
                &contact_ground,
                &common_ground,
                &external_energy,
            )
            .expect("finite external-energy poison")[2]
                .to_bits(),
            0_f64.to_bits()
        );

        let poisoned_owner = common_ground_state(2.0, 45.0, 3.5, 56.0);
        assert_ne!(
            super::common_node_balance(
                &contact,
                &common,
                &contact_ground,
                &poisoned_owner,
                &integrals,
            )
            .expect("finite owner-store poison")[2]
                .to_bits(),
            0_f64.to_bits()
        );
    }
    use openwepp_hillslope_orchestrator::{
        DirectNativeWb14PartitionSnapshot, NativeGroundCapacityState,
        NativeGroundCommonNodeIntegralsReport, NativeGroundCommonNodeStateReport,
        NativeGroundLedger, NativeGroundLitter, NativeGroundSoilLayer, NativeGroundState,
    };
    use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin, WaterDepthMeters};

    use super::{
        Auth, Litter, NativeDailySinkError, PhaseClosure, Scales, Soil, State, add, closure,
        finite, req, v2_combined_residuals, v2_hourly_contact_scale, v2_snow_residuals,
        v3_snow_residuals, wb,
    };

    fn state(total: f64, liquid: f64, ice: f64, enthalpy: f64) -> State {
        State {
            litter: Litter {
                total_water_kg_m2: 0.0,
                capacity_state: "inactive",
                liquid_kg_m2: 0.0,
                ice_kg_m2: 0.0,
                enthalpy_j_m2: 0.0,
                temperature_k: 273.15,
            },
            soil: vec![Soil {
                total_water_kg_m2: total,
                liquid_kg_m2: liquid,
                ice_kg_m2: ice,
                enthalpy_j_m2: enthalpy,
                temperature_k: 273.15,
            }],
        }
    }

    fn common_node_state(
        snow_ice_kg_m2: f64,
        litter_total_kg_m2: f64,
        enthalpy_j_m2: f64,
    ) -> NativeGroundCommonNodeStateReport {
        NativeGroundCommonNodeStateReport {
            snow_ice_kg_m2,
            litter_total_kg_m2,
            litter_liquid_kg_m2: litter_total_kg_m2,
            litter_ice_kg_m2: 0.0,
            enthalpy_j_m2,
            temperature_k: 273.15,
        }
    }

    fn common_ground_state(
        litter_total_kg_m2: f64,
        litter_enthalpy_j_m2: f64,
        soil_total_kg_m2: f64,
        soil_enthalpy_j_m2: f64,
    ) -> NativeGroundState {
        let mass = |value| AreaMass::try_new(value).expect("nonnegative test mass");
        let energy = |value| AreaEnergy::try_new(value).expect("finite test energy");
        let temperature = TemperatureKelvin::try_new(273.15).expect("test temperature");
        NativeGroundState {
            litter: NativeGroundLitter {
                total_water: mass(litter_total_kg_m2),
                capacity_state: NativeGroundCapacityState::Free,
                liquid: mass(litter_total_kg_m2),
                ice: mass(0.0),
                enthalpy: energy(litter_enthalpy_j_m2),
                temperature,
            },
            soil: vec![NativeGroundSoilLayer {
                total_water: mass(soil_total_kg_m2),
                enthalpy: energy(soil_enthalpy_j_m2),
                temperature,
            }],
        }
    }

    fn common_node_integrals(snow_shortwave_j_m2: f64) -> NativeGroundCommonNodeIntegralsReport {
        NativeGroundCommonNodeIntegralsReport {
            soil_faces_j_m2: [0.0; 10],
            snow_ice_vapor_in_kg_m2: 0.0,
            snow_ice_vapor_out_kg_m2: 0.0,
            litter_liquid_vapor_in_kg_m2: 0.0,
            litter_liquid_vapor_out_kg_m2: 0.0,
            litter_ice_vapor_in_kg_m2: 0.0,
            litter_ice_vapor_out_kg_m2: 0.0,
            melt_kg_m2: 0.0,
            freeze_kg_m2: 0.0,
            snow_shortwave_j_m2,
            snow_longwave_j_m2: 0.0,
            litter_shortwave_j_m2: 0.0,
            litter_longwave_j_m2: 0.0,
            snow_sensible_j_m2: 0.0,
            litter_sensible_j_m2: 0.0,
            sensible_j_m2: 0.0,
            soil_top_debit_j_m2: 0.0,
            soil_top_credit_j_m2: 0.0,
            ice_vapor_in_energy_j_m2: 0.0,
            ice_vapor_out_energy_j_m2: 0.0,
            liquid_vapor_in_energy_j_m2: 0.0,
            liquid_vapor_out_energy_j_m2: 0.0,
            litter_ice_vapor_in_energy_j_m2: 0.0,
            litter_ice_vapor_out_energy_j_m2: 0.0,
        }
    }

    fn wb14() -> (DirectNativeWb14PartitionSnapshot, NativeGroundLedger) {
        let mass = |value| AreaMass::try_new(value).expect("nonnegative test mass");
        let energy = |value| AreaEnergy::try_new(value).expect("finite test energy");
        (
            DirectNativeWb14PartitionSnapshot {
                ingress_mass: mass(10.0),
                ingress_energy: energy(100.0),
                inter_ofe_runon_mass: mass(0.0),
                inter_ofe_runon_energy: energy(0.0),
                infiltration_mass: mass(6.0),
                infiltration_energy: energy(60.0),
                retention_mass: mass(4.0),
                retention_energy: energy(40.0),
                runoff_depth_m: WaterDepthMeters::try_new(0.002).expect("finite test depth"),
                runoff_mass: mass(2.0),
                runoff_energy: energy(20.0),
            },
            NativeGroundLedger {
                drain_mass_out: 12.0,
                drain_energy_out: 120.0,
                ..NativeGroundLedger::default()
            },
        )
    }

    #[test]
    fn helper_rejects_nonfinite_and_missing_endpoint() {
        assert!(matches!(
            finite(f64::NAN),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily.nonfinite"
            })
        ));
        assert!(matches!(
            req(None, "test.endpoint"),
            Err(NativeDailySinkError::Invalid {
                field: "test.endpoint"
            })
        ));
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "Exact contact-scale custody literals are intentional."
    )]
    fn v2_ground_scale_retains_opposite_clock_contacts_without_a_third_term() {
        let receipt = openwepp_hillslope_orchestrator::NativeGroundReceipt {
            warm_zero_ice_witness: false,
            energy_ownership:
                openwepp_hillslope_orchestrator::NativeGroundEnergyOwnership::SeparateLitter,
            snow_contact_out: 0.0,
            q_sw: 0.0,
            q_lw: 0.0,
            sensible: 0.0,
            top_conduction: 0.0,
            internal_conduction: Vec::new(),
            top_litter_debit: 0.0,
            top_soil_credit: 0.0,
            internal_owner_debits: Vec::new(),
            internal_receiver_credits: Vec::new(),
            soil_melt: Vec::new(),
            soil_freeze: Vec::new(),
            ledger: NativeGroundLedger::default(),
            capacity_contacts: Vec::new(),
            accepted_steps: 0,
        };
        let mut auth = Auth::default();
        let mut scales = Scales::default();
        add(
            &mut auth,
            &mut scales,
            &NativeGroundLedger::default(),
            &receipt,
            true,
            6.0,
        )
        .expect("detailed V2 contact scale");
        assert_eq!(scales.h, 6.0);
        assert_eq!(auth.snow_contact_j_m2, 0.0);
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "Exact contact-scale custody literals are intentional."
    )]
    fn v2_hourly_contact_join_is_exact_and_retains_unsigned_scale() {
        assert_eq!(
            v2_hourly_contact_scale(-1.0, -2.0, 1.0).expect("ordered contact join"),
            3.0
        );
        assert!(matches!(
            v2_hourly_contact_scale(0.0, -2.0, 1.0),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily_v2.contact_aggregate"
            })
        ));
        assert!(matches!(
            v2_hourly_contact_scale(-0.0, -0.0, 0.0),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily_v2.contact_aggregate"
            })
        ));
    }

    #[test]
    fn v2_combined_residuals_reject_finite_operand_overflow() {
        let zero = serde_json::json!({
            "mass_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"energy_j_m2":0.0,
            "mass_scale_kg_m2":0.0,"liquid_scale_kg_m2":0.0,"ice_scale_kg_m2":0.0,"energy_scale_j_m2":0.0
        });
        let mut residual_overflow = zero.clone();
        residual_overflow["mass_kg_m2"] = serde_json::json!(f64::MAX);
        assert!(matches!(
            v2_combined_residuals(&residual_overflow, &residual_overflow),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily.nonfinite"
            })
        ));
        let mut scale_overflow = zero;
        scale_overflow["energy_scale_j_m2"] = serde_json::json!(f64::MAX);
        assert!(matches!(
            v2_combined_residuals(&scale_overflow, &scale_overflow),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily.nonfinite"
            })
        ));
    }

    #[test]
    fn v1_signed_zero_contact_is_not_accumulated_and_nonzero_rejects() {
        let mut receipt = openwepp_hillslope_orchestrator::NativeGroundReceipt {
            warm_zero_ice_witness: false,
            energy_ownership:
                openwepp_hillslope_orchestrator::NativeGroundEnergyOwnership::SeparateLitter,
            snow_contact_out: -0.0,
            q_sw: 0.0,
            q_lw: 0.0,
            sensible: 0.0,
            top_conduction: 0.0,
            internal_conduction: Vec::new(),
            top_litter_debit: 0.0,
            top_soil_credit: 0.0,
            internal_owner_debits: Vec::new(),
            internal_receiver_credits: Vec::new(),
            soil_melt: Vec::new(),
            soil_freeze: Vec::new(),
            ledger: NativeGroundLedger::default(),
            capacity_contacts: Vec::new(),
            accepted_steps: 0,
        };
        let mut auth = Auth::default();
        add(
            &mut auth,
            &mut Scales::default(),
            &NativeGroundLedger::default(),
            &receipt,
            false,
            0.0,
        )
        .expect("V1 signed zero");
        assert_eq!(auth.snow_contact_j_m2.to_bits(), 0.0_f64.to_bits());
        receipt.snow_contact_out = 1.0;
        assert!(matches!(
            add(
                &mut Auth::default(),
                &mut Scales::default(),
                &NativeGroundLedger::default(),
                &receipt,
                false,
                0.0,
            ),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily.snow_contact"
            })
        ));
    }

    fn cold_clock(pre: f64, post: f64, p: f64, contact: f64) -> serde_json::Value {
        serde_json::json!({"pre_snow":{"mass_kg_m2":pre,"enthalpy_j_m2":0.0},"post_snow":{"mass_kg_m2":post,"enthalpy_j_m2":0.0},"pre_cover":{"n":0},"post_cover":{"n":0},"endpoint_receipt":if p==0.0 {serde_json::Value::Null} else {serde_json::json!({"mass_kg_m2":p,"enthalpy_j_m2":0.0})},"ground":{"snow_contact_out_j_m2":contact},"snow":{"frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,"vapor_out_j_m2":0.0,"sw_j_m2":0.0,"lw_j_m2":0.0,"sensible_in_j_m2":0.0,"contact_in_j_m2":contact}})
    }

    #[test]
    fn v2_snow_rejects_a_cancelling_bad_clock_and_contact_mismatch() {
        let clocks = vec![
            cold_clock(0.0, 2.0, 1.0, 0.0),
            cold_clock(2.0, 1.0, 0.0, 0.0),
        ];
        assert!(matches!(
            v2_snow_residuals(&clocks),
            Err(NativeDailySinkError::Closure {
                field: "native_daily_v2.clock"
            })
        ));
        let mut mismatched = vec![cold_clock(0.0, 1.0, 1.0, 0.0)];
        mismatched[0]["ground"]["snow_contact_out_j_m2"] = serde_json::json!(1.0);
        assert!(matches!(
            v2_snow_residuals(&mismatched),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily_v2.contact_pair"
            })
        ));
    }

    #[test]
    fn v2_snow_rejects_prefix_drift_and_discontinuous_state_or_cover() {
        // Each residual is below the absolute per-clock limit, but their
        // prefix is not; a daily relative tolerance must not hide it.
        let clocks = vec![
            cold_clock(0.0, 1.000_000_000_75, 1.0, 0.0),
            cold_clock(1.000_000_000_75, 1.000_000_001_5, 0.0, 0.0),
        ];
        assert!(matches!(
            v2_snow_residuals(&clocks),
            Err(NativeDailySinkError::Closure {
                field: "native_daily_v2.prefix"
            })
        ));
        let mut discontinuous = vec![
            cold_clock(0.0, 1.0, 1.0, 0.0),
            cold_clock(2.0, 2.0, 0.0, 0.0),
        ];
        assert!(matches!(
            v2_snow_residuals(&discontinuous),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily_v2.clock_continuity"
            })
        ));
        discontinuous[1]["pre_snow"] = discontinuous[0]["post_snow"].clone();
        discontinuous[1]["pre_cover"] = serde_json::json!({"n":1});
        assert!(matches!(
            v2_snow_residuals(&discontinuous),
            Err(NativeDailySinkError::Invalid {
                field: "native_daily_v2.clock_continuity"
            })
        ));
    }

    #[test]
    fn v2_snow_daily_scale_counts_global_endpoints_once() {
        let clocks = vec![
            cold_clock(0.0, 1.0, 1.0, 0.0),
            cold_clock(1.0, 2.0, 1.0, 0.0),
        ];
        let residuals = v2_snow_residuals(&clocks).expect("balanced clocks");
        assert_eq!(residuals["mass_scale_kg_m2"], serde_json::json!(4.0));
        assert_eq!(residuals["ice_scale_kg_m2"], serde_json::json!(4.0));
    }

    fn v3_algebra_fixture() -> Vec<serde_json::Value> {
        let cold = |pre: f64, post: f64, pre_h: f64, post_h: f64, sw: f64| {
            serde_json::json!({
                "kind":"cold_v2","cold":{"pre_snow":{"mass_kg_m2":pre,"enthalpy_j_m2":pre_h},"post_snow":{"mass_kg_m2":post,"enthalpy_j_m2":post_h},"pre_cover":{"n":0},"post_cover":{"n":0},"endpoint_receipt":null,"ground":{"snow_contact_out_j_m2":0.0},"snow":{"frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,"vapor_out_j_m2":0.0,"sw_j_m2":sw,"lw_j_m2":0.0,"sensible_in_j_m2":0.0,"contact_in_j_m2":0.0}}
            })
        };
        let phase = |pre: f64,
                     post: f64,
                     pre_h: f64,
                     post_h: f64,
                     endpoint: Option<(f64, f64)>,
                     melt: f64,
                     hd: f64,
                     sw: f64| {
            let endpoint = endpoint.map_or(
                serde_json::Value::Null,
                |(m, h)| serde_json::json!({"mass_kg_m2":m,"enthalpy_j_m2":h}),
            );
            serde_json::json!({
                "kind":"phase_v3",
                "phase": {
                    "pre_snow":{"mass_kg_m2":pre,"enthalpy_j_m2":pre_h},
                    "post_snow":{"mass_kg_m2":post,"enthalpy_j_m2":post_h},
                    "pre_cover":{"n":0}, "post_cover":{"n":0}, "endpoint_receipt":endpoint,
                    "ground":{"snow_contact_out_j_m2":0.0},
                    "integrals": {
                        "frost_kg_m2":if pre == 0.0 {0.1} else {0.0}, "sublimation_kg_m2":0.0,
                        "condensation_kg_m2":0.0, "evaporation_kg_m2":0.0, "melt_kg_m2":melt,
                        "frost_vapor_in_j_m2":0.0, "sublimation_vapor_out_j_m2":0.0,
                        "condensation_vapor_in_j_m2":0.0, "evaporation_vapor_out_j_m2":0.0,
                        "drainage_enthalpy_j_m2":hd, "phase_heat_j_m2":0.0, "snow_sw_j_m2":sw,
                        "snow_lw_j_m2":0.0, "snow_sensible_j_m2":0.0, "litter_to_snow_j_m2":0.0
                    }
                }
            })
        };
        let mut records = Vec::with_capacity(48);
        records.extend((0..9).map(|_| cold(0.0, 0.0, 0.0, 0.0, 0.0)));
        records.push(cold(0.0, 0.1, 0.0, -100.0, 0.0));
        records[9]["cold"]["endpoint_receipt"] =
            serde_json::json!({"mass_kg_m2":0.1,"enthalpy_j_m2":-100.0});
        records.extend((10..34).map(|_| cold(0.1, 0.1, -100.0, -100.0, 0.0)));
        records.push(phase(
            0.1,
            0.1009,
            -100.0,
            -1.0,
            Some((0.001, -1.0)),
            0.0001,
            33.36,
            133.36,
        ));
        records.extend((35..48).map(|_| cold(0.1009, 0.1009, -1.0, -1.0, 0.0)));
        records
    }

    #[test]
    fn v3_snow_reconstructs_48_clock_algebra_and_rejects_cancelled_corruption() {
        let clocks = v3_algebra_fixture();
        assert_eq!(clocks.len(), 48);
        let residuals = v3_snow_residuals(&clocks).expect("balanced V3 clocks");
        assert!(residuals["mass_kg_m2"].as_f64().expect("mass").abs() < 1e-12);
        assert!(residuals["energy_j_m2"].as_f64().expect("energy").abs() < 1e-9);
        assert_eq!(residuals["mass_scale_kg_m2"], serde_json::json!(0.202));
        assert_eq!(residuals["energy_scale_j_m2"], serde_json::json!(268.72));

        let mut corrupted = clocks;
        corrupted[34]["phase"]["integrals"]["snow_sw_j_m2"] = 134.36.into();
        corrupted[35]["cold"]["snow"]["sw_j_m2"] = (-1.0).into();
        assert!(matches!(
            v3_snow_residuals(&corrupted),
            Err(NativeDailySinkError::Closure {
                field: "native_daily_v3.clock"
            })
        ));
    }

    #[test]
    fn v3_snow_clock_and_prefix_closure_use_strict_absolute_limits() {
        let clocks = v3_algebra_fixture();

        // The phase clock's energy scale is large enough that the former
        // scale-inflated clock tolerance admitted this 2e-6 J/m2 residual.
        let mut clock_drift = clocks.clone();
        clock_drift[34]["phase"]["integrals"]["snow_sw_j_m2"] = 133.360_002.into();
        assert!(matches!(
            v3_snow_residuals(&clock_drift),
            Err(NativeDailySinkError::Closure {
                field: "native_daily_v3.clock"
            })
        ));

        // Each member stays below the per-clock 1e-6 J/m2 limit, but their
        // uncancelled prefix must still fail the independent absolute bound.
        let mut prefix_drift = clocks;
        prefix_drift[10]["cold"]["snow"]["sw_j_m2"] = 0.000_000_75.into();
        prefix_drift[11]["cold"]["snow"]["sw_j_m2"] = 0.000_000_75.into();
        assert!(matches!(
            v3_snow_residuals(&prefix_drift),
            Err(NativeDailySinkError::Closure {
                field: "native_daily_v3.prefix"
            })
        ));
    }

    #[test]
    fn closure_accepts_balanced_snapshot_and_rejects_mass_energy_and_phase_drift() {
        let initial = state(10.0, 7.0, 3.0, 50.0);
        assert!(
            closure(
                &initial,
                &initial,
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (0.0, 0.0)
                },
            )
            .is_ok()
        );

        assert!(matches!(
            closure(
                &initial,
                &state(11.0, 8.0, 3.0, 50.0),
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (0.0, 0.0)
                },
            ),
            Err(NativeDailySinkError::Closure { field: "mass" })
        ));
        assert!(matches!(
            closure(
                &initial,
                &state(10.0, 7.0, 3.0, 51.0),
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (0.0, 0.0)
                },
            ),
            Err(NativeDailySinkError::Closure { field: "energy" })
        ));
        assert!(matches!(
            closure(
                &initial,
                &state(10.0, 8.0, 2.0, 50.0),
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (0.0, 0.0)
                },
            ),
            Err(NativeDailySinkError::Closure { field: "liquid" })
        ));
        assert!(matches!(
            closure(
                &initial,
                &state(10.0, 7.0, 2.0, 50.0),
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (0.0, 0.0)
                },
            ),
            Err(NativeDailySinkError::Closure { field: "ice" })
        ));
    }

    #[test]
    fn closure_accounts_for_sealed_inward_snow_drain_before_validation() {
        let initial = state(10.0, 7.0, 3.0, 50.0);
        let d = 2.0;
        let hd = 333_600.0 * d;
        let mut post = state(10.0, 7.0, 3.0, 50.0);
        post.litter.total_water_kg_m2 = d;
        post.litter.liquid_kg_m2 = d;
        post.litter.enthalpy_j_m2 = hd;
        let mut scales = Scales::default();
        let result = closure(
            &initial,
            &post,
            &Auth::default(),
            &mut scales,
            false,
            PhaseClosure {
                melt: 0.0,
                freeze: 0.0,
                inward_snow: (d, hd),
            },
        )
        .expect("sealed inward receiver closes");
        assert_eq!(result.mass_kg_m2.to_bits(), 0.0f64.to_bits());
        assert_eq!(result.liquid_kg_m2.to_bits(), 0.0f64.to_bits());
        assert_eq!(result.energy_j_m2.to_bits(), 0.0f64.to_bits());
        assert_eq!(result.mass_scale_kg_m2.to_bits(), 24.0f64.to_bits());
        assert_eq!(result.liquid_scale_kg_m2.to_bits(), 18.0f64.to_bits());
        assert_eq!(result.energy_scale_j_m2.to_bits(), 1_334_500.0f64.to_bits());
        assert!(
            closure(
                &initial,
                &post,
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (d + 1.0, hd)
                },
            )
            .is_err()
        );
        assert!(
            closure(
                &initial,
                &post,
                &Auth::default(),
                &mut Scales::default(),
                false,
                PhaseClosure {
                    melt: 0.0,
                    freeze: 0.0,
                    inward_snow: (d, hd + 1.0)
                },
            )
            .is_err()
        );
    }

    #[test]
    fn wb14_accepts_balanced_snapshot_and_rejects_ingress_and_floor_drift() {
        let (partition, ledger) = wb14();
        assert!(wb(&partition, &ledger).is_ok());

        let mut ingress = partition;
        ingress.retention_mass = AreaMass::try_new(3.0).expect("nonnegative test mass");
        assert!(matches!(
            wb(&ingress, &ledger),
            Err(NativeDailySinkError::Closure {
                field: "wb14_ingress"
            })
        ));
        let mut floor = ledger;
        floor.drain_energy_out = 119.0;
        assert!(matches!(
            wb(&partition, &floor),
            Err(NativeDailySinkError::Closure {
                field: "wb14_floor"
            })
        ));
    }
}
