/// Typed hillslope climate runtime request with precomputed boundary alias
/// projections for forcing series surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct HillslopeClimateRuntimeRequest {
    shared: SharedHillslopeClimateRuntimeRequest,
    metadata: ClimateMetadata,
    monthly: ClimateMonthlyStats,
    day_symbol_surfaces: Vec<ClimateForcingSymbolSurface>,
}

/// Typed PL management runtime projection surfaces (`PL-MAN-SEAM-001`).
#[derive(Debug, Clone, PartialEq)]
pub struct HillslopePlRuntimeSurfaces {
    pub pl_schedule_surface: BTreeMap<BoundarySymbol, BoundaryValue>,
    pub pl_growth_surface: BTreeMap<BoundarySymbol, BoundaryValue>,
    pub pl_decomp_surface: BTreeMap<BoundarySymbol, BoundaryValue>,
    pub forest_litter_forcing: BTreeMap<
        (usize, usize),
        openwepp_input_contract::parsers::management::ForestSurfaceLitterForcing,
    >,
    /// Parsed, source-owned cropland residue seed.  This is intentionally a
    /// typed surface rather than a caller supplied mass pool: `init1.for`
    /// cover inversion remains the only route into Direct's residue custody.
    pub native_cropland_residue_seed: Option<DirectNativeCroplandResidueSeed>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeCroplandResidueSeed {
    pub(crate) initial_source_index: usize,
    pub(crate) cover_coefficient: f64,
    pub(crate) residue_id: u32,
    pub(crate) interrill_mass_kg_m2: f64,
    pub(crate) rill_mass_kg_m2: f64,
    pub(crate) interrill_weight: f64,
    pub(crate) oratea: f64,
    /// Root decomposition rate `orater(iresd)`, distinct from the surface
    /// rate `oratea(iresd)` in the parsed cropland plant record.
    pub(crate) orater: f64,
    pub(crate) fact: f64,
    pub(crate) root_mass_kg_m2: f64,
    /// Parsed below-ground source pool, distinct from dead-root residue.
    pub(crate) buried_mass_kg_m2: f64,
    /// Source genesis is retained both before and after the pinned
    /// `infile.for` spacing/width/cover normalization.
    pub(crate) rtyp: usize,
    pub(crate) raw_rspace_m: f64,
    pub(crate) raw_width_m: f64,
    pub(crate) raw_ridge_cover: f64,
    pub(crate) raw_rill_cover: f64,
    pub(crate) rspace_m: f64,
    pub(crate) width_m: f64,
    pub(crate) ridge_cover: f64,
    pub(crate) rill_cover: f64,
}

impl DirectNativeCroplandResidueSeed {
    #[must_use]
    pub fn physical_flat_mass_kg_m2(&self) -> f64 {
        self.interrill_weight * self.interrill_mass_kg_m2
            + (1.0 - self.interrill_weight) * self.rill_mass_kg_m2
    }

    #[must_use]
    pub const fn decomposition_rates_per_day(&self) -> (f64, f64) {
        (self.oratea, self.orater)
    }

    pub(crate) fn same_bits(&self, other: &Self) -> bool {
        self.residue_id == other.residue_id
            && self.initial_source_index == other.initial_source_index
            && self.rtyp == other.rtyp
            && [
                (self.interrill_mass_kg_m2, other.interrill_mass_kg_m2),
                (self.cover_coefficient, other.cover_coefficient),
                (self.rill_mass_kg_m2, other.rill_mass_kg_m2),
                (self.interrill_weight, other.interrill_weight),
                (self.oratea, other.oratea),
                (self.orater, other.orater),
                (self.fact, other.fact),
                (self.root_mass_kg_m2, other.root_mass_kg_m2),
                (self.buried_mass_kg_m2, other.buried_mass_kg_m2),
                (self.raw_rspace_m, other.raw_rspace_m),
                (self.raw_width_m, other.raw_width_m),
                (self.raw_ridge_cover, other.raw_ridge_cover),
                (self.raw_rill_cover, other.raw_rill_cover),
                (self.rspace_m, other.rspace_m),
                (self.width_m, other.width_m),
                (self.ridge_cover, other.ridge_cover),
                (self.rill_cover, other.rill_cover),
            ]
            .into_iter()
            .all(|(left, right)| left.to_bits() == right.to_bits())
    }
}

#[cfg(test)]
mod native_cropland_seed_tests {
    use super::DirectNativeCroplandResidueSeed;

    fn seed() -> DirectNativeCroplandResidueSeed {
        DirectNativeCroplandResidueSeed {
            initial_source_index: 1,
            cover_coefficient: 0.8,
            residue_id: 1,
            interrill_mass_kg_m2: 0.041,
            rill_mass_kg_m2: 0.031,
            interrill_weight: 0.85,
            oratea: 0.0085,
            orater: 0.00425,
            fact: 0.99,
            root_mass_kg_m2: 0.4,
            buried_mass_kg_m2: 0.1,
            rtyp: 1,
            raw_rspace_m: 0.0,
            raw_width_m: 0.0,
            raw_ridge_cover: 0.2,
            raw_rill_cover: 0.1,
            rspace_m: 1.0,
            width_m: 0.15,
            ridge_cover: 0.2,
            rill_cover: 0.1,
        }
    }

    #[test]
    fn native_seed_authentication_is_bitwise_not_float_partial_eq() {
        let left = seed();
        let mut right = left.clone();
        right.raw_rspace_m = -0.0;
        assert_eq!(left.raw_rspace_m, right.raw_rspace_m);
        assert!(!left.same_bits(&right));
        right = left.clone();
        right.initial_source_index = 2;
        assert!(!left.same_bits(&right));
        right = left.clone();
        right.cover_coefficient = -0.0;
        assert!(!left.same_bits(&right));
        right = left.clone();
        right.oratea += f64::EPSILON;
        assert!(!left.same_bits(&right));
    }
}

/// Source-owned daily weather needed by the annual biological calculation at
/// the supplied-native boundary.  This deliberately contains no ET demand:
/// the native PMET owner derives that after the post-growth root/LAI witness
/// has been sealed.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeAnnualGrowthWeather {
    /// Source UTC date; the executor seals this to the native day identity.
    pub calendar_date: String,
    /// Zero-based run cursor; this is sealed to the native day identity.
    pub day_index: usize,
    /// Source rotation year selected from the qualified Gregorian run dates.
    /// This is deliberately not derived from an assumed 366-day year.
    pub source_year: usize,
    pub runtime_day_of_year: u16,
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    /// Truthful supplied daily shortwave radiation in MJ m-2 day-1.
    pub radiation_mj_m2: f64,
    pub monthly_temperature_max_c: [f64; 12],
    pub monthly_temperature_min_c: [f64; 12],
    pub soil_depth_m: f64,
    /// Qualified V3 PMET source retained with this dated weather entry.
    pub pmet_source: Option<DirectNativeV3PmetSource>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeV3PmetSource {
    pub sidecar_sha256: String,
    pub sidecar_utf8: String,
    pub management_crop_name: String,
    pub sidecar_crop_key: String,
    pub latitude_degrees: f64,
    pub elevation_m: f64,
    pub dew_point_c: f64,
    pub wind10m_m_s: f64,
    pub kcb: f64,
    pub rawp: f64,
    pub line_index: u32,
    pub source_label: String,
    pub provenance_producer_id: String,
    pub provenance_source_uri: String,
    pub provenance_method: String,
    pub provenance_assumptions: Vec<String>,
}

impl HillslopePlRuntimeSurfaces {
    #[must_use]
    pub fn merged_state_surface(&self) -> BTreeMap<BoundarySymbol, BoundaryValue> {
        let mut merged = BTreeMap::new();
        merged.extend(self.pl_schedule_surface.clone());
        merged.extend(self.pl_growth_surface.clone());
        merged.extend(self.pl_decomp_surface.clone());
        merged
    }

    pub fn direct_initial_growth_state(
        &self,
    ) -> Result<crate::DirectGrowthStateSurface, HillslopeRuntimeInputError> {
        let value = |symbol: &'static str| {
            self.pl_growth_surface
                .get(&BoundarySymbol::from(symbol))
                .map(|value| (*value).as_f64())
                .filter(|value| value.is_finite())
                .ok_or(HillslopeRuntimeInputError::NonFinitePlProjectionField {
                    field: symbol,
                    slot_index: 0,
                    crop_slot_index: 0,
                    value: f64::NAN,
                })
        };
        let vdmt = value("vdmt")?;
        let hia = value("hia")?;
        Ok(crate::DirectGrowthStateSurface {
            sumgdd: value("sumgdd")?,
            live_biomass_kg_m2: vdmt,
            interception_live_biomass_kg_m2: if hia > 0.0 {
                (vdmt * (1.0 - hia)).max(0.0)
            } else {
                vdmt
            },
            canopy_height_m: value("canhgt")?,
            canopy_cover_fraction: value("cancov")?,
            leaf_area_index: value("lai")?,
            root_mass_kg_m2: value("rtmass")?,
            root_depth_m: value("rtd")?,
            harvest_index: hia,
        })
    }

    /// Builds the one annual biological input from the parsed management
    /// projection and the dated supplied weather.  The returned input has a
    /// deferred ET attachment so callers cannot prescribe native uptake.
    pub fn direct_native_annual_growth_inputs(
        &self,
        state_before: crate::DirectGrowthStateSurface,
        water_stress: f64,
        weather: &DirectNativeAnnualGrowthWeather,
    ) -> Result<crate::DirectGrowthInputs<crate::DeferredEtDemand>, HillslopeRuntimeInputError>
    {
        let value = |symbol: &'static str| read_primary_growth_f64(&self.pl_growth_surface, symbol);
        let planting_day =
            u16::try_from(read_primary_growth_usize(&self.pl_growth_surface, "jdplt")?).map_err(
                |_| HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                    field: "jdplt",
                    value: usize::MAX,
                },
            )?;
        let harvest_day = u16::try_from(read_primary_growth_usize(
            &self.pl_growth_surface,
            "jdharv",
        )?)
        .map_err(
            |_| HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                field: "jdharv",
                value: usize::MAX,
            },
        )?;
        Ok(crate::DirectGrowthInputs {
            active_context: crate::DirectGrowthActiveContext::AnnualOrFallow {
                active_slot_index: 1,
                active_crop_slot_index: 1,
                runtime_day_of_year: weather.runtime_day_of_year,
            },
            active_action: crate::DirectGrowthAction::None,
            state_before,
            planting_day,
            harvest_day,
            stop_day: 0,
            water_stress,
            temperature_max_c: weather.temperature_max_c,
            temperature_min_c: weather.temperature_min_c,
            // SC-PLANT's shared legacy field is the historical `radly`
            // alias; convert exactly once at this source-bound V3 seam.
            radiation_mj_m2: weather.radiation_mj_m2 / 0.04184,
            monthly_temperature_max_c: weather.monthly_temperature_max_c,
            monthly_temperature_min_c: weather.monthly_temperature_min_c,
            soil_depth_m: weather.soil_depth_m,
            btemp: value("btemp")?,
            otemp: value("otemp")?,
            gddmax: value("gddmax")?,
            dlai: value("dlai")?,
            dropfc: value("dropfc")?,
            decfct: value("decfct")?,
            spriod: value("spriod")?,
            bb: value("bb")?,
            bbb: value("bbb")?,
            hmax: value("hmax")?,
            beinp: value("beinp")?,
            extnct: value("extnct")?,
            hi: value("hi")?,
            xmxlai: value("xmxlai")?,
            rsr: value("rsr")?,
            rtmmax: value("rtmmax")?,
            rdmax: value("rdmax")?,
            et_demand_m: crate::DeferredEtDemand,
            residue_interception_m: 0.0,
            plant_tolerance: value("pltol")?,
        })
    }
}

