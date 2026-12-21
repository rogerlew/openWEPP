//! Contract-derived, test-gated planning arithmetic for native PMET v13.
//!
//! This is deliberately neither a Direct transaction nor an admission boundary:
//! callers must provide already-qualified source hydraulic stages and atmospheric
//! inputs.  It cannot manufacture receipts, caloric closure, or provenance.

use std::fmt;

use openwepp_unit_boundary::{AreaMass, WaterDepthMeters};

use crate::constants::{
    WB11_ZERO_THRESHOLD, WB17_PLTOL_MAX, WB17_PLTOL_MIN, WB17_SWU_UB, WB17_SWU_UOB,
};

const LIQUID_WATER_DENSITY_KG_M3: f64 = 1000.0;
const ICE_DENSITY_KG_M3: f64 = 917.0;
const TINY_UPTAKE_M: f64 = 1.0e-10;

#[derive(Debug, Clone, PartialEq)]
pub enum NativePmetError {
    NonFinite {
        field: &'static str,
    },
    Domain {
        field: &'static str,
    },
    Geometry {
        field: &'static str,
    },
    Arithmetic {
        field: &'static str,
    },
    Stage {
        expected: &'static str,
        actual: &'static str,
    },
    Identity {
        expected: u64,
        actual: u64,
    },
}

impl fmt::Display for NativePmetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "native PMET planning error: {self:?}")
    }
}

impl std::error::Error for NativePmetError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NativePmetLayer {
    liquid: AreaMass,
    ice: AreaMass,
    depth: WaterDepthMeters,
    porosity: f64,
    residual: WaterDepthMeters,
    field_capacity: WaterDepthMeters,
    upper_limit: WaterDepthMeters,
}

impl NativePmetLayer {
    pub(crate) fn new(
        liquid: AreaMass,
        ice: AreaMass,
        depth: WaterDepthMeters,
        porosity: f64,
        residual: WaterDepthMeters,
        field_capacity: WaterDepthMeters,
    ) -> Result<Self, NativePmetError> {
        finite("porosity", porosity)?;
        if depth.as_meters() <= 0.0 || !(0.0 < porosity && porosity < 1.0) {
            return Err(NativePmetError::Domain {
                field: "layer geometry",
            });
        }
        let upper_limit_m = subtract(
            "UL0",
            multiply("pore volume", porosity, depth.as_meters())?,
            residual.as_meters(),
        )?;
        if upper_limit_m < 0.0
            || field_capacity.as_meters() > upper_limit_m
            || residual.as_meters() > depth.as_meters()
        {
            return Err(NativePmetError::Domain {
                field: "layer thresholds",
            });
        }
        let upper_limit = WaterDepthMeters::try_new(upper_limit_m)
            .map_err(|_| NativePmetError::Domain { field: "UL0" })?;
        Ok(Self {
            liquid,
            ice,
            depth,
            porosity,
            residual,
            field_capacity,
            upper_limit,
        })
    }
}

/// Fixed source references plus the only mutable v13 planning coordinate, `s`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AnchoredHydraulicView {
    layers: Vec<NativePmetLayer>,
    anchors_m: Vec<f64>,
    field_capacity_anchors_m: Vec<f64>,
    upper_limit_anchors_m: Vec<f64>,
    scratch_m: Vec<f64>,
    pore_caps_m: Vec<f64>,
    upward_edges_m: Vec<f64>,
    top_saturation_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RootInputs {
    root_depth_m: f64,
    lai: f64,
    management_pltol: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct RootDomain {
    actual_mm: f64,
    total_available_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PmetDemand {
    eto_mm_day: f64,
    kcb_adjusted: f64,
    rawp: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SwuProposal {
    view: AnchoredHydraulicView,
    uptake_m: Vec<f64>,
    audit_layers: Vec<NativePmetLayerUptakeAudit>,
    ep_m: f64,
    ws: f64,
}

/// Read-only selected results retained by the sealed plan.  These are source
/// planning outputs, not a second calculation for Direct audit publication.
#[derive(Debug, Clone, PartialEq)]
pub struct NativePmetSealedAudit {
    pub(crate) hour: u8,
    pub(crate) demand_branch: &'static str,
    pub(crate) demand_m: f64,
    pub(crate) root_depth_m: Option<f64>,
    pub(crate) lai: Option<f64>,
    pub(crate) management_pltol: Option<f64>,
    pub(crate) eto_mm_day: Option<f64>,
    pub(crate) kcb_adjusted: Option<f64>,
    pub(crate) rawp: Option<f64>,
    pub(crate) ep_m: Option<f64>,
    pub(crate) ws: Option<f64>,
    pub(crate) uptake: Vec<NativePmetLayerUptakeAudit>,
}

/// Immutable hour-24 SWU operands and outcome retained from the one actual
/// proposal.  This is audit custody, never a second uptake calculation.
#[derive(Debug, Clone, PartialEq)]
pub struct NativePmetLayerUptakeAudit {
    pub layer_index: usize,
    pub root_overlap_m: f64,
    pub pre_liquid_kg_m2: f64,
    pub pre_ice_kg_m2: f64,
    pub residual_water_m: f64,
    pub field_capacity_m: f64,
    pub upper_limit_m: f64,
    pub potential_uptake_m: f64,
    pub actual_uptake_m: f64,
}

impl NativePmetSealedAudit {
    #[must_use]
    pub const fn hour(&self) -> u8 {
        self.hour
    }
    #[must_use]
    pub const fn demand_m(&self) -> f64 {
        self.demand_m
    }
    #[must_use]
    pub const fn root_depth_m(&self) -> Option<f64> {
        self.root_depth_m
    }
    #[must_use]
    pub const fn lai(&self) -> Option<f64> {
        self.lai
    }
    #[must_use]
    pub const fn management_pltol(&self) -> Option<f64> {
        self.management_pltol
    }
    #[must_use]
    pub const fn eto_mm_day(&self) -> Option<f64> {
        self.eto_mm_day
    }
    #[must_use]
    pub const fn kcb_adjusted(&self) -> Option<f64> {
        self.kcb_adjusted
    }
    #[must_use]
    pub const fn rawp(&self) -> Option<f64> {
        self.rawp
    }
    #[must_use]
    pub const fn ep_m(&self) -> Option<f64> {
        self.ep_m
    }
    #[must_use]
    pub const fn water_stress(&self) -> Option<f64> {
        self.ws
    }
    #[must_use]
    pub fn uptake(&self) -> &[NativePmetLayerUptakeAudit] {
        &self.uptake
    }
}

impl NativePmetLayerUptakeAudit {
    #[must_use]
    pub const fn layer_index(&self) -> usize {
        self.layer_index
    }
    #[must_use]
    pub const fn root_overlap_m(&self) -> f64 {
        self.root_overlap_m
    }
    #[must_use]
    pub const fn pre_liquid_kg_m2(&self) -> f64 {
        self.pre_liquid_kg_m2
    }
    #[must_use]
    pub const fn pre_ice_kg_m2(&self) -> f64 {
        self.pre_ice_kg_m2
    }
    #[must_use]
    pub const fn residual_water_m(&self) -> f64 {
        self.residual_water_m
    }
    #[must_use]
    pub const fn field_capacity_m(&self) -> f64 {
        self.field_capacity_m
    }
    #[must_use]
    pub const fn upper_limit_m(&self) -> f64 {
        self.upper_limit_m
    }
    #[must_use]
    pub const fn potential_uptake_m(&self) -> f64 {
        self.potential_uptake_m
    }
    #[must_use]
    pub const fn actual_uptake_m(&self) -> f64 {
        self.actual_uptake_m
    }
}

/// Caller-supplied immutable identity for one hourly hydraulic proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativePmetPlanId(pub(crate) u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativePmetStage {
    Anchored,
    DemandBound,
    Capped,
    Drained,
    Saturated,
    RootWithdrawn,
    Sealed,
}

impl NativePmetStage {
    fn name(self) -> &'static str {
        match self {
            Self::Anchored => "anchored",
            Self::DemandBound => "demand-bound",
            Self::Capped => "capped",
            Self::Drained => "drained",
            Self::Saturated => "saturated",
            Self::RootWithdrawn => "root-withdrawn",
            Self::Sealed => "sealed",
        }
    }
}

/// Checked, immutable proposal chronology.  It intentionally does not model
/// Direct receipt custody or committed replay; those are external boundaries.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativePmetPlan {
    identity: NativePmetPlanId,
    hour: u8,
    stage: NativePmetStage,
    view: AnchoredHydraulicView,
    demand_m: Option<f64>,
    demand_audit: Option<NativePmetSealedAudit>,
    root: Option<RootInputs>,
    swu: Option<SwuProposal>,
}

