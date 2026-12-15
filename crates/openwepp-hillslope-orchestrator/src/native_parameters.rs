use std::fmt;

use openwepp_unit_boundary::{AreaEnergy, AreaMass};

use crate::{
    DirectNativeGroundInitialColumn, DirectSubsurfaceLayerState, NativeGroundParameters,
    NativeGroundSeed, NativeGroundState, project_native_ground_seed,
};

const PROFILE_ID: &str = "IERCO00TW";
const ARCHIVE_SHA256: &str = "5b84775f94b0a6d3b742a449e642d04caa2d22348ca753a89ac34782280f8fb4";
const MEMBER_SHA256: &str = "625f95aa98df8ae7667b522628df9dd841eb8edc7e4b9c89870be7f3ceb342f5";
const CURATED_JSON_SHA256: &str =
    "bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929";
pub(crate) const PROFILE_AREA_ID: &str = "OFE-ground";
const CARBON_DENSITY_MAX_KG_C_M3: f64 = 130.0;
pub(crate) const RME_NATIVE_TILE_ID: &str = "RME-DouglasFir-NRP1-native-ground";
pub(crate) const RME_MODELED_HYDRAULIC_METHOD: &str =
    "Saxton-Rawls-2006-Table-1-volume-gravel-random-inclusion-isotropic-v1";
const TF_K: f64 = 273.15;
const LF_J_KG: f64 = 333_600.0;
const CW_J_KG_K: f64 = 4_218.0;

const RME_SOM_MASS_PERCENT: [f64; 10] =
    [8.17, 7.56, 6.55, 7.03, 6.17, 4.39, 5.50, 4.33, 4.29, 4.26];
const RME_GRAVEL_VOLUME_PERCENT: [f64; 10] = [
    10.86, 4.41, 7.97, 10.50, 6.21, 13.15, 18.39, 54.42, 54.70, 60.45,
];
const RME_INTERVAL_CM: [(i32, i32); 10] = [
    (0, 5),
    (5, 10),
    (10, 20),
    (20, 30),
    (30, 50),
    (50, 70),
    (70, 90),
    (90, 105),
    (105, 122),
    (122, 142),
];
const GFS_INTERVAL_CM: [(i32, i32); 4] = [(0, 10), (10, 40), (40, 100), (100, 200)];

#[derive(Debug, Clone, Copy, PartialEq)]
struct RmeAnalysis {
    cycle_utc: &'static str,
    column_sha256: &'static str,
    soil_k: [f64; 4],
    litter_centikelvin: i32,
    method: &'static str,
}