/// Select one actual annual/fallow source crop for the supplied V3 day.  This
/// is intentionally stricter than the general runner: V3 has no admitted
/// management-action receiver, so any source action on the day fails closed.
pub fn select_v3_annual_source_day(
    management: &ManagementParseOutput,
    management_ofe_index: usize,
    source_year: usize,
    day: u16,
) -> Result<ManagementParseOutput, HillslopeRuntimeInputError> {
    let selected = select_management_ofe(management, management_ofe_index)?;
    let mut candidates = Vec::new();
    let slot = selected.schedule.slots.get(source_year).ok_or(
        HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
            field: "v3.source_year",
            value: source_year,
        },
    )?;
    {
        for (crop_offset, yearly_ref) in slot.yearly_refs.iter().copied().enumerate() {
            let yearly = selected
                .registries
                .yearlies
                .get(yearly_ref.checked_sub(1).ok_or(
                    HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                        field: "v3.yearly_ref",
                        value: yearly_ref,
                    },
                )?)
                .ok_or(HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                    field: "v3.yearly_ref",
                    value: yearly_ref,
                })?;
            let YearlyScenarioData::Cropland(crop) = &yearly.data else {
                return Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
                    field: "v3.forest",
                    value: 0,
                    allowed: "annual/fallow only",
                });
            };
            let YearlyCroplandBranch::AnnualOrFallow(annual) = &crop.branch else {
                return Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
                    field: "v3.perennial",
                    value: crop.imngmt,
                    allowed: "annual/fallow only",
                });
            };
            if !matches!(crop.imngmt, 1 | 3) {
                return Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
                    field: "v3.imngmt",
                    value: crop.imngmt,
                    allowed: "1|3 annual/fallow",
                });
            }
            let active = if annual.jdplt <= annual.jdharv {
                usize::from(day) >= annual.jdplt && usize::from(day) <= annual.jdharv
            } else {
                usize::from(day) >= annual.jdplt || usize::from(day) <= annual.jdharv
            };
            if active {
                let extension_action_day = match &annual.extension {
                    Some(YearlyAnnualExtension::Herbicide { jdherb }) => {
                        *jdherb == usize::from(day)
                    }
                    Some(YearlyAnnualExtension::Burn { jdburn, .. }) => *jdburn == usize::from(day),
                    Some(YearlyAnnualExtension::Silage { jdslge }) => *jdslge == usize::from(day),
                    Some(YearlyAnnualExtension::Cut { jdcut, .. }) => *jdcut == usize::from(day),
                    Some(YearlyAnnualExtension::Remove { jdmove, .. }) => {
                        *jdmove == usize::from(day)
                    }
                    None => false,
                };
                let action_day = annual.jdplt == usize::from(day)
                    || annual.jdharv == usize::from(day)
                    || extension_action_day;
                if action_day {
                    return Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
                        field: "v3.management_action",
                        value: usize::from(day),
                        allowed: "no source action on V3 day",
                    });
                }
                candidates.push((slot.clone(), crop_offset, yearly_ref));
            }
        }
    }
    if candidates.len() != 1 {
        return Err(HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
            field: "v3.unique_active_annual_crop",
            value: candidates.len(),
        });
    }
    let (mut slot, crop_offset, yearly_ref) =
        candidates
            .pop()
            .ok_or(HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                field: "v3.unique_active_annual_crop",
                value: 0,
            })?;
    slot.crop_slots = 1;
    slot.yearly_refs = vec![yearly_ref];
    let mut one = selected;
    one.schedule.rotation_repeats = 1;
    one.schedule.rotation_years = 1;
    one.schedule.slots = vec![slot];
    let _ = crop_offset;
    Ok(one)
}

/// Build the strict PL projection for one actual, one-based management OFE.
/// The retained source stays global; this temporary projection merely applies
/// the existing per-OFE lane selection before the ordinary projection path.
pub fn build_hillslope_pl_runtime_surfaces_for_management_ofe(
    management: &ManagementParseOutput,
    management_ofe_index: usize,
) -> Result<HillslopePlRuntimeSurfaces, HillslopeRuntimeInputError> {
    let selected = select_management_ofe(management, management_ofe_index)?;
    build_hillslope_pl_runtime_surfaces_from_management(&selected)
}

pub fn select_management_ofe(
    management: &ManagementParseOutput,
    management_ofe_index: usize,
) -> Result<ManagementParseOutput, HillslopeRuntimeInputError> {
    let source_index = management_ofe_index.checked_sub(1).ok_or(
        HillslopeRuntimeInputError::ManagementInitialReferenceOutOfRange {
            ofe_index: management_ofe_index,
            initial_ref: 0,
            max_initial_ref: management.registries.initials.len(),
        },
    )?;
    let initial_ref = *management
        .schedule
        .ofe_initial_refs
        .get(source_index)
        .ok_or(
            HillslopeRuntimeInputError::ManagementInitialReferenceOutOfRange {
                ofe_index: management_ofe_index,
                initial_ref: 0,
                max_initial_ref: management.registries.initials.len(),
            },
        )?;
    let expected_slots = management
        .schedule
        .rotation_repeats
        .checked_mul(management.schedule.rotation_years)
        .ok_or(HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
            field: "schedule.expected_slots",
            value: usize::MAX,
        })?;
    let selected_slot_count = management
        .schedule
        .slots
        .iter()
        .filter(|slot| slot.ofe_index == source_index)
        .count();
    if selected_slot_count != expected_slots {
        return Err(
            HillslopeRuntimeInputError::ManagementScheduleSlotCountMismatch {
                expected_slots,
                observed_slots: selected_slot_count,
            },
        );
    }
    let mut selected = management.clone();
    selected.topology_count = 1;
    selected.registries.management_meta.nofes = 1;
    selected.schedule.ofe_initial_refs = vec![initial_ref];
    selected.schedule.slots = management
        .schedule
        .slots
        .iter()
        .filter(|slot| slot.ofe_index == source_index)
        .cloned()
        .map(|mut slot| {
            slot.ofe_index = 0;
            slot
        })
        .collect();
    Ok(selected)
}

type ManagementInitialScenario = openwepp_input_contract::parsers::management::InitialScenario;
type ManagementInitialCroplandData =
    openwepp_input_contract::parsers::management::InitialCroplandData;
type ManagementInitialForestData = openwepp_input_contract::parsers::management::InitialForestData;
type ManagementYearlyForestData = openwepp_input_contract::parsers::management::YearlyForestData;
type ManagementPlantForestData = openwepp_input_contract::parsers::management::PlantForestData;
type ManagementScheduleSlotData =
    openwepp_input_contract::parsers::management::ManagementScheduleSlot;
type ManagementYearlyAnnualFallowData =
    openwepp_input_contract::parsers::management::YearlyAnnualFallowData;
type ManagementYearlyCroplandData =
    openwepp_input_contract::parsers::management::YearlyCroplandData;
type ManagementYearlyPerennialData =
    openwepp_input_contract::parsers::management::YearlyPerennialData;
type ManagementPlantCroplandData = openwepp_input_contract::parsers::management::PlantCroplandData;
type ManagementRoutingCoefficientExtension =
    openwepp_input_contract::parsers::management::RoutingCoefficientExtension;

#[derive(Debug, Default)]
struct PlRuntimeSurfaceBuilder {
    schedule: BTreeMap<BoundarySymbol, BoundaryValue>,
    growth: BTreeMap<BoundarySymbol, BoundaryValue>,
    decomp: BTreeMap<BoundarySymbol, BoundaryValue>,
    forest_litter_forcing: BTreeMap<
        (usize, usize),
        openwepp_input_contract::parsers::management::ForestSurfaceLitterForcing,
    >,
    native_cropland_residue_seed: Option<DirectNativeCroplandResidueSeed>,
}

