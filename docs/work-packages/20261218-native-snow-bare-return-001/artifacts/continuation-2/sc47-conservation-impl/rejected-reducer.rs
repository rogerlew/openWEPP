//! Receipt-derived V1 native daily JSON publication.
use openwepp_hillslope_orchestrator::{
    DirectNativeGrossEdgeSnapshot, DirectNativeTransportEdgeSnapshot,
    DirectSuppliedNativeDailyResult, NativeGroundCapacityState, NativeGroundLiquidCaloricModel,
    NativeGroundLiquidTransfer, NativeGroundSoilPhase, NativeGroundState,
};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyClockIdentityV4 {
    pub tile: u64,
    pub provider: u64,
    pub ordinal: u64,
    pub exact_start_seconds: u64,
    pub exact_end_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyBalanceV4 {
    pub residual_j_m2: f64,
    pub scale_j_m2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerEnergyBalancesV4 {
    pub snow: Option<EnergyBalanceV4>,
    pub litter: Option<EnergyBalanceV4>,
    pub joint_surface: Option<EnergyBalanceV4>,
    pub soil: [EnergyBalanceV4; 10],
    pub system: EnergyBalanceV4,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockEnergyBalancesV4 {
    pub identity: EnergyClockIdentityV4,
    pub balances: OwnerEnergyBalancesV4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyOwnershipTransferKindV4 {
    MergeSurface,
    RetireJoint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyOwnershipTransferV4 {
    pub identity: EnergyClockIdentityV4,
    pub kind: EnergyOwnershipTransferKindV4,
    pub elapsed_s: f64,
    pub balance: EnergyBalanceV4,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyAccountingV4 {
    pub scope: EnergyAccountingScopeV4,
    pub clocks: Vec<ClockEnergyBalancesV4>,
    pub ownership_transfers: Vec<EnergyOwnershipTransferV4>,
    pub daily: OwnerEnergyBalancesV4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnergyAccountingScopeV4 {
    #[serde(rename = "snow_litter_soil_owner_epochs")]
    SnowLitterSoilOwnerEpochs,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialResidualsV4 {
    pub mass_kg_m2: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub mass_scale_kg_m2: f64,
    pub liquid_scale_kg_m2: f64,
    pub ice_scale_kg_m2: f64,
}

/// Rebuild the SC47 owner-epoch assertions from retained V4 raw records.
/// Serialized accounting and residual objects are intentionally not consulted.
pub fn reduce_native_daily_energy_v4(
    document: &serde_json::Value,
) -> Result<EnergyAccountingV4, NativeDailySinkError> {
    let clocks = document
        .pointer("/cold_snow/clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.clocks" })?;
    if clocks.len() != 48 {
        return bad("native_daily_v4.clocks");
    }
    let mut reduced = Vec::with_capacity(48);
    let mut transfers = Vec::new();
    for clock in clocks {
        let common = clock.get("common_node");
        let body = common.or_else(|| clock.get("cold")).or_else(|| clock.get("phase"))
            .ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.clock" })?;
        let identity = energy_identity(body.get("identity"))?;
        let balances = if let Some(node) = common {
            let balance = reduce_common_energy_v4(node)?;
            let prefix = number_at(node, "/prefix_elapsed_s")?;
            let elapsed = prefix + number_at(node, "/common_elapsed_s")?;
            let merge = common_transfer_balance(node, true)?;
            let retire = common_transfer_balance(node, false)?;
            transfers.push(EnergyOwnershipTransferV4 {
                identity: identity.clone(), kind: EnergyOwnershipTransferKindV4::MergeSurface,
                elapsed_s: prefix, balance: merge,
            });
            transfers.push(EnergyOwnershipTransferV4 {
                identity: identity.clone(), kind: EnergyOwnershipTransferKindV4::RetireJoint,
                elapsed_s: elapsed, balance: retire,
            });
            balance
        } else {
            reduce_separate_energy_v4(body)?
        };
        reduced.push(ClockEnergyBalancesV4 { identity, balances });
    }
    // Daily assertion is intentionally rebuilt from raw clock leaves; a
    // later clock cannot cancel a failed leaf because every leaf above is
    // checked before it is retained.
    let daily = fold_owner_energy_v4(&reduced)?;
    Ok(EnergyAccountingV4 {
        scope: EnergyAccountingScopeV4::SnowLitterSoilOwnerEpochs,
        clocks: reduced,
        ownership_transfers: transfers,
        daily,
    })
}

fn energy_identity(value: Option<&serde_json::Value>) -> Result<EnergyClockIdentityV4, NativeDailySinkError> {
    let value = value.and_then(serde_json::Value::as_object)
        .ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.identity" })?;
    Ok(EnergyClockIdentityV4 {
        tile: integer(value, "tile")?, provider: integer(value, "provider")?,
        ordinal: integer(value, "ordinal")?, exact_start_seconds: integer(value, "exact_start_seconds")?,
        exact_end_seconds: integer(value, "exact_end_seconds")?,
    })
}

fn integer(value: &serde_json::Map<String, serde_json::Value>, key: &'static str) -> Result<u64, NativeDailySinkError> {
    value.get(key).and_then(serde_json::Value::as_u64)
        .ok_or(NativeDailySinkError::Invalid { field: key })
}

fn number_at(value: &serde_json::Value, pointer: &'static str) -> Result<f64, NativeDailySinkError> {
    value.pointer(pointer).and_then(serde_json::Value::as_f64).filter(|v| v.is_finite())
        .ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.energy_operand" })
}

fn energy_balance(start: f64, end: f64, terms: &[f64]) -> Result<EnergyBalanceV4, NativeDailySinkError> {
    if !start.is_finite() || !end.is_finite() || terms.iter().any(|term| !term.is_finite()) {
        return bad("native_daily_v4.energy_operand");
    }
    let residual = end - start + terms.iter().sum::<f64>();
    let scale = start.abs() + end.abs() + terms.iter().map(|term| term.abs()).sum::<f64>();
    if !residual.is_finite() || !scale.is_finite() || residual.abs() > 1e-6 + 1e-8 * scale { return bad("native_daily_v4.energy_leaf"); }
    Ok(EnergyBalanceV4 { residual_j_m2: residual, scale_j_m2: scale })
}

fn reduce_separate_energy_v4(body: &serde_json::Value) -> Result<OwnerEnergyBalancesV4, NativeDailySinkError> {
    let ground = body.get("ground").ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.ground" })?;
    let litter = ground_litter_balance(ground)?;
    let soil = ground_soil_balances(ground)?;
    let snow = None;
    let system = combine_balances(std::iter::once(&litter).chain(soil.iter()))?;
    Ok(OwnerEnergyBalancesV4 { snow, litter: Some(litter), joint_surface: None, soil, system })
}

fn reduce_common_energy_v4(node: &serde_json::Value) -> Result<OwnerEnergyBalancesV4, NativeDailySinkError> {
    let i = node.get("integrals").ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.integrals" })?;
    let joint = energy_balance(number_at(node, "/event/enthalpy_j_m2")?, number_at(node, "/post/enthalpy_j_m2")?, &[-number(i,"snow_sw_j_m2")?, -number(i,"snow_lw_j_m2")?, -number(i,"litter_sw_j_m2")?, -number(i,"litter_lw_j_m2")?, -number(i,"sensible_j_m2")?, number(i,"soil_top_debit_j_m2")?, -number(i,"ice_vapor_in_j_m2")?, number(i,"ice_vapor_out_j_m2")?, -number(i,"liquid_vapor_in_j_m2")?, number(i,"liquid_vapor_out_j_m2")?, -number(i,"litter_ice_vapor_in_j_m2")?, number(i,"litter_ice_vapor_out_j_m2")?])?;
    let soil = ground_soil_balances(node.get("common_ground").ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.common_ground" })?)?;
    let system = combine_balances(std::iter::once(&joint).chain(soil.iter()))?;
    Ok(OwnerEnergyBalancesV4 { snow: None, litter: None, joint_surface: Some(joint), soil, system })
}

fn common_transfer_balance(node: &serde_json::Value, merge: bool) -> Result<EnergyBalanceV4, NativeDailySinkError> {
    if merge {
        let hs = number_at(node,"/contact_snow/enthalpy_j_m2")? + number_at(node,"/contact_projection/litter_to_snow_heat_j_m2")? - number_at(node,"/contact_projection/meltwater_enthalpy_to_litter_j_m2")?;
        let hl = number_at(node,"/prefix_ground/post_state/litter/enthalpy_j_m2")? - number_at(node,"/contact_projection/litter_to_snow_heat_j_m2")? + number_at(node,"/contact_projection/meltwater_enthalpy_to_litter_j_m2")?;
        let joint = number_at(node,"/event/enthalpy_j_m2")?;
        energy_balance(hs + hl, joint, &[])
    } else { energy_balance(number_at(node,"/post/enthalpy_j_m2")?, number_at(node,"/common_ground/post_state/litter/enthalpy_j_m2")?, &[]) }
}

fn ground_litter_balance(ground: &serde_json::Value) -> Result<EnergyBalanceV4, NativeDailySinkError> {
    let ledger = ground.get("ledger").ok_or(NativeDailySinkError::Invalid { field: "native_daily_v4.ledger" })?;
    energy_balance(number_at(ground,"/pre_state/litter/enthalpy_j_m2")?, number_at(ground,"/post_state/litter/enthalpy_j_m2")?, &[-number(ledger,"q_sw_j_m2")?, -number(ledger,"q_lw_j_m2")?, number(ledger,"sensible_j_m2")?, number(ground,"snow_contact_out_j_m2")?, number(ground,"top_litter_debit_j_m2")?, -number(ledger,"liquid_energy_in_j_m2")?, number(ledger,"liquid_energy_out_j_m2")?, -number(ledger,"ice_energy_in_j_m2")?, number(ledger,"ice_energy_out_j_m2")?, -number(ledger,"rain_energy_in_j_m2")?, number(ledger,"drain_energy_out_j_m2")?])
}

fn ground_soil_balances(ground: &serde_json::Value) -> Result<[EnergyBalanceV4; 10], NativeDailySinkError> {
    let pre=ground.pointer("/pre_state/soil").and_then(serde_json::Value::as_array).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v4.soil"})?; let post=ground.pointer("/post_state/soil").and_then(serde_json::Value::as_array).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v4.soil"})?; let owners=ground.get("internal_owner_debits_j_m2").and_then(serde_json::Value::as_array).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v4.soil"})?; let receivers=ground.get("internal_receiver_credits_j_m2").and_then(serde_json::Value::as_array).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v4.soil"})?;
    if pre.len()!=10||post.len()!=10||owners.len()!=9||receivers.len()!=9{return bad("native_daily_v4.soil")}; std::array::try_from_fn(|index| energy_balance(number(&pre[index],"enthalpy_j_m2")?,number(&post[index],"enthalpy_j_m2")?,&[if index==0{number(ground,"top_soil_credit_j_m2")?}else{number_value(&receivers[index-1])?},if index==9{0.}else{number_value(&owners[index])?}]))
}
fn number(value:&serde_json::Value,key:&'static str)->Result<f64,NativeDailySinkError>{value.get(key).and_then(serde_json::Value::as_f64).filter(|v|v.is_finite()).ok_or(NativeDailySinkError::Invalid{field:key})}
fn number_value(value:&serde_json::Value)->Result<f64,NativeDailySinkError>{value.as_f64().filter(|v|v.is_finite()).ok_or(NativeDailySinkError::Invalid{field:"native_daily_v4.energy_operand"})}
fn combine_balances<'a>(balances:impl Iterator<Item=&'a EnergyBalanceV4>)->Result<EnergyBalanceV4,NativeDailySinkError>{let(mut r,mut s)=(0.,0.);for b in balances{r+=b.residual_j_m2;s+=b.scale_j_m2;}if !r.is_finite()||!s.is_finite(){return bad("native_daily_v4.energy_leaf")}Ok(EnergyBalanceV4{residual_j_m2:r,scale_j_m2:s})}
fn fold_owner_energy_v4(clocks:&[ClockEnergyBalancesV4])->Result<OwnerEnergyBalancesV4,NativeDailySinkError>{let soil=std::array::try_from_fn(|i|combine_balances(clocks.iter().map(|c|&c.balances.soil[i])))?;let litter=Some(combine_balances(clocks.iter().filter_map(|c|c.balances.litter.as_ref()))?);let joint_surface=if clocks.iter().any(|c|c.balances.joint_surface.is_some()){Some(combine_balances(clocks.iter().filter_map(|c|c.balances.joint_surface.as_ref()))?)}else{None};let system=combine_balances(clocks.iter().map(|c|&c.balances.system))?;Ok(OwnerEnergyBalancesV4{snow:None,litter,joint_surface,soil,system})}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
// `sink_id` is the versioned public JSON field name.