const MAY_ANALYSIS: RmeAnalysis = RmeAnalysis {
    cycle_utc: "20240501T00Z",
    column_sha256: "40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8",
    soil_k: [280.23, 279.06, 277.79, 277.24],
    litter_centikelvin: 28_200,
    method: "FC33-mass-exact-GFS-temperature-overlap-dry-Napoly-282K-v1",
};
const JUNE_ANALYSIS: RmeAnalysis = RmeAnalysis {
    cycle_utc: "20240630T00Z",
    column_sha256: "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1",
    soil_k: [299.0, 289.8, 286.76, 283.74],
    litter_centikelvin: 30_700,
    method: "FC33-mass-exact-GFS-temperature-overlap-dry-Napoly-307K-v1",
};
const JUNE_2022_ANALYSIS: RmeAnalysis = RmeAnalysis {
    cycle_utc: "20220622T00Z",
    column_sha256: "2066a15fa92ee51cb2987815f4c1629789b1cd27948a3b31ebf1ebb0683a3929",
    soil_k: [292.90, 285.14, 283.79, 281.75],
    litter_centikelvin: 30_030,
    method: "FC33-mass-exact-GFS-temperature-overlap-dry-Napoly-300.30K-v1",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HydraulicContentBasis {
    AbsoluteVolumetric,
    StorageAboveResidual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HydraulicVolumeConvention {
    /// Corrected total `phi`, FC, and WP are expressed on the represented
    /// whole-layer bulk volume, including its coarse and entrapped-air share.
    /// No additional porosity/capacity multiplier or above-residual conversion
    /// is permitted.
    CorrectedTotalWholeLayerBulkVolume,
    FineEarthOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HydraulicDeclaration {
    source_identity: String,
    area_id: String,
    content_basis: HydraulicContentBasis,
    volume_convention: HydraulicVolumeConvention,
    coarse_and_air_convention: String,
}

impl HydraulicDeclaration {
    #[must_use]
    pub fn new(
        source_identity: impl Into<String>,
        area_id: impl Into<String>,
        content_basis: HydraulicContentBasis,
        volume_convention: HydraulicVolumeConvention,
        coarse_and_air_convention: impl Into<String>,
    ) -> Self {
        Self {
            source_identity: source_identity.into(),
            area_id: area_id.into(),
            content_basis,
            volume_convention,
            coarse_and_air_convention: coarse_and_air_convention.into(),
        }
    }

    #[must_use]
    pub fn is_site_qualified(&self) -> bool {
        false
    }

    #[must_use]
    pub fn source_identity(&self) -> &str {
        &self.source_identity
    }
    #[must_use]
    pub fn area_id(&self) -> &str {
        &self.area_id
    }
    #[must_use]
    pub fn content_basis(&self) -> HydraulicContentBasis {
        self.content_basis
    }
    #[must_use]
    pub fn volume_convention(&self) -> HydraulicVolumeConvention {
        self.volume_convention
    }
    #[must_use]
    pub fn coarse_and_air_convention(&self) -> &str {
        &self.coarse_and_air_convention
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeclaredHydraulicLayer {
    index: usize,
    thickness_m: f64,
    porosity: f64,
    field_capacity_33_kpa: f64,
    wilting_point_1500_kpa: f64,
}

impl DeclaredHydraulicLayer {
    #[must_use]
    pub fn new(
        index: usize,
        thickness_m: f64,
        porosity: f64,
        field_capacity_33_kpa: f64,
        wilting_point_1500_kpa: f64,
    ) -> Self {
        Self {
            index,
            thickness_m,
            porosity,
            field_capacity_33_kpa,
            wilting_point_1500_kpa,
        }
    }

    #[must_use]
    pub fn index(&self) -> usize {
        self.index
    }
    #[must_use]
    pub fn thickness_m(&self) -> f64 {
        self.thickness_m
    }
    #[must_use]
    pub fn porosity(&self) -> f64 {
        self.porosity
    }
    #[must_use]
    pub fn field_capacity_33_kpa(&self) -> f64 {
        self.field_capacity_33_kpa
    }
    #[must_use]
    pub fn wilting_point_1500_kpa(&self) -> f64 {
        self.wilting_point_1500_kpa
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeclaredHydraulicProfile {
    declaration: HydraulicDeclaration,
    layers: Vec<DeclaredHydraulicLayer>,
}

impl DeclaredHydraulicProfile {
    #[must_use]
    pub fn new(declaration: HydraulicDeclaration, layers: Vec<DeclaredHydraulicLayer>) -> Self {
        Self {
            declaration,
            layers,
        }
    }

    #[must_use]
    pub fn declaration(&self) -> &HydraulicDeclaration {
        &self.declaration
    }

    #[must_use]
    pub fn layers(&self) -> &[DeclaredHydraulicLayer] {
        &self.layers
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeParameterError {
    HydraulicDeclaration,
    HydraulicBasis,
    HydraulicGrid { index: usize },
    HydraulicDomain { index: usize },
    CuratedSource { index: usize },
    Arithmetic { index: usize },
    ModeledHydraulicDomain { index: usize },
    InitialOverlap { index: usize },
    InitialAnalysis,
    InitialSeed,
}

impl fmt::Display for NativeParameterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HydraulicDeclaration => f.write_str("invalid declared hydraulic provenance"),
            Self::HydraulicBasis => {
                f.write_str("incompatible hydraulic content or whole-layer volume basis")
            }
            Self::HydraulicGrid { index } => write!(f, "hydraulic grid mismatch at layer {index}"),
            Self::HydraulicDomain { index } => {
                write!(f, "hydraulic domain violation at layer {index}")
            }
            Self::CuratedSource { index } => write!(f, "invalid curated source layer {index}"),
            Self::Arithmetic { index } => {
                write!(
                    f,
                    "non-finite or non-positive parameter arithmetic at layer {index}"
                )
            }
            Self::ModeledHydraulicDomain { index } => {
                write!(f, "modeled hydraulic domain violation at layer {index}")
            }
            Self::InitialOverlap { index } => {
                write!(f, "initial temperature overlap violation at layer {index}")
            }
            Self::InitialAnalysis => {
                f.write_str("unrecognized RME analysis cycle and column digest")
            }
            Self::InitialSeed => f.write_str("invalid modeled native initial seed"),
        }
    }
}

impl std::error::Error for NativeParameterError {}

/// Immutable Saxton--Rawls result retained with the RME singleton producer.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeledHydraulicLayer {
    index: usize,
    porosity: f64,
    field_capacity_33_kpa: f64,
    wilting_point_1500_kpa: f64,
    saturated_conductivity_m_s: f64,
    lateral_to_vertical_conductivity_ratio: f64,
}

impl ModeledHydraulicLayer {
    #[must_use]
    pub fn index(&self) -> usize {
        self.index
    }
    #[must_use]
    pub fn porosity(&self) -> f64 {
        self.porosity
    }
    #[must_use]
    pub fn field_capacity_33_kpa(&self) -> f64 {
        self.field_capacity_33_kpa
    }
    #[must_use]
    pub fn wilting_point_1500_kpa(&self) -> f64 {
        self.wilting_point_1500_kpa
    }
    #[must_use]
    pub fn saturated_conductivity_m_s(&self) -> f64 {
        self.saturated_conductivity_m_s
    }
    #[must_use]
    pub fn lateral_to_vertical_conductivity_ratio(&self) -> f64 {
        self.lateral_to_vertical_conductivity_ratio
    }
}

/// Result of the adopted immutable RME hydraulic and initial-column producer.
#[derive(Debug, Clone, PartialEq)]
pub struct RmeModeledNativeColumn {
    analysis: RmeAnalysis,
    provider: NativeParameterProviderResult,
    modeled_hydraulics: Box<[ModeledHydraulicLayer]>,
    state: NativeGroundState,
}

impl RmeModeledNativeColumn {
    #[must_use]
    pub fn provider(&self) -> &NativeParameterProviderResult {
        &self.provider
    }
    #[must_use]
    pub fn modeled_hydraulics(&self) -> &[ModeledHydraulicLayer] {
        &self.modeled_hydraulics
    }
    #[must_use]
    pub fn state(&self) -> &NativeGroundState {
        &self.state
    }
    #[must_use]
    pub fn hydraulic_method(&self) -> &str {
        RME_MODELED_HYDRAULIC_METHOD
    }
    #[must_use]
    pub fn initial_column_method(&self) -> &str {
        self.analysis.method
    }
    #[must_use]
    pub fn analysis_sha256(&self) -> &str {
        self.analysis.column_sha256
    }

    /// Projects the adopted modeled hydraulic profile into Direct subsurface state.
    #[must_use]
    pub fn direct_subsurface_layers(&self) -> Vec<DirectSubsurfaceLayerState> {
        self.provider
            .parameters
            .soil_depth_m
            .iter()
            .zip(&self.modeled_hydraulics)
            .map(|(&depth_m, hydraulic)| DirectSubsurfaceLayerState {
                theta_m: hydraulic.field_capacity_33_kpa * depth_m
                    - hydraulic.wilting_point_1500_kpa * depth_m,
                field_capacity_m: (hydraulic.field_capacity_33_kpa
                    - hydraulic.wilting_point_1500_kpa)
                    * depth_m,
                upper_limit_m: hydraulic.porosity * depth_m
                    - hydraulic.wilting_point_1500_kpa * depth_m,
                conductivity_m_s: hydraulic.saturated_conductivity_m_s,
                depth_m,
                residual_theta: hydraulic.wilting_point_1500_kpa,
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: hydraulic.porosity,
                field_capacity_theta: hydraulic.field_capacity_33_kpa,
                coca: 1.0,
                lateral_conductivity_m_s: hydraulic.saturated_conductivity_m_s,
            })
            .collect()
    }

    /// Produces the immutable packet consumed by the existing Direct native owner.
    #[must_use]
    pub fn direct_initial_column(&self) -> DirectNativeGroundInitialColumn {
        DirectNativeGroundInitialColumn {
            source_id: format!("GFS-sflux-{}-f000-diagnostic-only", self.analysis.cycle_utc),
            provider_id: RME_MODELED_HYDRAULIC_METHOD.to_string(),
            tile_id: RME_NATIVE_TILE_ID.to_string(),
            area_id: PROFILE_AREA_ID.to_string(),
            parameters: self.provider.parameters.clone(),
            state: self.state.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeParameterProvenance {
    profile_id: &'static str,
    archive_sha256: &'static str,
    member_sha256: &'static str,
    thermal_method: &'static str,
    retention_method: &'static str,
    hydraulic_profile: DeclaredHydraulicProfile,
}

impl NativeParameterProvenance {
    #[must_use]
    pub fn profile_id(&self) -> &str {
        self.profile_id
    }
    #[must_use]
    pub fn archive_sha256(&self) -> &str {
        self.archive_sha256
    }
    #[must_use]
    pub fn member_sha256(&self) -> &str {
        self.member_sha256
    }
    #[must_use]
    pub fn thermal_method(&self) -> &str {
        self.thermal_method
    }
    #[must_use]
    pub fn retention_method(&self) -> &str {
        self.retention_method
    }
    #[must_use]
    pub fn hydraulic_profile(&self) -> &DeclaredHydraulicProfile {
        &self.hydraulic_profile
    }
    #[must_use]
    pub fn curated_json_sha256(&self) -> &str {
        CURATED_JSON_SHA256
    }
    #[must_use]
    pub fn curated_layers(&self) -> &[CuratedRmeLayer] {
        &CURATED
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeParameterProviderResult {
    parameters: NativeGroundParameters,
    provenance: NativeParameterProvenance,
    limitations: [&'static str; 4],
}

impl NativeParameterProviderResult {
    #[must_use]
    pub fn parameters(&self) -> &NativeGroundParameters {
        &self.parameters
    }
    #[must_use]
    pub fn provenance(&self) -> &NativeParameterProvenance {
        &self.provenance
    }
    #[must_use]
    pub fn limitations(&self) -> &[&'static str] {
        &self.limitations
    }
}

#[derive(Clone, Copy)]
pub struct CuratedRmeLayer {
    sample_id: &'static str,
    top_m: f64,
    bottom_m: f64,
    thickness_m: f64,
    carbon_kg_m2: f64,
    sand_fraction: f64,
    clay_fraction: f64,
}

impl CuratedRmeLayer {
    #[must_use]
    pub fn sample_id(&self) -> &str {
        self.sample_id
    }
    #[must_use]
    pub fn top_m(&self) -> f64 {
        self.top_m
    }
    #[must_use]
    pub fn bottom_m(&self) -> f64 {
        self.bottom_m
    }
    #[must_use]
    pub fn thickness_m(&self) -> f64 {
        self.thickness_m
    }
    #[must_use]
    pub fn carbon_kg_m2(&self) -> f64 {
        self.carbon_kg_m2
    }
    #[must_use]
    pub fn sand_fraction(&self) -> f64 {
        self.sand_fraction
    }
    #[must_use]
    pub fn clay_fraction(&self) -> f64 {
        self.clay_fraction
    }
}

const CURATED: [CuratedRmeLayer; 10] = [
    CuratedRmeLayer {
        sample_id: "IERCO00X4",
        top_m: 0.0,
        bottom_m: 0.05,
        thickness_m: 0.05,
        carbon_kg_m2: 1.36,
        sand_fraction: 0.5065,
        clay_fraction: 0.2140,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00X5",
        top_m: 0.05,
        bottom_m: 0.10,
        thickness_m: 0.05,
        carbon_kg_m2: 1.14,
        sand_fraction: 0.4379,
        clay_fraction: 0.2130,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00X6",
        top_m: 0.10,
        bottom_m: 0.20,
        thickness_m: 0.10,
        carbon_kg_m2: 2.21,
        sand_fraction: 0.3148,
        clay_fraction: 0.2123,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00X7",
        top_m: 0.20,
        bottom_m: 0.30,
        thickness_m: 0.10,
        carbon_kg_m2: 1.99,
        sand_fraction: 0.4192,
        clay_fraction: 0.2361,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00X8",
        top_m: 0.30,
        bottom_m: 0.50,
        thickness_m: 0.20,
        carbon_kg_m2: 3.42,
        sand_fraction: 0.3968,
        clay_fraction: 0.2620,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00X9",
        top_m: 0.50,
        bottom_m: 0.70,
        thickness_m: 0.20,
        carbon_kg_m2: 2.24,
        sand_fraction: 0.4276,
        clay_fraction: 0.2606,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00XA",
        top_m: 0.70,
        bottom_m: 0.90,
        thickness_m: 0.20,
        carbon_kg_m2: 1.13,
        sand_fraction: 0.4721,
        clay_fraction: 0.2883,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00XB",
        top_m: 0.90,
        bottom_m: 1.05,
        thickness_m: 0.15,
        carbon_kg_m2: 0.24,
        sand_fraction: 0.0522,
        clay_fraction: 0.7087,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00XC",
        top_m: 1.05,
        bottom_m: 1.22,
        thickness_m: 0.17,
        carbon_kg_m2: 0.24,
        sand_fraction: 0.0238,
        clay_fraction: 0.7831,
    },
    CuratedRmeLayer {
        sample_id: "IERCO00XD",
        top_m: 1.22,
        bottom_m: 1.42,
        thickness_m: 0.20,
        carbon_kg_m2: 0.19,
        sand_fraction: 0.0543,
        clay_fraction: 0.7335,
    },
];

/// Produces only the contract's immutable singleton profile.  The supplied
/// hydraulics remain declared external evidence and are not site qualification.
pub fn produce_rme_douglas_fir_nrp1(
    hydraulic: DeclaredHydraulicProfile,
) -> Result<NativeParameterProviderResult, NativeParameterError> {
    validate_declaration(&hydraulic.declaration)?;
    if hydraulic.layers.len() != CURATED.len() {
        return Err(NativeParameterError::HydraulicGrid {
            index: hydraulic.layers.len(),
        });
    }
    let mut soil_depth_m = Vec::with_capacity(CURATED.len());
    let mut soil_porosity = Vec::with_capacity(CURATED.len());
    let mut soil_solid_heat_capacity_j_m3_k = Vec::with_capacity(CURATED.len());
    let mut soil_suction_m = Vec::with_capacity(CURATED.len());
    let mut soil_b = Vec::with_capacity(CURATED.len());
    let mut soil_solid_k_w_m_k = Vec::with_capacity(CURATED.len());
    let mut soil_dry_k_w_m_k = Vec::with_capacity(CURATED.len());

    for (index, (source, supplied)) in CURATED.iter().zip(&hydraulic.layers).enumerate() {
        validate_source(index, *source)?;
        validate_hydraulic(index, source.thickness_m, *supplied)?;
        let organic_fraction =
            (source.carbon_kg_m2 / source.thickness_m) / CARBON_DENSITY_MAX_KG_C_M3;
        if !(0.0..=1.0).contains(&organic_fraction) {
            return Err(NativeParameterError::CuratedSource { index });
        }
        let texture_sum = source.sand_fraction + source.clay_fraction;
        let mineral_solid_k =
            (8.80 * source.sand_fraction + 2.92 * source.clay_fraction) / texture_sum;
        let solid_k = (1.0 - organic_fraction) * mineral_solid_k + organic_fraction * 0.25;
        let dry_density = 2700.0 * (1.0 - supplied.porosity);
        let dry_mineral_k = (0.135 * dry_density + 64.7) / (2700.0 - 0.947 * dry_density);
        let dry_k = (1.0 - organic_fraction) * dry_mineral_k + organic_fraction * 0.05;
        let mineral_heat =
            ((2.128 * source.sand_fraction + 2.385 * source.clay_fraction) / texture_sum) * 1.0e6;
        let solid_heat = (1.0 - organic_fraction) * mineral_heat + organic_fraction * 2.5e6;
        let b = (1500.0_f64 / 33.0).ln()
            / (supplied.field_capacity_33_kpa / supplied.wilting_point_1500_kpa).ln();
        let suction = (33000.0 / (1000.0 * 9.80616))
            * (supplied.field_capacity_33_kpa / supplied.porosity).powf(b);
        if [solid_k, dry_k, solid_heat, b, suction]
            .into_iter()
            .any(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(NativeParameterError::Arithmetic { index });
        }
        soil_depth_m.push(source.thickness_m);
        soil_porosity.push(supplied.porosity);
        soil_solid_heat_capacity_j_m3_k.push(solid_heat);
        soil_suction_m.push(suction);
        soil_b.push(b);
        soil_solid_k_w_m_k.push(solid_k);
        soil_dry_k_w_m_k.push(dry_k);
    }

    Ok(NativeParameterProviderResult {
        parameters: NativeGroundParameters {
            litter_depth_m: 0.03,
            litter_dry_density_kg_m3: 45.0,
            litter_specific_heat_j_kg_k: 1926.0,
            soil_depth_m,
            soil_porosity,
            soil_solid_heat_capacity_j_m3_k,
            soil_suction_m,
            soil_b,
            soil_solid_k_w_m_k,
            soil_dry_k_w_m_k,
        },
        provenance: NativeParameterProvenance {
            profile_id: PROFILE_ID,
            archive_sha256: ARCHIVE_SHA256,
            member_sha256: MEMBER_SHA256,
            thermal_method: "CLM5 6.75, 6.79-6.82, 6.88-6.89 with Lawrence-Slater carbon weighting",
            retention_method: "native FC33kPa/WP1500kPa power law",
            hydraulic_profile: hydraulic,
        },
        limitations: [
            "Declared hydraulic inputs are not site-qualified or bound to the corrected producer.",
            "Coarse particle density and ambiguous fine-fraction bulk density are not used.",
            "Coarse fractions require no inferred gravel thermal mixing or mineralogy.",
            "Napoly generic litter prescription (1.35 kg dry m-2) is not site-calibrated; observed unbounded litter carbon is 2.55 kg C m-2.",
        ],
    })
}

/// Produces the one adopted RME modeled hydraulic tuple and its Direct-ready
/// native `(M,H)` initial column.  The GFS temperature source is retained as
/// diagnostic-only provenance; this function makes no observation or
/// calibration claim.
pub fn produce_rme_modeled_native_initial_column()
-> Result<RmeModeledNativeColumn, NativeParameterError> {
    produce_modeled_column(MAY_ANALYSIS)
}

/// Select a frozen RME analysis by UTC cycle (YYYYMMDDT00Z) and lowercase
/// SHA-256 of its retained column. Callers authenticate the source bytes.
pub fn produce_rme_modeled_native_initial_column_for_analysis(
    cycle_utc: &str,
    column_sha256: &str,
) -> Result<RmeModeledNativeColumn, NativeParameterError> {
    let analysis = [MAY_ANALYSIS, JUNE_ANALYSIS, JUNE_2022_ANALYSIS]
        .into_iter()
        .find(|a| a.cycle_utc == cycle_utc && a.column_sha256 == column_sha256)
        .ok_or(NativeParameterError::InitialAnalysis)?;
    produce_modeled_column(analysis)
}

fn produce_modeled_column(
    analysis: RmeAnalysis,
) -> Result<RmeModeledNativeColumn, NativeParameterError> {
    let mut layers = Vec::with_capacity(CURATED.len());
    let mut declared = Vec::with_capacity(CURATED.len());
    for (index, source) in CURATED.iter().enumerate() {
        validate_source(index, *source)?;
        let sand = source.sand_fraction;
        let clay = source.clay_fraction;
        let organic_matter = RME_SOM_MASS_PERCENT[index];
        let gravel = RME_GRAVEL_VOLUME_PERCENT[index] / 100.0;
        if !organic_matter.is_finite()
            || !gravel.is_finite()
            || organic_matter < 0.0
            || !(0.0..1.0).contains(&gravel)
        {
            return Err(NativeParameterError::ModeledHydraulicDomain { index });
        }
        let wp_t =
            -0.024 * sand + 0.487 * clay + 0.006 * organic_matter + 0.005 * sand * organic_matter
                - 0.013 * clay * organic_matter
                + 0.068 * sand * clay
                + 0.031;
        let wp = wp_t + (0.14 * wp_t - 0.02);
        let fc_t =
            -0.251 * sand + 0.195 * clay + 0.011 * organic_matter + 0.006 * sand * organic_matter
                - 0.027 * clay * organic_matter
                + 0.452 * sand * clay
                + 0.299;
        let fc = fc_t + (1.283 * fc_t * fc_t - 0.374 * fc_t - 0.015);
        let p_t = 0.278 * sand + 0.034 * clay + 0.022 * organic_matter
            - 0.018 * sand * organic_matter
            - 0.027 * clay * organic_matter
            - 0.584 * sand * clay
            + 0.078;
        let p = fc + (p_t + 0.636 * p_t - 0.107 - 0.097 * sand + 0.043);
        let scale = 1.0 - gravel;
        let (porosity, field_capacity_33_kpa, wilting_point_1500_kpa) =
            (scale * p, scale * fc, scale * wp);
        let b = (1500.0_f64 / 33.0).ln() / (field_capacity_33_kpa / wilting_point_1500_kpa).ln();
        let drain = 1.636 * p_t - 0.064 - 0.097 * sand;
        let conductivity_mm_h =
            1930.0 * drain.powf(3.0 - (fc / wp).ln() / (1500.0_f64 / 33.0).ln()) * 2.0 * scale
                / (2.0 + gravel);
        let saturated_conductivity_m_s = conductivity_mm_h / 3_600_000.0;
        if !(porosity.is_finite()
            && field_capacity_33_kpa.is_finite()
            && wilting_point_1500_kpa.is_finite()
            && b.is_finite()
            && drain.is_finite()
            && saturated_conductivity_m_s.is_finite()
            && 0.0 < wilting_point_1500_kpa
            && wilting_point_1500_kpa < field_capacity_33_kpa
            && field_capacity_33_kpa < porosity
            && porosity < 1.0
            && b > 0.0
            && drain > 0.0
            && saturated_conductivity_m_s > 0.0)
        {
            return Err(NativeParameterError::ModeledHydraulicDomain { index });
        }
        layers.push(ModeledHydraulicLayer {
            index,
            porosity,
            field_capacity_33_kpa,
            wilting_point_1500_kpa,
            saturated_conductivity_m_s,
            lateral_to_vertical_conductivity_ratio: 1.0,
        });
        declared.push(DeclaredHydraulicLayer::new(
            index,
            source.thickness_m,
            porosity,
            field_capacity_33_kpa,
            wilting_point_1500_kpa,
        ));
    }
    let provider = produce_rme_douglas_fir_nrp1(DeclaredHydraulicProfile::new(
        HydraulicDeclaration::new(
            RME_MODELED_HYDRAULIC_METHOD,
            PROFILE_AREA_ID,
            HydraulicContentBasis::AbsoluteVolumetric,
            HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume,
            "Saxton-Rawls fine-earth tuple scaled once by observed gravel volume; retained total pore volume has no extra air discount",
        ),
        declared,
    ))?;
    let state = modeled_initial_state(provider.parameters(), &layers, analysis)?;
    Ok(RmeModeledNativeColumn {
        analysis,
        provider,
        modeled_hydraulics: layers.into_boxed_slice(),
        state,
    })
}

fn modeled_initial_state(
    parameters: &NativeGroundParameters,
    hydraulics: &[ModeledHydraulicLayer],
    analysis: RmeAnalysis,
) -> Result<NativeGroundState, NativeParameterError> {
    if hydraulics.len() != CURATED.len() {
        return Err(NativeParameterError::InitialSeed);
    }
    let mut soil_total_water = Vec::with_capacity(CURATED.len());
    let mut soil_enthalpy = Vec::with_capacity(CURATED.len());
    for (index, (source, hydraulic)) in CURATED.iter().zip(hydraulics).enumerate() {
        let (top_cm, bottom_cm) = RME_INTERVAL_CM[index];
        let total_water = 1000.0 * source.thickness_m * hydraulic.field_capacity_33_kpa;
        let dry_per_m =
            (1.0 - hydraulic.porosity) * parameters.soil_solid_heat_capacity_j_m3_k[index];
        let mut covered_cm = 0_i32;
        let mut enthalpy = 0.0;
        for ((analysis_top_cm, analysis_bottom_cm), temperature) in
            GFS_INTERVAL_CM.into_iter().zip(analysis.soil_k)
        {
            let overlap_cm =
                (bottom_cm.min(analysis_bottom_cm) - top_cm.max(analysis_top_cm)).max(0);
            if overlap_cm > 0 {
                let overlap_depth_m = f64::from(overlap_cm) / 100.0;
                let water = total_water * overlap_depth_m / source.thickness_m;
                enthalpy += dry_per_m * overlap_depth_m * (temperature - TF_K)
                    + water * (LF_J_KG + CW_J_KG_K * (temperature - TF_K));
                covered_cm += overlap_cm;
            }
        }
        if covered_cm != bottom_cm - top_cm || !total_water.is_finite() || !enthalpy.is_finite() {
            return Err(NativeParameterError::InitialOverlap { index });
        }
        soil_total_water
            .push(AreaMass::try_new(total_water).map_err(|_| NativeParameterError::InitialSeed)?);
        soil_enthalpy
            .push(AreaEnergy::try_new(enthalpy).map_err(|_| NativeParameterError::InitialSeed)?);
    }
    let litter_dry_capacity = parameters.litter_depth_m
        * parameters.litter_dry_density_kg_m3
        * parameters.litter_specific_heat_j_kg_k;
    let litter_temperature_delta_k = f64::from(analysis.litter_centikelvin - 27_315) / 100.0;
    let litter_enthalpy = AreaEnergy::try_new(litter_dry_capacity * litter_temperature_delta_k)
        .map_err(|_| NativeParameterError::InitialSeed)?;
    project_native_ground_seed(
        parameters,
        &NativeGroundSeed {
            litter_enthalpy,
            litter_raw_liquid: AreaMass::try_new(0.0)
                .map_err(|_| NativeParameterError::InitialSeed)?,
            litter_raw_ice: AreaMass::try_new(0.0)
                .map_err(|_| NativeParameterError::InitialSeed)?,
            soil_total_water,
            soil_enthalpy,
        },
    )
    .map_err(|_| NativeParameterError::InitialSeed)
}

fn validate_declaration(declaration: &HydraulicDeclaration) -> Result<(), NativeParameterError> {
    if declaration.source_identity.trim().is_empty()
        || declaration.area_id != PROFILE_AREA_ID
        || declaration.coarse_and_air_convention.trim().is_empty()
    {
        return Err(NativeParameterError::HydraulicDeclaration);
    }
    if declaration.content_basis != HydraulicContentBasis::AbsoluteVolumetric {
        return Err(NativeParameterError::HydraulicBasis);
    }
    if declaration.volume_convention
        != HydraulicVolumeConvention::CorrectedTotalWholeLayerBulkVolume
    {
        return Err(NativeParameterError::HydraulicBasis);
    }
    Ok(())
}

fn validate_source(index: usize, source: CuratedRmeLayer) -> Result<(), NativeParameterError> {
    if !source.thickness_m.is_finite()
        || source.thickness_m <= 0.0
        || !source.carbon_kg_m2.is_finite()
        || source.carbon_kg_m2 < 0.0
        || !source.sand_fraction.is_finite()
        || !source.clay_fraction.is_finite()
        || !(0.0..=1.0).contains(&source.sand_fraction)
        || !(0.0..=1.0).contains(&source.clay_fraction)
        || source.sand_fraction + source.clay_fraction <= 0.0
    {
        return Err(NativeParameterError::CuratedSource { index });
    }
    Ok(())
}

fn validate_hydraulic(
    index: usize,
    expected_thickness_m: f64,
    supplied: DeclaredHydraulicLayer,
) -> Result<(), NativeParameterError> {
    if supplied.index != index || supplied.thickness_m.to_bits() != expected_thickness_m.to_bits() {
        return Err(NativeParameterError::HydraulicGrid { index });
    }
    if !(supplied.porosity.is_finite()
        && supplied.field_capacity_33_kpa.is_finite()
        && supplied.wilting_point_1500_kpa.is_finite()
        && 0.0 < supplied.wilting_point_1500_kpa
        && supplied.wilting_point_1500_kpa < supplied.field_capacity_33_kpa
        && supplied.field_capacity_33_kpa <= supplied.porosity
        && supplied.porosity < 1.0)
    {
        return Err(NativeParameterError::HydraulicDomain { index });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_20220622_analysis_key_selects_only_its_frozen_column() {
        let column = produce_rme_modeled_native_initial_column_for_analysis(
            "20220622T00Z",
            "2066a15fa92ee51cb2987815f4c1629789b1cd27948a3b31ebf1ebb0683a3929",
        )
        .expect("contract-bound 2022 analysis");
        assert_eq!(column.analysis.cycle_utc, "20220622T00Z");
        assert_eq!(
            column.analysis.column_sha256,
            "2066a15fa92ee51cb2987815f4c1629789b1cd27948a3b31ebf1ebb0683a3929"
        );
        assert!(matches!(
            produce_rme_modeled_native_initial_column_for_analysis(
                "20220622T00Z",
                "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1",
            ),
            Err(NativeParameterError::InitialAnalysis)
        ));
    }
}
