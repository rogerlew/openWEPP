//! Detached expected-red scaffold for `NG-RADAU-EXP-002`.
//!
//! Every numerical entry point deliberately returns a typed `Unimplemented`
//! error. The types freeze the future proof interface; this crate is detached
//! from the workspace and has no production reachability.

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

#[derive(Clone, Debug, Deserialize)]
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

#[derive(Clone, Debug, Deserialize)]
pub struct ForcingInput {
    pub provider_id: String,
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
    #[allow(dead_code)] // Read by the future stage implementation; no constructor succeeds yet.
    input: GeometryInput,
}

#[derive(Clone, Debug)]
pub struct PreparedForcing {
    #[allow(dead_code)] // Read by the future stage implementation; no constructor succeeds yet.
    input: ForcingInput,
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
    pub receipts: Vec<f64>,
    pub receipt_names: &'static [&'static str],
    pub jacobian_by_z: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub dy_dz: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub passive_derivatives: Vec<[f64; N_PHYSICAL]>,
    pub passive_derivative_names: &'static [&'static str],
    pub branches: BranchMetadata,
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

#[derive(Clone, Debug)]
pub struct LinearInput {
    pub h: f64,
    pub a: [[f64; N_PHYSICAL]; N_PHYSICAL],
    pub b: [f64; N_PHYSICAL],
    pub k_receipts: Vec<[f64; N_PHYSICAL]>,
    pub c_receipts: Vec<f64>,
    pub y0: [f64; N_PHYSICAL],
    pub a0: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct LinearOutput {
    pub high_y: [f64; N_PHYSICAL],
    pub passive_receipts: Vec<f64>,
    pub raw_defect_y: [f64; N_PHYSICAL],
    pub raw_defect_receipts: Vec<f64>,
    pub estimated_error_y: [f64; N_PHYSICAL],
    pub estimated_error_receipts: Vec<f64>,
}

impl PreparedGeometry {
    pub fn new(_: GeometryInput) -> Result<Self, RadauProofError> {
        Err(RadauProofError::Unimplemented {
            operation: "PreparedGeometry::new",
        })
    }
}

impl PreparedForcing {
    pub fn new(_: ForcingInput) -> Result<Self, RadauProofError> {
        Err(RadauProofError::Unimplemented {
            operation: "PreparedForcing::new",
        })
    }
}

pub struct ForwardStage;

impl ForwardStage {
    pub fn evaluate(
        _: &PreparedGeometry,
        _: &PreparedForcing,
        _: StageCoordinate,
    ) -> Result<StageOutput, RadauProofError> {
        Err(RadauProofError::Unimplemented {
            operation: "ForwardStage::evaluate",
        })
    }
}

pub struct RadauResidual;

impl RadauResidual {
    pub fn evaluate(
        _: [f64; N_PHYSICAL],
        _: f64,
        _: &StageOutput,
        _: &StageOutput,
    ) -> Result<ResidualOutput, RadauProofError> {
        Err(RadauProofError::Unimplemented {
            operation: "RadauResidual::evaluate",
        })
    }
}

pub struct BlockBandedRadau10;

pub struct BlockBanded;

impl BlockBanded {
    pub fn factor_solve<const N: usize>(
        mut a: [[f64; N]; N],
        mut b: [f64; N],
    ) -> Result<FactorOutput<N>, RadauProofError> {
        for k in 0..N {
            let mut p = k; let mut scale = 0.0;
            for r in k..N { let s = a[r].iter().map(|x| x.abs()).fold(0.0, f64::max); if !s.is_finite() || s == 0.0 { return Err(RadauProofError::BlockPivotFailure { block: 0, pivot: k as u8 }); } if a[r][k].abs()/s > a[p][k].abs()/scale.max(1.0) { p=r; scale=s; } }
            if !a[p][k].is_finite() || a[p][k].abs() <= 64.0*f64::EPSILON*scale { return Err(RadauProofError::BlockPivotFailure { block: 0, pivot: k as u8 }); }
            a.swap(k,p); b.swap(k,p);
            for r in k+1..N { let q=a[r][k]/a[k][k]; for c in k..N { a[r][c]-=q*a[k][c]; } b[r]-=q*b[k]; }
        }
        let mut x=[0.0;N]; for r in (0..N).rev() { x[r]=(b[r]-(r+1..N).map(|c|a[r][c]*x[c]).sum::<f64>())/a[r][r]; if !x[r].is_finite(){return Err(RadauProofError::BlockSolveFailure{block:0});} }
        Ok(FactorOutput{x})
    }
}

impl BlockBandedRadau10 {
    pub fn factor_solve(
        a: [[f64; N_STAGE]; N_STAGE], b: [f64; N_STAGE],
    ) -> Result<FactorOutput<N_STAGE>, RadauProofError> {
        BlockBanded::factor_solve(a,b)
    }
}

pub struct AugmentedDoubleFilter;

impl AugmentedDoubleFilter {
    pub fn apply(
        h: f64, j: [[f64; N_PHYSICAL]; N_PHYSICAL], k: &[[f64; N_PHYSICAL]], d: [f64; N_PHYSICAL], da: &[f64],
    ) -> Result<FilterOutput, RadauProofError> {
        let mut f=[[0.0;N_PHYSICAL];N_PHYSICAL]; for r in 0..N_PHYSICAL {for c in 0..N_PHYSICAL {f[r][c]=if r==c {1.0-h*j[r][c]} else {-h*j[r][c]};}}
        let x=BlockBanded::factor_solve(f,d).map_err(|_|RadauProofError::FilterPivotFailure{block:0,pivot:0})?.x;
        let v=BlockBanded::factor_solve(f,x).map_err(|_|RadauProofError::FilterPivotFailure{block:0,pivot:0})?.x;
        let mut a=Vec::with_capacity(k.len()); for (i,row) in k.iter().enumerate(){let u=da[i]+h*row.iter().zip(x).map(|(q,x)|q*x).sum::<f64>(); a.push(8.0*(u+h*row.iter().zip(v).map(|(q,x)|q*x).sum::<f64>()));} Ok(FilterOutput{filtered_y:v.map(|x|8.0*x),filtered_receipts:a})
    }
}

pub fn linear_eval(_: LinearInput) -> Result<LinearOutput, RadauProofError> {
    Err(RadauProofError::Unimplemented {
        operation: "linear_eval",
    })
}