/// The checked anchor and its read-only source views.  The vectors are owned
/// by this result so callers cannot observe or mutate a plan's working view
/// through an alias.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativePmetAnchorProjection {
    pub(crate) plan: NativePmetPlan,
    pub(crate) anchored_scratch_m: Vec<f64>,
    pub(crate) anchored_field_capacity_m: Vec<f64>,
    pub(crate) anchored_upper_limit_m: Vec<f64>,
    pub(crate) anchored_residual_m: Vec<f64>,
    /// Ice pore-volume depth (`I / 917`), used only by the impedance law.
    pub(crate) anchored_ice_pore_depth_m: Vec<f64>,
    /// Ice mass-equivalent water depth (`I / 1000`), used by Direct storage.
    pub(crate) anchored_ice_mass_m: Vec<f64>,
}

/// Build the native hydraulic anchor from the actual post-thermal phase
/// snapshot and already-qualified Direct layer operands.
pub(crate) fn anchor_native_pmet(
    identity: NativePmetPlanId,
    hour: u8,
    phases: &[crate::NativeGroundSoilPhase],
    depths_m: &[f64],
    porosities: &[f64],
    residuals_m: &[f64],
    field_capacities_m: &[f64],
) -> Result<NativePmetAnchorProjection, NativePmetError> {
    let count = phases.len();
    if count == 0
        || depths_m.len() != count
        || porosities.len() != count
        || residuals_m.len() != count
        || field_capacities_m.len() != count
    {
        return Err(NativePmetError::Geometry {
            field: "native PMET layer operands",
        });
    }
    let mut layers = Vec::with_capacity(count);
    for index in 0..count {
        let phase = &phases[index];
        layers.push(NativePmetLayer::new(
            phase.liquid,
            phase.ice,
            WaterDepthMeters::try_new(depths_m[index])
                .map_err(|_| NativePmetError::Domain { field: "depth" })?,
            porosities[index],
            WaterDepthMeters::try_new(residuals_m[index])
                .map_err(|_| NativePmetError::Domain { field: "R0" })?,
            WaterDepthMeters::try_new(field_capacities_m[index])
                .map_err(|_| NativePmetError::Domain { field: "FC0" })?,
        )?);
    }
    let plan = NativePmetPlan::anchor(identity, hour, &layers)?;
    Ok(NativePmetAnchorProjection {
        anchored_scratch_m: plan.anchored_scratch_m(identity)?.to_vec(),
        anchored_field_capacity_m: plan.anchored_field_capacity_m(identity)?.to_vec(),
        anchored_upper_limit_m: plan.anchored_upper_limit_m(identity)?.to_vec(),
        anchored_residual_m: plan.anchored_residual_m(identity)?.clone(),
        anchored_ice_pore_depth_m: plan.anchored_ice_pore_depth_m(identity)?,
        anchored_ice_mass_m: plan.anchored_ice_mass_m(identity)?,
        plan,
    })
}

impl RootInputs {
    pub(crate) fn new(
        root_depth_m: f64,
        lai: f64,
        management_pltol: Option<f64>,
    ) -> Result<Self, NativePmetError> {
        finite("root_depth_m", root_depth_m)?;
        finite("lai", lai)?;
        if root_depth_m < 0.0 || lai < 0.0 {
            return Err(NativePmetError::Domain {
                field: "root inputs",
            });
        }
        if let Some(value) = management_pltol {
            finite("pltol", value)?;
        }
        Ok(Self {
            root_depth_m,
            lai,
            management_pltol,
        })
    }
}

impl PmetDemand {
    /// `ET_o` and `Kcbadj` are already-computed source atmospheric operands.
    pub(crate) fn already_adjusted(
        eto_mm_day: f64,
        kcb_adjusted: f64,
        rawp: f64,
    ) -> Result<Self, NativePmetError> {
        finite("ET_o_mm_day", eto_mm_day)?;
        finite("Kcbadj", kcb_adjusted)?;
        finite("rawp", rawp)?;
        Ok(Self {
            eto_mm_day,
            kcb_adjusted,
            rawp,
        })
    }
}

impl NativePmetPlan {
    pub(crate) fn hour(&self) -> u8 {
        self.hour
    }

