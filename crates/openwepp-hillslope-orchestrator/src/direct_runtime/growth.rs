use crate::constants::{
    PL_GROWTH_ANNUAL_LAI_A, PL_GROWTH_ANNUAL_LAI_B, PL_GROWTH_CANCOV_MAX, PL_GROWTH_DDM_SCALE,
    PL_GROWTH_GDMAX_MONTH_DAY_STARTS, PL_GROWTH_GDMAX_MONTH_LENGTHS, PL_GROWTH_GDMAX_YEAR_END_DAY,
    PL_GROWTH_PAR_LAI_OFFSET, PL_GROWTH_PAR_RAD_SCALE, PL_GROWTH_PERENNIAL_LAI_A,
    PL_GROWTH_PERENNIAL_LAI_B, PL_GROWTH_ROOT_DEPTH_CURVE_A, PL_GROWTH_ROOT_DEPTH_CURVE_B,
    WB11_ZERO_THRESHOLD,
};

use super::{
    DIRECT_AUDIT, DIRECT_R5D_ANNUAL_GROWTH_PHASE_SPAN_COUNT,
    DIRECT_R5D_PERENNIAL_GROWTH_PHASE_SPAN_COUNT, DirectDayFrame, DirectRuntimeError,
    validate_finite, validate_nonnegative_direct_m,
};

fn direct_growth_canopy_height_m(
    total_aboveground_biomass_kg_m2: f64,
    canopy_height_coefficient_m2_kg: f64,
    maximum_canopy_height_m: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_nonnegative_direct_m(
        "growth.canopy_height_total_aboveground_biomass_kg_m2",
        total_aboveground_biomass_kg_m2,
    )?;
    validate_nonnegative_direct_m(
        "growth.canopy_height_coefficient_m2_kg",
        canopy_height_coefficient_m2_kg,
    )?;
    validate_nonnegative_direct_m("growth.maximum_canopy_height_m", maximum_canopy_height_m)?;
    if total_aboveground_biomass_kg_m2 == 0.0 || maximum_canopy_height_m == 0.0 {
        return Ok(0.0);
    }
    let exponent_magnitude = canopy_height_coefficient_m2_kg * total_aboveground_biomass_kg_m2;
    validate_finite(
        "growth.canopy_height_exponent_magnitude",
        exponent_magnitude,
    )?;
    let canopy_height_fraction = 1.0 - (-exponent_magnitude).exp();
    validate_finite("growth.canopy_height_fraction", canopy_height_fraction)?;
    let canopy_height_m = canopy_height_fraction * maximum_canopy_height_m;
    validate_nonnegative_direct_m("growth.canopy_height_m", canopy_height_m)?;
    if canopy_height_m > maximum_canopy_height_m {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.canopy_height_m",
        });
    }
    Ok(canopy_height_m)
}

/// Validate selected-crop canopy-height parameters before native GSI mutation.
pub fn validate_direct_native_canopy_height_parameters(
    canopy_height_coefficient_m2_kg: f64,
    maximum_canopy_height_m: f64,
) -> Result<(), DirectRuntimeError> {
    validate_finite(
        "growth.native_canopy_height_coefficient_m2_kg",
        canopy_height_coefficient_m2_kg,
    )?;
    if canopy_height_coefficient_m2_kg <= 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.native_canopy_height_coefficient_m2_kg",
        });
    }
    validate_finite(
        "growth.native_maximum_canopy_height_m",
        maximum_canopy_height_m,
    )?;
    if maximum_canopy_height_m <= 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.native_maximum_canopy_height_m",
        });
    }
    Ok(())
}

/// Compute SC-PLANT-001 native height from checked `Bt = Bs + Bf`.
pub fn direct_native_canopy_height_m(
    live_foliar_biomass_kg_m2: f64,
    structural_biomass_kg_m2: f64,
    canopy_height_coefficient_m2_kg: f64,
    maximum_canopy_height_m: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_direct_native_canopy_height_parameters(
        canopy_height_coefficient_m2_kg,
        maximum_canopy_height_m,
    )?;
    validate_nonnegative_direct_m(
        "growth.native_live_foliar_biomass_kg_m2",
        live_foliar_biomass_kg_m2,
    )?;
    validate_nonnegative_direct_m(
        "growth.native_structural_biomass_kg_m2",
        structural_biomass_kg_m2,
    )?;
    let total_aboveground_biomass_kg_m2 = live_foliar_biomass_kg_m2 + structural_biomass_kg_m2;
    validate_finite(
        "growth.native_total_aboveground_biomass_kg_m2",
        total_aboveground_biomass_kg_m2,
    )?;
    let canopy_height_m = direct_growth_canopy_height_m(
        total_aboveground_biomass_kg_m2,
        canopy_height_coefficient_m2_kg,
        maximum_canopy_height_m,
    )?;
    if total_aboveground_biomass_kg_m2 > 0.0 && canopy_height_m <= 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.native_canopy_height_m",
        });
    }
    Ok(canopy_height_m)
}

impl DirectDayFrame {
    pub fn run_r5d_annual_growth_phase(
        &mut self,
    ) -> Result<DirectGrowthSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        DIRECT_AUDIT.record_direct_phase_entry();

        let growth = self.compute_r5d_annual_growth()?;
        DIRECT_AUDIT.record_direct_compute_operation();

        self.annual_growth_inputs = DirectGrowthInputs::<f64>::from_frame_annual(self)?;
        self.annual_growth = growth;
        DIRECT_AUDIT.record_direct_state_mutation();

        self.annual_growth_downstream_operands = DirectGrowthDownstreamOperands::from(growth);
        DIRECT_AUDIT.record_downstream_operand_production();

        self.apply_growth_downstream_to_r4n(self.annual_growth_downstream_operands)?;
        let growth_shadow_projection = DirectGrowthShadowProjection::from_operands(
            self.lane_index,
            self.day_index,
            self.annual_growth_downstream_operands,
        );
        self.annual_growth_shadow_projection = Some(growth_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();

        Ok(DirectGrowthSpanReport {
            phase_count: DIRECT_R5D_ANNUAL_GROWTH_PHASE_SPAN_COUNT,
            phase_entry_count: 1,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            growth_shadow_projection,
        })
    }

    pub fn run_r5d_perennial_growth_phase(
        &mut self,
    ) -> Result<DirectGrowthSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        DIRECT_AUDIT.record_direct_phase_entry();

        let growth = self.compute_r5d_perennial_growth()?;
        DIRECT_AUDIT.record_direct_compute_operation();

        self.perennial_growth_inputs = DirectGrowthInputs::<f64>::from_frame_perennial(self)?;
        self.perennial_growth = growth;
        DIRECT_AUDIT.record_direct_state_mutation();

        self.perennial_growth_downstream_operands = DirectGrowthDownstreamOperands::from(growth);
        DIRECT_AUDIT.record_downstream_operand_production();

        self.apply_growth_downstream_to_r4n(self.perennial_growth_downstream_operands)?;
        let growth_shadow_projection = DirectGrowthShadowProjection::from_operands(
            self.lane_index,
            self.day_index,
            self.perennial_growth_downstream_operands,
        );
        self.perennial_growth_shadow_projection = Some(growth_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();

        Ok(DirectGrowthSpanReport {
            phase_count: DIRECT_R5D_PERENNIAL_GROWTH_PHASE_SPAN_COUNT,
            phase_entry_count: 1,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            growth_shadow_projection,
        })
    }

