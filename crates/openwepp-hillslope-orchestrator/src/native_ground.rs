//! Bounded snow-free native receiving-ground consumer (SC-NATIVEGROUND-001).
//!
//! This module deliberately has no compatibility or net-heat entry point.  A caller
//! provides the named atmospheric boundary and retains the persistent column state.

// Canonical equations retain their published one-letter symbols (H, W, I, T, k).
#![allow(clippy::many_single_char_names)]

use std::{collections::BTreeSet, fmt};

use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

const TF: f64 = 273.15;
const LF: f64 = 333_600.0;
const CI: f64 = 2106.0;
const CW: f64 = 4218.0;
const CPV: f64 = 1846.0;
const SIGMA: f64 = 5.670_374_419e-8;

/// Numerical admission profile; changing it may only tighten the native V1 limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeGroundNumericalProfile {
    pub mass_abs: f64,
    pub energy_abs: f64,
    pub relative: f64,
    pub proposal_cap_s: f64,
}
impl NativeGroundNumericalProfile {
    #[must_use]
    pub const fn practical() -> Self {
        Self {
            mass_abs: 1e-3,
            energy_abs: 1.0,
            relative: 1e-2,
            proposal_cap_s: 900.0,
        }
    }
    pub fn validate_tightening(self) -> Result<(), NativeGroundError> {
        let p = Self::practical();
        if !valid(self.mass_abs)
            || !valid(self.energy_abs)
            || !valid(self.relative)
            || !valid(self.proposal_cap_s)
            || self.mass_abs <= 0.0
            || self.energy_abs <= 0.0
            || self.relative <= 0.0
            || self.proposal_cap_s <= 0.0
            || self.mass_abs > p.mass_abs
            || self.energy_abs > p.energy_abs
            || self.relative > p.relative
            || self.proposal_cap_s > p.proposal_cap_s
        {
            Err(NativeGroundError::Invalid(
                "numerical profile may only tighten V1",
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeGroundError {
    Invalid(&'static str),
    Unsupported(&'static str),
    Conservation(&'static str),
    Numerical(&'static str),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NativeGroundEventKey {
    LitterFreezeTransition,
    LitterMeltTransition,
    LitterCapacity,
    SoilFreezeTransition { layer: usize },
    SoilIceOnset { layer: usize },
}
#[derive(Debug, Clone)]
enum TrialOutcome {
    Complete(NativeGroundState, Box<NativeGroundReceipt>),
    WithdrawalSupportLimited(Phase),
    ThermalSupportLimited(ThermalOwner, ThermalBoundary),
    BoundaryLimited(NativeGroundEventKey),
    GuardFailure(NativeGroundError),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThermalOwner {
    Litter,
    Soil(usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThermalBoundary {
    Lower,
    Upper,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Liquid,
    Ice,
}
#[derive(Debug)]
enum TrialFailure {
    Guard(NativeGroundError),
    WithdrawalSupportLimited(Phase),
    ThermalSupportLimited(ThermalOwner, ThermalBoundary),
    CapacityLimited,
}
impl From<NativeGroundError> for TrialFailure {
    fn from(error: NativeGroundError) -> Self {
        Self::Guard(error)
    }
}
enum Localized {
    Complete(f64, Box<FineTrial>),
    WithdrawalSupportLimited,
    ThermalSupportLimited,
}
struct FineTrial {
    half: NativeGroundState,
    end: NativeGroundState,
    first: NativeGroundReceipt,
    second: NativeGroundReceipt,
    events: Vec<NativeGroundEventKey>,
}
enum FineOutcome {
    Complete(Box<FineTrial>),
    WithdrawalSupportLimited(Phase),
    ThermalSupportLimited(ThermalOwner, ThermalBoundary),
    BoundaryLimited {
        key: NativeGroundEventKey,
        valid_prefix_s: f64,
    },
}
impl NativeGroundError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "NG-E-001",
            Self::Conservation(_) => "NG-E-002",
            Self::Unsupported(_) => "NG-E-003",
            Self::Numerical(_) => "NG-E-004",
        }
    }
}
impl fmt::Display for NativeGroundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(x)
            | Self::Unsupported(x)
            | Self::Conservation(x)
            | Self::Numerical(x) => write!(f, "{} {x}", self.code()),
        }
    }
}
impl std::error::Error for NativeGroundError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeGroundIdentity {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRunRequest {
    pub interval: NativeGroundInterval,
    /// Absolute support start, in seconds on the caller's interval clock.
    pub start_time_s: f64,
    pub duration_s: f64,
    pub forcing: NativeGroundForcing,
    pub boundary: NativeGroundBoundary,
    pub trace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRunReport {
    pub receipt: NativeGroundReceipt,
    pub poststate: NativeGroundState,
    pub trace: Vec<NativeGroundStepTrace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeGroundLiquidCaloricModel {
    V1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NativeGroundLiquidTransfer {
    ExternalIngress {
        donor_lineage: String,
        receiver_layer: usize,
        mass: AreaMass,
        enthalpy: AreaEnergy,
        donor_temperature: TemperatureKelvin,
        caloric_model: NativeGroundLiquidCaloricModel,
    },
    Internal {
        donor_layer: usize,
        receiver_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        mass: AreaMass,
    },
    ExternalEgress {
        donor_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        mass: AreaMass,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialEvent {
    pub event_id: u64,
    pub provider_id: String,
    pub area_id: String,
    pub time_s: f64,
    pub transfers: Vec<NativeGroundLiquidTransfer>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialTransferReceipt {
    pub transfer: NativeGroundLiquidTransfer,
    pub donor_layer: Option<usize>,
    pub receiver_layer: Option<usize>,
    pub donor_lineage: String,
    pub receiver_lineage: String,
    pub mass: AreaMass,
    pub enthalpy: AreaEnergy,
    pub donor_temperature: TemperatureKelvin,
    /// Debits and credits are positive packet magnitudes; their transfer
    /// direction is carried by the donor/receiver endpoints.
    pub donor_debit_mass: Option<AreaMass>,
    pub donor_debit_enthalpy: Option<AreaEnergy>,
    pub receiver_credit_mass: Option<AreaMass>,
    pub receiver_credit_enthalpy: Option<AreaEnergy>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialLayerReport {
    pub layer: usize,
    pub pre: NativeGroundSoilLayer,
    pub post: NativeGroundSoilLayer,
    pub pre_phase: NativeGroundSoilPhase,
    pub post_phase: NativeGroundSoilPhase,
    pub raw_liquid: AreaMass,
    pub event_melt: AreaMass,
    pub event_freeze: AreaMass,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialClosure {
    pub liquid_mass_residual: f64,
    pub ice_mass_residual: f64,
    pub total_mass_residual: f64,
    pub energy_residual: f64,
    pub liquid_mass_tolerance: f64,
    pub ice_mass_tolerance: f64,
    pub total_mass_tolerance: f64,
    pub energy_tolerance: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialEventReport {
    pub event: NativeGroundMaterialEvent,
    pub prestate: NativeGroundState,
    pub poststate: NativeGroundState,
    pub transfers: Vec<NativeGroundMaterialTransferReceipt>,
    pub layers: Vec<NativeGroundMaterialLayerReport>,
    /// One closure for each layer, then each internal debit/credit pair, then
    /// the final whole-column reconstruction.
    pub closures: Vec<NativeGroundMaterialClosure>,
}

#[derive(Debug, Clone, PartialEq)]
/// Persistent transactional owner for the SC-NATIVEGROUND-001 column.
///
/// It lives beside the kernel advance routine so eventual direct-frame
/// integration can retain an atomic day commit without a runner dependency.
pub struct NativeGroundConsumer {
    parameters: NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
    state: NativeGroundState,
    binding: Option<NativeGroundBinding>,
    last: Option<NativeGroundIdentity>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: BTreeSet<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NativeGroundBinding {
    provider_id: String,
    area_id: String,
}

#[allow(clippy::float_cmp)] // The next request must reproduce the committed binary endpoint exactly.
fn strictly_contiguous(start_time_s: f64, prior_end_time_s: f64) -> bool {
    start_time_s == prior_end_time_s
}

impl NativeGroundConsumer {
    /// Constructs a consumer only from a fully valid persistent native column.
    pub fn new(
        parameters: NativeGroundParameters,
        state: NativeGroundState,
    ) -> Result<Self, NativeGroundError> {
        Self::new_with_profile(parameters, state, NativeGroundNumericalProfile::practical())
    }

    /// Constructs a consumer using a profile that can only tighten V1 admission.
    pub fn new_with_profile(
        parameters: NativeGroundParameters,
        state: NativeGroundState,
        profile: NativeGroundNumericalProfile,
    ) -> Result<Self, NativeGroundError> {
        state.validate(&parameters)?;
        profile.validate_tightening()?;
        Ok(Self {
            parameters,
            profile,
            state,
            binding: None,
            last: None,
            last_end_time_s: None,
            consumed_interval_ids: BTreeSet::new(),
        })
    }

    #[must_use]
    pub fn state(&self) -> &NativeGroundState {
        &self.state
    }

    #[must_use]
    pub fn last_identity(&self) -> Option<&NativeGroundIdentity> {
        self.last.as_ref()
    }

    pub fn consume(
        &mut self,
        request: &NativeGroundRunRequest,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let mut reports = self.consume_batch(std::slice::from_ref(request))?;
        reports
            .pop()
            .ok_or(NativeGroundError::Invalid("empty native-ground batch"))
    }

    #[allow(clippy::too_many_lines)] // The atomic reconstruction retains every contract operand together.
    pub fn consume_material_event(
        &mut self,
        event: &NativeGroundMaterialEvent,
    ) -> Result<NativeGroundMaterialEventReport, NativeGroundError> {
        if self.last_end_time_s != Some(event.time_s)
            || event.transfers.is_empty()
            || !event.time_s.is_finite()
            || event.provider_id.is_empty()
            || event.area_id.is_empty()
            || self.consumed_interval_ids.contains(&event.event_id)
            || self
                .binding
                .as_ref()
                .is_none_or(|b| b.provider_id != event.provider_id || b.area_id != event.area_id)
        {
            return Err(NativeGroundError::Invalid("material event lineage"));
        }
        let pre = self.state.clone();
        let n = pre.soil.len();
        let mut dm = vec![0.0; n];
        let mut dh = vec![0.0; n];
        let mut outgoing = vec![0.0; n];
        let mut receipts = Vec::with_capacity(event.transfers.len());
        for transfer in &event.transfers {
            let (donor, receiver, donor_lineage, receiver_lineage, m, h, t) = match transfer {
                NativeGroundLiquidTransfer::ExternalIngress {
                    donor_lineage,
                    receiver_layer,
                    mass,
                    enthalpy,
                    donor_temperature,
                    caloric_model,
                } => {
                    if donor_lineage.is_empty()
                        || *receiver_layer >= n
                        || *caloric_model != NativeGroundLiquidCaloricModel::V1
                        || !(250.0..=320.0).contains(&donor_temperature.as_kelvin())
                    {
                        return Err(NativeGroundError::Invalid("material ingress"));
                    }
                    let expected =
                        mass.as_kg_m2() * (LF + CW * (donor_temperature.as_kelvin() - TF));
                    if (enthalpy.as_j_m2() - expected).abs()
                        > 1e-6 + 1e-8 * (enthalpy.as_j_m2().abs() + expected.abs())
                    {
                        return Err(NativeGroundError::Invalid("material packet enthalpy"));
                    }
                    (
                        None,
                        Some(*receiver_layer),
                        donor_lineage.clone(),
                        format!("soil-layer:{receiver_layer}"),
                        *mass,
                        *enthalpy,
                        *donor_temperature,
                    )
                }
                NativeGroundLiquidTransfer::Internal {
                    donor_layer,
                    receiver_layer,
                    donor_lineage,
                    receiver_lineage,
                    mass,
                } => {
                    if donor_lineage.is_empty()
                        || receiver_lineage.is_empty()
                        || donor_layer == receiver_layer
                        || *donor_layer >= n
                        || *receiver_layer >= n
                    {
                        return Err(NativeGroundError::Invalid("material internal lineage"));
                    }
                    let t = pre.soil[*donor_layer].temperature;
                    let h = energy(mass.as_kg_m2() * (LF + CW * (t.as_kelvin() - TF)))?;
                    (
                        Some(*donor_layer),
                        Some(*receiver_layer),
                        donor_lineage.clone(),
                        receiver_lineage.clone(),
                        *mass,
                        h,
                        t,
                    )
                }
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer,
                    donor_lineage,
                    receiver_lineage,
                    mass,
                } => {
                    if donor_lineage.is_empty() || receiver_lineage.is_empty() || *donor_layer >= n
                    {
                        return Err(NativeGroundError::Invalid("material egress lineage"));
                    }
                    let t = pre.soil[*donor_layer].temperature;
                    let h = energy(mass.as_kg_m2() * (LF + CW * (t.as_kelvin() - TF)))?;
                    (
                        Some(*donor_layer),
                        None,
                        donor_lineage.clone(),
                        receiver_lineage.clone(),
                        *mass,
                        h,
                        t,
                    )
                }
            };
            if !valid(m.as_kg_m2()) || m.as_kg_m2() <= 0.0 {
                return Err(NativeGroundError::Invalid("material mass"));
            }
            if let Some(i) = donor {
                outgoing[i] += m.as_kg_m2();
                dm[i] -= m.as_kg_m2();
                dh[i] -= h.as_j_m2();
            }
            if let Some(i) = receiver {
                dm[i] += m.as_kg_m2();
                dh[i] += h.as_j_m2();
            }
            receipts.push(NativeGroundMaterialTransferReceipt {
                transfer: transfer.clone(),
                donor_layer: donor,
                receiver_layer: receiver,
                donor_lineage,
                receiver_lineage,
                mass: m,
                enthalpy: h,
                donor_temperature: t,
                donor_debit_mass: donor.map(|_| m),
                donor_debit_enthalpy: donor.map(|_| h),
                receiver_credit_mass: receiver.map(|_| m),
                receiver_credit_enthalpy: receiver.map(|_| h),
            });
        }
        let mut post = pre.clone();
        #[allow(clippy::needless_range_loop)] // Layer index is a contract-visible receipt identity.
        #[allow(clippy::needless_range_loop)] // Index identifies the state/receipt layer.
        for i in 0..n {
            let total = pre.soil[i].total_water.as_kg_m2() + dm[i];
            if outgoing[i]
                > soil_phase(
                    pre.soil[i].temperature.as_kelvin(),
                    pre.soil[i].total_water.as_kg_m2(),
                    &self.parameters,
                    i,
                )?
                .0
            {
                return Err(NativeGroundError::Invalid("material donor overdraw"));
            }
            let h = pre.soil[i].enthalpy.as_j_m2() + dh[i];
            let (t, _, _) = soil_inverse(h, total, &self.parameters, i)?;
            let pore_capacity =
                1000.0 * self.parameters.soil_depth_m[i] * self.parameters.soil_porosity[i];
            if total > pore_capacity {
                return Err(NativeGroundError::Invalid("material pore capacity"));
            }
            post.soil[i] = NativeGroundSoilLayer {
                total_water: mass(total)?,
                enthalpy: energy(h)?,
                temperature: soil_temp(t)?,
            };
        }
        post.validate(&self.parameters)?;
        let mut layers = Vec::with_capacity(n);
        let mut closures = Vec::with_capacity(n + receipts.len() + 1);
        #[allow(clippy::needless_range_loop)] // Index is retained as the report's layer identity.
        for i in 0..n {
            let (pre_w, pre_i, _) = soil_phase(
                pre.soil[i].temperature.as_kelvin(),
                pre.soil[i].total_water.as_kg_m2(),
                &self.parameters,
                i,
            )?;
            let (post_w, post_i, _) = soil_phase(
                post.soil[i].temperature.as_kelvin(),
                post.soil[i].total_water.as_kg_m2(),
                &self.parameters,
                i,
            )?;
            let raw_w = pre_w + dm[i];
            let melt = (post_w - raw_w).max(0.0);
            let freeze = (raw_w - post_w).max(0.0);
            let incoming: Vec<&NativeGroundMaterialTransferReceipt> = receipts
                .iter()
                .filter(|r| r.receiver_layer == Some(i))
                .collect();
            let outgoing_receipts: Vec<&NativeGroundMaterialTransferReceipt> = receipts
                .iter()
                .filter(|r| r.donor_layer == Some(i))
                .collect();
            let in_mass: f64 = incoming.iter().map(|r| r.mass.as_kg_m2()).sum();
            let out_mass: f64 = outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()).sum();
            let in_energy: f64 = incoming.iter().map(|r| r.enthalpy.as_j_m2()).sum();
            let out_energy: f64 = outgoing_receipts.iter().map(|r| r.enthalpy.as_j_m2()).sum();
            let mut liquid_operands = vec![pre_w, post_w, melt, freeze];
            liquid_operands.extend(incoming.iter().map(|r| r.mass.as_kg_m2()));
            liquid_operands.extend(outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()));
            let mut total_operands = vec![
                pre.soil[i].total_water.as_kg_m2(),
                post.soil[i].total_water.as_kg_m2(),
            ];
            total_operands.extend(incoming.iter().map(|r| r.mass.as_kg_m2()));
            total_operands.extend(outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()));
            let mut energy_operands = vec![
                pre.soil[i].enthalpy.as_j_m2(),
                post.soil[i].enthalpy.as_j_m2(),
            ];
            energy_operands.extend(incoming.iter().map(|r| r.enthalpy.as_j_m2()));
            energy_operands.extend(outgoing_receipts.iter().map(|r| r.enthalpy.as_j_m2()));
            let layer_closure = material_closure(
                post_w - pre_w - in_mass + out_mass - melt + freeze,
                post_i - pre_i - freeze + melt,
                post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2() - in_mass
                    + out_mass,
                post.soil[i].enthalpy.as_j_m2() - pre.soil[i].enthalpy.as_j_m2() - in_energy
                    + out_energy,
                &liquid_operands,
                &[pre_i, post_i, melt, freeze],
                &total_operands,
                &energy_operands,
            );
            material_require_closure(&layer_closure)?;
            closures.push(layer_closure);
            layers.push(NativeGroundMaterialLayerReport {
                layer: i,
                pre: pre.soil[i].clone(),
                post: post.soil[i].clone(),
                pre_phase: NativeGroundSoilPhase {
                    liquid: mass(pre_w)?,
                    ice: mass(pre_i)?,
                },
                post_phase: NativeGroundSoilPhase {
                    liquid: mass(post_w)?,
                    ice: mass(post_i)?,
                },
                raw_liquid: mass(raw_w)?,
                event_melt: mass(melt)?,
                event_freeze: mass(freeze)?,
            });
        }
        for receipt in &receipts {
            if receipt.donor_layer.is_some() && receipt.receiver_layer.is_some() {
                let (Some(debit_mass), Some(debit_energy), Some(credit_mass), Some(credit_energy)) = (
                    receipt.donor_debit_mass,
                    receipt.donor_debit_enthalpy,
                    receipt.receiver_credit_mass,
                    receipt.receiver_credit_enthalpy,
                ) else {
                    return Err(NativeGroundError::Conservation(
                        "internal material receipt endpoints",
                    ));
                };
                let pair = material_closure(
                    credit_mass.as_kg_m2() - debit_mass.as_kg_m2(),
                    0.0,
                    credit_mass.as_kg_m2() - debit_mass.as_kg_m2(),
                    credit_energy.as_j_m2() - debit_energy.as_j_m2(),
                    &[debit_mass.as_kg_m2(), credit_mass.as_kg_m2()],
                    &[],
                    &[debit_mass.as_kg_m2(), credit_mass.as_kg_m2()],
                    &[debit_energy.as_j_m2(), credit_energy.as_j_m2()],
                );
                material_require_closure(&pair)?;
                closures.push(pair);
            }
        }
        let debit_mass: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.donor_debit_mass.map(AreaMass::as_kg_m2))
            .collect();
        let credit_mass: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.receiver_credit_mass.map(AreaMass::as_kg_m2))
            .collect();
        let debit_energy: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.donor_debit_enthalpy.map(AreaEnergy::as_j_m2))
            .collect();
        let credit_energy: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.receiver_credit_enthalpy.map(AreaEnergy::as_j_m2))
            .collect();
        let pre_w: f64 = layers.iter().map(|x| x.pre_phase.liquid.as_kg_m2()).sum();
        let post_w: f64 = layers.iter().map(|x| x.post_phase.liquid.as_kg_m2()).sum();
        let pre_i: f64 = layers.iter().map(|x| x.pre_phase.ice.as_kg_m2()).sum();
        let post_i: f64 = layers.iter().map(|x| x.post_phase.ice.as_kg_m2()).sum();
        let melt: f64 = layers.iter().map(|x| x.event_melt.as_kg_m2()).sum();
        let freeze: f64 = layers.iter().map(|x| x.event_freeze.as_kg_m2()).sum();
        let mut liquid_operands = vec![pre_w, post_w, melt, freeze];
        liquid_operands.extend(debit_mass.iter().copied());
        liquid_operands.extend(credit_mass.iter().copied());
        let mut total_operands: Vec<f64> =
            pre.soil.iter().map(|x| x.total_water.as_kg_m2()).collect();
        total_operands.extend(post.soil.iter().map(|x| x.total_water.as_kg_m2()));
        total_operands.extend(debit_mass.iter().copied());
        total_operands.extend(credit_mass.iter().copied());
        let mut energy_operands: Vec<f64> = pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).collect();
        energy_operands.extend(post.soil.iter().map(|x| x.enthalpy.as_j_m2()));
        energy_operands.extend(debit_energy.iter().copied());
        energy_operands.extend(credit_energy.iter().copied());
        let whole = material_closure(
            post_w - pre_w - credit_mass.iter().sum::<f64>() + debit_mass.iter().sum::<f64>()
                - melt
                + freeze,
            post_i - pre_i - freeze + melt,
            post.soil
                .iter()
                .map(|x| x.total_water.as_kg_m2())
                .sum::<f64>()
                - pre
                    .soil
                    .iter()
                    .map(|x| x.total_water.as_kg_m2())
                    .sum::<f64>()
                - credit_mass.iter().sum::<f64>()
                + debit_mass.iter().sum::<f64>(),
            post.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>()
                - pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>()
                - credit_energy.iter().sum::<f64>()
                + debit_energy.iter().sum::<f64>(),
            &liquid_operands,
            &[pre_i, post_i, melt, freeze],
            &total_operands,
            &energy_operands,
        );
        material_require_closure(&whole)?;
        closures.push(whole);
        self.state = post.clone();
        self.consumed_interval_ids.insert(event.event_id);
        Ok(NativeGroundMaterialEventReport {
            event: event.clone(),
            prestate: pre,
            poststate: post,
            transfers: receipts,
            layers,
            closures,
        })
    }

    /// Atomically consumes a contiguous interval batch.
    ///
    /// On failure the persistent column, provider/area binding, replay history,
    /// time cursor, and returned reports are all discarded.  Replay tracking is a
    /// `BTreeSet`, so admission is logarithmic in retained interval count and does
    /// not clone historical records per interval.
    pub fn consume_batch(
        &mut self,
        requests: &[NativeGroundRunRequest],
    ) -> Result<Vec<NativeGroundRunReport>, NativeGroundError> {
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        let original_state = self.state.clone();
        let original_binding = self.binding.clone();
        let original_last = self.last.clone();
        let original_end = self.last_end_time_s;
        let mut inserted_ids = Vec::with_capacity(requests.len());
        let mut reports = Vec::with_capacity(requests.len());
        for request in requests {
            match self.consume_staged(request, &mut inserted_ids) {
                Ok(report) => reports.push(report),
                Err(error) => {
                    self.state = original_state;
                    self.binding = original_binding;
                    self.last = original_last;
                    self.last_end_time_s = original_end;
                    for id in inserted_ids {
                        self.consumed_interval_ids.remove(&id);
                    }
                    return Err(error);
                }
            }
        }
        Ok(reports)
    }

    fn consume_staged(
        &mut self,
        request: &NativeGroundRunRequest,
        inserted_ids: &mut Vec<u64>,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let id = NativeGroundIdentity {
            interval_id: request.interval.interval_id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        if !request.start_time_s.is_finite() || request.start_time_s < 0.0 {
            return Err(NativeGroundError::Invalid("interval start time"));
        }
        if self
            .last_end_time_s
            .is_some_and(|end| !strictly_contiguous(request.start_time_s, end))
        {
            return Err(NativeGroundError::Invalid("noncontiguous interval support"));
        }
        if self.consumed_interval_ids.contains(&id.interval_id) {
            return Err(NativeGroundError::Invalid("replayed interval lineage"));
        }
        let requested_binding = NativeGroundBinding {
            provider_id: id.provider_id.clone(),
            area_id: id.area_id.clone(),
        };
        if self
            .binding
            .as_ref()
            .is_some_and(|binding| binding != &requested_binding)
        {
            return Err(NativeGroundError::Invalid(
                "immutable provider/area binding",
            ));
        }
        if request.boundary.provider_id != id.provider_id || request.boundary.area_id != id.area_id
        {
            return Err(NativeGroundError::Invalid("boundary interval lineage"));
        }
        let mut trace = Vec::new();
        let receipt = advance_native_ground_with_profile(
            &mut self.state,
            &self.parameters,
            &request.boundary,
            &request.forcing,
            &request.interval,
            request.duration_s,
            self.profile,
            if request.trace {
                Some(&mut trace)
            } else {
                None
            },
        )?;
        let end_time_s = request.start_time_s + request.duration_s;
        if !end_time_s.is_finite() {
            return Err(NativeGroundError::Invalid("interval end time"));
        }
        self.binding = Some(requested_binding);
        self.last_end_time_s = Some(end_time_s);
        self.consumed_interval_ids.insert(id.interval_id);
        inserted_ids.push(id.interval_id);
        self.last = Some(id);
        Ok(NativeGroundRunReport {
            receipt,
            poststate: self.state.clone(),
            trace,
        })
    }
}

#[allow(clippy::too_many_arguments)] // One closure report has four independent conservation families.
fn material_closure(
    liquid_mass_residual: f64,
    ice_mass_residual: f64,
    total_mass_residual: f64,
    energy_residual: f64,
    liquid_operands: &[f64],
    ice_operands: &[f64],
    total_operands: &[f64],
    energy_operands: &[f64],
) -> NativeGroundMaterialClosure {
    let tolerance = |absolute: f64, operands: &[f64]| {
        absolute + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    NativeGroundMaterialClosure {
        liquid_mass_residual,
        ice_mass_residual,
        total_mass_residual,
        energy_residual,
        liquid_mass_tolerance: tolerance(1e-9, liquid_operands),
        ice_mass_tolerance: tolerance(1e-9, ice_operands),
        total_mass_tolerance: tolerance(1e-9, total_operands),
        energy_tolerance: tolerance(1e-6, energy_operands),
    }
}

fn material_require_closure(
    closure: &NativeGroundMaterialClosure,
) -> Result<(), NativeGroundError> {
    let values = [
        closure.liquid_mass_residual,
        closure.ice_mass_residual,
        closure.total_mass_residual,
        closure.energy_residual,
        closure.liquid_mass_tolerance,
        closure.ice_mass_tolerance,
        closure.total_mass_tolerance,
        closure.energy_tolerance,
    ];
    if values.iter().any(|value| !value.is_finite())
        || closure.liquid_mass_residual.abs() > closure.liquid_mass_tolerance
        || closure.ice_mass_residual.abs() > closure.ice_mass_tolerance
        || closure.total_mass_residual.abs() > closure.total_mass_tolerance
        || closure.energy_residual.abs() > closure.energy_tolerance
    {
        return Err(NativeGroundError::Conservation("material event closure"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundLitter {
    pub liquid: AreaMass,
    pub ice: AreaMass,
    pub enthalpy: AreaEnergy,
    pub temperature: TemperatureKelvin,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSoilLayer {
    pub total_water: AreaMass,
    pub enthalpy: AreaEnergy,
    pub temperature: TemperatureKelvin,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundState {
    pub litter: NativeGroundLitter,
    pub soil: Vec<NativeGroundSoilLayer>,
}

/// Raw caloric seed inputs projected through the canonical litter and soil inversions.
///
/// This is intentionally a seed-only helper for callers and harnesses.  It does not
/// advance the column or provide a second constitutive implementation.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSeed {
    pub litter_enthalpy: AreaEnergy,
    pub litter_raw_liquid: AreaMass,
    pub litter_raw_ice: AreaMass,
    pub soil_total_water: Vec<AreaMass>,
    pub soil_enthalpy: Vec<AreaEnergy>,
}

/// Mass-and-temperature seed inputs for externally specified initial columns.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMassTemperatureSeed {
    pub litter_total_water: AreaMass,
    pub litter_temperature: TemperatureKelvin,
    /// Required only at exactly `Tf`; otherwise phase is selected by temperature.
    pub litter_liquid_fraction_at_freezing: Option<f64>,
    pub soil_total_water: Vec<AreaMass>,
    pub soil_temperature: Vec<TemperatureKelvin>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSoilPhase {
    pub liquid: AreaMass,
    pub ice: AreaMass,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundParameters {
    pub litter_depth_m: f64,
    pub litter_dry_density_kg_m3: f64,
    pub litter_specific_heat_j_kg_k: f64,
    pub soil_depth_m: Vec<f64>,
    pub soil_porosity: Vec<f64>,
    pub soil_solid_heat_capacity_j_m3_k: Vec<f64>,
    pub soil_suction_m: Vec<f64>,
    pub soil_b: Vec<f64>,
    pub soil_solid_k_w_m_k: Vec<f64>,
    pub soil_dry_k_w_m_k: Vec<f64>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundBoundary {
    pub provider_id: String,
    pub area_id: String,
    pub pai: f64,
    pub canopy_provider_id: Option<String>,
    pub pressure_pa: f64,
    pub wind_m_s: f64,
    pub reference_height_m: f64,
    pub displacement_m: f64,
    pub momentum_roughness_m: f64,
    pub ground_roughness_m: f64,
    pub vis_albedo: f64,
    pub nir_albedo: f64,
    pub emissivity: f64,
    pub neutral: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundForcing {
    pub boundary_temperature: TemperatureKelvin,
    pub specific_humidity_kg_kg: f64,
    pub sw_direct_vis_w_m2: f64,
    pub sw_diffuse_vis_w_m2: f64,
    pub sw_direct_nir_w_m2: f64,
    pub sw_diffuse_nir_w_m2: f64,
    pub lw_down_w_m2: f64,
    pub rain_kg_m2_s: f64,
    pub ground_snow_kg_m2: f64,
    pub terminal_packet: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeGroundInterval {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NativeGroundLedger {
    pub liquid_in: f64,
    pub liquid_out: f64,
    pub ice_in: f64,
    pub ice_out: f64,
    pub melt: f64,
    pub freeze: f64,
    pub vapor_energy_in: f64,
    pub vapor_energy_out: f64,
    pub liquid_energy_in: f64,
    pub liquid_energy_out: f64,
    pub ice_energy_in: f64,
    pub ice_energy_out: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundReceipt {
    pub q_sw: f64,
    pub q_lw: f64,
    pub sensible: f64,
    pub top_conduction: f64,
    pub internal_conduction: Vec<f64>,
    /// Positive owner debit and negative receiver credit are retained separately.
    pub top_litter_debit: f64,
    pub top_soil_credit: f64,
    pub internal_owner_debits: Vec<f64>,
    pub internal_receiver_credits: Vec<f64>,
    pub soil_melt: Vec<f64>,
    pub soil_freeze: Vec<f64>,
    pub ledger: NativeGroundLedger,
    pub accepted_steps: usize,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundStepTrace {
    pub dt_s: f64,
    pub event_keys: Vec<NativeGroundEventKey>,
    pub event_time_s: Option<f64>,
    pub pre: NativeGroundState,
    pub post: NativeGroundState,
    pub receipt: NativeGroundReceipt,
}

fn valid(x: f64) -> bool {
    x.is_finite()
}
fn at_thermal_lower(x: f64) -> bool {
    x.to_bits() == 250.0_f64.to_bits()
}
fn at_thermal_upper(x: f64) -> bool {
    x.to_bits() == 320.0_f64.to_bits()
}
fn mass(x: f64) -> Result<AreaMass, NativeGroundError> {
    AreaMass::try_new(x).map_err(|_| NativeGroundError::Invalid("native_ground mass"))
}
fn energy(x: f64) -> Result<AreaEnergy, NativeGroundError> {
    AreaEnergy::try_new(x).map_err(|_| NativeGroundError::Invalid("native_ground energy"))
}
fn temp(x: f64) -> Result<TemperatureKelvin, NativeGroundError> {
    if !(250.0..=320.0).contains(&x) {
        return Err(NativeGroundError::Numerical(
            "native ground temperature domain",
        ));
    }
    TemperatureKelvin::try_new(x)
        .map_err(|_| NativeGroundError::Invalid("native_ground temperature"))
}
fn soil_temp(x: f64) -> Result<TemperatureKelvin, NativeGroundError> {
    if !(250.0..=320.0).contains(&x) {
        return Err(NativeGroundError::Numerical("soil inversion temperature"));
    }
    temp(x)
}

impl NativeGroundParameters {
    fn validate(&self, count: usize) -> Result<(), NativeGroundError> {
        let ns = [
            &self.soil_depth_m,
            &self.soil_porosity,
            &self.soil_solid_heat_capacity_j_m3_k,
            &self.soil_suction_m,
            &self.soil_b,
            &self.soil_solid_k_w_m_k,
            &self.soil_dry_k_w_m_k,
        ];
        if count == 0
            || ns.iter().any(|x| x.len() != count)
            || !valid(self.litter_depth_m)
            || self.litter_depth_m <= 0.0
            || !valid(self.litter_dry_density_kg_m3)
            || self.litter_dry_density_kg_m3 <= 0.0
            || !valid(self.litter_specific_heat_j_kg_k)
            || self.litter_specific_heat_j_kg_k <= 0.0
        {
            return Err(NativeGroundError::Invalid("parameter dimensions"));
        }
        for i in 0..count {
            if !(valid(self.soil_depth_m[i])
                && self.soil_depth_m[i] > 0.0
                && valid(self.soil_porosity[i])
                && 0.0 < self.soil_porosity[i]
                && self.soil_porosity[i] < 1.0
                && valid(self.soil_solid_heat_capacity_j_m3_k[i])
                && self.soil_solid_heat_capacity_j_m3_k[i] > 0.0
                && valid(self.soil_suction_m[i])
                && self.soil_suction_m[i] > 0.0
                && valid(self.soil_b[i])
                && self.soil_b[i] > 0.0
                && valid(self.soil_solid_k_w_m_k[i])
                && self.soil_solid_k_w_m_k[i] > 0.0
                && valid(self.soil_dry_k_w_m_k[i])
                && self.soil_dry_k_w_m_k[i] > 0.0)
            {
                return Err(NativeGroundError::Invalid("soil parameter domain"));
            }
        }
        Ok(())
    }
}

fn qsat(t: f64, p: f64, ice: bool) -> Result<f64, NativeGroundError> {
    let ln = if ice {
        9.550_426 - 5723.265 / t + 3.53068 * t.ln() - 0.007_283_32 * t
    } else {
        54.842_763 - 6763.22 / t - 4.210 * t.ln()
            + 0.000_367 * t
            + (0.0415 * (t - 218.8)).tanh()
                * (53.878 - 1331.22 / t - 9.44523 * t.ln() + 0.014_025 * t)
    };
    let e = ln.exp();
    if !valid(e) || p <= e {
        return Err(NativeGroundError::Invalid("Murphy--Koop pressure"));
    }
    Ok(0.622 * e / (p - 0.378 * e))
}
fn conductance(b: &NativeGroundBoundary) -> Result<f64, NativeGroundError> {
    if !b.neutral
        || b.wind_m_s <= 0.0
        || b.reference_height_m <= b.displacement_m
        || b.momentum_roughness_m <= 0.0
        || b.ground_roughness_m <= 0.0
    {
        return Err(NativeGroundError::Unsupported(
            "non-neutral or calm boundary",
        ));
    }
    if b.pai > 0.0 && b.canopy_provider_id.as_deref().is_none_or(str::is_empty) {
        return Err(NativeGroundError::Unsupported(
            "missing external canopy provenance",
        ));
    }
    let ustar = 0.4 * b.wind_m_s
        / ((b.reference_height_m - b.displacement_m) / b.momentum_roughness_m).ln();
    if !valid(ustar) {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    if ustar <= 0.0 {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    let bare = (0.4 / 0.13) * (b.ground_roughness_m * ustar / 1.5e-5).powf(-0.45);
    let ground = ((-b.pai).exp() * bare + (1.0 - (-b.pai).exp()) * 0.004) * ustar;
    if !bare.is_finite() || !ground.is_finite() {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    if bare <= 0.0 || ground <= 0.0 {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    Ok(ground)
}
fn soil_phase(
    t: f64,
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let dry = p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
    if total == 0.0 {
        return Ok((0.0, 0.0, dry * (t - TF)));
    }
    if t >= TF {
        return Ok((total, 0.0, dry * (t - TF) + total * (LF + CW * (t - TF))));
    }
    let x = LF * (TF - t) / (9.80616 * t * p.soil_suction_m[i]);
    if !valid(x) || x <= 0.0 {
        return Err(NativeGroundError::Numerical("soil freezing curve"));
    }
    let log_water = (1000.0 * p.soil_depth_m[i] * p.soil_porosity[i]).ln() - x.ln() / p.soil_b[i];
    let water = if log_water >= total.ln() {
        total
    } else {
        log_water.exp()
    };
    Ok((
        water,
        total - water,
        dry * (t - TF) + (total - water) * CI * (t - TF) + water * (LF + CW * (t - TF)),
    ))
}
fn soil_inverse(
    h: f64,
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let dry = p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
    if total == 0.0 {
        let t = TF + h / dry;
        soil_temp(t)?;
        return Ok((t, 0.0, 0.0));
    }
    let warm = TF + (h - LF * total) / (dry + CW * total);
    if warm >= TF {
        soil_temp(warm)?;
        return Ok((warm, total, 0.0));
    }
    let mut lo = 250.0;
    let mut hi = TF;
    for _ in 0..96 {
        let mid = f64::midpoint(lo, hi);
        let (w, ice, hm) = soil_phase(mid, total, p, i)?;
        let dt = mid - TF;
        let residual_scale =
            (dry * dt).abs() + (ice * CI * dt).abs() + (w * (LF + CW * dt)).abs() + h.abs();
        let residual_ok = (hm - h).abs() <= (1e-6_f64).max(1e-12 * residual_scale);
        if hi - lo <= 1e-10 && residual_ok {
            return Ok((mid, w, ice));
        }
        if hm < h {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(NativeGroundError::Numerical("soil inversion"))
}

fn litter_enthalpy_bounds(
    mass: f64,
    p: &NativeGroundParameters,
) -> Result<(f64, f64), NativeGroundError> {
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let lower = (cd + CI * mass) * (250.0 - TF);
    let upper = cd * (320.0 - TF) + mass * (LF + CW * (320.0 - TF));
    if !mass.is_finite() || !lower.is_finite() || !upper.is_finite() {
        return Err(NativeGroundError::Numerical(
            "litter thermal bound arithmetic",
        ));
    }
    Ok((lower, upper))
}

fn soil_enthalpy_bounds(
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64), NativeGroundError> {
    let (_, _, lower) = soil_phase(250.0, total, p, i)?;
    let (_, _, upper) = soil_phase(320.0, total, p, i)?;
    if !lower.is_finite() || !upper.is_finite() {
        return Err(NativeGroundError::Numerical(
            "soil thermal bound arithmetic",
        ));
    }
    Ok((lower, upper))
}
fn litter_inverse(
    h: f64,
    wraw: f64,
    iraw: f64,
    p: &NativeGroundParameters,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let m = wraw + iraw;
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let result = if m == 0.0 {
        (TF + h / cd, 0.0, 0.0)
    } else if h < 0.0 {
        (TF + h / (cd + CI * m), 0.0, m)
    } else if h <= LF * m {
        (TF, h / LF, m - h / LF)
    } else {
        (TF + (h - LF * m) / (cd + CW * m), m, 0.0)
    };
    if !(250.0..=320.0).contains(&result.0) || !result.1.is_finite() || !result.2.is_finite() {
        return Err(NativeGroundError::Numerical("litter inversion domain"));
    }
    Ok(result)
}
fn k_soil(
    t: f64,
    w: f64,
    ice: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<f64, NativeGroundError> {
    let tw = w / (1000.0 * p.soil_depth_m[i]);
    let ti = ice / (917.0 * p.soil_depth_m[i]);
    let sr = (tw + ti) / p.soil_porosity[i];
    if !(0.0..=1.0).contains(&sr) {
        return Err(NativeGroundError::Invalid("soil saturation"));
    }
    if sr <= 1e-7 {
        return Ok(p.soil_dry_k_w_m_k[i]);
    }
    let fw = if tw + ti == 0.0 { 0.0 } else { tw / (tw + ti) };
    let ks = p.soil_solid_k_w_m_k[i].powf(1.0 - p.soil_porosity[i])
        * 0.57f64.powf(p.soil_porosity[i] * fw)
        * 2.29f64.powf(p.soil_porosity[i] * (1.0 - fw));
    let ke = if t < TF {
        sr
    } else {
        (1.0 + sr.log10()).max(0.0)
    };
    let conductivity = p.soil_dry_k_w_m_k[i] + ke * (ks - p.soil_dry_k_w_m_k[i]);
    if !fw.is_finite()
        || !ks.is_finite()
        || ks <= 0.0
        || !ke.is_finite()
        || ke < 0.0
        || !conductivity.is_finite()
        || conductivity <= 0.0
    {
        return Err(NativeGroundError::Numerical("soil conductivity"));
    }
    Ok(conductivity)
}
fn cfl_limit(s: &NativeGroundState, p: &NativeGroundParameters) -> Result<f64, NativeGroundError> {
    let mut k = Vec::with_capacity(s.soil.len());
    for (i, x) in s.soil.iter().enumerate() {
        let (w, ice, _) = soil_phase(x.temperature.as_kelvin(), x.total_water.as_kg_m2(), p, i)?;
        k.push(k_soil(x.temperature.as_kelvin(), w, ice, p, i)?);
    }
    let kl = 0.1 + 0.03 * s.litter.liquid.as_kg_m2() / (1000.0 * p.litter_depth_m);
    let mut incident = vec![0.0; s.soil.len() + 1];
    let top = 1.0 / (p.litter_depth_m / kl + p.soil_depth_m[0] / k[0]);
    incident[0] += top;
    incident[1] += top;
    for i in 0..s.soil.len() - 1 {
        let face =
            1.0 / (p.soil_depth_m[i] / (2.0 * k[i]) + p.soil_depth_m[i + 1] / (2.0 * k[i + 1]));
        incident[i + 1] += face;
        incident[i + 2] += face;
    }
    let lc = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let mut out = 0.5 * lc / incident[0];
    for i in 0..s.soil.len() {
        let c =
            p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
        out = out.min(0.5 * c / incident[i + 1]);
    }
    if !valid(out) || out <= 0.0 {
        Err(NativeGroundError::Numerical("conductive CFL"))
    } else {
        Ok(out)
    }
}

#[allow(clippy::too_many_lines)] // Preserve audited uncancelled receipt operands together.
fn elementary(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
) -> Result<(NativeGroundState, NativeGroundReceipt), TrialFailure> {
    let lt = s.litter.temperature.as_kelvin();
    let tb = f.boundary_temperature.as_kelvin();
    let rho = b.pressure_pa / (287.05 * tb);
    let g = conductance(b)?;
    let qsw = (1. - b.vis_albedo) * (f.sw_direct_vis_w_m2 + f.sw_diffuse_vis_w_m2)
        + (1. - b.nir_albedo) * (f.sw_direct_nir_w_m2 + f.sw_diffuse_nir_w_m2);
    let qlw = b.emissivity * (f.lw_down_w_m2 - SIGMA * lt.powi(4));
    let sensible = rho * 1004.64 * g * (lt - tb);
    if !rho.is_finite()
        || rho <= 0.0
        || !qsw.is_finite()
        || !qlw.is_finite()
        || !sensible.is_finite()
    {
        return Err(NativeGroundError::Numerical("surface flux domain").into());
    }
    let w = s.litter.liquid.as_kg_m2();
    let ice = s.litter.ice.as_kg_m2();
    let cap = 1000.0 * 0.12 * p.litter_depth_m;
    if w + ice > cap {
        return Err(NativeGroundError::Unsupported("litter capacity").into());
    }
    let qs_l = qsat(lt, b.pressure_pa, false)?;
    let qs_i = qsat(lt, b.pressure_pa, true)?;
    let phase = |qs: f64, share: f64, theta: f64| {
        let availability = 0.5 * (1.0 - (std::f64::consts::PI * theta).cos());
        let e = if f.specific_humidity_kg_kg < availability * qs {
            availability * qs - f.specific_humidity_kg_kg
        } else if f.specific_humidity_kg_kg <= qs {
            0.0
        } else {
            qs - f.specific_humidity_kg_kg
        };
        rho * g * share * e
    };
    let den = w + ice;
    let phi_l = if den == 0.0 {
        if lt >= TF { 1.0 } else { 0.0 }
    } else {
        w / den
    };
    let phi_i = 1.0 - phi_l;
    let theta_l = if cap > ice { w / (cap - ice) } else { 0.0 };
    let theta_i = ice / cap;
    let el = phase(qs_l, phi_l, theta_l);
    let ei = phase(qs_i, phi_i, theta_i);
    let wraw = w - h * el;
    let iraw = ice - h * ei;
    if !el.is_finite() || !ei.is_finite() || !wraw.is_finite() || !iraw.is_finite() {
        return Err(NativeGroundError::Numerical("vapor mass domain").into());
    }
    let mut sw = Vec::with_capacity(s.soil.len());
    let mut si = Vec::with_capacity(s.soil.len());
    let mut sk = Vec::with_capacity(s.soil.len());
    for (i, x) in s.soil.iter().enumerate() {
        let (ww, ii, _) = soil_phase(x.temperature.as_kelvin(), x.total_water.as_kg_m2(), p, i)?;
        sw.push(ww);
        si.push(ii);
        sk.push(k_soil(x.temperature.as_kelvin(), ww, ii, p, i)?);
    }
    let kl = 0.1 + 0.03 * w / (1000.0 * p.litter_depth_m);
    let mut faces = Vec::with_capacity(s.soil.len());
    faces.push(
        (lt - s.soil[0].temperature.as_kelvin())
            / (p.litter_depth_m / kl + p.soil_depth_m[0] / sk[0]),
    );
    for i in 0..s.soil.len() - 1 {
        faces.push(
            (s.soil[i].temperature.as_kelvin() - s.soil[i + 1].temperature.as_kelvin())
                / (p.soil_depth_m[i] / (2.0 * sk[i]) + p.soil_depth_m[i + 1] / (2.0 * sk[i + 1])),
        );
    }
    if faces.iter().any(|face| !face.is_finite()) {
        return Err(NativeGroundError::Numerical("conductive flux domain").into());
    }
    let hv_l = LF + 2.501e6 + CPV * ((if el >= 0.0 { lt } else { tb }) - TF);
    let hv_i = LF + 2.501e6 + CPV * ((if ei >= 0.0 { lt } else { tb }) - TF);
    let shortwave_integrated = qsw * h;
    let longwave_integrated = qlw * h;
    let sensible_integrated = sensible * h;
    let top_conduction_integrated = faces[0] * h;
    let vapor_l = -h * el * hv_l;
    let vapor_i = -h * ei * hv_i;
    let hn = s.litter.enthalpy.as_j_m2() + shortwave_integrated + longwave_integrated
        - sensible_integrated
        - top_conduction_integrated
        + vapor_l
        + vapor_i;
    let mut soil_h = Vec::with_capacity(s.soil.len());
    for i in 0..s.soil.len() {
        let inflow = faces[i];
        let out = if i + 1 < faces.len() {
            faces[i + 1]
        } else {
            0.0
        };
        soil_h.push(s.soil[i].enthalpy.as_j_m2() + h * (inflow - out));
    }
    if !hv_l.is_finite()
        || !hv_i.is_finite()
        || !shortwave_integrated.is_finite()
        || !longwave_integrated.is_finite()
        || !sensible_integrated.is_finite()
        || !top_conduction_integrated.is_finite()
        || !vapor_l.is_finite()
        || !vapor_i.is_finite()
        || !hn.is_finite()
        || soil_h.iter().any(|candidate| !candidate.is_finite())
    {
        return Err(NativeGroundError::Numerical("thermal candidate arithmetic").into());
    }
    let mdot = -(el + ei);
    let hdot = qsw + qlw - sensible - faces[0] - el * hv_l - ei * hv_i;
    if !mdot.is_finite() || !hdot.is_finite() {
        return Err(NativeGroundError::Numerical("thermal boundary tendency").into());
    }
    if (at_thermal_lower(lt) && hdot - CI * (250.0 - TF) * mdot < 0.0)
        || (at_thermal_upper(lt) && hdot - (LF + CW * (320.0 - TF)) * mdot > 0.0)
    {
        return Err(NativeGroundError::Numerical("litter thermal boundary outward").into());
    }
    for (i, layer) in s.soil.iter().enumerate() {
        let soil_hdot = if i + 1 < faces.len() {
            faces[i] - faces[i + 1]
        } else {
            faces[i]
        };
        if !soil_hdot.is_finite() {
            return Err(NativeGroundError::Numerical("soil thermal boundary tendency").into());
        }
        if (at_thermal_lower(layer.temperature.as_kelvin()) && soil_hdot < 0.0)
            || (at_thermal_upper(layer.temperature.as_kelvin()) && soil_hdot > 0.0)
        {
            return Err(NativeGroundError::Numerical("soil thermal boundary outward").into());
        }
    }
    // Soil mass is fixed, so every soil envelope is applicable even when litter
    // withdrawal/capacity support is not. Validate them before any soft return.
    let raw_litter_mass = wraw + iraw;
    let soil_bounds = s
        .soil
        .iter()
        .enumerate()
        .map(|(i, layer)| soil_enthalpy_bounds(layer.total_water.as_kg_m2(), p, i))
        .collect::<Result<Vec<_>, _>>()?;
    if w > 0.0 && el > 0.0 && wraw <= 0.0 {
        return Err(TrialFailure::WithdrawalSupportLimited(Phase::Liquid));
    }
    if ice > 0.0 && ei > 0.0 && iraw <= 0.0 {
        return Err(TrialFailure::WithdrawalSupportLimited(Phase::Ice));
    }
    if raw_litter_mass > cap {
        return Err(TrialFailure::CapacityLimited);
    }
    // V010 withdrawal support can produce a negative raw phase mass; that is not
    // an admissible litter candidate and must retain its soft withdrawal outcome.
    let litter_bounds = litter_enthalpy_bounds(raw_litter_mass, p)?;
    let (candidate_litter_lower, candidate_litter_upper) = litter_bounds;
    if hn < candidate_litter_lower {
        return Err(TrialFailure::ThermalSupportLimited(
            ThermalOwner::Litter,
            ThermalBoundary::Lower,
        ));
    }
    if hn > candidate_litter_upper {
        return Err(TrialFailure::ThermalSupportLimited(
            ThermalOwner::Litter,
            ThermalBoundary::Upper,
        ));
    }
    for (i, hnew) in soil_h.iter().enumerate() {
        let (lower, upper) = soil_bounds[i];
        if *hnew < lower {
            return Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Soil(i),
                ThermalBoundary::Lower,
            ));
        }
        if *hnew > upper {
            return Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Soil(i),
                ThermalBoundary::Upper,
            ));
        }
    }
    let (ntl, nw, ni) = litter_inverse(hn, wraw, iraw, p)?;
    let mut soil = Vec::with_capacity(s.soil.len());
    let mut soil_melt = Vec::with_capacity(s.soil.len());
    let mut soil_freeze = Vec::with_capacity(s.soil.len());
    for i in 0..s.soil.len() {
        let hnew = soil_h[i];
        let (t, post_w, post_i) = soil_inverse(hnew, s.soil[i].total_water.as_kg_m2(), p, i)?;
        k_soil(t, post_w, post_i, p, i)?;
        soil_melt.push((post_w - sw[i]).max(0.0));
        soil_freeze.push((sw[i] - post_w).max(0.0));
        soil.push(NativeGroundSoilLayer {
            total_water: s.soil[i].total_water,
            enthalpy: energy(hnew)?,
            temperature: temp(t)?,
        });
    }
    let ledger = NativeGroundLedger {
        liquid_in: (-el * h).max(0.0),
        liquid_out: (el * h).max(0.0),
        ice_in: (-ei * h).max(0.0),
        ice_out: (ei * h).max(0.0),
        melt: (nw - wraw).max(0.0),
        freeze: (wraw - nw).max(0.0),
        vapor_energy_in: (-el * h * hv_l).max(0.0) + (-ei * h * hv_i).max(0.0),
        vapor_energy_out: (el * h * hv_l).max(0.0) + (ei * h * hv_i).max(0.0),
        liquid_energy_in: (-el * h * hv_l).max(0.0),
        liquid_energy_out: (el * h * hv_l).max(0.0),
        ice_energy_in: (-ei * h * hv_i).max(0.0),
        ice_energy_out: (ei * h * hv_i).max(0.0),
    };
    let rec = NativeGroundReceipt {
        q_sw: qsw * h,
        q_lw: qlw * h,
        sensible: sensible * h,
        top_conduction: faces[0] * h,
        internal_conduction: faces.iter().skip(1).map(|x| x * h).collect(),
        top_litter_debit: faces[0] * h,
        top_soil_credit: -faces[0] * h,
        internal_owner_debits: faces.iter().skip(1).map(|x| x * h).collect(),
        internal_receiver_credits: faces.iter().skip(1).map(|x| -x * h).collect(),
        soil_melt,
        soil_freeze,
        ledger,
        accepted_steps: 1,
    };
    Ok((
        NativeGroundState {
            litter: NativeGroundLitter {
                liquid: mass(nw)?,
                ice: mass(ni)?,
                enthalpy: energy(hn)?,
                temperature: temp(ntl)?,
            },
            soil,
        },
        rec,
    ))
}
fn add(a: &mut NativeGroundReceipt, b: &NativeGroundReceipt) {
    a.q_sw += b.q_sw;
    a.q_lw += b.q_lw;
    a.sensible += b.sensible;
    a.top_conduction += b.top_conduction;
    for (i, x) in b.internal_conduction.iter().enumerate() {
        a.internal_conduction[i] += x;
    }
    a.ledger.liquid_in += b.ledger.liquid_in;
    a.ledger.liquid_out += b.ledger.liquid_out;
    a.ledger.ice_in += b.ledger.ice_in;
    a.ledger.ice_out += b.ledger.ice_out;
    a.ledger.melt += b.ledger.melt;
    a.ledger.freeze += b.ledger.freeze;
    a.ledger.vapor_energy_in += b.ledger.vapor_energy_in;
    a.ledger.vapor_energy_out += b.ledger.vapor_energy_out;
    a.ledger.liquid_energy_in += b.ledger.liquid_energy_in;
    a.ledger.liquid_energy_out += b.ledger.liquid_energy_out;
    a.ledger.ice_energy_in += b.ledger.ice_energy_in;
    a.ledger.ice_energy_out += b.ledger.ice_energy_out;
    a.top_litter_debit += b.top_litter_debit;
    a.top_soil_credit += b.top_soil_credit;
    for (i, x) in b.internal_owner_debits.iter().enumerate() {
        a.internal_owner_debits[i] += x;
    }
    for (i, x) in b.internal_receiver_credits.iter().enumerate() {
        a.internal_receiver_credits[i] += x;
    }
    for (i, x) in b.soil_melt.iter().enumerate() {
        a.soil_melt[i] += x;
    }
    for (i, x) in b.soil_freeze.iter().enumerate() {
        a.soil_freeze[i] += x;
    }
    a.accepted_steps += b.accepted_steps;
}
fn trial(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
) -> TrialOutcome {
    match elementary(s, p, b, f, h) {
        Ok((state, receipt)) => TrialOutcome::Complete(state, Box::new(receipt)),
        Err(TrialFailure::WithdrawalSupportLimited(phase)) => {
            TrialOutcome::WithdrawalSupportLimited(phase)
        }
        Err(TrialFailure::ThermalSupportLimited(owner, boundary)) => {
            TrialOutcome::ThermalSupportLimited(owner, boundary)
        }
        Err(TrialFailure::CapacityLimited) => {
            TrialOutcome::BoundaryLimited(NativeGroundEventKey::LitterCapacity)
        }
        Err(TrialFailure::Guard(error)) => TrialOutcome::GuardFailure(error),
    }
}
fn event_priority(key: &NativeGroundEventKey) -> (u8, usize, u8) {
    match *key {
        NativeGroundEventKey::LitterFreezeTransition => (0, 0, 0),
        NativeGroundEventKey::LitterMeltTransition => (0, 0, 1),
        NativeGroundEventKey::SoilFreezeTransition { layer } => (0, layer + 1, 0),
        NativeGroundEventKey::SoilIceOnset { layer } => (0, layer + 1, 1),
        NativeGroundEventKey::LitterCapacity => (1, 0, 0),
    }
}
// Zero starts are disarmed. A departure establishes the outgoing strict interior,
// which automatically rearms this boundary for the next support. No state epsilon
// or artificial material store is used to implement that rule.
fn crosses(a: f64, b: f64) -> bool {
    a != 0.0 && (b == 0.0 || a.is_sign_positive() != b.is_sign_positive())
}
fn event_keys(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Vec<NativeGroundEventKey> {
    let mut keys = Vec::new();
    let m0 = pre.litter.liquid.as_kg_m2() + pre.litter.ice.as_kg_m2();
    let m1 = post.litter.liquid.as_kg_m2() + post.litter.ice.as_kg_m2();
    if m0 > 0.0 && m1 > 0.0 {
        if crosses(
            pre.litter.enthalpy.as_j_m2(),
            post.litter.enthalpy.as_j_m2(),
        ) {
            keys.push(NativeGroundEventKey::LitterFreezeTransition);
        }
        if crosses(
            pre.litter.enthalpy.as_j_m2() - LF * m0,
            post.litter.enthalpy.as_j_m2() - LF * m1,
        ) {
            keys.push(NativeGroundEventKey::LitterMeltTransition);
        }
    }
    let capacity = 1000.0 * 0.12 * p.litter_depth_m;
    if capacity - m0 > 0.0 && capacity - m1 <= 0.0 {
        keys.push(NativeGroundEventKey::LitterCapacity);
    }
    for (layer, initial) in pre.soil.iter().enumerate() {
        let a = initial.temperature.as_kelvin();
        let b = post.soil[layer].temperature.as_kelvin();
        if crosses(a - TF, b - TF) {
            keys.push(NativeGroundEventKey::SoilFreezeTransition { layer });
        }
        let m = initial.total_water.as_kg_m2();
        if m > 0.0 {
            let margin = |t: f64| {
                if t >= TF {
                    return 1.0;
                }
                let x = LF * (TF - t) / (9.80616 * t * p.soil_suction_m[layer]);
                (1000.0 * p.soil_depth_m[layer] * p.soil_porosity[layer]).ln()
                    - x.ln() / p.soil_b[layer]
                    - m.ln()
            };
            if crosses(margin(a), margin(b)) {
                keys.push(NativeGroundEventKey::SoilIceOnset { layer });
            }
        }
    }
    keys
}
fn fine_probe(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
) -> Result<FineOutcome, NativeGroundError> {
    let (half, first) = match trial(s, p, b, f, h * 0.5) {
        TrialOutcome::Complete(state, receipt) => (state, *receipt),
        TrialOutcome::WithdrawalSupportLimited(phase) => {
            return Ok(FineOutcome::WithdrawalSupportLimited(phase));
        }
        TrialOutcome::ThermalSupportLimited(owner, boundary) => {
            return Ok(FineOutcome::ThermalSupportLimited(owner, boundary));
        }
        TrialOutcome::BoundaryLimited(key) => {
            return Ok(FineOutcome::BoundaryLimited {
                key,
                valid_prefix_s: 0.0,
            });
        }
        TrialOutcome::GuardFailure(error) => return Err(error),
    };
    let (end, second) = match trial(&half, p, b, f, h * 0.5) {
        TrialOutcome::Complete(state, receipt) => (state, *receipt),
        TrialOutcome::WithdrawalSupportLimited(phase) => {
            return Ok(FineOutcome::WithdrawalSupportLimited(phase));
        }
        TrialOutcome::ThermalSupportLimited(owner, boundary) => {
            return Ok(FineOutcome::ThermalSupportLimited(owner, boundary));
        }
        TrialOutcome::BoundaryLimited(key) => {
            return Ok(FineOutcome::BoundaryLimited {
                key,
                valid_prefix_s: h * 0.5,
            });
        }
        TrialOutcome::GuardFailure(error) => return Err(error),
    };
    let mut events = event_keys(s, &half, p);
    events.extend(event_keys(&half, &end, p));
    events.sort_by_key(event_priority);
    events.dedup();
    Ok(FineOutcome::Complete(Box::new(FineTrial {
        half,
        end,
        first,
        second,
        events,
    })))
}
fn localize_boundary(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    upper: f64,
) -> Result<Localized, NativeGroundError> {
    let mut lo = 0.0;
    let mut hi = upper;
    // A valid prefix from the original trajectory is only an optimization hint:
    // re-evaluate the complete fine pair there before treating it as a bracket.
    if let FineOutcome::BoundaryLimited { valid_prefix_s, .. } = fine_probe(s, p, b, f, upper)? {
        if valid_prefix_s > 0.0 {
            if let FineOutcome::Complete(prefix) = fine_probe(s, p, b, f, valid_prefix_s)? {
                if prefix.events.is_empty() {
                    lo = valid_prefix_s;
                }
            }
        }
    }
    for _ in 0..64 {
        if hi - lo <= 1e-6 {
            break;
        }
        let mid = (lo + hi) * 0.5;
        match fine_probe(s, p, b, f, mid)? {
            FineOutcome::Complete(value) if value.events.is_empty() => lo = mid,
            FineOutcome::Complete(_) | FineOutcome::BoundaryLimited { .. } => hi = mid,
            FineOutcome::WithdrawalSupportLimited(phase) => {
                let _ = phase;
                return Ok(Localized::WithdrawalSupportLimited);
            }
            FineOutcome::ThermalSupportLimited(owner, boundary) => {
                let _ = (owner, boundary);
                return Ok(Localized::ThermalSupportLimited);
            }
        }
    }
    if hi - lo > 1e-6 || hi < 1e-9 {
        return Err(NativeGroundError::Numerical("fine event localization"));
    }
    // Commit the admissible crossed endpoint, never a pre-event lower endpoint
    // mislabeled as a physical event. No invalid raw state is inverted here.
    match fine_probe(s, p, b, f, hi)? {
        FineOutcome::Complete(value) if !value.events.is_empty() => {
            Ok(Localized::Complete(hi, value))
        }
        FineOutcome::BoundaryLimited {
            key: NativeGroundEventKey::LitterCapacity,
            ..
        } => Err(NativeGroundError::Unsupported(
            "receiverless capacity overflow",
        )),
        _ => Err(NativeGroundError::Numerical("no admissible event endpoint")),
    }
}
#[allow(clippy::too_many_lines)] // Conservation reconstruction is intentionally one auditable sequence.
fn closure(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    r: &NativeGroundReceipt,
) -> Result<(), NativeGroundError> {
    let mass_ok = |residual: f64, operands: &[f64]| {
        residual.abs() <= 1e-9 + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    let energy_ok = |residual: f64, operands: &[f64]| {
        residual.abs() <= 1e-6 + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    let mw = post.litter.liquid.as_kg_m2() - pre.litter.liquid.as_kg_m2() - r.ledger.liquid_in
        + r.ledger.liquid_out
        - r.ledger.melt
        + r.ledger.freeze;
    let mi = post.litter.ice.as_kg_m2() - pre.litter.ice.as_kg_m2() - r.ledger.ice_in
        + r.ledger.ice_out
        + r.ledger.melt
        - r.ledger.freeze;
    let litter_energy =
        (post.litter.enthalpy.as_j_m2() - pre.litter.enthalpy.as_j_m2()) - r.q_sw - r.q_lw
            + r.sensible
            + r.top_litter_debit
            - r.ledger.liquid_energy_in
            + r.ledger.liquid_energy_out
            - r.ledger.ice_energy_in
            + r.ledger.ice_energy_out;
    if !mass_ok(
        mw,
        &[
            post.litter.liquid.as_kg_m2(),
            pre.litter.liquid.as_kg_m2(),
            r.ledger.liquid_in,
            r.ledger.liquid_out,
            r.ledger.melt,
            r.ledger.freeze,
        ],
    ) || !mass_ok(
        mi,
        &[
            post.litter.ice.as_kg_m2(),
            pre.litter.ice.as_kg_m2(),
            r.ledger.ice_in,
            r.ledger.ice_out,
            r.ledger.melt,
            r.ledger.freeze,
        ],
    ) || !energy_ok(
        litter_energy,
        &[
            post.litter.enthalpy.as_j_m2(),
            pre.litter.enthalpy.as_j_m2(),
            r.q_sw,
            r.q_lw,
            r.sensible,
            r.top_litter_debit,
            r.ledger.liquid_energy_in,
            r.ledger.liquid_energy_out,
            r.ledger.ice_energy_in,
            r.ledger.ice_energy_out,
        ],
    ) || (r.ledger.vapor_energy_in - r.ledger.liquid_energy_in - r.ledger.ice_energy_in).abs()
        > 1e-6
        || (r.ledger.vapor_energy_out - r.ledger.liquid_energy_out - r.ledger.ice_energy_out).abs()
            > 1e-6
        || !energy_ok(
            r.top_litter_debit + r.top_soil_credit,
            &[r.top_litter_debit, r.top_soil_credit],
        )
    {
        Err(NativeGroundError::Conservation(
            "native ground uncancelled closure",
        ))?;
    }
    for i in 0..pre.soil.len() {
        let (pre_w, pre_i, _) = soil_phase(
            pre.soil[i].temperature.as_kelvin(),
            pre.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let (post_w, post_i, _) = soil_phase(
            post.soil[i].temperature.as_kelvin(),
            post.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let melt = r.soil_melt[i];
        let freeze = r.soil_freeze[i];
        let incoming = if i == 0 {
            -r.top_soil_credit
        } else {
            -r.internal_receiver_credits[i - 1]
        };
        let outgoing = if i < r.internal_owner_debits.len() {
            r.internal_owner_debits[i]
        } else {
            0.0
        };
        let soil_energy = (post.soil[i].enthalpy.as_j_m2() - pre.soil[i].enthalpy.as_j_m2())
            - incoming
            + outgoing;
        if !mass_ok(
            post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2(),
            &[
                post.soil[i].total_water.as_kg_m2(),
                pre.soil[i].total_water.as_kg_m2(),
            ],
        ) || !mass_ok(
            (post_w - pre_w) - melt + freeze,
            &[post_w, pre_w, melt, freeze],
        ) || !mass_ok(
            (post_i - pre_i) + melt - freeze,
            &[post_i, pre_i, melt, freeze],
        ) || !energy_ok(
            soil_energy,
            &[
                post.soil[i].enthalpy.as_j_m2(),
                pre.soil[i].enthalpy.as_j_m2(),
                incoming,
                outgoing,
            ],
        ) {
            return Err(NativeGroundError::Conservation("soil owner closure"));
        }
    }
    for i in 0..r.internal_owner_debits.len() {
        if !energy_ok(
            r.internal_owner_debits[i] + r.internal_receiver_credits[i],
            &[r.internal_owner_debits[i], r.internal_receiver_credits[i]],
        ) {
            return Err(NativeGroundError::Conservation("internal face closure"));
        }
    }
    let pre_h =
        pre.litter.enthalpy.as_j_m2() + pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>();
    let post_h = post.litter.enthalpy.as_j_m2()
        + post.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>();
    let internal_signed = r.top_litter_debit
        + r.top_soil_credit
        + r.internal_owner_debits.iter().sum::<f64>()
        + r.internal_receiver_credits.iter().sum::<f64>();
    let system = (post_h - pre_h) - r.q_sw - r.q_lw + r.sensible - r.ledger.liquid_energy_in
        + r.ledger.liquid_energy_out
        - r.ledger.ice_energy_in
        + r.ledger.ice_energy_out
        + internal_signed;
    let mut system_operands = vec![
        pre.litter.enthalpy.as_j_m2(),
        post.litter.enthalpy.as_j_m2(),
        r.q_sw,
        r.q_lw,
        r.sensible,
        r.ledger.liquid_energy_in,
        r.ledger.liquid_energy_out,
        r.ledger.ice_energy_in,
        r.ledger.ice_energy_out,
        r.top_litter_debit,
        r.top_soil_credit,
    ];
    for i in 0..pre.soil.len() {
        system_operands.push(pre.soil[i].enthalpy.as_j_m2());
        system_operands.push(post.soil[i].enthalpy.as_j_m2());
    }
    system_operands.extend(r.internal_owner_debits.iter());
    system_operands.extend(r.internal_receiver_credits.iter());
    let system_m = (post.litter.liquid.as_kg_m2() + post.litter.ice.as_kg_m2())
        - (pre.litter.liquid.as_kg_m2() + pre.litter.ice.as_kg_m2())
        - r.ledger.liquid_in
        + r.ledger.liquid_out
        - r.ledger.ice_in
        + r.ledger.ice_out;
    let mut mass_operands = vec![
        post.litter.liquid.as_kg_m2(),
        post.litter.ice.as_kg_m2(),
        pre.litter.liquid.as_kg_m2(),
        pre.litter.ice.as_kg_m2(),
        r.ledger.liquid_in,
        r.ledger.liquid_out,
        r.ledger.ice_in,
        r.ledger.ice_out,
    ];
    let mut system_m = system_m;
    for i in 0..pre.soil.len() {
        system_m += post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2();
        mass_operands.push(post.soil[i].total_water.as_kg_m2());
        mass_operands.push(pre.soil[i].total_water.as_kg_m2());
    }
    if !mass_ok(system_m, &mass_operands) || !energy_ok(system, &system_operands) {
        return Err(NativeGroundError::Conservation("system closure"));
    }
    Ok(())
}
fn scaled_delta(a: f64, b: f64, absolute: f64, relative: f64) -> f64 {
    (a - b).abs() / (absolute + relative * a.abs().max(b.abs()))
}
fn lte(
    coarse: &NativeGroundState,
    fine: &NativeGroundState,
    p: &NativeGroundParameters,
    cr: &NativeGroundReceipt,
    fr: &NativeGroundReceipt,
    profile: NativeGroundNumericalProfile,
) -> Result<f64, NativeGroundError> {
    let mut worst = 0.0_f64;
    macro_rules! mass {
        ($a:expr,$b:expr) => {
            worst = worst.max(scaled_delta($a, $b, profile.mass_abs, profile.relative));
        };
    }
    macro_rules! energy {
        ($a:expr,$b:expr) => {
            worst = worst.max(scaled_delta($a, $b, profile.energy_abs, profile.relative));
        };
    }
    mass!(
        coarse.litter.liquid.as_kg_m2(),
        fine.litter.liquid.as_kg_m2()
    );
    mass!(coarse.litter.ice.as_kg_m2(), fine.litter.ice.as_kg_m2());
    energy!(
        coarse.litter.enthalpy.as_j_m2(),
        fine.litter.enthalpy.as_j_m2()
    );
    for i in 0..fine.soil.len() {
        mass!(
            coarse.soil[i].total_water.as_kg_m2(),
            fine.soil[i].total_water.as_kg_m2()
        );
        energy!(
            coarse.soil[i].enthalpy.as_j_m2(),
            fine.soil[i].enthalpy.as_j_m2()
        );
        let (coarse_w, coarse_i, _) = soil_phase(
            coarse.soil[i].temperature.as_kelvin(),
            coarse.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let (fine_w, fine_i, _) = soil_phase(
            fine.soil[i].temperature.as_kelvin(),
            fine.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        mass!(coarse_w, fine_w);
        mass!(coarse_i, fine_i);
    }
    for (a, b) in [
        (cr.ledger.liquid_in, fr.ledger.liquid_in),
        (cr.ledger.liquid_out, fr.ledger.liquid_out),
        (cr.ledger.ice_in, fr.ledger.ice_in),
        (cr.ledger.ice_out, fr.ledger.ice_out),
    ] {
        mass!(a, b);
    }
    for (a, b) in [
        (cr.q_sw, fr.q_sw),
        (cr.q_lw, fr.q_lw),
        (cr.sensible, fr.sensible),
        (cr.top_conduction, fr.top_conduction),
        (cr.ledger.liquid_energy_in, fr.ledger.liquid_energy_in),
        (cr.ledger.liquid_energy_out, fr.ledger.liquid_energy_out),
        (cr.ledger.ice_energy_in, fr.ledger.ice_energy_in),
        (cr.ledger.ice_energy_out, fr.ledger.ice_energy_out),
    ] {
        energy!(a, b);
    }
    Ok(worst)
}
impl NativeGroundState {
    /// Validate the complete native state and its caloric projection.
    ///
    /// # Errors
    /// Returns NG-E-001 for invalid geometry, phase, temperature, or caloric state.
    pub fn validate(&self, p: &NativeGroundParameters) -> Result<(), NativeGroundError> {
        p.validate(self.soil.len())?;
        let w = self.litter.liquid.as_kg_m2();
        let ice = self.litter.ice.as_kg_m2();
        let h = self.litter.enthalpy.as_j_m2();
        let t = self.litter.temperature.as_kelvin();
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        if !cd.is_finite()
            || cd <= 0.0
            || !capacity.is_finite()
            || capacity <= 0.0
            || !(250.0..=320.0).contains(&t)
            || !h.is_finite()
            || !w.is_finite()
            || !ice.is_finite()
            || w < 0.0
            || ice < 0.0
            || w + ice > capacity
            || (t < TF && w > 0.0)
            || (t > TF && ice > 0.0)
        {
            return Err(NativeGroundError::Invalid("litter state domain"));
        }
        let terms = [cd * (t - TF), ice * CI * (t - TF), w * (LF + CW * (t - TF))];
        let expected: f64 = terms.iter().sum();
        let scale = h.abs() + terms.iter().map(|x| x.abs()).sum::<f64>();
        if !expected.is_finite() || (expected - h).abs() > 1e-6 + 1e-8 * scale {
            return Err(NativeGroundError::Invalid("litter caloric consistency"));
        }
        for (i, x) in self.soil.iter().enumerate() {
            let t = x.temperature.as_kelvin();
            let m = x.total_water.as_kg_m2();
            let h = x.enthalpy.as_j_m2();
            if !(250.0..=320.0).contains(&t) || !m.is_finite() || m < 0.0 || !h.is_finite() {
                return Err(NativeGroundError::Invalid("soil state domain"));
            }
            let (w, ice, expected) = soil_phase(t, m, p, i)?;
            k_soil(t, w, ice, p, i)?;
            let cd = p.soil_depth_m[i]
                * (1.0 - p.soil_porosity[i])
                * p.soil_solid_heat_capacity_j_m3_k[i];
            let scale = (cd * (t - TF)).abs()
                + (ice * CI * (t - TF)).abs()
                + (w * (LF + CW * (t - TF))).abs()
                + h.abs();
            if !cd.is_finite()
                || cd <= 0.0
                || !expected.is_finite()
                || (expected - h).abs() > 1e-6_f64.max(1e-12 * scale)
            {
                return Err(NativeGroundError::Invalid("soil caloric consistency"));
            }
        }
        Ok(())
    }
}

/// Projects raw litter and soil caloric stores to a validated native-ground state.
///
/// # Errors
/// Returns the native typed error when dimensions or the authoritative inversion
/// domain is invalid.
pub fn project_native_ground_seed(
    p: &NativeGroundParameters,
    seed: &NativeGroundSeed,
) -> Result<NativeGroundState, NativeGroundError> {
    if seed.soil_total_water.len() != seed.soil_enthalpy.len() {
        return Err(NativeGroundError::Invalid("soil seed dimensions"));
    }
    p.validate(seed.soil_total_water.len())?;
    let (litter_t, litter_w, litter_i) = litter_inverse(
        seed.litter_enthalpy.as_j_m2(),
        seed.litter_raw_liquid.as_kg_m2(),
        seed.litter_raw_ice.as_kg_m2(),
        p,
    )?;
    let mut soil = Vec::with_capacity(seed.soil_total_water.len());
    for i in 0..seed.soil_total_water.len() {
        let total_water = seed.soil_total_water[i];
        let enthalpy = seed.soil_enthalpy[i];
        let (temperature, _, _) = soil_inverse(enthalpy.as_j_m2(), total_water.as_kg_m2(), p, i)?;
        soil.push(NativeGroundSoilLayer {
            total_water,
            enthalpy,
            temperature: temp(temperature)?,
        });
    }
    let state = NativeGroundState {
        litter: NativeGroundLitter {
            liquid: mass(litter_w)?,
            ice: mass(litter_i)?,
            enthalpy: seed.litter_enthalpy,
            temperature: temp(litter_t)?,
        },
        soil,
    };
    state.validate(p)?;
    Ok(state)
}

/// Projects a checked mass-and-temperature seed through the canonical calorics.
pub fn project_native_ground_mass_temperature_seed(
    p: &NativeGroundParameters,
    seed: &NativeGroundMassTemperatureSeed,
) -> Result<NativeGroundState, NativeGroundError> {
    if seed.soil_total_water.len() != seed.soil_temperature.len() {
        return Err(NativeGroundError::Invalid("soil seed dimensions"));
    }
    p.validate(seed.soil_total_water.len())?;
    let litter_total = seed.litter_total_water.as_kg_m2();
    let litter_t = seed.litter_temperature.as_kelvin();
    let liquid_fraction = if litter_t < TF {
        0.0
    } else if litter_t > TF {
        1.0
    } else {
        seed.litter_liquid_fraction_at_freezing
            .ok_or(NativeGroundError::Invalid("litter freezing phase fraction"))?
    };
    if !liquid_fraction.is_finite() || !(0.0..=1.0).contains(&liquid_fraction) {
        return Err(NativeGroundError::Invalid("litter liquid fraction"));
    }
    let litter_w = litter_total * liquid_fraction;
    let litter_i = litter_total - litter_w;
    let dry_capacity =
        p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let litter_h = dry_capacity * (litter_t - TF)
        + litter_i * CI * (litter_t - TF)
        + litter_w * (LF + CW * (litter_t - TF));
    let soil_enthalpy = seed
        .soil_total_water
        .iter()
        .zip(&seed.soil_temperature)
        .enumerate()
        .map(|(i, (total, temperature))| {
            soil_phase(temperature.as_kelvin(), total.as_kg_m2(), p, i)
                .and_then(|(_, _, enthalpy)| energy(enthalpy))
        })
        .collect::<Result<Vec<_>, _>>()?;
    project_native_ground_seed(
        p,
        &NativeGroundSeed {
            litter_enthalpy: energy(litter_h)?,
            litter_raw_liquid: mass(litter_w)?,
            litter_raw_ice: mass(litter_i)?,
            soil_total_water: seed.soil_total_water.clone(),
            soil_enthalpy,
        },
    )
}

/// Derives canonical liquid and ice phase stores from persistent soil state.
pub fn project_native_ground_soil_phases(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Result<Vec<NativeGroundSoilPhase>, NativeGroundError> {
    state.validate(p)?;
    state
        .soil
        .iter()
        .enumerate()
        .map(|(i, layer)| {
            let (liquid, ice, _) = soil_phase(
                layer.temperature.as_kelvin(),
                layer.total_water.as_kg_m2(),
                p,
                i,
            )?;
            Ok(NativeGroundSoilPhase {
                liquid: mass(liquid)?,
                ice: mass(ice)?,
            })
        })
        .collect()
}
fn validate_pretrial(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
) -> Result<(), NativeGroundError> {
    state.validate(p)?;
    let values = [
        b.pai,
        b.pressure_pa,
        b.wind_m_s,
        b.reference_height_m,
        b.displacement_m,
        b.momentum_roughness_m,
        b.ground_roughness_m,
        b.vis_albedo,
        b.nir_albedo,
        b.emissivity,
        f.specific_humidity_kg_kg,
        f.sw_direct_vis_w_m2,
        f.sw_diffuse_vis_w_m2,
        f.sw_direct_nir_w_m2,
        f.sw_diffuse_nir_w_m2,
        f.lw_down_w_m2,
        f.rain_kg_m2_s,
        f.ground_snow_kg_m2,
        f.boundary_temperature.as_kelvin(),
    ];
    if values.iter().any(|x| !x.is_finite())
        || b.pai < 0.0
        || b.pressure_pa <= 0.0
        || !(0.0..=1.0).contains(&b.vis_albedo)
        || !(0.0..=1.0).contains(&b.nir_albedo)
        || !(0.0..=1.0).contains(&b.emissivity)
        || !(0.0..1.0).contains(&f.specific_humidity_kg_kg)
        || !(250.0..=320.0).contains(&f.boundary_temperature.as_kelvin())
        || [
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
            f.rain_kg_m2_s,
            f.ground_snow_kg_m2,
        ]
        .iter()
        .any(|x| *x < 0.0)
        || b.reference_height_m <= 0.0
        || b.displacement_m < 0.0
        || b.momentum_roughness_m <= 0.0
        || b.ground_roughness_m <= 0.0
        || b.reference_height_m - b.displacement_m <= b.momentum_roughness_m
        || b.provider_id.is_empty()
        || b.area_id.is_empty()
    {
        return Err(NativeGroundError::Invalid("pretrial forcing domain"));
    }
    conductance(b)?;
    qsat(state.litter.temperature.as_kelvin(), b.pressure_pa, false)?;
    qsat(state.litter.temperature.as_kelvin(), b.pressure_pa, true)?;
    Ok(())
}
pub fn advance_native_ground(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    interval: &NativeGroundInterval,
    duration_s: f64,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    advance_native_ground_with_profile(
        state,
        p,
        b,
        f,
        interval,
        duration_s,
        NativeGroundNumericalProfile::practical(),
        trace,
    )
}

/// Advances the native column using a profile that can only tighten V1 admission.
///
/// The practical wrapper remains the ordinary production entry point.  This API is
/// reference-tightening only; it changes neither the physical equations nor guards.
///
/// # Errors
/// Returns a native typed error for invalid input, unsupported physics, failed
/// conservation, or numerical admission failure.
#[allow(clippy::too_many_arguments)] // Public wrapper mirrors the established advance API plus profile.
#[allow(clippy::too_many_lines)] // Adaptive transaction remains contiguous for auditability.
pub fn advance_native_ground_with_profile(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    interval: &NativeGroundInterval,
    duration_s: f64,
    profile: NativeGroundNumericalProfile,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    profile.validate_tightening()?;
    if interval.provider_id != b.provider_id
        || interval.area_id != b.area_id
        || interval.interval_id == 0
        || !valid(duration_s)
        || duration_s <= 0.
    {
        return Err(NativeGroundError::Invalid("interval lineage"));
    }
    if f.terminal_packet {
        return Err(NativeGroundError::Unsupported("terminal packet"));
    }
    if f.ground_snow_kg_m2 > 0. {
        return Err(NativeGroundError::Unsupported("snow"));
    }
    if f.rain_kg_m2_s > 0. {
        return Err(NativeGroundError::Unsupported("rain without receiver"));
    }
    validate_pretrial(state, p, b, f)?;
    for x in [
        b.pressure_pa,
        b.pai,
        b.vis_albedo,
        b.nir_albedo,
        b.emissivity,
        f.specific_humidity_kg_kg,
        f.lw_down_w_m2,
    ] {
        if !valid(x) {
            return Err(NativeGroundError::Invalid("forcing domain"));
        }
    }
    let original = state.clone();
    let mut working = original.clone();
    let mut remaining = duration_s;
    let mut total = NativeGroundReceipt {
        q_sw: 0.0,
        q_lw: 0.0,
        sensible: 0.0,
        top_conduction: 0.0,
        internal_conduction: vec![0.0; state.soil.len() - 1],
        top_litter_debit: 0.0,
        top_soil_credit: 0.0,
        internal_owner_debits: vec![0.0; state.soil.len() - 1],
        internal_receiver_credits: vec![0.0; state.soil.len() - 1],
        soil_melt: vec![0.0; state.soil.len()],
        soil_freeze: vec![0.0; state.soil.len()],
        ledger: NativeGroundLedger::default(),
        accepted_steps: 0,
    };
    let mut traces = Vec::new();
    let record_trace = trace.is_some();
    let mut h = remaining.min(profile.proposal_cap_s);
    let mut rejections = 0_u8;
    let mut elapsed = 0.0;
    while remaining > 0.0 {
        h = h
            .min(remaining)
            .min(profile.proposal_cap_s)
            .min(cfl_limit(&working, p)?);
        if h < 1e-9 || elapsed + h <= elapsed {
            return Err(NativeGroundError::Numerical("nonadvancing support"));
        }
        let pre = working.clone();
        // Coarse feasibility never prevents evaluating the physical fine path.
        let probe = fine_probe(&pre, p, b, f, h)?;
        let fine = match probe {
            FineOutcome::WithdrawalSupportLimited(_) => {
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical(
                        "fine withdrawal support exhaustion",
                    ));
                }
                continue;
            }
            FineOutcome::ThermalSupportLimited(owner, boundary) => {
                let _ = (owner, boundary);
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical(
                        "fine thermal support exhaustion",
                    ));
                }
                continue;
            }
            FineOutcome::Complete(value) if value.events.is_empty() => *value,
            _ => match localize_boundary(&pre, p, b, f, h)? {
                Localized::Complete(support, value) => {
                    h = support;
                    *value
                }
                Localized::WithdrawalSupportLimited => {
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "localization withdrawal support exhaustion",
                        ));
                    }
                    continue;
                }
                Localized::ThermalSupportLimited => {
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "localization thermal support exhaustion",
                        ));
                    }
                    continue;
                }
            },
        };
        let (coarse, coarse_receipt) = match trial(&pre, p, b, f, h) {
            TrialOutcome::Complete(state, receipt) => (state, *receipt),
            TrialOutcome::WithdrawalSupportLimited(phase) => {
                let _ = phase;
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical("coarse support exhaustion"));
                }
                continue;
            }
            TrialOutcome::BoundaryLimited(_) | TrialOutcome::ThermalSupportLimited(_, _) => {
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical("coarse support exhaustion"));
                }
                continue;
            }
            TrialOutcome::GuardFailure(error) => return Err(error),
        };
        let mut combined = fine.first.clone();
        add(&mut combined, &fine.second);
        if lte(&coarse, &fine.end, p, &coarse_receipt, &combined, profile)? > 1.0 {
            rejections += 1;
            h *= 0.5;
            if rejections >= 64 || h < 1e-9 {
                return Err(NativeGroundError::Numerical("LTE exhaustion"));
            }
            continue;
        }
        closure(&pre, &fine.half, p, &fine.first)?;
        closure(&fine.half, &fine.end, p, &fine.second)?;
        rejections = 0;
        let end_time = if h >= remaining {
            duration_s
        } else {
            elapsed + h
        };
        if record_trace {
            traces.push(NativeGroundStepTrace {
                dt_s: h * 0.5,
                event_keys: Vec::new(),
                event_time_s: None,
                pre,
                post: fine.half.clone(),
                receipt: fine.first,
            });
            let event_time_s = if fine.events.is_empty() {
                None
            } else {
                Some(end_time)
            };
            traces.push(NativeGroundStepTrace {
                dt_s: h * 0.5,
                event_keys: fine.events,
                event_time_s,
                pre: fine.half,
                post: fine.end.clone(),
                receipt: fine.second,
            });
        }
        working = fine.end;
        add(&mut total, &combined);
        elapsed = end_time;
        remaining = duration_s - elapsed;
        h = (h * 2.0).min(profile.proposal_cap_s);
    }
    if let Some(out) = trace {
        out.extend(traces);
    }
    *state = working;
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameters() -> NativeGroundParameters {
        NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.1],
            soil_porosity: vec![0.45],
            soil_solid_heat_capacity_j_m3_k: vec![2.0e6],
            soil_suction_m: vec![0.2],
            soil_b: vec![4.0],
            soil_solid_k_w_m_k: vec![2.5],
            soil_dry_k_w_m_k: vec![0.2],
        }
    }

    fn three_layer_parameters() -> NativeGroundParameters {
        let mut p = parameters();
        p.soil_depth_m = vec![0.1, 0.2, 0.4];
        p.soil_porosity = vec![0.45; 3];
        p.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        p.soil_suction_m = vec![0.2; 3];
        p.soil_b = vec![4.0; 3];
        p.soil_solid_k_w_m_k = vec![2.5; 3];
        p.soil_dry_k_w_m_k = vec![0.2; 3];
        p
    }

    #[test]
    fn material_closure_uses_uncancelled_directional_operands_and_separate_phase_scales() {
        let closure =
            material_closure(2.0e-9, 0.0, 0.0, 0.0, &[0.0], &[1.0e9], &[1.0e9], &[1.0e12]);
        assert!(closure.liquid_mass_residual.abs() > closure.liquid_mass_tolerance);
        assert!(closure.ice_mass_tolerance > closure.liquid_mass_tolerance);
        assert!(material_require_closure(&closure).is_err());
        let directional = material_closure(
            0.0,
            0.0,
            0.0,
            2.0e-6,
            &[2.0, 2.0],
            &[],
            &[2.0, 2.0],
            &[1.0, 1.0],
        );
        assert!(directional.energy_residual.abs() > directional.energy_tolerance);
        let nonfinite = material_closure(0.0, 0.0, 0.0, 0.0, &[f64::MAX, f64::MAX], &[], &[], &[]);
        assert!(material_require_closure(&nonfinite).is_err());
    }

    #[test]
    fn mixed_litter_interval_assigns_liquid_then_ice() {
        let (t, water, ice) =
            litter_inverse(0.25 * LF, 0.0, 1.0, &parameters()).expect("valid wet caloric interval");
        assert!((t - TF).abs() < f64::EPSILON);
        assert!((water - 0.25).abs() < 1e-12);
        assert!((ice - 0.75).abs() < 1e-12);
    }

    #[test]
    fn equal_temperature_conduction_is_zero() {
        let p = parameters();
        let (water, ice, _) = soil_phase(280.0, 20.0, &p, 0).expect("soil phase");
        let conductivity = k_soil(280.0, water, ice, &p, 0).expect("conductivity");
        let face = (280.0 - 280.0) / (p.litter_depth_m / 0.1 + p.soil_depth_m[0] / conductivity);
        assert!(face.abs() < f64::EPSILON);
    }

    fn state(litter_h: f64, soil_h: f64) -> NativeGroundState {
        NativeGroundState {
            litter: NativeGroundLitter {
                liquid: mass(0.0).expect("mass"),
                ice: mass(0.0).expect("mass"),
                enthalpy: energy(litter_h).expect("energy"),
                temperature: temp(TF + litter_h / 3000.0).expect("temperature"),
            },
            soil: vec![NativeGroundSoilLayer {
                total_water: mass(0.0).expect("mass"),
                enthalpy: energy(soil_h).expect("energy"),
                temperature: temp(TF + soil_h / 110_000.0).expect("temperature"),
            }],
        }
    }
    fn zero_receipt() -> NativeGroundReceipt {
        NativeGroundReceipt {
            q_sw: 0.0,
            q_lw: 0.0,
            sensible: 0.0,
            top_conduction: 0.0,
            internal_conduction: vec![],
            top_litter_debit: 0.0,
            top_soil_credit: 0.0,
            internal_owner_debits: vec![],
            internal_receiver_credits: vec![],
            soil_melt: vec![0.0],
            soil_freeze: vec![0.0],
            ledger: NativeGroundLedger::default(),
            accepted_steps: 1,
        }
    }

    fn boundary() -> NativeGroundBoundary {
        NativeGroundBoundary {
            provider_id: "test".into(),
            area_id: "tile".into(),
            pai: 0.0,
            canopy_provider_id: None,
            pressure_pa: 101_325.0,
            wind_m_s: 2.0,
            reference_height_m: 2.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.1,
            ground_roughness_m: 0.01,
            vis_albedo: 0.2,
            nir_albedo: 0.2,
            emissivity: 0.96,
            neutral: true,
        }
    }

    fn forcing(t: f64, q: f64) -> NativeGroundForcing {
        NativeGroundForcing {
            boundary_temperature: temp(t).expect("temperature"),
            specific_humidity_kg_kg: q,
            sw_direct_vis_w_m2: 0.0,
            sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0,
            sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: SIGMA * t.powi(4),
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            terminal_packet: false,
        }
    }

    #[test]
    fn finite_dry_first_interval_overshoot_is_thermal_support_before_inversion() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        assert!(matches!(
            elementary(&state(0.0, 0.0), &parameters(), &boundary(), &f, 1.0),
            Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Litter,
                ThermalBoundary::Upper
            ))
        ));
    }

    #[test]
    fn thermal_support_routes_coarse_fine_and_localization_without_events() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        let pre = state(0.0, 0.0);
        assert!(matches!(
            trial(&pre, &parameters(), &boundary(), &f, 1.0),
            TrialOutcome::ThermalSupportLimited(ThermalOwner::Litter, ThermalBoundary::Upper)
        ));
        assert!(matches!(
            fine_probe(&pre, &parameters(), &boundary(), &f, 1.0),
            Ok(FineOutcome::ThermalSupportLimited(
                ThermalOwner::Litter,
                ThermalBoundary::Upper
            ))
        ));
        assert!(matches!(
            localize_boundary(&pre, &parameters(), &boundary(), &f, 1.0),
            Ok(Localized::ThermalSupportLimited)
        ));
    }

    #[test]
    fn thermal_support_scans_all_candidates_before_classification() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e308;
        assert!(matches!(
            elementary(&state(0.0, 0.0), &parameters(), &boundary(), &f, 1.0e308),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn later_soil_bound_arithmetic_precedes_early_litter_thermal_support() {
        let mut p = three_layer_parameters();
        p.soil_solid_heat_capacity_j_m3_k[2] = 1.0e308;
        let mut pre = state(0.0, 0.0);
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        assert!(matches!(
            elementary(&pre, &p, &boundary(), &f, 1.0),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn later_soil_bound_arithmetic_precedes_withdrawal_support() {
        let mut p = three_layer_parameters();
        p.litter_depth_m = 1e-9;
        p.soil_solid_heat_capacity_j_m3_k[2] = 1.0e308;
        let mut pre = state(0.0, 0.0);
        pre.litter = NativeGroundLitter {
            liquid: mass(1e-8).expect("mass"),
            ice: mass(0.0).expect("mass"),
            enthalpy: energy(LF * 1e-8).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        };
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        assert!(matches!(
            elementary(&pre, &p, &boundary(), &forcing(TF, 0.0), 1.0),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn protocol_dry_first_interval_completes_with_trace_equivalence() {
        let p = three_layer_parameters();
        let initial = project_native_ground_mass_temperature_seed(
            &p,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(0.0).expect("mass"),
                litter_temperature: temp(283.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![
                    mass(20.0).expect("mass"),
                    mass(40.0).expect("mass"),
                    mass(80.0).expect("mass"),
                ],
                soil_temperature: vec![
                    temp(283.0).expect("temperature"),
                    temp(283.0).expect("temperature"),
                    temp(283.0).expect("temperature"),
                ],
            },
        )
        .expect("protocol seed");
        let mut f = forcing(281.152_240_934_977_44, 0.003);
        f.lw_down_w_m2 = 354.305_532_816_672_1;
        let mut traced = initial.clone();
        let mut trace = Vec::new();
        let traced_receipt = advance_native_ground(
            &mut traced,
            &p,
            &boundary(),
            &f,
            &interval(),
            3600.0,
            Some(&mut trace),
        )
        .expect("protocol first interval");
        let mut plain = initial;
        let plain_receipt =
            advance_native_ground(&mut plain, &p, &boundary(), &f, &interval(), 3600.0, None)
                .expect("untraced protocol first interval");
        assert!(!trace.is_empty());
        assert!(trace.iter().all(|step| step.event_keys.is_empty()));
        assert_eq!(traced, plain);
        assert_eq!(traced_receipt, plain_receipt);
    }

    #[test]
    fn outward_thermal_boundary_tendency_is_hard_and_preserves_state() {
        let p = parameters();
        let mut column = state(3000.0 * (320.0 - TF), 110_000.0 * (320.0 - TF));
        let before = column.clone();
        let mut f = forcing(320.0, 0.0);
        f.sw_direct_vis_w_m2 = 1.0;
        assert!(matches!(
            advance_native_ground(&mut column, &p, &boundary(), &f, &interval(), 1.0, None,),
            Err(NativeGroundError::Numerical(_))
        ));
        assert_eq!(column, before);
    }

    #[test]
    fn cold_three_layer_inverse_requires_width_and_residual() {
        let mut p = parameters();
        p.soil_depth_m = vec![0.1; 3];
        p.soil_porosity = vec![0.45; 3];
        p.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        p.soil_suction_m = vec![0.2; 3];
        p.soil_b = vec![4.0; 3];
        p.soil_solid_k_w_m_k = vec![2.5; 3];
        p.soil_dry_k_w_m_k = vec![0.2; 3];
        for (i, (temperature, water)) in [(268.0, 20.0), (269.0, 40.0), (270.0, 80.0)]
            .iter()
            .enumerate()
        {
            let (_, _, enthalpy) = soil_phase(*temperature, *water, &p, i).expect("seed caloric");
            let (recovered, _, _) = soil_inverse(enthalpy, *water, &p, i).expect("cold inverse");
            assert!((recovered - temperature).abs() <= 1e-10);
        }
    }

    #[test]
    fn poisoned_paired_top_face_fails_before_system_cancellation() {
        let pre = state(0.0, 0.0);
        let post = state(-1.0, 1.0);
        let mut r = zero_receipt();
        r.top_litter_debit = 1.0;
        r.top_soil_credit = -0.5;
        assert!(matches!(
            closure(&pre, &post, &parameters(), &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn equal_and_opposite_owner_error_is_not_hidden_by_system_total() {
        let pre = state(0.0, 0.0);
        let post = state(-1.0, 1.0);
        let mut r = zero_receipt();
        r.top_litter_debit = 0.5;
        r.top_soil_credit = -0.5;
        assert!(matches!(
            closure(&pre, &post, &parameters(), &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn empty_dry_litter_undersaturation_has_zero_vapor_exchange() {
        let s = state(0.0, 0.0);
        let (_, r) = elementary(&s, &parameters(), &boundary(), &forcing(280.0, 0.0), 1.0)
            .expect("elementary");
        assert_eq!(
            (
                r.ledger.liquid_in,
                r.ledger.liquid_out,
                r.ledger.ice_in,
                r.ledger.ice_out
            ),
            (0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn supersaturation_uses_boundary_temperature_for_donor_enthalpy() {
        let mut s = state(0.0, 0.0);
        let surface = TF;
        s.litter = NativeGroundLitter {
            liquid: mass(0.1).expect("mass"),
            ice: mass(0.1).expect("mass"),
            enthalpy: energy(-0.1 * CI * (TF - surface) + 0.1 * (LF + CW * (surface - TF)))
                .expect("energy"),
            temperature: temp(surface).expect("temperature"),
        };
        let b = boundary();
        let tb = 285.0;
        let q = qsat(surface, b.pressure_pa, false).expect("qsat") + 0.001;
        let (_, r) =
            elementary(&s, &parameters(), &b, &forcing(tb, q), 1.0).expect("incoming vapor");
        assert!(r.ledger.liquid_in > 0.0 || r.ledger.ice_in > 0.0);
        let hv = LF + 2.501e6 + CPV * (tb - TF);
        assert!(
            (r.ledger.vapor_energy_in - hv * (r.ledger.liquid_in + r.ledger.ice_in)).abs() < 1e-6
        );
    }

    #[test]
    fn all_layer_cfl_selects_thin_deep_layer() {
        let mut p = parameters();
        p.soil_depth_m.push(1e-6);
        p.soil_porosity.push(0.45);
        p.soil_solid_heat_capacity_j_m3_k.push(2e6);
        p.soil_suction_m.push(0.2);
        p.soil_b.push(4.0);
        p.soil_solid_k_w_m_k.push(2.5);
        p.soil_dry_k_w_m_k.push(0.2);
        let mut s = state(0.0, 0.0);
        s.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        let single = cfl_limit(&state(0.0, 0.0), &parameters()).expect("single CFL");
        let all = cfl_limit(&s, &p).expect("all-layer CFL");
        assert!(all < single);
    }

    #[test]
    fn localizer_replays_fine_chain_for_equilibrium_and_raw_phase_boundaries() {
        let p = parameters();
        let b = boundary();
        let mut crossing = state(-10.0, 0.0);
        crossing.litter = NativeGroundLitter {
            liquid: mass(0.0).expect("mass"),
            ice: mass(0.2).expect("mass"),
            enthalpy: energy(-10.0).expect("energy"),
            temperature: temp(TF - 10.0 / (3000.0 + CI * 0.2)).expect("temperature"),
        };
        let mut warm = forcing(285.0, 0.0);
        warm.lw_down_w_m2 = 1000.0;
        let t = localize_boundary(&crossing, &p, &b, &warm, 10.0).expect("equilibrium root");
        assert!(matches!(t,Localized::Complete(h,_) if h>0.0&&h<10.0));
        let mut thin = p.clone();
        thin.litter_depth_m = 1e-6;
        let mut dry = state(0.0, 0.0);
        dry.litter = NativeGroundLitter {
            liquid: mass(0.0001).expect("mass"),
            ice: mass(0.0).expect("mass"),
            enthalpy: energy(LF * 0.0001 + (0.15 + CW * 0.0001) * (280.0 - TF)).expect("energy"),
            temperature: temp(280.0).expect("temperature"),
        };
        assert!(matches!(
            fine_probe(&dry, &thin, &b, &forcing(280.0, 0.0), 1.0),
            Ok(FineOutcome::WithdrawalSupportLimited(Phase::Liquid))
        ));
    }
    fn interval() -> NativeGroundInterval {
        NativeGroundInterval {
            interval_id: 1,
            provider_id: "test".into(),
            area_id: "tile".into(),
        }
    }
    #[test]
    fn advance_localizes_one_real_melt_start_and_completes_support() {
        let p = parameters();
        let b = boundary();
        let mut initial = state(-10.0, 0.0);
        initial.litter = NativeGroundLitter {
            liquid: mass(0.0).expect("mass"),
            ice: mass(0.2).expect("mass"),
            enthalpy: energy(-10.0).expect("energy"),
            temperature: temp(TF - 10.0 / (3000.0 + CI * 0.2)).expect("temperature"),
        };
        let mut f = forcing(285.0, 0.0);
        f.lw_down_w_m2 = 1000.0;
        let mut traced = initial.clone();
        let mut steps = Vec::new();
        let receipt =
            advance_native_ground(&mut traced, &p, &b, &f, &interval(), 1.0, Some(&mut steps))
                .expect("full event interval");
        let mut plain = initial;
        let plain_receipt = advance_native_ground(&mut plain, &p, &b, &f, &interval(), 1.0, None)
            .expect("untraced interval");
        assert_eq!(traced, plain);
        assert_eq!(receipt, plain_receipt);
        let events: Vec<_> = steps
            .iter()
            .filter(|x| {
                x.event_keys
                    .contains(&NativeGroundEventKey::LitterFreezeTransition)
            })
            .collect();
        assert_eq!(events.len(), 1, "one physical ice-to-mixed transition");
        let time = events[0].event_time_s.expect("absolute event time");
        assert!((0.004..0.02).contains(&time), "event time {time}");
        assert!((steps.iter().map(|x| x.dt_s).sum::<f64>() - 1.0).abs() < 1e-12);
        assert!(traced.litter.liquid.as_kg_m2() > 0.0);
        assert!(steps.len() < 100);
        for step in &steps {
            closure(&step.pre, &step.post, &p, &step.receipt).expect("per-half closure");
        }
    }
    #[test]
    fn zero_start_stationary_dry_ground_has_no_zero_time_event_loop() {
        let mut column = state(0.0, 0.0);
        let initial = column.clone();
        let mut steps = Vec::new();
        advance_native_ground(
            &mut column,
            &parameters(),
            &boundary(),
            &forcing(TF, 0.0),
            &interval(),
            3600.0,
            Some(&mut steps),
        )
        .expect("complete stationary hour");
        assert_eq!(column, initial);
        assert!(
            steps
                .iter()
                .all(|x| x.event_keys.is_empty() && x.dt_s > 0.0)
        );
        assert!((steps.iter().map(|x| x.dt_s).sum::<f64>() - 3600.0).abs() < f64::EPSILON);
    }
    #[test]
    fn simultaneous_soil_crossings_retain_each_layer_identity() {
        let mut p = parameters();
        p.soil_depth_m.push(0.1);
        p.soil_porosity.push(0.45);
        p.soil_solid_heat_capacity_j_m3_k.push(2e6);
        p.soil_suction_m.push(0.2);
        p.soil_b.push(4.0);
        p.soil_solid_k_w_m_k.push(2.5);
        p.soil_dry_k_w_m_k.push(0.2);
        let mut pre = state(0.0, -110.0);
        pre.soil.push(pre.soil[0].clone());
        let mut post = state(0.0, 110.0);
        post.soil.push(post.soil[0].clone());
        assert_eq!(
            event_keys(&pre, &post, &p),
            vec![
                NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
                NativeGroundEventKey::SoilFreezeTransition { layer: 1 }
            ]
        );
    }

    #[test]
    fn aggregate_face_and_soil_mass_poison_are_rejected() {
        let p = parameters();
        let pre = state(0.0, 0.0);
        let mut post = pre.clone();
        let mut r = zero_receipt();
        r.top_litter_debit = 1.0;
        r.top_soil_credit = -1.0;
        r.internal_owner_debits = vec![1.0];
        r.internal_receiver_credits = vec![-0.5];
        assert!(matches!(
            closure(&pre, &post, &p, &r),
            Err(NativeGroundError::Conservation(_))
        ));
        post.soil[0].total_water = mass(1.0).expect("mass");
        let r = zero_receipt();
        assert!(matches!(
            closure(&pre, &post, &p, &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn invalid_pretrial_state_fails_before_mutation() {
        let mut column = state(0.0, 0.0);
        let before = column.clone();
        column.soil[0].enthalpy = energy(1.0).expect("energy");
        assert!(matches!(
            advance_native_ground(
                &mut column,
                &parameters(),
                &boundary(),
                &forcing(TF, 0.0),
                &interval(),
                1.0,
                None
            ),
            Err(NativeGroundError::Invalid(_))
        ));
        assert!((column.soil[0].enthalpy.as_j_m2() - 1.0).abs() < f64::EPSILON);
        assert_eq!(before.litter, before.litter);
    }

    #[test]
    fn mixed_freezing_vapor_ledger_keeps_opposing_phase_energy_gross() {
        let p = parameters();
        let b = boundary();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let water = cap - 0.000_100_001;
        let ice = 0.0001;
        let mut pre = state(0.0, 0.0);
        pre.litter = NativeGroundLitter {
            liquid: mass(water).expect("mass"),
            ice: mass(ice).expect("mass"),
            enthalpy: energy(LF * water).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        };
        let qi = qsat(TF, b.pressure_pa, true).expect("ice qsat");
        let ql = qsat(TF, b.pressure_pa, false).expect("liquid qsat");
        assert!(qi < ql);
        let q_between = qi + 0.99 * (ql - qi);
        let (post, r) =
            elementary(&pre, &p, &b, &forcing(280.0, q_between), 1e-6).expect("mixed phase step");
        assert!(
            (r.ledger.liquid_out > 0.0 && r.ledger.ice_in > 0.0)
                || (r.ledger.ice_out > 0.0 && r.ledger.liquid_in > 0.0)
        );
        assert!(r.ledger.vapor_energy_in > 0.0 && r.ledger.vapor_energy_out > 0.0);
        assert!(
            (r.ledger.vapor_energy_in - r.ledger.liquid_energy_in - r.ledger.ice_energy_in).abs()
                < 1e-6
        );
        assert!(
            (r.ledger.vapor_energy_out - r.ledger.liquid_energy_out - r.ledger.ice_energy_out)
                .abs()
                < 1e-6
        );
        closure(&pre, &post, &p, &r).expect("gross mixed-phase closure");
    }

    #[test]
    fn lte_rejects_soil_phase_difference_when_total_water_and_enthalpy_match() {
        let p = parameters();
        let mut coarse = state(0.0, 0.0);
        let mut fine = coarse.clone();
        coarse.soil[0].total_water = mass(40.0).expect("mass");
        fine.soil[0].total_water = mass(40.0).expect("mass");
        coarse.soil[0].temperature = temp(TF).expect("temperature");
        fine.soil[0].temperature = temp(270.0).expect("temperature");
        let receipt = zero_receipt();
        assert!(
            lte(
                &coarse,
                &fine,
                &p,
                &receipt,
                &receipt,
                NativeGroundNumericalProfile::practical(),
            )
            .expect("phase projection")
                > 1.0
        );
    }

    #[test]
    fn extreme_finite_flux_input_is_guard_failure_before_support_retries() {
        let mut b = boundary();
        b.pressure_pa = 1e308;
        b.wind_m_s = 1e100;
        assert!(matches!(
            elementary(&state(0.0, 0.0), &parameters(), &b, &forcing(TF, 0.0), 1.0),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn mass_temperature_seed_and_phase_projection_use_canonical_calorics() {
        let p = parameters();
        let seeded = project_native_ground_mass_temperature_seed(
            &p,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(0.2).expect("mass"),
                litter_temperature: temp(280.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![mass(20.0).expect("mass")],
                soil_temperature: vec![temp(270.0).expect("temperature")],
            },
        )
        .expect("seed");
        let phase = project_native_ground_soil_phases(&seeded, &p).expect("phase");
        assert_eq!(phase.len(), 1);
        assert!((phase[0].liquid.as_kg_m2() + phase[0].ice.as_kg_m2() - 20.0).abs() < 1e-9);
        assert!(seeded.litter.liquid.as_kg_m2() > 0.0);
    }

    #[test]
    fn finite_subnormal_wind_underflow_is_numerical_not_unsupported() {
        let mut b = boundary();
        b.wind_m_s = f64::from_bits(1);
        assert!(matches!(
            conductance(&b),
            Err(NativeGroundError::Numerical(_))
        ));
    }

    #[test]
    fn external_canopy_provenance_is_required_and_uses_real_boundary() {
        let mut column = state(0.0, 0.0);
        let before = column.clone();
        let mut b = boundary();
        b.pai = 1.0;
        assert!(matches!(
            advance_native_ground(
                &mut column,
                &parameters(),
                &b,
                &forcing(280.0, 0.0),
                &interval(),
                1.0,
                None
            ),
            Err(NativeGroundError::Unsupported(_))
        ));
        assert_eq!(column, before);
        b.canopy_provider_id = Some("external-canopy".into());
        let receipt = advance_native_ground(
            &mut column,
            &parameters(),
            &b,
            &forcing(280.0, 0.0),
            &interval(),
            1.0,
            None,
        )
        .expect("external canopy boundary");
        assert!(receipt.ledger.liquid_in >= 0.0 && receipt.ledger.liquid_out >= 0.0);
        assert_ne!(column, before);
    }
}