impl PlRuntimeSurfaceBuilder {
    fn into_runtime_surfaces(self) -> HillslopePlRuntimeSurfaces {
        HillslopePlRuntimeSurfaces {
            pl_schedule_surface: self.schedule,
            pl_growth_surface: self.growth,
            pl_decomp_surface: self.decomp,
            forest_litter_forcing: self.forest_litter_forcing,
            native_cropland_residue_seed: self.native_cropland_residue_seed,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct InitialSeedProjection {
    imngmt: usize,
    rtyp: usize,
    iresd: usize,
    cancov: f64,
    inrcov: f64,
    rilcov: f64,
    rrinit: f64,
    raw_rspace: f64,
    rspace: f64,
    tillay1: f64,
    tillay2: f64,
    raw_width: f64,
    width: f64,
    residue_depth_m: f64,
    canopy_cover_coeff: f64,
    canopy_height_curve: f64,
    flivmx: f64,
    hmax: f64,
    sumrtm: f64,
    sumsrm: f64,
    /// Residue-type cover factor `cf(iresd)` (`canopy_line[4]` of the
    /// residue plant) — the `covcal.for`/`init1.for` covers↔mass operand
    /// (GAP-SED-009 closure).
    residue_cover_factor: f64,
    residue_oratea: f64,
    residue_orater: f64,
    residue_flattening_factor: f64,
    routing: Option<ManagementRoutingCoefficientExtension>,
}

/// Build strict typed PL runtime projection surfaces from parsed management
/// input (`PL-MAN-SEAM-001`).
///
/// # Errors
///
/// Returns `HillslopeRuntimeInputError` for unsupported branches, dangling
/// references, non-finite required controls, or schedule closure violations.
pub fn build_hillslope_pl_runtime_surfaces_from_management(
    management: &ManagementParseOutput,
) -> Result<HillslopePlRuntimeSurfaces, HillslopeRuntimeInputError> {
    validate_management_schedule_shape(management)?;

    let mut surfaces = PlRuntimeSurfaceBuilder::default();
    seed_schedule_metadata(&mut surfaces.schedule, management)?;
    seed_growth_defaults(&mut surfaces.growth);
    project_initial_seed_surfaces(&mut surfaces, management)?;
    project_residue_plant_registry(&mut surfaces.decomp, management)?;
    project_schedule_slot_surfaces(&mut surfaces, management)?;
    apply_primary_initial_live_canopy_assimilation(&mut surfaces.growth)?;

    Ok(surfaces.into_runtime_surfaces())
}

fn project_residue_plant_registry(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    management: &ManagementParseOutput,
) -> Result<(), HillslopeRuntimeInputError> {
    surface.insert(
        BoundarySymbol::from("pl_residue_plant_count"),
        BoundaryValue::scalar(usize_to_f64(
            "pl_residue_plant_count",
            management.registries.plants.len(),
        )?),
    );
    for (index, scenario) in management.registries.plants.iter().enumerate() {
        let identifier = index + 1;
        let root = format!("pl_residue_plant_{identifier:04}_kind");
        let openwepp_input_contract::parsers::management::PlantScenarioData::Cropland(plant) =
            &scenario.data
        else {
            surface.insert(BoundarySymbol::from(root), BoundaryValue::scalar(2.0));
            continue;
        };
        surface.insert(BoundarySymbol::from(root), BoundaryValue::scalar(1.0));
        let oratea =
            validate_projection_non_negative("oratea", 0, identifier, plant.residue_line[0])?;
        let fact = validate_projection_fraction("fact", 0, identifier, plant.growth_line[3])?;
        let cf = validate_projection_non_negative(
            "residue_cover_factor_cf",
            0,
            identifier,
            plant.canopy_line[4],
        )?;
        for (root, value) in [("oratea", oratea), ("fact", fact), ("cf", cf)] {
            surface.insert(
                BoundarySymbol::from(format!("pl_residue_plant_{identifier:04}_{root}")),
                BoundaryValue::scalar(value),
            );
        }
    }
    Ok(())
}

fn validate_management_schedule_shape(
    management: &ManagementParseOutput,
) -> Result<(), HillslopeRuntimeInputError> {
    if management.topology_count != management.schedule.ofe_initial_refs.len() {
        return Err(
            HillslopeRuntimeInputError::ManagementTopologyCountMismatch {
                expected_ofes: management.topology_count,
                schedule_initial_refs: management.schedule.ofe_initial_refs.len(),
            },
        );
    }

    let expected_slots = management
        .schedule
        .rotation_repeats
        .checked_mul(management.schedule.rotation_years)
        .and_then(|value| value.checked_mul(management.topology_count))
        .ok_or(HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
            field: "schedule.expected_slots",
            value: usize::MAX,
        })?;

    if management.schedule.slots.len() != expected_slots {
        return Err(
            HillslopeRuntimeInputError::ManagementScheduleSlotCountMismatch {
                expected_slots,
                observed_slots: management.schedule.slots.len(),
            },
        );
    }

    Ok(())
}

fn seed_schedule_metadata(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    management: &ManagementParseOutput,
) -> Result<(), HillslopeRuntimeInputError> {
    surface.insert(
        BoundarySymbol::from("pl_schedule_nofe"),
        BoundaryValue::scalar(usize_to_f64("pl_schedule_nofe", management.topology_count)?),
    );
    surface.insert(
        BoundarySymbol::from("pl_schedule_rotation_repeats"),
        BoundaryValue::scalar(usize_to_f64(
            "pl_schedule_rotation_repeats",
            management.schedule.rotation_repeats,
        )?),
    );
    surface.insert(
        BoundarySymbol::from("pl_schedule_rotation_years"),
        BoundaryValue::scalar(usize_to_f64(
            "pl_schedule_rotation_years",
            management.schedule.rotation_years,
        )?),
    );
    surface.insert(
        BoundarySymbol::from("pl_schedule_slot_count"),
        BoundaryValue::scalar(usize_to_f64(
            "pl_schedule_slot_count",
            management.schedule.slots.len(),
        )?),
    );
    surface.insert(
        BoundarySymbol::from("pl_order_decomp_before_soil"),
        BoundaryValue::scalar(1.0),
    );
    surface.insert(
        BoundarySymbol::from("pl_order_growth_after_decomp"),
        BoundaryValue::scalar(1.0),
    );
    surface.insert(
        BoundarySymbol::from("pl_order_watbal_after_growth"),
        BoundaryValue::scalar(1.0),
    );
    Ok(())
}

fn seed_growth_defaults(surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>) {
    for (symbol, value) in [
        ("sumgdd", 0.0),
        ("vdmt", 0.0),
        ("cancov", 0.0),
        ("lai", 0.0),
        ("rtmass", 0.0),
        ("rtd", 0.0),
        ("pltol", 0.25),
        ("hia", 0.0),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
}

fn project_initial_seed_surfaces(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
) -> Result<(), HillslopeRuntimeInputError> {
    for (ofe_position, initial_ref) in management.schedule.ofe_initial_refs.iter().enumerate() {
        let ofe_index = ofe_position + 1;
        let initial = initial_scenario_for_ofe(management, ofe_index, *initial_ref)?;
        // The scenario-data variant is the authoritative landuse discriminant
        // (the parser couples `Cropland`⇒`landuse=1`, `Forest`⇒`landuse=3`);
        // rangeland is already rejected at parse.
        let landuse = initial.meta.landuse;
        let (seed, understory_line) = match &initial.data {
            InitialScenarioData::Cropland(initial_data) => (
                build_initial_seed_projection(management, landuse, initial_data)?,
                initial_data.understory_line,
            ),
            InitialScenarioData::Forest(forest_data) => (
                build_initial_seed_projection_forest(management, landuse, forest_data)?,
                forest_data.understory_line,
            ),
        };

        insert_initial_seed_symbols(surfaces, ofe_index, *initial_ref, landuse, &seed)?;

        if let Some(understory) = understory_line {
            project_initial_understory_symbols(&mut surfaces.decomp, ofe_index, understory)?;
        }

        if ofe_index == 1 {
            insert_primary_initial_seed_aliases(surfaces, landuse, &seed)?;
            if landuse == 1 {
                let (rspace, width) = normalize_selected_cropland_initial_rill_width(
                    seed.raw_width,
                    seed.rtyp,
                    seed.raw_rspace,
                )?;
                let interrill_weight = (rspace - width) / rspace;
                let inverse_cover = |cover: f64| {
                    if cover <= 0.0 {
                        0.0
                    } else {
                        -(1.0 - cover.min(0.999)).ln() / seed.residue_cover_factor
                    }
                };
                surfaces.native_cropland_residue_seed = Some(DirectNativeCroplandResidueSeed {
                    initial_source_index: *initial_ref,
                    cover_coefficient: seed.residue_cover_factor,
                    residue_id: u32::try_from(seed.iresd).map_err(|_| {
                        HillslopeRuntimeInputError::PlProjectionCountOutOfRange {
                            field: "iresd_seed",
                            value: seed.iresd,
                        }
                    })?,
                    interrill_mass_kg_m2: inverse_cover(seed.inrcov),
                    rill_mass_kg_m2: inverse_cover(seed.rilcov),
                    interrill_weight,
                    oratea: seed.residue_oratea,
                    orater: seed.residue_orater,
                    fact: seed.residue_flattening_factor,
                    root_mass_kg_m2: seed.sumrtm,
                    buried_mass_kg_m2: seed.sumsrm,
                    rtyp: seed.rtyp,
                    raw_rspace_m: seed.raw_rspace,
                    raw_width_m: seed.raw_width,
                    raw_ridge_cover: seed.inrcov,
                    raw_rill_cover: seed.rilcov,
                    rspace_m: rspace,
                    width_m: width,
                    ridge_cover: seed.inrcov.min(0.999),
                    rill_cover: seed.rilcov.min(0.999),
                });
            }
        }
    }

    Ok(())
}

/// Pinned `infile.for` run-start normalization for a selected cropland IC.
///
/// This is the sole normalization used by management projection and the
/// native-Wave-1 adapter.  Callers retain their own source-selection and
/// provenance checks; this function owns only the selected IC geometry rule.
fn normalize_selected_cropland_initial_rill_width_base(
    raw_width_m: f64,
    rtyp: usize,
    raw_rspace_m: f64,
) -> Result<(f64, f64), HillslopeRuntimeInputError> {
    let raw_width_m = validate_projection_finite("width_seed", 0, 0, raw_width_m)?;
    let raw_rspace_m = validate_projection_finite("rspace_seed", 0, 0, raw_rspace_m)?;
    if rtyp != 1 && rtyp != 2 {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "rtyp_seed",
            slot_index: 0,
            crop_slot_index: 0,
            value: usize_to_f64("rtyp_seed", rtyp)?,
            allowed: "1|2",
        });
    }
    let rspace_m = if raw_rspace_m > 0.0 { raw_rspace_m } else { 1.0 };
    let normalized_width_m = raw_width_m.max(0.0);
    let width_unbounded = if normalized_width_m > 0.0 {
        normalized_width_m
    } else if rtyp == 1 {
        0.0
    } else {
        rspace_m
    };
    Ok((rspace_m, width_unbounded.min(rspace_m)))
}

/// Continuous native `infile.for` selected-IC rill normalization.
pub fn normalize_selected_cropland_initial_rill_width(
    raw_width_m: f64,
    rtyp: usize,
    raw_rspace_m: f64,
) -> Result<(f64, f64), HillslopeRuntimeInputError> {
    let (rspace_m, width_m) =
        normalize_selected_cropland_initial_rill_width_base(raw_width_m, rtyp, raw_rspace_m)?;
    if width_m == 0.0 && rtyp == 1 {
        Ok((rspace_m, 0.15_f64.min(rspace_m)))
    } else {
        Ok((rspace_m, width_m))
    }
}

fn initial_scenario_for_ofe(
    management: &ManagementParseOutput,
    ofe_index: usize,
    initial_ref: usize,
) -> Result<&ManagementInitialScenario, HillslopeRuntimeInputError> {
    if initial_ref == 0 || initial_ref > management.registries.initials.len() {
        return Err(
            HillslopeRuntimeInputError::ManagementInitialReferenceOutOfRange {
                ofe_index,
                initial_ref,
                max_initial_ref: management.registries.initials.len(),
            },
        );
    }

    Ok(&management.registries.initials[initial_ref - 1])
}

fn initial_seed_surface_values(
    initial_data: &ManagementInitialCroplandData,
) -> Result<(f64, f64, f64, f64), HillslopeRuntimeInputError> {
    Ok((
        validate_projection_fraction("cancov_seed", 0, 0, initial_data.base_line[1])?,
        validate_projection_fraction("inrcov_seed", 0, 0, initial_data.base_line[5])?,
        validate_projection_fraction("rilcov_seed", 0, 0, initial_data.residue_line[2])?,
        validate_projection_non_negative("rrinit_seed", 0, 0, initial_data.residue_line[3])?,
    ))
}

#[allow(
    clippy::similar_names,
    reason = "Preserve the distinct canonical residue rate names oratea and orater."
)]
fn build_initial_seed_projection(
    management: &ManagementParseOutput,
    landuse: usize,
    initial_data: &ManagementInitialCroplandData,
) -> Result<InitialSeedProjection, HillslopeRuntimeInputError> {
    let (cancov, inrcov, rilcov, rrinit) = initial_seed_surface_values(initial_data)?;
    let raw_rspace =
        validate_projection_finite("rspace_seed", 0, 0, initial_data.residue_line[4])?;
    let tillay1 =
        validate_projection_non_negative("tillay1_seed", 0, 0, initial_data.thaw_line[2])?;
    let tillay2 =
        validate_projection_non_negative("tillay2_seed", 0, 0, initial_data.thaw_line[3])?;
    let raw_width = validate_projection_finite("width_seed", 0, 0, initial_data.thaw_line[4])?;
    let (rspace, width) = normalize_selected_cropland_initial_rill_width_base(
        raw_width,
        initial_data.rtyp,
        raw_rspace,
    )?;

    let residue_plant = residue_plant_for_iresd(management, initial_data.iresd)?;
    let PlantScenarioData::Cropland(residue_plant_cropland) = &residue_plant.data else {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "iresd_seed",
            slot_index: 0,
            crop_slot_index: 0,
            value: usize_to_f64("iresd_seed", initial_data.iresd)?,
            allowed: "cropland initial must reference a cropland plant scenario",
        });
    };
    let residue_depth_m = legacy_initial_residue_depth_m(
        landuse,
        residue_plant_cropland.canopy_line[4],
        residue_plant_cropland.canopy_line[9],
        inrcov,
        rilcov,
        rspace,
        width,
    )?;
    let canopy_cover_coeff =
        validate_projection_non_negative("bb_seed", 0, 0, residue_plant_cropland.canopy_line[0])?;
    let canopy_height_curve =
        validate_projection_non_negative("bbb_seed", 0, 0, residue_plant_cropland.canopy_line[1])?;
    let flivmx = validate_projection_non_negative(
        "flivmx_seed",
        0,
        0,
        residue_plant_cropland.growth_line[4],
    )?;
    let hmax =
        validate_projection_non_negative("hmax_seed", 0, 0, residue_plant_cropland.growth_line[7])?;
    let sumrtm = validate_initial_terminal_seed("sumrtm_seed", initial_data.terminal_line[0])?;
    let sumsrm = validate_initial_terminal_seed("sumsrm_seed", initial_data.terminal_line[1])?;
    let residue_cover_factor = validate_projection_non_negative(
        "residue_cover_factor_cf",
        0,
        0,
        residue_plant_cropland.canopy_line[4],
    )?;
    let residue_flattening_factor = validate_projection_fraction(
        "residue_flattening_factor_fact",
        0,
        0,
        residue_plant_cropland.growth_line[3],
    )?;
    let residue_oratea = validate_projection_non_negative(
        "residue_oratea",
        0,
        0,
        residue_plant_cropland.residue_line[0],
    )?;
    let residue_orater = validate_projection_non_negative(
        "residue_orater",
        0,
        0,
        residue_plant_cropland.residue_line[1],
    )?;

    Ok(InitialSeedProjection {
        imngmt: initial_data.imngmt,
        rtyp: initial_data.rtyp,
        iresd: initial_data.iresd,
        cancov,
        inrcov,
        rilcov,
        rrinit,
        raw_rspace,
        rspace,
        tillay1,
        tillay2,
        raw_width,
        width,
        residue_depth_m,
        canopy_cover_coeff,
        canopy_height_curve,
        flivmx,
        hmax,
        sumrtm,
        sumsrm,
        residue_cover_factor,
        residue_oratea,
        residue_orater,
        residue_flattening_factor,
        routing: residue_plant_cropland.routing,
    })
}

/// Ridge type sentinel for forest initial seeds. Forest has no ridge geometry
/// (`LANUSE-AUTH-3`); the `rtyp` boundary symbol is inert for forest, so it is
/// fixed to the flat-ridge sentinel rather than inferred from a legacy field.
const FOREST_INITIAL_RTYP_SENTINEL: usize = 1;

/// Build the initial-condition seed projection for the openWEPP-native forest
/// mode. Emits the same seed operands as the cropland path, sourced from the
/// first-class `InitialForestData` and the referenced forest plant scenario;
/// ridge geometry (`rspace`/`width`/`rtyp`) is forest-inert (`LANUSE-AUTH-3`).
fn build_initial_seed_projection_forest(
    management: &ManagementParseOutput,
    landuse: usize,
    forest_data: &ManagementInitialForestData,
) -> Result<InitialSeedProjection, HillslopeRuntimeInputError> {
    let cancov = validate_projection_fraction("cancov_seed", 0, 0, forest_data.cancov)?;
    let inrcov = validate_projection_fraction("inrcov_seed", 0, 0, forest_data.inrcov)?;
    let rilcov = validate_projection_fraction("rilcov_seed", 0, 0, forest_data.rilcov)?;
    let rrinit = validate_projection_non_negative("rrinit_seed", 0, 0, forest_data.rrinit)?;
    let tillay1 = validate_projection_non_negative("tillay1_seed", 0, 0, forest_data.tillay1)?;
    let tillay2 = validate_projection_non_negative("tillay2_seed", 0, 0, forest_data.tillay2)?;

    let residue_plant = residue_plant_forest_for_initial(management, forest_data)?;
    let residue_depth_m = legacy_initial_residue_depth_m(
        landuse,
        residue_plant.cf,
        residue_plant.diam,
        inrcov,
        rilcov,
        // Forest carries no ridge spacing or row width; both are inert for the
        // residue-depth seed (rspace defaults to 1.0 downstream).
        0.0,
        0.0,
    )?;
    let canopy_cover_coeff =
        validate_projection_non_negative("bb_seed", 0, 0, residue_plant.growth.bb)?;
    let canopy_height_curve =
        validate_projection_non_negative("bbb_seed", 0, 0, residue_plant.growth.bbb)?;
    let flivmx =
        validate_projection_non_negative("flivmx_seed", 0, 0, residue_plant.growth.flivmx)?;
    let hmax = validate_projection_non_negative("hmax_seed", 0, 0, residue_plant.growth.hmax)?;
    let sumrtm = validate_initial_terminal_seed("sumrtm_seed", forest_data.sumrtm)?;
    let sumsrm = validate_initial_terminal_seed("sumsrm_seed", forest_data.sumsrm)?;
    // GAP-SED-009 ground-cover authority: the forest residue plant's `cf`
    // is the covers↔mass operand — the same lineage the depth seed above
    // already consumes, so the declared-cover erosion fix applies to
    // native forest lanuse identically.
    let residue_cover_factor =
        validate_projection_non_negative("residue_cover_factor_cf", 0, 0, residue_plant.cf)?;

    Ok(InitialSeedProjection {
        imngmt: forest_data.imngmt,
        rtyp: FOREST_INITIAL_RTYP_SENTINEL,
        iresd: forest_data.iresd,
        cancov,
        inrcov,
        rilcov,
        rrinit,
        raw_rspace: 0.0,
        rspace: 0.0,
        tillay1,
        tillay2,
        raw_width: 0.0,
        width: 0.0,
        residue_depth_m,
        canopy_cover_coeff,
        canopy_height_curve,
        flivmx,
        hmax,
        sumrtm,
        sumsrm,
        residue_cover_factor,
        residue_oratea: 0.0,
        residue_orater: 0.0,
        // Native litter does not enter cropland FACT custody.
        residue_flattening_factor: 1.0,
        routing: residue_plant.routing,
    })
}