    fn compute_r5d_annual_growth(&self) -> Result<DirectGrowthState, DirectRuntimeError> {
        if self.residue_partition_shadow_projection.is_none() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R5C residue partition transition",
            });
        }
        let inputs = DirectGrowthInputs::<f64>::from_frame_annual(self)?;
        inputs.compute_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
    }

    fn compute_r5d_perennial_growth(&self) -> Result<DirectGrowthState, DirectRuntimeError> {
        if self.residue_partition_shadow_projection.is_none() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R5C residue partition transition",
            });
        }
        if self.annual_growth_shadow_projection.is_none() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R5D annual growth transition",
            });
        }
        let inputs = DirectGrowthInputs::<f64>::from_frame_perennial(self)?;
        inputs.compute_for_management_class(DirectGrowthManagementClass::Perennial)
    }

    fn apply_growth_downstream_to_r4n(
        &mut self,
        operands: DirectGrowthDownstreamOperands,
    ) -> Result<(), DirectRuntimeError> {
        if operands.active_context.is_active() && operands.active_action.consumes_plant_state() {
            if self.evapotranspiration_compute_inputs.et_demand_m.to_bits()
                != operands.et_demand_m.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "growth.et_demand_m must equal finalized evapotranspiration demand",
                });
            }
            self.evapotranspiration_compute_inputs
                .growth_context_required = true;
            self.evapotranspiration_compute_inputs.et_demand_m = operands.et_demand_m;
            self.evapotranspiration_compute_inputs.leaf_area_index =
                operands.state_after.leaf_area_index;
            self.evapotranspiration_compute_inputs.canopy_height_m =
                operands.state_after.canopy_height_m;
            self.evapotranspiration_compute_inputs.canopy_cover_fraction =
                operands.state_after.canopy_cover_fraction;
            self.evapotranspiration_compute_inputs.root_depth_m = operands.state_after.root_depth_m;
            self.evapotranspiration_compute_inputs
                .residue_interception_m = operands.residue_interception_m;
            self.evapotranspiration_compute_inputs.plant_tolerance = operands.plant_tolerance;
            validate_finite(
                "growth.downstream_evapotranspiration_et_demand_m",
                self.evapotranspiration_compute_inputs.et_demand_m,
            )?;
        } else {
            self.evapotranspiration_compute_inputs
                .growth_context_required = true;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectGrowthManagementClass {
    AnnualOrFallow,
    Perennial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectGrowthActiveContext {
    Inactive,
    AnnualOrFallow {
        active_slot_index: u16,
        active_crop_slot_index: u16,
        runtime_day_of_year: u16,
    },
    Perennial {
        active_slot_index: u16,
        active_crop_slot_index: u16,
        runtime_day_of_year: u16,
    },
    Missing,
    Ambiguous,
}

impl DirectGrowthActiveContext {
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self, Self::AnnualOrFallow { .. } | Self::Perennial { .. })
    }

    fn runtime_day_of_year(self) -> Result<u16, DirectRuntimeError> {
        match self {
            Self::AnnualOrFallow {
                runtime_day_of_year,
                ..
            }
            | Self::Perennial {
                runtime_day_of_year,
                ..
            } => Ok(runtime_day_of_year),
            Self::Inactive => Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.runtime_day_of_year",
            }),
            Self::Missing | Self::Ambiguous => Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.active_context",
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectGrowthAction {
    None,
    PrePlantSkip,
    PlantingReset,
    HarvestReset,
    StopReset,
    Cut,
    Grazing,
    /// Publish the validated typed process state carried in `state_before`
    /// without evaluating the legacy GDD canopy equations.
    TypedStateOverride,
}

impl DirectGrowthAction {
    #[must_use]
    pub const fn consumes_plant_state(self) -> bool {
        matches!(
            self,
            Self::None
                | Self::PlantingReset
                | Self::HarvestReset
                | Self::StopReset
                | Self::Cut
                | Self::Grazing
                | Self::TypedStateOverride
        )
    }

    const fn is_reset(self) -> bool {
        matches!(
            self,
            Self::PlantingReset | Self::HarvestReset | Self::StopReset
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthStateSurface {
    pub sumgdd: f64,
    pub live_biomass_kg_m2: f64,
    pub interception_live_biomass_kg_m2: f64,
    pub canopy_height_m: f64,
    pub canopy_cover_fraction: f64,
    pub leaf_area_index: f64,
    pub root_mass_kg_m2: f64,
    pub root_depth_m: f64,
    pub harvest_index: f64,
}

impl DirectGrowthStateSurface {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            sumgdd: 0.0,
            live_biomass_kg_m2: 0.0,
            interception_live_biomass_kg_m2: 0.0,
            canopy_height_m: 0.0,
            canopy_cover_fraction: 0.0,
            leaf_area_index: 0.0,
            root_mass_kg_m2: 0.0,
            root_depth_m: 0.0,
            harvest_index: 0.0,
        }
    }

    pub(crate) fn validate(self, field_root: &'static str) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m(field_root, self.sumgdd)?;
        validate_nonnegative_direct_m(field_root, self.live_biomass_kg_m2)?;
        validate_nonnegative_direct_m(field_root, self.interception_live_biomass_kg_m2)?;
        validate_nonnegative_direct_m("growth.canopy_height_m", self.canopy_height_m)?;
        validate_between(
            "growth.canopy_cover_fraction",
            self.canopy_cover_fraction,
            0.0,
            PL_GROWTH_CANCOV_MAX,
        )?;
        validate_nonnegative_direct_m(field_root, self.leaf_area_index)?;
        validate_nonnegative_direct_m(field_root, self.root_mass_kg_m2)?;
        validate_nonnegative_direct_m(field_root, self.root_depth_m)?;
        validate_between("growth.harvest_index", self.harvest_index, 0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthInputs<D = f64> {
    pub active_context: DirectGrowthActiveContext,
    pub active_action: DirectGrowthAction,
    pub state_before: DirectGrowthStateSurface,
    pub planting_day: u16,
    pub harvest_day: u16,
    pub stop_day: u16,
    pub water_stress: f64,
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    pub radiation_mj_m2: f64,
    pub monthly_temperature_max_c: [f64; 12],
    pub monthly_temperature_min_c: [f64; 12],
    pub soil_depth_m: f64,
    pub btemp: f64,
    pub otemp: f64,
    pub gddmax: f64,
    pub dlai: f64,
    pub dropfc: f64,
    pub decfct: f64,
    pub spriod: f64,
    pub bb: f64,
    pub bbb: f64,
    pub hmax: f64,
    pub beinp: f64,
    pub extnct: f64,
    pub hi: f64,
    pub xmxlai: f64,
    pub rsr: f64,
    pub rtmmax: f64,
    pub rdmax: f64,
    pub et_demand_m: D,
    pub residue_interception_m: f64,
    pub plant_tolerance: f64,
}

/// Builder-only demand marker.  It is deliberately zero-sized: a state preview
/// cannot be mistaken for an ET-ready runtime payload or enlarge a day frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeferredEtDemand;

impl<D: Copy> DirectGrowthInputs<D> {
    #[must_use]
    pub const fn zero_with_demand(et_demand_m: D) -> Self {
        Self {
            active_context: DirectGrowthActiveContext::Inactive,
            active_action: DirectGrowthAction::None,
            state_before: DirectGrowthStateSurface::zero(),
            planting_day: 1,
            harvest_day: 1,
            stop_day: 0,
            water_stress: 1.0,
            temperature_max_c: 0.0,
            temperature_min_c: 0.0,
            radiation_mj_m2: 0.0,
            monthly_temperature_max_c: [0.0; 12],
            monthly_temperature_min_c: [0.0; 12],
            soil_depth_m: 0.0,
            btemp: 0.0,
            otemp: 0.0,
            gddmax: 0.0,
            dlai: 0.0,
            dropfc: 0.0,
            decfct: 0.0,
            spriod: 0.0,
            bb: 0.0,
            bbb: 0.0,
            hmax: 0.0,
            beinp: 0.0,
            extnct: 0.0,
            hi: 0.0,
            xmxlai: 0.0,
            rsr: 0.0,
            rtmmax: 0.0,
            rdmax: 0.0,
            et_demand_m,
            residue_interception_m: 0.0,
            plant_tolerance: 0.0,
        }
    }

    fn from_frame_annual(
        frame: &DirectDayFrame,
    ) -> Result<DirectGrowthInputs<f64>, DirectRuntimeError> {
        frame
            .annual_growth_inputs
            .validate_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)?;
        Ok(frame.annual_growth_inputs)
    }

    fn from_frame_perennial(
        frame: &DirectDayFrame,
    ) -> Result<DirectGrowthInputs<f64>, DirectRuntimeError> {
        frame
            .perennial_growth_inputs
            .validate_for_management_class(DirectGrowthManagementClass::Perennial)?;
        Ok(frame.perennial_growth_inputs)
    }

    fn validate_for_preview(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        self.validate_context_for_management_class(management_class)?;
        self.state_before.validate("growth.state_before")?;
        self.validate_schedule_domain(management_class)?;
        if self.active_context.is_active() && self.active_action.requires_equation_inputs() {
            self.validate_equation_inputs(management_class)?;
        } else if self.active_context.is_active() {
            self.validate_non_demand_downstream_inputs()?;
        }
        Ok(())
    }

    fn validate_biological_for_preview(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        self.validate_context_for_management_class(management_class)?;
        self.state_before.validate("growth.state_before")?;
        self.validate_schedule_domain(management_class)?;
        if self.active_context.is_active() && self.active_action.requires_equation_inputs() {
            self.validate_weather_and_thermal_inputs()?;
            self.validate_growth_shape_inputs()?;
            self.validate_root_growth_inputs(management_class)?;
            self.validate_monthly_gddmax_inputs_if_needed()?;
        }
        Ok(())
    }

    fn validate_context_for_management_class(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        match (management_class, self.active_context) {
            (
                DirectGrowthManagementClass::AnnualOrFallow
                | DirectGrowthManagementClass::Perennial,
                DirectGrowthActiveContext::Inactive,
            ) => {
                if self.active_action == DirectGrowthAction::None {
                    Ok(())
                } else {
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "growth.active_action",
                    })
                }
            }
            (
                DirectGrowthManagementClass::AnnualOrFallow,
                DirectGrowthActiveContext::AnnualOrFallow {
                    runtime_day_of_year,
                    ..
                },
            )
            | (
                DirectGrowthManagementClass::Perennial,
                DirectGrowthActiveContext::Perennial {
                    runtime_day_of_year,
                    ..
                },
            ) => validate_runtime_day(runtime_day_of_year),
            (
                DirectGrowthManagementClass::AnnualOrFallow,
                DirectGrowthActiveContext::Perennial { .. },
            )
            | (
                DirectGrowthManagementClass::Perennial,
                DirectGrowthActiveContext::AnnualOrFallow { .. },
            ) => Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.active_context",
            }),
            (_, DirectGrowthActiveContext::Missing | DirectGrowthActiveContext::Ambiguous) => {
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "growth.active_context",
                })
            }
        }
    }

    fn validate_schedule_domain(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        match management_class {
            DirectGrowthManagementClass::AnnualOrFallow => self.validate_annual_schedule_domain(),
            DirectGrowthManagementClass::Perennial => self.validate_perennial_schedule_domain(),
        }
    }

    fn validate_annual_schedule_domain(self) -> Result<(), DirectRuntimeError> {
        validate_runtime_day(self.planting_day)?;
        validate_runtime_day(self.harvest_day)?;
        match self.active_action {
            DirectGrowthAction::None
            | DirectGrowthAction::Cut
            | DirectGrowthAction::TypedStateOverride => {
                self.validate_annual_active_window_required()
            }
            DirectGrowthAction::PrePlantSkip => self.validate_annual_preplant_skip(),
            DirectGrowthAction::PlantingReset => {
                self.validate_active_day_matches("growth.planting_day", self.planting_day)
            }
            DirectGrowthAction::HarvestReset => {
                self.validate_active_day_matches("growth.harvest_day", self.harvest_day)
            }
            DirectGrowthAction::StopReset | DirectGrowthAction::Grazing => {
                Err(growth_active_action_domain_error())
            }
        }
    }

    fn validate_annual_active_window_required(self) -> Result<(), DirectRuntimeError> {
        if self.active_context.is_active() && !self.is_annual_active_growth_window()? {
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.annual_active_window",
            })
        } else {
            Ok(())
        }
    }

    fn validate_annual_preplant_skip(self) -> Result<(), DirectRuntimeError> {
        if self.active_context.is_active() && self.is_annual_active_growth_window()? {
            Err(growth_active_action_domain_error())
        } else {
            Ok(())
        }
    }

    fn validate_perennial_schedule_domain(self) -> Result<(), DirectRuntimeError> {
        validate_optional_runtime_day(self.planting_day)?;
        validate_optional_runtime_day(self.harvest_day)?;
        validate_optional_runtime_day(self.stop_day)?;
        match self.active_action {
            DirectGrowthAction::None
            | DirectGrowthAction::Cut
            | DirectGrowthAction::Grazing
            | DirectGrowthAction::TypedStateOverride => Ok(()),
            DirectGrowthAction::PlantingReset => self.validate_perennial_planting_reset(),
            DirectGrowthAction::StopReset => self.validate_perennial_stop_reset(),
            DirectGrowthAction::HarvestReset | DirectGrowthAction::PrePlantSkip => {
                Err(growth_active_action_domain_error())
            }
        }
    }

    fn validate_perennial_planting_reset(self) -> Result<(), DirectRuntimeError> {
        if self.active_context.is_active() && self.planting_day != 0 {
            self.validate_active_day_matches("growth.planting_day", self.planting_day)
        } else {
            Ok(())
        }
    }

    fn validate_perennial_stop_reset(self) -> Result<(), DirectRuntimeError> {
        if !self.active_context.is_active() {
            return Ok(());
        }
        if self.stop_day == 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.stop_day",
            });
        }
        self.validate_active_day_matches("growth.stop_day", self.stop_day)
    }

    fn validate_active_day_matches(
        self,
        field: &'static str,
        expected_day: u16,
    ) -> Result<(), DirectRuntimeError> {
        if self.active_context.is_active()
            && self.active_context.runtime_day_of_year()? != expected_day
        {
            Err(DirectRuntimeError::DirectDomainViolation { field })
        } else {
            Ok(())
        }
    }

    fn validate_equation_inputs(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        self.validate_non_demand_downstream_inputs()?;
        self.validate_weather_and_thermal_inputs()?;
        self.validate_growth_shape_inputs()?;
        self.validate_root_growth_inputs(management_class)?;
        self.validate_monthly_gddmax_inputs_if_needed()
    }

    fn validate_weather_and_thermal_inputs(self) -> Result<(), DirectRuntimeError> {
        validate_between("growth.water_stress", self.water_stress, 0.0, 1.0)?;
        validate_finite("growth.temperature_max_c", self.temperature_max_c)?;
        validate_finite("growth.temperature_min_c", self.temperature_min_c)?;
        validate_nonnegative_direct_m("growth.radiation_mj_m2", self.radiation_mj_m2)?;
        validate_positive("growth.soil_depth_m", self.soil_depth_m)?;
        validate_finite("growth.btemp", self.btemp)?;
        validate_finite("growth.otemp", self.otemp)?;
        if self.otemp <= self.btemp {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.otemp",
            });
        }
        Ok(())
    }

    fn validate_growth_shape_inputs(self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m("growth.gddmax", self.gddmax)?;
        validate_between("growth.dlai", self.dlai, f64::EPSILON, 1.0)?;
        validate_between("growth.dropfc", self.dropfc, 0.0, 1.0)?;
        validate_between("growth.decfct", self.decfct, 0.0, 1.0)?;
        validate_nonnegative_direct_m("growth.spriod", self.spriod)?;
        validate_nonnegative_direct_m("growth.bb", self.bb)?;
        validate_nonnegative_direct_m("growth.bbb", self.bbb)?;
        validate_nonnegative_direct_m("growth.hmax", self.hmax)?;
        validate_nonnegative_direct_m("growth.beinp", self.beinp)?;
        validate_nonnegative_direct_m("growth.extnct", self.extnct)?;
        validate_between("growth.hi", self.hi, 0.0, 1.0)?;
        validate_nonnegative_direct_m("growth.xmxlai", self.xmxlai)?;
        validate_nonnegative_direct_m("growth.rsr", self.rsr)?;
        Ok(())
    }

    fn validate_root_growth_inputs(
        self,
        _management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m("growth.rtmmax", self.rtmmax)?;
        validate_positive("growth.rdmax", self.rdmax)
    }

    fn validate_monthly_gddmax_inputs_if_needed(self) -> Result<(), DirectRuntimeError> {
        if self.gddmax <= 0.0 {
            for value in self.monthly_temperature_max_c {
                validate_finite("growth.monthly_temperature_max_c", value)?;
            }
            for value in self.monthly_temperature_min_c {
                validate_finite("growth.monthly_temperature_min_c", value)?;
            }
        }
        Ok(())
    }

    fn validate_non_demand_downstream_inputs(self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m(
            "growth.residue_interception_m",
            self.residue_interception_m,
        )?;
        validate_finite("growth.plant_tolerance", self.plant_tolerance)
    }

    fn is_annual_active_growth_window(self) -> Result<bool, DirectRuntimeError> {
        let day = self.active_context.runtime_day_of_year()?;
        Ok(if self.harvest_day > self.planting_day {
            day >= self.planting_day && day <= self.harvest_day
        } else {
            day >= self.planting_day || day <= self.harvest_day
        })
    }

    fn compute_state_surface_for_management_class(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<DirectGrowthStateSurface, DirectRuntimeError> {
        self.validate_for_preview(management_class)?;

        self.compute_state_surface_for_management_class_unchecked(management_class)
    }

    fn compute_state_surface_for_management_class_unchecked(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<DirectGrowthStateSurface, DirectRuntimeError> {
        let state_after = if self.active_context == DirectGrowthActiveContext::Inactive
            || self.active_action == DirectGrowthAction::PrePlantSkip
            || self.active_action == DirectGrowthAction::TypedStateOverride
        {
            self.state_before
        } else if self.active_action.is_reset() {
            DirectGrowthStateSurface::zero()
        } else {
            self.compute_equation_growth_state(management_class)?
        };
        state_after.validate("growth.state_after")?;

        Ok(state_after)
    }

    fn compute_root_mass_and_depth_candidates(
        self,
        management_class: DirectGrowthManagementClass,
        vdmt_next: f64,
        rtd_floor: f64,
        rtd_upper: f64,
    ) -> (f64, f64) {
        let perennial_cap_reached = management_class == DirectGrowthManagementClass::Perennial
            && self.state_before.root_mass_kg_m2 >= self.rtmmax;
        if perennial_cap_reached {
            (self.rtmmax, rtd_upper)
        } else {
            let rtmass_unclamped = self.state_before.root_mass_kg_m2
                + (vdmt_next - self.state_before.live_biomass_kg_m2) * self.rsr;
            let rtmass_next = if management_class == DirectGrowthManagementClass::Perennial {
                rtmass_unclamped.clamp(0.0, self.rtmmax)
            } else {
                rtmass_unclamped.max(0.0)
            };
            let rtd_candidate = if management_class == DirectGrowthManagementClass::Perennial {
                // The pre-increment cap branch above proves `rtmmax > 0` here.
                let growth_increment =
                    ((rtmass_next - self.state_before.root_mass_kg_m2) / self.rtmmax) * self.rdmax;
                (self.state_before.root_depth_m + growth_increment).max(rtd_floor)
            } else {
                rtd_floor
            };
            (rtmass_next, rtd_candidate)
        }
    }

    #[allow(clippy::too_many_lines)]
    fn compute_equation_growth_state(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<DirectGrowthStateSurface, DirectRuntimeError> {
        let tave = f64::midpoint(self.temperature_max_c, self.temperature_min_c);
        validate_finite("growth.average_temperature_c", tave)?;
        let gdd = (tave - self.btemp).max(0.0);
        let gddmax_effective = self.resolve_effective_gddmax(management_class)?;
        let sumgdd_before = if self.state_before.sumgdd <= 0.0
            && self.state_before.leaf_area_index > 0.0
            && self.xmxlai > 0.0
        {
            (gddmax_effective * self.state_before.leaf_area_index / self.xmxlai)
                .min(gddmax_effective)
        } else {
            self.state_before.sumgdd
        };
        let sumgdd_next = (sumgdd_before + gdd).min(gddmax_effective);
        let fphu = (sumgdd_next / gddmax_effective).clamp(0.0, 1.0);

        let temp_ratio = (gdd / (self.otemp - self.btemp)).min(1.0);
        let temstr = (std::f64::consts::FRAC_PI_2 * temp_ratio)
            .sin()
            .clamp(0.0, 1.0);
        let reg = self.water_stress.min(temstr);

        let par = PL_GROWTH_PAR_RAD_SCALE
            * self.radiation_mj_m2
            * (1.0
                - (-self.extnct * (self.state_before.leaf_area_index + PL_GROWTH_PAR_LAI_OFFSET))
                    .exp());
        validate_nonnegative_direct_m("growth.par", par)?;
        let ddm = PL_GROWTH_DDM_SCALE * self.beinp * par;
        validate_nonnegative_direct_m("growth.daily_biomass_increment_kg_m2", ddm)?;

        let biomass_increment = ddm * reg;
        let mut vdmt_next = self.state_before.live_biomass_kg_m2 + biomass_increment;
        let mut interception_live_biomass_next =
            self.state_before.interception_live_biomass_kg_m2 + biomass_increment;
        if fphu >= self.dlai && self.spriod > 0.0 {
            let biomass_decline = (1.0 - self.dropfc) / self.spriod;
            validate_between(
                "growth.senescence_biomass_decline_fraction",
                biomass_decline,
                0.0,
                1.0,
            )?;
            vdmt_next *= 1.0 - biomass_decline;
            interception_live_biomass_next *= 1.0 - biomass_decline;
        }
        vdmt_next = vdmt_next.max(0.0);
        interception_live_biomass_next = interception_live_biomass_next.max(0.0);

        let hufh_denom = fphu + (6.5 - 10.0 * fphu).exp();
        validate_positive("growth.harvest_index_denominator", hufh_denom)?;
        let mut hia_next = self.hi * (fphu / hufh_denom);
        let water_stress_adjustment = if (0.3..0.9).contains(&fphu) {
            (std::f64::consts::FRAC_PI_2 * (fphu - 0.3) / 0.3).sin()
        } else {
            0.0
        };
        hia_next -= self.hi
            * (1.0 - 1.0 / (1.0 + 0.01 * water_stress_adjustment * (0.9 - self.water_stress)));
        hia_next = hia_next.clamp(0.0, self.hi);

        let canopy_biomass = if management_class == DirectGrowthManagementClass::Perennial {
            vdmt_next
        } else {
            vdmt_next * (1.0 - hia_next)
        };
        let cancov_raw = 1.0 - (-self.bb * canopy_biomass).exp();
        validate_finite("growth.canopy_cover_raw", cancov_raw)?;
        let mut cancov_next = cancov_raw.clamp(0.0, PL_GROWTH_CANCOV_MAX);
        if fphu >= self.dlai && self.spriod > 0.0 {
            let canopy_decline = (1.0 - self.decfct) / self.spriod;
            validate_between(
                "growth.senescence_canopy_decline_fraction",
                canopy_decline,
                0.0,
                1.0,
            )?;
            cancov_next = (cancov_next * (1.0 - canopy_decline)).clamp(0.0, PL_GROWTH_CANCOV_MAX);
        }
        let canopy_height_m = direct_growth_canopy_height_m(vdmt_next, self.bbb, self.hmax)?;

        let lai_next = if management_class == DirectGrowthManagementClass::Perennial {
            let denom = vdmt_next
                + PL_GROWTH_PERENNIAL_LAI_A * (-PL_GROWTH_PERENNIAL_LAI_B * vdmt_next).exp();
            validate_positive("growth.perennial_lai_denominator", denom)?;
            self.xmxlai * vdmt_next / denom
        } else {
            let vegetative_biomass = vdmt_next * (1.0 - hia_next);
            let denom = vegetative_biomass
                + PL_GROWTH_ANNUAL_LAI_A * (-PL_GROWTH_ANNUAL_LAI_B * vegetative_biomass).exp();
            validate_positive("growth.annual_lai_denominator", denom)?;
            self.xmxlai * vegetative_biomass / denom
        };
        validate_nonnegative_direct_m("growth.leaf_area_index", lai_next)?;

        let rtd_floor = self.rdmax
            * 0.5
            * (1.0
                + (PL_GROWTH_ROOT_DEPTH_CURVE_A * fphu / self.dlai - PL_GROWTH_ROOT_DEPTH_CURVE_B)
                    .sin());
        let rtd_upper = self.rdmax.min(self.soil_depth_m);
        validate_positive("growth.root_depth_upper_bound_m", rtd_upper)?;
        let (rtmass_next, rtd_candidate) = self.compute_root_mass_and_depth_candidates(
            management_class,
            vdmt_next,
            rtd_floor,
            rtd_upper,
        );
        validate_nonnegative_direct_m("growth.root_depth_candidate_m", rtd_candidate)?;
        let rtd_next = rtd_candidate.min(rtd_upper);

        DirectGrowthStateSurface {
            sumgdd: sumgdd_next,
            live_biomass_kg_m2: vdmt_next,
            interception_live_biomass_kg_m2: interception_live_biomass_next,
            canopy_height_m,
            canopy_cover_fraction: cancov_next,
            leaf_area_index: lai_next,
            root_mass_kg_m2: rtmass_next,
            root_depth_m: rtd_next,
            harvest_index: hia_next,
        }
        .tap_validate("growth.state_after")
    }

    fn compute_equation_diagnostics(
        self,
        management_class: DirectGrowthManagementClass,
        mut result: DirectGrowthBiologicalResult,
    ) -> Result<DirectGrowthBiologicalResult, DirectRuntimeError> {
        let tave = f64::midpoint(self.temperature_max_c, self.temperature_min_c);
        let gdd = (tave - self.btemp).max(0.0);
        let gddmax_effective = self.resolve_effective_gddmax(management_class)?;
        let fphu = (result.state_after.sumgdd / gddmax_effective).clamp(0.0, 1.0);
        let temp_ratio = (gdd / (self.otemp - self.btemp)).min(1.0);
        let temstr = (std::f64::consts::FRAC_PI_2 * temp_ratio)
            .sin()
            .clamp(0.0, 1.0);
        let par = PL_GROWTH_PAR_RAD_SCALE
            * self.radiation_mj_m2
            * (1.0
                - (-self.extnct * (self.state_before.leaf_area_index + PL_GROWTH_PAR_LAI_OFFSET))
                    .exp());
        let biomass_decline = if fphu >= self.dlai && self.spriod > 0.0 {
            (1.0 - self.dropfc) / self.spriod
        } else {
            0.0
        };
        let canopy_decline = if fphu >= self.dlai && self.spriod > 0.0 {
            (1.0 - self.decfct) / self.spriod
        } else {
            0.0
        };

        result.temperature_stress = temstr;
        result.regulation_factor = self.water_stress.min(temstr);
        result.gdd = gdd;
        result.gddmax_effective = gddmax_effective;
        result.fphu = fphu;
        result.par = par;
        result.daily_biomass_increment_kg_m2 = PL_GROWTH_DDM_SCALE * self.beinp * par;
        result.senescence_biomass_decline_fraction = biomass_decline;
        result.senescence_canopy_decline_fraction = canopy_decline;
        Ok(result)
    }

    fn resolve_effective_gddmax(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<f64, DirectRuntimeError> {
        if self.gddmax > 0.0 {
            return Ok(self.gddmax);
        }

        let resolved = if management_class == DirectGrowthManagementClass::Perennial {
            self.legacy_gdmax_from_monthly(1, PL_GROWTH_GDMAX_YEAR_END_DAY)?
        } else if self.harvest_day > self.planting_day {
            self.legacy_gdmax_from_monthly(
                usize::from(self.planting_day),
                usize::from(self.harvest_day),
            )?
        } else {
            self.legacy_gdmax_from_monthly(
                usize::from(self.planting_day),
                PL_GROWTH_GDMAX_YEAR_END_DAY,
            )? + self.legacy_gdmax_from_monthly(1, usize::from(self.harvest_day))?
        };
        validate_positive("growth.gddmax_effective", resolved)?;
        Ok(resolved)
    }

    fn legacy_gdmax_from_monthly(
        self,
        start_day: usize,
        end_day: usize,
    ) -> Result<f64, DirectRuntimeError> {
        if start_day == 0 || end_day == 0 || start_day > end_day || end_day > 366 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "growth.gddmax_day_window",
            });
        }

        let start_month = legacy_gdmax_month_for_day(start_day).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "growth.gddmax_start_month",
            },
        )?;
        let end_month = legacy_gdmax_month_for_day(end_day).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "growth.gddmax_end_month",
            },
        )?;

        let start_days = PL_GROWTH_GDMAX_MONTH_DAY_STARTS[start_month] - start_day + 1;
        let end_days = end_day - PL_GROWTH_GDMAX_MONTH_DAY_STARTS[end_month - 1];
        let mut sumgd = 0.0;

        let start_tave = f64::midpoint(
            self.monthly_temperature_max_c[start_month - 1],
            self.monthly_temperature_min_c[start_month - 1],
        );
        if start_tave > self.btemp {
            sumgd += (start_tave - self.btemp) * day_count_to_f64(start_days)?;
        }

        for month in (start_month + 1)..end_month {
            let tave = f64::midpoint(
                self.monthly_temperature_max_c[month - 1],
                self.monthly_temperature_min_c[month - 1],
            );
            if tave > self.btemp {
                sumgd += (tave - self.btemp)
                    * day_count_to_f64(PL_GROWTH_GDMAX_MONTH_LENGTHS[month - 1])?;
            }
        }

        let end_tave = f64::midpoint(
            self.monthly_temperature_max_c[end_month - 1],
            self.monthly_temperature_min_c[end_month - 1],
        );
        if end_tave > self.btemp {
            sumgd += (end_tave - self.btemp) * day_count_to_f64(end_days)?;
        }
        validate_finite("growth.gddmax_effective", sumgd)?;
        Ok(sumgd)
    }
}