    pub(crate) fn anchored_scratch_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        Ok(self.view.scratch_m())
    }

    pub(crate) fn anchored_field_capacity_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        Ok(self.view.field_capacity_anchors_m())
    }

    pub(crate) fn anchored_upper_limit_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        Ok(self.view.upper_limit_anchors_m())
    }

    pub(crate) fn anchored_residual_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        Ok(self.view.residual_m())
    }

    pub(crate) fn anchored_ice_pore_depth_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        self.view.ice_m()
    }

    pub(crate) fn anchored_ice_mass_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        self.view.ice_mass_m()
    }

    pub(crate) fn capped_scratch_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        Ok(self.view.scratch_m())
    }

    pub(crate) fn capped_field_capacity_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        Ok(self.view.field_capacity_anchors_m())
    }

    pub(crate) fn capped_upper_limit_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        Ok(self.view.upper_limit_anchors_m())
    }

    pub(crate) fn capped_residual_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        Ok(self.view.residual_m())
    }

    /// Direct `I / 917` pore-volume depth for the native conductivity law.
    pub(crate) fn capped_ice_pore_depth_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        self.view.ice_m()
    }

    pub(crate) fn capped_ice_mass_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Vec<f64>, NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        self.view.ice_mass_m()
    }

    /// Returns the sealed hydraulic scratch stores.  Keeping this accessor
    /// checked prevents a Direct caller from observing a provisional plan.
    pub(crate) fn sealed_scratch_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Sealed)?;
        Ok(self.view.scratch_m())
    }

    /// Original native-depth storage after drainage/lateral/top saturation and
    /// before the optional hour-24 root withdrawal.
    pub(crate) fn saturated_scratch_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Saturated)?;
        Ok(self.view.scratch_m())
    }

    pub(crate) fn capped_upward_edges_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<&[f64], NativePmetError> {
        self.require(identity, NativePmetStage::Capped)?;
        Ok(self.view.upward_edges_m())
    }

    pub(crate) fn sealed_top_saturation_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<f64, NativePmetError> {
        self.require(identity, NativePmetStage::Sealed)?;
        Ok(self.view.top_saturation_m())
    }

    pub(crate) fn sealed_root_uptake_m(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Option<&[f64]>, NativePmetError> {
        self.require(identity, NativePmetStage::Sealed)?;
        Ok(self.swu.as_ref().map(|swu| swu.uptake_m.as_slice()))
    }

    pub(crate) fn sealed_audit(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<NativePmetSealedAudit, NativePmetError> {
        self.require(identity, NativePmetStage::Sealed)?;
        self.demand_audit.clone().ok_or(NativePmetError::Stage {
            expected: "selected demand",
            actual: "missing",
        })
    }

    pub(crate) fn anchor(
        identity: NativePmetPlanId,
        hour: u8,
        layers: &[NativePmetLayer],
    ) -> Result<Self, NativePmetError> {
        if !(1..=24).contains(&hour) {
            return Err(NativePmetError::Domain { field: "hour" });
        }
        Ok(Self {
            identity,
            hour,
            stage: NativePmetStage::Anchored,
            view: AnchoredHydraulicView::from_layers(layers)?,
            demand_m: None,
            demand_audit: None,
            root: None,
            swu: None,
        })
    }

    fn require(
        &self,
        identity: NativePmetPlanId,
        stage: NativePmetStage,
    ) -> Result<(), NativePmetError> {
        if identity != self.identity {
            return Err(NativePmetError::Identity {
                expected: self.identity.0,
                actual: identity.0,
            });
        }
        if self.stage != stage {
            return Err(NativePmetError::Stage {
                expected: stage.name(),
                actual: self.stage.name(),
            });
        }
        Ok(())
    }

    pub(crate) fn ingress_credit(
        &self,
        identity: NativePmetPlanId,
        layer: usize,
        amount_m: f64,
    ) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        let mut next = self.clone();
        next.view = self.view.propose_credit(layer, amount_m)?;
        Ok(next)
    }

    pub(crate) fn percolation_debit(
        &self,
        identity: NativePmetPlanId,
        layer: usize,
        amount_m: f64,
    ) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        let mut next = self.clone();
        next.view = self.view.propose_debit(layer, amount_m)?;
        Ok(next)
    }

    pub(crate) fn bind_pmet_demand(
        &self,
        identity: NativePmetPlanId,
        root: RootInputs,
        demand: PmetDemand,
    ) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        if self.hour != 24 {
            return Err(NativePmetError::Stage {
                expected: "hour-24 demand",
                actual: "other hour",
            });
        }
        let mut next = self.clone();
        let demand_m = self.view.pmet_demand(&root, demand)?;
        next.demand_m = Some(demand_m);
        next.demand_audit = Some(NativePmetSealedAudit {
            hour: self.hour,
            demand_branch: "pmet",
            demand_m,
            root_depth_m: Some(root.root_depth_m),
            lai: Some(root.lai),
            management_pltol: root.management_pltol,
            eto_mm_day: Some(demand.eto_mm_day),
            kcb_adjusted: Some(demand.kcb_adjusted),
            rawp: Some(demand.rawp),
            ep_m: None,
            ws: None,
            uptake: Vec::new(),
        });
        next.root = Some(root);
        next.stage = NativePmetStage::DemandBound;
        Ok(next)
    }

    pub(crate) fn bind_pt_demand(
        &self,
        identity: NativePmetPlanId,
        root: RootInputs,
        eu_m: f64,
    ) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        if self.hour != 24 {
            return Err(NativePmetError::Stage {
                expected: "hour-24 demand",
                actual: "other hour",
            });
        }
        let mut next = self.clone();
        let demand_m = AnchoredHydraulicView::pt_demand(&root, eu_m)?;
        next.demand_m = Some(demand_m);
        next.demand_audit = Some(NativePmetSealedAudit {
            hour: self.hour,
            demand_branch: "pt",
            demand_m,
            root_depth_m: Some(root.root_depth_m),
            lai: Some(root.lai),
            management_pltol: root.management_pltol,
            eto_mm_day: None,
            kcb_adjusted: None,
            rawp: None,
            ep_m: None,
            ws: None,
            uptake: Vec::new(),
        });
        next.root = Some(root);
        next.stage = NativePmetStage::DemandBound;
        Ok(next)
    }

    pub(crate) fn bind_no_demand(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Anchored)?;
        if self.hour == 24 {
            return Err(NativePmetError::Stage {
                expected: "hour-24 selected demand",
                actual: "no demand",
            });
        }
        let mut next = self.clone();
        next.demand_m = Some(0.0);
        next.demand_audit = Some(NativePmetSealedAudit {
            hour: self.hour,
            demand_branch: "none",
            demand_m: 0.0,
            root_depth_m: None,
            lai: None,
            management_pltol: None,
            eto_mm_day: None,
            kcb_adjusted: None,
            rawp: None,
            ep_m: None,
            ws: None,
            uptake: Vec::new(),
        });
        next.stage = NativePmetStage::DemandBound;
        Ok(next)
    }

    pub(crate) fn pore_cap(&self, identity: NativePmetPlanId) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::DemandBound)?;
        let mut next = self.clone();
        next.view = self.view.propose_pore_cap()?;
        next.stage = NativePmetStage::Capped;
        Ok(next)
    }

    pub(crate) fn drainage_debit(
        &self,
        identity: NativePmetPlanId,
        layer: usize,
        amount_m: f64,
    ) -> Result<Self, NativePmetError> {
        if identity != self.identity {
            return Err(NativePmetError::Identity {
                expected: self.identity.0,
                actual: identity.0,
            });
        }
        if !matches!(
            self.stage,
            NativePmetStage::Capped | NativePmetStage::Drained
        ) {
            return Err(NativePmetError::Stage {
                expected: "capped/drained",
                actual: self.stage.name(),
            });
        }
        let mut next = self.clone();
        next.view = self.view.propose_debit(layer, amount_m)?;
        next.stage = NativePmetStage::Drained;
        Ok(next)
    }

    pub(crate) fn top_saturation(
        &self,
        identity: NativePmetPlanId,
    ) -> Result<Self, NativePmetError> {
        if identity != self.identity {
            return Err(NativePmetError::Identity {
                expected: self.identity.0,
                actual: identity.0,
            });
        }
        if !matches!(
            self.stage,
            NativePmetStage::Capped | NativePmetStage::Drained
        ) {
            return Err(NativePmetError::Stage {
                expected: "capped/drained",
                actual: self.stage.name(),
            });
        }
        let mut next = self.clone();
        next.view = self.view.propose_top_saturation()?;
        next.stage = NativePmetStage::Saturated;
        Ok(next)
    }

    pub(crate) fn swu(&self, identity: NativePmetPlanId) -> Result<Self, NativePmetError> {
        self.require(identity, NativePmetStage::Saturated)?;
        if self.hour != 24 {
            return Err(NativePmetError::Stage {
                expected: "hour-24 root withdrawal",
                actual: "other hour",
            });
        }
        let (Some(root), Some(demand_m)) = (self.root, self.demand_m) else {
            return Err(NativePmetError::Stage {
                expected: "bound demand/root",
                actual: "missing",
            });
        };
        let swu = self.view.propose_swu(&root, demand_m)?;
        let mut next = self.clone();
        next.view = swu.view.clone();
        next.swu = Some(swu);
        if let Some(audit) = &mut next.demand_audit {
            let swu = next.swu.as_ref().ok_or(NativePmetError::Stage {
                expected: "SWU result",
                actual: "missing",
            })?;
            audit.ep_m = Some(swu.ep_m);
            audit.ws = Some(swu.ws);
            audit.uptake.clone_from(&swu.audit_layers);
        }
        next.stage = NativePmetStage::RootWithdrawn;
        Ok(next)
    }

    pub(crate) fn seal(&self, identity: NativePmetPlanId) -> Result<Self, NativePmetError> {
        if identity != self.identity {
            return Err(NativePmetError::Identity {
                expected: self.identity.0,
                actual: identity.0,
            });
        }
        let expected = if self.hour == 24 {
            NativePmetStage::RootWithdrawn
        } else {
            NativePmetStage::Saturated
        };
        self.require(identity, expected)?;
        let mut next = self.clone();
        next.stage = NativePmetStage::Sealed;
        Ok(next)
    }
}