fn residue_plant_for_iresd(
    management: &ManagementParseOutput,
    iresd: usize,
) -> Result<&openwepp_input_contract::parsers::management::PlantScenario, HillslopeRuntimeInputError>
{
    if iresd == 0 || iresd > management.registries.plants.len() {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "iresd_seed",
            slot_index: 0,
            crop_slot_index: 0,
            value: usize_to_f64("iresd_seed", iresd)?,
            allowed: "1..=plant_scenario_count",
        });
    }

    Ok(&management.registries.plants[iresd - 1])
}

/// Resolve the forest residue plant scenario referenced by a forest initial
/// condition. Fails closed if the reference is dangling or points at a
/// non-forest plant scenario.
fn residue_plant_forest_for_initial<'a>(
    management: &'a ManagementParseOutput,
    forest_data: &ManagementInitialForestData,
) -> Result<&'a ManagementPlantForestData, HillslopeRuntimeInputError> {
    let residue_plant = residue_plant_for_iresd(management, forest_data.iresd)?;
    let PlantScenarioData::Forest(forest_plant) = &residue_plant.data else {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "iresd_seed",
            slot_index: 0,
            crop_slot_index: 0,
            value: usize_to_f64("iresd_seed", forest_data.iresd)?,
            allowed: "forest initial must reference a forest plant scenario",
        });
    };
    Ok(forest_plant)
}

fn validate_initial_terminal_seed(
    field: &'static str,
    value: f64,
) -> Result<f64, HillslopeRuntimeInputError> {
    if !value.is_finite() {
        return Err(HillslopeRuntimeInputError::NonFinitePlProjectionField {
            field,
            slot_index: 0,
            crop_slot_index: 0,
            value,
        });
    }
    Ok(value)
}

fn insert_initial_seed_symbols(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    ofe_index: usize,
    initial_ref: usize,
    landuse: usize,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    surfaces.schedule.insert(
        pl_schedule_ofe_symbol("initial_ref", ofe_index),
        BoundaryValue::scalar(usize_to_f64("initial_ref", initial_ref)?),
    );
    surfaces.schedule.insert(
        pl_schedule_ofe_symbol("lanuse", ofe_index),
        BoundaryValue::scalar(usize_to_f64("lanuse", landuse)?),
    );

    insert_initial_growth_seed_symbols(&mut surfaces.growth, ofe_index, seed)?;
    insert_initial_routing_coefficient_symbols(&mut surfaces.schedule, ofe_index, seed);
    insert_initial_decomp_seed_symbols(&mut surfaces.decomp, ofe_index, seed)
}

fn insert_initial_routing_coefficient_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    ofe_index: usize,
    seed: &InitialSeedProjection,
) {
    let Some(routing) = seed.routing else {
        return;
    };
    for (root, value) in [
        (
            "route_skin_friction_coefficient_ko",
            routing.skin_friction_coefficient_ko,
        ),
        ("route_form_drag_coefficient", routing.form_drag_coefficient),
        (
            "route_roughness_element_height_m",
            routing.roughness_element_height_m,
        ),
        (
            "route_roughness_concentration",
            routing.roughness_concentration,
        ),
        (
            "route_vegetation_drag_coefficient",
            routing.vegetation_drag_coefficient,
        ),
    ] {
        surface.insert(
            slope_ofe_symbol(root, ofe_index),
            BoundaryValue::scalar(value),
        );
    }
}

fn insert_initial_growth_seed_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    ofe_index: usize,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_growth_ofe_symbol("imngmt_seed", ofe_index),
            usize_to_f64("imngmt_seed", seed.imngmt)?,
        ),
        (
            pl_growth_ofe_symbol("rtyp_seed", ofe_index),
            usize_to_f64("rtyp_seed", seed.rtyp)?,
        ),
        (pl_growth_ofe_symbol("cancov_seed", ofe_index), seed.cancov),
        (
            pl_growth_ofe_symbol("bb_seed", ofe_index),
            seed.canopy_cover_coeff,
        ),
        (
            pl_growth_ofe_symbol("bbb_seed", ofe_index),
            seed.canopy_height_curve,
        ),
        (pl_growth_ofe_symbol("flivmx_seed", ofe_index), seed.flivmx),
        (pl_growth_ofe_symbol("hmax_seed", ofe_index), seed.hmax),
        (slope_ofe_symbol("inrcov", ofe_index), seed.inrcov),
        (slope_ofe_symbol("rilcov", ofe_index), seed.rilcov),
        (
            slope_ofe_symbol("residue_cover_factor_cf", ofe_index),
            seed.residue_cover_factor,
        ),
        (slope_ofe_symbol("rrinit", ofe_index), seed.rrinit),
        (slope_ofe_symbol("rspace", ofe_index), seed.rspace),
        (pl_growth_ofe_symbol("tillay1_m", ofe_index), seed.tillay1),
        (pl_growth_ofe_symbol("tillay2_m", ofe_index), seed.tillay2),
        (slope_ofe_symbol("width", ofe_index), seed.width),
        (
            slope_ofe_symbol("rtyp", ofe_index),
            usize_to_f64("rtyp_seed", seed.rtyp)?,
        ),
    ] {
        surface.insert(symbol, BoundaryValue::scalar(value));
    }
    Ok(())
}

fn insert_initial_decomp_seed_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    ofe_index: usize,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_decomp_ofe_symbol("iresd_seed", ofe_index),
            usize_to_f64("iresd_seed", seed.iresd)?,
        ),
        (pl_decomp_ofe_symbol("sumrtm_seed", ofe_index), seed.sumrtm),
        (pl_decomp_ofe_symbol("sumsrm_seed", ofe_index), seed.sumsrm),
        (
            pl_decomp_ofe_symbol("fact", ofe_index),
            seed.residue_flattening_factor,
        ),
        (
            pl_decomp_ofe_symbol("residue_depth_m_seed", ofe_index),
            seed.residue_depth_m,
        ),
    ] {
        surface.insert(symbol, BoundaryValue::scalar(value));
    }
    Ok(())
}

fn project_initial_understory_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    ofe_index: usize,
    understory: [f64; 2],
) -> Result<(), HillslopeRuntimeInputError> {
    let usinrcol = validate_initial_terminal_seed("usinrcol_seed", understory[0])?;
    let usrilcol = validate_initial_terminal_seed("usrilcol_seed", understory[1])?;
    surface.insert(
        pl_decomp_ofe_symbol("usinrcol_seed", ofe_index),
        BoundaryValue::scalar(usinrcol),
    );
    surface.insert(
        pl_decomp_ofe_symbol("usrilcol_seed", ofe_index),
        BoundaryValue::scalar(usrilcol),
    );
    Ok(())
}

fn insert_primary_initial_seed_aliases(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    landuse: usize,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    surfaces.schedule.insert(
        BoundarySymbol::from("lanuse"),
        BoundaryValue::scalar(usize_to_f64("lanuse", landuse)?),
    );
    insert_primary_initial_routing_coefficient_aliases(&mut surfaces.schedule, seed);
    insert_primary_initial_growth_aliases(&mut surfaces.growth, seed)?;
    insert_primary_initial_decomp_aliases(&mut surfaces.decomp, seed)
}

fn insert_primary_initial_routing_coefficient_aliases(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    seed: &InitialSeedProjection,
) {
    let Some(routing) = seed.routing else {
        return;
    };
    for (symbol, value) in [
        (
            "route_skin_friction_coefficient_ko",
            routing.skin_friction_coefficient_ko,
        ),
        ("route_form_drag_coefficient", routing.form_drag_coefficient),
        (
            "route_roughness_element_height_m",
            routing.roughness_element_height_m,
        ),
        (
            "route_roughness_concentration",
            routing.roughness_concentration,
        ),
        (
            "route_vegetation_drag_coefficient",
            routing.vegetation_drag_coefficient,
        ),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
}

fn insert_primary_initial_growth_aliases(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        ("imngmt_seed", usize_to_f64("imngmt_seed", seed.imngmt)?),
        ("cancov", seed.cancov),
        ("inrcov", seed.inrcov),
        ("residue_cover_factor_cf", seed.residue_cover_factor),
        ("rilcov", seed.rilcov),
        ("rrinit", seed.rrinit),
        ("rspace", seed.rspace),
        ("management.initial.params.tillay1_m", seed.tillay1),
        ("management.initial.params.tillay2_m", seed.tillay2),
        ("width", seed.width),
        ("rtyp", usize_to_f64("rtyp_seed", seed.rtyp)?),
        ("bb_seed", seed.canopy_cover_coeff),
        ("bbb_seed", seed.canopy_height_curve),
        ("flivmx_seed", seed.flivmx),
        ("hmax_seed", seed.hmax),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
    Ok(())
}

fn insert_primary_initial_decomp_aliases(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    seed: &InitialSeedProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        ("iresd_seed", usize_to_f64("iresd_seed", seed.iresd)?),
        ("sumrtm_seed", seed.sumrtm),
        ("sumsrm_seed", seed.sumsrm),
        ("fact", seed.residue_flattening_factor),
        ("frost.runtime_residue_depth_m", seed.residue_depth_m),
        ("resdep", seed.residue_depth_m),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
    Ok(())
}

fn project_schedule_slot_surfaces(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
) -> Result<(), HillslopeRuntimeInputError> {
    for (slot_position, slot) in management.schedule.slots.iter().enumerate() {
        project_one_schedule_slot_surfaces(surfaces, management, slot_position + 1, slot)?;
    }

    Ok(())
}

fn project_one_schedule_slot_surfaces(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
    slot_index: usize,
    slot: &ManagementScheduleSlotData,
) -> Result<(), HillslopeRuntimeInputError> {
    validate_schedule_slot_shape(management, slot_index, slot)?;
    let ofe_index = slot.ofe_index + 1;
    insert_schedule_slot_symbols(&mut surfaces.schedule, slot_index, slot, ofe_index)?;

    for (crop_slot_position, yearly_ref) in slot.yearly_refs.iter().enumerate() {
        project_yearly_crop_slot_surfaces(
            surfaces,
            management,
            slot_index,
            crop_slot_position + 1,
            *yearly_ref,
        )?;
    }

    Ok(())
}

fn validate_schedule_slot_shape(
    management: &ManagementParseOutput,
    slot_index: usize,
    slot: &ManagementScheduleSlotData,
) -> Result<(), HillslopeRuntimeInputError> {
    if slot.crop_slots != slot.yearly_refs.len() {
        return Err(
            HillslopeRuntimeInputError::ManagementScheduleSlotArityMismatch {
                slot_index,
                crop_slots: slot.crop_slots,
                yearly_refs: slot.yearly_refs.len(),
            },
        );
    }

    let ofe_index = slot.ofe_index + 1;
    if ofe_index == 0 || ofe_index > management.topology_count {
        return Err(
            HillslopeRuntimeInputError::ManagementScheduleOfeIndexOutOfRange {
                slot_index,
                ofe_index,
                max_ofe_index: management.topology_count,
            },
        );
    }

    Ok(())
}

fn insert_schedule_slot_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    slot: &ManagementScheduleSlotData,
    ofe_index: usize,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_schedule_slot_symbol("rotation_index", slot_index),
            usize_to_f64("rotation_index", slot.rotation_index + 1)?,
        ),
        (
            pl_schedule_slot_symbol("year_in_rotation", slot_index),
            usize_to_f64("year_in_rotation", slot.year_in_rotation + 1)?,
        ),
        (
            pl_schedule_slot_symbol("ofe_index", slot_index),
            usize_to_f64("ofe_index", ofe_index)?,
        ),
        (
            pl_schedule_slot_symbol("crop_slots", slot_index),
            usize_to_f64("crop_slots", slot.crop_slots)?,
        ),
    ] {
        surface.insert(symbol, BoundaryValue::scalar(value));
    }
    Ok(())
}

fn project_yearly_crop_slot_surfaces(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    yearly_ref: usize,
) -> Result<(), HillslopeRuntimeInputError> {
    let yearly = yearly_scenario_for_slot(management, slot_index, crop_slot_index, yearly_ref)?;
    // The scenario-data variant is the authoritative landuse discriminant;
    // rangeland is already rejected at parse.
    let landuse = yearly.meta.landuse;
    match &yearly.data {
        YearlyScenarioData::Cropland(cropland) => project_yearly_cropland_slot(
            surfaces,
            management,
            slot_index,
            crop_slot_index,
            yearly_ref,
            landuse,
            cropland,
        ),
        YearlyScenarioData::Forest(forest) => project_yearly_forest_slot(
            surfaces,
            management,
            slot_index,
            crop_slot_index,
            yearly_ref,
            landuse,
            forest,
        ),
    }
}