impl DirectGrowthInputs<f64> {
    #[must_use]
    pub const fn zero() -> Self {
        Self::zero_with_demand(0.0)
    }
}

trait DirectGrowthActionExt {
    fn requires_equation_inputs(self) -> bool;
}

impl DirectGrowthInputs<f64> {
    pub fn compute_annual_or_fallow(self) -> Result<DirectGrowthState, DirectRuntimeError> {
        self.compute_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
    }

    pub fn compute_perennial(self) -> Result<DirectGrowthState, DirectRuntimeError> {
        self.compute_for_management_class(DirectGrowthManagementClass::Perennial)
    }

    /// Drops only the legacy downstream ET attachment while preserving all
    /// source-selected biological operands for the native owner.
    #[must_use]
    pub const fn defer_et_demand(self) -> DirectGrowthInputs<DeferredEtDemand> {
        DirectGrowthInputs {
            active_context: self.active_context,
            active_action: self.active_action,
            state_before: self.state_before,
            planting_day: self.planting_day,
            harvest_day: self.harvest_day,
            stop_day: self.stop_day,
            water_stress: self.water_stress,
            temperature_max_c: self.temperature_max_c,
            temperature_min_c: self.temperature_min_c,
            radiation_mj_m2: self.radiation_mj_m2,
            monthly_temperature_max_c: self.monthly_temperature_max_c,
            monthly_temperature_min_c: self.monthly_temperature_min_c,
            soil_depth_m: self.soil_depth_m,
            btemp: self.btemp,
            otemp: self.otemp,
            gddmax: self.gddmax,
            dlai: self.dlai,
            dropfc: self.dropfc,
            decfct: self.decfct,
            spriod: self.spriod,
            bb: self.bb,
            bbb: self.bbb,
            hmax: self.hmax,
            beinp: self.beinp,
            extnct: self.extnct,
            hi: self.hi,
            xmxlai: self.xmxlai,
            rsr: self.rsr,
            rtmmax: self.rtmmax,
            rdmax: self.rdmax,
            et_demand_m: DeferredEtDemand,
            residue_interception_m: self.residue_interception_m,
            plant_tolerance: self.plant_tolerance,
        }
    }