impl AnchoredHydraulicView {
    fn from_layers(layers: &[NativePmetLayer]) -> Result<Self, NativePmetError> {
        if layers.is_empty() {
            return Err(NativePmetError::Geometry { field: "layers" });
        }
        let mut anchors_m = Vec::with_capacity(layers.len());
        let mut field_capacity_anchors_m = Vec::with_capacity(layers.len());
        let mut upper_limit_anchors_m = Vec::with_capacity(layers.len());
        let mut scratch_m = Vec::with_capacity(layers.len());
        let mut pore_caps_m = Vec::with_capacity(layers.len());
        for layer in layers {
            let liquid_m = divide(
                "liquid mass to depth",
                layer.liquid.as_kg_m2(),
                LIQUID_WATER_DENSITY_KG_M3,
            )?;
            let ice_pore_m = divide(
                "ice mass to pore depth",
                layer.ice.as_kg_m2(),
                ICE_DENSITY_KG_M3,
            )?;
            let capacity_m = subtract(
                "pore capacity",
                multiply("pore volume", layer.porosity, layer.depth.as_meters())?,
                ice_pore_m,
            )?;
            let anchor = liquid_m.min(layer.residual.as_meters());
            if capacity_m < liquid_m || liquid_m < anchor {
                return Err(NativePmetError::Domain {
                    field: "admitted pore/liquid state",
                });
            }
            anchors_m.push(anchor);
            field_capacity_anchors_m.push(add(
                "FCa",
                layer.field_capacity.as_meters(),
                layer.residual.as_meters() - anchor,
            )?);
            upper_limit_anchors_m.push(add(
                "ULa",
                layer.upper_limit.as_meters(),
                layer.residual.as_meters() - anchor,
            )?);
            scratch_m.push(subtract("initial scratch", liquid_m, anchor)?);
            pore_caps_m.push(capacity_m);
        }
        Ok(Self {
            layers: layers.to_vec(),
            anchors_m,
            field_capacity_anchors_m,
            upper_limit_anchors_m,
            scratch_m,
            pore_caps_m,
            upward_edges_m: vec![0.0; layers.len()],
            top_saturation_m: 0.0,
        })
    }

    #[cfg(test)]
    fn anchors_m(&self) -> &[f64] {
        &self.anchors_m
    }

    fn scratch_m(&self) -> &[f64] {
        &self.scratch_m
    }
    fn field_capacity_anchors_m(&self) -> &[f64] {
        &self.field_capacity_anchors_m
    }
    fn upper_limit_anchors_m(&self) -> &[f64] {
        &self.upper_limit_anchors_m
    }
    fn residual_m(&self) -> Vec<f64> {
        // R0 remains on `layers`; hydraulic scratch must receive the actual
        // availability anchor Ra=min(L0,R0), never the immutable threshold.
        self.anchors_m.clone()
    }
    fn ice_m(&self) -> Result<Vec<f64>, NativePmetError> {
        self.layers
            .iter()
            .map(|layer| {
                divide(
                    "ice mass to pore depth",
                    layer.ice.as_kg_m2(),
                    ICE_DENSITY_KG_M3,
                )
            })
            .collect()
    }
    fn ice_mass_m(&self) -> Result<Vec<f64>, NativePmetError> {
        self.layers
            .iter()
            .map(|layer| {
                divide(
                    "ice mass to water depth",
                    layer.ice.as_kg_m2(),
                    LIQUID_WATER_DENSITY_KG_M3,
                )
            })
            .collect()
    }
    fn upward_edges_m(&self) -> &[f64] {
        &self.upward_edges_m
    }
    fn top_saturation_m(&self) -> f64 {
        self.top_saturation_m
    }

    fn liquid_m(&self, index: usize) -> Result<f64, NativePmetError> {
        add(
            "anchored liquid",
            self.anchors_m[index],
            self.scratch_m[index],
        )
    }
    #[cfg(test)]
    fn plant_available_m(&self) -> Result<Vec<f64>, NativePmetError> {
        self.layers
            .iter()
            .enumerate()
            .map(|(index, _)| self.plant_available_at(index))
            .collect()
    }
    fn propose_credit(&self, index: usize, credit_m: f64) -> Result<Self, NativePmetError> {
        self.propose_scratch(index, credit_m, true)
    }
    fn propose_debit(&self, index: usize, debit_m: f64) -> Result<Self, NativePmetError> {
        self.propose_scratch(index, debit_m, false)
    }
    fn propose_scratch(
        &self,
        index: usize,
        amount_m: f64,
        credit: bool,
    ) -> Result<Self, NativePmetError> {
        finite("scratch operation", amount_m)?;
        if amount_m < 0.0 || index >= self.scratch_m.len() {
            return Err(NativePmetError::Domain {
                field: "scratch operation",
            });
        }
        let mut next = self.clone();
        next.scratch_m[index] = if credit {
            add("scratch credit", next.scratch_m[index], amount_m)?
        } else {
            subtract("scratch debit", next.scratch_m[index], amount_m)?
        };
        if next.scratch_m[index] < 0.0 {
            return Err(NativePmetError::Domain {
                field: "scratch debit exceeds store",
            });
        }
        Ok(next)
    }

    fn propose_pore_cap(&self) -> Result<Self, NativePmetError> {
        let mut next = self.clone();
        for index in (1..next.layers.len()).rev() {
            let excess = (next.liquid_m(index)? - next.pore_caps_m[index]).max(0.0);
            next.scratch_m[index] = subtract("pore cap debit", next.scratch_m[index], excess)?;
            if next.scratch_m[index] < 0.0 {
                return Err(NativePmetError::Domain {
                    field: "pore cap scratch",
                });
            }
            next.scratch_m[index - 1] = add("pore cap credit", next.scratch_m[index - 1], excess)?;
            next.upward_edges_m[index] = add("pore cap edge", next.upward_edges_m[index], excess)?;
        }
        Ok(next)
    }

    fn propose_top_saturation(&self) -> Result<Self, NativePmetError> {
        let mut next = self.clone();
        let excess = (next.liquid_m(0)? - next.pore_caps_m[0]).max(0.0);
        next.scratch_m[0] = subtract("top saturation debit", next.scratch_m[0], excess)?;
        if next.scratch_m[0] < 0.0 {
            return Err(NativePmetError::Domain {
                field: "top saturation scratch",
            });
        }
        next.top_saturation_m = add("top saturation edge", next.top_saturation_m, excess)?;
        Ok(next)
    }

    fn root_domain(&self, root: &RootInputs) -> Result<RootDomain, NativePmetError> {
        let effective_root = root_depth(root, &self.layers)?;
        let mut upper = 0.0;
        let mut actual_mm = 0.0;
        let mut total_available_mm = 0.0;
        for (index, layer) in self.layers.iter().enumerate() {
            let lower = add("root layer interface", upper, layer.depth.as_meters())?;
            let overlap = overlap_fraction(upper, lower, effective_root, layer.depth.as_meters())?;
            actual_mm = add(
                "Ar",
                actual_mm,
                multiply(
                    "Ar term",
                    1000.0,
                    multiply("Ar overlap", overlap, self.plant_available_at(index)?)?,
                )?,
            )?;
            total_available_mm = add(
                "TAW",
                total_available_mm,
                multiply(
                    "TAW term",
                    1000.0,
                    multiply("TAW overlap", overlap, layer.field_capacity.as_meters())?,
                )?,
            )?;
            upper = lower;
        }
        Ok(RootDomain {
            actual_mm,
            total_available_mm,
        })
    }