fn project_yearly_cropland_slot(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    yearly_ref: usize,
    landuse: usize,
    cropland: &ManagementYearlyCroplandData,
) -> Result<(), HillslopeRuntimeInputError> {
    insert_yearly_schedule_symbols(
        &mut surfaces.schedule,
        slot_index,
        crop_slot_index,
        yearly_ref,
        landuse,
        cropland,
    )?;
    insert_yearly_growth_identity_symbols(
        &mut surfaces.growth,
        slot_index,
        crop_slot_index,
        cropland,
    )?;

    let plant_cropland =
        plant_cropland_for_yearly(management, slot_index, crop_slot_index, cropland)?;
    insert_schedule_routing_coefficient_symbols(
        &mut surfaces.schedule,
        slot_index,
        crop_slot_index,
        plant_cropland.routing,
    );
    project_growth_equation_symbols(
        &mut surfaces.growth,
        slot_index,
        crop_slot_index,
        plant_cropland,
    )?;
    project_decomposition_equation_symbols(
        &mut surfaces.decomp,
        slot_index,
        crop_slot_index,
        plant_cropland,
    )?;
    if slot_index == 1 && crop_slot_index == 1 {
        project_primary_crop_aliases_and_drain_controls(
            surfaces,
            management,
            slot_index,
            crop_slot_index,
            cropland,
            plant_cropland,
        )?;
    }

    match &cropland.branch {
        YearlyCroplandBranch::AnnualOrFallow(annual) => {
            project_annual_or_fallow_crop_slot(
                surfaces,
                slot_index,
                crop_slot_index,
                cropland,
                annual,
            )?;
        }
        YearlyCroplandBranch::Perennial(perennial) => {
            project_perennial_crop_slot(surfaces, slot_index, crop_slot_index, perennial)?;
        }
    }

    Ok(())
}

/// Cropping-system flag for a forest yearly slot: established perennial.
const FOREST_PERENNIAL_IMNGMT: usize = 2;
/// Perennial management option for a forest yearly slot: idle (no cut/graze;
/// stand management is deferred to WS-4).
const FOREST_IDLE_MGTOPT: usize = 3;

/// Project a forest yearly schedule slot. Emits the same schedule / growth /
/// decomposition symbol roots as the cropland perennial path (so the daily
/// growth kernel is unchanged) with forest-native operands: no surface-effect /
/// contour / drain references, established perennial `imngmt=2`, idle
/// `mgtopt=3`.
fn project_yearly_forest_slot(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    yearly_ref: usize,
    landuse: usize,
    forest: &ManagementYearlyForestData,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_schedule_slot_crop_symbol("yearly_ref", slot_index, crop_slot_index),
            usize_to_f64("yearly_ref", yearly_ref)?,
        ),
        (
            pl_schedule_slot_crop_symbol("lanuse", slot_index, crop_slot_index),
            usize_to_f64("lanuse", landuse)?,
        ),
        (
            pl_schedule_slot_crop_symbol("itype", slot_index, crop_slot_index),
            usize_to_f64("itype", forest.itype)?,
        ),
        (
            pl_schedule_slot_crop_symbol("tilseq", slot_index, crop_slot_index),
            0.0,
        ),
        (
            pl_schedule_slot_crop_symbol("conset", slot_index, crop_slot_index),
            0.0,
        ),
        (
            pl_schedule_slot_crop_symbol("drset", slot_index, crop_slot_index),
            0.0,
        ),
        (
            pl_schedule_slot_crop_symbol("imngmt", slot_index, crop_slot_index),
            usize_to_f64("imngmt", FOREST_PERENNIAL_IMNGMT)?,
        ),
    ] {
        surfaces
            .schedule
            .insert(symbol, BoundaryValue::scalar(value));
    }

    for (symbol, value) in [
        (
            pl_growth_slot_crop_symbol("itype", slot_index, crop_slot_index),
            usize_to_f64("itype", forest.itype)?,
        ),
        (
            pl_growth_slot_crop_symbol("imngmt", slot_index, crop_slot_index),
            usize_to_f64("imngmt", FOREST_PERENNIAL_IMNGMT)?,
        ),
    ] {
        surfaces.growth.insert(symbol, BoundaryValue::scalar(value));
    }

    let plant_forest = plant_forest_for_yearly(management, slot_index, crop_slot_index, forest)?;
    insert_schedule_routing_coefficient_symbols(
        &mut surfaces.schedule,
        slot_index,
        crop_slot_index,
        plant_forest.routing,
    );
    project_growth_equation_symbols_forest(
        &mut surfaces.growth,
        slot_index,
        crop_slot_index,
        plant_forest,
    )?;
    if let Some(forcing) = &plant_forest.surface_litter_forcing {
        surfaces
            .forest_litter_forcing
            .insert((slot_index, crop_slot_index), forcing.as_ref().clone());
    }
    project_decomposition_equation_symbols_forest(
        &mut surfaces.decomp,
        slot_index,
        crop_slot_index,
        plant_forest,
    )?;

    project_forest_perennial_schedule_symbols(surfaces, slot_index, crop_slot_index, forest)?;

    if slot_index == 1 && crop_slot_index == 1 {
        project_primary_growth_equation_aliases_forest(&mut surfaces.growth, plant_forest)?;
        project_primary_decomposition_equation_aliases_forest(&mut surfaces.decomp, plant_forest)?;
        // Forest carries no drain scenario; project the disabled drain controls.
        project_primary_drain_controls(
            &mut surfaces.schedule,
            management,
            slot_index,
            crop_slot_index,
            0,
        )?;
    }

    Ok(())
}

/// Emit the perennial-style schedule symbols for a forest slot (`jdharv`,
/// `jdplt`, `jdstop`, `rw`, `mgtopt`) plus the idle-management payload counts
/// (`ncut=0`, `ncycle=0`), matching the cropland perennial projection.
fn project_forest_perennial_schedule_symbols(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    slot_index: usize,
    crop_slot_index: usize,
    forest: &ManagementYearlyForestData,
) -> Result<(), HillslopeRuntimeInputError> {
    let jdharv =
        validate_projection_day("jdharv", slot_index, crop_slot_index, forest.jdharv, true)?;
    let jdplt = validate_projection_day("jdplt", slot_index, crop_slot_index, forest.jdplt, true)?;
    let jdstop =
        validate_projection_day("jdstop", slot_index, crop_slot_index, forest.jdstop, true)?;
    let rw = validate_projection_finite("rw", slot_index, crop_slot_index, forest.rw)?;

    for (symbol, value) in [
        (
            pl_growth_slot_crop_symbol("jdharv", slot_index, crop_slot_index),
            usize_to_f64("jdharv", jdharv)?,
        ),
        (
            pl_growth_slot_crop_symbol("jdplt", slot_index, crop_slot_index),
            usize_to_f64("jdplt", jdplt)?,
        ),
        (
            pl_growth_slot_crop_symbol("jdstop", slot_index, crop_slot_index),
            usize_to_f64("jdstop", jdstop)?,
        ),
        (
            pl_growth_slot_crop_symbol("rw", slot_index, crop_slot_index),
            rw,
        ),
        (
            pl_growth_slot_crop_symbol("mgtopt", slot_index, crop_slot_index),
            usize_to_f64("mgtopt", FOREST_IDLE_MGTOPT)?,
        ),
    ] {
        surfaces.growth.insert(symbol, BoundaryValue::scalar(value));
    }

    for (root, value) in [
        ("mgtopt", usize_to_f64("mgtopt", FOREST_IDLE_MGTOPT)?),
        ("ncut", 0.0),
        ("ncycle", 0.0),
    ] {
        surfaces.decomp.insert(
            pl_decomp_slot_crop_symbol(root, slot_index, crop_slot_index),
            BoundaryValue::scalar(value),
        );
    }

    Ok(())
}

fn insert_schedule_routing_coefficient_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    routing: Option<ManagementRoutingCoefficientExtension>,
) {
    let Some(routing) = routing else {
        return;
    };
    for (root, value) in [
        (
            "route_skin_friction_coefficient_ko",
            routing.skin_friction_coefficient_ko,
        ),
        ("route_form_drag_coefficient", routing.form_drag_coefficient),
        (
            "route_roughness_element_height_m",
            routing.roughness_element_height_m,
        ),
        (
            "route_roughness_concentration",
            routing.roughness_concentration,
        ),
        (
            "route_vegetation_drag_coefficient",
            routing.vegetation_drag_coefficient,
        ),
    ] {
        surface.insert(
            pl_schedule_slot_crop_symbol(root, slot_index, crop_slot_index),
            BoundaryValue::scalar(value),
        );
    }
}

/// Resolve the forest plant scenario referenced by a forest yearly slot
/// (`itype`). Fails closed on a dangling reference or a non-forest plant.
fn plant_forest_for_yearly<'a>(
    management: &'a ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    forest: &ManagementYearlyForestData,
) -> Result<&'a ManagementPlantForestData, HillslopeRuntimeInputError> {
    if forest.itype == 0 || forest.itype > management.registries.plants.len() {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "itype",
            slot_index,
            crop_slot_index,
            value: usize_to_f64("itype", forest.itype)?,
            allowed: "1..=plant_scenario_count",
        });
    }

    let plant = &management.registries.plants[forest.itype - 1];
    let PlantScenarioData::Forest(plant_forest) = &plant.data else {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "itype",
            slot_index,
            crop_slot_index,
            value: usize_to_f64("itype", forest.itype)?,
            allowed: "forest yearly slot must reference a forest plant scenario",
        });
    };
    Ok(plant_forest)
}

fn yearly_scenario_for_slot(
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    yearly_ref: usize,
) -> Result<&openwepp_input_contract::parsers::management::YearlyScenario, HillslopeRuntimeInputError>
{
    if yearly_ref == 0 || yearly_ref > management.registries.yearlies.len() {
        return Err(
            HillslopeRuntimeInputError::ManagementYearlyReferenceOutOfRange {
                slot_index,
                crop_slot_index,
                yearly_ref,
                max_yearly_ref: management.registries.yearlies.len(),
            },
        );
    }

    Ok(&management.registries.yearlies[yearly_ref - 1])
}

fn insert_yearly_schedule_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    yearly_ref: usize,
    landuse: usize,
    cropland: &ManagementYearlyCroplandData,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_schedule_slot_crop_symbol("yearly_ref", slot_index, crop_slot_index),
            usize_to_f64("yearly_ref", yearly_ref)?,
        ),
        (
            pl_schedule_slot_crop_symbol("lanuse", slot_index, crop_slot_index),
            usize_to_f64("lanuse", landuse)?,
        ),
        (
            pl_schedule_slot_crop_symbol("itype", slot_index, crop_slot_index),
            usize_to_f64("itype", cropland.itype)?,
        ),
        (
            pl_schedule_slot_crop_symbol("tilseq", slot_index, crop_slot_index),
            usize_to_f64("tilseq", cropland.tilseq)?,
        ),
        (
            pl_schedule_slot_crop_symbol("conset", slot_index, crop_slot_index),
            usize_to_f64("conset", cropland.conset)?,
        ),
        (
            pl_schedule_slot_crop_symbol("drset", slot_index, crop_slot_index),
            usize_to_f64("drset", cropland.drset)?,
        ),
        (
            pl_schedule_slot_crop_symbol("imngmt", slot_index, crop_slot_index),
            usize_to_f64("imngmt", cropland.imngmt)?,
        ),
    ] {
        surface.insert(symbol, BoundaryValue::scalar(value));
    }
    Ok(())
}

fn insert_yearly_growth_identity_symbols(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    cropland: &ManagementYearlyCroplandData,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        (
            pl_growth_slot_crop_symbol("itype", slot_index, crop_slot_index),
            usize_to_f64("itype", cropland.itype)?,
        ),
        (
            pl_growth_slot_crop_symbol("imngmt", slot_index, crop_slot_index),
            usize_to_f64("imngmt", cropland.imngmt)?,
        ),
    ] {
        surface.insert(symbol, BoundaryValue::scalar(value));
    }
    Ok(())
}

fn plant_cropland_for_yearly<'a>(
    management: &'a ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    cropland: &ManagementYearlyCroplandData,
) -> Result<&'a ManagementPlantCroplandData, HillslopeRuntimeInputError> {
    if cropland.itype == 0 || cropland.itype > management.registries.plants.len() {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "itype",
            slot_index,
            crop_slot_index,
            value: usize_to_f64("itype", cropland.itype)?,
            allowed: "1..=plant_scenario_count",
        });
    }

    let plant = &management.registries.plants[cropland.itype - 1];
    let PlantScenarioData::Cropland(plant_cropland) = &plant.data else {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "itype",
            slot_index,
            crop_slot_index,
            value: usize_to_f64("itype", cropland.itype)?,
            allowed: "cropland yearly slot must reference a cropland plant scenario",
        });
    };
    Ok(plant_cropland)
}