    fn validate_for_management_class(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<(), DirectRuntimeError> {
        self.validate_for_preview(management_class)?;
        if self.active_context.is_active() {
            validate_nonnegative_direct_m("growth.et_demand_m", self.et_demand_m)?;
        }
        Ok(())
    }

    fn compute_for_management_class(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<DirectGrowthState, DirectRuntimeError> {
        self.validate_for_management_class(management_class)?;
        let biology = self.compute_biology_for_management_class(management_class)?;
        Ok(biology.attach_legacy_downstream_inputs(
            self.et_demand_m,
            self.residue_interception_m,
            self.plant_tolerance,
        ))
    }
}

/// Result of the shared plant-state calculation before any legacy ET or
/// interception attachment. Native PMET consumes its post-growth surfaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthBiologicalResult {
    active_context: DirectGrowthActiveContext,
    active_action: DirectGrowthAction,
    state_before: DirectGrowthStateSurface,
    state_after: DirectGrowthStateSurface,
    water_stress: f64,
    temperature_stress: f64,
    regulation_factor: f64,
    gdd: f64,
    gddmax_effective: f64,
    fphu: f64,
    par: f64,
    daily_biomass_increment_kg_m2: f64,
    senescence_biomass_decline_fraction: f64,
    senescence_canopy_decline_fraction: f64,
}

impl DirectGrowthBiologicalResult {
    #[must_use]
    pub const fn active_context(&self) -> DirectGrowthActiveContext {
        self.active_context
    }