    fn pmet_demand(&self, root: &RootInputs, demand: PmetDemand) -> Result<f64, NativePmetError> {
        if root.root_depth_m <= 0.0 || root.lai <= 0.0 {
            return Ok(0.0);
        }
        let domain = self.root_domain(root)?;
        let kcbcon = multiply(
            "Kcbcon",
            demand.kcb_adjusted,
            1.0 - (-0.45 * root.lai).exp(),
        )?;
        let raw = multiply(
            "RAW",
            add(
                "p_adj",
                demand.rawp,
                multiply(
                    "rawp adjustment",
                    0.04,
                    5.0 - multiply("Kcbadj ET_o", demand.kcb_adjusted, demand.eto_mm_day)?,
                )?,
            )?,
            domain.total_available_mm,
        )?;
        let ks = if domain.total_available_mm - raw <= 0.0
            || domain.total_available_mm - domain.actual_mm <= raw
        {
            1.0
        } else {
            divide("Ks", domain.actual_mm, domain.total_available_mm - raw)?
        };
        Ok(multiply(
            "Etp mm",
            0.001,
            multiply(
                "Etp",
                demand.eto_mm_day,
                multiply("Etp stress", ks, kcbcon)?,
            )?,
        )?
        .max(0.0))
    }

    fn pt_demand(root: &RootInputs, eu_m: f64) -> Result<f64, NativePmetError> {
        finite("Eu_m", eu_m)?;
        if eu_m < 0.0 {
            return Err(NativePmetError::Domain { field: "Eu_m" });
        }
        multiply("PT Etp", eu_m, (root.lai / 3.0).min(1.0))
    }

    fn propose_swu(
        &self,
        root: &RootInputs,
        demand_m: f64,
    ) -> Result<SwuProposal, NativePmetError> {
        finite("SWU demand", demand_m)?;
        if demand_m < 0.0 {
            return Err(NativePmetError::Domain {
                field: "SWU demand",
            });
        }
        let effective_root = root_depth(root, &self.layers)?;
        let mut next = self.clone();
        let mut uptake_m = vec![0.0; self.layers.len()];
        let mut audit_layers = Vec::with_capacity(self.layers.len());
        let mut actual = 0.0;
        let mut upper = 0.0;
        if effective_root > 0.0 && demand_m > 0.0 {
            for (index, layer) in self.layers.iter().enumerate() {
                let lower = add("SWU layer interface", upper, layer.depth.as_meters())?;
                if upper >= effective_root {
                    break;
                }
                let g = lower.min(effective_root);
                let ratio = divide("SWU g/r", g, effective_root)?;
                let exponent = multiply("SWU exponent", -WB17_SWU_UB, ratio)?;
                let b = divide(
                    "SWU B",
                    multiply("SWU numerator", demand_m, 1.0 - exponent.exp())?,
                    WB17_SWU_UOB,
                )?;
                let potential = subtract("SWU prior actual", b, actual)?;
                // This is the canonical hour-24 pre-SWU stage, after the
                // earlier pore-cap/drain/lateral/top stages have updated the
                // working view.  The immutable anchored layer liquid is not
                // the publication prestate.
                let pre_liquid_kg_m2 = next.liquid_m(index)? * LIQUID_WATER_DENSITY_KG_M3;
                let available = next.plant_available_at(index)?;
                let rplant = next.liquid_m(index)?.min(layer.residual.as_meters());
                let ulplant = subtract(
                    "ULplant",
                    multiply("ULplant total", layer.porosity, layer.depth.as_meters())?,
                    rplant,
                )?;
                let factor = stress_factor(root.management_pltol, available, ulplant)?;
                let remaining = subtract("SWU remaining", demand_m, actual)?;
                nonnegative("SWU potential", potential)?;
                nonnegative("SWU available", available)?;
                nonnegative("SWU factor", factor)?;
                nonnegative("SWU remaining", remaining)?;
                let uptake = potential
                    .min(multiply("SWU factor", potential, factor)?)
                    .min(available)
                    .min(remaining);
                nonnegative("SWU uptake", uptake)?;
                if uptake >= TINY_UPTAKE_M {
                    next.scratch_m[index] =
                        subtract("SWU scratch debit", next.scratch_m[index], uptake)?;
                    uptake_m[index] = uptake;
                    actual = add("SWU actual", actual, uptake)?;
                }
                audit_layers.push(NativePmetLayerUptakeAudit {
                    layer_index: index,
                    root_overlap_m: g - upper,
                    pre_liquid_kg_m2,
                    pre_ice_kg_m2: layer.ice.as_kg_m2(),
                    residual_water_m: layer.residual.as_meters(),
                    field_capacity_m: layer.field_capacity.as_meters(),
                    upper_limit_m: layer.upper_limit.as_meters(),
                    potential_uptake_m: potential,
                    actual_uptake_m: uptake_m[index],
                });
                upper = lower;
            }
        }
        // V5 publishes one aligned audit record for every qualified layer.
        // Layers below the root domain are not proposals and therefore retain
        // zero overlap/potential/actual; their working-view prestate is
        // unchanged by SWU.
        while audit_layers.len() < self.layers.len() {
            let index = audit_layers.len();
            let layer = &self.layers[index];
            audit_layers.push(NativePmetLayerUptakeAudit {
                layer_index: index,
                root_overlap_m: 0.0,
                pre_liquid_kg_m2: next.liquid_m(index)? * LIQUID_WATER_DENSITY_KG_M3,
                pre_ice_kg_m2: layer.ice.as_kg_m2(),
                residual_water_m: layer.residual.as_meters(),
                field_capacity_m: layer.field_capacity.as_meters(),
                upper_limit_m: layer.upper_limit.as_meters(),
                potential_uptake_m: 0.0,
                actual_uptake_m: 0.0,
            });
        }
        let ws = if demand_m <= WB11_ZERO_THRESHOLD {
            1.0
        } else {
            divide("Ws", actual, demand_m)?
        };
        Ok(SwuProposal {
            view: next,
            uptake_m,
            audit_layers,
            ep_m: actual,
            ws,
        })
    }

    fn plant_available_at(&self, index: usize) -> Result<f64, NativePmetError> {
        Ok((self.liquid_m(index)? - self.layers[index].residual.as_meters()).max(0.0))
    }
}

fn root_depth(root: &RootInputs, layers: &[NativePmetLayer]) -> Result<f64, NativePmetError> {
    let mut profile = 0.0;
    for layer in layers {
        profile = add("profile depth", profile, layer.depth.as_meters())?;
    }
    Ok(root.root_depth_m.min(profile))
}

fn overlap_fraction(upper: f64, lower: f64, root: f64, depth: f64) -> Result<f64, NativePmetError> {
    divide("root overlap", (lower.min(root) - upper).max(0.0), depth)
}

fn stress_factor(
    pltol: Option<f64>,
    available: f64,
    upper_limit: f64,
) -> Result<f64, NativePmetError> {
    match pltol {
        None => Ok(1.0),
        Some(value) => {
            let normalized =
                if value > 0.0 { value } else { 0.25 }.clamp(WB17_PLTOL_MIN, WB17_PLTOL_MAX);
            let threshold = multiply("pltol threshold", normalized, upper_limit)?;
            if threshold <= 0.0 {
                Ok(1.0)
            } else {
                Ok((available / threshold).min(1.0))
            }
        }
    }
}

