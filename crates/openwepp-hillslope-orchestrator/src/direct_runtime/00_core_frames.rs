#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DirectExecutorMode {
    #[default]
    Noop,
    ShadowOnly,
    ProductionDirect,
}

impl DirectExecutorMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Noop => "noop",
            Self::ShadowOnly => "shadow-only",
            Self::ProductionDirect => "production-direct",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectPhaseKind {
    Normalization,
    StorageBounds,
    DecompositionTransition,
    ResiduePartitionTransition,
    AnnualGrowthTransition,
    PerennialGrowthTransition,
    PercolationDeepSeepage,
    Evapotranspiration,
    Drainage,
    LateralTransfer,
    PlantRootUptake,
    RunoffReconciliation,
    StorageReconciliation,
    ClosureDiagnostics,
}

impl DirectPhaseKind {
    pub const ORDERED: [Self; DIRECT_PHASE_COUNT] = [
        Self::Normalization,
        Self::StorageBounds,
        Self::DecompositionTransition,
        Self::ResiduePartitionTransition,
        Self::AnnualGrowthTransition,
        Self::PerennialGrowthTransition,
        Self::PercolationDeepSeepage,
        Self::Evapotranspiration,
        Self::Drainage,
        Self::LateralTransfer,
        Self::PlantRootUptake,
        Self::RunoffReconciliation,
        Self::StorageReconciliation,
        Self::ClosureDiagnostics,
    ];

    #[must_use]
    pub const fn rank(self) -> usize {
        match self {
            Self::Normalization => 0,
            Self::StorageBounds => 1,
            Self::DecompositionTransition => 2,
            Self::ResiduePartitionTransition => 3,
            Self::AnnualGrowthTransition => 4,
            Self::PerennialGrowthTransition => 5,
            Self::PercolationDeepSeepage => 6,
            Self::Evapotranspiration => 7,
            Self::Drainage => 8,
            Self::LateralTransfer => 9,
            Self::PlantRootUptake => 10,
            Self::RunoffReconciliation => 11,
            Self::StorageReconciliation => 12,
            Self::ClosureDiagnostics => 13,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectPhaseLifecycleStatus {
    Executed,
    Hold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectPhaseStatusCount {
    pub phase: DirectPhaseKind,
    pub status: DirectPhaseLifecycleStatus,
    pub count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectRunIdentity {
    pub run_id: u64,
    pub hillslope_id: u32,
    pub lane_count: usize,
    pub day_count: usize,
}

impl DirectRunIdentity {
    pub fn new(
        run_id: u64,
        hillslope_id: u32,
        lane_count: usize,
        day_count: usize,
    ) -> Result<Self, DirectRuntimeError> {
        if lane_count == 0 {
            return Err(DirectRuntimeError::InvalidLaneCount { lane_count });
        }
        if day_count == 0 {
            return Err(DirectRuntimeError::InvalidDayCount { day_count });
        }

        Ok(Self {
            run_id,
            hillslope_id,
            lane_count,
            day_count,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectRunConstructorInputs {
    pub identity: DirectRunIdentity,
    pub lanes: Vec<DirectLaneConstructorInputs>,
    pub phase_plan: DirectPhasePlan,
}

impl DirectRunConstructorInputs {
    #[must_use]
    pub fn new(identity: DirectRunIdentity, lanes: Vec<DirectLaneConstructorInputs>) -> Self {
        Self {
            identity,
            lanes,
            phase_plan: DirectPhasePlan::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectLaneConstructorInputs {
    pub lane_id: u32,
    pub upstream_lane_id: u32,
    pub downstream_lane_id: u32,
    pub upstream_area_ratio: f64,
    pub area_m2: f64,
    pub runoff_publication_q_scale: f64,
    pub runoff_publication_qofe_scale: f64,
    pub runoff_publication_efflen_m: f64,
    pub runoff_publication_cumulative_length_m: f64,
    pub runoff_publication_ofe_length_m: f64,
    pub water: DirectWaterState,
    pub transfer: DirectTransferBuffers,
    pub publication: DirectPublicationFrame,
    pub subsurface_layers: Vec<DirectSubsurfaceLayerState>,
    pub evapotranspiration_stage_state: Option<Box<DirectEvapotranspirationStageState>>,
    pub plant_growth_state: Box<DirectGrowthStateSurface>,
    pub plant_water_stress: f64,
    pub winter_column: Box<DirectWinterColumnState>,
    pub snow_runtime_carry: Option<DirectSnowRuntimeCarry>,
    pub frost_runtime_carry: Option<DirectFrostRuntimeCarry>,
    pub day_inputs: Vec<DirectDayConstructorInputs>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeInitialBiologyReceipt {
    state: DirectGrowthStateSurface,
    water_stress: f64,
    management: std::sync::Arc<openwepp_input_contract::parsers::management::ManagementParseOutput>,
    management_ofe_index: usize,
    management_sha256: Option<String>,
    run_id: Option<u64>,
    lane_index: Option<usize>,
}

impl DirectNativeInitialBiologyReceipt {
    fn v3_management_crop_name(
        &self,
        source_year: usize,
        runtime_day_of_year: u16,
    ) -> Result<String, DirectRuntimeError> {
        let selected = crate::runtime_inputs::select_v3_annual_source_day(
            &self.management,
            self.management_ofe_index,
            source_year,
            runtime_day_of_year,
        )
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v3.management_selection",
        })?;
        let yearly_ref = selected
            .schedule
            .slots
            .first()
            .and_then(|slot| slot.yearly_refs.first())
            .copied()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_selection",
            })?;
        let yearly =
            selected
                .registries
                .yearlies
                .get(yearly_ref.checked_sub(1).ok_or(
                    DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v3.management_selection",
                    },
                )?)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.management_selection",
                })?;
        let openwepp_input_contract::parsers::management::YearlyScenarioData::Cropland(crop) =
            &yearly.data
        else {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_selection",
            });
        };
        selected
            .registries
            .plants
            .get(
                crop.itype
                    .checked_sub(1)
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v3.management_selection",
                    })?,
            )
            .map(|plant| plant.meta.name.clone())
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_selection",
            })
    }

    pub fn from_managed_inputs(
        management: &openwepp_input_contract::parsers::management::ManagementParseOutput,
        management_ofe_index: usize,
    ) -> Result<Self, DirectRuntimeError> {
        Self::from_shared_managed_inputs(
            std::sync::Arc::new(management.clone()),
            management_ofe_index,
        )
    }

    pub fn bind_v3_management_source(
        &mut self,
        management_utf8: &str,
        sha256: String,
    ) -> Result<(), DirectRuntimeError> {
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_sha256",
            });
        }
        let digest = <sha2::Sha256 as sha2::Digest>::digest(management_utf8.as_bytes());
        if format!("{digest:x}") != sha256 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_sha256",
            });
        }
        let parsed = openwepp_input_contract::parsers::management::parse_management_from_str(
            management_utf8,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "native_initial_biology.management_source",
        })?;
        let parsed = std::sync::Arc::new(parsed);
        let projection =
            crate::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
                &parsed,
                self.management_ofe_index,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_source",
            })?;
        self.state = projection.direct_initial_growth_state().map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_source",
            }
        })?;
        self.management = parsed;
        self.management_sha256 = Some(sha256);
        Ok(())
    }

    pub fn from_shared_managed_inputs(
        management: std::sync::Arc<
            openwepp_input_contract::parsers::management::ManagementParseOutput,
        >,
        management_ofe_index: usize,
    ) -> Result<Self, DirectRuntimeError> {
        let _initial_scenario_index = management
            .schedule
            .ofe_initial_refs
            .get(management_ofe_index.checked_sub(1).ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_initial_biology.management_ofe",
                },
            )?)
            .copied()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_ofe",
            })?;
        let projection =
            crate::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
                &management,
                management_ofe_index,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management",
            })?;
        let state = projection.direct_initial_growth_state().map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.state",
            }
        })?;
        Ok(Self {
            state,
            water_stress: 1.0,
            management,
            management_ofe_index,
            management_sha256: None,
            run_id: None,
            lane_index: None,
        })
    }

    #[must_use]
    pub const fn run_id(&self) -> Option<u64> {
        self.run_id
    }
    #[must_use]
    pub const fn lane_index(&self) -> Option<usize> {
        self.lane_index
    }
    #[must_use]
    pub const fn management_ofe_index(&self) -> usize {
        self.management_ofe_index
    }
    #[must_use]
    pub const fn is_inidat_cold_start(&self) -> bool {
        true
    }
    #[must_use]
    pub const fn water_stress(&self) -> f64 {
        self.water_stress
    }
    #[must_use]
    pub const fn state(&self) -> &DirectGrowthStateSurface {
        &self.state
    }

    pub fn native_cropland_residue_seed(
        &self,
    ) -> Result<crate::runtime_inputs::DirectNativeCroplandResidueSeed, DirectRuntimeError> {
        crate::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
            &self.management,
            self.management_ofe_index,
        )
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "native_initial_biology.management",
        })?
        .native_cropland_residue_seed
        .ok_or(DirectRuntimeError::DirectDomainViolation {
            field: "native_cropland_residue_seed.management",
        })
    }
    #[must_use]
    pub fn v3_management_sha256(&self) -> Option<&str> {
        self.management_sha256.as_deref()
    }

    /// Rebuild the annual operands from the retained parsed management source.
    /// The evolving state and sealed Ws deliberately come from the live lane,
    /// not from this cold-start receipt.
    /// Builds the source-derived annual inputs without binding or mutating a
    /// run frame.  Historical V5 readback uses this narrow pure boundary to
    /// verify an already-published day; it cannot create an accepted seal.
    pub fn annual_growth_inputs(
        &self,
        state_before: DirectGrowthStateSurface,
        water_stress: f64,
        weather: &crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
    ) -> Result<crate::DirectGrowthInputs<crate::DeferredEtDemand>, DirectRuntimeError> {
        let selected = crate::runtime_inputs::select_v3_annual_source_day(
            &self.management,
            self.management_ofe_index,
            weather.source_year,
            weather.runtime_day_of_year,
        )
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v3.management_selection",
        })?;
        let surfaces =
            crate::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
                &selected, 1,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt",
            })?;
        surfaces
            .direct_native_annual_growth_inputs(state_before, water_stress, weather)
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt",
            })
    }

    fn bind(
        mut self,
        run_id: u64,
        lane_index: usize,
        state: &DirectGrowthStateSurface,
        water_stress: f64,
    ) -> Result<Self, DirectRuntimeError> {
        if self.management_ofe_index != lane_index + 1 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.management_ofe_index",
            });
        }
        if self.run_id.is_some() || self.lane_index.is_some() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.already_bound",
            });
        }
        if self.state != *state {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.state",
            });
        }
        if self.water_stress.to_bits() != water_stress.to_bits() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.water_stress",
            });
        }
        self.run_id = Some(run_id);
        self.lane_index = Some(lane_index);
        Ok(self)
    }

    fn bind_v4_connected(
        mut self,
        run_id: u64,
        lane_index: usize,
        state: &DirectGrowthStateSurface,
        water_stress: f64,
    ) -> Result<Self, DirectRuntimeError> {
        if self.management_ofe_index != 1 || self.management_sha256.is_none() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.v4_management_source",
            });
        }
        if self.run_id.is_some() || self.lane_index.is_some() || self.state != *state
            || self.water_stress.to_bits() != water_stress.to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_initial_biology.v4_binding",
            });
        }
        self.run_id = Some(run_id);
        self.lane_index = Some(lane_index);
        Ok(self)
    }
}

/// Immutable identity and fully supplied initial state for one native column.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundInitialColumn {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub parameters: crate::native_ground::NativeGroundParameters,
    pub state: crate::native_ground::NativeGroundState,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DirectNativeGroundBinding {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
}

/// Immutable packet identity shared by the native thermal, WB14, and PMET
/// witnesses. Times are explicit typed support bounds; day identity is never
/// inferred from an absolute timestamp.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundDayIdentity {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub calendar_date: String,
    pub day_index: usize,
    pub start: openwepp_unit_boundary::ElapsedTimeSeconds,
    pub end: openwepp_unit_boundary::ElapsedTimeSeconds,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundOwner {
    restart: Option<Box<DirectNativeRestartInputs>>,
    pub consumer: Box<crate::native_ground::NativeGroundConsumer>,
    pub binding: DirectNativeGroundBinding,
    supplied_binding: Option<crate::supplied_native_contract::Binding>,
    generic_cold_run_seal: Option<crate::supplied_native_contract::DirectGenericColdRunSeal>,
    supplied_litter_sources: Option<[String; 3]>,
    supplied_receipt_ids: std::collections::BTreeSet<String>,
    /// Private RESIDUE custody carried atomically with the native column.
    native_cropland_residue_custody: Option<DirectNativeCroplandResidueCustody>,
    /// Tentative pre-hourly event retained with the boxed native owner until
    /// receipt inventory construction succeeds.
    native_material_event: Option<Box<DirectNativeMaterialEvent>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectNativeCroplandResidueCustody {
    /// Authenticated source TOTAL/physical/numerical custody.  It owns the
    /// complete five-pool history; native receives only its sealed flat event.
    pub material: crate::direct_runtime::NativeMaterialCustody,
    pub residue_id: u32,
    pub oratea: f64,
    pub orater: f64,
    pub fact: f64,
    pub raw_dead_root_kg_m2: f64,
    pub raw_buried_kg_m2: f64,
    pub dry_density_kg_m3: f64,
    pub interrill_weight: f64,
    pub root_export_kg_m2: f64,
    pub buried_export_kg_m2: f64,
    /// Immutable qualified day-zero hydraulic references.  They are never
    /// re-derived from mutable lane/packet surfaces.
    hydraulic_references: Vec<crate::direct_runtime::DirectSubsurfaceLayerState>,
    genesis: DirectNativeMaterialGenesis,
    history: Vec<DirectNativeMaterialDay>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialDay {
    pub identity: DirectNativeGroundDayIdentity,
    pub event: DirectNativeMaterialEvent,
    pub precipitation_m: f64,
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    pub temperature_factor: f64,
    pub standing_water_factor: f64,
    pub flat_water_factor: f64,
    /// Actual NG50 environmental factors used by the committed transition:
    /// standing then flat/rill/ridge/buried/root in pool order.
    pub environment: [f64; 5],
    pub operations: [crate::direct_runtime::NativeMaterialPoolOperation; 5],
    pub pools_before: [crate::direct_runtime::NativeMaterialSplitMass; 5],
    pub pools_after: [crate::direct_runtime::NativeMaterialSplitMass; 5],
    pub receivers: DirectNativeMaterialReceivers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialFlatReceiver {
    pub receiver_id: String,
    pub receiver_lineage: String,
    pub source_pools: [crate::direct_runtime::NativeMaterialPool; 2],
    pub consumed_mass_kg_m2: f64,
    pub signed_enthalpy_j_m2: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialMassReceiver {
    pub receiver_id: String,
    pub receiver_lineage: String,
    pub source_pool: crate::direct_runtime::NativeMaterialPool,
    pub consumed_mass_kg_m2: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialReceivers {
    pub flat: DirectNativeMaterialFlatReceiver,
    pub root: DirectNativeMaterialMassReceiver,
    pub buried: DirectNativeMaterialMassReceiver,
}

/// Immutable NP25 source genesis, retained independently of evolving pools.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectNativeMaterialGenesis {
    pub management_sha256: String,
    pub management_ofe_index: usize,
    pub initial_source_index: usize,
    pub imodel: u8,
    pub residue_id: u32,
    pub cover_coefficient: f64,
    pub rtyp: usize,
    pub raw_rspace_m: f64,
    pub raw_width_m: f64,
    pub raw_ridge_cover: f64,
    pub raw_rill_cover: f64,
    pub rspace_m: f64,
    pub width_m: f64,
    pub ridge_cover: f64,
    pub rill_cover: f64,
    pub interrill_weight: f64,
    pub oratea_per_day: f64,
    pub orater_per_day: f64,
    pub fact: f64,
    pub raw_dead_root_kg_m2: f64,
    pub raw_buried_kg_m2: f64,
    pub dry_density_kg_m3: f64,
    pub initial_pools: [crate::direct_runtime::NativeMaterialSplitMass; 5],
    pub source_flat_mass_kg_m2: f64,
}

/// Immutable material genesis reconstructed from parsed management before any
/// native owner is created.  Public readback uses this same projection as the
/// installer; it never obtains genesis by deserializing private custody.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialGenesisProjection {
    pub genesis: DirectNativeMaterialGenesis,
    pub initial_pools: [crate::direct_runtime::NativeMaterialSplitMass; 5],
    pub physical_flat_mass_kg_m2: f64,
}

fn valid_native_cropland_residue_seed(
    seed: &crate::runtime_inputs::DirectNativeCroplandResidueSeed,
) -> bool {
    (0.0..=1.0).contains(&seed.interrill_weight)
        && seed.residue_id != 0
        && seed.oratea.is_finite() && seed.oratea >= 0.0
        && seed.orater.is_finite() && seed.orater >= 0.0
        && seed.fact.is_finite() && (0.0..=1.0).contains(&seed.fact)
        && seed.interrill_mass_kg_m2.is_finite() && seed.interrill_mass_kg_m2 >= 0.0
        && seed.rill_mass_kg_m2.is_finite() && seed.rill_mass_kg_m2 >= 0.0
        && seed.root_mass_kg_m2.is_finite() && seed.root_mass_kg_m2 >= 0.0
        && seed.buried_mass_kg_m2.is_finite() && seed.buried_mass_kg_m2 >= 0.0
        && matches!(seed.rtyp, 1 | 2)
        && seed.raw_rspace_m.is_finite() && seed.raw_width_m.is_finite()
        && seed.raw_ridge_cover.is_finite() && seed.raw_rill_cover.is_finite()
        && seed.rspace_m.is_finite() && seed.rspace_m > 0.0
        && seed.width_m.is_finite() && (0.0..=seed.rspace_m).contains(&seed.width_m)
        && seed.ridge_cover.is_finite() && seed.rill_cover.is_finite()
        && (0.0..=0.999).contains(&seed.ridge_cover)
        && (0.0..=0.999).contains(&seed.rill_cover)
        && seed.interrill_weight.to_bits() == ((seed.rspace_m - seed.width_m) / seed.rspace_m).to_bits()
}

pub fn project_native_cropland_material_genesis(
    seed: &crate::runtime_inputs::DirectNativeCroplandResidueSeed,
    management_sha256: String,
    management_ofe_index: usize,
    litter_dry_density_kg_m3: f64,
) -> Result<DirectNativeMaterialGenesisProjection, DirectRuntimeError> {
    if management_sha256.len() != 64
        || !management_sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        || management_ofe_index != 1
        || !valid_native_cropland_residue_seed(seed)
        || !litter_dry_density_kg_m3.is_finite()
        || litter_dry_density_kg_m3 <= 0.0
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_cropland_residue_seed",
        });
    }
    let physical_flat_mass_kg_m2 = seed.interrill_weight * seed.interrill_mass_kg_m2
        + (1.0 - seed.interrill_weight) * seed.rill_mass_kg_m2;
    let initial_pools = [
        crate::direct_runtime::NativeMaterialSplitMass {
            total_kg_m2: 0.0,
            physical_kg_m2: 0.0,
            numerical_kg_m2: 0.0,
        },
        crate::direct_runtime::NativeMaterialSplitMass { total_kg_m2: seed.rill_mass_kg_m2, physical_kg_m2: seed.rill_mass_kg_m2, numerical_kg_m2: 0.0 },
        crate::direct_runtime::NativeMaterialSplitMass { total_kg_m2: seed.interrill_mass_kg_m2, physical_kg_m2: seed.interrill_mass_kg_m2, numerical_kg_m2: 0.0 },
        crate::direct_runtime::NativeMaterialSplitMass { total_kg_m2: seed.buried_mass_kg_m2, physical_kg_m2: seed.buried_mass_kg_m2, numerical_kg_m2: 0.0 },
        crate::direct_runtime::NativeMaterialSplitMass { total_kg_m2: seed.root_mass_kg_m2, physical_kg_m2: seed.root_mass_kg_m2, numerical_kg_m2: 0.0 },
    ];
    Ok(DirectNativeMaterialGenesisProjection {
        genesis: DirectNativeMaterialGenesis {
            management_sha256,
            management_ofe_index,
            initial_source_index: seed.initial_source_index,
            imodel: 1,
            residue_id: seed.residue_id,
            cover_coefficient: seed.cover_coefficient,
            rtyp: seed.rtyp,
            raw_rspace_m: seed.raw_rspace_m,
            raw_width_m: seed.raw_width_m,
            raw_ridge_cover: seed.raw_ridge_cover,
            raw_rill_cover: seed.raw_rill_cover,
            rspace_m: seed.rspace_m,
            width_m: seed.width_m,
            ridge_cover: seed.ridge_cover,
            rill_cover: seed.rill_cover,
            interrill_weight: seed.interrill_weight,
            oratea_per_day: seed.oratea,
            orater_per_day: seed.orater,
            fact: seed.fact,
            raw_dead_root_kg_m2: seed.root_mass_kg_m2,
            raw_buried_kg_m2: seed.buried_mass_kg_m2,
            dry_density_kg_m3: litter_dry_density_kg_m3,
            initial_pools,
            source_flat_mass_kg_m2: physical_flat_mass_kg_m2,
        },
        initial_pools,
        physical_flat_mass_kg_m2,
    })
}

/// Closed material-owner custody embedded in `NativeVegetatedMidnightV3`.
/// The day records themselves remain private to Direct; their three
/// externally consumed identities are retained here beside the complete
/// recurrence history so a checkpoint cannot omit or substitute a receiver.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeCroplandResidueCustodyV3Dto {
    schema: String,
    version: u8,
    material: crate::direct_runtime::decomposition::NativeMaterialCustodyV3Dto,
    residue_id: u32,
    oratea: f64,
    orater: f64,
    fact: f64,
    raw_dead_root_kg_m2: f64,
    raw_buried_kg_m2: f64,
    dry_density_kg_m3: f64,
    interrill_weight: f64,
    root_export_kg_m2: f64,
    buried_export_kg_m2: f64,
    hydraulic_references: Vec<crate::direct_runtime::DirectSubsurfaceLayerState>,
    genesis: DirectNativeMaterialGenesis,
    /// Full dated custody, not merely the receiver identities.  The nested
    /// report/phase values stay private to Direct and are reconstructed before
    /// a restored owner is eligible for installation.
    days: Vec<DirectNativeMaterialDayV3Dto>,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeMaterialDayV3Dto { identity: DirectNativeMaterialIdentityV3Dto, event: DirectNativeMaterialEventV3Dto, precipitation_m: f64, temperature_max_c: f64, temperature_min_c: f64, temperature_factor: f64, standing_water_factor: f64, flat_water_factor: f64, environment: [f64; 5], operations: [crate::direct_runtime::NativeMaterialPoolOperation; 5], pools_before: [crate::direct_runtime::NativeMaterialSplitMass; 5], pools_after: [crate::direct_runtime::NativeMaterialSplitMass; 5], receivers: DirectNativeMaterialReceiversV3Dto }
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeMaterialReceiversV3Dto { flat_id: String, flat_lineage: String, flat_mass: f64, flat_enthalpy: f64, flat_pools: [crate::direct_runtime::NativeMaterialPool; 2], root_id: String, root_lineage: String, root_mass: f64, root_pool: crate::direct_runtime::NativeMaterialPool, buried_id: String, buried_lineage: String, buried_mass: f64, buried_pool: crate::direct_runtime::NativeMaterialPool }
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeMaterialIdentityV3Dto { source_id: String, provider_id: String, tile_id: String, area_id: String, calendar_date: String, day_index: usize, start_s: f64, end_s: f64 }
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeMaterialEventV3Dto { report: crate::native_ground::NativeGroundDryResidueEventReportV3Dto, parameters_before: crate::native_ground::NativeGroundParametersDto, parameters_after: crate::native_ground::NativeGroundParametersDto, pre_soil_phases: Vec<[f64; 2]>, post_soil_phases: Vec<[f64; 2]>, wcf_cells: Vec<[f64; 10]>, flat_water_factor: f64, genesis: DirectNativeMaterialGenesis }

fn same_native_wcf(left: &crate::direct_runtime::NativeCroplandWcf, right: &crate::direct_runtime::NativeCroplandWcf) -> bool {
    left.flat_water_factor.to_bits() == right.flat_water_factor.to_bits() && left.cells.iter().zip(right.cells).all(|(a,b)| a.layer_index == b.layer_index && [a.above_residual_liquid_m,a.residual_anchor_m,a.residual_reference_m,a.residual_theta,a.depth_m,a.frozen_depth_m,a.porosity,a.total_liquid_contribution_m,a.liquid_projection_residual_m].iter().zip([b.above_residual_liquid_m,b.residual_anchor_m,b.residual_reference_m,b.residual_theta,b.depth_m,b.frozen_depth_m,b.porosity,b.total_liquid_contribution_m,b.liquid_projection_residual_m]).all(|(x,y)| x.to_bits()==y.to_bits()))
}

/// Canonical source identity and Ridge-first material event projection (NG50).
#[must_use]
pub fn native_material_dry_event(
    identity: &DirectNativeGroundDayIdentity,
    residue_id: u32,
    interrill_weight: f64,
    dry_mass_before: f64,
    pools: &[crate::direct_runtime::NativeMaterialSplitMass; 5],
    operations: &[crate::direct_runtime::NativeMaterialPoolOperation; 5],
) -> crate::native_ground::NativeGroundDryResidueEvent {
    let ridge = crate::direct_runtime::NativeMaterialPool::Ridge as usize;
    let rill = crate::direct_runtime::NativeMaterialPool::Rill as usize;
    let after_flat = interrill_weight * pools[ridge].physical_kg_m2
        + (1.0 - interrill_weight) * pools[rill].physical_kg_m2;
    let loss = interrill_weight * operations[ridge].physical_loss_kg_m2
        + (1.0 - interrill_weight) * operations[rill].physical_loss_kg_m2;
    crate::native_ground::NativeGroundDryResidueEvent {
                custody_id: format!(
                    "{}:{}:{}:surface-decay",
                    identity.source_id, identity.day_index, residue_id
                ),
                provider_id: identity.provider_id.clone(),
                area_id: identity.area_id.clone(),
                time_s: identity.start.as_seconds(),
                source_date: identity.calendar_date.clone(),
                residue_id,
                support_id: "source-upper-0.20m".into(),
                source_dry_mass_before_kg_m2: dry_mass_before,
                source_dry_mass_after_kg_m2: after_flat,
                physical_loss_kg_m2: loss,
                receiver_lineage: "residue-physical-decay-external".into(),
                root_receiver_id: format!(
                    "{}:{}:{}:root-decay",
                    identity.source_id, identity.day_index, residue_id
                ),
                root_receiver_lineage: "residue-root-decay-external".into(),
                root_physical_loss_kg_m2: operations
                    [crate::direct_runtime::NativeMaterialPool::Root as usize]
                    .physical_loss_kg_m2,
                buried_receiver_id: format!(
                    "{}:{}:{}:buried-decay",
                    identity.source_id, identity.day_index, residue_id
                ),
                buried_receiver_lineage: "residue-buried-decay-external".into(),
                buried_physical_loss_kg_m2: operations
                    [crate::direct_runtime::NativeMaterialPool::Buried as usize]
                    .physical_loss_kg_m2,
            }
}

impl DirectNativeCroplandResidueCustody {
    fn export_v3_dto(&self) -> Result<DirectNativeCroplandResidueCustodyV3Dto, DirectRuntimeError> {
        if self.history.len() != self.material.history_len() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.history",
            });
        }
        Ok(DirectNativeCroplandResidueCustodyV3Dto {
            schema: "openwepp.native-vegetated-material-custody".into(),
            version: 3,
            material: self.material.export_v3_dto()?,
            residue_id: self.residue_id,
            oratea: self.oratea,
            orater: self.orater,
            fact: self.fact,
            raw_dead_root_kg_m2: self.raw_dead_root_kg_m2,
            raw_buried_kg_m2: self.raw_buried_kg_m2,
            dry_density_kg_m3: self.dry_density_kg_m3,
            interrill_weight: self.interrill_weight,
            root_export_kg_m2: self.root_export_kg_m2,
            buried_export_kg_m2: self.buried_export_kg_m2,
            hydraulic_references: self.hydraulic_references.clone(),
            genesis: self.genesis.clone(),
            days: self.history.iter().map(DirectNativeMaterialDayV3Dto::from_day).collect(),
        })
    }
    fn restore_v3_dto(dto: DirectNativeCroplandResidueCustodyV3Dto) -> Result<Self, DirectRuntimeError> {
        if dto.schema != "openwepp.native-vegetated-material-custody" || dto.version != 3 || dto.residue_id == 0 || dto.genesis.residue_id != dto.residue_id { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.custody" }); }
        if ![dto.oratea, dto.orater, dto.fact, dto.raw_dead_root_kg_m2, dto.raw_buried_kg_m2, dto.dry_density_kg_m3, dto.interrill_weight, dto.root_export_kg_m2, dto.buried_export_kg_m2].iter().all(|value| value.is_finite())
            || dto.oratea < 0.0 || dto.orater < 0.0 || !(0.0..=1.0).contains(&dto.fact)
            || dto.raw_dead_root_kg_m2 < 0.0 || dto.raw_buried_kg_m2 < 0.0 || dto.dry_density_kg_m3 <= 0.0
            || !(0.0..=1.0).contains(&dto.interrill_weight) || dto.root_export_kg_m2 < 0.0 || dto.buried_export_kg_m2 < 0.0
            || dto.oratea.to_bits() != dto.genesis.oratea_per_day.to_bits() || dto.orater.to_bits() != dto.genesis.orater_per_day.to_bits()
            || dto.fact.to_bits() != dto.genesis.fact.to_bits() || dto.raw_dead_root_kg_m2.to_bits() != dto.genesis.raw_dead_root_kg_m2.to_bits() || dto.raw_buried_kg_m2.to_bits() != dto.genesis.raw_buried_kg_m2.to_bits() || dto.dry_density_kg_m3.to_bits() != dto.genesis.dry_density_kg_m3.to_bits()
            || dto.interrill_weight.to_bits() != dto.genesis.interrill_weight.to_bits() || dto.hydraulic_references.is_empty() { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.genesis" }); }
        let material = crate::direct_runtime::NativeMaterialCustody::restore_v3_dto(dto.material)?;
        if dto.days.len() != material.history_len() { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.custody" }); }
        let mut history: Vec<DirectNativeMaterialDay> = Vec::with_capacity(dto.days.len());
        let mut cumulative_root_export = 0.0;
        let mut cumulative_buried_export = 0.0;
        for (index, day) in dto.days.into_iter().enumerate() {
            let mut day = day.into_day()?;
            if day.identity.day_index != index || (index > 0 && day.identity.start.as_seconds().to_bits() != history[index - 1].identity.end.as_seconds().to_bits()) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.history" }); }
            let expected_wcf = crate::direct_runtime::native_cropland_flat_residue_water_factor(&day.event.pre_soil_phases, &day.event.parameters_before, &dto.hydraulic_references)?;
            if !same_native_wcf(&expected_wcf, &day.event.wcf) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.wcf" }); }
            let expected_environment = crate::direct_runtime::cropland_residue_environment_audit(day.temperature_max_c, day.temperature_min_c, day.precipitation_m, day.event.wcf.flat_water_factor)?;
            if !v3_custody_bits_match(&day.event.genesis, &dto.genesis)
                || day.temperature_factor.to_bits() != expected_environment.temperature_factor.to_bits()
                || day.standing_water_factor.to_bits() != expected_environment.standing_water_factor.to_bits()
                || day.flat_water_factor.to_bits() != expected_environment.flat_water_factor.to_bits()
                || !day.environment.iter().zip([expected_environment.standing_environment, expected_environment.flat_environment, expected_environment.flat_environment, expected_environment.flat_environment, expected_environment.flat_environment]).all(|(actual, expected)| actual.to_bits() == expected.to_bits())
            { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.environment" }); }
            let input = material.history_input(index).ok_or(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.history" })?;
            if input.oratea_per_day.to_bits() != dto.oratea.to_bits() || input.orater_per_day.to_bits() != dto.orater.to_bits() || input.fact.to_bits() != dto.fact.to_bits() || input.source_residue_index != dto.residue_id || !material.history_pools_after(index).is_some_and(|pools| v3_custody_bits_match(&pools, &day.pools_after)) || !material.history_entry_matches(index, &day.pools_before, &day.environment, &day.operations) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.history" }); }
            let ridge = crate::direct_runtime::NativeMaterialPool::Ridge as usize;
            let rill = crate::direct_runtime::NativeMaterialPool::Rill as usize;
            let root = crate::direct_runtime::NativeMaterialPool::Root as usize;
            let buried = crate::direct_runtime::NativeMaterialPool::Buried as usize;
            let flat_loss = dto.interrill_weight * day.operations[ridge].physical_loss_kg_m2 + (1.0 - dto.interrill_weight) * day.operations[rill].physical_loss_kg_m2;
            if day.receivers.flat.consumed_mass_kg_m2.to_bits() != flat_loss.to_bits()
                || day.receivers.root.consumed_mass_kg_m2.to_bits() != day.operations[root].physical_loss_kg_m2.to_bits()
                || day.receivers.buried.consumed_mass_kg_m2.to_bits() != day.operations[buried].physical_loss_kg_m2.to_bits()
            { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_operation" }); }
            let expected_event = native_material_dry_event(
                &day.identity, dto.residue_id, dto.interrill_weight,
                day.event.parameters_before.litter_depth_m * day.event.parameters_before.litter_dry_density_kg_m3,
                &day.pools_after, &day.operations,
            );
            let (expected_parameters, expected_report) = crate::native_ground::calculate_dry_residue_event(
                &day.event.report.prestate, &day.event.parameters_before, &expected_event,
            ).map_err(DirectRuntimeError::NativeGroundAdmission)?;
            if !v3_custody_bits_match(
                &crate::native_ground::dry_residue_report_to_v3_dto(&expected_report),
                &crate::native_ground::dry_residue_report_to_v3_dto(&day.event.report),
            ) || !v3_custody_bits_match(
                &crate::native_ground::parameters_to_dto(&expected_parameters),
                &crate::native_ground::parameters_to_dto(&day.event.parameters_after),
            ) {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.dry_report" });
            }
            cumulative_root_export += day.operations[root].physical_loss_kg_m2;
            cumulative_buried_export += day.operations[buried].physical_loss_kg_m2;
            day.event.history.clone_from(&history);
            history.push(day);
        }
        if cumulative_root_export.to_bits() != dto.root_export_kg_m2.to_bits() || cumulative_buried_export.to_bits() != dto.buried_export_kg_m2.to_bits() { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_export" }); }
        Ok(Self { material, residue_id: dto.residue_id, oratea: dto.oratea, orater: dto.orater, fact: dto.fact, raw_dead_root_kg_m2: dto.raw_dead_root_kg_m2, raw_buried_kg_m2: dto.raw_buried_kg_m2, dry_density_kg_m3: dto.dry_density_kg_m3, interrill_weight: dto.interrill_weight, root_export_kg_m2: dto.root_export_kg_m2, buried_export_kg_m2: dto.buried_export_kg_m2, hydraulic_references: dto.hydraulic_references, genesis: dto.genesis, history })
    }
}
impl DirectNativeMaterialDayV3Dto {
    fn from_day(day: &DirectNativeMaterialDay) -> Self {
        let event = &day.event;
        let wcf_cells = event.wcf.cells.iter().map(|cell| [f64::from(cell.layer_index), cell.above_residual_liquid_m, cell.residual_anchor_m, cell.residual_reference_m, cell.residual_theta, cell.depth_m, cell.frozen_depth_m, cell.porosity, cell.total_liquid_contribution_m, cell.liquid_projection_residual_m]).collect();
        Self { identity: DirectNativeMaterialIdentityV3Dto { source_id: day.identity.source_id.clone(), provider_id: day.identity.provider_id.clone(), tile_id: day.identity.tile_id.clone(), area_id: day.identity.area_id.clone(), calendar_date: day.identity.calendar_date.clone(), day_index: day.identity.day_index, start_s: day.identity.start.as_seconds(), end_s: day.identity.end.as_seconds() }, event: DirectNativeMaterialEventV3Dto { report: crate::native_ground::dry_residue_report_to_v3_dto(&event.report), parameters_before: crate::native_ground::parameters_to_dto(&event.parameters_before), parameters_after: crate::native_ground::parameters_to_dto(&event.parameters_after), pre_soil_phases: event.pre_soil_phases.iter().map(|phase| [phase.liquid.as_kg_m2(), phase.ice.as_kg_m2()]).collect(), post_soil_phases: event.post_soil_phases.iter().map(|phase| [phase.liquid.as_kg_m2(), phase.ice.as_kg_m2()]).collect(), wcf_cells, flat_water_factor: event.wcf.flat_water_factor, genesis: event.genesis.clone() }, precipitation_m: day.precipitation_m, temperature_max_c: day.temperature_max_c, temperature_min_c: day.temperature_min_c, temperature_factor: day.temperature_factor, standing_water_factor: day.standing_water_factor, flat_water_factor: day.flat_water_factor, environment: day.environment, operations: day.operations, pools_before: day.pools_before, pools_after: day.pools_after, receivers: DirectNativeMaterialReceiversV3Dto { flat_id: day.receivers.flat.receiver_id.clone(), flat_lineage: day.receivers.flat.receiver_lineage.clone(), flat_mass: day.receivers.flat.consumed_mass_kg_m2, flat_enthalpy: day.receivers.flat.signed_enthalpy_j_m2, flat_pools: day.receivers.flat.source_pools, root_id: day.receivers.root.receiver_id.clone(), root_lineage: day.receivers.root.receiver_lineage.clone(), root_mass: day.receivers.root.consumed_mass_kg_m2, root_pool: day.receivers.root.source_pool, buried_id: day.receivers.buried.receiver_id.clone(), buried_lineage: day.receivers.buried.receiver_lineage.clone(), buried_mass: day.receivers.buried.consumed_mass_kg_m2, buried_pool: day.receivers.buried.source_pool } }
    }
    fn into_day(self) -> Result<DirectNativeMaterialDay, DirectRuntimeError> {
        let identity = self.identity;
        if identity.source_id.is_empty() || identity.provider_id.is_empty() || identity.tile_id.is_empty() || identity.area_id.is_empty() || identity.calendar_date.is_empty() || !identity.start_s.is_finite() || !identity.end_s.is_finite() || identity.end_s < identity.start_s { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.day_identity" }); }
        let event = self.event;
        let phase = |values: [f64; 2]| -> Result<crate::native_ground::NativeGroundSoilPhase, DirectRuntimeError> { Ok(crate::native_ground::NativeGroundSoilPhase { liquid: openwepp_unit_boundary::AreaMass::try_new(values[0]).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.phase" })?, ice: openwepp_unit_boundary::AreaMass::try_new(values[1]).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.phase" })? }) };
        let cells: [crate::direct_runtime::NativeCroplandWcfCell; 4] = event.wcf_cells.into_iter().map(|v| { if v.iter().any(|x| !x.is_finite()) || v[0].to_bits() == (-0.0_f64).to_bits() || v[0] < 0.0 || v[0] > f64::from(u32::MAX) || v[0].fract() != 0.0 { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.wcf" }); } // The preceding guard establishes a finite, nonnegative, integral u32 value.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let layer_index = v[0] as u32;
        Ok(crate::direct_runtime::NativeCroplandWcfCell { layer_index, above_residual_liquid_m: v[1], residual_anchor_m: v[2], residual_reference_m: v[3], residual_theta: v[4], depth_m: v[5], frozen_depth_m: v[6], porosity: v[7], total_liquid_contribution_m: v[8], liquid_projection_residual_m: v[9] }) }).collect::<Result<Vec<_>, _>>()?.try_into().map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.wcf" })?;
        let report = crate::native_ground::dry_residue_report_from_v3_dto(event.report).map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let parameters_before = crate::native_ground::parameters_from_dto(event.parameters_before).map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let parameters_after = crate::native_ground::parameters_from_dto(event.parameters_after).map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let pre_soil_phases = event.pre_soil_phases.into_iter().map(phase).collect::<Result<Vec<_>, _>>()?.into_boxed_slice();
        let post_soil_phases = event.post_soil_phases.into_iter().map(phase).collect::<Result<Vec<_>, _>>()?.into_boxed_slice();
        let same_phases = |left: &[crate::native_ground::NativeGroundSoilPhase], right: &[crate::native_ground::NativeGroundSoilPhase]| left.len() == right.len() && left.iter().zip(right).all(|(left,right)| left.liquid.as_kg_m2().to_bits() == right.liquid.as_kg_m2().to_bits() && left.ice.as_kg_m2().to_bits() == right.ice.as_kg_m2().to_bits());
        if pre_soil_phases.len() != parameters_before.soil_depth_m.len() || post_soil_phases.len() != parameters_after.soil_depth_m.len() || report.prestate.validate(&parameters_before).is_err() || report.poststate.validate(&parameters_after).is_err() || !same_phases(crate::native_ground::project_native_ground_soil_phases(&report.prestate, &parameters_before).map_err(DirectRuntimeError::NativeGroundAdmission)?.as_slice(), pre_soil_phases.as_ref()) || !same_phases(crate::native_ground::project_native_ground_soil_phases(&report.poststate, &parameters_after).map_err(DirectRuntimeError::NativeGroundAdmission)?.as_slice(), post_soil_phases.as_ref()) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.phase_count" }); }
        let receivers = self.receivers;
        if receivers.flat_id.is_empty() || receivers.root_id.is_empty() || receivers.buried_id.is_empty() || receivers.flat_id == receivers.root_id || receivers.flat_id == receivers.buried_id || receivers.root_id == receivers.buried_id || [receivers.flat_mass, receivers.flat_enthalpy, receivers.root_mass, receivers.buried_mass].iter().any(|value| !value.is_finite()) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receivers" }); }
        if receivers.flat_lineage.is_empty() || receivers.root_lineage.is_empty() || receivers.buried_lineage.is_empty() || receivers.flat_pools != [crate::direct_runtime::NativeMaterialPool::Ridge, crate::direct_runtime::NativeMaterialPool::Rill] || receivers.root_pool != crate::direct_runtime::NativeMaterialPool::Root || receivers.buried_pool != crate::direct_runtime::NativeMaterialPool::Buried || receivers.flat_mass < 0.0 || receivers.root_mass < 0.0 || receivers.buried_mass < 0.0 || report.flat_receiver.receiver_id != receivers.flat_id || report.flat_receiver.receiver_lineage != receivers.flat_lineage || report.flat_receiver.mass_kg_m2.to_bits() != receivers.flat_mass.to_bits() || report.root_receiver.receiver_id != receivers.root_id || report.root_receiver.receiver_lineage != receivers.root_lineage || report.root_receiver.mass_kg_m2.to_bits() != receivers.root_mass.to_bits() || report.buried_receiver.receiver_id != receivers.buried_id || report.buried_receiver.receiver_lineage != receivers.buried_lineage || report.buried_receiver.mass_kg_m2.to_bits() != receivers.buried_mass.to_bits() || report.external_energy_j_m2.to_bits() != receivers.flat_enthalpy.to_bits() || report.event.root_receiver_id != receivers.root_id || report.event.buried_receiver_id != receivers.buried_id || report.event.root_receiver_lineage != receivers.root_lineage || report.event.buried_receiver_lineage != receivers.buried_lineage || report.event.root_physical_loss_kg_m2.to_bits() != receivers.root_mass.to_bits() || report.event.buried_physical_loss_kg_m2.to_bits() != receivers.buried_mass.to_bits() || report.event.receiver_lineage != receivers.flat_lineage || report.event.physical_loss_kg_m2.to_bits() != receivers.flat_mass.to_bits() { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_join" }); }
        if report.event.provider_id != identity.provider_id || report.event.area_id != identity.area_id || report.event.source_date != identity.calendar_date || report.event.time_s.to_bits() != identity.start_s.to_bits() || report.event.residue_id != event.genesis.residue_id || report.event.custody_id != format!("{}:{}:{}:surface-decay", identity.source_id, identity.day_index, event.genesis.residue_id) || receivers.flat_id != format!("{}:{}:{}:surface-decay", identity.source_id, identity.day_index, event.genesis.residue_id) { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.identity_join" }); }
        Ok(DirectNativeMaterialDay { identity: DirectNativeGroundDayIdentity { source_id: identity.source_id, provider_id: identity.provider_id, tile_id: identity.tile_id, area_id: identity.area_id, calendar_date: identity.calendar_date, day_index: identity.day_index, start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(identity.start_s).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.day_identity" })?, end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(identity.end_s).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.day_identity" })? }, event: DirectNativeMaterialEvent { report, parameters_before, parameters_after, pre_soil_phases, post_soil_phases, wcf: crate::direct_runtime::NativeCroplandWcf { cells, flat_water_factor: event.flat_water_factor }, genesis: event.genesis, history: Vec::new() }, precipitation_m: self.precipitation_m, temperature_max_c: self.temperature_max_c, temperature_min_c: self.temperature_min_c, temperature_factor: self.temperature_factor, standing_water_factor: self.standing_water_factor, flat_water_factor: self.flat_water_factor, environment: self.environment, operations: self.operations, pools_before: self.pools_before, pools_after: self.pools_after, receivers: DirectNativeMaterialReceivers { flat: DirectNativeMaterialFlatReceiver { receiver_id: receivers.flat_id, receiver_lineage: receivers.flat_lineage, source_pools: receivers.flat_pools, consumed_mass_kg_m2: receivers.flat_mass, signed_enthalpy_j_m2: receivers.flat_enthalpy }, root: DirectNativeMaterialMassReceiver { receiver_id: receivers.root_id, receiver_lineage: receivers.root_lineage, source_pool: receivers.root_pool, consumed_mass_kg_m2: receivers.root_mass }, buried: DirectNativeMaterialMassReceiver { receiver_id: receivers.buried_id, receiver_lineage: receivers.buried_lineage, source_pool: receivers.buried_pool, consumed_mass_kg_m2: receivers.buried_mass } } })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMaterialEvent {
    pub report: crate::native_ground::NativeGroundDryResidueEventReport,
    pub parameters_before: crate::native_ground::NativeGroundParameters,
    pub parameters_after: crate::native_ground::NativeGroundParameters,
    pub pre_soil_phases: Box<[crate::native_ground::NativeGroundSoilPhase]>,
    pub post_soil_phases: Box<[crate::native_ground::NativeGroundSoilPhase]>,
    /// NG51/NP25 pre-material WCF audit custody, projected from actual native
    /// liquid rather than packet-layer water.
    pub(crate) wcf: crate::direct_runtime::NativeCroplandWcf,
    pub(crate) genesis: DirectNativeMaterialGenesis,
    pub(crate) history: Vec<DirectNativeMaterialDay>,
}
impl DirectNativeDailyInventory {
    #[must_use]
    pub fn material_genesis(&self) -> Option<&DirectNativeMaterialGenesis> {
        self.material_event.as_deref().map(|event| &event.genesis)
    }
    #[must_use]
    pub fn material_history(&self) -> Option<&[DirectNativeMaterialDay]> {
        self.material_event
            .as_deref()
            .map(|event| event.history.as_slice())
    }
    #[must_use]
    pub fn material_event(&self) -> Option<&DirectNativeMaterialEvent> {
        self.material_event.as_deref()
    }
}
impl DirectNativeMaterialEvent {
    /// Builds an event from public, source-qualified replay primitives.  This
    /// cannot install an owner or alter private history custody.
    #[must_use]
    pub fn from_public_replay(
        report: crate::native_ground::NativeGroundDryResidueEventReport,
        parameters_before: crate::native_ground::NativeGroundParameters,
        parameters_after: crate::native_ground::NativeGroundParameters,
        pre_soil_phases: Box<[crate::native_ground::NativeGroundSoilPhase]>,
        post_soil_phases: Box<[crate::native_ground::NativeGroundSoilPhase]>,
        wcf: crate::direct_runtime::NativeCroplandWcf,
        genesis: DirectNativeMaterialGenesis,
    ) -> Self {
        Self { report, parameters_before, parameters_after, pre_soil_phases, post_soil_phases, wcf, genesis, history: Vec::new() }
    }
    #[must_use]
    pub fn wcf(&self) -> &crate::direct_runtime::NativeCroplandWcf {
        &self.wcf
    }
}
impl DirectNativeGroundOwner {
    pub(crate) fn material_genesis(
        &self,
    ) -> Result<&DirectNativeMaterialGenesis, DirectRuntimeError> {
        self.native_cropland_residue_custody
            .as_ref()
            .map(|custody| &custody.genesis)
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue genesis",
            })
    }
    pub(crate) fn material_day_cursor(&self) -> Result<usize, DirectRuntimeError> {
        self.native_cropland_residue_custody
            .as_ref()
            .map(|custody| custody.history.len())
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue history",
            })
    }
    pub(crate) fn retain_material_day(
        &mut self,
        day: DirectNativeMaterialDay,
    ) -> Result<(), DirectRuntimeError> {
        let custody = self.native_cropland_residue_custody.as_mut().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue history",
            },
        )?;
        if day.identity.day_index != custody.history.len() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_day_cursor",
            });
        }
        custody.history.push(day);
        Ok(())
    }
    pub(crate) fn material_history(
        &self,
    ) -> Result<&[DirectNativeMaterialDay], DirectRuntimeError> {
        self.native_cropland_residue_custody
            .as_ref()
            .map(|custody| custody.history.as_slice())
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue history",
            })
    }
    pub(crate) fn material_hydraulic_references(
        &self,
    ) -> Result<&[crate::direct_runtime::DirectSubsurfaceLayerState], DirectRuntimeError> {
        self.native_cropland_residue_custody
            .as_ref()
            .map(|custody| custody.hydraulic_references.as_slice())
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue hydraulic references",
            })
    }
    pub(crate) fn advance_cropland_residue_before_hourly(
        &mut self,
        identity: &DirectNativeGroundDayIdentity,
        environment: [f64; 5],
    ) -> Result<
        (
            crate::native_ground::NativeGroundDryResidueEventReport,
            crate::direct_runtime::NativeMaterialTransition,
        ),
        DirectRuntimeError,
    > {
        let custody = self.native_cropland_residue_custody.as_mut().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "native cropland residue custody",
            },
        )?;
        // The native event is a second owner transaction.  Advance a private
        // tentative copy first, then install it only after that receiver has
        // accepted its matching physical loss.
        let before = *custody.material.pools();
        let mut tentative_material = custody.material.clone();
        let transition =
            tentative_material.advance(crate::direct_runtime::NativeMaterialTransitionInput {
                pools: before,
                environment,
                oratea_per_day: custody.oratea,
                orater_per_day: custody.orater,
                fact: custody.fact,
                source_residue_index: custody.residue_id,
            })?;
        let root_export = transition.operations
            [crate::direct_runtime::NativeMaterialPool::Root as usize]
            .physical_loss_kg_m2;
        let buried_export = transition.operations
            [crate::direct_runtime::NativeMaterialPool::Buried as usize]
            .physical_loss_kg_m2;
        let next_root_export = custody.root_export_kg_m2 + root_export;
        let next_buried_export = custody.buried_export_kg_m2 + buried_export;
        if !next_root_export.is_finite()
            || next_root_export < 0.0
            || !next_buried_export.is_finite()
            || next_buried_export < 0.0
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.receiver_export",
            });
        }
        let sealed_dry_mass_before = self.consumer.litter_dry_mass_kg_m2();
        let event_report = self
            .consumer
            .consume_dry_residue_event(&native_material_dry_event(
                identity, custody.residue_id, custody.interrill_weight, sealed_dry_mass_before,
                &transition.pools, &transition.operations,
            ))
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        custody.material = tentative_material;
        custody.root_export_kg_m2 = next_root_export;
        custody.buried_export_kg_m2 = next_buried_export;
        Ok((event_report, transition))
    }
    pub(crate) fn generic_cold_run_seal(
        &self,
    ) -> Option<&crate::supplied_native_contract::DirectGenericColdRunSeal> {
        self.generic_cold_run_seal.as_ref()
    }

    pub(crate) fn install_generic_cold_run_seal(
        &mut self,
        seal: crate::supplied_native_contract::DirectGenericColdRunSeal,
    ) {
        self.generic_cold_run_seal = Some(seal);
    }

    pub(crate) fn supplied_binding(&self) -> Option<&crate::supplied_native_contract::Binding> {
        self.supplied_binding.as_ref()
    }

    pub(crate) fn supplied_litter_sources(&self) -> Option<&[String; 3]> {
        self.supplied_litter_sources.as_ref()
    }

    pub(crate) fn supplied_receipt_ids(&self) -> &std::collections::BTreeSet<String> {
        &self.supplied_receipt_ids
    }

    pub(crate) fn record_supplied_receipt_id(&mut self, receipt_id: String) -> bool {
        self.supplied_receipt_ids.insert(receipt_id)
    }

    #[cfg(test)]
    pub(crate) fn test_set_supplied_binding(
        &mut self,
        binding: crate::supplied_native_contract::Binding,
    ) {
        self.supplied_binding = Some(binding);
    }
}

/// Crate-private custody for the completed native hourly transaction.  It
/// retains the source gross plan alongside the thermal and caloric receipts;
/// public publication remains a later owner.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectNativeHourlyReceipt {
    pub(crate) request: crate::native_ground::NativeGroundRunRequest,
    pub(crate) thermal_prestate: crate::native_ground::NativeGroundState,
    pub(crate) gross_edges: Vec<crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge>,
    pub(crate) completed: crate::native_ground::NativeGroundCompletedHourly,
    /// Immutable actual planner operands retained with the completed receipt,
    /// rather than reconstructed from the mutable day frame after commit.
    pub(crate) hydraulic_audit: DirectNativeHydraulicAudit,
    pub(crate) wb14_ingress_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) wb14_ingress_energy: openwepp_unit_boundary::AreaEnergy,
    /// Sealed non-rain upstream liquid pooled with the local floor drain at
    /// this receiver's one WB14 proposal.  It is zero on every V1--V3 path.
    pub(crate) inter_ofe_runon_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) inter_ofe_runon_energy: openwepp_unit_boundary::AreaEnergy,
    pub(crate) wb14_infiltration_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) wb14_infiltration_energy: openwepp_unit_boundary::AreaEnergy,
    pub(crate) wb14_retention_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) wb14_retention_energy: openwepp_unit_boundary::AreaEnergy,
    pub(crate) recorder_ingress_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) wb14_runoff_depth_m: openwepp_unit_boundary::WaterDepthMeters,
    pub(crate) wb14_runoff_mass: openwepp_unit_boundary::AreaMass,
    pub(crate) wb14_runoff_energy: openwepp_unit_boundary::AreaEnergy,
    /// V6-only transient hydraulic witness.  These original metre-domain
    /// arrays never enter the fixed Direct frame.
    pub(crate) demand_scratch_m: Option<Box<[f64]>>,
    pub(crate) pre_swu_scratch_m: Option<Box<[f64]>>,
    pub(crate) tile_drainage_after_m: f64,
}

/// Receipt-derived native day inventory.  This is immutable audit custody, not
/// an alternate hydrology writer.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeDailyInventory {
    owner_epoch_energy: Option<Box<crate::native_energy_v4::EnergyAccountingV4>>,
    parameters: Box<crate::native_ground::NativeGroundParameters>,
    pub(crate) initial: crate::native_ground::NativeGroundState,
    pub(crate) material_event: Option<Box<DirectNativeMaterialEvent>>,
    pub(crate) final_state: crate::native_ground::NativeGroundState,
    /// Canonical endpoint W/I projections retained per soil layer for the
    /// independent daily audit; aggregate cancellation is insufficient.
    pub(crate) initial_soil_phase: Box<[crate::native_ground::NativeGroundSoilPhase]>,
    pub(crate) final_soil_phase: Box<[crate::native_ground::NativeGroundSoilPhase]>,
    pub(crate) receipts: Box<[DirectNativeHourlyReceipt]>,
    /// Origin is set once by the executor's admitted branch.  It is not
    /// inferred later from an energy flux or from mutable auxiliary IDs.
    generic_cold_audit_mode: NativeDailyAuditMode,
    /// V2's accepted 1800-s thermal and cover-proposal IDs. These are
    /// retained from immutable generic-clock records so day commit proves the
    /// complete consumed V2 interval set rather than only its hourly subset.
    pub(crate) generic_cold_interval_ids: Box<[u64]>,
    pub(crate) generic_cold_records: Box<[crate::NativeGroundGenericColdClock]>,
    pub(crate) final_ep_m: f64,
    pub(crate) final_ws: f64,
    /// Receipt-derived daily operands.  Kept behind one pointer so the day
    /// frame remains below its fixed Direct ABI ceiling.
    pub(crate) closure: Box<DirectNativeDailyClosure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativeDailyAuditMode {
    V1,
    V2Cold,
}

/// Sealed receipt-derived custody from one committed supplied-native day.
/// Its inventory has no public constructor or mutable access path.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectSuppliedNativeDailyResult {
    run_id: u64,
    lane_id: u32,
    day_index: usize,
    area_m2: f64,
    qualified_plant_free: crate::supplied_native_contract::QualifiedPlantFreeDay,
    envelope: crate::supplied_native_contract::SuppliedNativeDayEnvelope,
    pub(crate) inventory: Box<DirectNativeDailyInventory>,
    origin: DirectSuppliedNativeDailyOrigin,
}

/// Versioned daily result for the closed vegetated supplied-native route.
/// It intentionally does not contain a plant-free declaration: public
/// consumers must select its distinct schema and read the sealed biology.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectVegetatedNativeDailyResult {
    pub(crate) run_id: u64,
    pub(crate) lane_id: u32,
    pub(crate) day_index: usize,
    pub(crate) area_m2: f64,
    /// Immutable positive-canopy source envelope retained with the committed
    /// result.  V5 publication reads this custody directly; it must never
    /// synthesize a plant-free declaration to recover the common fields.
    pub(crate) envelope: crate::supplied_native_contract::SuppliedNativeDayEnvelope,
    pub(crate) packet: Box<DirectNativeGroundHourlyDayInput>,
    pub(crate) biology: DirectGrowthBiologicalResult,
    pub(crate) pmet_audit: crate::direct_runtime::native_pmet::NativePmetSealedAudit,
    pub(crate) qualified_weather: crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
    pub(crate) initial_biology: DirectNativeInitialBiologyReceipt,
    pub(crate) pmet_source: crate::runtime_inputs::DirectNativeV3PmetSource,
    pub(crate) pmet_atmospheric: crate::direct_runtime::DirectPmetAtmosphericResult,
    /// Actual day-end residue partition retained for downstream native
    /// consumers; it is not reconstructed from management defaults.
    pub(crate) residue_partition: crate::direct_runtime::DirectResiduePartitionState,
    pub(crate) inventory: Box<DirectNativeDailyInventory>,
}

/// Read-only, actual hour-24 Plant egress custody.  Entries exist only for
/// accepted positive debits; zero uptake never fabricates an external edge.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectVegetatedPlantEgress {
    pub donor_layer: usize,
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub donor_id: String,
    pub receiver_id: String,
}

/// Sealed result origin prevents a V2 cold transaction from being serialized
/// through the V1 sink even when its material result is bare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectSuppliedNativeDailyOrigin {
    V1,
    V2Cold,
}

/// Immutable view of one accepted native hourly receipt for the later native
/// sink owner.  It deliberately borrows sealed custody and offers no mutation
/// or construction path.
pub struct DirectNativeHourlyReceiptSnapshot<'a> {
    receipt: &'a DirectNativeHourlyReceipt,
    parameters: &'a crate::native_ground::NativeGroundParameters,
}

impl DirectNativeHourlyReceiptSnapshot<'_> {
    #[must_use]
    pub fn request(&self) -> &crate::NativeGroundRunRequest {
        &self.receipt.request
    }

    #[must_use]
    pub fn rain_receipt(&self) -> &crate::NativeGroundHourlyRainReceipt {
        &self.receipt.completed.rain
    }

    #[must_use]
    pub fn thermal_prestate(&self) -> &crate::NativeGroundState {
        &self.receipt.thermal_prestate
    }

    #[must_use]
    pub fn thermal_poststate(&self) -> &crate::NativeGroundState {
        &self.receipt.completed.thermal.poststate
    }

    #[must_use]
    pub fn v6_demand_scratch_m(&self) -> Option<&[f64]> {
        self.receipt.demand_scratch_m.as_deref()
    }

    #[must_use]
    pub fn v6_pre_swu_scratch_m(&self) -> Option<&[f64]> {
        self.receipt.pre_swu_scratch_m.as_deref()
    }

    #[must_use]
    pub fn v6_tile_drainage_after_m(&self) -> f64 {
        self.receipt.tile_drainage_after_m
    }

    pub fn thermal_pre_soil_phases(
        &self,
    ) -> Result<Vec<crate::NativeGroundSoilPhase>, crate::NativeGroundError> {
        crate::native_ground::project_native_ground_soil_phases(
            &self.receipt.thermal_prestate,
            self.parameters,
        )
    }

    pub fn thermal_post_soil_phases(
        &self,
    ) -> Result<Vec<crate::NativeGroundSoilPhase>, crate::NativeGroundError> {
        crate::native_ground::project_native_ground_soil_phases(
            &self.receipt.completed.thermal.poststate,
            self.parameters,
        )
    }

    #[must_use]
    pub fn thermal_receipt(&self) -> &crate::NativeGroundReceipt {
        &self.receipt.completed.thermal.receipt
    }

    #[must_use]
    pub fn transport_poststate(&self) -> &crate::NativeGroundState {
        &self.receipt.completed.transport.poststate
    }

    pub fn transport_post_soil_phases(
        &self,
    ) -> Result<Vec<crate::NativeGroundSoilPhase>, crate::NativeGroundError> {
        crate::native_ground::project_native_ground_soil_phases(
            &self.receipt.completed.transport.poststate,
            self.parameters,
        )
    }

    #[must_use]
    pub fn transport_soil_melt(&self) -> &[openwepp_unit_boundary::AreaMass] {
        &self.receipt.completed.transport.soil_melt
    }

    #[must_use]
    pub fn transport_soil_freeze(&self) -> &[openwepp_unit_boundary::AreaMass] {
        &self.receipt.completed.transport.soil_freeze
    }

    #[must_use]
    pub const fn thermal_warm_zero_ice_witness(&self) -> bool {
        self.receipt.completed.thermal.receipt.warm_zero_ice_witness
    }

    #[must_use]
    pub const fn transport_warm_zero_ice_witness(&self) -> bool {
        self.receipt.completed.transport.warm_zero_ice_witness
    }

    #[must_use]
    pub fn wb14_partition(&self) -> DirectNativeWb14PartitionSnapshot {
        DirectNativeWb14PartitionSnapshot {
            ingress_mass: self.receipt.wb14_ingress_mass,
            ingress_energy: self.receipt.wb14_ingress_energy,
            inter_ofe_runon_mass: self.receipt.inter_ofe_runon_mass,
            inter_ofe_runon_energy: self.receipt.inter_ofe_runon_energy,
            infiltration_mass: self.receipt.wb14_infiltration_mass,
            infiltration_energy: self.receipt.wb14_infiltration_energy,
            retention_mass: self.receipt.wb14_retention_mass,
            retention_energy: self.receipt.wb14_retention_energy,
            runoff_depth_m: self.receipt.wb14_runoff_depth_m,
            runoff_mass: self.receipt.wb14_runoff_mass,
            runoff_energy: self.receipt.wb14_runoff_energy,
        }
    }

    #[must_use]
    pub fn transport_edges(
        &self,
    ) -> impl ExactSizeIterator<Item = DirectNativeTransportEdgeSnapshot<'_>> {
        self.receipt
            .completed
            .transport
            .edge_receipts
            .iter()
            .map(|edge| DirectNativeTransportEdgeSnapshot { edge })
    }

    #[must_use]
    pub fn gross_edge_count(&self) -> usize {
        self.receipt.gross_edges.len()
    }

    #[must_use]
    pub fn gross_edges(&self) -> impl ExactSizeIterator<Item = DirectNativeGrossEdgeSnapshot> + '_ {
        self.receipt.gross_edges.iter().map(|edge| match edge {
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress {
                receiver_layer,
                amount_m,
            } => DirectNativeGrossEdgeSnapshot::ExternalIngress {
                receiver_layer: *receiver_layer,
                amount_m: *amount_m,
            },
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                donor_layer,
                receiver_layer,
                amount_m,
                source,
            } => DirectNativeGrossEdgeSnapshot::Internal {
                donor_layer: *donor_layer,
                receiver_layer: *receiver_layer,
                amount_m: *amount_m,
                source: match source {
                    crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation => "Percolation",
                    crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::NativePoreCap => "NativePoreCap",
                },
            },
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress {
                donor_layer,
                amount_m,
                sink,
            } => DirectNativeGrossEdgeSnapshot::ExternalEgress {
                donor_layer: *donor_layer,
                amount_m: *amount_m,
                sink: match sink {
                    crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::BottomPercolation => "BottomPercolation",
                    crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TileDrain => "TileDrain",
                    crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Lateral => "Lateral",
                    crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TopSaturation => "TopSaturation",
                    crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant => "Plant",
                },
            },
        })
    }
}

/// Immutable gross hydraulic topology retained beside each caloric transport receipt.
#[derive(Debug, Clone, PartialEq)]
pub enum DirectNativeGrossEdgeSnapshot {
    ExternalIngress {
        receiver_layer: usize,
        amount_m: f64,
    },
    Internal {
        donor_layer: usize,
        receiver_layer: usize,
        amount_m: f64,
        source: &'static str,
    },
    ExternalEgress {
        donor_layer: usize,
        amount_m: f64,
        sink: &'static str,
    },
}

/// Read-only material transport edge from an accepted hourly receipt.
pub struct DirectNativeTransportEdgeSnapshot<'a> {
    edge: &'a crate::native_ground::hourly_transport::HourlySoilTransportEdgeReceipt,
}

impl DirectNativeTransportEdgeSnapshot<'_> {
    #[must_use]
    pub fn transfer(&self) -> &crate::NativeGroundLiquidTransfer {
        &self.edge.transfer
    }

    #[must_use]
    pub fn mass(&self) -> openwepp_unit_boundary::AreaMass {
        self.edge.mass
    }

    #[must_use]
    pub fn enthalpy(&self) -> openwepp_unit_boundary::AreaEnergy {
        self.edge.enthalpy
    }

    #[must_use]
    pub fn donor_debit_mass(&self) -> Option<openwepp_unit_boundary::AreaMass> {
        self.edge.donor_debit_mass
    }

    #[must_use]
    pub fn receiver_credit_mass(&self) -> Option<openwepp_unit_boundary::AreaMass> {
        self.edge.receiver_credit_mass
    }

    #[must_use]
    pub fn donor_debit_enthalpy(&self) -> Option<openwepp_unit_boundary::AreaEnergy> {
        self.edge.donor_debit_enthalpy
    }

    #[must_use]
    pub fn receiver_credit_enthalpy(&self) -> Option<openwepp_unit_boundary::AreaEnergy> {
        self.edge.receiver_credit_enthalpy
    }
}

/// The complete WB14 partition retained for an accepted hourly receipt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectNativeWb14PartitionSnapshot {
    pub ingress_mass: openwepp_unit_boundary::AreaMass,
    pub ingress_energy: openwepp_unit_boundary::AreaEnergy,
    /// Upstream liquid runon separately pooled with the local floor drain.
    /// This is zero for the singleton V1--V3 routes.
    pub inter_ofe_runon_mass: openwepp_unit_boundary::AreaMass,
    pub inter_ofe_runon_energy: openwepp_unit_boundary::AreaEnergy,
    pub infiltration_mass: openwepp_unit_boundary::AreaMass,
    pub infiltration_energy: openwepp_unit_boundary::AreaEnergy,
    pub retention_mass: openwepp_unit_boundary::AreaMass,
    pub retention_energy: openwepp_unit_boundary::AreaEnergy,
    pub runoff_depth_m: openwepp_unit_boundary::WaterDepthMeters,
    pub runoff_mass: openwepp_unit_boundary::AreaMass,
    pub runoff_energy: openwepp_unit_boundary::AreaEnergy,
}

impl DirectSuppliedNativeDailyResult {
    #[must_use]
    pub const fn origin(&self) -> DirectSuppliedNativeDailyOrigin {
        self.origin
    }
    #[must_use]
    pub const fn run_id(&self) -> u64 {
        self.run_id
    }
    #[must_use]
    pub const fn lane_id(&self) -> u32 {
        self.lane_id
    }
    #[must_use]
    pub const fn day_index(&self) -> usize {
        self.day_index
    }
    #[must_use]
    pub const fn area_m2(&self) -> f64 {
        self.area_m2
    }
    #[must_use]
    pub fn qualified_plant_free(&self) -> &crate::supplied_native_contract::QualifiedPlantFreeDay {
        &self.qualified_plant_free
    }
    #[must_use]
    pub fn envelope(&self) -> &crate::supplied_native_contract::SuppliedNativeDayEnvelope {
        &self.envelope
    }
    #[must_use]
    pub fn receipt_count(&self) -> usize {
        self.inventory.receipts.len()
    }

    #[must_use]
    pub fn inventory(&self) -> &DirectNativeDailyInventory {
        &self.inventory
    }

    #[must_use]
    pub fn initial_state(&self) -> &crate::NativeGroundState {
        &self.inventory.initial
    }

    #[must_use]
    pub fn final_state(&self) -> &crate::NativeGroundState {
        &self.inventory.final_state
    }

    #[must_use]
    pub fn initial_soil_phases(&self) -> &[crate::NativeGroundSoilPhase] {
        &self.inventory.initial_soil_phase
    }

    #[must_use]
    pub fn final_soil_phases(&self) -> &[crate::NativeGroundSoilPhase] {
        &self.inventory.final_soil_phase
    }

    #[must_use]
    pub fn receipt_snapshots(
        &self,
    ) -> impl ExactSizeIterator<Item = DirectNativeHourlyReceiptSnapshot<'_>> {
        self.inventory
            .receipts
            .iter()
            .map(|receipt| DirectNativeHourlyReceiptSnapshot {
                receipt,
                parameters: &self.inventory.parameters,
            })
    }
}

impl DirectNativeDailyInventory {
    /// Raw owner accounting admitted before the Direct day commit.
    #[must_use]
    pub fn owner_epoch_energy(&self) -> Option<&crate::native_energy_v4::EnergyAccountingV4> {
        self.owner_epoch_energy.as_deref()
    }

    /// Sealed admitted parameters retained with the receipt-derived day.
    /// Publication readers may borrow them for V4 state validation but cannot
    /// mutate or replace the qualified physical context.
    #[must_use]
    pub fn admitted_parameters(&self) -> &crate::native_ground::NativeGroundParameters {
        &self.parameters
    }

    #[must_use]
    pub fn receipt_count(&self) -> usize {
        self.receipts.len()
    }

    /// Accepted native integration pieces per retained hourly receipt.
    #[must_use]
    pub fn accepted_piece_counts(&self) -> [usize; DIRECT_TRANSFER_HOUR_COUNT] {
        std::array::from_fn(|hour| self.receipts[hour].completed.thermal.receipt.accepted_steps)
    }
    #[must_use]
    pub fn final_enthalpy_j_m2(&self) -> f64 {
        self.final_state.litter.enthalpy.as_j_m2()
            + self
                .final_state
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .sum::<f64>()
    }

    #[must_use]
    pub fn initial_state(&self) -> &crate::NativeGroundState {
        &self.initial
    }

    #[must_use]
    pub fn initial_soil_phases(&self) -> &[crate::NativeGroundSoilPhase] {
        &self.initial_soil_phase
    }

    #[must_use]
    pub fn final_state(&self) -> &crate::NativeGroundState {
        &self.final_state
    }

    #[must_use]
    pub fn final_soil_phases(&self) -> &[crate::NativeGroundSoilPhase] {
        &self.final_soil_phase
    }

    /// Immutable views of the accepted hourly receipts retained in this day.
    #[must_use]
    pub fn receipt_snapshots(
        &self,
    ) -> impl ExactSizeIterator<Item = DirectNativeHourlyReceiptSnapshot<'_>> {
        self.receipts
            .iter()
            .map(|receipt| DirectNativeHourlyReceiptSnapshot {
                receipt,
                parameters: &self.parameters,
            })
    }

    #[must_use]
    pub const fn final_ep_m(&self) -> f64 {
        self.final_ep_m
    }

    #[must_use]
    pub const fn final_water_stress(&self) -> f64 {
        self.final_ws
    }
}

impl DirectVegetatedNativeDailyResult {
    #[must_use]
    pub const fn run_id(&self) -> u64 {
        self.run_id
    }
    #[must_use]
    pub const fn lane_id(&self) -> u32 {
        self.lane_id
    }
    #[must_use]
    pub const fn day_index(&self) -> usize {
        self.day_index
    }
    #[must_use]
    pub const fn area_m2(&self) -> f64 {
        self.area_m2
    }
    #[must_use]
    pub fn packet(&self) -> &DirectNativeGroundHourlyDayInput {
        &self.packet
    }
    #[must_use]
    pub fn envelope(&self) -> &crate::supplied_native_contract::SuppliedNativeDayEnvelope {
        &self.envelope
    }
    #[must_use]
    pub const fn biology(&self) -> &DirectGrowthBiologicalResult {
        &self.biology
    }
    #[must_use]
    pub const fn pmet_audit(&self) -> &crate::direct_runtime::native_pmet::NativePmetSealedAudit {
        &self.pmet_audit
    }
    #[must_use]
    pub fn qualified_weather(&self) -> &crate::runtime_inputs::DirectNativeAnnualGrowthWeather {
        &self.qualified_weather
    }
    #[must_use]
    pub fn initial_biology(&self) -> &DirectNativeInitialBiologyReceipt {
        &self.initial_biology
    }
    #[must_use]
    pub fn pmet_source(&self) -> &crate::runtime_inputs::DirectNativeV3PmetSource {
        &self.pmet_source
    }
    #[must_use]
    pub const fn pmet_atmospheric(&self) -> crate::direct_runtime::DirectPmetAtmosphericResult {
        self.pmet_atmospheric
    }
    #[must_use]
    pub const fn residue_partition(&self) -> &crate::direct_runtime::DirectResiduePartitionState {
        &self.residue_partition
    }
    #[must_use]
    pub fn receipt_snapshots(
        &self,
    ) -> impl ExactSizeIterator<Item = DirectNativeHourlyReceiptSnapshot<'_>> {
        self.inventory.receipt_snapshots()
    }
    #[must_use]
    pub fn plant_egress(&self) -> Vec<DirectVegetatedPlantEgress> {
        self.inventory
            .closure
            .plant_external_credits
            .iter()
            .map(|credit| {
                let donor_layer = credit.donor_layer;
                DirectVegetatedPlantEgress {
                    donor_layer,
                    mass_kg_m2: credit.mass.as_kg_m2(),
                    enthalpy_j_m2: credit.enthalpy.as_j_m2(),
                    donor_id: format!("soil-layer:{donor_layer}"),
                    receiver_id: "native-hydraulic-Plant".to_owned(),
                }
            })
            .collect()
    }
    #[must_use]
    pub fn inventory(&self) -> &DirectNativeDailyInventory {
        &self.inventory
    }
    #[must_use]
    pub fn material_genesis(&self) -> Option<&DirectNativeMaterialGenesis> {
        self.inventory.material_genesis()
    }
}

/// Daily, receipt-faithful custody totals.  These are integrated accepted-step
/// quantities, never endpoint samples or fabricated hourly flux sums.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectNativeDailyClosure {
    pub(crate) vapor_liquid_mass_in: f64,
    pub(crate) vapor_liquid_mass_out: f64,
    pub(crate) vapor_ice_mass_in: f64,
    pub(crate) vapor_ice_mass_out: f64,
    pub(crate) vapor_energy_in: f64,
    pub(crate) vapor_energy_out: f64,
    pub(crate) liquid_energy_in: f64,
    pub(crate) liquid_energy_out: f64,
    pub(crate) ice_energy_in: f64,
    pub(crate) ice_energy_out: f64,
    pub(crate) rain_mass_in: f64,
    pub(crate) rain_energy_in: f64,
    pub(crate) floor_drain_mass_out: f64,
    pub(crate) floor_drain_energy_out: f64,
    pub(crate) wb14_ingress_mass: f64,
    pub(crate) wb14_ingress_energy: f64,
    pub(crate) wb14_retention_mass: f64,
    pub(crate) wb14_retention_energy: f64,
    pub(crate) wb14_runoff_mass: f64,
    pub(crate) wb14_runoff_energy: f64,
    pub(crate) gross_melt: f64,
    pub(crate) gross_freeze: f64,
    pub(crate) q_sw: f64,
    /// Signed incoming longwave quadrature; positive is into the column.
    pub(crate) q_lw: f64,
    pub(crate) sensible: f64,
    pub(crate) top_litter_debit: f64,
    pub(crate) top_soil_credit: f64,
    pub(crate) internal_owner_debits: f64,
    pub(crate) internal_receiver_credits: f64,
    pub(crate) plant_export_mass_debit: f64,
    pub(crate) plant_export_energy_debit: f64,
    pub(crate) plant_export_mass_credit: f64,
    pub(crate) plant_export_energy_credit: f64,
    pub(crate) plant_external_credits: Box<[DirectNativePlantExternalCredit]>,
}

/// Audit-only external Plant custody.  This is minted from a validated hourly
/// gross/transport egress pair; it is deliberately not an in-column transport
/// receiver credit.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectNativePlantExternalCredit {
    pub(crate) accepted_hour_index: u8,
    pub(crate) donor_layer: usize,
    pub(crate) mass: openwepp_unit_boundary::AreaMass,
    pub(crate) enthalpy: openwepp_unit_boundary::AreaEnergy,
}

impl DirectNativeDailyInventory {
    pub(crate) fn from_receipts(
        initial: crate::native_ground::NativeGroundState,
        final_state: crate::native_ground::NativeGroundState,
        receipts: Box<[DirectNativeHourlyReceipt]>,
        parameters: &crate::native_ground::NativeGroundParameters,
        generic_cold_records: &[crate::NativeGroundGenericColdClock],
        generic_cold_origin: bool,
        material_event: Option<DirectNativeMaterialEvent>,
    ) -> Result<Self, DirectRuntimeError> {
        if receipts.len() != DIRECT_TRANSFER_HOUR_COUNT {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipts",
            });
        }
        let last = receipts
            .last()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.final_hour",
            })?;
        let selected = &last.hydraulic_audit.selected_pmet;
        let final_ep_m = selected
            .ep_m
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.final_ep",
            })?;
        let final_ws = selected
            .ws
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.final_ws",
            })?;
        if !final_ep_m.is_finite() || !final_ws.is_finite() || !(0.0..=1.0).contains(&final_ws) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.final_pmet",
            });
        }
        let initial_parameters = material_event
            .as_ref()
            .map_or(parameters, |event| &event.parameters_before);
        let initial_soil_phase =
            crate::native_ground::project_native_ground_soil_phases(&initial, initial_parameters)
                .map_err(DirectRuntimeError::NativeGroundAdmission)?
                .into_boxed_slice();
        let final_soil_phase =
            crate::native_ground::project_native_ground_soil_phases(&final_state, parameters)
                .map_err(DirectRuntimeError::NativeGroundAdmission)?
                .into_boxed_slice();
        let generic_cold_interval_ids =
            Self::generic_cold_interval_ids(generic_cold_records, &receipts)?;
        let mut inventory = Self {
            owner_epoch_energy: None,
            parameters: Box::new(parameters.clone()),
            initial,
            material_event: material_event.map(Box::new),
            final_state,
            initial_soil_phase,
            final_soil_phase,
            receipts,
            generic_cold_audit_mode: if generic_cold_origin {
                NativeDailyAuditMode::V2Cold
            } else {
                NativeDailyAuditMode::V1
            },
            generic_cold_interval_ids,
            generic_cold_records: generic_cold_records.to_vec().into_boxed_slice(),
            final_ep_m,
            final_ws,
            closure: Box::new(DirectNativeDailyClosure {
                vapor_liquid_mass_in: 0.0,
                vapor_liquid_mass_out: 0.0,
                vapor_ice_mass_in: 0.0,
                vapor_ice_mass_out: 0.0,
                vapor_energy_in: 0.0,
                vapor_energy_out: 0.0,
                liquid_energy_in: 0.0,
                liquid_energy_out: 0.0,
                ice_energy_in: 0.0,
                ice_energy_out: 0.0,
                rain_mass_in: 0.0,
                rain_energy_in: 0.0,
                floor_drain_mass_out: 0.0,
                floor_drain_energy_out: 0.0,
                wb14_ingress_mass: 0.0,
                wb14_ingress_energy: 0.0,
                wb14_retention_mass: 0.0,
                wb14_retention_energy: 0.0,
                wb14_runoff_mass: 0.0,
                wb14_runoff_energy: 0.0,
                gross_melt: 0.0,
                gross_freeze: 0.0,
                q_sw: 0.0,
                q_lw: 0.0,
                sensible: 0.0,
                top_litter_debit: 0.0,
                top_soil_credit: 0.0,
                internal_owner_debits: 0.0,
                internal_receiver_credits: 0.0,
                plant_export_mass_debit: 0.0,
                plant_export_energy_debit: 0.0,
                plant_export_mass_credit: 0.0,
                plant_export_energy_credit: 0.0,
                plant_external_credits: Box::new([]),
            }),
        };
        inventory.reconstruct_daily_closure(parameters)?;
        Ok(inventory)
    }

    fn generic_cold_interval_ids(
        generic_cold_records: &[crate::NativeGroundGenericColdClock],
        receipts: &[DirectNativeHourlyReceipt],
    ) -> Result<Box<[u64]>, DirectRuntimeError> {
        let ids: Vec<_> = generic_cold_records
            .iter()
            .flat_map(|record| {
                [
                    record.identity().thermal_interval_id(),
                    record.identity().cover_proposal_id(),
                ]
            })
            .collect();
        if !ids.is_empty()
            && (generic_cold_records.len() != 2 * DIRECT_TRANSFER_HOUR_COUNT
                || ids.len() != 4 * DIRECT_TRANSFER_HOUR_COUNT
                || ids.contains(&0)
                || ids
                    .iter()
                    .enumerate()
                    .any(|(index, id)| ids.iter().skip(index + 1).any(|other| other == id))
                || receipts
                    .iter()
                    .any(|receipt| ids.contains(&receipt.request.interval.interval_id)))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.generic_cold_interval_ids",
            });
        }
        Ok(ids.into_boxed_slice())
    }

    /// V2 is established only by the complete immutable two-clock record for
    /// every hourly receipt.  In particular, neither a nonzero contact flux
    /// nor an arbitrary auxiliary identifier can select its closure grammar.
    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        reason = "The exact V2 48-clock custody proof keeps chronology, endpoint, and per-half closure checks in one fail-closed boundary; validated day clocks are compared to the existing f64 request identity."
    )]
    #[allow(clippy::float_cmp)] // Retained contact receipts are exact aliases.
    fn validate_generic_cold_records(&self) -> Result<bool, DirectRuntimeError> {
        if self.generic_cold_audit_mode == NativeDailyAuditMode::V1 {
            if !self.generic_cold_records.is_empty() || !self.generic_cold_interval_ids.is_empty() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.v1_cold_custody",
                });
            }
            return Ok(false);
        }
        if self.generic_cold_records.len() != 2 * DIRECT_TRANSFER_HOUR_COUNT
            || self.generic_cold_interval_ids.len() != 4 * DIRECT_TRANSFER_HOUR_COUNT
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_clocks",
            });
        }
        let retained_ids: Vec<_> = self
            .generic_cold_records
            .iter()
            .flat_map(|record| {
                [
                    record.identity().thermal_interval_id(),
                    record.identity().cover_proposal_id(),
                ]
            })
            .collect();
        if self.generic_cold_interval_ids.as_ref() != retained_ids.as_slice() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_interval_custody",
            });
        }
        if retained_ids.contains(&0)
            || retained_ids
                .iter()
                .enumerate()
                .any(|(index, id)| retained_ids.iter().skip(index + 1).any(|other| other == id))
            || self
                .receipts
                .iter()
                .any(|receipt| retained_ids.contains(&receipt.request.interval.interval_id))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_interval_custody",
            });
        }
        for (hour, (receipt, pair)) in self
            .receipts
            .iter()
            .zip(self.generic_cold_records.chunks_exact(2))
            .enumerate()
        {
            let first = &pair[0];
            let second = &pair[1];
            let request = &receipt.request;
            let first_clock = first.identity().clock();
            let second_clock = second.identity().clock();
            let expected_ordinal = u64::try_from(receipt.completed.source.day_index)
                .ok()
                .and_then(|day| day.checked_mul(48))
                .and_then(|day_start| {
                    u64::try_from(hour)
                        .ok()
                        .and_then(|hour| hour.checked_mul(2))
                        .and_then(|hour_start| day_start.checked_add(hour_start))
                });
            let contact =
                first.ground_receipt().snow_contact_out + second.ground_receipt().snow_contact_out;
            if first.request() != request
                || second.request() != request
                || first.pre_ground() != &receipt.thermal_prestate
                || first.post_ground() != second.pre_ground()
                || second.post_ground() != &receipt.completed.thermal.poststate
                || expected_ordinal.is_none_or(|ordinal| {
                    first_clock.ordinal != ordinal || second_clock.ordinal != ordinal + 1
                })
                || (first_clock.exact_start_seconds as f64).to_bits()
                    != request.start_time_s.to_bits()
                || first_clock.exact_end_seconds != second_clock.exact_start_seconds
                || (second_clock.exact_end_seconds as f64).to_bits()
                    != (request.start_time_s + request.duration_s).to_bits()
                || first_clock
                    .exact_end_seconds
                    .checked_sub(first_clock.exact_start_seconds)
                    != Some(1_800)
                || second_clock
                    .exact_end_seconds
                    .checked_sub(second_clock.exact_start_seconds)
                    != Some(1_800)
                || !first.ground_receipt().snow_contact_out.is_finite()
                || !second.ground_receipt().snow_contact_out.is_finite()
                || !contact.is_finite()
                || contact.to_bits() != receipt.completed.thermal.receipt.snow_contact_out.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.v2_clock_custody",
                });
            }
            // The full record is primary custody, not merely a source for the
            // hourly aggregate.  Validate each signed half-hour before the
            // joined hourly receipt, so opposite signed contacts cannot hide
            // a bad detailed transaction through aggregate cancellation.
            for record in pair {
                let ledger = &record.ground_receipt().ledger;
                let paired = record.phase().map_or_else(
                    || {
                        record.common_node().map_or((0., 0.), |common| {
                            let melt = common.integrals.melt_kg_m2;
                            (
                                common.contact_projection.snow_to_litter_melt_kg_m2 + melt,
                                common.contact_projection.meltwater_enthalpy_to_litter_j_m2
                                    + crate::native_ground::LF * melt,
                            )
                        })
                    },
                    |phase| (phase.drainage_kg_m2, phase.drainage_enthalpy_j_m2),
                );
                if ledger.inward_snow_drain_mass.to_bits() != paired.0.to_bits()
                    || ledger.inward_snow_drain_energy.to_bits() != paired.1.to_bits()
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.phase_drain_pair",
                    });
                }
            }
            let mut paired_receipt = pair[0].ground_receipt().clone();
            crate::native_ground::add(&mut paired_receipt, pair[1].ground_receipt());
            if paired_receipt != receipt.completed.thermal.receipt {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.owner_receipt_custody",
                });
            }
            for record in pair {
                if let Some(common) = record.common_node() {
                    crate::native_energy_v4_typed::validate_thermal(
                        record,
                        self.parameters.as_ref(),
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    crate::native_ground::validate_common_node_owner_epoch(
                        common,
                        self.parameters.as_ref(),
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    crate::native_ground::thermal_closure(
                        record.pre_ground(),
                        &common.prefix_ground,
                        self.parameters.as_ref(),
                        &common.prefix_receipt,
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    if common.contact_receipt.snow_contact_out
                        != common.contact_projection.litter_to_snow_heat_j_m2
                    {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.common_projection_custody",
                        });
                    }
                    if let Some(bare) = &common.bare {
                        crate::native_ground::thermal_closure(
                            &common.common_ground,
                            &bare.poststate,
                            self.parameters.as_ref(),
                            &bare.receipt,
                        )
                        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                        if bare.poststate != *record.post_ground() {
                            return Err(DirectRuntimeError::DirectDomainViolation {
                                field: "native_daily_inventory.common_bare_join",
                            });
                        }
                    } else if common.common_ground != *record.post_ground() {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.common_terminal_join",
                        });
                    }
                } else if record.litter_phase_history_json().is_some() {
                    crate::native_energy_v4_typed::validate_thermal(
                        record,
                        self.parameters.as_ref(),
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                } else {
                    crate::native_ground::thermal_closure(
                        record.pre_ground(),
                        record.post_ground(),
                        self.parameters.as_ref(),
                        record.ground_receipt(),
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                }
            }
        }
        Ok(true)
    }

    /// Deliberately distinct from `native_ground::closure`: this reconstructs a
    /// whole-day column from retained receipts, including Direct transport and
    /// WB14 custody, before a lane can accept the candidate.
    #[allow(
        clippy::too_many_lines,
        reason = "The independent receipt reconstruction retains every daily custody operand together."
    )]
    pub(crate) fn reconstruct_daily_closure(
        &mut self,
        parameters: &crate::native_ground::NativeGroundParameters,
    ) -> Result<(), DirectRuntimeError> {
        let is_v2 = self.validate_generic_cold_records()?;
        let owner_epoch_proof = if self
            .generic_cold_records
            .iter()
            .any(|c| c.common_node().is_some() || c.has_litter_phase_history())
        {
            Some(crate::native_energy_v4_typed::reduce(self).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.owner_epochs",
                }
            })?)
        } else {
            None
        };
        let initial_parameters = self
            .material_event
            .as_deref()
            .map_or(parameters, |event| &event.parameters_before);
        if crate::native_ground::project_native_ground_soil_phases(
            &self.initial,
            initial_parameters,
        )
        .map_err(DirectRuntimeError::NativeGroundAdmission)?
        .as_slice()
            != self.initial_soil_phase.as_ref()
            || crate::native_ground::project_native_ground_soil_phases(
                &self.final_state,
                parameters,
            )
            .map_err(DirectRuntimeError::NativeGroundAdmission)?
            .as_slice()
                != self.final_soil_phase.as_ref()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.soil_phase_endpoints",
            });
        }
        let mut c = DirectNativeDailyClosure {
            vapor_liquid_mass_in: 0.0,
            vapor_liquid_mass_out: 0.0,
            vapor_ice_mass_in: 0.0,
            vapor_ice_mass_out: 0.0,
            vapor_energy_in: 0.0,
            vapor_energy_out: 0.0,
            liquid_energy_in: 0.0,
            liquid_energy_out: 0.0,
            ice_energy_in: 0.0,
            ice_energy_out: 0.0,
            rain_mass_in: 0.0,
            rain_energy_in: 0.0,
            floor_drain_mass_out: 0.0,
            floor_drain_energy_out: 0.0,
            wb14_ingress_mass: 0.0,
            wb14_ingress_energy: 0.0,
            wb14_retention_mass: 0.0,
            wb14_retention_energy: 0.0,
            wb14_runoff_mass: 0.0,
            wb14_runoff_energy: 0.0,
            gross_melt: 0.0,
            gross_freeze: 0.0,
            q_sw: 0.0,
            q_lw: 0.0,
            sensible: 0.0,
            top_litter_debit: 0.0,
            top_soil_credit: 0.0,
            internal_owner_debits: 0.0,
            internal_receiver_credits: 0.0,
            plant_export_mass_debit: 0.0,
            plant_export_energy_debit: 0.0,
            plant_export_mass_credit: 0.0,
            plant_export_energy_credit: 0.0,
            plant_external_credits: Box::new([]),
        };
        let mut external_in_m = 0.0;
        let mut external_out_m = 0.0;
        let mut external_in_h = 0.0;
        let mut external_out_h = 0.0;
        let mut internal_debit_m = 0.0;
        let mut internal_credit_m = 0.0;
        let mut internal_debit_h = 0.0;
        let mut internal_credit_h = 0.0;
        let mut mass_scale = 0.0;
        let mut liquid_scale = 0.0;
        let mut ice_scale = 0.0;
        let mut energy_scale = 0.0;
        let mut plant_external_credits = Vec::new();
        for receipt in &self.receipts {
            let r = &receipt.completed.thermal.receipt;
            let thermal_pre = &receipt.thermal_prestate;
            let thermal_post = &receipt.completed.thermal.poststate;
            let soil_count = thermal_pre.soil.len();
            let Some(internal_face_count) = soil_count.checked_sub(1) else {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.thermal_soil_layers",
                });
            };
            if soil_count != self.initial.soil.len()
                || thermal_post.soil.len() != soil_count
                || r.soil_melt.len() != soil_count
                || r.soil_freeze.len() != soil_count
                || r.internal_owner_debits.len() != internal_face_count
                || r.internal_receiver_credits.len() != internal_face_count
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.thermal_receipt_shape",
                });
            }
            if r.energy_ownership
                == crate::native_ground::NativeGroundEnergyOwnership::CompositeSurfaceEpochs
                && owner_epoch_proof.is_some()
            {
                Ok(())
            } else if is_v2 {
                crate::native_ground::thermal_closure(thermal_pre, thermal_post, parameters, r)
            } else {
                crate::native_ground::closure(thermal_pre, thermal_post, parameters, r)
            }
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            c.vapor_liquid_mass_in += r.ledger.liquid_in;
            c.vapor_liquid_mass_out += r.ledger.liquid_out;
            c.vapor_ice_mass_in += r.ledger.ice_in;
            c.vapor_ice_mass_out += r.ledger.ice_out;
            c.vapor_energy_in += r.ledger.vapor_energy_in;
            c.vapor_energy_out += r.ledger.vapor_energy_out;
            c.liquid_energy_in += r.ledger.liquid_energy_in;
            c.liquid_energy_out += r.ledger.liquid_energy_out;
            c.ice_energy_in += r.ledger.ice_energy_in;
            c.ice_energy_out += r.ledger.ice_energy_out;
            c.rain_mass_in += r.ledger.rain_mass_in;
            c.rain_energy_in += r.ledger.rain_energy_in;
            c.floor_drain_mass_out += r.ledger.drain_mass_out;
            c.floor_drain_energy_out += r.ledger.drain_energy_out;
            c.wb14_ingress_mass += receipt.wb14_ingress_mass.as_kg_m2();
            c.wb14_ingress_energy += receipt.wb14_ingress_energy.as_j_m2();
            c.wb14_retention_mass += receipt.wb14_retention_mass.as_kg_m2();
            c.wb14_retention_energy += receipt.wb14_retention_energy.as_j_m2();
            c.wb14_runoff_mass += receipt.wb14_runoff_mass.as_kg_m2();
            c.wb14_runoff_energy += receipt.wb14_runoff_energy.as_j_m2();
            let wb14_partition_m = receipt.wb14_ingress_mass.as_kg_m2()
                - receipt.wb14_infiltration_mass.as_kg_m2()
                - receipt.wb14_retention_mass.as_kg_m2();
            let wb14_partition_h = receipt.wb14_ingress_energy.as_j_m2()
                - receipt.wb14_infiltration_energy.as_j_m2()
                - receipt.wb14_retention_energy.as_j_m2();
            let wb14_mass_scale = receipt.wb14_ingress_mass.as_kg_m2().abs()
                + receipt.wb14_infiltration_mass.as_kg_m2().abs()
                + receipt.wb14_retention_mass.as_kg_m2().abs();
            let wb14_energy_scale = receipt.wb14_ingress_energy.as_j_m2().abs()
                + receipt.wb14_infiltration_energy.as_j_m2().abs()
                + receipt.wb14_retention_energy.as_j_m2().abs();
            if wb14_partition_m.abs() > 1.0e-9 + 1.0e-8 * wb14_mass_scale
                || wb14_partition_h.abs() > 1.0e-6 + 1.0e-8 * wb14_energy_scale
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.wb14_hour_partition",
                });
            }
            let floor_drain_m = r.ledger.drain_mass_out
                + receipt.inter_ofe_runon_mass.as_kg_m2()
                - receipt.wb14_ingress_mass.as_kg_m2()
                - receipt.wb14_runoff_mass.as_kg_m2();
            let floor_drain_h = r.ledger.drain_energy_out
                + receipt.inter_ofe_runon_energy.as_j_m2()
                - receipt.wb14_ingress_energy.as_j_m2()
                - receipt.wb14_runoff_energy.as_j_m2();
            let floor_drain_mass_scale = r.ledger.drain_mass_out.abs()
                + receipt.inter_ofe_runon_mass.as_kg_m2().abs()
                + receipt.wb14_ingress_mass.as_kg_m2().abs()
                + receipt.wb14_runoff_mass.as_kg_m2().abs();
            let floor_drain_energy_scale = r.ledger.drain_energy_out.abs()
                + receipt.inter_ofe_runon_energy.as_j_m2().abs()
                + receipt.wb14_ingress_energy.as_j_m2().abs()
                + receipt.wb14_runoff_energy.as_j_m2().abs();
            if floor_drain_m.abs() > 1.0e-9 + 1.0e-8 * floor_drain_mass_scale
                || floor_drain_h.abs() > 1.0e-6 + 1.0e-8 * floor_drain_energy_scale
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.floor_drain_hour_closure",
                });
            }
            mass_scale += r.ledger.liquid_in.abs()
                + r.ledger.liquid_out.abs()
                + r.ledger.ice_in.abs()
                + r.ledger.ice_out.abs()
                + r.ledger.rain_mass_in.abs()
                + r.ledger.drain_mass_out.abs();
            liquid_scale += r.ledger.liquid_in.abs()
                + r.ledger.liquid_out.abs()
                + r.ledger.rain_mass_in.abs()
                + r.ledger.drain_mass_out.abs();
            ice_scale += r.ledger.ice_in.abs() + r.ledger.ice_out.abs();
            energy_scale += r.q_sw.abs()
                + r.q_lw.abs()
                + r.sensible.abs()
                + r.ledger.liquid_energy_in.abs()
                + r.ledger.liquid_energy_out.abs()
                + r.ledger.ice_energy_in.abs()
                + r.ledger.ice_energy_out.abs()
                + r.ledger.rain_energy_in.abs()
                + r.ledger.drain_energy_out.abs();
            c.gross_melt += r.ledger.melt
                + r.soil_melt.iter().sum::<f64>()
                + receipt
                    .completed
                    .transport
                    .soil_melt
                    .iter()
                    .map(|x| x.as_kg_m2())
                    .sum::<f64>();
            c.gross_freeze += r.ledger.freeze
                + r.soil_freeze.iter().sum::<f64>()
                + receipt
                    .completed
                    .transport
                    .soil_freeze
                    .iter()
                    .map(|x| x.as_kg_m2())
                    .sum::<f64>();
            c.q_sw += r.q_sw;
            c.q_lw += r.q_lw;
            c.sensible += r.sensible;
            c.top_litter_debit += r.top_litter_debit;
            c.top_soil_credit += r.top_soil_credit;
            c.internal_owner_debits += r.internal_owner_debits.iter().sum::<f64>();
            c.internal_receiver_credits += r.internal_receiver_credits.iter().sum::<f64>();
            energy_scale += r.top_litter_debit.abs()
                + r.top_soil_credit.abs()
                + r.internal_owner_debits
                    .iter()
                    .map(|value| value.abs())
                    .sum::<f64>()
                + r.internal_receiver_credits
                    .iter()
                    .map(|value| value.abs())
                    .sum::<f64>();
            if receipt.gross_edges.len() != receipt.completed.transport.edge_receipts.len() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.gross_edges",
                });
            }
            let transport_layer_count = receipt.completed.thermal.poststate.soil.len();
            if receipt
                .completed
                .transport
                .edge_receipts
                .iter()
                .any(|edge| match &edge.transfer {
                    crate::NativeGroundLiquidTransfer::ExternalIngress {
                        receiver_layer, ..
                    } => *receiver_layer >= transport_layer_count,
                    crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer, .. } => {
                        *donor_layer >= transport_layer_count
                    }
                    crate::NativeGroundLiquidTransfer::Internal {
                        donor_layer,
                        receiver_layer,
                        ..
                    } => {
                        *donor_layer >= transport_layer_count
                            || *receiver_layer >= transport_layer_count
                    }
                })
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.transport_edge_index",
                });
            }
            let mut gross_ingress_m = 0.0;
            let mut mapped_ingress_h = 0.0;
            for (source, edge) in receipt
                .gross_edges
                .iter()
                .zip(&receipt.completed.transport.edge_receipts)
            {
                Self::validate_native_gross_edge_topology(
                    source,
                    transport_layer_count,
                    receipt.completed.hour_index,
                )?;
                let m = edge.mass.as_kg_m2();
                let h = edge.enthalpy.as_j_m2();
                match (&source, &edge.transfer) {
                    (crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { receiver_layer, amount_m }, crate::NativeGroundLiquidTransfer::ExternalIngress { receiver_layer: transport_receiver, donor_lineage, mass, enthalpy, donor_temperature, caloric_model }) if receiver_layer == transport_receiver && donor_lineage == "native-wb14-ingress" && mass == &edge.mass && enthalpy == &edge.enthalpy && *caloric_model == crate::NativeGroundLiquidCaloricModel::V1 && crate::native_ground::native_liquid_temperature_from_supplied_enthalpy(m, h).is_ok_and(|expected| expected == *donor_temperature) && m.to_bits() == (amount_m * 1000.0).to_bits() && edge.donor_debit_mass.is_none() && edge.donor_debit_enthalpy.is_none() && edge.receiver_credit_mass.as_ref() == Some(&edge.mass) && edge.receiver_credit_enthalpy.as_ref() == Some(&edge.enthalpy) => { external_in_m += m; external_in_h += h; gross_ingress_m += amount_m * 1000.0; mapped_ingress_h += h; mass_scale += m.abs(); liquid_scale += m.abs(); energy_scale += h.abs(); }
                    (crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { donor_layer, amount_m, sink }, crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer: transport_donor, donor_lineage, receiver_lineage, mass }) if donor_layer == transport_donor && donor_lineage == &format!("soil-layer:{donor_layer}") && receiver_lineage == &format!("native-hydraulic-{sink:?}") && mass == &edge.mass && m.to_bits() == (amount_m * 1000.0).to_bits() && edge.receiver_credit_mass.is_none() && edge.receiver_credit_enthalpy.is_none() && edge.donor_debit_mass.as_ref() == Some(&edge.mass) && edge.donor_debit_enthalpy.as_ref() == Some(&edge.enthalpy) => {
                        external_out_m += m;
                        external_out_h += h;
                        if matches!(sink, crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant) {
                            c.plant_export_mass_debit += m;
                            c.plant_export_energy_debit += h;
                            plant_external_credits.push(DirectNativePlantExternalCredit {
                                accepted_hour_index: receipt.completed.hour_index,
                                donor_layer: *donor_layer,
                                mass: edge.mass,
                                enthalpy: edge.enthalpy,
                            });
                        }
                        mass_scale += m.abs();
                        liquid_scale += m.abs();
                        energy_scale += h.abs();
                    }
                    (crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal { donor_layer, receiver_layer, amount_m, source }, crate::NativeGroundLiquidTransfer::Internal { donor_layer: transport_donor, receiver_layer: transport_receiver, donor_lineage, receiver_lineage, mass }) if donor_layer == transport_donor && receiver_layer == transport_receiver && donor_lineage == &format!("native-hydraulic-{source:?}-donor:{donor_layer}") && receiver_lineage == &format!("native-hydraulic-{source:?}-receiver:{receiver_layer}") && mass == &edge.mass && m.to_bits() == (amount_m * 1000.0).to_bits() && edge.donor_debit_mass.as_ref() == Some(&edge.mass) && edge.receiver_credit_mass.as_ref() == Some(&edge.mass) && edge.donor_debit_enthalpy.as_ref() == Some(&edge.enthalpy) && edge.receiver_credit_enthalpy.as_ref() == Some(&edge.enthalpy) => {
                        let (Some(debit_m), Some(credit_m), Some(debit_h), Some(credit_h)) = (
                            edge.donor_debit_mass.as_ref(),
                            edge.receiver_credit_mass.as_ref(),
                            edge.donor_debit_enthalpy.as_ref(),
                            edge.receiver_credit_enthalpy.as_ref(),
                        ) else {
                            return Err(DirectRuntimeError::DirectDomainViolation { field: "native_daily_inventory.gross_edge_parity" });
                        };
                        let debit_m = debit_m.as_kg_m2();
                        let credit_m = credit_m.as_kg_m2();
                        let debit_h = debit_h.as_j_m2();
                        let credit_h = credit_h.as_j_m2();
                        internal_debit_m += debit_m;
                        internal_credit_m += credit_m;
                        internal_debit_h += debit_h;
                        internal_credit_h += credit_h;
                        mass_scale += debit_m.abs() + credit_m.abs();
                        liquid_scale += debit_m.abs() + credit_m.abs();
                        energy_scale += debit_h.abs() + credit_h.abs();
                    }
                    _ => return Err(DirectRuntimeError::DirectDomainViolation { field: "native_daily_inventory.gross_edge_parity" }),
                }
            }
            let expected_transport_edges = DirectFrameExecutor::admit_native_transport_edges(
                &receipt.gross_edges,
                receipt.wb14_ingress_mass.as_kg_m2(),
                receipt.wb14_ingress_energy.as_j_m2(),
            )?
            .transport_edges;
            if expected_transport_edges
                .iter()
                .zip(&receipt.completed.transport.edge_receipts)
                .any(|(expected, retained)| {
                    matches!(
                        (expected, &retained.transfer),
                        (
                            crate::NativeGroundLiquidTransfer::ExternalIngress {
                                enthalpy: expected_h,
                                ..
                            },
                            crate::NativeGroundLiquidTransfer::ExternalIngress {
                                enthalpy: retained_h,
                                ..
                            }
                        ) if expected_h != retained_h
                    )
                })
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.canonical_ingress_partition",
                });
            }
            Self::validate_hourly_transport_receipt(receipt, parameters)?;
            let ingress_recorder_scale_m =
                gross_ingress_m.abs() + receipt.recorder_ingress_mass.as_kg_m2().abs();
            let ingress_wb14_scale_m =
                gross_ingress_m.abs() + receipt.wb14_ingress_mass.as_kg_m2().abs();
            let ingress_scale_h =
                mapped_ingress_h.abs() + receipt.wb14_ingress_energy.as_j_m2().abs();
            if (gross_ingress_m - receipt.recorder_ingress_mass.as_kg_m2()).abs()
                > 1.0e-9 + 1.0e-8 * ingress_recorder_scale_m
                || (gross_ingress_m - receipt.wb14_ingress_mass.as_kg_m2()).abs()
                    > 1.0e-9 + 1.0e-8 * ingress_wb14_scale_m
                || (mapped_ingress_h - receipt.wb14_ingress_energy.as_j_m2()).abs()
                    > 1.0e-6 + 1.0e-8 * ingress_scale_h
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.hourly_ingress_custody",
                });
            }
        }
        c.plant_export_mass_credit = plant_external_credits
            .iter()
            .map(|credit| credit.mass.as_kg_m2())
            .sum();
        c.plant_export_energy_credit = plant_external_credits
            .iter()
            .map(|credit| credit.enthalpy.as_j_m2())
            .sum();
        Self::validate_plant_external_credits(
            c.plant_export_mass_debit,
            c.plant_export_energy_debit,
            &plant_external_credits,
        )?;
        c.plant_external_credits = plant_external_credits.into_boxed_slice();
        let pre_m = self.initial.litter.total_water.as_kg_m2()
            + self
                .initial
                .soil
                .iter()
                .map(|x| x.total_water.as_kg_m2())
                .sum::<f64>();
        let post_m = self.final_state.litter.total_water.as_kg_m2()
            + self
                .final_state
                .soil
                .iter()
                .map(|x| x.total_water.as_kg_m2())
                .sum::<f64>();
        let pre_h = self.initial.litter.enthalpy.as_j_m2()
            + self
                .initial
                .soil
                .iter()
                .map(|x| x.enthalpy.as_j_m2())
                .sum::<f64>();
        let post_h = self.final_state.litter.enthalpy.as_j_m2()
            + self
                .final_state
                .soil
                .iter()
                .map(|x| x.enthalpy.as_j_m2())
                .sum::<f64>();
        let pre_w = self.initial.litter.liquid.as_kg_m2()
            + self
                .initial_soil_phase
                .iter()
                .map(|x| x.liquid.as_kg_m2())
                .sum::<f64>();
        let post_w = self.final_state.litter.liquid.as_kg_m2()
            + self
                .final_soil_phase
                .iter()
                .map(|x| x.liquid.as_kg_m2())
                .sum::<f64>();
        let pre_i = self.initial.litter.ice.as_kg_m2()
            + self
                .initial_soil_phase
                .iter()
                .map(|x| x.ice.as_kg_m2())
                .sum::<f64>();
        let post_i = self.final_state.litter.ice.as_kg_m2()
            + self
                .final_soil_phase
                .iter()
                .map(|x| x.ice.as_kg_m2())
                .sum::<f64>();
        // NG40 V2 retains the two independently witnessed half-clock drain
        // transfers on the generic ground receipts. They are inflow to this
        // ground-column inventory, not an external hydraulic transport edge.
        // `validate_generic_cold_records` has already required each receipt
        // to match its phase drainage pair bit-for-bit.
        let (
            inward_snow_drain_mass,
            inward_snow_drain_energy,
            inward_snow_drain_mass_scale,
            inward_snow_drain_energy_scale,
        ) = if is_v2 {
            self.generic_cold_records
                .iter()
                .fold((0.0, 0.0, 0.0, 0.0), |totals, record| {
                    let ledger = &record.ground_receipt().ledger;
                    (
                        totals.0 + ledger.inward_snow_drain_mass,
                        totals.1 + ledger.inward_snow_drain_energy,
                        totals.2 + ledger.inward_snow_drain_mass.abs(),
                        totals.3 + ledger.inward_snow_drain_energy.abs(),
                    )
                })
        } else {
            (0.0, 0.0, 0.0, 0.0)
        };
        let mass_residual =
            (post_m - pre_m) - c.vapor_liquid_mass_in - c.rain_mass_in - c.vapor_ice_mass_in
                + c.vapor_liquid_mass_out
                + c.vapor_ice_mass_out
                + c.floor_drain_mass_out
                - inward_snow_drain_mass
                - external_in_m
                + external_out_m
                + internal_debit_m
                - internal_credit_m;
        let liquid_residual = (post_w - pre_w) - c.vapor_liquid_mass_in - c.rain_mass_in
            + c.vapor_liquid_mass_out
            + c.floor_drain_mass_out
            - inward_snow_drain_mass
            - external_in_m
            + external_out_m
            + internal_debit_m
            - internal_credit_m
            - c.gross_melt
            + c.gross_freeze;
        let ice_residual =
            (post_i - pre_i) - c.vapor_ice_mass_in + c.vapor_ice_mass_out + c.gross_melt
                - c.gross_freeze;
        let (snow_contact, snow_contact_scale) = if is_v2 {
            let mut contact = 0.0;
            let mut scale = 0.0;
            for pair in self.generic_cold_records.chunks_exact(2) {
                let first = pair[0].ground_receipt().snow_contact_out;
                let second = pair[1].ground_receipt().snow_contact_out;
                let joined = first + second;
                contact += joined;
                scale += first.abs() + second.abs();
            }
            (contact, scale)
        } else {
            (0.0, 0.0)
        };
        let energy_residual_without_snow_contact =
            (post_h - pre_h) - c.q_sw - c.q_lw + c.sensible - c.liquid_energy_in - c.rain_energy_in
                + c.liquid_energy_out
                - c.ice_energy_in
                + c.ice_energy_out
                + c.floor_drain_energy_out
                + c.top_litter_debit
                + c.top_soil_credit
                + c.internal_owner_debits
                + c.internal_receiver_credits
                - inward_snow_drain_energy
                - external_in_h
                + external_out_h
                + internal_debit_h
                - internal_credit_h;
        // Keep the bare V1 operation ordering bit-for-bit identical.  V2 is
        // the only grammar that owns the two-clock contact exchange.
        let material_external_energy = self
            .material_event
            .as_deref()
            .map_or(0.0, |event| event.report.external_energy_j_m2);
        let energy_residual = if is_v2 {
            energy_residual_without_snow_contact + snow_contact + material_external_energy
        } else {
            energy_residual_without_snow_contact + material_external_energy
        };
        mass_scale += pre_m.abs() + post_m.abs() + inward_snow_drain_mass_scale;
        liquid_scale += pre_w.abs()
            + post_w.abs()
            + c.gross_melt.abs()
            + c.gross_freeze.abs()
            + inward_snow_drain_mass_scale;
        ice_scale += pre_i.abs() + post_i.abs() + c.gross_melt.abs() + c.gross_freeze.abs();
        energy_scale += Self::ownerwise_daily_energy_scale(&self.initial, &self.final_state)
            + snow_contact_scale
            + inward_snow_drain_energy_scale
            + material_external_energy.abs();
        if ![
            mass_residual,
            liquid_residual,
            ice_residual,
            energy_residual,
            mass_scale,
            liquid_scale,
            ice_scale,
            energy_scale,
            c.q_lw,
            c.vapor_energy_in,
            c.vapor_energy_out,
            c.liquid_energy_in,
            c.liquid_energy_out,
            c.ice_energy_in,
            c.ice_energy_out,
            c.top_litter_debit,
            c.top_soil_credit,
            c.internal_owner_debits,
            c.internal_receiver_credits,
        ]
        .iter()
        .all(|x| x.is_finite())
            || mass_residual.abs() > 1e-9 + 1e-8 * mass_scale
            || liquid_residual.abs() > 1e-9 + 1e-8 * liquid_scale
            || ice_residual.abs() > 1e-9 + 1e-8 * ice_scale
            || (owner_epoch_proof.is_none() && energy_residual.abs() > 1e-6 + 1e-8 * energy_scale)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.independent_closure",
            });
        }
        self.owner_epoch_energy = owner_epoch_proof.map(Box::new);
        *self.closure = c;
        Ok(())
    }

    fn ownerwise_daily_energy_scale(
        initial: &crate::native_ground::NativeGroundState,
        final_state: &crate::native_ground::NativeGroundState,
    ) -> f64 {
        initial.litter.enthalpy.as_j_m2().abs()
            + initial
                .soil
                .iter()
                .map(|soil| soil.enthalpy.as_j_m2().abs())
                .sum::<f64>()
            + final_state.litter.enthalpy.as_j_m2().abs()
            + final_state
                .soil
                .iter()
                .map(|soil| soil.enthalpy.as_j_m2().abs())
                .sum::<f64>()
    }

    fn validate_native_gross_edge_topology(
        source: &crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge,
        layer_count: usize,
        accepted_hour_index: u8,
    ) -> Result<(), DirectRuntimeError> {
        use crate::direct_runtime::subsurface::{
            DirectNativeHydraulicExternalSink as Sink, DirectNativeHydraulicGrossEdge as Gross,
                    };

        let topology = |valid: bool| {
            if valid {
                Ok(())
            } else {
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.gross_edge_topology",
                })
            }
        };
        match source {
            Gross::ExternalIngress {
                receiver_layer,
                amount_m,
            } => {
                if !amount_m.is_finite() || *amount_m < 0.0 {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.gross_ingress_amount",
                    });
                }
                topology(*receiver_layer < layer_count)
            }
            Gross::Internal {
                donor_layer,
                receiver_layer,
                amount_m,
                source,
            } => {
                if !amount_m.is_finite() || *amount_m <= 0.0 {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.gross_internal_amount",
                    });
                }
                let valid = source.permits_layer_pair(*donor_layer, *receiver_layer, layer_count);
                topology(valid)
            }
            Gross::ExternalEgress {
                donor_layer,
                amount_m,
                sink,
            } => {
                if !amount_m.is_finite() || *amount_m <= 0.0 {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.gross_egress_amount",
                    });
                }
                let valid = match sink {
                    Sink::TopSaturation => *donor_layer == 0 && layer_count > 0,
                    Sink::BottomPercolation => donor_layer
                        .checked_add(1)
                        .is_some_and(|bottom| bottom == layer_count),
                    Sink::TileDrain | Sink::Lateral => *donor_layer < layer_count,
                    Sink::Plant => *donor_layer < layer_count && accepted_hour_index == 23,
                };
                topology(valid)
            }
        }
    }

    fn validate_plant_external_credits(
        debit_mass: f64,
        debit_energy: f64,
        credits: &[DirectNativePlantExternalCredit],
    ) -> Result<(), DirectRuntimeError> {
        let credit_mass = credits
            .iter()
            .map(|credit| credit.mass.as_kg_m2())
            .sum::<f64>();
        let credit_energy = credits
            .iter()
            .map(|credit| credit.enthalpy.as_j_m2())
            .sum::<f64>();
        let mass_scale = debit_mass.abs() + credit_mass.abs();
        let energy_scale = debit_energy.abs() + credit_energy.abs();
        if credits
            .iter()
            .any(|credit| credit.accepted_hour_index != 23)
            || ![
                debit_mass,
                debit_energy,
                credit_mass,
                credit_energy,
                mass_scale,
                energy_scale,
            ]
            .iter()
            .all(|value| value.is_finite())
            || (debit_mass - credit_mass).abs() > 1.0e-9 + 1.0e-8 * mass_scale
            || (debit_energy - credit_energy).abs() > 1.0e-6 + 1.0e-8 * energy_scale
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.plant_external_credit",
            });
        }
        Ok(())
    }

    #[allow(
        clippy::too_many_lines,
        reason = "The one-hour gross-topology and paired caloric posting proof is deliberately co-located to preserve its exact rejection boundary."
    )]
    fn validate_hourly_transport_receipt(
        receipt: &DirectNativeHourlyReceipt,
        parameters: &crate::native_ground::NativeGroundParameters,
    ) -> Result<(), DirectRuntimeError> {
        let pre = &receipt.completed.thermal.poststate;
        let post = &receipt.completed.transport.poststate;
        let pre_phase = crate::native_ground::project_native_ground_soil_phases(pre, parameters)
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let post_phase = crate::native_ground::project_native_ground_soil_phases(post, parameters)
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        if pre.soil.len() != post.soil.len()
            || pre.soil.len() != pre_phase.len()
            || pre.soil.len() != post_phase.len()
            || pre.soil.len() != receipt.completed.transport.soil_melt.len()
            || pre.soil.len() != receipt.completed.transport.soil_freeze.len()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.transport_layers",
            });
        }
        let mut dm = vec![0.0; pre.soil.len()];
        let mut dh = vec![0.0; pre.soil.len()];
        let mut mass_scale = vec![0.0; pre.soil.len()];
        let mut energy_scale = vec![0.0; pre.soil.len()];
        for edge in &receipt.completed.transport.edge_receipts {
            let mass = edge.mass.as_kg_m2();
            let energy = edge.enthalpy.as_j_m2();
            if !mass.is_finite() || !energy.is_finite() || mass < 0.0 {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.transport_edge_values",
                });
            }
            match &edge.transfer {
                crate::NativeGroundLiquidTransfer::ExternalIngress { receiver_layer, .. } => {
                    if *receiver_layer >= pre.soil.len() {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.transport_edge_index",
                        });
                    }
                    dm[*receiver_layer] += mass;
                    dh[*receiver_layer] += energy;
                    mass_scale[*receiver_layer] += mass.abs();
                    energy_scale[*receiver_layer] += energy.abs();
                }
                crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer, .. } => {
                    if *donor_layer >= pre.soil.len() {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.transport_edge_index",
                        });
                    }
                    dm[*donor_layer] -= mass;
                    dh[*donor_layer] -= energy;
                    mass_scale[*donor_layer] += mass.abs();
                    energy_scale[*donor_layer] += energy.abs();
                }
                crate::NativeGroundLiquidTransfer::Internal {
                    donor_layer,
                    receiver_layer,
                    ..
                } => {
                    if *donor_layer >= pre.soil.len() || *receiver_layer >= pre.soil.len() {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.transport_edge_index",
                        });
                    }
                    dm[*donor_layer] -= mass;
                    dm[*receiver_layer] += mass;
                    dh[*donor_layer] -= energy;
                    dh[*receiver_layer] += energy;
                    mass_scale[*donor_layer] += mass.abs();
                    mass_scale[*receiver_layer] += mass.abs();
                    energy_scale[*donor_layer] += energy.abs();
                    energy_scale[*receiver_layer] += energy.abs();
                }
            }
        }
        for i in 0..pre.soil.len() {
            let melt = receipt.completed.transport.soil_melt[i].as_kg_m2();
            let freeze = receipt.completed.transport.soil_freeze[i].as_kg_m2();
            let m_residual =
                post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2() - dm[i];
            let h_residual =
                post.soil[i].enthalpy.as_j_m2() - pre.soil[i].enthalpy.as_j_m2() - dh[i];
            let w_residual =
                post_phase[i].liquid.as_kg_m2() - pre_phase[i].liquid.as_kg_m2() - dm[i] - melt
                    + freeze;
            let i_residual =
                post_phase[i].ice.as_kg_m2() - pre_phase[i].ice.as_kg_m2() + melt - freeze;
            let m_scale = post.soil[i].total_water.as_kg_m2().abs()
                + pre.soil[i].total_water.as_kg_m2().abs()
                + mass_scale[i];
            let w_scale = post_phase[i].liquid.as_kg_m2().abs()
                + pre_phase[i].liquid.as_kg_m2().abs()
                + mass_scale[i]
                + melt.abs()
                + freeze.abs();
            let i_scale = post_phase[i].ice.as_kg_m2().abs()
                + pre_phase[i].ice.as_kg_m2().abs()
                + melt.abs()
                + freeze.abs();
            let h_scale = post.soil[i].enthalpy.as_j_m2().abs()
                + pre.soil[i].enthalpy.as_j_m2().abs()
                + energy_scale[i];
            if ![
                m_residual, h_residual, w_residual, i_residual, m_scale, w_scale, i_scale, h_scale,
            ]
            .iter()
            .all(|value| value.is_finite())
                || m_residual.abs() > 1e-9 + 1e-8 * m_scale
                || w_residual.abs() > 1e-9 + 1e-8 * w_scale
                || i_residual.abs() > 1e-9 + 1e-8 * i_scale
                || h_residual.abs() > 1e-6 + 1e-8 * h_scale
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.transport_layer_closure",
                });
            }
        }
        Ok(())
    }
}

fn native_static_hydraulic_references_match(
    prior: &DirectNativeHydraulicAudit,
    candidate: &DirectNativeHydraulicAudit,
) -> bool {
    prior.depths_m == candidate.depths_m
        && prior.porosities == candidate.porosities
        && prior.residuals_m == candidate.residuals_m
        && prior.field_capacities_m == candidate.field_capacities_m
        && native_qualified_hydraulic_inputs_match(
            &prior.percolation,
            &prior.subsurface,
            &candidate.percolation,
            &candidate.subsurface,
        )
}

fn native_audit_vectors_match_sources(audit: &DirectNativeHydraulicAudit) -> bool {
    audit.depths_m.len() == audit.percolation.layers.len()
        && audit.porosities.len() == audit.percolation.layers.len()
        && audit.residuals_m.len() == audit.percolation.layers.len()
        && audit.field_capacities_m.len() == audit.percolation.layers.len()
        && audit
            .percolation
            .layers
            .iter()
            .enumerate()
            .all(|(index, layer)| {
                audit.depths_m[index].to_bits() == layer.depth_m.to_bits()
                    && audit.porosities[index].to_bits() == layer.porosity.to_bits()
                    && audit.residuals_m[index].to_bits()
                        == (layer.residual_theta * layer.depth_m).to_bits()
                    && audit.field_capacities_m[index].to_bits() == layer.field_capacity_m.to_bits()
            })
        && audit.subsurface.layers.len() == audit.percolation.layers.len()
}

pub(crate) fn native_qualified_hydraulic_inputs_match(
    prior_percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
    prior_subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
    subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
) -> bool {
    // Compare the same keys that cross the checkpoint boundary, without
    // materializing vectors during hourly receipt validation.
    DirectNativeStaticSettings::new(prior_percolation, prior_subsurface)
        == DirectNativeStaticSettings::new(percolation, subsurface)
        && static_percolation_layers(prior_percolation).eq(static_percolation_layers(percolation))
        && static_subsurface_layers(prior_subsurface).eq(static_subsurface_layers(subsurface))
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectNativeHydraulicAudit {
    pub(crate) root_demand: crate::direct_runtime::DirectNativeGroundRootDemandWitness,
    pub(crate) percolation: crate::direct_runtime::subsurface::DirectPercolationInputs,
    pub(crate) subsurface: crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    pub(crate) depths_m: Vec<f64>,
    pub(crate) porosities: Vec<f64>,
    pub(crate) residuals_m: Vec<f64>,
    pub(crate) field_capacities_m: Vec<f64>,
    pub(crate) wb14: crate::direct_runtime::DirectNativeGroundWb14Witness,
    pub(crate) selected_pmet: crate::direct_runtime::native_pmet::NativePmetSealedAudit,
}

/// Qualified inputs supplied independently by the receiving job. The native
/// consumer remains the owner of dynamic mass and enthalpy.
#[derive(Debug, Clone, PartialEq)]
struct DirectNativeRestartInputs {
    percolation: crate::direct_runtime::subsurface::DirectPercolationInputs,
    subsurface: crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
}

impl DirectNativeRestartInputs {
    fn references(&self) -> DirectNativeStaticHydraulicReferences {
        DirectNativeStaticHydraulicReferences::from_inputs(&self.percolation, &self.subsurface)
    }
}

/// Serializable exact projection of the values compared across native days.
/// Day-varying forcing and packet clock values are intentionally excluded.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct DirectNativeStaticHydraulicReferences {
    settings: DirectNativeStaticSettings,
    layer_values: Vec<[u64; 9]>,
    subsurface_layer_values: Vec<[u64; 9]>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct DirectNativeStaticSettings {
    percolation_scalars: [u64; 3],
    percolation_flags: [bool; 2],
    /// Stable protocol code: 1 daily, 2 hourly.
    percolation_cadence: u8,
    percolation_substeps: usize,
    subsurface_scalars: [u64; 8],
    subsurface_flags: [bool; 2],
    subsurface_mode: i32,
    subsurface_substeps: usize,
}

/// Exact identities of both engine-owned optical bases.  The supplied V1 raw
/// basis is caller custody; V2 is an internal engine asset and therefore must
/// be bound separately across a fresh-process restart.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct DirectNativeOpticalAssetIdentities {
    v1_basis_id: String,
    v1_sha256: String,
    v1_length_bytes: u64,
    v2_basis_id: String,
    v2_sha256: String,
    v2_length_bytes: u64,
}

impl DirectNativeOpticalAssetIdentities {
    fn current() -> Self {
        let (v1_basis_id, v1_sha256, v1_length_bytes, v2_basis_id, v2_sha256, v2_length_bytes) =
            crate::native_ground::generic_cold_optical_asset_identities();
        Self {
            v1_basis_id: v1_basis_id.into(),
            v1_sha256: v1_sha256.into(),
            v1_length_bytes,
            v2_basis_id: v2_basis_id.into(),
            v2_sha256: v2_sha256.into(),
            v2_length_bytes,
        }
    }
}

/// Opaque, versioned native Direct midnight custody.  Only an authenticated
/// Direct frame can mint or restore this value.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeMidnightCheckpoint {
    bytes: Vec<u8>,
}

/// Caller-authenticated custody outside the Direct frame.  The runner obtains
/// these digests from independently retained raw bytes after requalifying the
/// complete V2 document; embedded checkpoint values never select an input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectSuppliedNativeV2RestartContext {
    pub runfile_sha256: String,
    pub supplied_sha256: String,
    pub committed_day_ordinal: u64,
    pub committed_day_interval_id: u64,
    pub committed_sink_sha256: String,
    pub committed_day_manifest_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectSuppliedNativeV3RestartContext {
    pub runfile_sha256: String,
    pub supplied_sha256: String,
    pub management_sha256: String,
    pub sidecar_sha256: String,
    pub committed_day_ordinal: u64,
    pub committed_day_interval_id: u64,
    pub committed_sink_sha256: String,
    pub committed_day_manifest_sha256: String,
}

pub struct DirectSuppliedNativeV3RestoreInputs<'a> {
    pub percolation: &'a crate::direct_runtime::subsurface::DirectPercolationInputs,
    pub subsurface: &'a crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    /// Re-admitted terminal record from the independently retained V5 bytes.
    /// This is deliberately outside the checkpoint: checkpoint bytes must not
    /// be allowed to describe the state which authorizes their installation.
    pub expected_v5: &'a DirectSuppliedNativeV3ExpectedV5,
    pub expected_supplied_receipt_ids: &'a std::collections::BTreeSet<String>,
    /// Fresh D0 qualified envelope precipitation, integrated on ground area.
    pub expected_precipitation_m: f64,
    pub next_day_date: &'a str,
    pub residue_seed: &'a crate::runtime_inputs::DirectNativeCroplandResidueSeed,
}

fn v3_source_genesis_matches(
    genesis: &DirectNativeMaterialGenesis,
    seed: &crate::runtime_inputs::DirectNativeCroplandResidueSeed,
    management_sha256: &str,
) -> bool {
    genesis.management_sha256 == management_sha256
        && genesis.initial_source_index == seed.initial_source_index
        && genesis.residue_id == seed.residue_id
        && genesis.rtyp == seed.rtyp
        && [
            (genesis.cover_coefficient, seed.cover_coefficient), (genesis.raw_rspace_m, seed.raw_rspace_m),
            (genesis.raw_width_m, seed.raw_width_m), (genesis.raw_ridge_cover, seed.raw_ridge_cover),
            (genesis.raw_rill_cover, seed.raw_rill_cover), (genesis.rspace_m, seed.rspace_m),
            (genesis.width_m, seed.width_m), (genesis.ridge_cover, seed.ridge_cover),
            (genesis.rill_cover, seed.rill_cover), (genesis.interrill_weight, seed.interrill_weight),
            (genesis.oratea_per_day, seed.oratea), (genesis.orater_per_day, seed.orater),
            (genesis.fact, seed.fact), (genesis.raw_dead_root_kg_m2, seed.root_mass_kg_m2),
            (genesis.raw_buried_kg_m2, seed.buried_mass_kg_m2), (genesis.source_flat_mass_kg_m2, seed.physical_flat_mass_kg_m2()),
        ].iter().all(|(a,b)| a.to_bits() == b.to_bits())
}

/// Compares canonical closed custody encodings after their individual domain
/// validation.  It retains signed-zero distinction and never treats two
/// serialization failures as equal evidence.
fn v3_custody_bits_match<T: serde::Serialize>(left: &T, right: &T) -> bool {
    match (serde_json::to_vec(left), serde_json::to_vec(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

/// Typed restore boundary for the authenticated full V5 terminal record.
/// The runner admits the closed V5 grammar before constructing this witness;
/// Direct compares its candidate against these terminal/source fields before
/// replacing a fresh owner.
#[derive(Debug, Clone)]
pub struct DirectSuppliedNativeV3ExpectedV5 {
    pub sink_sha256: String,
    pub parameters_after: crate::native_ground::NativeGroundParameters,
    pub final_state: crate::native_ground::NativeGroundState,
    pub post_biology: DirectGrowthStateSurface,
    pub final_water_stress: f64,
    pub management_sha256: String,
    /// Complete closed V5 projection, parsed by the public reader.  This is
    /// compared against the private replay before a restored owner installs.
    pub material_history: MaterialHistoryV5,
    pub flat_receiver_id: String,
    pub root_receiver_id: String,
    pub buried_receiver_id: String,
    pub next_date: String,
}

fn v3_terminal_witness_matches(expected: &DirectSuppliedNativeV3ExpectedV5, management_sha256: &str, material: &DirectNativeCroplandResidueCustody, consumer: &crate::native_ground::NativeGroundConsumer, growth: DirectGrowthStateSurface, ws: f64) -> bool {
    let Some(last) = material.history.last() else { return false; };
    let same = |a: f64, b: f64| a.to_bits() == b.to_bits();
    let actual_parameters = consumer.soil_parameters(); let expected_parameters = &expected.parameters_after;
    let same_vec = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(a,b)|same(*a,*b));
    let parameters = same(actual_parameters.litter_depth_m,expected_parameters.litter_depth_m) && same(actual_parameters.litter_dry_density_kg_m3,expected_parameters.litter_dry_density_kg_m3) && same(actual_parameters.litter_specific_heat_j_kg_k,expected_parameters.litter_specific_heat_j_kg_k) && same_vec(&actual_parameters.soil_depth_m,&expected_parameters.soil_depth_m) && same_vec(&actual_parameters.soil_porosity,&expected_parameters.soil_porosity) && same_vec(&actual_parameters.soil_solid_heat_capacity_j_m3_k,&expected_parameters.soil_solid_heat_capacity_j_m3_k) && same_vec(&actual_parameters.soil_suction_m,&expected_parameters.soil_suction_m) && same_vec(&actual_parameters.soil_b,&expected_parameters.soil_b) && same_vec(&actual_parameters.soil_solid_k_w_m_k,&expected_parameters.soil_solid_k_w_m_k) && same_vec(&actual_parameters.soil_dry_k_w_m_k,&expected_parameters.soil_dry_k_w_m_k);
    let a=consumer.state(); let b=&expected.final_state;
    let state = a.litter.capacity_state==b.litter.capacity_state && same(a.litter.total_water.as_kg_m2(),b.litter.total_water.as_kg_m2()) && same(a.litter.liquid.as_kg_m2(),b.litter.liquid.as_kg_m2()) && same(a.litter.ice.as_kg_m2(),b.litter.ice.as_kg_m2()) && same(a.litter.enthalpy.as_j_m2(),b.litter.enthalpy.as_j_m2()) && same(a.litter.temperature.as_kelvin(),b.litter.temperature.as_kelvin()) && a.soil.len()==b.soil.len() && a.soil.iter().zip(&b.soil).all(|(a,b)|same(a.total_water.as_kg_m2(),b.total_water.as_kg_m2()) && same(a.enthalpy.as_j_m2(),b.enthalpy.as_j_m2()) && same(a.temperature.as_kelvin(),b.temperature.as_kelvin()));
    let expected_biology = expected.post_biology;
    let biology = same(growth.sumgdd,expected_biology.sumgdd) && same(growth.live_biomass_kg_m2,expected_biology.live_biomass_kg_m2) && same(growth.interception_live_biomass_kg_m2,expected_biology.interception_live_biomass_kg_m2) && same(growth.canopy_height_m,expected_biology.canopy_height_m) && same(growth.canopy_cover_fraction,expected_biology.canopy_cover_fraction) && same(growth.leaf_area_index,expected_biology.leaf_area_index) && same(growth.root_mass_kg_m2,expected_biology.root_mass_kg_m2) && same(growth.root_depth_m,expected_biology.root_depth_m) && same(growth.harvest_index,expected_biology.harvest_index);
    let history = project_material_history_v5(&material.genesis, &material.history)
        .is_ok_and(|actual| v3_custody_bits_match(&actual, &expected.material_history));
    parameters && state && biology && history && same(ws, expected.final_water_stress) && expected.management_sha256 == management_sha256 && material.genesis.management_sha256 == expected.management_sha256 && last.receivers.flat.receiver_id == expected.flat_receiver_id && last.receivers.root.receiver_id == expected.root_receiver_id && last.receivers.buried.receiver_id == expected.buried_receiver_id
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectSuppliedNativeV3CheckpointDto {
    schema: String, version: u8, run_id: u64, hillslope_id: u32, lane_id: u32,
    binding: DirectNativeGroundBinding, runfile_sha256: String, supplied_sha256: String,
    management_sha256: String, sidecar_sha256: String, committed_day_ordinal: u64,
    committed_day_interval_id: u64, committed_sink_sha256: String,
    committed_day_manifest_sha256: String, consumer_checkpoint: Vec<u8>,
    material: DirectNativeCroplandResidueCustodyV3Dto, growth_bits: [u64; 9],
    plant_water_stress_bits: u64,
    supplied_receipt_ids: Vec<String>, static_references: DirectNativeStaticHydraulicReferences,
}

/// Freshly requalified, caller-owned inputs required to restore a supplied-V2
/// prefix. Grouping them prevents an unstructured restore argument list from
/// obscuring the all-before-mutation trust boundary.
pub struct DirectSuppliedNativeV2RestoreInputs<'a> {
    pub cold_run: &'a crate::supplied_native_contract::DirectGenericColdRunInput,
    pub percolation: &'a crate::direct_runtime::subsurface::DirectPercolationInputs,
    pub subsurface: &'a crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    pub expected_supplied_receipt_ids: &'a std::collections::BTreeSet<String>,
    pub expected_request_interval_ids: &'a std::collections::BTreeSet<u64>,
    /// V4 is authenticated by the runner against the immutable committed sink
    /// before Direct is permitted to install the restored owner.  This is a
    /// transient comparison witness, never checkpoint state.
    pub expected_v4: Option<&'a DirectSuppliedNativeV2ExpectedV4>,
    /// V7 is the authenticated public projection for a retained litter-phase
    /// day.  It is deliberately transient: the checkpoint cannot nominate
    /// either its terminal owners or its history custody.
    pub expected_v7: Option<&'a DirectSuppliedNativeV2ExpectedV7>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectSuppliedNativeV2CheckpointV1Dto {
    schema: String,
    version: u8,
    run_id: u64,
    hillslope_id: u32,
    lane_id: u32,
    binding: crate::supplied_native_contract::Binding,
    runfile_sha256: String,
    supplied_sha256: String,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    next_clock_ordinal: u64,
    committed_sink_sha256: String,
    committed_day_manifest_sha256: String,
    supplied_receipt_ids: Vec<String>,
    consumer_checkpoint: Vec<u8>,
    plant_water_stress_bits: u64,
    static_references: DirectNativeStaticHydraulicReferences,
    optical_assets: DirectNativeOpticalAssetIdentities,
}

/// Authenticated V4 sink custody supplied by the runner after its full
/// parameter-bound reader has admitted the committed sink.  `Value` is used
/// only to retain the canonical wire projections; Direct never parses an
/// unauthenticated sink or treats these values as live state.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectSuppliedNativeV2ExpectedV4 {
    pub sink_sha256: String,
    pub v4_basis: serde_json::Value,
    pub common_node: serde_json::Value,
    pub event_clock_ids: serde_json::Value,
    pub clock_cursor: u64,
    /// Present-state custody from the authenticated sink.  These are never
    /// serialized into the wrapper and are distinct from `common_node`.
    pub terminal_ground: serde_json::Value,
    pub terminal_snow: serde_json::Value,
    pub terminal_cover: serde_json::Value,
}

/// Fresh V7 public custody, constructed only after the runner has authenticated
/// the sink, manifest and source-bound V7 grammar.  `v4_*` retain Revision-49
/// history custody for mixed days; null/empty is itself the no-common witness.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectSuppliedNativeV2ExpectedV7 {
    pub sink_sha256: String,
    pub committed_day_ordinal: u64,
    pub committed_day_interval_id: u64,
    pub next_clock_ordinal: u64,
    pub terminal_ground: serde_json::Value,
    pub terminal_snow: serde_json::Value,
    pub terminal_cover: serde_json::Value,
    pub litter_clock_ids: serde_json::Value,
    pub v4_basis: serde_json::Value,
    pub common_node: serde_json::Value,
    pub event_clock_ids: serde_json::Value,
    pub clock_cursor: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectSuppliedNativeV2CheckpointV2Dto {
    schema: String,
    version: u8,
    run_id: u64,
    hillslope_id: u32,
    lane_id: u32,
    binding: crate::supplied_native_contract::Binding,
    runfile_sha256: String,
    supplied_sha256: String,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    next_clock_ordinal: u64,
    committed_sink_sha256: String,
    committed_day_manifest_sha256: String,
    supplied_receipt_ids: Vec<String>,
    consumer_checkpoint: Vec<u8>,
    plant_water_stress_bits: u64,
    static_references: DirectNativeStaticHydraulicReferences,
    optical_assets: DirectNativeOpticalAssetIdentities,
    v4_basis: serde_json::Value,
    common_node: serde_json::Value,
    event_clock_ids: serde_json::Value,
    clock_cursor: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectSuppliedNativeV2CheckpointV3Dto {
    schema: String, version: u8, run_id: u64, hillslope_id: u32, lane_id: u32,
    binding: crate::supplied_native_contract::Binding, runfile_sha256: String,
    supplied_sha256: String, committed_day_ordinal: u64,
    committed_day_interval_id: u64, next_clock_ordinal: u64,
    committed_sink_sha256: String, committed_day_manifest_sha256: String,
    supplied_receipt_ids: Vec<String>, consumer_checkpoint: Vec<u8>,
    plant_water_stress_bits: u64, static_references: DirectNativeStaticHydraulicReferences,
    optical_assets: DirectNativeOpticalAssetIdentities, sink_version: u8,
    v4_basis: serde_json::Value, common_node: serde_json::Value,
    event_clock_ids: serde_json::Value, clock_cursor: u64,
}

#[derive(serde::Deserialize)]
struct DirectSuppliedNativeV2CheckpointHeader {
    schema: String,
    version: u8,
}

fn canonical_sha256(value: &str) -> bool {
    value.len() == 64
        && value.bytes().all(|byte| {
            byte.is_ascii_digit() || (byte.is_ascii_lowercase() && byte.is_ascii_hexdigit())
        })
}

/// Public checkpoint custody retains JSON numeric scalar bit patterns.  JSON
/// `Value` equality intentionally treats `-0.0 == 0.0`; restart custody does
/// not.  This is limited to the new V7 witness so V1/V2 behavior remains
/// byte-for-byte and predicate-for-predicate unchanged.
fn v7_custody_value_eq(left: &serde_json::Value, right: &serde_json::Value) -> bool {
    match (left, right) {
        (serde_json::Value::Number(left), serde_json::Value::Number(right)) => {
            let left_integer = left.is_i64() || left.is_u64();
            let right_integer = right.is_i64() || right.is_u64();
            match (left_integer, right_integer) {
                // Clock/cursor identity is integral custody.  Never route it
                // through f64: values above 2^53 can otherwise collapse.
                (true, true) => left == right,
                // A JSON integer and a JSON float have distinct custody even
                // when their numeric values happen to compare equal.
                (true, false) | (false, true) => false,
                (false, false) => match (left.as_f64(), right.as_f64()) {
                    (Some(left), Some(right)) => left.to_bits() == right.to_bits(),
                    _ => false,
                },
            }
        }
        (serde_json::Value::Array(left), serde_json::Value::Array(right)) => left.len() == right.len()
            && left.iter().zip(right).all(|(left, right)| v7_custody_value_eq(left, right)),
        (serde_json::Value::Object(left), serde_json::Value::Object(right)) => left.len() == right.len()
            && left.iter().all(|(key, value)| right.get(key).is_some_and(|other| v7_custody_value_eq(value, other))),
        _ => left == right,
    }
}

fn v4_checkpoint_metadata(
    inventory: &DirectNativeDailyInventory,
    sink_sha256: &str,
    clock_cursor: u64,
) -> Result<Option<DirectSuppliedNativeV2ExpectedV4>, DirectRuntimeError> {
    let common: Vec<_> = inventory
        .generic_cold_records
        .iter()
        .filter_map(|record| record.common_node().map(|node| (record, node)))
        .collect();
    let Some((_, last)) = common.last() else {
        return Ok(None);
    };
    let terminal_record =
        inventory
            .generic_cold_records
            .last()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.v4_terminal",
            })?;
    let basis = serde_json::json!({
        "id": last.basis_id,
        "sha256": last.basis_sha256,
        "primitive_sha256": last.basis_primitive_sha256,
        "factor_sha256": last.basis_factor_sha256,
        "source_sha256": last.basis_source_sha256,
    });
    let ids: Vec<_> = common
        .iter()
        .map(|(record, node)| {
            let clock = record.identity().clock();
            let record_basis = serde_json::json!({
                "id": node.basis_id,
                "sha256": node.basis_sha256,
                "primitive_sha256": node.basis_primitive_sha256,
                "factor_sha256": node.basis_factor_sha256,
                "source_sha256": node.basis_source_sha256,
            });
            (
                serde_json::json!({
                    "tile": clock.tile,
                    "provider": clock.provider,
                    "ordinal": clock.ordinal,
                    "exact_start_seconds": clock.exact_start_seconds,
                    "exact_end_seconds": clock.exact_end_seconds,
                }),
                record_basis,
            )
        })
        .collect();
    if !canonical_sha256(sink_sha256)
        || common.is_empty()
        || last.common.snow_ice_kg_m2 != 0.0
        || ids.iter().any(|(_, candidate)| *candidate != basis)
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v2.checkpoint.v4_metadata",
        });
    }
    Ok(Some(DirectSuppliedNativeV2ExpectedV4 {
        sink_sha256: sink_sha256.into(),
        v4_basis: basis,
        common_node: serde_json::json!({
            "snow_ice_kg_m2": last.common.snow_ice_kg_m2,
            "litter_total_kg_m2": last.common.litter_total_kg_m2,
            "litter_liquid_kg_m2": last.common.litter_liquid_kg_m2,
            "litter_ice_kg_m2": last.common.litter_ice_kg_m2,
            "enthalpy_j_m2": last.common.enthalpy_j_m2,
            "temperature_k": last.common.temperature_k,
        }),
        event_clock_ids: serde_json::Value::Array(ids.into_iter().map(|(id, _)| id).collect()),
        clock_cursor,
        terminal_ground: native_ground_state_value(
            &inventory.final_state,
            &inventory.final_soil_phase,
        )?,
        terminal_snow: native_ground_snow_value(terminal_record.post_snow()),
        terminal_cover: snow_cover_value(terminal_record.post_cover()),
    }))
}

fn v7_checkpoint_metadata(
    inventory: &DirectNativeDailyInventory,
    sink_sha256: &str,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    clock_cursor: u64,
) -> Result<Option<DirectSuppliedNativeV2ExpectedV7>, DirectRuntimeError> {
    let litter_clock_ids: Vec<_> = inventory.generic_cold_records.iter()
        .filter(|record| record.has_litter_phase_history())
        .map(|record| {
            let clock = record.identity().clock();
            serde_json::json!({"tile": clock.tile, "provider": clock.provider,
                "ordinal": clock.ordinal, "exact_start_seconds": clock.exact_start_seconds,
                "exact_end_seconds": clock.exact_end_seconds})
        }).collect();
    if litter_clock_ids.is_empty() { return Ok(None); }
    let terminal = inventory.generic_cold_records.last().ok_or(DirectRuntimeError::DirectDomainViolation {
        field: "supplied_native_v2.checkpoint.v7_terminal",
    })?;
    let v4 = v4_checkpoint_metadata(inventory, sink_sha256, clock_cursor)?;
    let (v4_basis, common_node, event_clock_ids) = match v4 {
        Some(v4) => (v4.v4_basis, v4.common_node, v4.event_clock_ids),
        None => (serde_json::Value::Null, serde_json::Value::Null, serde_json::Value::Array(Vec::new())),
    };
    Ok(Some(DirectSuppliedNativeV2ExpectedV7 {
        sink_sha256: sink_sha256.into(), committed_day_ordinal, committed_day_interval_id,
        next_clock_ordinal: clock_cursor,
        terminal_ground: native_ground_state_value(&inventory.final_state, &inventory.final_soil_phase)?,
        terminal_snow: native_ground_snow_value(terminal.post_snow()),
        terminal_cover: snow_cover_value(terminal.post_cover()),
        litter_clock_ids: serde_json::Value::Array(litter_clock_ids),
        v4_basis, common_node, event_clock_ids, clock_cursor,
    }))
}

fn native_ground_state_value(
    state: &crate::native_ground::NativeGroundState,
    phases: &[crate::native_ground::NativeGroundSoilPhase],
) -> Result<serde_json::Value, DirectRuntimeError> {
    if state.soil.len() != phases.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v2.checkpoint.v4_terminal_ground",
        });
    }
    let litter = &state.litter;
    Ok(serde_json::json!({
        "litter": {
            "total_water_kg_m2": litter.total_water.as_kg_m2(),
            "capacity_state": match litter.capacity_state {
                crate::native_ground::NativeGroundCapacityState::Free => "Free",
                crate::native_ground::NativeGroundCapacityState::CapacityActive => "CapacityActive",
            },
            "liquid_kg_m2": litter.liquid.as_kg_m2(),
            "ice_kg_m2": litter.ice.as_kg_m2(),
            "enthalpy_j_m2": litter.enthalpy.as_j_m2(),
            "temperature_k": litter.temperature.as_kelvin(),
        },
        "soil": state.soil.iter().zip(phases).map(|(layer, phase)| serde_json::json!({
            "total_water_kg_m2": layer.total_water.as_kg_m2(),
            "liquid_kg_m2": phase.liquid.as_kg_m2(),
            "ice_kg_m2": phase.ice.as_kg_m2(),
            "enthalpy_j_m2": layer.enthalpy.as_j_m2(),
            "temperature_k": layer.temperature.as_kelvin(),
        })).collect::<Vec<_>>(),
    }))
}

fn snow_cover_value(cover: &crate::snow_cover::SnowCoverState) -> serde_json::Value {
    let next = cover.next_clock();
    let site = cover.site();
    serde_json::json!({
        "fraction": cover.fraction().get(),
        "history_kg_m2": cover.history().get(),
        "prior_drainage_kg_m2": cover.prior_drainage().get(),
        "shape_exponent": cover.shape_exponent(),
        "sigma_topo_m": site.sigma_topo_m,
        "next_clock": {
            "tile": next.tile,
            "provider": next.provider,
            "ordinal": next.ordinal,
            "exact_start_seconds": next.exact_start_seconds,
            "exact_end_seconds": next.exact_end_seconds,
        },
    })
}

fn native_ground_snow_value(
    snow: Option<&crate::native_ground::NativeGroundDrySnow>,
) -> serde_json::Value {
    snow.map_or(serde_json::Value::Null, |snow| {
        let layer = snow.layer();
        serde_json::json!({
            "mass_kg_m2": snow.upper_mass().as_kg_m2(),
            "enthalpy_j_m2": snow.upper_enthalpy().as_j_m2(),
            "temperature_k": 273.15 + snow.upper_enthalpy().as_j_m2() / (2100.0 * snow.upper_mass().as_kg_m2()),
            "thickness_m": layer.thickness_m,
            "density_kg_m3": layer.density_kg_m3,
            "age_days": layer.settle_day_count,
        })
    })
}

impl DirectNativeMidnightCheckpoint {
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DirectNativeMidnightCheckpointDto {
    version: u8,
    run_id: u64,
    hillslope_id: u32,
    lane_id: u32,
    binding: DirectNativeGroundBinding,
    consumer_checkpoint: Vec<u8>,
    plant_water_stress_bits: u64,
    static_references: DirectNativeStaticHydraulicReferences,
}

impl DirectNativeStaticHydraulicReferences {
    fn project(audit: &DirectNativeHydraulicAudit) -> Self {
        Self::from_inputs(&audit.percolation, &audit.subsurface)
    }

    fn from_inputs(
        percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
        subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    ) -> Self {
        Self {
            settings: DirectNativeStaticSettings::new(percolation, subsurface),
            layer_values: static_percolation_layers(percolation).collect(),
            subsurface_layer_values: static_subsurface_layers(subsurface).collect(),
        }
    }
}

impl DirectNativeStaticSettings {
    fn new(
        percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
        subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    ) -> Self {
        Self {
            percolation_scalars: [
                percolation.tillage_depth_m.to_bits(),
                percolation.restrictive_layer_conductivity_m_s.to_bits(),
                percolation.restrictive_layer_thickness_m.to_bits(),
            ],
            percolation_flags: [
                percolation.reconcile_legacy_soil_water_from_layers,
                percolation.restrictive_layer_enabled,
            ],
            percolation_cadence: match percolation.water_balance_cadence {
                crate::direct_runtime::subsurface::DirectWaterBalanceCadence::Daily => 1,
                crate::direct_runtime::subsurface::DirectWaterBalanceCadence::Hourly => 2,
            },
            percolation_substeps: percolation.lane_substeps,
            subsurface_scalars: [
                subsurface.avg_slope.to_bits(),
                subsurface.slope_length_m.to_bits(),
                subsurface.lateral_anisotropy_ratio.to_bits(),
                subsurface.soil_depth_m.to_bits(),
                subsurface.drainage_capacity_m.to_bits(),
                subsurface.drain_depth_m.to_bits(),
                subsurface.drain_spacing_m.to_bits(),
                subsurface.drain_diameter_m.to_bits(),
            ],
            subsurface_flags: [
                subsurface.mofe_hourly_carry_arrays_enabled,
                subsurface.drain_enabled,
            ],
            subsurface_mode: subsurface.solwpv_mode,
            subsurface_substeps: subsurface.lane_substeps,
        }
    }
}

fn native_layer_key(
    layer: &crate::direct_runtime::subsurface::DirectSubsurfaceLayerInputs,
) -> [u64; 9] {
    [
        layer.depth_m.to_bits(),
        layer.porosity.to_bits(),
        layer.residual_theta.to_bits(),
        layer.field_capacity_m.to_bits(),
        layer.upper_limit_m.to_bits(),
        layer.conductivity_m_s.to_bits(),
        layer.field_capacity_theta.to_bits(),
        layer.coca.to_bits(),
        layer.lateral_conductivity_m_s.to_bits(),
    ]
}

fn static_percolation_layers(
    inputs: &crate::direct_runtime::subsurface::DirectPercolationInputs,
) -> impl Iterator<Item = [u64; 9]> + '_ {
    inputs
        .layers
        .iter()
        .map(|layer| native_layer_key(&layer.clone().into()))
}

fn static_subsurface_layers(
    inputs: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
) -> impl Iterator<Item = [u64; 9]> + '_ {
    inputs.layers.iter().map(native_layer_key)
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSnowRuntimeCarry {
    pub runtime_swe_m: f64,
    pub runtime_depth_m: f64,
    pub runtime_density_kg_m3: f64,
    pub runtime_settle_day_count: f64,
    pub coe_boundary_depth_m: f64,
    pub coe_boundary_density_kg_m3: f64,
    pub coe_boundary_settle_day_count: f64,
    pub liquid_water_retained_m: f64,
    pub snow_albedo_state: Option<SnowAlbedoState>,
    pub layers: Vec<DirectSnowLayerState>,
}

impl From<DirectSnowRuntimeCarry> for DirectSnowLaneState {
    fn from(carry: DirectSnowRuntimeCarry) -> Self {
        Self::from_runtime_values_boundary_liquid_albedo_and_layers(
            carry.runtime_swe_m,
            carry.runtime_depth_m,
            carry.runtime_density_kg_m3,
            carry.runtime_settle_day_count,
            carry.coe_boundary_depth_m,
            carry.coe_boundary_density_kg_m3,
            carry.coe_boundary_settle_day_count,
            carry.liquid_water_retained_m,
            carry.snow_albedo_state,
            carry.layers,
        )
    }
}

impl From<&DirectSnowLaneState> for DirectSnowRuntimeCarry {
    fn from(state: &DirectSnowLaneState) -> Self {
        Self {
            runtime_swe_m: state.runtime_swe_m,
            runtime_depth_m: state.runtime_depth_m,
            runtime_density_kg_m3: state.runtime_density_kg_m3,
            runtime_settle_day_count: state.runtime_settle_day_count,
            coe_boundary_depth_m: state.coe_boundary_depth_m,
            coe_boundary_density_kg_m3: state.coe_boundary_density_kg_m3,
            coe_boundary_settle_day_count: state.coe_boundary_settle_day_count,
            liquid_water_retained_m: state.liquid_water_retained_m,
            snow_albedo_state: state.snow_albedo_state,
            layers: state.layers.clone(),
        }
    }
}

impl From<DirectSnowLaneState> for DirectSnowRuntimeCarry {
    fn from(state: DirectSnowLaneState) -> Self {
        Self {
            runtime_swe_m: state.runtime_swe_m,
            runtime_depth_m: state.runtime_depth_m,
            runtime_density_kg_m3: state.runtime_density_kg_m3,
            runtime_settle_day_count: state.runtime_settle_day_count,
            coe_boundary_depth_m: state.coe_boundary_depth_m,
            coe_boundary_density_kg_m3: state.coe_boundary_density_kg_m3,
            coe_boundary_settle_day_count: state.coe_boundary_settle_day_count,
            liquid_water_retained_m: state.liquid_water_retained_m,
            snow_albedo_state: state.snow_albedo_state,
            layers: state.layers,
        }
    }
}

fn direct_snow_runtime_carry_from_winter_state(
    state: &DirectSnowLaneState,
) -> Option<DirectSnowRuntimeCarry> {
    state
        .has_runtime_state()
        .then(|| DirectSnowRuntimeCarry::from(state))
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectFrostRuntimeCarry {
    pub active_frost_coupling: bool,
    pub dfrost_m: f64,
    pub dthaw_m: f64,
    pub nft: f64,
    pub ws_frz_m: f64,
    pub infcap_frz_m_s: f64,
    pub frwatc_soil_water_before_m: f64,
    pub frwatc_soil_water_after_m: f64,
    pub frwatc_frozen_water_before_m: f64,
    pub frwatc_frozen_water_after_m: f64,
    pub frwatc_freeze_debit_m: f64,
    pub frwatc_thaw_credit_m: f64,
    pub frwatc_net_liquid_delta_m: f64,
    pub frdp_m: f64,
    pub thdp_m: f64,
    pub tfrdp_m: f64,
    pub tthawd_m: f64,
    pub fgthwd_flag: f64,
    pub total_fine_layer_count: f64,
    pub conductivity_tilled_w_m_k: f64,
    pub conductivity_untilled_w_m_k: f64,
    pub conductivity_residue_w_m_k: f64,
    pub shadow_total_water_before_m: f64,
    pub shadow_total_water_after_m: f64,
    pub shadow_wb_delta_m: f64,
    pub shadow_frwatc_residual_m: f64,
    pub watpdg_m: f64,
    pub watbtm_m: f64,
    pub layer_shadows: Vec<DirectFrostLayerShadowCarry>,
    pub fine_layers: Vec<DirectFrostFineLayerCarry>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectFrostLayerShadowCarry {
    pub layer_index: usize,
    pub st_m: f64,
    pub soil_water_m: f64,
    pub frozen_depth_m: f64,
    pub frozen_water_m: f64,
    pub soilf_m: f64,
    pub yst_m: f64,
    pub nwfrzz_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectFrostFineLayerCarry {
    pub layer_index: usize,
    pub fine_index: usize,
    pub fgfrst: f64,
    pub slfsd_m: f64,
    pub slsic_m: f64,
    pub slsw_theta: f64,
    pub sltime_s: f64,
}

impl From<DirectFrostLayerShadowCarry> for DirectFrostLayerShadowState {
    fn from(carry: DirectFrostLayerShadowCarry) -> Self {
        Self {
            layer_index: carry.layer_index,
            st_m: carry.st_m,
            soil_water_m: carry.soil_water_m,
            frozen_depth_m: carry.frozen_depth_m,
            frozen_water_m: carry.frozen_water_m,
            soilf_m: carry.soilf_m,
            yst_m: carry.yst_m,
            nwfrzz_m: carry.nwfrzz_m,
        }
    }
}

impl From<DirectFrostLayerShadowState> for DirectFrostLayerShadowCarry {
    fn from(state: DirectFrostLayerShadowState) -> Self {
        Self {
            layer_index: state.layer_index,
            st_m: state.st_m,
            soil_water_m: state.soil_water_m,
            frozen_depth_m: state.frozen_depth_m,
            frozen_water_m: state.frozen_water_m,
            soilf_m: state.soilf_m,
            yst_m: state.yst_m,
            nwfrzz_m: state.nwfrzz_m,
        }
    }
}

impl From<DirectFrostFineLayerCarry> for DirectFrostFineLayerState {
    fn from(carry: DirectFrostFineLayerCarry) -> Self {
        Self {
            layer_index: carry.layer_index,
            fine_index: carry.fine_index,
            fgfrst: carry.fgfrst,
            slfsd_m: carry.slfsd_m,
            slsic_m: carry.slsic_m,
            slsw_theta: carry.slsw_theta,
            sltime_s: carry.sltime_s,
        }
    }
}

impl From<DirectFrostFineLayerState> for DirectFrostFineLayerCarry {
    fn from(state: DirectFrostFineLayerState) -> Self {
        Self {
            layer_index: state.layer_index,
            fine_index: state.fine_index,
            fgfrst: state.fgfrst,
            slfsd_m: state.slfsd_m,
            slsic_m: state.slsic_m,
            slsw_theta: state.slsw_theta,
            sltime_s: state.sltime_s,
        }
    }
}

impl From<DirectFrostRuntimeCarry> for DirectFrostLaneState {
    fn from(carry: DirectFrostRuntimeCarry) -> Self {
        Self {
            active_frost_coupling: carry.active_frost_coupling,
            dfrost_m: carry.dfrost_m,
            dthaw_m: carry.dthaw_m,
            nft: carry.nft,
            ws_frz_m: carry.ws_frz_m,
            infcap_frz_m_s: carry.infcap_frz_m_s,
            frwatc_soil_water_before_m: carry.frwatc_soil_water_before_m,
            frwatc_soil_water_after_m: carry.frwatc_soil_water_after_m,
            frwatc_frozen_water_before_m: carry.frwatc_frozen_water_before_m,
            frwatc_frozen_water_after_m: carry.frwatc_frozen_water_after_m,
            frwatc_freeze_debit_m: carry.frwatc_freeze_debit_m,
            frwatc_thaw_credit_m: carry.frwatc_thaw_credit_m,
            frwatc_net_liquid_delta_m: carry.frwatc_net_liquid_delta_m,
            frdp_m: carry.frdp_m,
            thdp_m: carry.thdp_m,
            tfrdp_m: carry.tfrdp_m,
            tthawd_m: carry.tthawd_m,
            fgthwd_flag: carry.fgthwd_flag,
            total_fine_layer_count: carry.total_fine_layer_count,
            conductivity_tilled_w_m_k: carry.conductivity_tilled_w_m_k,
            conductivity_untilled_w_m_k: carry.conductivity_untilled_w_m_k,
            conductivity_residue_w_m_k: carry.conductivity_residue_w_m_k,
            shadow_total_water_before_m: carry.shadow_total_water_before_m,
            shadow_total_water_after_m: carry.shadow_total_water_after_m,
            shadow_wb_delta_m: carry.shadow_wb_delta_m,
            shadow_frwatc_residual_m: carry.shadow_frwatc_residual_m,
            watpdg_m: carry.watpdg_m,
            watbtm_m: carry.watbtm_m,
            layer_shadows: carry.layer_shadows.into_iter().map(Into::into).collect(),
            fine_layers: carry.fine_layers.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<DirectFrostLaneState> for DirectFrostRuntimeCarry {
    fn from(state: DirectFrostLaneState) -> Self {
        Self {
            active_frost_coupling: state.active_frost_coupling,
            dfrost_m: state.dfrost_m,
            dthaw_m: state.dthaw_m,
            nft: state.nft,
            ws_frz_m: state.ws_frz_m,
            infcap_frz_m_s: state.infcap_frz_m_s,
            frwatc_soil_water_before_m: state.frwatc_soil_water_before_m,
            frwatc_soil_water_after_m: state.frwatc_soil_water_after_m,
            frwatc_frozen_water_before_m: state.frwatc_frozen_water_before_m,
            frwatc_frozen_water_after_m: state.frwatc_frozen_water_after_m,
            frwatc_freeze_debit_m: state.frwatc_freeze_debit_m,
            frwatc_thaw_credit_m: state.frwatc_thaw_credit_m,
            frwatc_net_liquid_delta_m: state.frwatc_net_liquid_delta_m,
            frdp_m: state.frdp_m,
            thdp_m: state.thdp_m,
            tfrdp_m: state.tfrdp_m,
            tthawd_m: state.tthawd_m,
            fgthwd_flag: state.fgthwd_flag,
            total_fine_layer_count: state.total_fine_layer_count,
            conductivity_tilled_w_m_k: state.conductivity_tilled_w_m_k,
            conductivity_untilled_w_m_k: state.conductivity_untilled_w_m_k,
            conductivity_residue_w_m_k: state.conductivity_residue_w_m_k,
            shadow_total_water_before_m: state.shadow_total_water_before_m,
            shadow_total_water_after_m: state.shadow_total_water_after_m,
            shadow_wb_delta_m: state.shadow_wb_delta_m,
            shadow_frwatc_residual_m: state.shadow_frwatc_residual_m,
            watpdg_m: state.watpdg_m,
            watbtm_m: state.watbtm_m,
            layer_shadows: state.layer_shadows.into_iter().map(Into::into).collect(),
            fine_layers: state.fine_layers.into_iter().map(Into::into).collect(),
        }
    }
}

fn direct_frost_runtime_carry_from_winter_state(
    state: &DirectFrostLaneState,
) -> Option<DirectFrostRuntimeCarry> {
    state.has_runtime_state().then(|| state.clone().into())
}

impl DirectLaneConstructorInputs {
    pub fn from_topology_with_dynamic_day_inputs(
        lane_index: usize,
        lane_count: usize,
    ) -> Result<Self, DirectRuntimeError> {
        Self::from_topology(lane_index, lane_count, 0)
    }

    pub fn from_topology(
        lane_index: usize,
        lane_count: usize,
        day_count: usize,
    ) -> Result<Self, DirectRuntimeError> {
        let skeleton = DirectLaneFrame::skeleton(lane_index, lane_count)?;
        Ok(Self {
            lane_id: skeleton.lane_id,
            upstream_lane_id: skeleton.upstream_lane_id,
            downstream_lane_id: skeleton.downstream_lane_id,
            upstream_area_ratio: 1.0,
            area_m2: 1.0,
            runoff_publication_q_scale: 1.0,
            runoff_publication_qofe_scale: 1.0,
            runoff_publication_efflen_m: 1.0,
            runoff_publication_cumulative_length_m: 1.0,
            runoff_publication_ofe_length_m: 1.0,
            water: DirectWaterState::zero(),
            transfer: DirectTransferBuffers::zero(),
            publication: DirectPublicationFrame::empty(),
            subsurface_layers: Vec::new(),
            evapotranspiration_stage_state: None,
            plant_growth_state: Box::new(DirectGrowthStateSurface::zero()),
            plant_water_stress: 1.0,
            winter_column: Box::new(DirectWinterColumnState::zero()),
            snow_runtime_carry: None,
            frost_runtime_carry: None,
            day_inputs: vec![DirectDayConstructorInputs::zero(); day_count],
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectDayConstructorInputs {
    pub forcing: DirectDayForcing,
    pub normalization_inputs: DirectNormalizationInputs,
    pub interception_m: f64,
    pub storage_bounds_inputs: DirectStorageBoundsInputs,
    /// Constructor payload shares its single allocation with the committed
    /// frame, keeping the copied day-constructor envelope bounded.
    pub decomposition_inputs: Box<DirectDecompositionInputs>,
    pub residue_partition_inputs: DirectResiduePartitionInputs,
    pub annual_growth_inputs: DirectGrowthInputs,
    pub perennial_growth_inputs: DirectGrowthInputs,
    pub storage_input_inputs: DirectStorageInputInputs,
    pub liquid_input_inputs: DirectLiquidInputInputs,
    pub runon_carry_inputs: DirectRunonCarryInputs,
    pub infiltration_depression_inputs: DirectInfiltrationDepressionInputs,
    pub saturation_addback_inputs: DirectSaturationAddbackInputs,
    pub runoff_partition_inputs: DirectRunoffPartitionInputs,
    pub percolation_inputs: DirectPercolationInputs,
    pub subsurface_compute_inputs: DirectSubsurfaceComputeInputs,
    pub deep_seepage_inputs: DirectDeepSeepageInputs,
    pub subsurface_loss_inputs: DirectSubsurfaceLossInputs,
    pub evapotranspiration_compute_inputs: DirectEvapotranspirationComputeInputs,
    pub evapotranspiration_inputs: DirectEvapotranspirationInputs,
    pub snow_coupling_inputs: DirectSnowCouplingInputs,
    pub storage_reconciliation_inputs: DirectStorageReconciliationInputs,
    pub hydrology_projection_inputs: DirectHydrologyProjectionInputs,
    pub erosion_inputs: DirectErosionInputs,
    pub frost_storage_liquid_delta_m: Option<f64>,
    pub winter_frost_compute_inputs: Option<crate::hydrology::DirectWinterFrostComputeInputs>,
    pub winter_frost_outcome: Option<Box<crate::hydrology::DirectWinterFrostPartitionOutcome>>,
    pub frost_layer_carry_projection: Option<Vec<DirectFrostLayerCarryProjection>>,
    pub snow_runtime_carry: Option<Box<DirectSnowRuntimeCarry>>,
    pub frost_runtime_carry: Option<DirectFrostRuntimeCarry>,
}

impl DirectDayConstructorInputs {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            forcing: DirectDayForcing::zero(),
            normalization_inputs: DirectNormalizationInputs::zero(),
            interception_m: 0.0,
            storage_bounds_inputs: DirectStorageBoundsInputs::zero(),
            decomposition_inputs: Box::new(DirectDecompositionInputs::zero()),
            residue_partition_inputs: DirectResiduePartitionInputs::zero(),
            annual_growth_inputs: DirectGrowthInputs::zero(),
            perennial_growth_inputs: DirectGrowthInputs::zero(),
            storage_input_inputs: DirectStorageInputInputs::zero(),
            liquid_input_inputs: DirectLiquidInputInputs::zero(),
            runon_carry_inputs: DirectRunonCarryInputs::zero(),
            infiltration_depression_inputs: DirectInfiltrationDepressionInputs::zero(),
            saturation_addback_inputs: DirectSaturationAddbackInputs::zero(),
            runoff_partition_inputs: DirectRunoffPartitionInputs::zero(),
            percolation_inputs: DirectPercolationInputs::neutral(),
            subsurface_compute_inputs: DirectSubsurfaceComputeInputs::neutral(),
            deep_seepage_inputs: DirectDeepSeepageInputs::zero(),
            subsurface_loss_inputs: DirectSubsurfaceLossInputs::zero(),
            evapotranspiration_compute_inputs: DirectEvapotranspirationComputeInputs::zero(),
            evapotranspiration_inputs: DirectEvapotranspirationInputs::zero(),
            snow_coupling_inputs: DirectSnowCouplingInputs::zero(),
            storage_reconciliation_inputs: DirectStorageReconciliationInputs::zero(),
            hydrology_projection_inputs: DirectHydrologyProjectionInputs::zero(),
            erosion_inputs: DirectErosionInputs::zero(),
            frost_storage_liquid_delta_m: None,
            winter_frost_compute_inputs: None,
            winter_frost_outcome: None,
            frost_layer_carry_projection: None,
            snow_runtime_carry: None,
            frost_runtime_carry: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectRunFrame {
    no_irs_scope: Option<Box<no_irs_cap::BoundNoIrsScope>>,
    /// Closed constructor provenance for the fixed two-lane V4 route.  This
    /// is not caller-controlled topology: only the dedicated constructor can
    /// mint it, and the executor uses it to keep V4 lane entry points closed.
    v4_connected: bool,
    native_initial_biology: Option<std::sync::Arc<[Option<DirectNativeInitialBiologyReceipt>]>>,
    native_biology_custody: Vec<Option<(DirectGrowthStateSurface, f64)>>,
    v3_qualified_weather:
        Option<std::sync::Arc<[crate::runtime_inputs::DirectNativeAnnualGrowthWeather]>>,
    /// Per-lane immutable weather custody for the closed V4 pair.  Biology
    /// weather is common by admission, while each independently-bound column
    /// retains its own hydraulic soil-depth operand.
    v4_qualified_weather: Option<
        std::sync::Arc<[std::sync::Arc<[crate::runtime_inputs::DirectNativeAnnualGrowthWeather]>]>,
    >,
    pub identity: DirectRunIdentity,
    pub lanes: Vec<DirectLaneFrame>,
    pub phase_plan: DirectPhasePlan,
    pub publication: DirectPublicationFrame,
    pub lane_transfer_ledger: Vec<DirectLaneTransferLedger>,
    pub lane_transfer_downstream_operands: DirectRunTransferDownstreamOperands,
    pub lane_transfer_shadow_projection: Option<DirectRunTransferShadowProjection>,
    pub groundwater: DirectGroundwaterRunState,
    /// D15A (rev 27): the opt-in ACTIVE routing configuration. `Some` IS the
    /// activation selector inside the orchestrator (the runner sets it from
    /// `OPENWEPP_LANED_ACTIVE=1` after its fail-closed preflight); `None`
    /// keeps the default execution path untouched (`INV-OFEROUTE-010`).
    pub laned_active: Option<Box<laned_active::DirectLanedActiveConfig>>,
    /// D15A (rev 27): run-level active evidence accumulated by the executor;
    /// the runner surfaces it as the manifest `laned_active` block.
    pub laned_active_summary: Option<Box<laned_active::DirectLanedActiveRunSummary>>,
}

#[derive(Clone, Copy)]
struct V3CalendarDate {
    year: u32,
    day_of_year: u16,
}

fn v3_calendar_date(value: &str) -> Option<V3CalendarDate> {
    let mut fields = value.split('-');
    let year = fields.next()?.parse::<u32>().ok()?;
    let month = fields.next()?.parse::<u8>().ok()?;
    let day = fields.next()?.parse::<u8>().ok()?;
    if fields.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day == 0 || day > month_days {
        return None;
    }
    let days_before_month = [0_u16, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    Some(V3CalendarDate {
        year,
        day_of_year: days_before_month[usize::from(month - 1)]
            + u16::from(day)
            + u16::from(leap && month > 2),
    })
}

fn v3_calendar_successor(previous: V3CalendarDate, current: V3CalendarDate) -> bool {
    if current.year == previous.year {
        return Some(current.day_of_year) == previous.day_of_year.checked_add(1);
    }
    let previous_year_days =
        if previous.year % 4 == 0 && (previous.year % 100 != 0 || previous.year % 400 == 0) {
            366
        } else {
            365
        };
    Some(current.year) == previous.year.checked_add(1)
        && previous.day_of_year == previous_year_days
        && current.day_of_year == 1
}

fn validate_closed_v4_constructor_inputs(
    inputs: &DirectRunConstructorInputs,
    columns: &[Option<Box<DirectNativeGroundInitialColumn>>],
    biology: &[Option<DirectNativeInitialBiologyReceipt>],
) -> Result<(), DirectRuntimeError> {
    let valid = inputs.identity.lane_count == 2
        && inputs.lanes.len() == 2
        && columns.len() == 2
        && biology.len() == 2
        && inputs.lanes.iter().all(|lane| lane.area_m2.is_finite() && lane.area_m2 > 0.0)
        && columns.iter().all(Option::is_some)
        && columns[0].as_ref().is_some_and(|left| columns[1].as_ref().is_some_and(|right|
            left.provider_id != right.provider_id
                && left.tile_id != right.tile_id
                && left.area_id != right.area_id))
        && biology.iter().all(|receipt| receipt.as_ref().is_some_and(|receipt| receipt.management_sha256.is_some()));
    if !valid {
        return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.constructor" });
    }
    Ok(())
}

impl DirectRunFrame {
    pub(crate) const fn is_closed_v4_connected(&self) -> bool {
        self.v4_connected
    }

    /// Installs the complete V3 weather batch before any biological or hourly
    /// mutation.  Individual public weather values are never accepted later
    /// unless they bitwise equal this retained batch entry.
    #[allow(
        clippy::too_many_lines,
        reason = "Validate the complete dated source batch before a single immutable installation."
    )]
    pub fn install_v3_qualified_weather_batch(
        &mut self,
        weather: Vec<crate::runtime_inputs::DirectNativeAnnualGrowthWeather>,
    ) -> Result<(), DirectRuntimeError> {
        if self.v3_qualified_weather.is_some() || weather.len() != self.identity.day_count {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_batch",
            });
        }
        let receipt = self.native_initial_biology_receipt(0).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_batch",
            },
        )?;
        let first_calendar = v3_calendar_date(&weather[0].calendar_date).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_batch",
            },
        )?;
        let mut runwide_source: Option<(&str, &str, &str)> = None;
        let mut previous_calendar = None;
        for (index, day) in weather.iter().enumerate() {
            if day.day_index != index
                || day.calendar_date.is_empty()
                || !day.temperature_max_c.is_finite()
                || !day.temperature_min_c.is_finite()
                || !day.radiation_mj_m2.is_finite()
                || day.radiation_mj_m2 < 0.0
                || day
                    .monthly_temperature_max_c
                    .iter()
                    .any(|value| !value.is_finite())
                || day
                    .monthly_temperature_min_c
                    .iter()
                    .any(|value| !value.is_finite())
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                });
            }
            let source =
                day.pmet_source
                    .as_ref()
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v3.pmet_batch",
                    })?;
            let calendar = v3_calendar_date(&day.calendar_date).ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                },
            )?;
            if previous_calendar.is_some_and(|previous| !v3_calendar_successor(previous, calendar))
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                });
            }
            previous_calendar = Some(calendar);
            let source_year = calendar.year.checked_sub(first_calendar.year).ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                },
            )?;
            if day.runtime_day_of_year != calendar.day_of_year
                || day.source_year
                    != usize::try_from(source_year).map_err(|_| {
                        DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v3.weather_batch",
                        }
                    })?
                || source.management_crop_name
                    != receipt.v3_management_crop_name(day.source_year, day.runtime_day_of_year)?
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                });
            }
            if let Some((sidecar_sha256, sidecar_crop_key, management_crop_name)) = runwide_source {
                if source.sidecar_sha256 != sidecar_sha256
                    || source.sidecar_crop_key != sidecar_crop_key
                    || source.management_crop_name != management_crop_name
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v3.pmet_batch",
                    });
                }
            } else {
                runwide_source = Some((
                    &source.sidecar_sha256,
                    &source.sidecar_crop_key,
                    &source.management_crop_name,
                ));
            }
            if format!(
                "{:x}",
                <sha2::Sha256 as sha2::Digest>::digest(source.sidecar_utf8.as_bytes())
            ) != source.sidecar_sha256
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_batch",
                });
            }
            let mut parsed = openwepp_input_contract::parsers::pmetpara::parse_pmetpara_from_str(
                &source.sidecar_utf8,
                openwepp_input_contract::parsers::pmetpara::PmetparaParseOptions {
                    mode: openwepp_input_contract::parsers::pmetpara::ParseMode::Strict,
                    require_sidecar: false,
                },
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.pmet_batch",
            })?;
            let record = parsed
                .lookup_record(
                    &source.sidecar_crop_key,
                    openwepp_input_contract::parsers::pmetpara::ParseMode::Strict,
                )
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_batch",
                })?;
            if record.kcb.to_bits() != source.kcb.to_bits()
                || record.rawp.to_bits() != source.rawp.to_bits()
                || u32::try_from(record.line_index).ok() != Some(source.line_index)
                || record.description != source.source_label
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_batch",
                });
            }
            if !source.kcb.is_finite()
                || source.kcb < 0.0
                || !source.rawp.is_finite()
                || !(0.0..=1.0).contains(&source.rawp)
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_batch",
                });
            }
        }
        self.v3_qualified_weather = Some(std::sync::Arc::from(weather));
        Ok(())
    }

    fn install_v4_qualified_weather_batches(
        &mut self,
        batches: Vec<Vec<crate::runtime_inputs::DirectNativeAnnualGrowthWeather>>,
    ) -> Result<(), DirectRuntimeError> {
        if !self.v4_connected
            || self.lanes.len() != 2
            || self.v4_qualified_weather.is_some()
            || batches.len() != 2
            || batches.iter().any(|batch| batch.len() != self.identity.day_count)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.weather_batch",
            });
        }
        // V4 has independent hydraulic columns, but it does not have a
        // second, weaker weather admission path.  Reuse the complete V3
        // semantic validator against each lane's own management receipt
        // before installing either batch.  A malformed future day therefore
        // cannot leave a partially capable two-lane frame.
        for (lane_index, batch) in batches.iter().enumerate() {
            let receipt = self.native_initial_biology_receipt(lane_index).cloned().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v4.weather_batch",
                },
            )?;
            let mut validation = self.clone();
            validation.native_initial_biology = Some(std::sync::Arc::from(vec![Some(receipt)]));
            validation.v3_qualified_weather = None;
            validation
                .install_v3_qualified_weather_batch(batch.clone())
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v4.weather_batch",
                })?;
        }
        // Biology weather and PMET are common source support.  Soil depth is
        // intentionally excluded: it remains an independently qualified
        // property of each OFE's hydraulic column.
        if batches[0].iter().zip(&batches[1]).any(|(left, right)| {
            let mut left_without_soil = left.clone();
            left_without_soil.soil_depth_m = right.soil_depth_m;
            left_without_soil != *right
        }) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.common_weather",
            });
        }
        self.v4_qualified_weather = Some(std::sync::Arc::from(
            batches
                .into_iter()
                .map(std::sync::Arc::from)
                .collect::<Vec<_>>(),
        ));
        Ok(())
    }
    pub fn from_typed_inputs_with_supplied_native(
        inputs: DirectRunConstructorInputs,
        native_columns: Vec<Option<Box<DirectNativeGroundInitialColumn>>>,
        proof: &crate::supplied_native_contract::QualifiedPlantFreeDay,
    ) -> Result<Self, DirectRuntimeError> {
        if proof.declaration().day_ordinal != 0 || proof.declaration().support_start_epoch_s != 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v1.binding_anchor",
            });
        }
        let mut frame = Self::from_typed_inputs_with_native(inputs, native_columns)?;
        frame.seal_supplied_native_binding(proof)?;
        Ok(frame)
    }
    /// Seals the ordinary supplied-native binding once; RME owners retain no anchor.
    fn seal_supplied_native_binding(
        &mut self,
        proof: &crate::supplied_native_contract::QualifiedPlantFreeDay,
    ) -> Result<(), DirectRuntimeError> {
        let lane = self
            .lanes
            .first_mut()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v1.owner",
            })?;
        let owner =
            lane.native_ground_owner
                .as_mut()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.owner",
                })?;
        if owner.supplied_binding.is_some()
            || owner.consumer.last_identity().is_some()
            || owner.consumer.last_end_time_s().is_some()
            || proof.declaration().binding.run_id != self.identity.run_id
            || proof.declaration().binding.source_id != owner.binding.source_id
            || proof.declaration().binding.provider_id != owner.binding.provider_id
            || proof.declaration().binding.tile_id != owner.binding.tile_id
            || proof.declaration().binding.area_id != owner.binding.area_id
            || proof.declaration().binding.area_m2.to_bits() != lane.area_m2.to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v1.binding_anchor",
            });
        }
        owner.supplied_binding = Some(proof.declaration().binding.clone());
        owner.supplied_litter_sources = Some([
            proof.declaration().litter.material_source_id.clone(),
            proof.declaration().litter.geometry_source_id.clone(),
            proof.declaration().litter.dry_capacity_source_id.clone(),
        ]);
        owner.supplied_receipt_ids.clear();
        Ok(())
    }
    /// Builds a run frame with at most one native column per lane.  The
    /// positional vector is indexed by the already-validated lane ordering,
    /// so duplicate lane bindings are unrepresentable at this boundary.
    pub fn from_typed_inputs_with_native(
        inputs: DirectRunConstructorInputs,
        native_columns: Vec<Option<Box<DirectNativeGroundInitialColumn>>>,
    ) -> Result<Self, DirectRuntimeError> {
        if native_columns.len() != inputs.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: inputs.identity.lane_count,
                actual_lane_count: native_columns.len(),
            });
        }
        let mut frame = Self::from_constructor_inputs(inputs)?;
        for (lane, column) in frame.lanes.iter_mut().zip(native_columns) {
            if let Some(column) = column {
                lane.attach_native_ground_column(*column)?;
            }
        }
        Ok(frame)
    }

    /// Constructs a native frame whose initial biological state is bound to a
    /// parsed management receipt.  Unlike the plant-free supplied constructor,
    /// this does not mint a zero-state declaration or supplied anchor.
    pub fn from_typed_inputs_with_native_initial_biology(
        inputs: DirectRunConstructorInputs,
        native_columns: Vec<Option<Box<DirectNativeGroundInitialColumn>>>,
        native_initial_biology: Vec<Option<DirectNativeInitialBiologyReceipt>>,
    ) -> Result<Self, DirectRuntimeError> {
        if native_columns.len() != inputs.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: inputs.identity.lane_count,
                actual_lane_count: native_columns.len(),
            });
        }
        let mut frame = Self::from_constructor_inputs_with_native_initial_biology(
            inputs,
            native_initial_biology,
        )?;
        for (lane, column) in frame.lanes.iter_mut().zip(native_columns) {
            if let Some(column) = column {
                lane.attach_native_ground_column(*column)?;
            }
        }
        if let Some(receipt) = frame.native_initial_biology_receipt(0) {
            if receipt.v3_management_sha256().is_some() {
                let seed = receipt.native_cropland_residue_seed()?;
                frame.install_native_cropland_residue_seed(&seed)?;
            }
        }
        Ok(frame)
    }

    pub fn from_typed_inputs_with_native_initial_biology_v4(
        inputs: DirectRunConstructorInputs,
        native_columns: Vec<Option<Box<DirectNativeGroundInitialColumn>>>,
        native_initial_biology: Vec<Option<DirectNativeInitialBiologyReceipt>>,
        weather: Vec<Vec<crate::runtime_inputs::DirectNativeAnnualGrowthWeather>>,
    ) -> Result<Self, DirectRuntimeError> {
        validate_closed_v4_constructor_inputs(&inputs, &native_columns, &native_initial_biology)?;
        if native_columns.len() != inputs.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch { identity_lane_count: inputs.identity.lane_count, actual_lane_count: native_columns.len() });
        }
        let mut frame = Self::from_constructor_inputs_with_native_initial_biology_v4(inputs, native_initial_biology)?;
        for (lane, column) in frame.lanes.iter_mut().zip(native_columns) {
            if let Some(column) = column { lane.attach_native_ground_column(*column)?; }
        }
        frame.install_v4_qualified_weather_batches(weather)?;
        Ok(frame)
    }

    /// Installs parser-owned cropland residue custody exactly once.  The
    /// initial native litter dry mass must equal the weighted physical source
    /// ground mass; roots are an external below-ground ledger, never thermal
    /// litter inventory.
    #[allow(
        clippy::too_many_lines,
        reason = "Authenticate source genesis and all native projections before the one private custody install."
    )]
    pub fn install_native_cropland_residue_seed(
        &mut self,
        seed: &crate::runtime_inputs::DirectNativeCroplandResidueSeed,
    ) -> Result<(), DirectRuntimeError> {
        self.install_native_cropland_residue_seed_at_lane(seed, 0)
    }

    pub fn install_native_cropland_residue_seed_at_lane(
        &mut self,
        seed: &crate::runtime_inputs::DirectNativeCroplandResidueSeed,
        lane_index: usize,
    ) -> Result<(), DirectRuntimeError> {
        let authenticated_seed = self
            .native_initial_biology_receipt(lane_index)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed.management_receipt",
            })?
            .native_cropland_residue_seed()?;
        if !seed.same_bits(&authenticated_seed) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed.authenticated_genesis",
            });
        }
        let biology_receipt = self.native_initial_biology_receipt(lane_index).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed.management_receipt",
            },
        )?;
        let management_sha256 = biology_receipt
            .v3_management_sha256()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed.management_sha256",
            })?
            .to_owned();
        let management_ofe_index = biology_receipt.management_ofe_index();
        let lane_count = self.lanes.len();
        let lane = self
            .lanes
            .get_mut(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count,
            })?;
        let owner =
            lane.native_ground_owner
                .as_mut()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "native cropland residue owner",
                })?;
        if owner.native_cropland_residue_custody.is_some() || !valid_native_cropland_residue_seed(seed) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed",
            });
        }
        let parameters = owner.consumer.soil_parameters();
        let dry_density_kg_m3 = parameters.litter_dry_density_kg_m3;
        let genesis_projection = project_native_cropland_material_genesis(
            seed,
            management_sha256,
            management_ofe_index,
            dry_density_kg_m3,
        )?;
        let physical_flat = genesis_projection.physical_flat_mass_kg_m2;
        let projected_depth = physical_flat / parameters.litter_dry_density_kg_m3;
        let projected_dry_mass = projected_depth * parameters.litter_dry_density_kg_m3;
        if !projected_depth.is_finite()
            || projected_depth <= 0.0
            || projected_dry_mass.to_bits() != owner.consumer.litter_dry_mass_kg_m2().to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_cropland_residue_seed.sealed_projection",
            });
        }
        owner
            .consumer
            .bootstrap_dry_residue_binding(&owner.binding.provider_id, &owner.binding.area_id)
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let initial_pools = genesis_projection.initial_pools;
        let material = crate::direct_runtime::NativeMaterialCustody::new(initial_pools)?;
        owner.native_cropland_residue_custody = Some(DirectNativeCroplandResidueCustody {
            material,
            residue_id: seed.residue_id,
            oratea: seed.oratea,
            orater: seed.orater,
            fact: seed.fact,
            raw_dead_root_kg_m2: seed.root_mass_kg_m2,
            raw_buried_kg_m2: seed.buried_mass_kg_m2,
            dry_density_kg_m3,
            interrill_weight: seed.interrill_weight,
            root_export_kg_m2: 0.0,
            buried_export_kg_m2: 0.0,
            hydraulic_references: lane.subsurface_layers.clone(),
            genesis: genesis_projection.genesis,
            history: Vec::new(),
        });
        Ok(())
    }
    pub fn skeleton(identity: DirectRunIdentity) -> Result<Self, DirectRuntimeError> {
        DIRECT_AUDIT.record_run_frame_construction();
        let lanes = (0..identity.lane_count)
            .map(|lane_index| DirectLaneFrame::skeleton(lane_index, identity.lane_count))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            v4_connected: false,
            native_initial_biology: None,
            native_biology_custody: vec![None; identity.lane_count],
            v3_qualified_weather: None,
            v4_qualified_weather: None,
            identity,
            lanes,
            phase_plan: DirectPhasePlan::default(),
            publication: DirectPublicationFrame::empty(),
            lane_transfer_ledger: vec![DirectLaneTransferLedger::zero(); identity.lane_count],
            lane_transfer_downstream_operands: DirectRunTransferDownstreamOperands::zero(),
            lane_transfer_shadow_projection: None,
            groundwater: DirectGroundwaterRunState::disabled(),
            laned_active: None,
            laned_active_summary: None,
            no_irs_scope: None,
        })
    }

    pub fn from_constructor_inputs(
        inputs: DirectRunConstructorInputs,
    ) -> Result<Self, DirectRuntimeError> {
        let receipt_count = inputs.lanes.len();
        Self::from_constructor_inputs_with_native_initial_biology(inputs, vec![None; receipt_count])
    }

    pub fn from_constructor_inputs_with_native_initial_biology(
        inputs: DirectRunConstructorInputs,
        native_initial_biology: Vec<Option<DirectNativeInitialBiologyReceipt>>,
    ) -> Result<Self, DirectRuntimeError> {
        Self::from_constructor_inputs_with_native_initial_biology_mode(inputs, native_initial_biology, false)
    }

    fn from_constructor_inputs_with_native_initial_biology_v4(
        inputs: DirectRunConstructorInputs,
        native_initial_biology: Vec<Option<DirectNativeInitialBiologyReceipt>>,
    ) -> Result<Self, DirectRuntimeError> {
        Self::from_constructor_inputs_with_native_initial_biology_mode(inputs, native_initial_biology, true)
    }

    fn from_constructor_inputs_with_native_initial_biology_mode(
        inputs: DirectRunConstructorInputs,
        native_initial_biology: Vec<Option<DirectNativeInitialBiologyReceipt>>,
        v4_connected: bool,
    ) -> Result<Self, DirectRuntimeError> {
        validate_direct_run_constructor_inputs(&inputs)?;
        if native_initial_biology.len() != inputs.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: inputs.identity.lane_count,
                actual_lane_count: native_initial_biology.len(),
            });
        }
        let lanes = inputs
            .lanes
            .into_iter()
            .map(DirectLaneFrame::from_constructor_inputs)
            .collect::<Vec<_>>();
        let native_initial_biology: Option<
            std::sync::Arc<[Option<DirectNativeInitialBiologyReceipt>]>,
        > = if native_initial_biology.iter().any(Option::is_some) {
            Some(std::sync::Arc::from(
                native_initial_biology
                    .into_iter()
                    .enumerate()
                    .map(|(lane_index, receipt)| {
                        receipt
                            .map(|receipt| {
                                if v4_connected { receipt.bind_v4_connected(
                                    inputs.identity.run_id,
                                    lane_index,
                                    &lanes[lane_index].plant_growth_state,
                                    lanes[lane_index].plant_water_stress,
                                ) } else { receipt.bind(
                                    inputs.identity.run_id,
                                    lane_index,
                                    &lanes[lane_index].plant_growth_state,
                                    lanes[lane_index].plant_water_stress,
                                ) }
                            })
                            .transpose()
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ))
        } else {
            None
        };
        DIRECT_AUDIT.record_run_frame_construction();

        let native_biology_custody = native_initial_biology.as_ref().map_or_else(
            || vec![None; inputs.identity.lane_count],
            |receipts| {
                receipts
                    .iter()
                    .map(|receipt| {
                        receipt
                            .as_ref()
                            .map(|receipt| (*receipt.state(), receipt.water_stress()))
                    })
                    .collect()
            },
        );
        Ok(Self {
            v4_connected,
            native_initial_biology,
            native_biology_custody,
            v3_qualified_weather: None,
            v4_qualified_weather: None,
            identity: inputs.identity,
            lanes,
            phase_plan: inputs.phase_plan,
            publication: DirectPublicationFrame::empty(),
            lane_transfer_ledger: vec![
                DirectLaneTransferLedger::zero();
                inputs.identity.lane_count
            ],
            lane_transfer_downstream_operands: DirectRunTransferDownstreamOperands::zero(),
            lane_transfer_shadow_projection: None,
            groundwater: DirectGroundwaterRunState::disabled(),
            laned_active: None,
            laned_active_summary: None,
            no_irs_scope: None,
        })
    }

    #[must_use = "initial biology custody is optional and must be inspected"]
    pub fn native_initial_biology_receipt(
        &self,
        lane_index: usize,
    ) -> Option<&DirectNativeInitialBiologyReceipt> {
        self.native_initial_biology
            .as_deref()
            .and_then(|receipts| receipts.get(lane_index))
            .and_then(Option::as_ref)
    }

    pub(crate) fn native_biology_custody(
        &self,
        lane_index: usize,
    ) -> Option<(DirectGrowthStateSurface, f64)> {
        self.native_biology_custody
            .get(lane_index)
            .copied()
            .flatten()
    }

    pub fn configure_groundwater(
        &mut self,
        authority: DirectGroundwaterAuthority,
    ) -> Result<(), DirectRuntimeError> {
        let total_area_m2 = self.total_area_m2()?;
        self.groundwater = DirectGroundwaterRunState::from_authority(authority, total_area_m2)?;
        Ok(())
    }

    pub fn run_groundwater_day_from_lane_frames(
        &mut self,
        day_index: usize,
        day_frames: &mut [DirectDayFrame],
    ) -> Result<DirectGroundwaterDayOutput, DirectRuntimeError> {
        if day_frames.len() != self.lanes.len() {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: self.lanes.len(),
                actual_lane_count: day_frames.len(),
            });
        }
        let mut recharge_m3 = 0.0;
        let mut total_area_m2 = 0.0;
        for (lane_index, (lane, day_frame)) in self.lanes.iter().zip(day_frames.iter()).enumerate()
        {
            if day_frame.day_index != day_index {
                return Err(DirectRuntimeError::DayIndexOutOfRange {
                    day_index: day_frame.day_index,
                    day_count: self.identity.day_count,
                });
            }
            if day_frame.lane_index != lane_index {
                return Err(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: day_frame.lane_index,
                    lane_count: self.lanes.len(),
                });
            }
            validate_nonnegative_direct_m(
                "groundwater.deep_percolation_m",
                day_frame.hydrology_projection.deep_percolation_m,
            )?;
            validate_finite("groundwater.lane_area_m2", lane.area_m2)?;
            if lane.area_m2 <= 0.0 {
                return Err(DirectRuntimeError::InvalidPublicationArea {
                    lane_id: lane.lane_id,
                    area_m2: lane.area_m2,
                });
            }
            recharge_m3 += day_frame.hydrology_projection.deep_percolation_m * lane.area_m2;
            total_area_m2 += lane.area_m2;
        }
        validate_nonnegative_direct_m("groundwater.total_recharge_m3", recharge_m3)?;
        let output = self.groundwater.run_day(recharge_m3, total_area_m2)?;
        for day_frame in day_frames {
            day_frame.groundwater_output = output;
        }
        Ok(output)
    }

    fn total_area_m2(&self) -> Result<f64, DirectRuntimeError> {
        let mut total_area_m2 = 0.0;
        for lane in &self.lanes {
            validate_finite("groundwater.lane_area_m2", lane.area_m2)?;
            if lane.area_m2 <= 0.0 {
                return Err(DirectRuntimeError::InvalidPublicationArea {
                    lane_id: lane.lane_id,
                    area_m2: lane.area_m2,
                });
            }
            total_area_m2 += lane.area_m2;
        }
        validate_finite("groundwater.total_area_m2", total_area_m2)?;
        if total_area_m2 <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "groundwater.total_area_m2",
            });
        }
        Ok(total_area_m2)
    }

    fn seed_day_frame(
        &self,
        lane_index: usize,
        day_index: usize,
    ) -> Result<DirectDayFrame, DirectRuntimeError> {
        if self.lanes.len() != self.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: self.identity.lane_count,
                actual_lane_count: self.lanes.len(),
            });
        }
        let lane = self
            .lanes
            .get(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: self.lanes.len(),
            })?;
        let mut day_frame = DirectDayFrame::seed(self.identity, lane_index, day_index)?;
        day_frame.no_irs_context = no_irs_cap::day_context(self, lane, day_index);
        day_frame.upstream_area_ratio = lane.upstream_area_ratio;
        day_frame.water = lane.water.clone();
        day_frame.transfer = lane.transfer.clone();
        day_frame.publication = lane.publication.clone();
        day_frame.prior_erosion_downstream_operands = lane.erosion_downstream_operands.clone();
        if lane.upstream_lane_id != 0 {
            let upstream_index = (lane.upstream_lane_id - 1) as usize;
            let upstream_lane =
                self.lanes
                    .get(upstream_index)
                    .ok_or(DirectRuntimeError::InvalidLaneTopology {
                        lane_index,
                        lane_id: lane.lane_id,
                        upstream_lane_id: lane.upstream_lane_id,
                        downstream_lane_id: lane.downstream_lane_id,
                    })?;
            day_frame.upstream_erosion_downstream_operands =
                upstream_lane.erosion_downstream_operands.clone();
        }
        if let Some(day_inputs) = lane.day_inputs.get(day_index) {
            day_frame.apply_constructor_inputs(day_inputs.clone())?;
        }
        // A committed native day seals the only admissible stress surface for
        // the following day's established growth consumers.  Ordinary lanes
        // retain their qualified constructor growth inputs unchanged.
        if lane.native_daily_inventory.is_some() || lane.restart_inputs().is_some() {
            day_frame.annual_growth_inputs.water_stress = lane.plant_water_stress;
            day_frame.perennial_growth_inputs.water_stress = lane.plant_water_stress;
            day_frame.annual_growth_inputs.state_before = *lane.plant_growth_state;
            day_frame.perennial_growth_inputs.state_before = *lane.plant_growth_state;
        }
        if !lane.subsurface_layers.is_empty() {
            day_frame.percolation_inputs.soil_water_initial_m = lane.water.soil_water_m;
            day_frame
                .percolation_inputs
                .layers
                .clone_from(&lane.subsurface_layers);
            day_frame.subsurface_compute_inputs.layers = lane
                .subsurface_layers
                .iter()
                .cloned()
                .map(Into::into)
                .collect();
        }
        // Once a native day has been accepted, its qualified static hydraulic
        // references—not mutable legacy lane layers—are the next day's source
        // for R0/FC0/UL0/depth/porosity custody.
        if let Some(inventory) = &lane.native_daily_inventory {
            if let Some(receipt) = inventory.receipts.first() {
                day_frame
                    .percolation_inputs
                    .clone_from(&receipt.hydraulic_audit.percolation);
                day_frame
                    .subsurface_compute_inputs
                    .clone_from(&receipt.hydraulic_audit.subsurface);
            }
        } else if let Some(inputs) = lane.restart_inputs() {
            day_frame.percolation_inputs.clone_from(&inputs.percolation);
            day_frame
                .subsurface_compute_inputs
                .clone_from(&inputs.subsurface);
        }
        day_frame.evapotranspiration_compute_inputs.stage_state =
            lane.evapotranspiration_stage_state.as_deref().copied();
        day_frame.winter_column.clone_from(&lane.winter_column);
        day_frame.snow_runtime_carry =
            direct_snow_runtime_carry_from_winter_state(&lane.winter_column.snow)
                .or_else(|| lane.snow_runtime_carry.as_deref().cloned());
        day_frame.frost_runtime_carry =
            direct_frost_runtime_carry_from_winter_state(&lane.winter_column.frost)
                .or_else(|| lane.frost_runtime_carry.clone());
        day_frame
            .native_ground_owner
            .clone_from(&lane.native_ground_owner);
        day_frame
            .native_daily_inventory
            .clone_from(&lane.native_daily_inventory);
        // SC-SED-001 1b-C: carry the persistent erosion state into the day
        // (advanced in the erosion span, committed back at day end).
        day_frame.erosion_runtime_carry = lane.erosion_runtime_carry;
        // E.3: the inter-OFE inflow intake is PER-DAY — cloned here and
        // CLEARED at commit so a stale intake can never leak into a later
        // day (the upstream publisher re-populates on days it routes).
        day_frame
            .erosion_inflow_intake
            .clone_from(&lane.erosion_inflow_intake);
        Ok(day_frame)
    }

    pub(crate) fn commit_day_frame(
        &mut self,
        day_frame: &DirectDayFrame,
    ) -> Result<(), DirectRuntimeError> {
        if day_frame.identity != self.identity {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "day_frame.identity",
            });
        }
        if day_frame.day_index >= self.identity.day_count {
            return Err(DirectRuntimeError::DayIndexOutOfRange {
                day_index: day_frame.day_index,
                day_count: self.identity.day_count,
            });
        }
        let lane = self.lanes.get_mut(day_frame.lane_index).ok_or(
            DirectRuntimeError::LaneIndexOutOfRange {
                lane_index: day_frame.lane_index,
                lane_count: self.identity.lane_count,
            },
        )?;
        lane.commit_day(day_frame)?;
        let committed_biology = (*lane.plant_growth_state, lane.plant_water_stress);
        if self
            .native_biology_custody
            .get(day_frame.lane_index)
            .is_some_and(Option::is_some)
        {
            self.native_biology_custody[day_frame.lane_index] = Some(committed_biology);
        }
        DIRECT_AUDIT.record_day_frame_commit();
        Ok(())
    }

    pub(crate) fn check_rme_midnight_scope(
        &self,
        lane_index: usize,
    ) -> Result<(), DirectRuntimeError> {
        use crate::native_parameters::{
            PROFILE_AREA_ID, RME_MODELED_HYDRAULIC_METHOD, RME_NATIVE_TILE_ID,
        };
        let singleton = self.identity == DirectRunIdentity::new(20_240_630, 1, 1, 1)?;
        let pair = self.identity == DirectRunIdentity::new(20_220_622, 1, 1, 2)?;
        let admitted = self.lanes.first().is_some_and(|lane| {
            lane.lane_id == 1
                && lane.native_ground_owner.as_ref().is_some_and(|owner| {
                    ((singleton
                        && owner.binding.source_id
                            == "GFS-sflux-20240630T00Z-f000-diagnostic-only")
                        || (pair
                            && owner.binding.source_id
                                == "GFS-sflux-20220622T00Z-f000-diagnostic-only"))
                        && owner.binding.provider_id == RME_MODELED_HYDRAULIC_METHOD
                        && owner.binding.tile_id == RME_NATIVE_TILE_ID
                        && owner.binding.area_id == PROFILE_AREA_ID
                        && owner.supplied_binding.is_none()
                })
        });
        if !admitted || lane_index != 0 || self.lanes.len() != 1 || self.laned_active.is_some() {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "RME midnight checkpoint scope",
            });
        }
        Ok(())
    }

    /// Exports only committed native Direct custody for a later authenticated
    /// continuation.  The opaque bytes intentionally contain no forcing or
    /// fabricated receipt.
    pub fn serialize_native_midnight_checkpoint(
        &self,
        lane_index: usize,
    ) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        self.check_rme_midnight_scope(lane_index)?;
        self.encode_first_midnight(lane_index)
    }

    fn encode_first_midnight(
        &self,
        lane_index: usize,
    ) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        let lane = self
            .lanes
            .get(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: self.identity.lane_count,
            })?;
        let owner =
            lane.native_ground_owner
                .as_ref()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "committed native owner",
                })?;
        let static_references = if let Some(inventory) = &lane.native_daily_inventory {
            let audit = &inventory
                .receipts
                .first()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "native_midnight_checkpoint.receipts",
                })?
                .hydraulic_audit;
            if lane.plant_water_stress.to_bits() != inventory.final_ws.to_bits()
                || *owner.consumer.state() != inventory.final_state
                || !native_audit_vectors_match_sources(audit)
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_midnight_checkpoint.inventory",
                });
            }
            DirectNativeStaticHydraulicReferences::project(audit)
        } else if let Some(inputs) = lane.restart_inputs() {
            inputs.references()
        } else {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "committed native daily inventory or restart custody",
            });
        };
        if !owner
            .consumer
            .is_first_native_midnight(&owner.binding.provider_id, &owner.binding.area_id)
            || !lane.plant_water_stress.is_finite()
            || !(0.0..=1.0).contains(&lane.plant_water_stress)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_midnight_checkpoint.owner",
            });
        }
        let dto = DirectNativeMidnightCheckpointDto {
            version: 1,
            run_id: self.identity.run_id,
            hillslope_id: self.identity.hillslope_id,
            lane_id: lane.lane_id,
            binding: owner.binding.clone(),
            consumer_checkpoint: owner
                .consumer
                .serialize_checkpoint()
                .map_err(DirectRuntimeError::NativeGroundAdmission)?,
            plant_water_stress_bits: lane.plant_water_stress.to_bits(),
            static_references,
        };
        let bytes =
            serde_json::to_vec(&dto).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_midnight_checkpoint.serialize",
            })?;
        Ok(DirectNativeMidnightCheckpoint { bytes })
    }

    /// Restore a first midnight into a pristine native lane. The caller must
    /// authenticate the bytes and supply the original qualified hydraulic inputs.
    /// No daily result or historical receipt can be constructed from this import.
    pub fn restore_native_midnight_checkpoint_bytes(
        &mut self,
        lane_index: usize,
        bytes: &[u8],
        percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
        subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    ) -> Result<(), DirectRuntimeError> {
        self.check_rme_midnight_scope(lane_index)?;
        self.restore_first_midnight(lane_index, bytes, percolation, subsurface)
    }

    fn restore_first_midnight(
        &mut self,
        lane_index: usize,
        bytes: &[u8],
        percolation: &crate::direct_runtime::subsurface::DirectPercolationInputs,
        subsurface: &crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    ) -> Result<(), DirectRuntimeError> {
        let dto: DirectNativeMidnightCheckpointDto =
            serde_json::from_slice(bytes).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_midnight_checkpoint.deserialize",
                }
            })?;
        let lane = self
            .lanes
            .get(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: self.identity.lane_count,
            })?;
        let owner =
            lane.native_ground_owner
                .as_ref()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "preconstructed native owner",
                })?;
        if dto.static_references
            != DirectNativeStaticHydraulicReferences::from_inputs(percolation, subsurface)
            || serde_json::to_vec(&dto).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_midnight_checkpoint.encoding",
            })? != bytes
            || lane.restart_inputs().is_some()
            || dto.version != 1
            || dto.run_id != self.identity.run_id
            || dto.hillslope_id != self.identity.hillslope_id
            || dto.lane_id != lane.lane_id
            || dto.binding != owner.binding
            || lane.native_daily_inventory.is_some()
            || owner.consumer.last_identity().is_some()
            || owner.consumer.last_end_time_s().is_some()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_midnight_checkpoint.binding",
            });
        }
        let restored = crate::native_ground::NativeGroundConsumer::restore_checkpoint(
            owner.consumer.soil_parameters().clone(),
            &dto.consumer_checkpoint,
        )
        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let canonical_checkpoint = restored
            .serialize_checkpoint()
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let ws = f64::from_bits(dto.plant_water_stress_bits);
        if canonical_checkpoint != dto.consumer_checkpoint
            || !restored
                .is_first_native_midnight(&owner.binding.provider_id, &owner.binding.area_id)
            || !owner.consumer.has_same_numerical_profile(&restored)
            || !ws.is_finite()
            || !(0.0..=1.0).contains(&ws)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_midnight_checkpoint.cursor",
            });
        }
        let lane =
            self.lanes
                .get_mut(lane_index)
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index,
                    lane_count: self.identity.lane_count,
                })?;
        lane.native_ground_owner = Some(Box::new(DirectNativeGroundOwner {
            consumer: Box::new(restored),
            binding: dto.binding,
            restart: Some(Box::new(DirectNativeRestartInputs {
                percolation: percolation.clone(),
                subsurface: subsurface.clone(),
            })),
            supplied_binding: None,
            generic_cold_run_seal: None,
            supplied_litter_sources: None,
            supplied_receipt_ids: std::collections::BTreeSet::new(),
            native_cropland_residue_custody: None,
            native_material_event: None,
        }));
        lane.plant_water_stress = ws;
        Ok(())
    }

    fn supplied_native_v3_checkpoint_end_time_s(
        committed_count: u64,
    ) -> f64 {
        let [hi_3, hi_2, hi_1, hi_0, lo_3, lo_2, lo_1, lo_0] = committed_count.to_be_bytes();
        let high = f64::from(u32::from_be_bytes([hi_3, hi_2, hi_1, hi_0]));
        let low = f64::from(u32::from_be_bytes([lo_3, lo_2, lo_1, lo_0]));
        (high * 4_294_967_296.0 + low) * 86_400.0
    }

    /// Opaque first-midnight V3 custody for the vegetated supplied-native route.
    pub fn serialize_supplied_native_v3_checkpoint(&self, lane_index: usize, context: &DirectSuppliedNativeV3RestartContext) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        self.serialize_supplied_native_v3_checkpoint_inner(lane_index, context, false)
    }

    /// K-day custody is private to the runner's opt-in assembled V4/Wave-1
    /// composite. The caller must join all K raw pairs, erosion days and HBP
    /// prefix, and authenticate their sources before this checkpoint can be
    /// installed or any artifact published. Direct checks lane state only; it
    /// cannot admit a watershed product alone. The ordinary supplied-V3/V4
    /// entry point above intentionally retains its original first-midnight
    /// boundary.
    pub fn serialize_supplied_native_v3_composite_checkpoint(&self, lane_index: usize, context: &DirectSuppliedNativeV3RestartContext) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        self.serialize_supplied_native_v3_checkpoint_inner(lane_index, context, true)
    }

    fn serialize_supplied_native_v3_checkpoint_inner(&self, lane_index: usize, context: &DirectSuppliedNativeV3RestartContext, composite_k: bool) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        let lane = self.lanes.get(lane_index).ok_or(DirectRuntimeError::LaneIndexOutOfRange { lane_index, lane_count: self.identity.lane_count })?;
        let owner = lane.native_ground_owner.as_ref().ok_or(DirectRuntimeError::MissingDirectUpstream { upstream: "committed vegetated native owner" })?;
        let inventory = lane.native_daily_inventory.as_ref().ok_or(DirectRuntimeError::MissingDirectUpstream { upstream: "committed vegetated native inventory" })?;
        let audit = &inventory.receipts.first().ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.receipts" })?.hydraulic_audit;
        let committed_count = context.committed_day_ordinal.checked_add(1).ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.custody" })?;
        let expected_end_s = Self::supplied_native_v3_checkpoint_end_time_s(committed_count);
        if (!composite_k && (context.committed_day_ordinal != 0 || context.committed_day_interval_id != 1))
            || self.identity.day_count < 2
            || committed_count >= self.identity.day_count as u64
            || owner.material_day_cursor()? != usize::try_from(committed_count).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.custody" })?
            || owner.consumer.last_identity().map(|id| id.interval_id) != committed_count.checked_mul(24)
            || owner.consumer.last_end_time_s() != Some(expected_end_s)
            || *owner.consumer.state() != inventory.final_state
            || lane.plant_water_stress.to_bits() != inventory.final_ws.to_bits()
            || ![&context.runfile_sha256, &context.supplied_sha256, &context.management_sha256, &context.sidecar_sha256, &context.committed_sink_sha256, &context.committed_day_manifest_sha256].iter().all(|v| canonical_sha256(v))
        { return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.custody" }); }
        let g = *lane.plant_growth_state;
        let dto = DirectSuppliedNativeV3CheckpointDto { schema:"openwepp.supplied-native-ground.checkpoint".into(), version:3, run_id:self.identity.run_id, hillslope_id:self.identity.hillslope_id, lane_id:lane.lane_id, binding:owner.binding.clone(), runfile_sha256:context.runfile_sha256.clone(), supplied_sha256:context.supplied_sha256.clone(), management_sha256:context.management_sha256.clone(), sidecar_sha256:context.sidecar_sha256.clone(), committed_day_ordinal:context.committed_day_ordinal, committed_day_interval_id:context.committed_day_interval_id, committed_sink_sha256:context.committed_sink_sha256.clone(), committed_day_manifest_sha256:context.committed_day_manifest_sha256.clone(), consumer_checkpoint:owner.consumer.serialize_checkpoint().map_err(DirectRuntimeError::NativeGroundAdmission)?, material:owner.native_cropland_residue_custody.as_ref().ok_or(DirectRuntimeError::MissingDirectUpstream { upstream:"vegetated material custody" })?.export_v3_dto()?, growth_bits:[g.sumgdd.to_bits(),g.live_biomass_kg_m2.to_bits(),g.interception_live_biomass_kg_m2.to_bits(),g.canopy_height_m.to_bits(),g.canopy_cover_fraction.to_bits(),g.leaf_area_index.to_bits(),g.root_mass_kg_m2.to_bits(),g.root_depth_m.to_bits(),g.harvest_index.to_bits()], plant_water_stress_bits:lane.plant_water_stress.to_bits(), supplied_receipt_ids:owner.supplied_receipt_ids.iter().cloned().collect(), static_references:DirectNativeStaticHydraulicReferences::project(audit) };
        Ok(DirectNativeMidnightCheckpoint { bytes:serde_json::to_vec(&dto).map_err(|_| DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.serialize" })? })
    }

    pub fn restore_supplied_native_v3_checkpoint_bytes(&mut self, lane_index: usize, bytes: &[u8], context: &DirectSuppliedNativeV3RestartContext, inputs: &DirectSuppliedNativeV3RestoreInputs<'_>) -> Result<(), DirectRuntimeError> {
        self.restore_supplied_native_v3_checkpoint_bytes_inner(lane_index, bytes, context, inputs, false)
    }

    /// Restores K-day custody only for the runner's opt-in assembled
    /// V4/Wave-1 composite. Before invoking this method, the caller must join
    /// all K raw pairs, erosion days and HBP prefix and authenticate their
    /// sources; installation and publication follow only after this succeeds.
    /// Direct checks lane state and cannot admit a watershed product alone.
    pub fn restore_supplied_native_v3_composite_checkpoint_bytes(&mut self, lane_index: usize, bytes: &[u8], context: &DirectSuppliedNativeV3RestartContext, inputs: &DirectSuppliedNativeV3RestoreInputs<'_>) -> Result<(), DirectRuntimeError> {
        self.restore_supplied_native_v3_checkpoint_bytes_inner(lane_index, bytes, context, inputs, true)
    }

    fn restore_supplied_native_v3_checkpoint_bytes_inner(&mut self, lane_index: usize, bytes: &[u8], context: &DirectSuppliedNativeV3RestartContext, inputs: &DirectSuppliedNativeV3RestoreInputs<'_>, composite_k: bool) -> Result<(), DirectRuntimeError> {
        let dto: DirectSuppliedNativeV3CheckpointDto = serde_json::from_slice(bytes).map_err(|_| DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.deserialize" })?;
        let canonical = serde_json::to_vec(&dto).map_err(|_| DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.encoding" })?;
        let lane = self.lanes.get(lane_index).ok_or(DirectRuntimeError::LaneIndexOutOfRange { lane_index, lane_count:self.identity.lane_count })?;
        let preowner = lane.native_ground_owner.as_ref().ok_or(DirectRuntimeError::MissingDirectUpstream { upstream:"preconstructed vegetated native owner" })?;
        let source_weather = if self.v4_connected {
            self.v4_qualified_weather
                .as_ref()
                .and_then(|batches| batches.get(lane_index))
                .and_then(|batch| batch.first())
                .ok_or(DirectRuntimeError::MissingDirectUpstream { upstream: "fresh supplied native v4 weather" })?
        } else {
            self.v3_qualified_weather
                .as_ref()
                .and_then(|weather| weather.first())
                .ok_or(DirectRuntimeError::MissingDirectUpstream { upstream: "fresh supplied native v3 weather" })?
        };
        let source_hydraulic_references = lane.subsurface_layers.clone();
        let committed_count = dto.committed_day_ordinal.checked_add(1).ok_or(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.binding" })?;
        if canonical != bytes || dto.schema != "openwepp.supplied-native-ground.checkpoint" || dto.version != 3 || dto.run_id != self.identity.run_id || dto.hillslope_id != self.identity.hillslope_id || dto.lane_id != lane.lane_id || dto.binding != preowner.binding || (!composite_k && (dto.committed_day_ordinal != 0 || dto.committed_day_interval_id != 1)) || self.identity.day_count < 2 || committed_count >= self.identity.day_count as u64 || dto.committed_day_ordinal != context.committed_day_ordinal || dto.committed_day_interval_id != context.committed_day_interval_id || dto.runfile_sha256 != context.runfile_sha256 || dto.supplied_sha256 != context.supplied_sha256 || dto.management_sha256 != context.management_sha256 || dto.sidecar_sha256 != context.sidecar_sha256 || dto.committed_sink_sha256 != context.committed_sink_sha256 || inputs.expected_v5.sink_sha256 != context.committed_sink_sha256 || dto.committed_day_manifest_sha256 != context.committed_day_manifest_sha256 || dto.static_references != DirectNativeStaticHydraulicReferences::from_inputs(inputs.percolation, inputs.subsurface) || lane.native_daily_inventory.is_some() || preowner.consumer.last_identity().is_some() { return Err(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.binding" }); }
        let management_sha256 = dto.management_sha256.clone();
        let material = DirectNativeCroplandResidueCustody::restore_v3_dto(dto.material)?;
        let expected_material = preowner.native_cropland_residue_custody.as_ref().ok_or(DirectRuntimeError::MissingDirectUpstream { upstream:"preconstructed vegetated material custody" })?;
        if !v3_source_genesis_matches(&material.genesis, inputs.residue_seed, &management_sha256)
            || !v3_custody_bits_match(&material.genesis, &expected_material.genesis)
            || !v3_custody_bits_match(&material.genesis.initial_pools, &expected_material.genesis.initial_pools)
            || !v3_custody_bits_match(material.material.initial_pools(), &expected_material.genesis.initial_pools)
            || !v3_custody_bits_match(&material.hydraulic_references, &source_hydraulic_references)
        { return Err(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.source_material" }); }
        let first_material_day = material.history.first().ok_or(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.source_material" })?;
        if !v3_custody_bits_match(&crate::native_ground::parameters_to_dto(&first_material_day.event.parameters_before), &crate::native_ground::parameters_to_dto(preowner.consumer.soil_parameters()))
            || !v3_custody_bits_match(&crate::native_ground::state_to_dto(&first_material_day.event.report.prestate), &crate::native_ground::state_to_dto(preowner.consumer.state()))
            || first_material_day.identity.calendar_date != source_weather.calendar_date
            || first_material_day.temperature_max_c.to_bits() != source_weather.temperature_max_c.to_bits()
            || first_material_day.temperature_min_c.to_bits() != source_weather.temperature_min_c.to_bits()
        { return Err(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.source_material" }); }
        let terminal_material_day = material.history.last().ok_or(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.material_history" })?;
        if terminal_material_day.precipitation_m.to_bits() != inputs.expected_precipitation_m.to_bits() {
            return Err(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.source_material" });
        }
        let post_parameters = terminal_material_day.event.parameters_after.clone();
        let restored = crate::native_ground::NativeGroundConsumer::restore_checkpoint(post_parameters, &dto.consumer_checkpoint).map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let b = dto.growth_bits.map(f64::from_bits); let growth = DirectGrowthStateSurface { sumgdd:b[0], live_biomass_kg_m2:b[1], interception_live_biomass_kg_m2:b[2], canopy_height_m:b[3], canopy_cover_fraction:b[4], leaf_area_index:b[5], root_mass_kg_m2:b[6], root_depth_m:b[7], harvest_index:b[8] }; growth.validate("supplied_native_v3.checkpoint.growth")?;
        let ws=f64::from_bits(dto.plant_water_stress_bits);
        let expected_intervals = (1_u64..=committed_count.checked_mul(24).ok_or(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.cursor" })?).collect::<std::collections::BTreeSet<_>>();
        let expected_material_ids = material.history.iter().flat_map(|day| [day.receivers.flat.receiver_id.clone(), day.receivers.root.receiver_id.clone(), day.receivers.buried.receiver_id.clone()]).collect::<std::collections::BTreeSet<_>>();
        let expected_flat_material_ids = material.history.iter().map(|day| day.receivers.flat.receiver_id.clone()).collect::<std::collections::BTreeSet<_>>();
        let supplied_receipt_ids = dto.supplied_receipt_ids.iter().cloned().collect::<std::collections::BTreeSet<_>>();
        let expected_end_s = Self::supplied_native_v3_checkpoint_end_time_s(committed_count);
        if !ws.is_finite() || !(0.0..=1.0).contains(&ws) || supplied_receipt_ids.len() != dto.supplied_receipt_ids.len() || supplied_receipt_ids != *inputs.expected_supplied_receipt_ids || inputs.expected_v5.next_date != inputs.next_day_date || restored.serialize_checkpoint().map_err(DirectRuntimeError::NativeGroundAdmission)? != dto.consumer_checkpoint || restored.last_identity().map(|id| id.interval_id) != committed_count.checked_mul(24) || restored.last_end_time_s() != Some(expected_end_s) || restored.consumed_interval_ids() != &expected_intervals || restored.dry_residue_custody_ids() != &expected_material_ids || restored.flat_dry_residue_custody_ids() != &expected_flat_material_ids || material.history.len() != usize::try_from(committed_count).map_err(|_| DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.cursor" })? || !v3_terminal_witness_matches(inputs.expected_v5, &management_sha256, &material, &restored, growth, ws) { return Err(DirectRuntimeError::DirectDomainViolation { field:"supplied_native_v3.checkpoint.terminal_witness" }); }
        let lane=self.lanes.get_mut(lane_index).ok_or(DirectRuntimeError::LaneIndexOutOfRange { lane_index, lane_count:self.identity.lane_count })?;
        lane.native_ground_owner=Some(Box::new(DirectNativeGroundOwner { consumer:Box::new(restored), binding:dto.binding, restart:Some(Box::new(DirectNativeRestartInputs { percolation:inputs.percolation.clone(), subsurface:inputs.subsurface.clone() })), supplied_binding:None, generic_cold_run_seal:None, supplied_litter_sources:None, supplied_receipt_ids:dto.supplied_receipt_ids.into_iter().collect(), native_cropland_residue_custody:Some(material), native_material_event:None })); *lane.plant_growth_state=growth; lane.plant_water_stress=ws; self.native_biology_custody[lane_index]=Some((growth,ws)); Ok(())
    }

    /// Exports a committed supplied-V2 prefix.  Unlike the RME checkpoint,
    /// this requires the ordinary supplied binding and its private cold seal.
    #[allow(clippy::too_many_lines)] // Checkpoint custody predicates are intentionally adjacent before serialization.
    pub fn serialize_supplied_native_v2_checkpoint(
        &self,
        lane_index: usize,
        context: &DirectSuppliedNativeV2RestartContext,
    ) -> Result<DirectNativeMidnightCheckpoint, DirectRuntimeError> {
        let lane = self
            .lanes
            .get(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: self.identity.lane_count,
            })?;
        let owner =
            lane.native_ground_owner
                .as_ref()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "committed supplied native owner",
                })?;
        let inventory = lane.native_daily_inventory.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "committed supplied native daily inventory",
            },
        )?;
        let binding =
            owner
                .supplied_binding()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.binding",
                })?;
        let audit = &inventory
            .receipts
            .first()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.receipts",
            })?
            .hydraulic_audit;
        let next_clock_ordinal = context
            .committed_day_ordinal
            .checked_add(1)
            .and_then(|day| day.checked_mul(48))
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.cursor",
            })?;
        let expected_last_interval = context
            .committed_day_ordinal
            .checked_add(1)
            .and_then(|day| day.checked_mul(24));
        let expected_last_end = context
            .committed_day_ordinal
            .checked_add(1)
            .and_then(|day| day.checked_mul(86_400))
            .and_then(|value| u32::try_from(value).ok())
            .map(f64::from);
        // Supplied V2 admission gives every qualified day its one-based ordinal
        // interval identity.  Do not allow the export caller to mint a record
        // whose cursor agrees with this owner but whose day identity can never
        // be restored against the freshly qualified sequence.
        let expected_day_interval_id = context.committed_day_ordinal.checked_add(1);
        if owner.generic_cold_run_seal().is_none()
            || context.committed_day_ordinal
                >= u64::try_from(self.identity.day_count).unwrap_or(u64::MAX)
            || context.committed_day_ordinal.checked_add(1)
                == u64::try_from(self.identity.day_count).ok()
            || *owner.consumer.state() != inventory.final_state
            || lane.plant_water_stress.to_bits() != inventory.final_ws.to_bits()
            || owner
                .consumer
                .last_identity()
                .map(|value| value.interval_id)
                != expected_last_interval
            || owner.consumer.last_end_time_s() != expected_last_end
            || owner.consumer.generic_cold_next_clock_ordinal() != Some(next_clock_ordinal)
            || Some(context.committed_day_interval_id) != expected_day_interval_id
            || !native_audit_vectors_match_sources(audit)
            || !canonical_sha256(&context.runfile_sha256)
            || !canonical_sha256(&context.supplied_sha256)
            || !canonical_sha256(&context.committed_sink_sha256)
            || !canonical_sha256(&context.committed_day_manifest_sha256)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.custody",
            });
        }
        let dto = DirectSuppliedNativeV2CheckpointV1Dto {
            schema: "openwepp.supplied-native-v2-restart".into(),
            version: 1,
            run_id: self.identity.run_id,
            hillslope_id: self.identity.hillslope_id,
            lane_id: lane.lane_id,
            binding: binding.clone(),
            runfile_sha256: context.runfile_sha256.clone(),
            supplied_sha256: context.supplied_sha256.clone(),
            committed_day_ordinal: context.committed_day_ordinal,
            committed_day_interval_id: context.committed_day_interval_id,
            next_clock_ordinal,
            committed_sink_sha256: context.committed_sink_sha256.clone(),
            committed_day_manifest_sha256: context.committed_day_manifest_sha256.clone(),
            supplied_receipt_ids: owner.supplied_receipt_ids.iter().cloned().collect(),
            consumer_checkpoint: owner
                .consumer
                .serialize_checkpoint()
                .map_err(DirectRuntimeError::NativeGroundAdmission)?,
            plant_water_stress_bits: lane.plant_water_stress.to_bits(),
            static_references: DirectNativeStaticHydraulicReferences::project(audit),
            optical_assets: DirectNativeOpticalAssetIdentities::current(),
        };
        let v7_metadata = v7_checkpoint_metadata(
            inventory,
            &context.committed_sink_sha256,
            context.committed_day_ordinal,
            context.committed_day_interval_id,
            next_clock_ordinal,
        )?;
        let bytes = if let Some(metadata) = v7_metadata {
            serde_json::to_vec(&DirectSuppliedNativeV2CheckpointV3Dto {
                schema: dto.schema, version: 3, run_id: dto.run_id, hillslope_id: dto.hillslope_id,
                lane_id: dto.lane_id, binding: dto.binding, runfile_sha256: dto.runfile_sha256,
                supplied_sha256: dto.supplied_sha256, committed_day_ordinal: dto.committed_day_ordinal,
                committed_day_interval_id: dto.committed_day_interval_id,
                next_clock_ordinal: dto.next_clock_ordinal,
                committed_sink_sha256: dto.committed_sink_sha256,
                committed_day_manifest_sha256: dto.committed_day_manifest_sha256,
                supplied_receipt_ids: dto.supplied_receipt_ids,
                consumer_checkpoint: dto.consumer_checkpoint,
                plant_water_stress_bits: dto.plant_water_stress_bits,
                static_references: dto.static_references, optical_assets: dto.optical_assets,
                sink_version: 7, v4_basis: metadata.v4_basis, common_node: metadata.common_node,
                event_clock_ids: metadata.event_clock_ids, clock_cursor: metadata.clock_cursor,
            })
        } else if let Some(metadata) = v4_checkpoint_metadata(
            inventory, &context.committed_sink_sha256, next_clock_ordinal,
        )? {
            serde_json::to_vec(&DirectSuppliedNativeV2CheckpointV2Dto {
                schema: dto.schema,
                version: 2,
                run_id: dto.run_id,
                hillslope_id: dto.hillslope_id,
                lane_id: dto.lane_id,
                binding: dto.binding,
                runfile_sha256: dto.runfile_sha256,
                supplied_sha256: dto.supplied_sha256,
                committed_day_ordinal: dto.committed_day_ordinal,
                committed_day_interval_id: dto.committed_day_interval_id,
                next_clock_ordinal: dto.next_clock_ordinal,
                committed_sink_sha256: dto.committed_sink_sha256,
                committed_day_manifest_sha256: dto.committed_day_manifest_sha256,
                supplied_receipt_ids: dto.supplied_receipt_ids,
                consumer_checkpoint: dto.consumer_checkpoint,
                plant_water_stress_bits: dto.plant_water_stress_bits,
                static_references: dto.static_references,
                optical_assets: dto.optical_assets,
                v4_basis: metadata.v4_basis,
                common_node: metadata.common_node,
                event_clock_ids: metadata.event_clock_ids,
                clock_cursor: metadata.clock_cursor,
            })
        } else {
            serde_json::to_vec(&dto)
        }
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v2.checkpoint.serialize",
        })?;
        Ok(DirectNativeMidnightCheckpoint { bytes })
    }

    /// Restores an authenticated supplied-V2 prefix only after the caller has
    /// reparsed and qualified every day. The fresh cold-run seal is installed
    /// here, never serialized, so a prior process identity cannot cross the
    /// restart boundary.
    #[allow(clippy::too_many_lines)] // Authentication, canonicalization, and install remain one fail-closed restore transaction.
    pub fn restore_supplied_native_v2_checkpoint_bytes(
        &mut self,
        lane_index: usize,
        bytes: &[u8],
        context: &DirectSuppliedNativeV2RestartContext,
        inputs: &DirectSuppliedNativeV2RestoreInputs<'_>,
    ) -> Result<(), DirectRuntimeError> {
        let header: DirectSuppliedNativeV2CheckpointHeader = serde_json::from_slice(bytes)
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.deserialize",
            })?;
        // Select the closed wrapper grammar before full DTO deserialization.
        // An unsupported version must never be interpreted as V1 and routed
        // into the generic binding predicate.
        if header.schema != "openwepp.supplied-native-v2-restart" {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.schema",
            });
        }
        let (dto, expected_v4, expected_v7, canonical_bytes) = if header.version == 1 {
            let dto: DirectSuppliedNativeV2CheckpointV1Dto = serde_json::from_slice(bytes)
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.deserialize",
                })?;
            let canonical = serde_json::to_vec(&dto).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.encoding",
                }
            })?;
            (dto, None, None, canonical)
        } else if header.version == 2 {
            let v2: DirectSuppliedNativeV2CheckpointV2Dto =
                serde_json::from_slice(bytes).map_err(|_| {
                    DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v2.checkpoint.deserialize",
                    }
                })?;
            let expected = inputs
                .expected_v4
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.v4_witness",
                })?;
            if v2.committed_sink_sha256 != expected.sink_sha256
                || v2.v4_basis != expected.v4_basis
                || v2.common_node != expected.common_node
                || v2.event_clock_ids != expected.event_clock_ids
                || v2.clock_cursor != expected.clock_cursor
                || v2.clock_cursor != v2.next_clock_ordinal
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.v4_custody",
                });
            }
            let canonical =
                serde_json::to_vec(&v2).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.encoding",
                })?;
            (
                DirectSuppliedNativeV2CheckpointV1Dto {
                    schema: v2.schema,
                    version: v2.version,
                    run_id: v2.run_id,
                    hillslope_id: v2.hillslope_id,
                    lane_id: v2.lane_id,
                    binding: v2.binding,
                    runfile_sha256: v2.runfile_sha256,
                    supplied_sha256: v2.supplied_sha256,
                    committed_day_ordinal: v2.committed_day_ordinal,
                    committed_day_interval_id: v2.committed_day_interval_id,
                    next_clock_ordinal: v2.next_clock_ordinal,
                    committed_sink_sha256: v2.committed_sink_sha256,
                    committed_day_manifest_sha256: v2.committed_day_manifest_sha256,
                    supplied_receipt_ids: v2.supplied_receipt_ids,
                    consumer_checkpoint: v2.consumer_checkpoint,
                    plant_water_stress_bits: v2.plant_water_stress_bits,
                    static_references: v2.static_references,
                    optical_assets: v2.optical_assets,
                },
                Some(expected), None,
                canonical,
            )
        } else if header.version == 3 {
            let v3: DirectSuppliedNativeV2CheckpointV3Dto = serde_json::from_slice(bytes).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.deserialize" })?;
            let expected = inputs.expected_v7.ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_witness" })?;
            let first_ordinal = expected.committed_day_ordinal.checked_mul(48).ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_clock_ids" })?;
            let ids = expected.litter_clock_ids.as_array().ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_clock_ids" })?;
            let mut prior = None;
            if ids.is_empty() || ids.len() > 48 || ids.iter().any(|id| {
                let Some(id) = id.as_object() else { return true; };
                let ordinal = id.get("ordinal").and_then(serde_json::Value::as_u64);
                let start = id.get("exact_start_seconds").and_then(serde_json::Value::as_u64);
                let end = id.get("exact_end_seconds").and_then(serde_json::Value::as_u64);
                let invalid = ordinal.is_none_or(|ordinal| ordinal < first_ordinal || ordinal >= first_ordinal.saturating_add(48))
                    || start.is_none() || end.is_none_or(|end| start.is_none_or(|start| end.checked_sub(start) != Some(1800)));
                let duplicate_or_unordered = ordinal.is_some_and(|ordinal| prior.replace(ordinal).is_some_and(|previous| previous >= ordinal));
                invalid || duplicate_or_unordered
            }) { return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_clock_ids" }); }
            if v3.sink_version != 7 || v3.committed_sink_sha256 != expected.sink_sha256
                || v3.committed_day_ordinal != expected.committed_day_ordinal
                || v3.committed_day_interval_id != expected.committed_day_interval_id
                || v3.next_clock_ordinal != expected.next_clock_ordinal
                || !v7_custody_value_eq(&v3.v4_basis, &expected.v4_basis)
                || !v7_custody_value_eq(&v3.common_node, &expected.common_node)
                || !v7_custody_value_eq(&v3.event_clock_ids, &expected.event_clock_ids)
                || v3.clock_cursor != expected.clock_cursor || v3.clock_cursor != v3.next_clock_ordinal {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_custody" });
            }
            let canonical = serde_json::to_vec(&v3).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.encoding" })?;
            (DirectSuppliedNativeV2CheckpointV1Dto {
                schema: v3.schema, version: v3.version, run_id: v3.run_id, hillslope_id: v3.hillslope_id,
                lane_id: v3.lane_id, binding: v3.binding, runfile_sha256: v3.runfile_sha256,
                supplied_sha256: v3.supplied_sha256, committed_day_ordinal: v3.committed_day_ordinal,
                committed_day_interval_id: v3.committed_day_interval_id, next_clock_ordinal: v3.next_clock_ordinal,
                committed_sink_sha256: v3.committed_sink_sha256, committed_day_manifest_sha256: v3.committed_day_manifest_sha256,
                supplied_receipt_ids: v3.supplied_receipt_ids, consumer_checkpoint: v3.consumer_checkpoint,
                plant_water_stress_bits: v3.plant_water_stress_bits, static_references: v3.static_references,
                optical_assets: v3.optical_assets,
            }, None, Some(expected), canonical)
        } else {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.version",
            });
        };
        let expected_next = context
            .committed_day_ordinal
            .checked_add(1)
            .and_then(|day| day.checked_mul(48));
        let lane = self
            .lanes
            .get(lane_index)
            .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: self.identity.lane_count,
            })?;
        let owner =
            lane.native_ground_owner
                .as_ref()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "preconstructed supplied native owner",
                })?;
        if dto.schema != "openwepp.supplied-native-v2-restart"
            || !matches!(dto.version, 1..=3)
            || dto.run_id != self.identity.run_id
            || dto.hillslope_id != self.identity.hillslope_id
            || dto.lane_id != lane.lane_id
            || dto.binding != *inputs.cold_run.binding()
            || owner.supplied_binding() != Some(&dto.binding)
            || dto.runfile_sha256 != context.runfile_sha256
            || dto.supplied_sha256 != context.supplied_sha256
            || dto.committed_day_ordinal != context.committed_day_ordinal
            || dto.committed_day_interval_id != context.committed_day_interval_id
            || dto.committed_sink_sha256 != context.committed_sink_sha256
            || dto.committed_day_manifest_sha256 != context.committed_day_manifest_sha256
            || Some(dto.next_clock_ordinal) != expected_next
            || dto.committed_day_ordinal
                >= u64::try_from(inputs.cold_run.days().len()).unwrap_or(u64::MAX) - 1
            || inputs
                .cold_run
                .days()
                .get(usize::try_from(dto.committed_day_ordinal).unwrap_or(usize::MAX))
                .is_none_or(|day| {
                    day.restart_day_identity().day_interval_id != dto.committed_day_interval_id
                })
            || dto.static_references
                != DirectNativeStaticHydraulicReferences::from_inputs(
                    inputs.percolation,
                    inputs.subsurface,
                )
            || dto.optical_assets != DirectNativeOpticalAssetIdentities::current()
            || canonical_bytes != bytes
            || lane.native_daily_inventory.is_some()
            || lane.restart_inputs().is_some()
            || owner.consumer.last_identity().is_some()
            || owner.consumer.last_end_time_s().is_some()
            || owner.generic_cold_run_seal().is_some()
            || dto
                .supplied_receipt_ids
                .windows(2)
                .any(|ids| ids[0] >= ids[1])
            || dto
                .supplied_receipt_ids
                .iter()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
                != *inputs.expected_supplied_receipt_ids
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.binding",
            });
        }
        if (dto.version == 1 && (inputs.expected_v4.is_some() || inputs.expected_v7.is_some()))
            || (dto.version == 2 && (expected_v4.is_none() || inputs.expected_v7.is_some()))
            || (dto.version == 3 && (expected_v7.is_none() || inputs.expected_v4.is_some()))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.v4_version",
            });
        }
        let restored = crate::native_ground::NativeGroundConsumer::restore_checkpoint(
            owner.consumer.soil_parameters().clone(),
            &dto.consumer_checkpoint,
        )
        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let canonical = restored
            .serialize_checkpoint()
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        if let Some(expected) = expected_v4 {
            let phases = restored
                .soil_phase_snapshot()
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            let cover =
                restored
                    .generic_cold_cover()
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v2.checkpoint.v4_terminal_cover",
                    })?;
            if native_ground_state_value(restored.state(), &phases)? != expected.terminal_ground
                || native_ground_snow_value(restored.generic_cold_terminal_snow())
                    != expected.terminal_snow
                || snow_cover_value(cover) != expected.terminal_cover
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.v4_terminal",
                });
            }
        }
        if let Some(expected) = expected_v7 {
            let phases = restored.soil_phase_snapshot().map_err(DirectRuntimeError::NativeGroundAdmission)?;
            let cover = restored.generic_cold_cover().ok_or(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_terminal_cover" })?;
            if !v7_custody_value_eq(&native_ground_state_value(restored.state(), &phases)?, &expected.terminal_ground)
                || !v7_custody_value_eq(&native_ground_snow_value(restored.generic_cold_terminal_snow()), &expected.terminal_snow)
                || !v7_custody_value_eq(&snow_cover_value(cover), &expected.terminal_cover) {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v2.checkpoint.v7_terminal" });
            }
        }
        let ws = f64::from_bits(dto.plant_water_stress_bits);
        let seal =
            inputs
                .cold_run
                .restart_seal()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.cold_run",
                })?;
        let expected_endpoint_ids = inputs
            .cold_run
            .restart_endpoint_ids(dto.committed_day_ordinal)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.endpoint_prefix",
            })?;
        let mut expected_consumed_interval_ids = inputs.expected_request_interval_ids.clone();
        expected_consumed_interval_ids.extend(
            inputs
                .cold_run
                .restart_auxiliary_interval_ids(dto.committed_day_ordinal)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.interval_prefix",
                })?,
        );
        if canonical != dto.consumer_checkpoint
            || restored.generic_cold_next_clock_ordinal() != Some(dto.next_clock_ordinal)
            || restored.generic_cold_endpoint_ids() != &expected_endpoint_ids
            || restored.consumed_interval_ids() != &expected_consumed_interval_ids
            || !owner.consumer.has_same_numerical_profile(&restored)
            || !ws.is_finite()
            || !(0.0..=1.0).contains(&ws)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.checkpoint.cursor",
            });
        }
        let owner_binding = owner.binding.clone();
        let supplied_litter_sources = owner.supplied_litter_sources.clone();
        let lane =
            self.lanes
                .get_mut(lane_index)
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index,
                    lane_count: self.identity.lane_count,
                })?;
        let binding = dto.binding;
        lane.native_ground_owner = Some(Box::new(DirectNativeGroundOwner {
            consumer: Box::new(restored),
            binding: owner_binding,
            restart: Some(Box::new(DirectNativeRestartInputs {
                percolation: inputs.percolation.clone(),
                subsurface: inputs.subsurface.clone(),
            })),
            supplied_binding: Some(binding),
            generic_cold_run_seal: Some(seal),
            supplied_litter_sources,
            supplied_receipt_ids: dto.supplied_receipt_ids.into_iter().collect(),
            native_cropland_residue_custody: None,
            native_material_event: None,
        }));
        lane.plant_water_stress = ws;
        Ok(())
    }

    pub fn run_r3c_lane_transfer_span(
        &mut self,
    ) -> Result<DirectRunTransferSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        let phase_count = DIRECT_R3C_PHASE_SPAN_COUNT;
        let mut phase_entry_count = 0_u64;
        let mut direct_compute_count = 0_u64;
        let mut state_mutation_count = 0_u64;
        let mut downstream_operand_count = 0_u64;
        let mut shadow_projection_count = 0_u64;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        let (ledger, transfer_shadow_projection) = self.compute_r3c_lane_transfer_ledger()?;
        DIRECT_AUDIT.record_direct_compute_operation();
        direct_compute_count += 1;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.lane_transfer_ledger = ledger;
        DIRECT_AUDIT.record_direct_state_mutation();
        state_mutation_count += 1;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.lane_transfer_downstream_operands =
            DirectRunTransferDownstreamOperands::from(transfer_shadow_projection);
        DIRECT_AUDIT.record_downstream_operand_production();
        downstream_operand_count += 1;

        self.lane_transfer_shadow_projection = Some(transfer_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();
        shadow_projection_count += 1;

        Ok(DirectRunTransferSpanReport {
            phase_count,
            phase_entry_count,
            direct_compute_count,
            state_mutation_count,
            downstream_operand_count,
            shadow_projection_count,
            compatibility_edge_invocation_count: 0,
            transfer_shadow_projection,
        })
    }

    fn compute_r3c_lane_transfer_ledger(
        &self,
    ) -> Result<
        (
            Vec<DirectLaneTransferLedger>,
            DirectRunTransferShadowProjection,
        ),
        DirectRuntimeError,
    > {
        let outlet_lane_id = self.validate_r3c_lane_transfer_domain()?;
        let outgoing = self
            .lanes
            .iter()
            .map(|lane| {
                Ok((
                    sum_nonnegative_direct_m(
                        "transfer.surface_carry_m",
                        &lane.transfer.surface_carry_m,
                    )?,
                    sum_nonnegative_direct_m(
                        "transfer.lateral_carry_m",
                        &lane.transfer.lateral_carry_m,
                    )?,
                ))
            })
            .collect::<Result<Vec<_>, DirectRuntimeError>>()?;

        let mut ledger = Vec::with_capacity(self.lanes.len());
        for (lane_index, lane) in self.lanes.iter().enumerate() {
            let (outgoing_surface_m, outgoing_lateral_m) = outgoing[lane_index];
            let (received_surface_m, received_lateral_m) = if lane.upstream_lane_id == 0 {
                (0.0, 0.0)
            } else {
                let upstream_index = (lane.upstream_lane_id - 1) as usize;
                let received_surface_m = outgoing[upstream_index].0 * lane.upstream_area_ratio;
                validate_finite("lane_transfer.received_surface_m", received_surface_m)?;
                let received_lateral_m = outgoing[upstream_index].1 * lane.upstream_area_ratio;
                validate_finite("lane_transfer.received_lateral_m", received_lateral_m)?;
                (received_surface_m, received_lateral_m)
            };
            let net_transfer_m =
                received_surface_m + received_lateral_m - outgoing_surface_m - outgoing_lateral_m;
            validate_finite("lane_transfer.net_transfer_m", net_transfer_m)?;

            ledger.push(DirectLaneTransferLedger {
                lane_id: lane.lane_id,
                upstream_lane_id: lane.upstream_lane_id,
                downstream_lane_id: lane.downstream_lane_id,
                upstream_area_ratio: lane.upstream_area_ratio,
                area_m2: lane.area_m2,
                outgoing_surface_m,
                outgoing_lateral_m,
                received_surface_m,
                received_lateral_m,
                net_transfer_m,
            });
        }

        let transfer_shadow_projection =
            DirectRunTransferShadowProjection::from_ledger(&ledger, outlet_lane_id)?;
        Ok((ledger, transfer_shadow_projection))
    }

    fn validate_r3c_lane_transfer_domain(&self) -> Result<u32, DirectRuntimeError> {
        if self.lanes.len() != self.identity.lane_count {
            return Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: self.identity.lane_count,
                actual_lane_count: self.lanes.len(),
            });
        }
        let lane_count_u32 =
            u32::try_from(self.lanes.len()).map_err(|_| DirectRuntimeError::LaneIdOverflow {
                lane_index: self.lanes.len(),
            })?;
        let mut outlet_lane_id = 0_u32;
        let mut outlet_count = 0_usize;

        for (lane_index, lane) in self.lanes.iter().enumerate() {
            let expected_lane_id = u32::try_from(lane_index + 1)
                .map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?;
            if lane.lane_id != expected_lane_id
                || lane.upstream_lane_id > lane_count_u32
                || lane.downstream_lane_id > lane_count_u32
            {
                return Err(DirectRuntimeError::InvalidLaneTopology {
                    lane_index,
                    lane_id: lane.lane_id,
                    upstream_lane_id: lane.upstream_lane_id,
                    downstream_lane_id: lane.downstream_lane_id,
                });
            }
            validate_nonnegative_direct_m("lane.upstream_area_ratio", lane.upstream_area_ratio)?;
            validate_nonnegative_direct_m("lane.area_m2", lane.area_m2)?;
            if lane.downstream_lane_id == 0 {
                outlet_count += 1;
                outlet_lane_id = lane.lane_id;
            }
            if lane.upstream_lane_id != 0 {
                let upstream_index = (lane.upstream_lane_id - 1) as usize;
                if self.lanes[upstream_index].downstream_lane_id != lane.lane_id {
                    return Err(DirectRuntimeError::InvalidLaneTopology {
                        lane_index,
                        lane_id: lane.lane_id,
                        upstream_lane_id: lane.upstream_lane_id,
                        downstream_lane_id: lane.downstream_lane_id,
                    });
                }
            }
            if lane.downstream_lane_id != 0 {
                let downstream_index = (lane.downstream_lane_id - 1) as usize;
                if self.lanes[downstream_index].upstream_lane_id != lane.lane_id {
                    return Err(DirectRuntimeError::InvalidLaneTopology {
                        lane_index,
                        lane_id: lane.lane_id,
                        upstream_lane_id: lane.upstream_lane_id,
                        downstream_lane_id: lane.downstream_lane_id,
                    });
                }
            }
        }

        if outlet_count == 1 {
            Ok(outlet_lane_id)
        } else {
            Err(DirectRuntimeError::InvalidLaneOutletCount { outlet_count })
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectLaneFrame {
    last_successful_pmet_day: Option<usize>,
    pub lane_id: u32,
    pub upstream_lane_id: u32,
    pub downstream_lane_id: u32,
    pub upstream_area_ratio: f64,
    pub area_m2: f64,
    pub runoff_publication_q_scale: f64,
    pub runoff_publication_qofe_scale: f64,
    pub runoff_publication_efflen_m: f64,
    pub runoff_publication_cumulative_length_m: f64,
    pub runoff_publication_ofe_length_m: f64,
    pub water: DirectWaterState,
    pub transfer: DirectTransferBuffers,
    pub publication: DirectPublicationFrame,
    pub erosion_downstream_operands: DirectErosionDownstreamOperands,
    /// E.3: the inter-OFE erosion inflow published by the UPSTREAM lane's
    /// erosion span for the current day (copied into this lane's day frame
    /// at seeding; absent on OFE-1 / single-OFE lanes).
    pub erosion_inflow_intake: Option<Box<DirectErosionInflowIntake>>,
    pub subsurface_layers: Vec<DirectSubsurfaceLayerState>,
    pub evapotranspiration_stage_state: Option<Box<DirectEvapotranspirationStageState>>,
    pub plant_growth_state: Box<DirectGrowthStateSurface>,
    pub plant_water_stress: f64,
    pub winter_column: Box<DirectWinterColumnState>,
    pub snow_runtime_carry: Option<Box<DirectSnowRuntimeCarry>>,
    pub frost_runtime_carry: Option<DirectFrostRuntimeCarry>,
    /// Persistent native column.  It is populated only by the qualified
    /// Direct input boundary and copied into the atomic day candidate.
    pub native_ground_owner: Option<Box<DirectNativeGroundOwner>>,
    /// Read-only completed native day custody, carried with the owner but
    /// never permitted to write native state.
    pub(crate) native_daily_inventory: Option<Box<DirectNativeDailyInventory>>,
    /// SC-SED-001 1b-C persistent erosion carry (`rfcum`/`daydis`/`ifrost`/
    /// rill width), threaded day→day like the snow/frost carries.
    pub erosion_runtime_carry: DirectErosionRuntimeCarry,
    pub day_inputs: Vec<DirectDayConstructorInputs>,
}

impl DirectLaneFrame {
    fn restart_inputs(&self) -> Option<&DirectNativeRestartInputs> {
        self.native_ground_owner.as_ref()?.restart.as_deref()
    }

    fn attach_native_ground_column(
        &mut self,
        column: DirectNativeGroundInitialColumn,
    ) -> Result<(), DirectRuntimeError> {
        if self.native_ground_owner.is_some()
            || column.source_id.is_empty()
            || column.provider_id.is_empty()
            || column.tile_id.is_empty()
            || column.area_id.is_empty()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_initial_column",
            });
        }
        let consumer =
            crate::native_ground::NativeGroundConsumer::new(column.parameters, column.state)
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        self.native_ground_owner = Some(Box::new(DirectNativeGroundOwner {
            consumer: Box::new(consumer),
            restart: None,
            binding: DirectNativeGroundBinding {
                source_id: column.source_id,
                provider_id: column.provider_id,
                tile_id: column.tile_id,
                area_id: column.area_id,
            },
            supplied_binding: None,
            generic_cold_run_seal: None,
            supplied_litter_sources: None,
            supplied_receipt_ids: std::collections::BTreeSet::new(),
            native_cropland_residue_custody: None,
            native_material_event: None,
        }));
        Ok(())
    }
    #[must_use]
    pub const fn last_successful_pmet_day(&self) -> Option<usize> {
        self.last_successful_pmet_day
    }

    /// Physical liquid inventory of the carried layers, independently of the
    /// separately reconciled water scalar (INV-WATBAL-100).
    pub fn raw_liquid_soil_water_m(&self) -> Result<f64, DirectRuntimeError> {
        if self.subsurface_layers.is_empty() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "persistent raw subsurface layers",
            });
        }
        projection::aggregate_storage_from_layers(&self.subsurface_layers)
            .map(|(liquid_m, _)| liquid_m)
    }

    fn skeleton(lane_index: usize, lane_count: usize) -> Result<Self, DirectRuntimeError> {
        let lane_id = u32::try_from(lane_index + 1)
            .map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?;
        let upstream_lane_id = lane_id.saturating_sub(1);
        let downstream_lane_id = if lane_index + 1 == lane_count {
            0
        } else {
            lane_id + 1
        };

        Ok(Self {
            lane_id,
            upstream_lane_id,
            downstream_lane_id,
            upstream_area_ratio: 1.0,
            area_m2: 0.0,
            runoff_publication_q_scale: 1.0,
            runoff_publication_qofe_scale: 1.0,
            runoff_publication_efflen_m: 1.0,
            runoff_publication_cumulative_length_m: 1.0,
            runoff_publication_ofe_length_m: 1.0,
            water: DirectWaterState::zero(),
            transfer: DirectTransferBuffers::zero(),
            publication: DirectPublicationFrame::empty(),
            erosion_downstream_operands: DirectErosionDownstreamOperands::zero(),
            erosion_inflow_intake: None,
            subsurface_layers: Vec::new(),
            evapotranspiration_stage_state: None,
            plant_growth_state: Box::new(DirectGrowthStateSurface::zero()),
            plant_water_stress: 1.0,
            winter_column: Box::new(DirectWinterColumnState::zero()),
            snow_runtime_carry: None,
            frost_runtime_carry: None,
            native_ground_owner: None,
            native_daily_inventory: None,
            erosion_runtime_carry: DirectErosionRuntimeCarry::inert(),
            day_inputs: Vec::new(),
            last_successful_pmet_day: None,
        })
    }

    fn from_constructor_inputs(inputs: DirectLaneConstructorInputs) -> Self {
        let mut winter_column = *inputs.winter_column;
        if !winter_column.snow.has_runtime_state() {
            if let Some(carry) = inputs.snow_runtime_carry.clone() {
                winter_column.snow = carry.into();
            }
        }
        if !winter_column.frost.has_runtime_state() {
            if let Some(carry) = inputs.frost_runtime_carry.clone() {
                winter_column.frost = carry.into();
            }
        }
        let snow_runtime_carry = direct_snow_runtime_carry_from_winter_state(&winter_column.snow)
            .or(inputs.snow_runtime_carry)
            .map(Box::new);
        let frost_runtime_carry =
            direct_frost_runtime_carry_from_winter_state(&winter_column.frost)
                .or(inputs.frost_runtime_carry);
        Self {
            lane_id: inputs.lane_id,
            upstream_lane_id: inputs.upstream_lane_id,
            downstream_lane_id: inputs.downstream_lane_id,
            upstream_area_ratio: inputs.upstream_area_ratio,
            area_m2: inputs.area_m2,
            runoff_publication_q_scale: inputs.runoff_publication_q_scale,
            runoff_publication_qofe_scale: inputs.runoff_publication_qofe_scale,
            runoff_publication_efflen_m: inputs.runoff_publication_efflen_m,
            runoff_publication_cumulative_length_m: inputs.runoff_publication_cumulative_length_m,
            runoff_publication_ofe_length_m: inputs.runoff_publication_ofe_length_m,
            water: inputs.water,
            transfer: inputs.transfer,
            publication: inputs.publication,
            erosion_downstream_operands: DirectErosionDownstreamOperands::zero(),
            subsurface_layers: inputs.subsurface_layers,
            evapotranspiration_stage_state: inputs.evapotranspiration_stage_state,
            plant_growth_state: inputs.plant_growth_state,
            plant_water_stress: inputs.plant_water_stress,
            winter_column: Box::new(winter_column),
            snow_runtime_carry,
            frost_runtime_carry,
            native_ground_owner: None,
            native_daily_inventory: None,
            // Consolidation age seeds inert (daydis = 0). Seeding from the
            // management `daydi1` is an enable-time adjudication item (it
            // ages the erodibility-adjustment factors); inert is faithful
            // for a freshly-disturbed start and inert behind the disabled
            // seed regardless.
            erosion_runtime_carry: DirectErosionRuntimeCarry::inert(),
            erosion_inflow_intake: None,
            day_inputs: inputs.day_inputs,
            last_successful_pmet_day: None,
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "The native transaction validates all custody before the exclusive early commit."
    )]
    fn commit_day(&mut self, day_frame: &DirectDayFrame) -> Result<(), DirectRuntimeError> {
        let expected_lane_index =
            usize::try_from(self.lane_id.saturating_sub(1)).map_err(|_| {
                DirectRuntimeError::LaneIdOverflow {
                    lane_index: day_frame.lane_index,
                }
            })?;
        if day_frame.lane_index != expected_lane_index {
            return Err(DirectRuntimeError::InvalidLaneTopology {
                lane_index: day_frame.lane_index,
                lane_id: self.lane_id,
                upstream_lane_id: self.upstream_lane_id,
                downstream_lane_id: self.downstream_lane_id,
            });
        }
        // Native state has already been transactionally advanced by the hourly
        // owner. Validate every receipt-derived operand before replacing any
        // lane surface, so a late native error leaves this lane untouched.
        let native_commit = if day_frame.native_ground_owner.is_some()
            || day_frame.native_ground_day_input.is_some()
        {
            let inventory = day_frame.native_daily_inventory.as_deref().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "native daily receipt inventory",
                },
            )?;
            if inventory.receipts.len() != DIRECT_TRANSFER_HOUR_COUNT {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.receipts",
                });
            }
            // Repeat the immutable V2 record proof at the lane transaction
            // boundary. Neither a flux nor an auxiliary ID selects V2.
            let is_v2 = inventory.validate_generic_cold_records()?;
            if inventory.final_state
                != day_frame
                    .native_ground_owner
                    .as_ref()
                    .ok_or(DirectRuntimeError::MissingDirectUpstream {
                        upstream: "native committed owner",
                    })?
                    .consumer
                    .state()
                    .clone()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.owner_state",
                });
            }
            if !inventory.final_ws.is_finite() || !(0.0..=1.0).contains(&inventory.final_ws) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.final_ws",
                });
            }
            let owner = day_frame.native_ground_owner.as_ref().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "native committed owner",
                },
            )?;
            if owner.generic_cold_run_seal().is_some() != is_v2 {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.v2_origin",
                });
            }
            let retained_requests: Vec<_> = inventory
                .receipts
                .iter()
                .map(|receipt| receipt.request.clone())
                .collect();
            if !owner.consumer.has_exact_direct_successor_lineage(
                self.native_ground_owner
                    .as_ref()
                    .map(|prior_owner| prior_owner.consumer.as_ref()),
                &retained_requests,
                &inventory.generic_cold_interval_ids,
            ) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.interval_lineage",
                });
            }
            if let Some(prior_owner) = &self.native_ground_owner {
                if owner.binding != prior_owner.binding
                    || (inventory.material_event.is_none()
                        && owner.consumer.soil_parameters()
                            != prior_owner.consumer.soil_parameters())
                    || inventory.initial != *prior_owner.consumer.state()
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_owner",
                    });
                }
                if let Some(material) = inventory.material_event.as_deref() {
                    let first = inventory.receipts.first().ok_or(
                        DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.material_receipt",
                        },
                    )?;
                    if material.report.prestate != inventory.initial
                        || material.report.poststate != first.thermal_prestate
                        || material.parameters_before != *prior_owner.consumer.soil_parameters()
                    {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.material_sequence",
                        });
                    }
                }
            }
            if let Some(prior_inventory) = &self.native_daily_inventory {
                let prior_audit = &prior_inventory
                    .receipts
                    .first()
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_receipts",
                    })?
                    .hydraulic_audit;
                if inventory.receipts.iter().any(|receipt| {
                    !native_static_hydraulic_references_match(prior_audit, &receipt.hydraulic_audit)
                }) {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.qualified_hydraulic_references",
                    });
                }
            } else if let Some(inputs) = self.restart_inputs() {
                if inventory.receipts.iter().any(|receipt| {
                    !native_qualified_hydraulic_inputs_match(
                        &inputs.percolation,
                        &inputs.subsurface,
                        &receipt.hydraulic_audit.percolation,
                        &receipt.hydraulic_audit.subsurface,
                    )
                }) {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.qualified_hydraulic_references",
                    });
                }
            }
            if self.native_daily_inventory.is_some() || self.restart_inputs().is_some() {
                let prior_cursor = self
                    .native_ground_owner
                    .as_ref()
                    .and_then(|prior_owner| prior_owner.consumer.last_identity().cloned())
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_cursor",
                    })?;
                let first = inventory.receipts.first().ok_or(
                    DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.receipts",
                    },
                )?;
                let expected_interval_id = prior_cursor.interval_id.checked_add(1).ok_or(
                    DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_cursor",
                    },
                )?;
                let prior_end = self
                    .native_ground_owner
                    .as_ref()
                    .and_then(|prior_owner| prior_owner.consumer.last_end_time_s())
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_cursor",
                    })?;
                if first.request.interval.interval_id != expected_interval_id
                    || first.request.interval.provider_id != prior_cursor.provider_id
                    || first.request.interval.area_id != prior_cursor.area_id
                    || first.request.start_time_s.to_bits() != prior_end.to_bits()
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.prior_cursor",
                    });
                }
            } else if self
                .native_ground_owner
                .as_ref()
                .is_some_and(|owner| owner.consumer.last_identity().is_some())
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.prior_custody",
                });
            }
            let sealed_pmet = &inventory
                .receipts
                .last()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.final_receipt",
                })?
                .hydraulic_audit
                .selected_pmet;
            if sealed_pmet.ep_m != Some(inventory.final_ep_m)
                || sealed_pmet.ws != Some(inventory.final_ws)
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.sealed_pmet",
                });
            }
            // Reconstruct the complete day from retained receipts at the
            // transaction boundary.  This is intentionally after all other
            // validation and before any lane field is replaced.
            let mut committed_inventory = inventory.clone();
            committed_inventory.reconstruct_daily_closure(owner.consumer.soil_parameters())?;
            let mut prior = committed_inventory
                .material_event
                .as_deref()
                .map_or(&committed_inventory.initial, |event| {
                    &event.report.poststate
                });
            let packet = day_frame.native_ground_day_input.as_ref().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "qualified native hourly day packet",
                },
            )?;
            packet.validate_for_binding(&owner.binding, day_frame.day_index)?;
            let first = committed_inventory.receipts.first().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.receipts",
                },
            )?;
            let first_audit = &first.hydraulic_audit;
            for (hour, receipt) in committed_inventory.receipts.iter().enumerate() {
                let expected_interval_id = first
                    .request
                    .interval
                    .interval_id
                    .checked_add(u64::try_from(hour).map_err(|_| {
                        DirectRuntimeError::DirectDomainViolation {
                            field: "native_daily_inventory.receipt_identity",
                        }
                    })?)
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.receipt_identity",
                    })?;
                if &receipt.thermal_prestate != prior {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.receipt_chain",
                    });
                }
                if !native_static_hydraulic_references_match(first_audit, &receipt.hydraulic_audit)
                    || !native_audit_vectors_match_sources(&receipt.hydraulic_audit)
                    || receipt.hydraulic_audit.root_demand != packet.root_demand
                    || receipt.hydraulic_audit.wb14 != packet.wb14
                    || receipt.completed.rain != packet.rain_receipts[hour]
                    || receipt.completed.day_start_s.to_bits()
                        != packet.identity.start.as_seconds().to_bits()
                    || receipt.completed.day_end_s.to_bits()
                        != packet.identity.end.as_seconds().to_bits()
                    || receipt.request != receipt.completed.request
                    || receipt.request != packet.requests[hour]
                    || receipt.completed.source.source_id != packet.identity.source_id
                    || receipt.completed.source.tile_id != packet.identity.tile_id
                    || receipt.completed.source.day_index != day_frame.day_index
                    || usize::from(receipt.completed.hour_index) != hour
                    || receipt.request.interval.interval_id != expected_interval_id
                    || receipt.completed.lane_index != day_frame.lane_index
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_daily_inventory.receipt_identity",
                    });
                }
                let common_pair = is_v2
                    && committed_inventory.generic_cold_records[hour * 2..hour * 2 + 2]
                        .iter()
                        .any(|clock| clock.common_node().is_some());
                if common_pair {
                    for clock in &committed_inventory.generic_cold_records[hour * 2..hour * 2 + 2] {
                        if let Some(common) = clock.common_node() {
                            crate::native_ground::validate_common_node_owner_epoch(
                                common,
                                owner.consumer.soil_parameters(),
                            )
                            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                        }
                    }
                    Ok(())
                } else if is_v2 {
                    crate::native_ground::thermal_closure(
                        &receipt.thermal_prestate,
                        &receipt.completed.thermal.poststate,
                        owner.consumer.soil_parameters(),
                        &receipt.completed.thermal.receipt,
                    )
                } else {
                    crate::native_ground::closure(
                        &receipt.thermal_prestate,
                        &receipt.completed.thermal.poststate,
                        owner.consumer.soil_parameters(),
                        &receipt.completed.thermal.receipt,
                    )
                }
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                prior = &receipt.completed.transport.poststate;
            }
            if prior != &committed_inventory.final_state {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.final_transport_state",
                });
            }
            let final_request = &committed_inventory
                .receipts
                .last()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.final_receipt",
                })?
                .completed
                .request;
            if owner.consumer.last_identity().is_none_or(|cursor| {
                cursor.interval_id != final_request.interval.interval_id
                    || cursor.provider_id != final_request.interval.provider_id
                    || cursor.area_id != final_request.interval.area_id
            }) || owner.consumer.last_end_time_s().is_none_or(|end| {
                end.to_bits() != (final_request.start_time_s + final_request.duration_s).to_bits()
            }) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.final_cursor",
                });
            }
            // The native owner is the sole mutable M/W/I/H store.  Direct
            // layer references remain the qualified prior R0/FC0/UL0 inputs;
            // deriving a legacy layer state from final phases is forbidden.
            Some((committed_inventory.final_ws, Box::new(committed_inventory)))
        } else {
            None
        };
        if let Some((native_ws, committed_inventory)) = native_commit {
            // All fallible native validation completed above.  Do not enter
            // legacy reconciliation/publication/ET writers: native owner and
            // sealed Ws are the only committed mutable custody here.
            self.native_ground_owner
                .clone_from(&day_frame.native_ground_owner);
            self.native_daily_inventory = Some(committed_inventory);
            if let Some(owner) = self.native_ground_owner.as_mut() {
                owner.restart = None;
            }
            // A native day owns its shared biological calculation.  Carry the
            // selected post-growth state in the same all-or-nothing branch as
            // the native owner and sealed stress: returning before this write
            // would make the next day pair a new Ws with stale roots/LAI.
            if day_frame.perennial_growth_inputs.active_context.is_active() {
                *self.plant_growth_state = day_frame.perennial_growth.state_after;
            } else if day_frame.annual_growth_inputs.active_context.is_active() {
                *self.plant_growth_state = day_frame.annual_growth.state_after;
            }
            self.plant_water_stress = native_ws;
            return Ok(());
        }
        self.water = day_frame.water.clone();
        validate_nonnegative_direct_m(
            "lane_commit.storage_reconciled_m",
            day_frame.storage_reconciliation.storage_reconciled_m,
        )?;
        self.water.soil_water_m = day_frame.storage_reconciliation.storage_reconciled_m;
        self.transfer = day_frame.transfer.clone();
        self.publication = day_frame.publication.clone();
        self.erosion_downstream_operands = day_frame.erosion_downstream_operands.clone();
        let apply_coarse_frost_projection = !day_frame.winter_column.frost.has_runtime_state()
            && (day_frame.hydrology_projection.frost_depth_m > WB11_ZERO_THRESHOLD
                || day_frame.hydrology_projection.frozen_soil_water_m > WB11_ZERO_THRESHOLD);
        if !day_frame
            .evapotranspiration_compute
            .layer_state_after_root_uptake
            .is_empty()
        {
            self.subsurface_layers.clone_from(
                &day_frame
                    .evapotranspiration_compute
                    .layer_state_after_root_uptake,
            );
            if apply_coarse_frost_projection {
                apply_direct_frost_carry_projection(
                    &mut self.subsurface_layers,
                    day_frame.frost_layer_carry_projection.as_deref(),
                )?;
            }
        } else if !day_frame.subsurface_compute.layer_state_after.is_empty() {
            self.subsurface_layers
                .clone_from(&day_frame.subsurface_compute.layer_state_after);
            if apply_coarse_frost_projection {
                apply_direct_frost_carry_projection(
                    &mut self.subsurface_layers,
                    day_frame.frost_layer_carry_projection.as_deref(),
                )?;
            }
        } else if !day_frame.percolation.layer_state_after.is_empty() {
            self.subsurface_layers
                .clone_from(&day_frame.percolation.layer_state_after);
            if apply_coarse_frost_projection {
                apply_direct_frost_carry_projection(
                    &mut self.subsurface_layers,
                    day_frame.frost_layer_carry_projection.as_deref(),
                )?;
            }
        }
        self.evapotranspiration_stage_state = day_frame
            .evapotranspiration_surface
            .stage_state_after
            .map(Box::new);
        if day_frame.perennial_growth_inputs.active_context.is_active() {
            *self.plant_growth_state = day_frame.perennial_growth.state_after;
        } else if day_frame.annual_growth_inputs.active_context.is_active() {
            *self.plant_growth_state = day_frame.annual_growth.state_after;
        }
        self.plant_water_stress = day_frame.evapotranspiration_compute.water_stress;
        self.winter_column.clone_from(&day_frame.winter_column);
        self.snow_runtime_carry =
            direct_snow_runtime_carry_from_winter_state(&self.winter_column.snow)
                .or_else(|| day_frame.snow_runtime_carry.clone())
                .map(Box::new);
        self.frost_runtime_carry =
            direct_frost_runtime_carry_from_winter_state(&self.winter_column.frost)
                .or_else(|| day_frame.frost_runtime_carry.clone());
        self.native_ground_owner
            .clone_from(&day_frame.native_ground_owner);
        // SC-SED-001 1b-C: persist the erosion carry advanced in the day's
        // erosion span (`rfcum`/`daydis`/`ifrost`/rill width) to the lane.
        self.erosion_runtime_carry = day_frame.erosion_runtime_carry;
        // E.3: the day consumed (or dropped) this lane's inflow intake.
        self.erosion_inflow_intake = None;
        self.last_successful_pmet_day = day_frame
            .no_irs_pmet_cleanup_complete()
            .then_some(day_frame.day_index);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectErosionDailyConsumers {
    pub canopy_cover_fraction: f64,
    pub canopy_height_m: f64,
    pub interrill_cover_fraction: f64,
    pub rill_cover_fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectFrostDailyConsumers {
    pub residue_depth_m: f64,
    pub canopy_height_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectDayFrame {
    no_irs_context: Option<Box<no_irs_cap::NoIrsDayContext>>,
    pub identity: DirectRunIdentity,
    pub lane_index: usize,
    pub day_index: usize,
    pub upstream_area_ratio: f64,
    pub forcing: DirectDayForcing,
    pub interception_m: f64,
    pub water: DirectWaterState,
    pub transfer: DirectTransferBuffers,
    /// DC01: WB14 per-hour infiltration-excess profile (INV-RUNOFFPART-031),
    /// set at R4K, consumed by the downstream surface-transfer publication.
    pub wb14_hourly_excess_m: [f64; 24],
    /// Producer-timed current-law soil ingress, distinct from baseline fin.
    pub wb14_hourly_infiltration_m: Option<Box<[f64; 24]>>,
    pub wb14_hourly_depression_retention_m: Option<Box<[f64; 24]>>,
    /// SC-SED-001 1b-C: WB14 per-hour RAINFALL depth (m), the parallel of
    /// `wb14_hourly_excess_m`, set at R4K. Feeds the erosion `effint`
    /// (mean rainfall intensity over excess periods); unread until the
    /// Wave-1 seed is enabled.
    pub wb14_hourly_rainfall_m: [f64; 24],
    /// Optional SC-OUTPUT-WAT5-001 publication request and its isolated
    /// diagnostic ledger. Neither field participates in authoritative state.
    pub wat5_subhourly_requested: bool,
    pub wat5_subhourly_generation: Option<Box<DirectFiveMinuteGenerationEvent>>,
    /// SC-SED-001 1b-C: persistent erosion carry threaded from the lane,
    /// advanced in the erosion span, committed back at day end.
    pub erosion_runtime_carry: DirectErosionRuntimeCarry,
    /// E.3: the inter-OFE erosion inflow for THIS day (copied from the
    /// lane intake at day seeding; absent on OFE-1 / single-OFE lanes).
    pub erosion_inflow_intake: Option<Box<DirectErosionInflowIntake>>,
    /// ADR-0036 / INV-SED-013: the day's unit-normalized hourly runoff
    /// weights, set in the erosion span from the selected shape authority
    /// (default/off DC01 source weights, or D13 routed-hydrograph weights
    /// when explicitly selected). All-zero on no-runoff days.
    pub wave1_hourly_weights: [f64; 24],
    /// ADR-0036 / INV-SED-013: the per-hydraulically-active-hour Wave-1
    /// solve plan — `(hour, assembled continuity inputs)`. Empty on
    /// non-routed days; built in R7D8, consumed by the R7D6 solve.
    pub wave1_hourly_plan: Vec<(usize, DirectWave1ContinuityInputs)>,
    pub publication: DirectPublicationFrame,
    pub normalization_inputs: DirectNormalizationInputs,
    pub normalization: DirectNormalizationState,
    pub normalization_downstream_operands: DirectNormalizationDownstreamOperands,
    pub normalization_shadow_projection: Option<DirectNormalizationShadowProjection>,
    pub storage_bounds_inputs: DirectStorageBoundsInputs,
    pub storage_bounds: DirectStorageBoundsState,
    pub storage_bounds_downstream_operands: DirectStorageBoundsDownstreamOperands,
    pub storage_bounds_shadow_projection: Option<DirectStorageBoundsShadowProjection>,
    /// Shares the constructor allocation with the committed frame.
    pub decomposition_inputs: Box<DirectDecompositionInputs>,
    pub decomposition: DirectDecompositionState,
    pub decomposition_downstream_operands: DirectDecompositionDownstreamOperands,
    pub decomposition_shadow_projection: Option<DirectDecompositionShadowProjection>,
    pub residue_partition_inputs: DirectResiduePartitionInputs,
    pub residue_partition: DirectResiduePartitionState,
    pub residue_partition_downstream_operands: DirectResiduePartitionDownstreamOperands,
    pub residue_partition_shadow_projection: Option<DirectResiduePartitionShadowProjection>,
    pub annual_growth_inputs: DirectGrowthInputs,
    pub annual_growth: DirectGrowthState,
    pub annual_growth_downstream_operands: DirectGrowthDownstreamOperands,
    pub annual_growth_shadow_projection: Option<DirectGrowthShadowProjection>,
    pub perennial_growth_inputs: DirectGrowthInputs,
    pub perennial_growth: DirectGrowthState,
    pub perennial_growth_downstream_operands: DirectGrowthDownstreamOperands,
    pub perennial_growth_shadow_projection: Option<DirectGrowthShadowProjection>,
    pub input_accounting: DirectInputAccountingState,
    pub downstream_operands: DirectDownstreamOperands,
    pub shadow_projection: Option<DirectShadowProjection>,
    pub storage_input_inputs: DirectStorageInputInputs,
    pub liquid_input_inputs: DirectLiquidInputInputs,
    pub liquid_input: DirectLiquidInputState,
    pub liquid_input_downstream_operands: DirectLiquidInputDownstreamOperands,
    pub liquid_input_shadow_projection: Option<DirectLiquidInputShadowProjection>,
    pub runon_carry_inputs: DirectRunonCarryInputs,
    pub runon_carry: DirectRunonCarryState,
    pub runon_carry_downstream_operands: DirectRunonCarryDownstreamOperands,
    pub runon_carry_shadow_projection: Option<DirectRunonCarryShadowProjection>,
    pub infiltration_depression_inputs: DirectInfiltrationDepressionInputs,
    pub infiltration_depression: DirectInfiltrationDepressionState,
    pub infiltration_depression_downstream_operands: DirectInfiltrationDepressionDownstreamOperands,
    pub infiltration_depression_shadow_projection:
        Option<DirectInfiltrationDepressionShadowProjection>,
    pub saturation_addback_inputs: DirectSaturationAddbackInputs,
    pub saturation_addback: DirectSaturationAddbackState,
    pub saturation_addback_downstream_operands: DirectSaturationAddbackDownstreamOperands,
    pub saturation_addback_shadow_projection: Option<DirectSaturationAddbackShadowProjection>,
    pub runoff_partition_inputs: DirectRunoffPartitionInputs,
    pub runoff_partition: DirectRunoffPartitionState,
    pub runoff_downstream_operands: DirectRunoffDownstreamOperands,
    pub runoff_shadow_projection: Option<DirectRunoffShadowProjection>,
    pub peak_runoff: DirectPeakRunoffState,
    pub peak_runoff_downstream_operands: DirectPeakRunoffDownstreamOperands,
    pub peak_runoff_shadow_projection: Option<DirectPeakRunoffShadowProjection>,
    pub percolation_inputs: DirectPercolationInputs,
    pub percolation: DirectPercolationState,
    pub percolation_downstream_operands: DirectPercolationDownstreamOperands,
    pub percolation_shadow_projection: Option<DirectPercolationShadowProjection>,
    pub subsurface_compute_inputs: DirectSubsurfaceComputeInputs,
    pub subsurface_compute: DirectSubsurfaceComputeState,
    pub subsurface_compute_downstream_operands: DirectSubsurfaceComputeDownstreamOperands,
    pub subsurface_compute_shadow_projection: Option<Box<DirectSubsurfaceComputeShadowProjection>>,
    pub storage_input: DirectStorageInputState,
    pub storage_input_downstream_operands: DirectStorageInputDownstreamOperands,
    pub storage_input_shadow_projection: Option<DirectStorageInputShadowProjection>,
    pub deep_seepage_inputs: DirectDeepSeepageInputs,
    pub deep_seepage: DirectDeepSeepageState,
    pub deep_seepage_downstream_operands: DirectDeepSeepageDownstreamOperands,
    pub deep_seepage_shadow_projection: Option<DirectDeepSeepageShadowProjection>,
    pub subsurface_loss_inputs: DirectSubsurfaceLossInputs,
    pub subsurface_loss: DirectSubsurfaceLossState,
    pub subsurface_loss_downstream_operands: DirectSubsurfaceLossDownstreamOperands,
    pub subsurface_loss_shadow_projection: Option<DirectSubsurfaceLossShadowProjection>,
    pub evapotranspiration_compute_inputs: DirectEvapotranspirationComputeInputs,
    pub evapotranspiration_surface: DirectEvapotranspirationSurfaceState,
    pub evapotranspiration_surface_downstream_operands:
        DirectEvapotranspirationSurfaceDownstreamOperands,
    pub evapotranspiration_surface_shadow_projection:
        Option<DirectEvapotranspirationSurfaceShadowProjection>,
    pub evapotranspiration_compute: DirectEvapotranspirationComputeState,
    pub evapotranspiration_compute_downstream_operands:
        DirectEvapotranspirationComputeDownstreamOperands,
    pub evapotranspiration_compute_shadow_projection:
        Option<Box<DirectEvapotranspirationComputeShadowProjection>>,
    pub evapotranspiration_inputs: DirectEvapotranspirationInputs,
    pub evapotranspiration: DirectEvapotranspirationState,
    pub evapotranspiration_downstream_operands: DirectEvapotranspirationDownstreamOperands,
    pub evapotranspiration_shadow_projection: Option<DirectEvapotranspirationShadowProjection>,
    pub snow_coupling_inputs: DirectSnowCouplingInputs,
    pub snow_coupling: DirectSnowCouplingState,
    pub snow_coupling_downstream_operands: DirectSnowCouplingDownstreamOperands,
    pub snow_coupling_shadow_projection: Option<Box<DirectSnowCouplingShadowProjection>>,
    pub storage_reconciliation_inputs: DirectStorageReconciliationInputs,
    pub storage_reconciliation: DirectStorageReconciliationState,
    pub storage_downstream_operands: DirectStorageDownstreamOperands,
    pub storage_shadow_projection: Option<DirectStorageShadowProjection>,
    pub frost_storage_liquid_delta_m: Option<f64>,
    pub hydrology_projection_inputs: DirectHydrologyProjectionInputs,
    pub hydrology_projection: DirectHydrologyProjectionState,
    pub hydrology_projection_downstream_operands: DirectHydrologyProjectionDownstreamOperands,
    pub hydrology_projection_shadow_projection: Option<DirectHydrologyProjectionShadowProjection>,
    pub groundwater_output: DirectGroundwaterDayOutput,
    pub prior_erosion_downstream_operands: DirectErosionDownstreamOperands,
    pub upstream_erosion_downstream_operands: DirectErosionDownstreamOperands,
    pub erosion_inputs: DirectErosionInputs,
    pub erosion: DirectErosionState,
    pub erosion_downstream_operands: DirectErosionDownstreamOperands,
    pub erosion_shadow_projection: Option<DirectErosionShadowProjection>,
    /// Exact values read by the active erosion daily-state assembly.
    pub erosion_daily_consumers: Option<DirectErosionDailyConsumers>,
    /// Exact values read by the active frost thermal compute.
    pub frost_daily_consumers: Option<DirectFrostDailyConsumers>,
    pub frost_layer_carry_projection: Option<Vec<DirectFrostLayerCarryProjection>>,
    pub winter_column: Box<DirectWinterColumnState>,
    pub snow_runtime_carry: Option<DirectSnowRuntimeCarry>,
    pub frost_runtime_carry: Option<DirectFrostRuntimeCarry>,
    /// Candidate copy of the lane-owned native column.  Late Direct failure
    /// discards this copy with the rest of the day candidate.
    pub native_ground_owner: Option<Box<DirectNativeGroundOwner>>,
    /// Source-qualified hourly requests retained for the next executor join.
    pub native_ground_day_input: Option<Box<DirectNativeGroundHourlyDayInput>>,
    pub(crate) native_daily_inventory: Option<Box<DirectNativeDailyInventory>>,
    // Single-solve authority (WP-2): carried frost outcome consumed by
    // the R4W ingress step; None on non-winter days.
    pub winter_frost_outcome: Option<Box<crate::hydrology::DirectWinterFrostPartitionOutcome>>,
    pub water_ledger: DirectWaterLedgerState,
    pub ledger_downstream_operands: DirectLedgerDownstreamOperands,
    pub ledger_shadow_projection: Option<DirectLedgerShadowProjection>,
    /// D15A (rev 27): per-lane-day routed evidence when the opt-in active
    /// owner routes this lane-day; `None` on the default path and on
    /// zero-source active days.
    pub laned_active_routing: Option<Box<laned_active::DirectLanedActiveDayRouting>>,
}

impl DirectDayFrame {
    #[allow(clippy::too_many_lines)]
    pub fn seed(
        identity: DirectRunIdentity,
        lane_index: usize,
        day_index: usize,
    ) -> Result<Self, DirectRuntimeError> {
        Self::validate_seed_indices(identity, lane_index, day_index)?;
        DIRECT_AUDIT.record_day_frame_construction();

        Ok(Self {
            no_irs_context: None,
            identity,
            lane_index,
            day_index,
            upstream_area_ratio: 1.0,
            forcing: DirectDayForcing::zero(),
            interception_m: 0.0,
            water: DirectWaterState::zero(),
            transfer: DirectTransferBuffers::zero(),
            wb14_hourly_excess_m: [0.0; 24],
            wb14_hourly_infiltration_m: None,
            wb14_hourly_depression_retention_m: None,
            wb14_hourly_rainfall_m: [0.0; 24],
            wat5_subhourly_requested: false,
            wat5_subhourly_generation: None,
            erosion_runtime_carry: DirectErosionRuntimeCarry::inert(),
            erosion_inflow_intake: None,
            wave1_hourly_weights: [0.0; 24],
            wave1_hourly_plan: Vec::new(),
            publication: DirectPublicationFrame::empty(),
            normalization_inputs: DirectNormalizationInputs::zero(),
            normalization: DirectNormalizationState::zero(),
            normalization_downstream_operands: DirectNormalizationDownstreamOperands::zero(),
            normalization_shadow_projection: None,
            storage_bounds_inputs: DirectStorageBoundsInputs::zero(),
            storage_bounds: DirectStorageBoundsState::zero(),
            storage_bounds_downstream_operands: DirectStorageBoundsDownstreamOperands::zero(),
            storage_bounds_shadow_projection: None,
            decomposition_inputs: Box::new(DirectDecompositionInputs::zero()),
            decomposition: DirectDecompositionState::zero(),
            decomposition_downstream_operands: DirectDecompositionDownstreamOperands::zero(),
            decomposition_shadow_projection: None,
            residue_partition_inputs: DirectResiduePartitionInputs::zero(),
            residue_partition: DirectResiduePartitionState::zero(),
            residue_partition_downstream_operands: DirectResiduePartitionDownstreamOperands::zero(),
            residue_partition_shadow_projection: None,
            annual_growth_inputs: DirectGrowthInputs::zero(),
            annual_growth: DirectGrowthState::zero(),
            annual_growth_downstream_operands: DirectGrowthDownstreamOperands::zero(),
            annual_growth_shadow_projection: None,
            perennial_growth_inputs: DirectGrowthInputs::zero(),
            perennial_growth: DirectGrowthState::zero(),
            perennial_growth_downstream_operands: DirectGrowthDownstreamOperands::zero(),
            perennial_growth_shadow_projection: None,
            input_accounting: DirectInputAccountingState::zero(),
            downstream_operands: DirectDownstreamOperands::zero(),
            shadow_projection: None,
            storage_input_inputs: DirectStorageInputInputs::zero(),
            liquid_input_inputs: DirectLiquidInputInputs::zero(),
            liquid_input: DirectLiquidInputState::zero(),
            liquid_input_downstream_operands: DirectLiquidInputDownstreamOperands::zero(),
            liquid_input_shadow_projection: None,
            runon_carry_inputs: DirectRunonCarryInputs::zero(),
            runon_carry: DirectRunonCarryState::zero(),
            runon_carry_downstream_operands: DirectRunonCarryDownstreamOperands::zero(),
            runon_carry_shadow_projection: None,
            infiltration_depression_inputs: DirectInfiltrationDepressionInputs::zero(),
            infiltration_depression: DirectInfiltrationDepressionState::zero(),
            infiltration_depression_downstream_operands:
                DirectInfiltrationDepressionDownstreamOperands::zero(),
            infiltration_depression_shadow_projection: None,
            saturation_addback_inputs: DirectSaturationAddbackInputs::zero(),
            saturation_addback: DirectSaturationAddbackState::zero(),
            saturation_addback_downstream_operands: DirectSaturationAddbackDownstreamOperands::zero(
            ),
            saturation_addback_shadow_projection: None,
            runoff_partition_inputs: DirectRunoffPartitionInputs::zero(),
            runoff_partition: DirectRunoffPartitionState::zero(),
            runoff_downstream_operands: DirectRunoffDownstreamOperands::zero(),
            runoff_shadow_projection: None,
            peak_runoff: DirectPeakRunoffState::zero(),
            peak_runoff_downstream_operands: DirectPeakRunoffDownstreamOperands::zero(),
            peak_runoff_shadow_projection: None,
            percolation_inputs: DirectPercolationInputs::neutral(),
            percolation: DirectPercolationState::zero(),
            percolation_downstream_operands: DirectPercolationDownstreamOperands::zero(),
            percolation_shadow_projection: None,
            subsurface_compute_inputs: DirectSubsurfaceComputeInputs::neutral(),
            subsurface_compute: DirectSubsurfaceComputeState::zero(),
            subsurface_compute_downstream_operands: DirectSubsurfaceComputeDownstreamOperands::zero(
            ),
            subsurface_compute_shadow_projection: None,
            storage_input: DirectStorageInputState::zero(),
            storage_input_downstream_operands: DirectStorageInputDownstreamOperands::zero(),
            storage_input_shadow_projection: None,
            deep_seepage_inputs: DirectDeepSeepageInputs::zero(),
            deep_seepage: DirectDeepSeepageState::zero(),
            deep_seepage_downstream_operands: DirectDeepSeepageDownstreamOperands::zero(),
            deep_seepage_shadow_projection: None,
            subsurface_loss_inputs: DirectSubsurfaceLossInputs::zero(),
            subsurface_loss: DirectSubsurfaceLossState::zero(),
            subsurface_loss_downstream_operands: DirectSubsurfaceLossDownstreamOperands::zero(),
            subsurface_loss_shadow_projection: None,
            evapotranspiration_compute_inputs: DirectEvapotranspirationComputeInputs::zero(),
            evapotranspiration_surface: DirectEvapotranspirationSurfaceState::zero(),
            evapotranspiration_surface_downstream_operands:
                DirectEvapotranspirationSurfaceDownstreamOperands::zero(),
            evapotranspiration_surface_shadow_projection: None,
            evapotranspiration_compute: DirectEvapotranspirationComputeState::zero(),
            evapotranspiration_compute_downstream_operands:
                DirectEvapotranspirationComputeDownstreamOperands::zero(),
            evapotranspiration_compute_shadow_projection: None,
            evapotranspiration_inputs: DirectEvapotranspirationInputs::zero(),
            evapotranspiration: DirectEvapotranspirationState::zero(),
            evapotranspiration_downstream_operands:
                DirectEvapotranspirationDownstreamOperands::zero(),
            evapotranspiration_shadow_projection: None,
            snow_coupling_inputs: DirectSnowCouplingInputs::zero(),
            snow_coupling: DirectSnowCouplingState::zero(),
            snow_coupling_downstream_operands: DirectSnowCouplingDownstreamOperands::zero(),
            snow_coupling_shadow_projection: None,
            storage_reconciliation_inputs: DirectStorageReconciliationInputs::zero(),
            storage_reconciliation: DirectStorageReconciliationState::zero(),
            storage_downstream_operands: DirectStorageDownstreamOperands::zero(),
            storage_shadow_projection: None,
            frost_storage_liquid_delta_m: None,
            hydrology_projection_inputs: DirectHydrologyProjectionInputs::zero(),
            hydrology_projection: DirectHydrologyProjectionState::zero(),
            hydrology_projection_downstream_operands:
                DirectHydrologyProjectionDownstreamOperands::zero(),
            hydrology_projection_shadow_projection: None,
            groundwater_output: DirectGroundwaterDayOutput::zero(),
            prior_erosion_downstream_operands: DirectErosionDownstreamOperands::zero(),
            upstream_erosion_downstream_operands: DirectErosionDownstreamOperands::zero(),
            erosion_inputs: DirectErosionInputs::zero(),
            erosion: DirectErosionState::inactive(),
            erosion_downstream_operands: DirectErosionDownstreamOperands::zero(),
            erosion_shadow_projection: None,
            erosion_daily_consumers: None,
            frost_daily_consumers: None,
            frost_layer_carry_projection: None,
            winter_column: Box::new(DirectWinterColumnState::zero()),
            snow_runtime_carry: None,
            frost_runtime_carry: None,
            native_ground_owner: None,
            native_ground_day_input: None,
            native_daily_inventory: None,
            winter_frost_outcome: None,
            water_ledger: DirectWaterLedgerState::zero(),
            ledger_downstream_operands: DirectLedgerDownstreamOperands::zero(),
            ledger_shadow_projection: None,
            laned_active_routing: None,
        })
    }

    pub fn from_constructor_inputs(
        identity: DirectRunIdentity,
        lane_index: usize,
        day_index: usize,
        inputs: DirectDayConstructorInputs,
    ) -> Result<Self, DirectRuntimeError> {
        let mut frame = Self::seed(identity, lane_index, day_index)?;
        frame.apply_constructor_inputs(inputs)?;
        Ok(frame)
    }

    fn apply_constructor_inputs(
        &mut self,
        inputs: DirectDayConstructorInputs,
    ) -> Result<(), DirectRuntimeError> {
        validate_direct_day_constructor_inputs(&inputs)?;
        self.forcing = inputs.forcing;
        self.normalization_inputs = inputs.normalization_inputs;
        self.interception_m = inputs.interception_m;
        self.storage_bounds_inputs = inputs.storage_bounds_inputs;
        self.decomposition_inputs = inputs.decomposition_inputs;
        self.residue_partition_inputs = inputs.residue_partition_inputs;
        self.annual_growth_inputs = inputs.annual_growth_inputs;
        self.perennial_growth_inputs = inputs.perennial_growth_inputs;
        self.storage_input_inputs = inputs.storage_input_inputs;
        self.liquid_input_inputs = inputs.liquid_input_inputs;
        self.runon_carry_inputs = inputs.runon_carry_inputs;
        self.infiltration_depression_inputs = inputs.infiltration_depression_inputs;
        self.saturation_addback_inputs = inputs.saturation_addback_inputs;
        self.runoff_partition_inputs = inputs.runoff_partition_inputs;
        self.percolation_inputs = inputs.percolation_inputs;
        self.subsurface_compute_inputs = inputs.subsurface_compute_inputs;
        self.deep_seepage_inputs = inputs.deep_seepage_inputs;
        self.subsurface_loss_inputs = inputs.subsurface_loss_inputs;
        self.evapotranspiration_compute_inputs = inputs.evapotranspiration_compute_inputs;
        self.evapotranspiration_inputs = inputs.evapotranspiration_inputs;
        self.snow_coupling_inputs = inputs.snow_coupling_inputs;
        self.storage_reconciliation_inputs = inputs.storage_reconciliation_inputs;
        self.storage_reconciliation_inputs.interception_m = inputs.interception_m;
        self.frost_storage_liquid_delta_m = inputs.frost_storage_liquid_delta_m;
        self.winter_frost_outcome = inputs.winter_frost_outcome;
        self.hydrology_projection_inputs = inputs.hydrology_projection_inputs;
        self.erosion_inputs = inputs.erosion_inputs;
        self.frost_layer_carry_projection = inputs.frost_layer_carry_projection;
        if let Some(carry) = inputs.snow_runtime_carry.as_deref() {
            self.winter_column.snow = carry.clone().into();
        }
        self.snow_runtime_carry =
            direct_snow_runtime_carry_from_winter_state(&self.winter_column.snow)
                .or_else(|| inputs.snow_runtime_carry.map(|carry| *carry));
        if let Some(carry) = inputs.frost_runtime_carry.clone() {
            self.winter_column.frost = carry.into();
        }
        self.frost_runtime_carry =
            direct_frost_runtime_carry_from_winter_state(&self.winter_column.frost)
                .or(inputs.frost_runtime_carry);
        Ok(())
    }

    fn validate_seed_indices(
        identity: DirectRunIdentity,
        lane_index: usize,
        day_index: usize,
    ) -> Result<(), DirectRuntimeError> {
        if lane_index >= identity.lane_count {
            return Err(DirectRuntimeError::LaneIndexOutOfRange {
                lane_index,
                lane_count: identity.lane_count,
            });
        }
        if day_index >= identity.day_count {
            return Err(DirectRuntimeError::DayIndexOutOfRange {
                day_index,
                day_count: identity.day_count,
            });
        }
        Ok(())
    }

    pub fn phase_view(&mut self, phase: DirectPhaseKind) -> DirectPhaseView<'_> {
        DIRECT_AUDIT.record_phase_view_construction();
        DirectPhaseView {
            phase,
            water: &mut self.water,
            transfer: &mut self.transfer,
            publication: &mut self.publication,
        }
    }

    pub fn run_r3a_input_accounting_span(
        &mut self,
    ) -> Result<DirectPhaseSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        let phase_count = DIRECT_R3A_PHASE_SPAN_COUNT;
        let mut phase_entry_count = 0_u64;
        let mut direct_compute_count = 0_u64;
        let mut state_mutation_count = 0_u64;
        let mut downstream_operand_count = 0_u64;
        let mut shadow_projection_count = 0_u64;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.validate_r3a_input_accounting_domain()?;

        let raw_surface_transfer_m =
            sum_nonnegative_direct_m("transfer.surface_carry_m", &self.transfer.surface_carry_m)?;
        let raw_lateral_transfer_m =
            sum_nonnegative_direct_m("transfer.lateral_carry_m", &self.transfer.lateral_carry_m)?;
        let surface_transfer_m = scaled_direct_transfer_total_m(
            "input_accounting.surface_transfer_m",
            raw_surface_transfer_m,
            self.upstream_area_ratio,
        )?;
        let lateral_transfer_m = scaled_direct_transfer_total_m(
            "input_accounting.lateral_transfer_m",
            raw_lateral_transfer_m,
            self.upstream_area_ratio,
        )?;
        let transfer_input_m = surface_transfer_m
            + lateral_transfer_m
            + self.transfer.upstream_flow_m
            + self.transfer.subsurface_input_m;
        validate_finite("input_accounting.transfer_input_m", transfer_input_m)?;
        let total_accounted_input_m = self.forcing.precipitation_m + transfer_input_m;
        validate_finite(
            "input_accounting.total_accounted_input_m",
            total_accounted_input_m,
        )?;
        DIRECT_AUDIT.record_direct_compute_operation();
        direct_compute_count += 1;

        self.input_accounting = DirectInputAccountingState {
            precipitation_m: self.forcing.precipitation_m,
            surface_transfer_m,
            lateral_transfer_m,
            upstream_flow_m: self.transfer.upstream_flow_m,
            subsurface_input_m: self.transfer.subsurface_input_m,
            transfer_input_m,
            total_accounted_input_m,
        };
        DIRECT_AUDIT.record_direct_state_mutation();
        state_mutation_count += 1;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.downstream_operands = DirectDownstreamOperands::from(self.input_accounting);
        DIRECT_AUDIT.record_downstream_operand_production();
        downstream_operand_count += 1;

        let shadow_projection = DirectShadowProjection {
            lane_index: self.lane_index,
            day_index: self.day_index,
            precipitation_m: self.downstream_operands.precipitation_m,
            transfer_input_m: self.downstream_operands.transfer_input_m,
            total_accounted_input_m: self.downstream_operands.total_accounted_input_m,
        };
        self.shadow_projection = Some(shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();
        shadow_projection_count += 1;

        Ok(DirectPhaseSpanReport {
            phase_count,
            phase_entry_count,
            direct_compute_count,
            state_mutation_count,
            downstream_operand_count,
            shadow_projection_count,
            compatibility_edge_invocation_count: 0,
            shadow_projection,
        })
    }

    pub fn run_r3b_water_ledger_span(
        &mut self,
    ) -> Result<DirectLedgerSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        let phase_count = DIRECT_R3B_PHASE_SPAN_COUNT;
        let mut phase_entry_count = 0_u64;
        let mut direct_compute_count = 0_u64;
        let mut state_mutation_count = 0_u64;
        let mut downstream_operand_count = 0_u64;
        let mut shadow_projection_count = 0_u64;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.validate_r3b_water_ledger_domain()?;

        let direct_flux_m = sum_finite_direct_m(
            "water_ledger.direct_flux_m",
            &[
                self.water.infiltration_m,
                self.water.runoff_m,
                self.water.evapotranspiration_m,
                self.water.drainage_m,
                self.water.lateral_flow_m,
            ],
        )?;
        let publication_flux_m = sum_finite_direct_m(
            "water_ledger.publication_flux_m",
            &[
                self.publication.infiltration_m,
                self.publication.runoff_m,
                self.publication.evapotranspiration_m,
                self.publication.drainage_m,
                self.publication.lateral_flow_m,
            ],
        )?;
        let available_water_m =
            self.input_accounting.total_accounted_input_m + self.water.soil_water_m;
        validate_finite("water_ledger.available_water_m", available_water_m)?;
        let direct_publication_delta_m = direct_flux_m - publication_flux_m;
        validate_finite(
            "water_ledger.direct_publication_delta_m",
            direct_publication_delta_m,
        )?;
        let diagnostic_residual_m = available_water_m - direct_flux_m;
        validate_finite("water_ledger.diagnostic_residual_m", diagnostic_residual_m)?;
        DIRECT_AUDIT.record_direct_compute_operation();
        direct_compute_count += 1;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.water_ledger = DirectWaterLedgerState {
            total_accounted_input_m: self.input_accounting.total_accounted_input_m,
            soil_water_m: self.water.soil_water_m,
            available_water_m,
            direct_flux_m,
            publication_flux_m,
            direct_publication_delta_m,
            diagnostic_residual_m,
        };
        DIRECT_AUDIT.record_direct_state_mutation();
        state_mutation_count += 1;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.ledger_downstream_operands = DirectLedgerDownstreamOperands::from(self.water_ledger);
        DIRECT_AUDIT.record_downstream_operand_production();
        downstream_operand_count += 1;

        let ledger_shadow_projection = DirectLedgerShadowProjection {
            lane_index: self.lane_index,
            day_index: self.day_index,
            available_water_m: self.ledger_downstream_operands.available_water_m,
            direct_flux_m: self.ledger_downstream_operands.direct_flux_m,
            publication_flux_m: self.ledger_downstream_operands.publication_flux_m,
            direct_publication_delta_m: self.ledger_downstream_operands.direct_publication_delta_m,
            diagnostic_residual_m: self.ledger_downstream_operands.diagnostic_residual_m,
        };
        self.ledger_shadow_projection = Some(ledger_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();
        shadow_projection_count += 1;

        Ok(DirectLedgerSpanReport {
            phase_count,
            phase_entry_count,
            direct_compute_count,
            state_mutation_count,
            downstream_operand_count,
            shadow_projection_count,
            compatibility_edge_invocation_count: 0,
            ledger_shadow_projection,
        })
    }

    fn validate_r3a_input_accounting_domain(&self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m("forcing.precipitation_m", self.forcing.precipitation_m)?;
        validate_finite(
            "forcing.effective_temperature_c",
            self.forcing.effective_temperature_c,
        )?;
        validate_nonnegative_direct_m("water.soil_water_m", self.water.soil_water_m)?;
        validate_nonnegative_direct_m("water.infiltration_m", self.water.infiltration_m)?;
        validate_nonnegative_direct_m("water.runoff_m", self.water.runoff_m)?;
        validate_nonnegative_direct_m(
            "water.evapotranspiration_m",
            self.water.evapotranspiration_m,
        )?;
        validate_nonnegative_direct_m("water.drainage_m", self.water.drainage_m)?;
        validate_nonnegative_direct_m("water.lateral_flow_m", self.water.lateral_flow_m)?;
        validate_nonnegative_direct_m("transfer.upstream_flow_m", self.transfer.upstream_flow_m)?;
        validate_nonnegative_direct_m(
            "transfer.subsurface_input_m",
            self.transfer.subsurface_input_m,
        )?;
        validate_nonnegative_direct_m("publication.runoff_m", self.publication.runoff_m)?;
        validate_nonnegative_direct_m(
            "publication.infiltration_m",
            self.publication.infiltration_m,
        )?;
        validate_nonnegative_direct_m(
            "publication.evapotranspiration_m",
            self.publication.evapotranspiration_m,
        )?;
        validate_nonnegative_direct_m("publication.drainage_m", self.publication.drainage_m)?;
        validate_nonnegative_direct_m(
            "publication.lateral_flow_m",
            self.publication.lateral_flow_m,
        )?;
        Ok(())
    }

    fn validate_r3b_water_ledger_domain(&self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m(
            "input_accounting.total_accounted_input_m",
            self.input_accounting.total_accounted_input_m,
        )?;
        validate_nonnegative_direct_m("water.soil_water_m", self.water.soil_water_m)?;
        validate_nonnegative_direct_m("water.infiltration_m", self.water.infiltration_m)?;
        validate_nonnegative_direct_m("water.runoff_m", self.water.runoff_m)?;
        validate_nonnegative_direct_m(
            "water.evapotranspiration_m",
            self.water.evapotranspiration_m,
        )?;
        validate_nonnegative_direct_m("water.drainage_m", self.water.drainage_m)?;
        validate_nonnegative_direct_m("water.lateral_flow_m", self.water.lateral_flow_m)?;
        validate_nonnegative_direct_m("publication.runoff_m", self.publication.runoff_m)?;
        validate_nonnegative_direct_m(
            "publication.infiltration_m",
            self.publication.infiltration_m,
        )?;
        validate_nonnegative_direct_m(
            "publication.evapotranspiration_m",
            self.publication.evapotranspiration_m,
        )?;
        validate_nonnegative_direct_m("publication.drainage_m", self.publication.drainage_m)?;
        validate_nonnegative_direct_m(
            "publication.lateral_flow_m",
            self.publication.lateral_flow_m,
        )?;
        Ok(())
    }
}

fn validate_direct_run_constructor_inputs(
    inputs: &DirectRunConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    if inputs.identity.lane_count == 0 {
        return Err(DirectRuntimeError::InvalidLaneCount {
            lane_count: inputs.identity.lane_count,
        });
    }
    if inputs.identity.day_count == 0 {
        return Err(DirectRuntimeError::InvalidDayCount {
            day_count: inputs.identity.day_count,
        });
    }
    if inputs.lanes.len() != inputs.identity.lane_count {
        return Err(DirectRuntimeError::FrameLaneCountMismatch {
            identity_lane_count: inputs.identity.lane_count,
            actual_lane_count: inputs.lanes.len(),
        });
    }

    for (lane_index, lane) in inputs.lanes.iter().enumerate() {
        validate_direct_lane_constructor_inputs(inputs.identity, lane_index, lane)?;
    }
    validate_direct_constructor_topology(&inputs.lanes)
}

fn validate_direct_lane_constructor_inputs(
    identity: DirectRunIdentity,
    lane_index: usize,
    inputs: &DirectLaneConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    let expected_lane_id = u32::try_from(lane_index + 1)
        .map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?;
    if inputs.lane_id != expected_lane_id {
        return Err(DirectRuntimeError::InvalidLaneTopology {
            lane_index,
            lane_id: inputs.lane_id,
            upstream_lane_id: inputs.upstream_lane_id,
            downstream_lane_id: inputs.downstream_lane_id,
        });
    }
    validate_positive_direct("constructor.area_m2", inputs.area_m2)?;
    validate_nonnegative_direct_m(
        "constructor.upstream_area_ratio",
        inputs.upstream_area_ratio,
    )?;
    validate_positive_direct(
        "constructor.runoff_publication_q_scale",
        inputs.runoff_publication_q_scale,
    )?;
    validate_positive_direct(
        "constructor.runoff_publication_qofe_scale",
        inputs.runoff_publication_qofe_scale,
    )?;
    validate_positive_direct(
        "constructor.runoff_publication_efflen_m",
        inputs.runoff_publication_efflen_m,
    )?;
    validate_positive_direct(
        "constructor.runoff_publication_cumulative_length_m",
        inputs.runoff_publication_cumulative_length_m,
    )?;
    validate_positive_direct(
        "constructor.runoff_publication_ofe_length_m",
        inputs.runoff_publication_ofe_length_m,
    )?;
    validate_direct_water_state(&inputs.water)?;
    validate_direct_transfer_buffers(&inputs.transfer)?;
    validate_direct_publication_frame(&inputs.publication)?;
    for layer in &inputs.subsurface_layers {
        validate_direct_subsurface_layer(layer)?;
    }
    if let Some(stage) = inputs.evapotranspiration_stage_state.as_deref().copied() {
        validate_direct_evapotranspiration_stage(stage)?;
    }
    validate_direct_growth_state_surface(
        "constructor.plant_growth_state",
        *inputs.plant_growth_state,
    )?;
    validate_unit_interval("constructor.plant_water_stress", inputs.plant_water_stress)?;
    validate_direct_snow_lane_state("constructor.winter_column.snow", &inputs.winter_column.snow)?;
    if let Some(carry) = &inputs.snow_runtime_carry {
        validate_direct_snow_runtime_carry(carry)?;
    }
    if !(inputs.day_inputs.is_empty() || inputs.day_inputs.len() == identity.day_count) {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "constructor.day_inputs",
        });
    }
    for day_inputs in &inputs.day_inputs {
        validate_direct_day_constructor_inputs(day_inputs)?;
    }
    Ok(())
}

fn validate_direct_constructor_topology(
    lanes: &[DirectLaneConstructorInputs],
) -> Result<(), DirectRuntimeError> {
    let lane_count_u32 =
        u32::try_from(lanes.len()).map_err(|_| DirectRuntimeError::LaneIdOverflow {
            lane_index: lanes.len(),
        })?;
    let mut outlet_count = 0_usize;

    for (lane_index, lane) in lanes.iter().enumerate() {
        if lane.upstream_lane_id > lane_count_u32 || lane.downstream_lane_id > lane_count_u32 {
            return Err(DirectRuntimeError::InvalidLaneTopology {
                lane_index,
                lane_id: lane.lane_id,
                upstream_lane_id: lane.upstream_lane_id,
                downstream_lane_id: lane.downstream_lane_id,
            });
        }
        if lane.downstream_lane_id == 0 {
            outlet_count += 1;
        }
        if lane.upstream_lane_id != 0 {
            let upstream_index = (lane.upstream_lane_id - 1) as usize;
            if lanes[upstream_index].downstream_lane_id != lane.lane_id {
                return Err(DirectRuntimeError::InvalidLaneTopology {
                    lane_index,
                    lane_id: lane.lane_id,
                    upstream_lane_id: lane.upstream_lane_id,
                    downstream_lane_id: lane.downstream_lane_id,
                });
            }
        }
        if lane.downstream_lane_id != 0 {
            let downstream_index = (lane.downstream_lane_id - 1) as usize;
            if lanes[downstream_index].upstream_lane_id != lane.lane_id {
                return Err(DirectRuntimeError::InvalidLaneTopology {
                    lane_index,
                    lane_id: lane.lane_id,
                    upstream_lane_id: lane.upstream_lane_id,
                    downstream_lane_id: lane.downstream_lane_id,
                });
            }
        }
    }

    if outlet_count == 1 {
        Ok(())
    } else {
        Err(DirectRuntimeError::InvalidLaneOutletCount { outlet_count })
    }
}

fn validate_direct_day_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    validate_direct_day_forcing_constructor_inputs(inputs)?;
    validate_direct_day_runoff_constructor_inputs(inputs)?;
    validate_direct_day_storage_constructor_inputs(inputs)?;
    validate_direct_day_projection_constructor_inputs(inputs)?;
    validate_direct_evapotranspiration_compute_inputs(&inputs.evapotranspiration_compute_inputs)?;
    validate_direct_day_layer_constructor_inputs(inputs)?;
    validate_direct_frost_constructor_inputs(inputs)?;
    Ok(())
}

fn validate_direct_day_forcing_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m(
        "constructor.forcing.precipitation_m",
        inputs.forcing.precipitation_m,
    )?;
    validate_finite(
        "constructor.forcing.effective_temperature_c",
        inputs.forcing.effective_temperature_c,
    )?;
    validate_nonnegative_direct_m("constructor.interception_m", inputs.interception_m)?;
    validate_nonnegative_direct_m(
        "constructor.normalization.precipitation_m",
        inputs.normalization_inputs.precipitation_m,
    )?;
    validate_finite(
        "constructor.normalization.effective_temperature_c",
        inputs.normalization_inputs.effective_temperature_c,
    )?;
    validate_nonnegative_direct_m(
        "constructor.storage_bounds.closure_tolerance_m",
        inputs.storage_bounds_inputs.closure_tolerance_m,
    )?;
    Ok(())
}

fn validate_direct_day_runoff_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    if let Some(precip_input_handoff_m) = inputs.storage_input_inputs.precip_input_handoff_m {
        validate_nonnegative_direct_m(
            "constructor.storage_input.precip_input_handoff_m",
            precip_input_handoff_m,
        )?;
    }
    validate_nonnegative_direct_m(
        "constructor.liquid_input_handoff_m",
        inputs.liquid_input_inputs.liquid_input_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.runon.surface_runon_handoff_m",
        inputs.runon_carry_inputs.surface_runon_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.runon.subsurface_carry_handoff_m",
        inputs.runon_carry_inputs.subsurface_carry_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.runoff.liquid_input_m",
        inputs.runoff_partition_inputs.liquid_input_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.percolation.soil_water_initial_m",
        inputs.percolation_inputs.soil_water_initial_m,
    )?;
    Ok(())
}

fn validate_direct_day_storage_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m(
        "constructor.deep_seepage_handoff_m",
        inputs.deep_seepage_inputs.deep_seepage_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.subsurface_loss_handoff_m",
        inputs.subsurface_loss_inputs.subsurface_loss_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.evapotranspiration_handoff_m",
        inputs
            .evapotranspiration_inputs
            .evapotranspiration_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.snow_coupling_handoff_m",
        inputs.snow_coupling_inputs.snow_coupling_handoff_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.storage_reconciliation.closure_tolerance_m",
        inputs.storage_reconciliation_inputs.closure_tolerance_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.storage_reconciliation.interception_m",
        inputs.storage_reconciliation_inputs.interception_m,
    )?;
    validate_finite(
        "constructor.storage_reconciliation.frost_liquid_delta_m",
        inputs.storage_reconciliation_inputs.frost_liquid_delta_m,
    )?;
    validate_optional_finite_direct_m(
        "constructor.frost_storage_liquid_delta_m",
        inputs.frost_storage_liquid_delta_m,
    )?;
    Ok(())
}

fn validate_direct_day_projection_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m(
        "constructor.hydrology_projection.aggregate_storage_tolerance_m",
        inputs
            .hydrology_projection_inputs
            .aggregate_storage_tolerance_m,
    )?;
    validate_optional_nonnegative_direct_m(
        "constructor.hydrology_projection.profile_depth_m",
        inputs.hydrology_projection_inputs.profile_depth_m,
    )?;
    Ok(())
}

fn validate_direct_day_layer_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    for layer in &inputs.percolation_inputs.layers {
        validate_direct_subsurface_layer(layer)?;
    }
    for layer in &inputs.subsurface_compute_inputs.layers {
        validate_direct_subsurface_layer_inputs(layer)?;
    }
    Ok(())
}

fn validate_direct_frost_constructor_inputs(
    inputs: &DirectDayConstructorInputs,
) -> Result<(), DirectRuntimeError> {
    if let Some(projection) = &inputs.frost_layer_carry_projection {
        for projection in projection {
            validate_positive_direct(
                "constructor.frost_layer_carry_projection.fine_layer_thickness_m",
                projection.fine_layer_thickness_m,
            )?;
            if projection.fine_layer_count == 0 {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "constructor.frost_layer_carry_projection.fine_layer_count",
                });
            }
        }
    }
    if let Some(carry) = &inputs.frost_runtime_carry {
        validate_direct_frost_runtime_carry(carry)?;
    }
    if let Some(carry) = &inputs.snow_runtime_carry {
        validate_direct_snow_runtime_carry(carry)?;
    }
    Ok(())
}

fn validate_direct_snow_runtime_carry(
    carry: &DirectSnowRuntimeCarry,
) -> Result<(), DirectRuntimeError> {
    validate_direct_snow_lane_state("constructor.snow_runtime_carry", &carry.clone().into())
}

fn validate_direct_snow_lane_state(
    prefix: &'static str,
    state: &DirectSnowLaneState,
) -> Result<(), DirectRuntimeError> {
    for (field, value) in [
        ("runtime_swe_m", state.runtime_swe_m),
        ("runtime_depth_m", state.runtime_depth_m),
        ("runtime_density_kg_m3", state.runtime_density_kg_m3),
        ("runtime_settle_day_count", state.runtime_settle_day_count),
        ("coe_boundary_depth_m", state.coe_boundary_depth_m),
        (
            "coe_boundary_density_kg_m3",
            state.coe_boundary_density_kg_m3,
        ),
        (
            "coe_boundary_settle_day_count",
            state.coe_boundary_settle_day_count,
        ),
        ("liquid_water_retained_m", state.liquid_water_retained_m),
    ] {
        validate_nonnegative_direct_m(direct_snow_lane_validation_field(prefix, field), value)?;
    }
    if state.runtime_density_kg_m3 > 522.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: direct_snow_lane_validation_field(prefix, "runtime_density_kg_m3"),
        });
    }
    if state.coe_boundary_density_kg_m3 > 522.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: direct_snow_lane_validation_field(prefix, "coe_boundary_density_kg_m3"),
        });
    }
    if let Some(snow_albedo_state) = state.snow_albedo_state {
        snow_albedo_state
            .validate()
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: direct_snow_lane_validation_field(prefix, "snow_albedo_state"),
            })?;
    }
    validate_direct_snow_layers(prefix, state)?;
    Ok(())
}

fn validate_direct_snow_layers(
    prefix: &'static str,
    state: &DirectSnowLaneState,
) -> Result<(), DirectRuntimeError> {
    const LAYER_CLOSURE_TOLERANCE_M: f64 = 1.0e-9;

    if state.layers.is_empty() {
        return Ok(());
    }

    let mut layer_swe_sum_m = 0.0;
    let mut layer_depth_sum_m = 0.0;
    for layer in &state.layers {
        for (field, value) in [
            ("layers.mass_swe_m", layer.mass_swe_m),
            ("layers.thickness_m", layer.thickness_m),
            ("layers.density_kg_m3", layer.density_kg_m3),
            ("layers.settle_day_count", layer.settle_day_count),
        ] {
            validate_nonnegative_direct_m(direct_snow_lane_validation_field(prefix, field), value)?;
        }
        if layer.density_kg_m3 > 522.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: direct_snow_lane_validation_field(prefix, "layers.density_kg_m3"),
            });
        }
        layer_swe_sum_m += layer.mass_swe_m;
        layer_depth_sum_m += layer.thickness_m;
    }

    if (layer_swe_sum_m - state.runtime_swe_m).abs() > LAYER_CLOSURE_TOLERANCE_M {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: direct_snow_lane_validation_field(prefix, "layers.mass_swe_m"),
        });
    }
    if (layer_depth_sum_m - state.runtime_depth_m).abs() > LAYER_CLOSURE_TOLERANCE_M {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: direct_snow_lane_validation_field(prefix, "layers.thickness_m"),
        });
    }
    if state.runtime_swe_m <= LAYER_CLOSURE_TOLERANCE_M
        || state.runtime_depth_m <= LAYER_CLOSURE_TOLERANCE_M
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: direct_snow_lane_validation_field(prefix, "layers"),
        });
    }
    Ok(())
}

fn direct_snow_lane_validation_field(prefix: &'static str, field: &'static str) -> &'static str {
    match (prefix, field) {
        ("constructor.winter_column.snow", "runtime_swe_m") => {
            "constructor.winter_column.snow.runtime_swe_m"
        }
        ("constructor.winter_column.snow", "runtime_depth_m") => {
            "constructor.winter_column.snow.runtime_depth_m"
        }
        ("constructor.winter_column.snow", "runtime_density_kg_m3") => {
            "constructor.winter_column.snow.runtime_density_kg_m3"
        }
        ("constructor.winter_column.snow", "runtime_settle_day_count") => {
            "constructor.winter_column.snow.runtime_settle_day_count"
        }
        ("constructor.winter_column.snow", "coe_boundary_depth_m") => {
            "constructor.winter_column.snow.coe_boundary_depth_m"
        }
        ("constructor.winter_column.snow", "coe_boundary_density_kg_m3") => {
            "constructor.winter_column.snow.coe_boundary_density_kg_m3"
        }
        ("constructor.winter_column.snow", "coe_boundary_settle_day_count") => {
            "constructor.winter_column.snow.coe_boundary_settle_day_count"
        }
        ("constructor.winter_column.snow", "snow_albedo_state") => {
            "constructor.winter_column.snow.snow_albedo_state"
        }
        ("constructor.snow_runtime_carry", "runtime_swe_m") => {
            "constructor.snow_runtime_carry.runtime_swe_m"
        }
        ("constructor.snow_runtime_carry", "runtime_depth_m") => {
            "constructor.snow_runtime_carry.runtime_depth_m"
        }
        ("constructor.snow_runtime_carry", "runtime_density_kg_m3") => {
            "constructor.snow_runtime_carry.runtime_density_kg_m3"
        }
        ("constructor.snow_runtime_carry", "runtime_settle_day_count") => {
            "constructor.snow_runtime_carry.runtime_settle_day_count"
        }
        ("constructor.snow_runtime_carry", "coe_boundary_depth_m") => {
            "constructor.snow_runtime_carry.coe_boundary_depth_m"
        }
        ("constructor.snow_runtime_carry", "coe_boundary_density_kg_m3") => {
            "constructor.snow_runtime_carry.coe_boundary_density_kg_m3"
        }
        ("constructor.snow_runtime_carry", "coe_boundary_settle_day_count") => {
            "constructor.snow_runtime_carry.coe_boundary_settle_day_count"
        }
        ("constructor.snow_runtime_carry", "snow_albedo_state") => {
            "constructor.snow_runtime_carry.snow_albedo_state"
        }
        _ => "constructor.snow_lane_state",
    }
}

fn validate_direct_frost_runtime_carry(
    carry: &DirectFrostRuntimeCarry,
) -> Result<(), DirectRuntimeError> {
    validate_direct_frost_runtime_scalar_carry(carry)?;
    validate_direct_frost_runtime_layer_shadows(carry)?;
    validate_direct_frost_runtime_fine_layers(carry)
}

fn validate_direct_frost_runtime_scalar_carry(
    carry: &DirectFrostRuntimeCarry,
) -> Result<(), DirectRuntimeError> {
    for (field, value) in [
        ("constructor.frost_runtime_carry.dfrost_m", carry.dfrost_m),
        ("constructor.frost_runtime_carry.dthaw_m", carry.dthaw_m),
        ("constructor.frost_runtime_carry.nft", carry.nft),
        ("constructor.frost_runtime_carry.ws_frz_m", carry.ws_frz_m),
        (
            "constructor.frost_runtime_carry.infcap_frz_m_s",
            carry.infcap_frz_m_s,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_soil_water_before_m",
            carry.frwatc_soil_water_before_m,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_soil_water_after_m",
            carry.frwatc_soil_water_after_m,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_frozen_water_before_m",
            carry.frwatc_frozen_water_before_m,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_frozen_water_after_m",
            carry.frwatc_frozen_water_after_m,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_freeze_debit_m",
            carry.frwatc_freeze_debit_m,
        ),
        (
            "constructor.frost_runtime_carry.frwatc_thaw_credit_m",
            carry.frwatc_thaw_credit_m,
        ),
        ("constructor.frost_runtime_carry.frdp_m", carry.frdp_m),
        ("constructor.frost_runtime_carry.thdp_m", carry.thdp_m),
        ("constructor.frost_runtime_carry.tfrdp_m", carry.tfrdp_m),
        ("constructor.frost_runtime_carry.tthawd_m", carry.tthawd_m),
        (
            "constructor.frost_runtime_carry.fgthwd_flag",
            carry.fgthwd_flag,
        ),
        (
            "constructor.frost_runtime_carry.total_fine_layer_count",
            carry.total_fine_layer_count,
        ),
        (
            "constructor.frost_runtime_carry.conductivity_tilled_w_m_k",
            carry.conductivity_tilled_w_m_k,
        ),
        (
            "constructor.frost_runtime_carry.conductivity_untilled_w_m_k",
            carry.conductivity_untilled_w_m_k,
        ),
        (
            "constructor.frost_runtime_carry.conductivity_residue_w_m_k",
            carry.conductivity_residue_w_m_k,
        ),
        (
            "constructor.frost_runtime_carry.shadow_total_water_before_m",
            carry.shadow_total_water_before_m,
        ),
        (
            "constructor.frost_runtime_carry.shadow_total_water_after_m",
            carry.shadow_total_water_after_m,
        ),
        ("constructor.frost_runtime_carry.watpdg_m", carry.watpdg_m),
        ("constructor.frost_runtime_carry.watbtm_m", carry.watbtm_m),
    ] {
        validate_nonnegative_direct_m(field, value)?;
    }
    for (field, value) in [
        (
            "constructor.frost_runtime_carry.frwatc_net_liquid_delta_m",
            carry.frwatc_net_liquid_delta_m,
        ),
        (
            "constructor.frost_runtime_carry.shadow_wb_delta_m",
            carry.shadow_wb_delta_m,
        ),
        (
            "constructor.frost_runtime_carry.shadow_frwatc_residual_m",
            carry.shadow_frwatc_residual_m,
        ),
    ] {
        validate_finite(field, value)?;
    }
    Ok(())
}

fn validate_direct_frost_runtime_layer_shadows(
    carry: &DirectFrostRuntimeCarry,
) -> Result<(), DirectRuntimeError> {
    for layer in &carry.layer_shadows {
        if layer.layer_index == 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "constructor.frost_runtime_carry.layer_shadow.layer_index",
            });
        }
        for (field, value) in [
            (
                "constructor.frost_runtime_carry.layer_shadow.st_m",
                layer.st_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.soil_water_m",
                layer.soil_water_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.frozen_depth_m",
                layer.frozen_depth_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.frozen_water_m",
                layer.frozen_water_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.soilf_m",
                layer.soilf_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.yst_m",
                layer.yst_m,
            ),
            (
                "constructor.frost_runtime_carry.layer_shadow.nwfrzz_m",
                layer.nwfrzz_m,
            ),
        ] {
            validate_nonnegative_direct_m(field, value)?;
        }
    }
    Ok(())
}

fn validate_direct_frost_runtime_fine_layers(
    carry: &DirectFrostRuntimeCarry,
) -> Result<(), DirectRuntimeError> {
    for fine in &carry.fine_layers {
        if fine.layer_index == 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "constructor.frost_runtime_carry.fine_layer.layer_index",
            });
        }
        if fine.fine_index == 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "constructor.frost_runtime_carry.fine_layer.fine_index",
            });
        }
        for (field, value) in [
            (
                "constructor.frost_runtime_carry.fine_layer.fgfrst",
                fine.fgfrst,
            ),
            (
                "constructor.frost_runtime_carry.fine_layer.slfsd_m",
                fine.slfsd_m,
            ),
            (
                "constructor.frost_runtime_carry.fine_layer.slsic_m",
                fine.slsic_m,
            ),
            (
                "constructor.frost_runtime_carry.fine_layer.slsw_theta",
                fine.slsw_theta,
            ),
            (
                "constructor.frost_runtime_carry.fine_layer.sltime_s",
                fine.sltime_s,
            ),
        ] {
            validate_nonnegative_direct_m(field, value)?;
        }
    }
    Ok(())
}

fn validate_direct_evapotranspiration_compute_inputs(
    inputs: &DirectEvapotranspirationComputeInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("constructor.et.et_demand_m", inputs.et_demand_m)?;
    validate_nonnegative_direct_m("constructor.et.leaf_area_index", inputs.leaf_area_index)?;
    validate_nonnegative_direct_m("constructor.et.canopy_height_m", inputs.canopy_height_m)?;
    validate_unit_interval(
        "constructor.et.canopy_cover_fraction",
        inputs.canopy_cover_fraction,
    )?;
    validate_nonnegative_direct_m(
        "constructor.et.residue_interception_m",
        inputs.residue_interception_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.et.same_pass_infiltration_m",
        inputs.same_pass_infiltration_m,
    )?;
    if let Some(fin) = inputs.baseline_fin {
        validate_finite("constructor.et.baseline_fin", fin.metres())?;
    }
    validate_nonnegative_direct_m("constructor.et.root_depth_m", inputs.root_depth_m)?;
    validate_finite("constructor.et.plant_tolerance", inputs.plant_tolerance)?;
    if let Some(stage) = inputs.stage_state {
        validate_direct_evapotranspiration_stage(stage)?;
    }
    if let Some(pmet) = inputs.pmet {
        validate_nonnegative_direct_m(
            "constructor.pmet.soil_evaporation_m",
            pmet.soil_evaporation_m,
        )?;
        validate_nonnegative_direct_m(
            "constructor.pmet.plant_transpiration_m",
            pmet.plant_transpiration_m,
        )?;
        validate_nonnegative_direct_m(
            "constructor.pmet.soil_evaporation_storage_return_m",
            pmet.soil_evaporation_storage_return_m,
        )?;
    }
    Ok(())
}

fn validate_direct_growth_state_surface(
    field_root: &'static str,
    inputs: DirectGrowthStateSurface,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m(field_root, inputs.sumgdd)?;
    validate_nonnegative_direct_m(field_root, inputs.live_biomass_kg_m2)?;
    validate_nonnegative_direct_m(field_root, inputs.interception_live_biomass_kg_m2)?;
    validate_unit_interval(field_root, inputs.canopy_cover_fraction)?;
    validate_nonnegative_direct_m(field_root, inputs.leaf_area_index)?;
    validate_nonnegative_direct_m(field_root, inputs.root_mass_kg_m2)?;
    validate_nonnegative_direct_m(field_root, inputs.root_depth_m)?;
    validate_unit_interval(field_root, inputs.harvest_index)
}

fn validate_direct_water_state(inputs: &DirectWaterState) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("constructor.water.soil_water_m", inputs.soil_water_m)?;
    validate_nonnegative_direct_m("constructor.water.infiltration_m", inputs.infiltration_m)?;
    validate_nonnegative_direct_m("constructor.water.runoff_m", inputs.runoff_m)?;
    validate_nonnegative_direct_m(
        "constructor.water.evapotranspiration_m",
        inputs.evapotranspiration_m,
    )?;
    validate_nonnegative_direct_m("constructor.water.drainage_m", inputs.drainage_m)?;
    validate_nonnegative_direct_m("constructor.water.lateral_flow_m", inputs.lateral_flow_m)
}

fn validate_direct_transfer_buffers(
    inputs: &DirectTransferBuffers,
) -> Result<(), DirectRuntimeError> {
    let _ = sum_nonnegative_direct_m(
        "constructor.transfer.surface_carry_m",
        &inputs.surface_carry_m,
    )?;
    let _ = sum_nonnegative_direct_m(
        "constructor.transfer.lateral_carry_m",
        &inputs.lateral_carry_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.transfer.upstream_flow_m",
        inputs.upstream_flow_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.transfer.subsurface_input_m",
        inputs.subsurface_input_m,
    )
}

fn validate_direct_publication_frame(
    inputs: &DirectPublicationFrame,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("constructor.publication.runoff_m", inputs.runoff_m)?;
    validate_nonnegative_direct_m(
        "constructor.publication.infiltration_m",
        inputs.infiltration_m,
    )?;
    validate_nonnegative_direct_m(
        "constructor.publication.evapotranspiration_m",
        inputs.evapotranspiration_m,
    )?;
    validate_nonnegative_direct_m("constructor.publication.drainage_m", inputs.drainage_m)?;
    validate_nonnegative_direct_m(
        "constructor.publication.lateral_flow_m",
        inputs.lateral_flow_m,
    )
}

fn validate_direct_subsurface_layer(
    layer: &DirectSubsurfaceLayerState,
) -> Result<(), DirectRuntimeError> {
    validate_direct_subsurface_layer_inputs(&DirectSubsurfaceLayerInputs::from(layer.clone()))
}

fn validate_direct_subsurface_layer_inputs(
    layer: &DirectSubsurfaceLayerInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("constructor.layer.theta_m", layer.theta_m)?;
    validate_nonnegative_direct_m("constructor.layer.field_capacity_m", layer.field_capacity_m)?;
    validate_nonnegative_direct_m("constructor.layer.upper_limit_m", layer.upper_limit_m)?;
    validate_nonnegative_direct_m("constructor.layer.conductivity_m_s", layer.conductivity_m_s)?;
    validate_positive_direct("constructor.layer.depth_m", layer.depth_m)?;
    validate_finite("constructor.layer.residual_theta", layer.residual_theta)?;
    validate_nonnegative_direct_m("constructor.layer.frozen_depth_m", layer.frozen_depth_m)?;
    validate_nonnegative_direct_m("constructor.layer.frozen_water_m", layer.frozen_water_m)?;
    validate_unit_interval("constructor.layer.porosity", layer.porosity)?;
    validate_unit_interval(
        "constructor.layer.field_capacity_theta",
        layer.field_capacity_theta,
    )?;
    validate_finite("constructor.layer.coca", layer.coca)?;
    validate_nonnegative_direct_m(
        "constructor.layer.lateral_conductivity_m_s",
        layer.lateral_conductivity_m_s,
    )?;
    if layer.field_capacity_m > layer.upper_limit_m || layer.frozen_depth_m > layer.depth_m {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "constructor.layer",
        });
    }
    Ok(())
}

fn validate_direct_evapotranspiration_stage(
    stage: DirectEvapotranspirationStageState,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("constructor.et_stage.s1_m", stage.s1_m)?;
    validate_nonnegative_direct_m("constructor.et_stage.s2_m", stage.s2_m)?;
    validate_nonnegative_direct_m("constructor.et_stage.threshold_m", stage.threshold_m)?;
    validate_nonnegative_direct_m("constructor.et_stage.counter", stage.counter)
}

fn validate_optional_nonnegative_direct_m(
    field: &'static str,
    value: Option<f64>,
) -> Result<(), DirectRuntimeError> {
    if let Some(value) = value {
        validate_nonnegative_direct_m(field, value)?;
    }
    Ok(())
}

fn validate_optional_finite_direct_m(
    field: &'static str,
    value: Option<f64>,
) -> Result<(), DirectRuntimeError> {
    if let Some(value) = value {
        validate_finite(field, value)?;
    }
    Ok(())
}

fn validate_positive_direct(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if value > 0.0 {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

fn validate_unit_interval(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else if value < 0.0 {
        Err(DirectRuntimeError::NegativeDirectValue { field })
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

#[derive(Debug, PartialEq)]
pub struct DirectPhaseView<'day> {
    phase: DirectPhaseKind,
    water: &'day mut DirectWaterState,
    transfer: &'day mut DirectTransferBuffers,
    publication: &'day mut DirectPublicationFrame,
}

impl DirectPhaseView<'_> {
    #[must_use]
    pub const fn phase(&self) -> DirectPhaseKind {
        self.phase
    }

    #[must_use]
    pub fn water_state(&self) -> &DirectWaterState {
        self.water
    }

    #[must_use]
    pub fn transfer_buffers(&self) -> &DirectTransferBuffers {
        self.transfer
    }

    #[must_use]
    pub fn publication_frame(&self) -> &DirectPublicationFrame {
        self.publication
    }
}

#[cfg(test)]
mod v7_custody_tests {
    use super::v7_custody_value_eq;

    #[test]
    fn v7_custody_numbers_preserve_scalar_kind_and_bits() {
        let high_a = serde_json::json!(9_007_199_254_740_992_u64);
        let high_b = serde_json::json!(9_007_199_254_740_993_u64);
        let integer = serde_json::json!(1_u64);
        let float = serde_json::json!(1.0_f64);
        let positive_zero = serde_json::json!(0.0_f64);
        let negative_zero = serde_json::json!(-0.0_f64);
        assert!(v7_custody_value_eq(&high_a, &high_a));
        assert!(!v7_custody_value_eq(&high_a, &high_b));
        assert!(!v7_custody_value_eq(&integer, &float));
        assert!(!v7_custody_value_eq(&positive_zero, &negative_zero));
    }
}
