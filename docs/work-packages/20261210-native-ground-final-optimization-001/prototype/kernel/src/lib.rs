//! Detached physical derivative, block algebra and estimator proof for NG-RADAU-EXP-002.
//! No trajectory integration or production reachability.

use serde::{Deserialize, Serialize};

pub const N_PHYSICAL: usize = 5;
pub const N_STAGE: usize = 10;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum BranchTag {
    Smooth,
    LitterMixedAtZero,
    LitterMixedAtLatentLimit,
    SoilCappedAtFreezing,
    SoilCappedAtWaterOnset,
    VaporDeadBandLower,
    VaporDeadBandUpper,
    ConductivityDryAtSr1e7,
    ConductivityWarmZeroAtSr01,
    SoilDryAtZeroMass,
    DryOneSided,
    ConductivityWarmAtFreezing,
}

/// Actual selected interiors, separate from `BranchTag` which intentionally
/// records only exact boundary tags.  EXP-005 cache identity needs this
/// diagnostic surface because `Smooth` spans physically distinct branches.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum SoilWaterRegime {
    Dry,
    WarmCapped,
    ColdCapped,
    ColdUncapped,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum SoilConductivityRegime {
    Dry,
    ColdDry,
    ColdWet,
    Warm,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum LitterRegime {
    AllIce,
    Mixed,
    AllLiquid,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct SelectedRegimes {
    pub litter: LitterRegime,
    pub soil_water: [SoilWaterRegime; 3],
    pub conductivity: [SoilConductivityRegime; 3],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum RadauProofError {
    Unimplemented { operation: &'static str },
    InvalidInput { field: &'static str },
    NondifferentiableStage { stage: u8, branch: &'static str },
    NonFiniteResidual { stage: u8, operand: &'static str },
    BlockPivotFailure { block: u8, pivot: u8 },
    BlockSolveFailure { block: u8 },
    NonFiniteEstimator { operand: &'static str },
    FilterPivotFailure { block: u8, pivot: u8 },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GeometryInput {
    pub area_m2: f64,
    pub litter_depth_m: f64,
    pub litter_dry_density_kg_m3: f64,
    pub litter_dry_specific_heat_j_kg_k: f64,
    pub soil_layer_depths_m: [f64; 3],
    pub soil_porosity: f64,
    pub soil_solid_volumetric_heat_capacity_j_m3_k: f64,
    pub soil_saturated_suction_m: f64,
    pub soil_clapp_hornberger_b: f64,
    pub soil_solid_conductivity_w_m_k: f64,
    pub soil_dry_conductivity_w_m_k: f64,
    pub soil_total_water_kg_m2: [f64; 3],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ForcingInput {
    pub provider_id: String,
    pub canopy_provider_id: Option<String>,
    pub area_id: String,
    pub interval_id: u64,
    pub start_s: f64,
    pub duration_s: f64,
    pub temperature_k: f64,
    pub specific_humidity_kg_kg: f64,
    pub sw_direct_vis_w_m2: f64,
    pub sw_diffuse_vis_w_m2: f64,
    pub sw_direct_nir_w_m2: f64,
    pub sw_diffuse_nir_w_m2: f64,
    pub lw_down_w_m2: f64,
    pub pressure_pa: f64,
    pub wind_m_s: f64,
    pub reference_height_m: f64,
    pub displacement_m: f64,
    pub momentum_roughness_m: f64,
    pub ground_roughness_m: f64,
    pub pai: f64,
    pub vis_albedo: f64,
    pub nir_albedo: f64,
    pub emissivity: f64,
    pub rain_kg_m2_s: f64,
    pub ground_snow_kg_m2: f64,
    pub neutral: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct StageCoordinate {
    pub values: [f64; N_PHYSICAL],
}

#[derive(Clone, Debug)]
pub struct PreparedGeometry {
    input: GeometryInput,
    cache: physics::GeometryCache,
}

#[derive(Clone, Debug)]
pub struct PreparedForcing {
    input: ForcingInput,
    cache: physics::ForcingCache,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ProjectedLitter {
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ProjectedSoil {
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ProjectedState {
    pub litter: ProjectedLitter,
    pub soil: [ProjectedSoil; 3],
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct BranchMetadata {
    pub litter: BranchTag,
    pub soil: [BranchTag; 3],
    pub vapor: [BranchTag; 2],
    pub conductivity: [BranchTag; 3],
}

#[derive(Clone, Debug, Serialize)]
pub struct StageOutput {
    pub y: [f64; N_PHYSICAL],
    pub f_y: [f64; N_PHYSICAL],
    pub projected: ProjectedState,
    pub receipts: [f64; 22],
    pub receipt_names: &'static [&'static str],
    pub jacobian_by_z: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub dy_dz: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub passive_derivatives: [[f64; N_PHYSICAL]; 22],
    pub passive_derivative_names: &'static [&'static str],
    pub branches: BranchMetadata,
    pub selected_regimes: SelectedRegimes,
    /// Unmultiplied canonical exchange: -1 incoming, 0 deadband, 1 outgoing.
    pub vapor_modes: [i8; 2],
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct ResidualOutput {
    pub value: [f64; N_STAGE],
    pub jacobian: [[f64; N_STAGE]; N_STAGE],
}

#[derive(Clone, Copy, Debug)]
pub struct FactorOutput<const N: usize> {
    pub x: [f64; N],
}

#[derive(Clone, Debug, Serialize)]
pub struct FilterOutput {
    pub filtered_y: [f64; N_PHYSICAL],
    pub filtered_receipts: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LinearInput {
    pub h: f64,
    pub a: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub b: [f64; N_PHYSICAL],
    pub k_receipts: Vec<[f64; N_PHYSICAL]>,
    pub c_receipts: Vec<f64>,
    pub y0: [f64; N_PHYSICAL],
    pub a0: Vec<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LinearOutput {
    pub high_y: [f64; N_PHYSICAL],
    pub passive_receipts: Vec<f64>,
    pub raw_defect_y: [f64; N_PHYSICAL],
    #[serde(rename = "raw_defect_passive")]
    pub raw_defect_receipts: Vec<f64>,
    pub estimated_error_y: [f64; N_PHYSICAL],
    #[serde(rename = "estimated_error_passive")]
    pub estimated_error_receipts: Vec<f64>,
}

pub struct ForwardStage;
pub struct RadauResidual;
pub struct BlockBandedRadau10;
pub struct BlockBanded;
pub struct AugmentedDoubleFilter;
mod algebra;
mod dual;
mod physics;
pub use algebra::{linear_eval, Factor};
mod receipt;
pub use algebra::ORDER;
pub use receipt::{Receipt, ALL_RECEIPTS, NAMES};