fn project_primary_crop_aliases_and_drain_controls(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    cropland: &ManagementYearlyCroplandData,
    plant_cropland: &ManagementPlantCroplandData,
) -> Result<(), HillslopeRuntimeInputError> {
    project_primary_growth_equation_aliases(&mut surfaces.growth, plant_cropland)?;
    project_primary_decomposition_equation_aliases(&mut surfaces.decomp, plant_cropland)?;
    project_primary_drain_controls(
        &mut surfaces.schedule,
        management,
        slot_index,
        crop_slot_index,
        cropland.drset,
    )
}

fn project_primary_drain_controls(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    management: &ManagementParseOutput,
    slot_index: usize,
    crop_slot_index: usize,
    drset: usize,
) -> Result<(), HillslopeRuntimeInputError> {
    surface.insert(
        BoundarySymbol::from("drset"),
        BoundaryValue::scalar(usize_to_f64("drset", drset)?),
    );
    if drset == 0 {
        surface.insert(
            BoundarySymbol::from("wb19_drain_enabled"),
            BoundaryValue::scalar(0.0),
        );
        return Ok(());
    }

    let max_drain_ref = management.registries.drains.len();
    if drset > max_drain_ref {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "drset",
            slot_index,
            crop_slot_index,
            value: usize_to_f64("drset", drset)?,
            allowed: "1..=drain_scenario_count",
        });
    }
    let drain = &management.registries.drains[drset - 1];
    let drain_depth = validate_enabled_drain_geometry(
        "wb19_drain_depth",
        slot_index,
        crop_slot_index,
        drain.ddrain,
    )?;
    let drain_spacing = validate_enabled_drain_geometry(
        "wb19_drain_spacing",
        slot_index,
        crop_slot_index,
        drain.sdrain,
    )?;
    let drain_diameter = validate_enabled_drain_geometry(
        "wb19_drain_diameter",
        slot_index,
        crop_slot_index,
        drain.drdiam,
    )?;
    for (symbol, value) in [
        ("wb19_drain_enabled", 1.0),
        ("wb19_drain_depth", drain_depth),
        ("wb19_drain_spacing", drain_spacing),
        ("wb19_drain_diameter", drain_diameter),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
    Ok(())
}

fn validate_enabled_drain_geometry(
    field: &'static str,
    slot_index: usize,
    crop_slot_index: usize,
    value: f64,
) -> Result<f64, HillslopeRuntimeInputError> {
    let value = validate_projection_non_negative(field, slot_index, crop_slot_index, value)?;
    if value <= 0.0 {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field,
            slot_index,
            crop_slot_index,
            value,
            allowed: "> 0.0 when wb19_drain_enabled=1",
        });
    }
    Ok(value)
}

fn project_annual_or_fallow_crop_slot(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    slot_index: usize,
    crop_slot_index: usize,
    cropland: &ManagementYearlyCroplandData,
    annual: &ManagementYearlyAnnualFallowData,
) -> Result<(), HillslopeRuntimeInputError> {
    let rw = validate_projection_finite("rw", slot_index, crop_slot_index, annual.rw)?;
    let jdharv =
        validate_projection_day("jdharv", slot_index, crop_slot_index, annual.jdharv, false)?;
    let jdplt = validate_projection_day("jdplt", slot_index, crop_slot_index, annual.jdplt, false)?;
    for (symbol, value) in [
        (
            pl_growth_slot_crop_symbol("jdharv", slot_index, crop_slot_index),
            usize_to_f64("jdharv", jdharv)?,
        ),
        (
            pl_growth_slot_crop_symbol("jdplt", slot_index, crop_slot_index),
            usize_to_f64("jdplt", jdplt)?,
        ),
        (
            pl_growth_slot_crop_symbol("rw", slot_index, crop_slot_index),
            rw,
        ),
    ] {
        surfaces.growth.insert(symbol, BoundaryValue::scalar(value));
    }

    surfaces.decomp.insert(
        pl_decomp_slot_crop_symbol("resmgt", slot_index, crop_slot_index),
        BoundaryValue::scalar(usize_to_f64("resmgt", annual.resmgt)?),
    );
    let annual_extension_projection = project_annual_extension_controls(
        slot_index,
        crop_slot_index,
        annual.resmgt,
        annual.extension.as_ref(),
    )?;
    project_annual_extension_symbols(
        &mut surfaces.decomp,
        slot_index,
        crop_slot_index,
        &annual_extension_projection,
    )?;

    if slot_index == 1 && crop_slot_index == 1 {
        project_primary_annual_crop_aliases(
            surfaces,
            cropland,
            annual,
            jdharv,
            jdplt,
            &annual_extension_projection,
        )?;
    }
    Ok(())
}

fn project_primary_annual_crop_aliases(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    cropland: &ManagementYearlyCroplandData,
    annual: &ManagementYearlyAnnualFallowData,
    jdharv: usize,
    jdplt: usize,
    annual_extension_projection: &AnnualExtensionProjection,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        ("itype", usize_to_f64("itype", cropland.itype)?),
        ("imngmt", usize_to_f64("imngmt", cropland.imngmt)?),
        ("jdharv", usize_to_f64("jdharv", jdharv)?),
        ("jdplt", usize_to_f64("jdplt", jdplt)?),
        ("rw", annual.rw),
    ] {
        surfaces
            .growth
            .insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
    surfaces.decomp.insert(
        BoundarySymbol::from("resmgt"),
        BoundaryValue::scalar(usize_to_f64("resmgt", annual.resmgt)?),
    );
    project_primary_annual_extension_aliases(&mut surfaces.decomp, annual_extension_projection)
}

fn project_perennial_crop_slot(
    surfaces: &mut PlRuntimeSurfaceBuilder,
    slot_index: usize,
    crop_slot_index: usize,
    perennial: &ManagementYearlyPerennialData,
) -> Result<(), HillslopeRuntimeInputError> {
    if perennial.mgtopt > 3 {
        return Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
            field: "mgtopt",
            value: perennial.mgtopt,
            allowed: "1..3",
        });
    }
    let rw = validate_projection_finite("rw", slot_index, crop_slot_index, perennial.rw)?;
    let jdharv = validate_projection_day(
        "jdharv",
        slot_index,
        crop_slot_index,
        perennial.jdharv,
        true,
    )?;
    let jdplt =
        validate_projection_day("jdplt", slot_index, crop_slot_index, perennial.jdplt, true)?;
    let jdstop = validate_projection_day(
        "jdstop",
        slot_index,
        crop_slot_index,
        perennial.jdstop,
        true,
    )?;
    for (symbol, value) in [
        (
            pl_growth_slot_crop_symbol("jdharv", slot_index, crop_slot_index),
            usize_to_f64("jdharv", jdharv)?,
        ),
        (
            pl_growth_slot_crop_symbol("jdplt", slot_index, crop_slot_index),
            usize_to_f64("jdplt", jdplt)?,
        ),
        (
            pl_growth_slot_crop_symbol("jdstop", slot_index, crop_slot_index),
            usize_to_f64("jdstop", jdstop)?,
        ),
        (
            pl_growth_slot_crop_symbol("rw", slot_index, crop_slot_index),
            rw,
        ),
        (
            pl_growth_slot_crop_symbol("mgtopt", slot_index, crop_slot_index),
            usize_to_f64("mgtopt", perennial.mgtopt)?,
        ),
    ] {
        surfaces.growth.insert(symbol, BoundaryValue::scalar(value));
    }

    surfaces.decomp.insert(
        pl_decomp_slot_crop_symbol("mgtopt", slot_index, crop_slot_index),
        BoundaryValue::scalar(usize_to_f64("mgtopt", perennial.mgtopt)?),
    );
    let (ncut, ncycle) = project_perennial_management_payload(
        &mut surfaces.decomp,
        slot_index,
        crop_slot_index,
        perennial,
    )?;
    surfaces.decomp.insert(
        pl_decomp_slot_crop_symbol("ncut", slot_index, crop_slot_index),
        BoundaryValue::scalar(usize_to_f64("ncut", ncut)?),
    );
    surfaces.decomp.insert(
        pl_decomp_slot_crop_symbol("ncycle", slot_index, crop_slot_index),
        BoundaryValue::scalar(usize_to_f64("ncycle", ncycle)?),
    );
    Ok(())
}

fn project_perennial_management_payload(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    perennial: &ManagementYearlyPerennialData,
) -> Result<(usize, usize), HillslopeRuntimeInputError> {
    match perennial.mgtopt {
        1 => project_perennial_cutday_payload(surface, slot_index, crop_slot_index, perennial),
        2 => project_perennial_grazing_payload(surface, slot_index, crop_slot_index, perennial),
        3 => validate_perennial_idle_payload(slot_index, crop_slot_index, perennial),
        _ => Err(HillslopeRuntimeInputError::UnsupportedPlManagementOption {
            field: "mgtopt",
            value: perennial.mgtopt,
            allowed: "1..3",
        }),
    }
}

fn project_perennial_cutday_payload(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    perennial: &ManagementYearlyPerennialData,
) -> Result<(usize, usize), HillslopeRuntimeInputError> {
    if perennial.cut_days.is_empty() {
        return Err(HillslopeRuntimeInputError::PlProjectionCardinalityInvalid {
            field: "ncut",
            slot_index,
            crop_slot_index,
            value: 0,
            expected: ">=1 for mgtopt=1",
        });
    }
    if !perennial.grazing_cycles.is_empty() {
        return Err(
            HillslopeRuntimeInputError::PlProjectionUnsupportedPayloadCombination {
                field: "grazing_cycles",
                slot_index,
                crop_slot_index,
                reason: "mgtopt=1 requires empty grazing_cycles",
            },
        );
    }

    project_perennial_cutday_symbols(surface, slot_index, crop_slot_index, perennial)?;
    Ok((perennial.cut_days.len(), 0))
}

fn project_perennial_grazing_payload(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    slot_index: usize,
    crop_slot_index: usize,
    perennial: &ManagementYearlyPerennialData,
) -> Result<(usize, usize), HillslopeRuntimeInputError> {
    if perennial.grazing_cycles.is_empty() {
        return Err(HillslopeRuntimeInputError::PlProjectionCardinalityInvalid {
            field: "ncycle",
            slot_index,
            crop_slot_index,
            value: 0,
            expected: ">=1 for mgtopt=2",
        });
    }
    if !perennial.cut_days.is_empty() {
        return Err(
            HillslopeRuntimeInputError::PlProjectionUnsupportedPayloadCombination {
                field: "cut_days",
                slot_index,
                crop_slot_index,
                reason: "mgtopt=2 requires empty cut_days",
            },
        );
    }

    project_perennial_grazing_cycle_symbols(surface, slot_index, crop_slot_index, perennial)?;
    Ok((0, perennial.grazing_cycles.len()))
}

fn validate_perennial_idle_payload(
    slot_index: usize,
    crop_slot_index: usize,
    perennial: &ManagementYearlyPerennialData,
) -> Result<(usize, usize), HillslopeRuntimeInputError> {
    if !perennial.cut_days.is_empty() {
        return Err(
            HillslopeRuntimeInputError::PlProjectionUnsupportedPayloadCombination {
                field: "cut_days",
                slot_index,
                crop_slot_index,
                reason: "mgtopt=3 requires empty cut_days",
            },
        );
    }
    if !perennial.grazing_cycles.is_empty() {
        return Err(
            HillslopeRuntimeInputError::PlProjectionUnsupportedPayloadCombination {
                field: "grazing_cycles",
                slot_index,
                crop_slot_index,
                reason: "mgtopt=3 requires empty grazing_cycles",
            },
        );
    }
    Ok((0, 0))
}

fn legacy_initial_residue_depth_m(
    landuse: usize,
    cover_factor: f64,
    stem_diameter_m: f64,
    inrcov: f64,
    rilcov: f64,
    rspace_m: f64,
    width_m: f64,
) -> Result<f64, HillslopeRuntimeInputError> {
    let cover_factor = validate_projection_positive("cf", 0, 0, cover_factor)?;
    let stem_diameter_m = validate_projection_non_negative("diam", 0, 0, stem_diameter_m)?;
    let inrcov = inrcov.min(0.999);
    let rilcov = rilcov.min(0.999);
    let rspace_m = if rspace_m <= 0.0 { 1.0 } else { rspace_m };
    let width_m = width_m.min(rspace_m);
    let wght1 = (rspace_m - width_m) / rspace_m;
    let rill_mass_kg_m2 = if rilcov <= 0.0 {
        0.0
    } else {
        (1.0 - rilcov).ln() / -cover_factor
    };
    let interrill_mass_kg_m2 = if inrcov <= 0.0 {
        0.0
    } else {
        (1.0 - inrcov).ln() / -cover_factor
    };
    let ground_residue_mass_kg_m2 = wght1 * interrill_mass_kg_m2 + (1.0 - wght1) * rill_mass_kg_m2;
    let conversion_factor = legacy_residue_depth_conversion_factor(landuse, stem_diameter_m);
    if conversion_factor <= 0.0 {
        Ok(0.0)
    } else {
        Ok(ground_residue_mass_kg_m2 / (conversion_factor * 100.0))
    }
}