    #[must_use]
    pub const fn active_action(&self) -> DirectGrowthAction {
        self.active_action
    }

    #[must_use]
    pub const fn state_before(&self) -> DirectGrowthStateSurface {
        self.state_before
    }

    #[must_use]
    pub const fn state_after(&self) -> DirectGrowthStateSurface {
        self.state_after
    }

    #[must_use]
    pub const fn water_stress(&self) -> f64 {
        self.water_stress
    }

    #[must_use]
    pub const fn temperature_stress(&self) -> f64 {
        self.temperature_stress
    }

    #[must_use]
    pub const fn regulation_factor(&self) -> f64 {
        self.regulation_factor
    }

    #[must_use]
    pub const fn daily_biomass_increment_kg_m2(&self) -> f64 {
        self.daily_biomass_increment_kg_m2
    }

    #[must_use]
    pub const fn par(&self) -> f64 {
        self.par
    }

    /// Attaches no legacy ET or interception operand.  This is the only
    /// state record accepted by the native hourly transaction after its
    /// independently selected PMET demand has been sealed.
    #[must_use]
    pub const fn into_native_owner_state(self) -> DirectGrowthState {
        self.attach_legacy_downstream_inputs(0.0, 0.0, 0.0)
    }

    const fn attach_legacy_downstream_inputs(
        self,
        et_demand_m: f64,
        residue_interception_m: f64,
        plant_tolerance: f64,
    ) -> DirectGrowthState {
        DirectGrowthState {
            active_context: self.active_context,
            active_action: self.active_action,
            state_before: self.state_before,
            state_after: self.state_after,
            water_stress: self.water_stress,
            temperature_stress: self.temperature_stress,
            regulation_factor: self.regulation_factor,
            gdd: self.gdd,
            gddmax_effective: self.gddmax_effective,
            fphu: self.fphu,
            par: self.par,
            daily_biomass_increment_kg_m2: self.daily_biomass_increment_kg_m2,
            senescence_biomass_decline_fraction: self.senescence_biomass_decline_fraction,
            senescence_canopy_decline_fraction: self.senescence_canopy_decline_fraction,
            et_demand_m,
            residue_interception_m,
            plant_tolerance,
        }
    }
}

impl<D: Copy> DirectGrowthInputs<D> {
    /// The one biological calculation shared by legacy growth and the native
    /// owner. ET/interception/tolerance are deliberately not accepted here:
    /// those are legacy R4N attachment operands, not plant-state equations.
    fn compute_biology_for_management_class(
        self,
        management_class: DirectGrowthManagementClass,
    ) -> Result<DirectGrowthBiologicalResult, DirectRuntimeError> {
        self.validate_biological_for_preview(management_class)?;
        let state_after =
            self.compute_state_surface_for_management_class_unchecked(management_class)?;
        let mut result = DirectGrowthBiologicalResult {
            active_context: self.active_context,
            active_action: self.active_action,
            state_before: self.state_before,
            state_after,
            water_stress: self.water_stress,
            temperature_stress: 0.0,
            regulation_factor: 0.0,
            gdd: 0.0,
            gddmax_effective: 0.0,
            fphu: 0.0,
            par: 0.0,
            daily_biomass_increment_kg_m2: 0.0,
            senescence_biomass_decline_fraction: 0.0,
            senescence_canopy_decline_fraction: 0.0,
        };
        if self.active_context.is_active() && self.active_action.requires_equation_inputs() {
            result = self.compute_equation_diagnostics(management_class, result)?;
        }
        Ok(result)
    }
}

impl DirectGrowthInputs<DeferredEtDemand> {
    /// Executes the annual/fallow plant-state equations without constructing a
    /// legacy ET attachment. Native PMET must use this result to obtain its
    /// post-growth root depth and LAI.
    pub fn compute_annual_biology(
        self,
    ) -> Result<DirectGrowthBiologicalResult, DirectRuntimeError> {
        self.compute_biology_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
    }

    /// Equivalent pure calculation for the selected perennial context.
    pub fn compute_perennial_biology(
        self,
    ) -> Result<DirectGrowthBiologicalResult, DirectRuntimeError> {
        self.compute_biology_for_management_class(DirectGrowthManagementClass::Perennial)
    }

    pub fn preview_annual_or_fallow(self) -> Result<DirectGrowthStateSurface, DirectRuntimeError> {
        self.compute_state_surface_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
    }

    pub fn preview_perennial(self) -> Result<DirectGrowthStateSurface, DirectRuntimeError> {
        self.compute_state_surface_for_management_class(DirectGrowthManagementClass::Perennial)
    }