fn finite(field: &'static str, value: f64) -> Result<(), NativePmetError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(NativePmetError::NonFinite { field })
    }
}
fn nonnegative(field: &'static str, value: f64) -> Result<(), NativePmetError> {
    finite(field, value)?;
    if value < 0.0 {
        Err(NativePmetError::Domain { field })
    } else {
        Ok(())
    }
}
fn add(field: &'static str, left: f64, right: f64) -> Result<f64, NativePmetError> {
    checked(field, left + right)
}
fn subtract(field: &'static str, left: f64, right: f64) -> Result<f64, NativePmetError> {
    checked(field, left - right)
}
fn multiply(field: &'static str, left: f64, right: f64) -> Result<f64, NativePmetError> {
    checked(field, left * right)
}
fn divide(field: &'static str, left: f64, right: f64) -> Result<f64, NativePmetError> {
    if right == 0.0 {
        Err(NativePmetError::Domain { field })
    } else {
        checked(field, left / right)
    }
}
fn checked(field: &'static str, value: f64) -> Result<f64, NativePmetError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(NativePmetError::Arithmetic { field })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AnchoredHydraulicView, ICE_DENSITY_KG_M3, NativePmetLayer, NativePmetPlan,
        NativePmetPlanId, NativePmetStage, PmetDemand, RootInputs, TINY_UPTAKE_M,
        anchor_native_pmet,
    };
    use openwepp_unit_boundary::{AreaMass, WaterDepthMeters};

    fn layer(
        liquid_kg_m2: f64,
        ice_kg_m2: f64,
        depth_m: f64,
        residual_m: f64,
        fc_m: f64,
    ) -> NativePmetLayer {
        NativePmetLayer::new(
            AreaMass::try_new(liquid_kg_m2).expect("mass"),
            AreaMass::try_new(ice_kg_m2).expect("mass"),
            WaterDepthMeters::try_new(depth_m).expect("depth"),
            0.45,
            WaterDepthMeters::try_new(residual_m).expect("residual"),
            WaterDepthMeters::try_new(fc_m).expect("fc"),
        )
        .expect("test layer")
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }

    #[test]
    fn native_anchor_adapter_preserves_frozen_ice_residual_and_geometry_views() {
        let identity = NativePmetPlanId(77);
        let projection = anchor_native_pmet(
            identity,
            3,
            &[crate::NativeGroundSoilPhase {
                liquid: AreaMass::try_new(20.0).expect("liquid"),
                ice: AreaMass::try_new(10.0).expect("ice"),
            }],
            &[0.2],
            &[0.45],
            &[0.01],
            &[0.02],
        )
        .expect("native anchor");
        close(projection.anchored_scratch_m[0], 0.01);
        close(projection.anchored_field_capacity_m[0], 0.02);
        close(projection.anchored_upper_limit_m[0], 0.08);
        close(projection.anchored_residual_m[0], 0.01);
        close(
            projection.anchored_ice_pore_depth_m[0],
            10.0 / ICE_DENSITY_KG_M3,
        );
        close(projection.anchored_ice_mass_m[0], 0.01);
        assert_eq!(
            projection
                .plan
                .anchored_scratch_m(identity)
                .expect("identity-checked scratch"),
            projection.anchored_scratch_m.as_slice()
        );
        assert!(
            projection
                .plan
                .anchored_scratch_m(NativePmetPlanId(78))
                .is_err()
        );
    }

    #[test]
    fn cap_cascades_lower_to_upper_and_defers_top_return() {
        let mut view = AnchoredHydraulicView::from_layers(&[
            layer(65.0, 18.34, 0.2, 0.01, 0.02),
            layer(68.0, 18.34, 0.2, 0.01, 0.02),
            layer(70.0, 18.34, 0.2, 0.01, 0.02),
        ])
        .expect("admitted source state");
        view = view.propose_credit(2, 0.012).expect("post-ingress scratch");
        view = view.propose_pore_cap().expect("native cap");
        close(view.upward_edges_m()[2], 0.012);
        close(view.upward_edges_m()[1], 0.010);
        close(view.scratch_m()[0], 0.065);
        close(view.scratch_m()[1], 0.060);
        close(view.scratch_m()[2], 0.060);
        view = view.propose_top_saturation().expect("top stage");
        close(view.top_saturation_m(), 0.005);
        for index in 0..3 {
            close(view.anchors_m()[index] + view.scratch_m()[index], 0.070);
        }
    }

    #[test]
    fn anchored_residual_stays_fixed_and_plant_view_is_nonmutating() {
        let mut view =
            AnchoredHydraulicView::from_layers(&[layer(5.0, 0.0, 0.2, 0.01, 0.02)]).expect("state");
        close(view.anchors_m()[0], 0.005);
        view = view.propose_credit(0, 0.003).expect("credit");
        close(view.plant_available_m().expect("view")[0], 0.0);
        view = view.propose_credit(0, 0.004).expect("credit");
        close(view.plant_available_m().expect("view")[0], 0.002);
        close(view.anchors_m()[0], 0.005);
    }

    #[test]
    fn root_overlap_is_continuous_uniform_and_ignores_outside_water() {
        let a = AnchoredHydraulicView::from_layers(&[
            layer(20.0, 0.0, 0.1, 0.01, 0.02),
            layer(40.0, 0.0, 0.2, 0.02, 0.04),
        ])
        .expect("state");
        let b = AnchoredHydraulicView::from_layers(&[
            layer(20.0, 0.0, 0.1, 0.01, 0.02),
            layer(40.0, 0.0, 0.2, 0.02, 0.04),
            layer(80.0, 0.0, 0.2, 0.02, 0.04),
        ])
        .expect("state");
        let root = RootInputs::new(0.2, 1.0, Some(0.25)).expect("root inputs");
        close(a.root_domain(&root).expect("root").actual_mm, 20.0);
        close(a.root_domain(&root).expect("root").total_available_mm, 40.0);
        assert_eq!(
            a.root_domain(&root).expect("root"),
            b.root_domain(&root).expect("root")
        );
    }

    #[test]
    fn demand_preserves_pmet_pt_and_zero_root_branches() {
        let view = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("state");
        let zero_root = RootInputs::new(0.0, 2.0, None).expect("root");
        close(
            view.pmet_demand(
                &zero_root,
                PmetDemand::already_adjusted(5.0, 1.0, 0.5).expect("demand"),
            )
            .expect("pmet"),
            0.0,
        );
        assert!(AnchoredHydraulicView::pt_demand(&zero_root, 0.005).expect("pt") > 0.0);
    }

    #[test]
    fn swu_uses_prior_actual_and_only_rooted_layers() {
        let upper = layer(10.0, 0.0, 0.1, 0.01, 0.02);
        let lower = layer(40.0, 0.0, 0.1, 0.01, 0.02);
        let view = AnchoredHydraulicView::from_layers(&[upper, lower]).expect("state");
        let result = view
            .propose_swu(&RootInputs::new(0.2, 1.0, None).expect("root"), 0.005)
            .expect("swu");
        assert!((result.ep_m - 0.005).abs() < 1e-12);
        assert_eq!(result.uptake_m.len(), 2);
    }

    #[test]
    fn invalid_inputs_and_failed_proposals_are_atomic() {
        assert!(AreaMass::try_new(f64::NAN).is_err());
        let view = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("state");
        assert!(view.propose_debit(0, 1.0).is_err());
        close(view.scratch_m()[0], 0.01);
    }

    #[test]
    fn pmet_rawp_signed_eto_and_nonfinite_guards_are_explicit() {
        let view = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("state");
        let root = RootInputs::new(0.2, 2.0, None).expect("root");
        let low = view
            .pmet_demand(
                &root,
                PmetDemand::already_adjusted(5.0, 1.0, 0.1).expect("demand"),
            )
            .expect("pmet");
        let high = view
            .pmet_demand(
                &root,
                PmetDemand::already_adjusted(5.0, 1.0, 0.9).expect("demand"),
            )
            .expect("pmet");
        close(low, 0.001_648_417_611_831_669_4);
        close(high, 0.002_967_151_701_297_004_3);
        assert!(high > low);
        close(
            view.pmet_demand(
                &root,
                PmetDemand::already_adjusted(5.0, -1.0, 0.5).expect("signed coefficient"),
            )
            .expect("pmet"),
            0.0,
        );
        close(
            view.pmet_demand(
                &root,
                PmetDemand::already_adjusted(-5.0, 1.0, 0.5).expect("cold"),
            )
            .expect("pmet"),
            0.0,
        );
        assert!(PmetDemand::already_adjusted(f64::INFINITY, 1.0, 0.5).is_err());
        assert!(RootInputs::new(f64::NAN, 1.0, None).is_err());
    }

    #[test]
    fn swu_management_and_tiny_remainder_preserve_storage() {
        let view = AnchoredHydraulicView::from_layers(&[layer(10.001, 0.0, 0.1, 0.01, 0.02)])
            .expect("state");
        let root = RootInputs::new(0.1, 1.0, Some(0.0)).expect("root");
        let proposal = view.propose_swu(&root, 0.005).expect("swu");
        assert!(proposal.ep_m > 0.0);
        let tiny = view.propose_swu(&root, 0.000_000_000_05).expect("tiny");
        close(tiny.ep_m, 0.0);
        close(tiny.view.scratch_m()[0], view.scratch_m()[0]);
        let no_crop = view
            .propose_swu(&RootInputs::new(0.1, 1.0, None).expect("root"), 0.005)
            .expect("swu");
        assert!(no_crop.ep_m >= proposal.ep_m);
    }

    #[test]
    fn drainage_before_swu_changes_availability_and_root_boundary_is_continuous() {
        let view = AnchoredHydraulicView::from_layers(&[
            layer(40.0, 0.0, 0.1, 0.01, 0.02),
            layer(40.0, 0.0, 0.1, 0.01, 0.02),
        ])
        .expect("state");
        let root = RootInputs::new(0.2, 1.0, None).expect("root");
        let before = view.propose_swu(&root, 0.05).expect("before").ep_m;
        let drained = view
            .propose_debit(0, 0.02)
            .expect("drain")
            .propose_debit(1, 0.02)
            .expect("drain");
        let after = drained.propose_swu(&root, 0.05).expect("after").ep_m;
        assert!(after < before);
        let at_interface = view
            .root_domain(&RootInputs::new(0.1, 1.0, None).expect("root"))
            .expect("domain");
        let just_over = view
            .root_domain(&RootInputs::new(0.100_000_001, 1.0, None).expect("root"))
            .expect("domain");
        assert!(just_over.actual_mm >= at_interface.actual_mm);
    }

    #[test]
    fn rejected_constructor_and_overflow_proposal_do_not_create_state() {
        let bad = NativePmetLayer::new(
            AreaMass::try_new(1.0).expect("mass"),
            AreaMass::try_new(0.0).expect("mass"),
            WaterDepthMeters::try_new(0.1).expect("depth"),
            0.45,
            WaterDepthMeters::try_new(0.05).expect("residual"),
            WaterDepthMeters::try_new(0.05).expect("fc"),
        );
        assert!(bad.is_err());
        let view = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("state");
        let huge = view
            .propose_credit(0, f64::MAX)
            .expect("finite first credit");
        assert!(huge.propose_credit(0, f64::MAX).is_err());
        close(view.scratch_m()[0], 0.01);
    }

    #[test]
    fn staged_hourly_plan_binds_identity_demand_and_root_with_legal_order() {
        let layers = [layer(20.0, 0.0, 0.2, 0.01, 0.02)];
        let id = NativePmetPlanId(41);
        let root = RootInputs::new(0.2, 2.0, None).expect("root");
        let plan = NativePmetPlan::anchor(id, 24, &layers)
            .expect("anchor")
            .ingress_credit(id, 0, 0.001)
            .expect("ingress")
            .percolation_debit(id, 0, 0.0005)
            .expect("percolation")
            .bind_pmet_demand(
                id,
                root,
                PmetDemand::already_adjusted(5.0, 1.0, 0.5).expect("demand"),
            )
            .expect("demand")
            .pore_cap(id)
            .expect("cap")
            .drainage_debit(id, 0, 0.0001)
            .expect("drainage")
            .top_saturation(id)
            .expect("top saturation")
            .swu(id)
            .expect("swu")
            .seal(id)
            .expect("seal");
        assert_eq!(plan.stage, NativePmetStage::Sealed);
        assert!(plan.demand_m.expect("stored demand") > 0.0);
        assert_eq!(plan.root, Some(root));
        assert!(plan.swu.expect("stored swu").ep_m >= 0.0);

        let zero_root = RootInputs::new(0.0, 2.0, None).expect("zero root");
        let pt = NativePmetPlan::anchor(NativePmetPlanId(42), 24, &layers)
            .expect("anchor")
            .bind_pt_demand(NativePmetPlanId(42), zero_root, 0.005)
            .expect("pt demand")
            .pore_cap(NativePmetPlanId(42))
            .expect("cap")
            .top_saturation(NativePmetPlanId(42))
            .expect("top")
            .swu(NativePmetPlanId(42))
            .expect("root-zero swu");
        let swu = pt.swu.expect("swu");
        close(swu.ep_m, 0.0);
        close(swu.ws, 0.0);
        close(swu.view.scratch_m()[0], 0.01);
    }

    #[test]
    fn staged_plan_rejects_wrong_order_duplicate_early_root_identity_and_late_ingress_atomically() {
        let layers = [layer(20.0, 0.0, 0.2, 0.01, 0.02)];
        let id = NativePmetPlanId(7);
        let plan = NativePmetPlan::anchor(id, 1, &layers).expect("anchor");
        assert!(plan.pore_cap(id).is_err());
        assert!(plan.ingress_credit(NativePmetPlanId(8), 0, 0.001).is_err());
        let no_demand = plan.bind_no_demand(id).expect("other-hour demand skip");
        assert!(no_demand.bind_no_demand(id).is_err());
        let saturated = no_demand
            .pore_cap(id)
            .expect("cap")
            .top_saturation(id)
            .expect("top");
        assert!(saturated.swu(id).is_err());
        let sealed = saturated.seal(id).expect("seal without roots");
        assert!(sealed.ingress_credit(id, 0, 0.001).is_err());
        close(sealed.view.scratch_m()[0], 0.01);
    }

    #[test]
    fn root_overlap_refines_uniform_layers_and_is_continuous_at_interface() {
        let coarse = AnchoredHydraulicView::from_layers(&[layer(30.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("coarse");
        let fine = AnchoredHydraulicView::from_layers(&[
            layer(15.0, 0.0, 0.1, 0.005, 0.01),
            layer(15.0, 0.0, 0.1, 0.005, 0.01),
        ])
        .expect("fine");
        for depth in [0.099_999_999, 0.1, 0.100_000_001, 0.2] {
            let root = RootInputs::new(depth, 1.0, None).expect("root");
            close(
                coarse.root_domain(&root).expect("coarse root").actual_mm,
                fine.root_domain(&root).expect("fine root").actual_mm,
            );
        }
    }

    #[test]
    fn frozen_anchors_thaw_margin_and_cap_are_history_independent() {
        let frozen = AnchoredHydraulicView::from_layers(&[layer(70.0, 1.0, 0.2, 0.01, 0.02)])
            .expect("frozen state");
        let thawed = AnchoredHydraulicView::from_layers(&[layer(71.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("thawed state");
        close(
            frozen.layers[0].liquid.as_kg_m2() + frozen.layers[0].ice.as_kg_m2(),
            thawed.layers[0].liquid.as_kg_m2() + thawed.layers[0].ice.as_kg_m2(),
        );
        let frozen_excess = frozen.liquid_m(0).expect("liquid") - frozen.pore_caps_m[0];
        let thawed_excess = thawed.liquid_m(0).expect("liquid") - thawed.pore_caps_m[0];
        assert!(frozen_excess <= 0.0 && thawed_excess <= 0.0);
        close(frozen_excess - thawed_excess, 83.0 / 917_000.0);
        close(frozen.anchors_m()[0], 0.01);
        close(frozen.field_capacity_anchors_m[0], 0.02);
        close(frozen.upper_limit_anchors_m[0], 0.08);
        let id = NativePmetPlanId(9);
        let base =
            NativePmetPlan::anchor(id, 24, &[layer(12.0, 0.0, 0.2, 0.01, 0.02)]).expect("anchor");
        let root = RootInputs::new(0.2, 1.0, None).expect("root");
        let demand = PmetDemand::already_adjusted(5.0, 1.0, 0.5).expect("demand");
        let a = base
            .ingress_credit(id, 0, 0.003)
            .expect("in")
            .percolation_debit(id, 0, 0.001)
            .expect("out");
        let b = base.ingress_credit(id, 0, 0.002).expect("in");
        close(
            a.view.liquid_m(0).expect("liquid"),
            b.view.liquid_m(0).expect("liquid"),
        );
        close(a.view.root_domain(&root).expect("root").actual_mm, 4.0);
        close(
            a.view.root_domain(&root).expect("root").actual_mm,
            b.view.root_domain(&root).expect("root").actual_mm,
        );
        assert_eq!(a.view.anchors_m, base.view.anchors_m);
        assert_eq!(
            a.view.field_capacity_anchors_m,
            base.view.field_capacity_anchors_m
        );
        assert_eq!(
            a.view.upper_limit_anchors_m,
            base.view.upper_limit_anchors_m
        );
        let da = a
            .bind_pmet_demand(id, root, demand)
            .expect("demand")
            .demand_m
            .expect("demand");
        let db = b
            .bind_pmet_demand(id, root, demand)
            .expect("demand")
            .demand_m
            .expect("demand");
        close(da, db);
    }

    #[test]
    fn plant_and_swu_controls_preserve_whole_layer_availability_and_tiny_positive_storage() {
        let dry_top_wet_bottom = AnchoredHydraulicView::from_layers(&[
            layer(10.0, 0.0, 0.1, 0.01, 0.02),
            layer(40.0, 0.0, 0.1, 0.01, 0.02),
        ])
        .expect("state");
        let no_crop = RootInputs::new(0.2, 1.0, None).expect("root");
        close(
            dry_top_wet_bottom
                .propose_swu(&no_crop, 0.005)
                .expect("no-crop swu")
                .ep_m,
            0.005,
        );
        let partial = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.1, 0.01, 0.02)])
            .expect("state")
            .propose_swu(
                &RootInputs::new(0.05, 1.0, None).expect("partial root"),
                0.009,
            )
            .expect("swu");
        close(partial.ep_m, 0.009);

        let remainder =
            AnchoredHydraulicView::from_layers(&[layer(11.000_000_05, 0.0, 0.1, 0.01, 0.02)])
                .expect("state");
        let proposal = remainder
            .propose_swu(&RootInputs::new(0.1, 1.0, None).expect("root"), 0.001)
            .expect("swu");
        close(proposal.ep_m, 0.001);
        assert!(proposal.ep_m >= TINY_UPTAKE_M);
        assert!(proposal.view.scratch_m()[0] > 0.0);
        assert!(proposal.view.scratch_m()[0] < TINY_UPTAKE_M);
        close(
            remainder.scratch_m()[0],
            proposal.ep_m + proposal.view.scratch_m()[0],
        );

        let omitted = remainder
            .propose_swu(&RootInputs::new(0.1, 1.0, None).expect("root"), 0.5e-10)
            .expect("tiny");
        close(omitted.view.scratch_m()[0], remainder.scratch_m()[0]);
    }

    #[test]
    fn hour24_zero_demand_swu_preserves_storage_and_unit_stress() {
        let id = NativePmetPlanId(99);
        let root = RootInputs::new(0.2, 2.0, None).expect("root");
        let before = NativePmetPlan::anchor(id, 24, &[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("anchor")
            .bind_pt_demand(id, root, 0.0)
            .expect("zero demand")
            .pore_cap(id)
            .expect("cap")
            .top_saturation(id)
            .expect("top");
        let after = before
            .swu(id)
            .expect("hour24 zero demand")
            .seal(id)
            .expect("seal");
        let result = after.swu.expect("actual SWU stage ran");
        assert_eq!(result.view, before.view);
        assert!(result.uptake_m.iter().all(|u| *u == 0.0));
        close(result.ep_m, 0.0);
        close(result.ws, 1.0);
    }

    #[test]
    fn cap_mass_closure_and_management_controls_are_explicit() {
        let layers = [
            layer(65.0, 18.34, 0.2, 0.01, 0.02),
            layer(68.0, 18.34, 0.2, 0.01, 0.02),
            layer(70.0, 18.34, 0.2, 0.01, 0.02),
        ];
        let view = AnchoredHydraulicView::from_layers(&layers)
            .expect("state")
            .propose_credit(2, 0.012)
            .expect("ingress");
        let before: f64 = (0..3).map(|i| view.liquid_m(i).expect("liquid")).sum();
        let capped = view.propose_pore_cap().expect("cap");
        let saturated = capped.propose_top_saturation().expect("top");
        let after: f64 = (0..3).map(|i| saturated.liquid_m(i).expect("liquid")).sum();
        close(before, after + saturated.top_saturation_m());
        close(capped.upward_edges_m()[2], 0.012);
        close(capped.upward_edges_m()[1], 0.010);

        close(
            super::stress_factor(Some(0.0), 0.001, 0.01).expect("fallback"),
            0.4,
        );
        close(
            super::stress_factor(Some(-1.0), 0.001, 0.01).expect("fallback"),
            0.4,
        );
        close(
            super::stress_factor(Some(1.0), 0.001, 0.01).expect("clamp"),
            0.25,
        );
        close(
            super::stress_factor(None, 0.001, 0.01).expect("no crop"),
            1.0,
        );
        close(
            super::stress_factor(Some(0.2), 0.001, 0.0).expect("zero threshold"),
            1.0,
        );
    }

    #[test]
    fn liquid_ice_partition_and_rounded_swu_full_layer_cap_are_explicit() {
        let liquid = AnchoredHydraulicView::from_layers(&[layer(20.0, 0.0, 0.2, 0.01, 0.02)])
            .expect("all liquid");
        let frozen = AnchoredHydraulicView::from_layers(&[layer(10.0, 10.0, 0.2, 0.01, 0.02)])
            .expect("same mass partitioned");
        close(
            liquid.liquid_m(0).expect("liquid") + liquid.layers[0].ice.as_kg_m2() / 1000.0,
            frozen.liquid_m(0).expect("liquid") + frozen.layers[0].ice.as_kg_m2() / 1000.0,
        );
        close(liquid.plant_available_m().expect("availability")[0], 0.01);
        close(frozen.plant_available_m().expect("availability")[0], 0.0);

        let demand = 0.005;
        let b_full = demand * (1.0 - (-3.065_f64).exp()) / 0.953_346;
        close(b_full, 0.005_000_000_829_37);
        let proposal = liquid
            .propose_swu(&RootInputs::new(0.2, 1.0, None).expect("root"), demand)
            .expect("swu");
        close(proposal.ep_m, demand);
        close(proposal.ws, 1.0);
    }
}