fn legacy_residue_depth_conversion_factor(landuse: usize, stem_diameter_m: f64) -> f64 {
    if landuse == 1 {
        if (0.03..=0.06).contains(&stem_diameter_m) {
            0.174
        } else if (0.007..0.03).contains(&stem_diameter_m) {
            0.6
        } else if (0.001..0.007).contains(&stem_diameter_m) {
            0.3
        } else {
            0.6
        }
    } else {
        0.6
    }
}

#[derive(Debug, Clone, PartialEq)]
struct PrimaryInitialLiveCanopyInputs {
    imngmt: usize,
    jdharv: usize,
    jdplt: usize,
    cancov: f64,
    bb: f64,
    bbb: f64,
    hmax: f64,
    xmxlai: f64,
    gddmax: f64,
    rsr: f64,
    rdmax: f64,
    rtmmax: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PrimaryInitialCanopyGeometry {
    vdmt: f64,
    canhgt: f64,
    lai: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PrimaryInitialLiveCanopyState {
    cancov: f64,
    sumgdd: f64,
    vdmt: f64,
    canhgt: f64,
    lai: f64,
    rtmass: f64,
    rtd: f64,
}

fn apply_primary_initial_live_canopy_assimilation(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
) -> Result<(), HillslopeRuntimeInputError> {
    let inputs = read_primary_initial_live_canopy_inputs(surface)?;
    let state = compute_primary_initial_live_canopy_state(&inputs)?;
    write_primary_initial_live_canopy_state(surface, state);
    Ok(())
}

fn read_primary_initial_live_canopy_inputs(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
) -> Result<PrimaryInitialLiveCanopyInputs, HillslopeRuntimeInputError> {
    Ok(PrimaryInitialLiveCanopyInputs {
        imngmt: read_primary_growth_usize(surface, "imngmt")?,
        jdharv: read_primary_growth_usize(surface, "jdharv")?,
        jdplt: read_primary_growth_usize(surface, "jdplt")?,
        cancov: read_primary_state_scalar(surface, "cancov")?,
        bb: read_primary_growth_f64(surface, "bb")?,
        bbb: read_primary_growth_f64(surface, "bbb")?,
        hmax: read_primary_growth_f64(surface, "hmax")?,
        xmxlai: read_primary_growth_f64(surface, "xmxlai")?,
        gddmax: read_primary_growth_f64(surface, "gddmax")?,
        rsr: read_primary_growth_f64(surface, "rsr")?,
        rdmax: read_primary_growth_f64(surface, "rdmax")?,
        rtmmax: read_primary_growth_f64(surface, "rtmmax")?,
    })
}

fn read_primary_growth_usize(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
    field: &'static str,
) -> Result<usize, HillslopeRuntimeInputError> {
    let slot_index = 1;
    let crop_slot_index = 1;
    projection_usize_from_surface(
        surface,
        &pl_growth_slot_crop_symbol(field, slot_index, crop_slot_index),
        field,
        slot_index,
        crop_slot_index,
    )
}

fn read_primary_growth_f64(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
    field: &'static str,
) -> Result<f64, HillslopeRuntimeInputError> {
    let slot_index = 1;
    let crop_slot_index = 1;
    projection_f64_from_surface(
        surface,
        &pl_growth_slot_crop_symbol(field, slot_index, crop_slot_index),
        field,
        slot_index,
        crop_slot_index,
    )
}

fn read_primary_state_scalar(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
    field: &'static str,
) -> Result<f64, HillslopeRuntimeInputError> {
    let slot_index = 1;
    let crop_slot_index = 1;
    projection_f64_from_surface(
        surface,
        &BoundarySymbol::from(field),
        field,
        slot_index,
        crop_slot_index,
    )
}

fn compute_primary_initial_live_canopy_state(
    inputs: &PrimaryInitialLiveCanopyInputs,
) -> Result<PrimaryInitialLiveCanopyState, HillslopeRuntimeInputError> {
    let cancov = normalized_primary_initial_cancov(inputs);
    let geometry = compute_primary_initial_canopy_geometry(inputs, cancov)?;
    let (rtd, rtmass) = compute_primary_initial_root_state(inputs, cancov, geometry);
    let sumgdd = compute_primary_initial_sumgdd(inputs, geometry.lai);
    let state = PrimaryInitialLiveCanopyState {
        cancov,
        sumgdd,
        vdmt: geometry.vdmt,
        canhgt: geometry.canhgt,
        lai: geometry.lai,
        rtmass,
        rtd,
    };
    validate_primary_initial_live_canopy_state(state)?;
    Ok(state)
}

fn normalized_primary_initial_cancov(inputs: &PrimaryInitialLiveCanopyInputs) -> f64 {
    let mut cancov = inputs.cancov;
    if inputs.imngmt == 3
        || (inputs.imngmt == 1 && inputs.jdplt < inputs.jdharv)
        || (inputs.imngmt == 2 && inputs.jdplt > 0)
    {
        cancov = 0.0;
    }
    if cancov >= PL_GROWTH_CANCOV_MAX {
        cancov = PL_GROWTH_CANCOV_MAX;
    }
    cancov
}

fn compute_primary_initial_canopy_geometry(
    inputs: &PrimaryInitialLiveCanopyInputs,
    cancov: f64,
) -> Result<PrimaryInitialCanopyGeometry, HillslopeRuntimeInputError> {
    if cancov <= 0.0 {
        return Ok(PrimaryInitialCanopyGeometry {
            vdmt: 0.0,
            canhgt: 0.0,
            lai: 0.0,
        });
    }

    validate_positive_initial_canopy_driver("bb", inputs.bb)?;
    validate_positive_initial_canopy_driver("xmxlai", inputs.xmxlai)?;
    let vdmt = ((1.0 - cancov).ln() / -inputs.bb).max(0.0);
    let canhgt = (1.0 - (-inputs.bbb * vdmt).exp()) * inputs.hmax;
    let lai = compute_primary_initial_lai(inputs, vdmt);
    validate_primary_initial_lai(lai)?;
    Ok(PrimaryInitialCanopyGeometry { vdmt, canhgt, lai })
}

fn validate_positive_initial_canopy_driver(
    field: &'static str,
    value: f64,
) -> Result<(), HillslopeRuntimeInputError> {
    let slot_index = 1;
    let crop_slot_index = 1;
    if value <= 0.0 {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field,
            slot_index,
            crop_slot_index,
            value,
            allowed: ">0.0 when initial cancov > 0.0",
        });
    }
    Ok(())
}

fn compute_primary_initial_lai(inputs: &PrimaryInitialLiveCanopyInputs, vdmt: f64) -> f64 {
    if inputs.imngmt == 1 {
        inputs.xmxlai * vdmt
            / (vdmt + PL_GROWTH_ANNUAL_LAI_A * (-PL_GROWTH_ANNUAL_LAI_B * vdmt).exp())
    } else {
        inputs.xmxlai * vdmt
            / (vdmt + PL_GROWTH_PERENNIAL_LAI_A * (-PL_GROWTH_PERENNIAL_LAI_B * vdmt).exp())
    }
}

fn validate_primary_initial_lai(lai: f64) -> Result<(), HillslopeRuntimeInputError> {
    if !lai.is_finite() || lai < 0.0 {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field: "lai",
            slot_index: 1,
            crop_slot_index: 1,
            value: lai,
            allowed: "finite and >=0.0 after initial cancov assimilation",
        });
    }
    Ok(())
}

fn compute_primary_initial_root_state(
    inputs: &PrimaryInitialLiveCanopyInputs,
    cancov: f64,
    geometry: PrimaryInitialCanopyGeometry,
) -> (f64, f64) {
    if inputs.imngmt == 2 && inputs.jdplt == 0 {
        (inputs.rdmax, inputs.rtmmax)
    } else if inputs.imngmt == 1 && cancov > 0.0 {
        (inputs.rsr * geometry.canhgt, inputs.rsr * geometry.vdmt)
    } else {
        (0.0, 0.0)
    }
}

fn compute_primary_initial_sumgdd(inputs: &PrimaryInitialLiveCanopyInputs, lai: f64) -> f64 {
    if lai > 0.0 && inputs.xmxlai > 0.0 && inputs.gddmax > 0.0 {
        inputs.gddmax * lai / inputs.xmxlai
    } else {
        0.0
    }
}

fn validate_primary_initial_live_canopy_state(
    state: PrimaryInitialLiveCanopyState,
) -> Result<(), HillslopeRuntimeInputError> {
    for (symbol, value) in [
        ("sumgdd", state.sumgdd),
        ("vdmt", state.vdmt),
        ("canhgt", state.canhgt),
        ("lai", state.lai),
        ("rtmass", state.rtmass),
        ("rtd", state.rtd),
    ] {
        if !value.is_finite() || value < 0.0 {
            return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
                field: symbol,
                slot_index: 1,
                crop_slot_index: 1,
                value,
                allowed: "finite and >=0.0 after initial live-canopy assimilation",
            });
        }
    }
    Ok(())
}

fn write_primary_initial_live_canopy_state(
    surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
    state: PrimaryInitialLiveCanopyState,
) {
    surface.insert(
        BoundarySymbol::from("cancov"),
        BoundaryValue::scalar(state.cancov),
    );
    for (symbol, value) in [
        ("sumgdd", state.sumgdd),
        ("vdmt", state.vdmt),
        ("canhgt", state.canhgt),
        ("lai", state.lai),
        ("rtmass", state.rtmass),
        ("rtd", state.rtd),
    ] {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }
}

fn projection_f64_from_surface(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
    symbol: &BoundarySymbol,
    field: &'static str,
    slot_index: usize,
    crop_slot_index: usize,
) -> Result<f64, HillslopeRuntimeInputError> {
    let Some(value) = surface.get(symbol).map(|value| (*value).as_f64()) else {
        return Err(HillslopeRuntimeInputError::NonFinitePlProjectionField {
            field,
            slot_index,
            crop_slot_index,
            value: f64::NAN,
        });
    };
    if !value.is_finite() {
        return Err(HillslopeRuntimeInputError::NonFinitePlProjectionField {
            field,
            slot_index,
            crop_slot_index,
            value,
        });
    }
    Ok(value)
}

fn projection_usize_from_surface(
    surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
    symbol: &BoundarySymbol,
    field: &'static str,
    slot_index: usize,
    crop_slot_index: usize,
) -> Result<usize, HillslopeRuntimeInputError> {
    let value = projection_f64_from_surface(surface, symbol, field, slot_index, crop_slot_index)?;
    if value < 0.0 || (value.fract()).abs() > f64::EPSILON {
        return Err(HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field,
            slot_index,
            crop_slot_index,
            value,
            allowed: "non-negative integer scalar",
        });
    }
    format!("{value:.0}").parse::<usize>().map_err(|_| {
        HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
            field,
            slot_index,
            crop_slot_index,
            value,
            allowed: "non-negative integer scalar representable as usize",
        }
    })
}

#[cfg(test)]
mod cqr_row3_management_tests {
    use super::*;
    use openwepp_input_contract::parsers::management::{
        DrainScenario, ManagementParseOutput, ManagementScenarioRegistries, ManagementSchedule,
        ManagementSectionCounts, ManagementSectionMeta, ScenarioMeta,
    };

    fn scenario_meta(name: &str) -> ScenarioMeta {
        ScenarioMeta {
            name: name.to_string(),
            description: [String::new(), String::new(), String::new()],
            landuse: 1,
        }
    }

    fn management_meta() -> ManagementSectionMeta {
        ManagementSectionMeta {
            name: "management".to_string(),
            description: [String::new(), String::new(), String::new()],
            nofes: 1,
        }
    }

    fn drain_scenario(ddrain: f64, sdrain: f64, drdiam: f64) -> DrainScenario {
        DrainScenario {
            meta: scenario_meta("drain"),
            ddrain,
            drainc: 0.0,
            drdiam,
            sdrain,
        }
    }

    fn management_with_drains(drains: Vec<DrainScenario>) -> ManagementParseOutput {
        ManagementParseOutput {
            datver: "98.4".to_string(),
            topology_count: 1,
            declared_total_years: 1,
            section_counts: ManagementSectionCounts {
                ncrop: 0,
                nop: 0,
                nini: 0,
                nseq: 0,
                ncnt: 0,
                ndrain: drains.len(),
                nscen: 0,
            },
            registries: ManagementScenarioRegistries {
                plants: Vec::new(),
                operations: Vec::new(),
                initials: Vec::new(),
                surfaces: Vec::new(),
                contours: Vec::new(),
                drains,
                yearlies: Vec::new(),
                management_meta: management_meta(),
            },
            schedule: ManagementSchedule {
                ofe_initial_refs: Vec::new(),
                rotation_repeats: 0,
                rotation_years: 0,
                slots: Vec::new(),
            },
        }
    }

    fn scalar(surface: &BTreeMap<BoundarySymbol, BoundaryValue>, symbol: &str) -> f64 {
        surface
            .get(&BoundarySymbol::from(symbol))
            .unwrap_or_else(|| panic!("missing scalar {symbol}"))
            .as_f64()
    }