    pub fn bind_et_demand(
        self,
        et_demand_m: f64,
    ) -> Result<DirectGrowthInputs<f64>, DirectRuntimeError> {
        validate_nonnegative_direct_m("growth.et_demand_m", et_demand_m)?;
        Ok(DirectGrowthInputs {
            active_context: self.active_context,
            active_action: self.active_action,
            state_before: self.state_before,
            planting_day: self.planting_day,
            harvest_day: self.harvest_day,
            stop_day: self.stop_day,
            water_stress: self.water_stress,
            temperature_max_c: self.temperature_max_c,
            temperature_min_c: self.temperature_min_c,
            radiation_mj_m2: self.radiation_mj_m2,
            monthly_temperature_max_c: self.monthly_temperature_max_c,
            monthly_temperature_min_c: self.monthly_temperature_min_c,
            soil_depth_m: self.soil_depth_m,
            btemp: self.btemp,
            otemp: self.otemp,
            gddmax: self.gddmax,
            dlai: self.dlai,
            dropfc: self.dropfc,
            decfct: self.decfct,
            spriod: self.spriod,
            bb: self.bb,
            bbb: self.bbb,
            hmax: self.hmax,
            beinp: self.beinp,
            extnct: self.extnct,
            hi: self.hi,
            xmxlai: self.xmxlai,
            rsr: self.rsr,
            rtmmax: self.rtmmax,
            rdmax: self.rdmax,
            et_demand_m,
            residue_interception_m: self.residue_interception_m,
            plant_tolerance: self.plant_tolerance,
        })
    }
}

impl DirectGrowthActionExt for DirectGrowthAction {
    fn requires_equation_inputs(self) -> bool {
        matches!(self, Self::None | Self::Cut | Self::Grazing)
    }
}

trait ValidateGrowthSurface {
    fn tap_validate(self, field_root: &'static str) -> Result<Self, DirectRuntimeError>
    where
        Self: Sized;
}

impl ValidateGrowthSurface for DirectGrowthStateSurface {
    fn tap_validate(self, field_root: &'static str) -> Result<Self, DirectRuntimeError> {
        self.validate(field_root)?;
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthState {
    pub active_context: DirectGrowthActiveContext,
    pub active_action: DirectGrowthAction,
    pub state_before: DirectGrowthStateSurface,
    pub state_after: DirectGrowthStateSurface,
    pub water_stress: f64,
    pub temperature_stress: f64,
    pub regulation_factor: f64,
    pub gdd: f64,
    pub gddmax_effective: f64,
    pub fphu: f64,
    pub par: f64,
    pub daily_biomass_increment_kg_m2: f64,
    pub senescence_biomass_decline_fraction: f64,
    pub senescence_canopy_decline_fraction: f64,
    pub et_demand_m: f64,
    pub residue_interception_m: f64,
    pub plant_tolerance: f64,
}

impl DirectGrowthState {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            active_context: DirectGrowthActiveContext::Inactive,
            active_action: DirectGrowthAction::None,
            state_before: DirectGrowthStateSurface::zero(),
            state_after: DirectGrowthStateSurface::zero(),
            water_stress: 1.0,
            temperature_stress: 0.0,
            regulation_factor: 0.0,
            gdd: 0.0,
            gddmax_effective: 0.0,
            fphu: 0.0,
            par: 0.0,
            daily_biomass_increment_kg_m2: 0.0,
            senescence_biomass_decline_fraction: 0.0,
            senescence_canopy_decline_fraction: 0.0,
            et_demand_m: 0.0,
            residue_interception_m: 0.0,
            plant_tolerance: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthDownstreamOperands {
    pub active_context: DirectGrowthActiveContext,
    pub active_action: DirectGrowthAction,
    pub state_after: DirectGrowthStateSurface,
    pub root_depth_m: f64,
    pub leaf_area_index: f64,
    pub canopy_cover_fraction: f64,
    pub water_stress: f64,
    pub et_demand_m: f64,
    pub residue_interception_m: f64,
    pub plant_tolerance: f64,
}

impl DirectGrowthDownstreamOperands {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            active_context: DirectGrowthActiveContext::Inactive,
            active_action: DirectGrowthAction::None,
            state_after: DirectGrowthStateSurface::zero(),
            root_depth_m: 0.0,
            leaf_area_index: 0.0,
            canopy_cover_fraction: 0.0,
            water_stress: 1.0,
            et_demand_m: 0.0,
            residue_interception_m: 0.0,
            plant_tolerance: 0.0,
        }
    }
}

impl From<DirectGrowthState> for DirectGrowthDownstreamOperands {
    fn from(state: DirectGrowthState) -> Self {
        Self {
            active_context: state.active_context,
            active_action: state.active_action,
            state_after: state.state_after,
            root_depth_m: state.state_after.root_depth_m,
            leaf_area_index: state.state_after.leaf_area_index,
            canopy_cover_fraction: state.state_after.canopy_cover_fraction,
            water_stress: state.water_stress,
            et_demand_m: state.et_demand_m,
            residue_interception_m: state.residue_interception_m,
            plant_tolerance: state.plant_tolerance,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthShadowProjection {
    pub lane_index: usize,
    pub day_index: usize,
    pub active_context: DirectGrowthActiveContext,
    pub active_action: DirectGrowthAction,
    pub state_after: DirectGrowthStateSurface,
    pub root_depth_m: f64,
    pub leaf_area_index: f64,
    pub canopy_cover_fraction: f64,
    pub water_stress: f64,
    pub et_demand_m: f64,
    pub residue_interception_m: f64,
    pub plant_tolerance: f64,
}

impl DirectGrowthShadowProjection {
    #[must_use]
    pub const fn from_operands(
        lane_index: usize,
        day_index: usize,
        operands: DirectGrowthDownstreamOperands,
    ) -> Self {
        Self {
            lane_index,
            day_index,
            active_context: operands.active_context,
            active_action: operands.active_action,
            state_after: operands.state_after,
            root_depth_m: operands.root_depth_m,
            leaf_area_index: operands.leaf_area_index,
            canopy_cover_fraction: operands.canopy_cover_fraction,
            water_stress: operands.water_stress,
            et_demand_m: operands.et_demand_m,
            residue_interception_m: operands.residue_interception_m,
            plant_tolerance: operands.plant_tolerance,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectGrowthSpanReport {
    pub phase_count: usize,
    pub phase_entry_count: u64,
    pub direct_compute_count: u64,
    pub state_mutation_count: u64,
    pub downstream_operand_count: u64,
    pub shadow_projection_count: u64,
    pub compatibility_edge_invocation_count: u64,
    pub growth_shadow_projection: DirectGrowthShadowProjection,
}

fn validate_runtime_day(day: u16) -> Result<(), DirectRuntimeError> {
    if (1..=366).contains(&day) {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.runtime_day_of_year",
        })
    }
}

fn validate_optional_runtime_day(day: u16) -> Result<(), DirectRuntimeError> {
    if day == 0 || (1..=366).contains(&day) {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation {
            field: "growth.optional_day_of_year",
        })
    }
}

fn growth_active_action_domain_error() -> DirectRuntimeError {
    DirectRuntimeError::DirectDomainViolation {
        field: "growth.active_action",
    }
}

fn validate_positive(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if value > WB11_ZERO_THRESHOLD {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

fn validate_between(
    field: &'static str,
    value: f64,
    minimum: f64,
    maximum: f64,
) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if value >= minimum - WB11_ZERO_THRESHOLD && value <= maximum + WB11_ZERO_THRESHOLD {
        Ok(())
    } else if value < minimum {
        Err(DirectRuntimeError::NegativeDirectValue { field })
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

fn legacy_gdmax_month_for_day(day: usize) -> Option<usize> {
    if day == 0 || day > PL_GROWTH_GDMAX_MONTH_DAY_STARTS[12] {
        return None;
    }
    (1..=12).find(|month| day <= PL_GROWTH_GDMAX_MONTH_DAY_STARTS[*month])
}

fn day_count_to_f64(day_count: usize) -> Result<f64, DirectRuntimeError> {
    let day_count_u16 =
        u16::try_from(day_count).map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "growth.gddmax_day_count",
        })?;
    Ok(f64::from(day_count_u16))
}

#[cfg(test)]
mod cqr_row6_growth_tests {
    use super::*;
    use crate::DirectRunIdentity;

    fn annual_context(runtime_day_of_year: u16) -> DirectGrowthActiveContext {
        DirectGrowthActiveContext::AnnualOrFallow {
            active_slot_index: 1,
            active_crop_slot_index: 1,
            runtime_day_of_year,
        }
    }

    fn perennial_context(runtime_day_of_year: u16) -> DirectGrowthActiveContext {
        DirectGrowthActiveContext::Perennial {
            active_slot_index: 2,
            active_crop_slot_index: 1,
            runtime_day_of_year,
        }
    }

    fn annual_inputs() -> DirectGrowthInputs {
        DirectGrowthInputs {
            active_context: annual_context(150),
            active_action: DirectGrowthAction::Cut,
            state_before: DirectGrowthStateSurface {
                sumgdd: 100.0,
                live_biomass_kg_m2: 0.30,
                interception_live_biomass_kg_m2: 0.28,
                canopy_height_m: 0.10,
                canopy_cover_fraction: 0.20,
                leaf_area_index: 0.80,
                root_mass_kg_m2: 0.05,
                root_depth_m: 0.20,
                harvest_index: 0.02,
            },
            planting_day: 100,
            harvest_day: 250,
            stop_day: 0,
            water_stress: 0.70,
            temperature_max_c: 25.0,
            temperature_min_c: 15.0,
            radiation_mj_m2: 18.0,
            monthly_temperature_max_c: [20.0; 12],
            monthly_temperature_min_c: [10.0; 12],
            soil_depth_m: 1.20,
            btemp: 5.0,
            otemp: 25.0,
            gddmax: 1000.0,
            dlai: 0.80,
            dropfc: 0.50,
            decfct: 0.60,
            spriod: 20.0,
            bb: 1.80,
            bbb: 1.20,
            hmax: 1.10,
            beinp: 30.0,
            extnct: 0.65,
            hi: 0.50,
            xmxlai: 5.0,
            rsr: 0.30,
            rtmmax: 0.0,
            rdmax: 1.0,
            et_demand_m: 0.006,
            residue_interception_m: 0.001,
            plant_tolerance: 0.25,
        }
    }

    #[test]
    fn native_biology_is_typed_and_ignores_legacy_attachment_operands() {
        let valid = annual_inputs();
        let expected = valid
            .compute_biology_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
            .expect("valid biological calculation");
        let poisoned = DirectGrowthInputs {
            et_demand_m: -0.001,
            residue_interception_m: -0.001,
            plant_tolerance: f64::NAN,
            ..valid
        };
        let actual = poisoned
            .compute_biology_for_management_class(DirectGrowthManagementClass::AnnualOrFallow)
            .expect("native biology excludes legacy attachment validation");
        assert_eq!(actual, expected);
        assert!(matches!(
            poisoned.compute_annual_or_fallow(),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "growth.residue_interception_m"
            })
        ));
    }

    fn perennial_inputs() -> DirectGrowthInputs {
        DirectGrowthInputs {
            active_context: perennial_context(210),
            active_action: DirectGrowthAction::Grazing,
            state_before: DirectGrowthStateSurface {
                sumgdd: 220.0,
                live_biomass_kg_m2: 0.42,
                interception_live_biomass_kg_m2: 0.42,
                canopy_height_m: 0.16,
                canopy_cover_fraction: 0.30,
                leaf_area_index: 1.20,
                root_mass_kg_m2: 0.35,
                root_depth_m: 0.50,
                harvest_index: 0.0,
            },
            planting_day: 0,
            harvest_day: 0,
            stop_day: 320,
            water_stress: 0.85,
            temperature_max_c: 27.0,
            temperature_min_c: 13.0,
            radiation_mj_m2: 20.0,
            monthly_temperature_max_c: [21.0; 12],
            monthly_temperature_min_c: [9.0; 12],
            soil_depth_m: 1.50,
            btemp: 4.0,
            otemp: 24.0,
            gddmax: 1200.0,
            dlai: 0.75,
            dropfc: 0.55,
            decfct: 0.65,
            spriod: 25.0,
            bb: 1.60,
            bbb: 1.10,
            hmax: 1.20,
            beinp: 28.0,
            extnct: 0.70,
            hi: 0.40,
            xmxlai: 4.5,
            rsr: 0.45,
            rtmmax: 1.20,
            rdmax: 1.30,
            et_demand_m: 0.007,
            residue_interception_m: 0.002,
            plant_tolerance: 0.30,
        }
    }

    fn assert_direct_domain(result: Result<(), DirectRuntimeError>, field: &'static str) {
        match result {
            Err(DirectRuntimeError::DirectDomainViolation { field: actual }) => {
                assert_eq!(actual, field);
            }
            other => panic!("expected DirectDomainViolation for {field}, got {other:?}"),
        }
    }

    fn assert_negative(result: Result<(), DirectRuntimeError>, field: &'static str) {
        match result {
            Err(DirectRuntimeError::NegativeDirectValue { field: actual }) => {
                assert_eq!(actual, field);
            }
            other => panic!("expected NegativeDirectValue for {field}, got {other:?}"),
        }
    }

    fn assert_nonfinite(result: Result<(), DirectRuntimeError>, field: &'static str) {
        match result {
            Err(DirectRuntimeError::NonFiniteDirectValue { field: actual }) => {
                assert_eq!(actual, field);
            }
            other => panic!("expected NonFiniteDirectValue for {field}, got {other:?}"),
        }
    }

    #[test]
    fn typed_state_override_is_the_published_perennial_state() {
        let mut inputs = perennial_inputs();
        let authority_state = DirectGrowthStateSurface {
            sumgdd: 0.0,
            live_biomass_kg_m2: 0.18,
            interception_live_biomass_kg_m2: 0.18,
            canopy_height_m: 0.16,
            canopy_cover_fraction: 0.42,
            leaf_area_index: 1.75,
            root_mass_kg_m2: 0.35,
            root_depth_m: 0.50,
            harvest_index: 0.0,
        };
        inputs.state_before = authority_state;
        inputs.active_action = DirectGrowthAction::TypedStateOverride;

        let state = inputs
            .compute_perennial()
            .expect("typed canopy authority should publish");
        assert_eq!(state.state_after, authority_state);
        let downstream = DirectGrowthDownstreamOperands::from(state);
        assert_eq!(downstream.state_after, authority_state);
        assert_eq!(
            downstream.canopy_cover_fraction.to_bits(),
            authority_state.canopy_cover_fraction.to_bits()
        );
        assert_eq!(
            downstream.leaf_area_index.to_bits(),
            authority_state.leaf_area_index.to_bits()
        );
    }

    #[test]
    fn cqr_row6_annual_schedule_domain_covers_action_and_window_branches() {
        let base = annual_inputs();

        for action in [DirectGrowthAction::None, DirectGrowthAction::Cut] {
            DirectGrowthInputs {
                active_action: action,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow)
            .expect("annual active growth window should accept normal growth actions");
        }

        DirectGrowthInputs {
            active_context: annual_context(50),
            active_action: DirectGrowthAction::PrePlantSkip,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow)
        .expect("annual pre-plant action should pass outside the active window");

        DirectGrowthInputs {
            active_context: annual_context(100),
            active_action: DirectGrowthAction::PlantingReset,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow)
        .expect("planting reset should align with planting day");

        DirectGrowthInputs {
            active_context: annual_context(250),
            active_action: DirectGrowthAction::HarvestReset,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow)
        .expect("harvest reset should align with harvest day");

        DirectGrowthInputs {
            active_context: annual_context(20),
            planting_day: 300,
            harvest_day: 100,
            active_action: DirectGrowthAction::Cut,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow)
        .expect("winter annual window should wrap across year boundary");

        assert_direct_domain(
            DirectGrowthInputs {
                active_context: annual_context(260),
                active_action: DirectGrowthAction::Cut,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.annual_active_window",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                active_action: DirectGrowthAction::PrePlantSkip,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.active_action",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                active_context: annual_context(99),
                active_action: DirectGrowthAction::PlantingReset,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.planting_day",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                active_context: annual_context(249),
                active_action: DirectGrowthAction::HarvestReset,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.harvest_day",
        );
        for action in [DirectGrowthAction::StopReset, DirectGrowthAction::Grazing] {
            assert_direct_domain(
                DirectGrowthInputs {
                    active_action: action,
                    ..base
                }
                .validate_schedule_domain(DirectGrowthManagementClass::AnnualOrFallow),
                "growth.active_action",
            );
        }
    }

    #[test]
    fn cqr_row6_perennial_schedule_domain_covers_action_and_optional_day_branches() {
        let base = perennial_inputs();

        for action in [
            DirectGrowthAction::None,
            DirectGrowthAction::Cut,
            DirectGrowthAction::Grazing,
        ] {
            DirectGrowthInputs {
                active_action: action,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::Perennial)
            .expect("perennial growth should accept normal perennial actions");
        }

        DirectGrowthInputs {
            planting_day: 0,
            active_action: DirectGrowthAction::PlantingReset,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::Perennial)
        .expect("perennial planting reset may omit an optional planting day");

        DirectGrowthInputs {
            planting_day: 210,
            active_action: DirectGrowthAction::PlantingReset,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::Perennial)
        .expect("perennial planting reset should align with nonzero planting day");

        DirectGrowthInputs {
            active_action: DirectGrowthAction::StopReset,
            stop_day: 210,
            ..base
        }
        .validate_schedule_domain(DirectGrowthManagementClass::Perennial)
        .expect("perennial stop reset should align with stop day");

        assert_direct_domain(
            DirectGrowthInputs {
                planting_day: 211,
                active_action: DirectGrowthAction::PlantingReset,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::Perennial),
            "growth.planting_day",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                active_action: DirectGrowthAction::StopReset,
                stop_day: 0,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::Perennial),
            "growth.stop_day",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                active_action: DirectGrowthAction::StopReset,
                stop_day: 211,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::Perennial),
            "growth.stop_day",
        );
        for action in [
            DirectGrowthAction::HarvestReset,
            DirectGrowthAction::PrePlantSkip,
        ] {
            assert_direct_domain(
                DirectGrowthInputs {
                    active_action: action,
                    ..base
                }
                .validate_schedule_domain(DirectGrowthManagementClass::Perennial),
                "growth.active_action",
            );
        }
        assert_direct_domain(
            DirectGrowthInputs {
                harvest_day: 367,
                ..base
            }
            .validate_schedule_domain(DirectGrowthManagementClass::Perennial),
            "growth.optional_day_of_year",
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn cqr_row6_equation_input_validation_covers_guard_families() {
        let annual = annual_inputs();
        annual
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow)
            .expect("valid annual equation inputs should pass");
        perennial_inputs()
            .validate_equation_inputs(DirectGrowthManagementClass::Perennial)
            .expect("valid perennial equation inputs should pass");

        assert_direct_domain(
            DirectGrowthInputs {
                water_stress: 1.1,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.water_stress",
        );
        assert_negative(
            DirectGrowthInputs {
                water_stress: -0.1,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.water_stress",
        );
        assert_nonfinite(
            DirectGrowthInputs {
                temperature_max_c: f64::NAN,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.temperature_max_c",
        );
        assert_negative(
            DirectGrowthInputs {
                radiation_mj_m2: -1.0e-6,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.radiation_mj_m2",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                soil_depth_m: 0.0,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.soil_depth_m",
        );
        assert_direct_domain(
            DirectGrowthInputs {
                otemp: annual.btemp,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.otemp",
        );
        assert_negative(
            DirectGrowthInputs {
                dlai: -1.0e-4,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.dlai",
        );
        assert_direct_domain(
            DirectGrowthInputs { hi: 1.1, ..annual }
                .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.hi",
        );
        assert_negative(
            DirectGrowthInputs {
                bbb: -1.0e-6,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.bbb",
        );
        assert_negative(
            DirectGrowthInputs {
                hmax: -1.0e-6,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.hmax",
        );
        assert_negative(
            DirectGrowthInputs {
                rtmmax: -1.0e-6,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.rtmmax",
        );
        DirectGrowthInputs {
            rtmmax: 0.0,
            ..perennial_inputs()
        }
        .validate_equation_inputs(DirectGrowthManagementClass::Perennial)
        .expect("SC-PLANT-001 zero perennial root cap is valid");
        assert_direct_domain(
            DirectGrowthInputs {
                rdmax: 0.0,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.rdmax",
        );
        assert_nonfinite(
            DirectGrowthInputs {
                gddmax: 0.0,
                monthly_temperature_max_c: [f64::NAN; 12],
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.monthly_temperature_max_c",
        );
        assert_negative(
            DirectGrowthInputs {
                et_demand_m: -1.0e-6,
                ..annual
            }
            .validate_for_management_class(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.et_demand_m",
        );
        assert_nonfinite(
            DirectGrowthInputs {
                plant_tolerance: f64::NAN,
                ..annual
            }
            .validate_equation_inputs(DirectGrowthManagementClass::AnnualOrFallow),
            "growth.plant_tolerance",
        );
    }

    #[test]
    fn active_growth_rejects_a_demand_that_would_overwrite_final_et_seed() {
        let identity = DirectRunIdentity::new(7, 2637, 1, 1).expect("identity");
        let mut frame = DirectDayFrame::seed(identity, 0, 0).expect("frame");
        frame.evapotranspiration_compute_inputs.et_demand_m = 0.004;
        let mut growth = annual_inputs();
        growth.et_demand_m = 0.006;
        let operands = DirectGrowthDownstreamOperands::from(
            growth
                .compute_annual_or_fallow()
                .expect("valid active growth"),
        );
        let error = frame
            .apply_growth_downstream_to_r4n(operands)
            .expect_err("an earlier growth demand must not replace final ET demand");
        assert_direct_domain(
            Err(error),
            "growth.et_demand_m must equal finalized evapotranspiration demand",
        );
        assert_eq!(
            frame
                .evapotranspiration_compute_inputs
                .et_demand_m
                .to_bits(),
            0.004_f64.to_bits()
        );
        assert!(
            !frame
                .evapotranspiration_compute_inputs
                .growth_context_required
        );
    }

    #[test]
    fn intval_zero_perennial_root_cap_uses_saturated_branch_before_division() {
        let mut inputs = perennial_inputs();
        inputs.rtmmax = 0.0;
        inputs.rdmax = 1.30;
        inputs.soil_depth_m = 0.90;
        inputs.state_before.root_mass_kg_m2 = 0.0;
        inputs.state_before.root_depth_m = 0.30;

        let state = inputs
            .compute_perennial()
            .expect("zero-cap perennial must bypass incremental root-depth division");

        assert_eq!(
            state.state_after.root_mass_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(state.state_after.root_depth_m.to_bits(), 0.90_f64.to_bits());
        assert!(state.state_after.root_depth_m.is_finite());
    }

    #[test]
    fn native_canopy_height_zero_positive_and_structural_vectors() {
        let zero = direct_native_canopy_height_m(0.0, 0.0, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-004 exact-zero biomass");
        assert_eq!(zero.to_bits(), 0.0_f64.to_bits());

        let positive = direct_native_canopy_height_m(0.05, 0.10, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-001 zero-to-positive limb");
        let expected = (1.0 - (-3.0_f64 * (0.05 + 0.10)).exp()) * 0.2;
        assert_eq!(positive.to_bits(), expected.to_bits());
        assert!(positive > 0.0);

        let structural = direct_native_canopy_height_m(0.0, 0.10, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-002 structural-only leaf-off");
        assert!(structural > 0.0);
    }

    #[test]
    fn native_canopy_height_reprojects_gsi_transition_states() {
        let deciduous_off = direct_native_canopy_height_m(0.0, 0.0, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-001 pre-transition state");
        let deciduous_on = direct_native_canopy_height_m(0.05, 0.0, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-001 zero-to-positive state");
        assert_eq!(deciduous_off.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            deciduous_on.to_bits(),
            ((1.0 - (-3.0_f64 * 0.05).exp()) * 0.2).to_bits()
        );
        assert!(deciduous_on > deciduous_off);

        let deciduous_leaf_off = direct_native_canopy_height_m(0.0, 0.0, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-002 deciduous leaf-off state");
        let structural_leaf_off = direct_native_canopy_height_m(0.0, 0.10, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-002 structural leaf-off state");
        assert_eq!(deciduous_leaf_off.to_bits(), 0.0_f64.to_bits());
        assert!(structural_leaf_off > 0.0);

        let evergreen_floor = direct_native_canopy_height_m(0.02, 0.10, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-003 GSI21-zero evergreen floor");
        assert!(evergreen_floor > structural_leaf_off);
    }

    #[test]
    fn legacy_canopy_height_preserves_exact_zero_short_circuits() {
        let zero_biomass = direct_growth_canopy_height_m(0.0, f64::MAX, 0.2)
            .expect("zero legacy biomass bypasses exponent arithmetic");
        assert_eq!(zero_biomass.to_bits(), 0.0_f64.to_bits());

        let zero_height = direct_growth_canopy_height_m(f64::MAX, f64::MAX, -0.0)
            .expect("zero legacy maximum height bypasses exponent arithmetic");
        assert_eq!(zero_height.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn native_canopy_height_is_monotone_and_allows_finite_saturation() {
        let low = direct_native_canopy_height_m(0.01, 0.0, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-004 low endpoint");
        let high = direct_native_canopy_height_m(0.20, 0.10, 3.0, 0.2)
            .expect("TV-PLANT-GSI-HC-004 high endpoint");
        assert!(low > 0.0 && low < high && high <= 0.2);

        let saturated = direct_native_canopy_height_m(1.0, 0.0, 1.0e300, 0.2)
            .expect("finite exponential saturation is valid");
        assert_eq!(saturated.to_bits(), 0.2_f64.to_bits());
    }

    #[test]
    fn native_canopy_height_rejects_invalid_and_incoherent_arithmetic() {
        for (foliar, structural, bbb, hmax) in [
            (0.1, 0.0, 0.0, 0.2),
            (0.1, 0.0, -1.0, 0.2),
            (0.1, 0.0, f64::NAN, 0.2),
            (0.1, 0.0, 3.0, 0.0),
            (0.1, 0.0, 3.0, f64::INFINITY),
            (f64::MAX, f64::MAX, 1.0, 0.2),
            (f64::MAX, 0.0, 2.0, 0.2),
            (f64::MIN_POSITIVE, 0.0, f64::MIN_POSITIVE, 0.2),
        ] {
            assert!(
                direct_native_canopy_height_m(foliar, structural, bbb, hmax).is_err(),
                "TV-PLANT-GSI-HC-005 must reject ({foliar}, {structural}, {bbb}, {hmax})"
            );
        }

        for (inputs, expected_field) in [
            (
                (0.1, 0.0, 0.0, 0.2),
                "growth.native_canopy_height_coefficient_m2_kg",
            ),
            (
                (0.1, 0.0, 3.0, 0.0),
                "growth.native_maximum_canopy_height_m",
            ),
            (
                (f64::MIN_POSITIVE, 0.0, f64::MIN_POSITIVE, 0.2),
                "growth.native_canopy_height_m",
            ),
        ] {
            let error = direct_native_canopy_height_m(inputs.0, inputs.1, inputs.2, inputs.3)
                .expect_err("TV-PLANT-GSI-HC-005 typed field must reject");
            assert!(matches!(
                error,
                DirectRuntimeError::DirectDomainViolation { field } if field == expected_field
            ));
        }
        for (inputs, expected_field) in [
            (
                (f64::MAX, f64::MAX, 1.0, 0.2),
                "growth.native_total_aboveground_biomass_kg_m2",
            ),
            (
                (f64::MAX, 0.0, 2.0, 0.2),
                "growth.canopy_height_exponent_magnitude",
            ),
        ] {
            let error = direct_native_canopy_height_m(inputs.0, inputs.1, inputs.2, inputs.3)
                .expect_err("TV-PLANT-GSI-HC-005 non-finite field must reject");
            assert!(matches!(
                error,
                DirectRuntimeError::NonFiniteDirectValue { field } if field == expected_field
            ));
        }
    }

    #[test]
    fn deferred_native_biology_matches_legacy_state_without_et_attachment() {
        let legacy_inputs = annual_inputs();
        let legacy = legacy_inputs
            .compute_annual_or_fallow()
            .expect("valid legacy growth");
        let native = legacy_inputs
            .defer_et_demand()
            .compute_annual_biology()
            .expect("same biological calculation");
        assert_eq!(native.state_before(), legacy.state_before);
        assert_eq!(native.state_after(), legacy.state_after);
        assert_eq!(
            native.water_stress().to_bits(),
            legacy.water_stress.to_bits()
        );
        assert_eq!(
            native.regulation_factor().to_bits(),
            legacy.regulation_factor.to_bits()
        );
        assert_eq!(
            native.daily_biomass_increment_kg_m2().to_bits(),
            legacy.daily_biomass_increment_kg_m2.to_bits()
        );
    }
}