    fn assert_scalar(
        surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
        symbol: &str,
        expected: f64,
    ) {
        let actual = scalar(surface, symbol);
        assert!(
            (actual - expected).abs() <= f64::EPSILON,
            "{symbol}: expected {expected}, observed {actual}"
        );
    }

    #[test]
    fn cqr_row3_project_primary_drain_controls_disables_absent_drain() {
        let management = management_with_drains(Vec::new());
        let mut surface = BTreeMap::new();

        project_primary_drain_controls(&mut surface, &management, 1, 1, 0).unwrap();

        assert_scalar(&surface, "drset", 0.0);
        assert_scalar(&surface, "wb19_drain_enabled", 0.0);
        assert!(!surface.contains_key(&BoundarySymbol::from("wb19_drain_depth")));
        assert!(!surface.contains_key(&BoundarySymbol::from("wb19_drain_spacing")));
        assert!(!surface.contains_key(&BoundarySymbol::from("wb19_drain_diameter")));
    }

    #[test]
    fn cqr_row3_project_primary_drain_controls_projects_enabled_geometry() {
        let management = management_with_drains(vec![drain_scenario(1.25, 2.5, 0.75)]);
        let mut surface = BTreeMap::new();

        project_primary_drain_controls(&mut surface, &management, 2, 3, 1).unwrap();

        assert_scalar(&surface, "drset", 1.0);
        assert_scalar(&surface, "wb19_drain_enabled", 1.0);
        assert_scalar(&surface, "wb19_drain_depth", 1.25);
        assert_scalar(&surface, "wb19_drain_spacing", 2.5);
        assert_scalar(&surface, "wb19_drain_diameter", 0.75);
    }

    #[test]
    fn cqr_row3_project_primary_drain_controls_rejects_dangling_reference() {
        let management = management_with_drains(vec![drain_scenario(1.25, 2.5, 0.75)]);
        let mut surface = BTreeMap::new();

        let err = project_primary_drain_controls(&mut surface, &management, 4, 5, 2)
            .expect_err("dangling drain reference must fail closed");

        assert!(matches!(
            err,
            HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
                field: "drset",
                slot_index: 4,
                crop_slot_index: 5,
                value: 2.0,
                allowed: "1..=drain_scenario_count"
            }
        ));
    }

    #[test]
    fn native_projection_retains_signed_geometry_and_exports_normalized_aliases() {
        let source: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261221-native-watershed-handoff-001/inputs/handoff-comparison/input.json"
        )))
        .expect("actual native fixture JSON");
        let text = source["lanes"][0]["vegetated"]["management_utf8"]
            .as_str()
            .expect("actual management text");
        let rspace = "175.00000 0.02000 0.20000 0.01000 0.00000";
        let width = "0.00000 0.00000 0.10000 0.20000 0.00000";
        assert_eq!(text.matches(rspace).count(), 1, "one rspace source row");
        assert_eq!(text.matches(width).count(), 1, "one width source row");
        let signed_text = text
            .replacen(rspace, "175.00000 0.02000 0.20000 0.01000 -0.80000", 1)
            .replacen(width, "0.00000 0.00000 0.10000 0.20000 -0.10000", 1);
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            &signed_text,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("actual management parses");
        let initial = &management.registries.initials[management.schedule.ofe_initial_refs[0] - 1];
        let InitialScenarioData::Cropland(initial) = &initial.data else {
            panic!("fixture initial is cropland");
        };
        assert_eq!(initial.rtyp, 1);
        let surfaces = build_hillslope_pl_runtime_surfaces_from_management(&management)
            .expect("signed finite geometry normalizes");
        let seed = surfaces.native_cropland_residue_seed.expect("native seed");
        assert_eq!(seed.raw_rspace_m.to_bits(), (-0.8_f64).to_bits());
        assert_eq!(seed.raw_width_m.to_bits(), (-0.1_f64).to_bits());
        assert_eq!(seed.rspace_m.to_bits(), 1.0_f64.to_bits());
        assert_eq!(seed.width_m.to_bits(), 0.15_f64.to_bits());
        assert_eq!(scalar(&surfaces.pl_growth_surface, "rspace").to_bits(), 1.0_f64.to_bits());
        assert_eq!(scalar(&surfaces.pl_growth_surface, "width").to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn cqr_row3_project_primary_drain_controls_rejects_zero_geometry() {
        let management = management_with_drains(vec![drain_scenario(1.25, 0.0, 0.75)]);
        let mut surface = BTreeMap::new();

        let err = project_primary_drain_controls(&mut surface, &management, 6, 7, 1)
            .expect_err("enabled drain with zero spacing must fail closed");

        assert!(matches!(
            err,
            HillslopeRuntimeInputError::PlProjectionFieldOutOfDomain {
                field: "wb19_drain_spacing",
                slot_index: 6,
                crop_slot_index: 7,
                value: 0.0,
                allowed: "> 0.0 when wb19_drain_enabled=1"
            }
        ));
    }

    const FOREST_MAN: &str = "ow-lanuse-1
1
1
1
Forest_High_Severity_Fire
Native forest lanuse mode
openWEPP DFF-WS1
(null)
3 # Landuse - <Forest>
forest_high_sev_fire
14.0 3.0 0.0 2.0 0.45
17.0 0.2 0.42 0.0 0.5
20.0 0.1 90.0 0.33 0.2
2.0 0.3 1.0 1.0
5.0 0.005
0.0 0.0
-5.0 5.0 0.2 0.1
0.0 0.0 0.0 0.0
0.0 0.0 0.0 0.0
0.02 2.0 8.0 500.0
0
1
Forest_Initial
Established forest initial condition
openWEPP DFF-WS1
(null)
3 # Landuse - <Forest>
0.4 0.3 0.3 0.06
1
2
0.0 0.0
0.2 0.2
0
0
0
1
Forest_Year
(null)
(null)
(null)
3 # Landuse - <Forest>
1
0
0
0
2
0
0
0
0.0
3
Forest_Management
description 1
description 2
description 3
1
1
1
1
1
1
";

    fn forest_growth_scalar(surfaces: &HillslopePlRuntimeSurfaces, root: &str) -> f64 {
        let symbol = pl_growth_slot_crop_symbol(root, 1, 1);
        surfaces
            .pl_growth_surface
            .get(&symbol)
            .unwrap_or_else(|| panic!("missing forest growth symbol {symbol}"))
            .as_f64()
    }

    #[test]
    fn forest_lanuse_projects_full_growth_symbol_surface() {
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            FOREST_MAN,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("native forest management should parse");

        let surfaces = build_hillslope_pl_runtime_surfaces_from_management(&management)
            .expect("forest management should project the runtime surfaces");

        // The 19 growth-kernel symbols are emitted at slot 1 / crop 1 with the
        // forest operands (lookup-owned values reconciled with the authoritative
        // `forest high sev fire` row).
        assert_scalar_close(forest_growth_scalar(&surfaces, "itype"), 1.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "bb"), 14.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "bbb"), 3.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "btemp"), 2.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "otemp"), 20.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "gddmax"), 0.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "dlai"), 0.5);
        assert_scalar_close(forest_growth_scalar(&surfaces, "dropfc"), 1.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "decfct"), 1.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "xmxlai"), 2.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "rdmax"), 0.3);
        assert_scalar_close(forest_growth_scalar(&surfaces, "rsr"), 0.33);
        assert_scalar_close(forest_growth_scalar(&surfaces, "rtmmax"), 0.2);
        assert_scalar_close(forest_growth_scalar(&surfaces, "spriod"), 90.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "flivmx"), 17.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "hmax"), 0.2);
        assert_scalar_close(forest_growth_scalar(&surfaces, "hi"), 0.42);
        assert_scalar_close(forest_growth_scalar(&surfaces, "extnct"), 0.45);
        assert_scalar_close(forest_growth_scalar(&surfaces, "beinp"), 0.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "pltol"), 0.1);

        // Perennial schedule identity (imngmt=2, mgtopt=3 idle).
        assert_scalar_close(forest_growth_scalar(&surfaces, "imngmt"), 2.0);
        assert_scalar_close(forest_growth_scalar(&surfaces, "mgtopt"), 3.0);

        // Decomposition surface.
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_decomp_surface,
                &pl_decomp_slot_crop_symbol("oratea", 1, 1),
            ),
            0.0,
        );

        // Initial-condition seed symbols (cover/roughness first-class).
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_growth_surface,
                &pl_growth_ofe_symbol("cancov_seed", 1),
            ),
            0.4,
        );
        // GAP-SED-009 ground-cover authority: the forest residue plant's
        // `cf` must project as `residue_cover_factor_cf` (fixture value
        // 5.0) — the erosion cover-seeding consumer defaults a missing
        // symbol to 0.0 (zero ground pools), so this surface must never
        // silently vanish.
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_growth_surface,
                &slope_ofe_symbol("residue_cover_factor_cf", 1),
            ),
            5.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_growth_surface,
                &pl_growth_ofe_symbol("bb_seed", 1),
            ),
            14.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_growth_surface,
                &pl_growth_ofe_symbol("hmax_seed", 1),
            ),
            0.2,
        );

        // Primary (non-slotted) growth aliases and the assimilated cancov state.
        assert_scalar_close(
            scalar_at(&surfaces.pl_growth_surface, &BoundarySymbol::from("xmxlai")),
            2.0,
        );
        assert!(
            surfaces
                .pl_growth_surface
                .contains_key(&BoundarySymbol::from("cancov")),
            "primary cancov state should be present after live-canopy assimilation"
        );
    }

    #[test]
    fn canonical_winter_wheat_ofe_one_has_positive_source_bound_initial_biology() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/infile/management/canonical_rotation_nonzero_98_4.man");
        let management = openwepp_input_contract::parsers::management::parse_management_from_path(
            &fixture,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("canonical winter-wheat source parses");
        let surfaces = build_hillslope_pl_runtime_surfaces_for_management_ofe(&management, 1)
            .expect("first OFE projection");
        let state = surfaces
            .direct_initial_growth_state()
            .expect("source-bound initial biology");
        eprintln!(
            "winter-wheat initial: biomass={:.17} lai={:.17} root_depth_m={:.17} root_mass={:.17} canopy_cover={:.17}",
            state.live_biomass_kg_m2,
            state.leaf_area_index,
            state.root_depth_m,
            state.root_mass_kg_m2,
            state.canopy_cover_fraction,
        );
        assert!(state.live_biomass_kg_m2 > 0.0);
        assert!(state.leaf_area_index > 0.0);
        assert!(state.root_depth_m > 0.0);
    }

    #[test]
    fn native_lanuse_routing_coefficients_project_to_ofe_symbols() {
        let management_text = FOREST_MAN.replace(
            "0.02 2.0 8.0 500.0\n0\n1\n",
            "0.02 2.0 8.0 500.0\nrouting_coefficients\n500.0 1.25 0.06 0.2 0.7\n0\n1\n",
        );
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            &management_text,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("native forest routing extension should parse");

        let surfaces = build_hillslope_pl_runtime_surfaces_from_management(&management)
            .expect("native routing coefficients should project");

        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_skin_friction_coefficient_ko", 1),
            ),
            500.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_form_drag_coefficient", 1),
            ),
            1.25,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_roughness_element_height_m", 1),
            ),
            0.06,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_roughness_concentration", 1),
            ),
            0.2,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_vegetation_drag_coefficient", 1),
            ),
            0.7,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &pl_schedule_slot_crop_symbol("route_skin_friction_coefficient_ko", 1, 1),
            ),
            500.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &pl_schedule_slot_crop_symbol("route_form_drag_coefficient", 1, 1),
            ),
            1.25,
        );
    }

    #[test]
    fn disturbed_native_route_coefficients_project_to_ofe_symbols() {
        let management_text =
            include_str!("../../../../tests/fixtures/disturbed_native_route_coefficients/p1.man");
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            management_text,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("Disturbed native cropland routing fixture should parse");

        let surfaces = build_hillslope_pl_runtime_surfaces_from_management(&management)
            .expect("Disturbed native routing coefficients should project");

        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_skin_friction_coefficient_ko", 1),
            ),
            490.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_form_drag_coefficient", 1),
            ),
            0.4,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_roughness_element_height_m", 1),
            ),
            0.016,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_roughness_concentration", 1),
            ),
            0.05,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &slope_ofe_symbol("route_vegetation_drag_coefficient", 1),
            ),
            0.2,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &pl_schedule_slot_crop_symbol("route_skin_friction_coefficient_ko", 1, 1),
            ),
            490.0,
        );
        assert_scalar_close(
            scalar_at(
                &surfaces.pl_schedule_surface,
                &pl_schedule_slot_crop_symbol("route_form_drag_coefficient", 1, 1),
            ),
            0.4,
        );
    }

    fn scalar_at(
        surface: &BTreeMap<BoundarySymbol, BoundaryValue>,
        symbol: &BoundarySymbol,
    ) -> f64 {
        surface
            .get(symbol)
            .unwrap_or_else(|| panic!("missing symbol {symbol}"))
            .as_f64()
    }

    fn assert_scalar_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1.0e-9,
            "expected {expected}, observed {actual}"
        );
    }
}
