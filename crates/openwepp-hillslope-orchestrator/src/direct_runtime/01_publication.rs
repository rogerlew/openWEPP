use crate::direct_runtime::no_irs_cap::DirectStrictV1SourceReceipt;
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, FiniteDimensionless, LinearRateMetersPerSecond,
    SignedDailyDepthMillimeters, WaterDepthMeters,
};

/// Immutable native root-demand operands, with an explicit source lineage.
/// The selected demand branch is supplied by the Direct boundary; the native
/// route must never manufacture a PMET/PT choice or atmospheric operand.
#[derive(Debug, Clone, PartialEq)]
pub enum DirectNativeGroundDemandWitness {
    Pmet {
        eto_mm_day: SignedDailyDepthMillimeters,
        kcb_adjusted: FiniteDimensionless,
        rawp: FiniteDimensionless,
    },
    Pt {
        eu_m: WaterDepthMeters,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundRootDemandWitness {
    pub identity: crate::direct_runtime::DirectNativeGroundDayIdentity,
    pub source_lineage: String,
    pub root_depth_m: WaterDepthMeters,
    pub lai: FiniteDimensionless,
    /// None selects the source no-crop management branch. Some selects the
    /// active-crop branch, whose nonpositive source value uses canonical 0.25.
    pub management_pltol: Option<FiniteDimensionless>,
    pub demand: DirectNativeGroundDemandWitness,
}

/// Immutable, source-owned WB14 operands for one native 24-hour day.  They
/// are deliberately carried with the native packet: the selected native path
/// must not infer hydraulic authority from the legacy daily inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundWb14Witness {
    pub identity: crate::direct_runtime::DirectNativeGroundDayIdentity,
    pub tile_id: String,
    pub receiver_lineage: String,
    pub effective_conductivity: LinearRateMetersPerSecond,
    pub matric_potential: WaterDepthMeters,
    pub storage_capacity: WaterDepthMeters,
    pub depression_storage_capacity: WaterDepthMeters,
}

/// Partial thermal/rain input custody for one native hourly day.
///
/// This packet is not a qualified normal-input bundle and cannot execute until
/// the atomic Direct/WB14/PMET join is implemented. Public executors reject it.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundHourlyDayInput {
    pub identity: crate::direct_runtime::DirectNativeGroundDayIdentity,
    pub source_id: String,
    pub provider_id: String,
    pub area_id: String,
    pub requests: [crate::NativeGroundRunRequest; 24],
    pub rain_receipts: [crate::NativeGroundHourlyRainReceipt; 24],
    /// A separately-custodied upstream native-liquid arrival.  It is not
    /// precipitation and therefore must not replace or be folded into the
    /// source rain receipt at the wire boundary.  The native executor admits
    /// it as a distinct WB14 caloric-pool receipt after local litter/rain
    /// physics has completed.
    pub inter_ofe_liquid_receipts: [Vec<DirectNativeGroundInterOfeLiquidReceipt>; 24],
    /// Only the V4 executor factory may mint this opaque custody witness.
    /// Bare liquid receipts are never an authorization to execute a V4 lane.
    pub v4_transfer_capability: Option<Box<DirectNativeV4TransferCapability>>,
    pub wb14: DirectNativeGroundWb14Witness,
    /// Qualified Direct root and atmospheric demand lineage for the hour-24
    /// v13 branch. It is carried even on earlier hours so candidate validation
    /// proves one immutable daily source rather than installing a default.
    pub root_demand: DirectNativeGroundRootDemandWitness,
    /// V3-only sealed weather/hydraulic identity.  Legacy V1/V2 packets keep
    /// this absent; V3 execution requires an exact join to its growth seal.
    pub v3_weather_binding: Option<DirectNativeV3WeatherBinding>,
}

/// Opaque completed-upper-result custody for the one admitted V4 edge.
/// Fields intentionally remain private: JSON callers cannot construct or
/// modify a transfer capability.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeV4TransferCapability {
    pub(crate) schema: &'static str,
    pub(crate) version: u8,
    pub(crate) run_id: u64,
    pub(crate) donor_lane: u32,
    pub(crate) receiver_lane: u32,
    pub(crate) day_index: usize,
    pub(crate) day_ordinal: u64,
    pub(crate) day_interval_id: u64,
    pub(crate) donor_area_m2: f64,
    pub(crate) receiver_area_m2: f64,
    pub(crate) donor_source_id: String,
    pub(crate) donor_provider_id: String,
    pub(crate) donor_tile_id: String,
    pub(crate) donor_area_id: String,
    pub(crate) receiver_source_id: String,
    pub(crate) receiver_provider_id: String,
    pub(crate) receiver_tile_id: String,
    pub(crate) receiver_area_id: String,
    pub(crate) calendar_date: String,
    pub(crate) start_s: f64,
    pub(crate) end_s: f64,
    pub(crate) donor_final_state: Box<crate::native_ground::NativeGroundState>,
    pub(crate) donor_inventory: Box<crate::direct_runtime::DirectNativeDailyInventory>,
    pub(crate) hours: [DirectNativeV4TransferHour; 24],
}

/// Private donor-basis operands retained inside the completed-result
/// capability.  They are deliberately not the public packet receipts: the
/// receiver basis is derived once, at capability materialization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DirectNativeV4TransferHour {
    pub(crate) hour_ordinal: u8,
    pub(crate) interval_id: u64,
    pub(crate) wb14_depth_m: WaterDepthMeters,
    pub(crate) wb14_mass: AreaMass,
    pub(crate) wb14_enthalpy: AreaEnergy,
    pub(crate) top_depth_m: WaterDepthMeters,
    pub(crate) top_mass: AreaMass,
    pub(crate) top_enthalpy: AreaEnergy,
    pub(crate) lateral_depth_m: WaterDepthMeters,
    pub(crate) lateral_mass: AreaMass,
    pub(crate) lateral_enthalpy: AreaEnergy,
}

/// Read-only reporting projection of the authenticated V4 capability.  It is
/// intentionally a value view: public output cannot feed operands back into
/// the executor or mint a new transfer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectNativeV4TransferHourView {
    pub hour_ordinal: u8,
    pub interval_id: u64,
    pub wb14_depth_m: f64,
    pub wb14_mass_kg_m2: f64,
    pub wb14_enthalpy_j_m2: f64,
    pub top_depth_m: f64,
    pub top_mass_kg_m2: f64,
    pub top_enthalpy_j_m2: f64,
    pub lateral_depth_m: f64,
    pub lateral_mass_kg_m2: f64,
    pub lateral_enthalpy_j_m2: f64,
}

impl DirectNativeV4TransferCapability {
    #[must_use]
    pub fn transfer_hour_views(&self) -> [DirectNativeV4TransferHourView; 24] {
        self.hours.map(|hour| DirectNativeV4TransferHourView {
            hour_ordinal: hour.hour_ordinal,
            interval_id: hour.interval_id,
            wb14_depth_m: hour.wb14_depth_m.as_meters(),
            wb14_mass_kg_m2: hour.wb14_mass.as_kg_m2(),
            wb14_enthalpy_j_m2: hour.wb14_enthalpy.as_j_m2(),
            top_depth_m: hour.top_depth_m.as_meters(),
            top_mass_kg_m2: hour.top_mass.as_kg_m2(),
            top_enthalpy_j_m2: hour.top_enthalpy.as_j_m2(),
            lateral_depth_m: hour.lateral_depth_m.as_meters(),
            lateral_mass_kg_m2: hour.lateral_mass.as_kg_m2(),
            lateral_enthalpy_j_m2: hour.lateral_enthalpy.as_j_m2(),
        })
    }
}

/// One accepted upstream native-hydraulic liquid arrival on the receiver's
/// area basis.  Its energy is the actual donor debit, not a temperature-based
/// reconstruction.  Component custody remains with the V4 public receipt;
/// this receiver operand deliberately carries only the physical mixture input.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeGroundInterOfeLiquidReceipt {
    pub component: DirectNativeGroundInterOfeLiquidComponent,
    pub mass: AreaMass,
    pub enthalpy: AreaEnergy,
    pub receiver_lineage: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectNativeGroundInterOfeLiquidComponent {
    Wb14Runoff,
    TopSaturation,
    Lateral,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeV3WeatherBinding {
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    pub radiation_mj_m2: f64,
    pub monthly_temperature_max_c: [f64; 12],
    pub monthly_temperature_min_c: [f64; 12],
    pub soil_depth_m: f64,
}

impl DirectNativeGroundHourlyDayInput {
    #[allow(
        clippy::too_many_lines,
        reason = "The exact hourly binding checks intentionally remain adjacent for auditability."
    )]
    pub(crate) fn validate_for_binding(
        &self,
        binding: &DirectNativeGroundBinding,
        day_index: usize,
    ) -> Result<(), DirectRuntimeError> {
        if self.source_id.is_empty()
            || self.provider_id.is_empty()
            || self.area_id.is_empty()
            || self.identity.calendar_date.is_empty()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.identity",
            });
        }
        if self.wb14.tile_id.is_empty() || self.wb14.receiver_lineage.is_empty() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.wb14_witness",
            });
        }
        self.validate_root_demand()?;
        if self.identity.source_id != self.source_id
            || self.identity.provider_id != self.provider_id
            || self.identity.tile_id != self.wb14.tile_id
            || self.identity.area_id != self.area_id
            || self.identity.day_index != day_index
            || self.source_id != binding.source_id
            || self.provider_id != binding.provider_id
            || self.wb14.tile_id != binding.tile_id
            || self.area_id != binding.area_id
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.immutable_binding",
            });
        }
        let first_start = self.requests[0].start_time_s;
        let identity_start = self.identity.start.as_seconds();
        let identity_end = self.identity.end.as_seconds();
        if first_start.to_bits() != identity_start.to_bits()
            || !identity_end.is_finite()
            || identity_end <= identity_start
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.identity_clock",
            });
        }
        if !first_start.is_finite() || first_start < 0.0 || first_start % 3600.0 != 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hour_grid",
            });
        }
        for (hour, (request, rain)) in self.requests.iter().zip(&self.rain_receipts).enumerate() {
            if request.duration_s.to_bits() != 3600.0_f64.to_bits() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.duration_s",
                });
            }
            let hour =
                u8::try_from(hour).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.hour_grid",
                })?;
            let expected_start = first_start + f64::from(hour) * 3600.0;
            if !request.start_time_s.is_finite()
                || request.start_time_s.to_bits() != expected_start.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.chronology",
                });
            }
            let request_end = request.start_time_s + request.duration_s;
            if hour == 23 && request_end.to_bits() != identity_end.to_bits() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.identity_clock",
                });
            }
            if request.interval.provider_id != self.provider_id
                || request.interval.area_id != self.area_id
                || request.boundary.provider_id != self.provider_id
                || request.boundary.area_id != self.area_id
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.provider_area",
                });
            }
            rain.validate_for_duration(request.duration_s)
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.rain_receipt",
                })?;
            let mut components = [false; 3];
            for receipt in &self.inter_ofe_liquid_receipts[usize::from(hour)] {
                let component = match receipt.component {
                    DirectNativeGroundInterOfeLiquidComponent::Wb14Runoff => 0,
                    DirectNativeGroundInterOfeLiquidComponent::TopSaturation => 1,
                    DirectNativeGroundInterOfeLiquidComponent::Lateral => 2,
                };
                if !receipt.mass.as_kg_m2().is_finite()
                    || !receipt.enthalpy.as_j_m2().is_finite()
                    || receipt.mass.as_kg_m2() < 0.0
                    || receipt.receiver_lineage.is_empty()
                    || (receipt.mass.as_kg_m2() == 0.0 && receipt.enthalpy.as_j_m2() != 0.0)
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.inter_ofe_liquid_receipt",
                    });
                }
                if std::mem::replace(&mut components[component], true) {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.inter_ofe_liquid_component",
                    });
                }
            }
        }
        Ok(())
    }

    fn validate_root_demand(&self) -> Result<(), DirectRuntimeError> {
        let root = &self.root_demand;
        if root.identity != self.identity
            || root.source_lineage.is_empty()
            || root.lai.as_f64() < 0.0
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.root_demand",
            });
        }
        if self.wb14.identity != self.identity || self.wb14.identity.tile_id != self.wb14.tile_id {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.wb14_identity",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPublicationFrame {
    pub runoff_m: f64,
    pub infiltration_m: f64,
    pub evapotranspiration_m: f64,
    pub drainage_m: f64,
    pub lateral_flow_m: f64,
}

impl DirectPublicationFrame {
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            runoff_m: 0.0,
            infiltration_m: 0.0,
            evapotranspiration_m: 0.0,
            drainage_m: 0.0,
            lateral_flow_m: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectPublicationCalendarDay {
    pub year: i32,
    pub julian_day: u16,
    pub month: i8,
    pub day_of_month: i8,
    pub water_year: i16,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPublicationDayInput {
    pub no_irs_cap_proof: Option<Box<DirectNoIrsCapProof>>,
    strict_v1_source_receipt: Option<Box<DirectStrictV1SourceReceipt>>,
    pub calendar: DirectPublicationCalendarDay,
    pub precipitation_m: f64,
    pub effective_temperature_c: f64,
    pub interception_m: f64,
    pub erosion_producer_required: bool,
    pub wat5_subhourly_requested: bool,
    pub initial_soil_water_m: Option<f64>,
    pub storage_input_inputs: Option<DirectStorageInputInputs>,
    pub liquid_input_inputs: Option<DirectLiquidInputInputs>,
    pub percolation_inputs: Option<DirectPercolationInputs>,
    /// Source-owned, pre-builder/pre-frost layer snapshot for raw M-I
    /// pre-storage provenance. Native derived/rebalanced layers must not use
    /// this surface unless their producer captured the source state first.
    pub pre_builder_raw_layers: Option<Vec<DirectSubsurfaceLayerState>>,
    pub infiltration_depression_inputs: Option<DirectInfiltrationDepressionInputs>,
    pub subsurface_compute_inputs: Option<DirectSubsurfaceComputeInputs>,
    pub decomposition_inputs: Option<DirectDecompositionInputs>,
    pub residue_partition_inputs: Option<DirectResiduePartitionInputs>,
    pub evapotranspiration_compute_inputs: Option<DirectEvapotranspirationComputeInputs>,
    pub annual_growth_inputs: Option<DirectGrowthInputs>,
    pub perennial_growth_inputs: Option<DirectGrowthInputs>,
    pub canopy_cover_fraction: Option<f64>,
    pub snow_coupling_inputs: Option<DirectSnowCouplingInputs>,
    pub hydrology_projection_inputs: Option<DirectHydrologyProjectionInputs>,
    pub erosion_inputs: Option<DirectErosionInputs>,
    pub frost_storage_liquid_delta_m: Option<f64>,
    pub winter_frost_compute_inputs: Option<crate::hydrology::DirectWinterFrostComputeInputs>,
    // Single-solve authority (WP-2): the day's frost partition outcome,
    // solved once by the runner authority from start-of-day lane state.
    pub winter_frost_outcome: Option<Box<crate::hydrology::DirectWinterFrostPartitionOutcome>>,
    pub frost_layer_carry_projection: Option<Vec<DirectFrostLayerCarryProjection>>,
    pub frost_runtime_carry: Option<DirectFrostRuntimeCarry>,
    /// Evidence-only pre-day frozen store selected by the runner frost authority.
    pub water_balance_pre_frozen_m: Option<f64>,
    /// Partial native join packet with supplied thermal/rain/WB14/root witnesses.
    /// It is retained on the day
    /// candidate for the next increment's atomic receiver/executor join.
    pub native_ground_day_input: Option<Box<DirectNativeGroundHourlyDayInput>>,
}

impl DirectPublicationDayInput {
    #[must_use]
    pub fn calendar_only(calendar: DirectPublicationCalendarDay) -> Self {
        Self {
            no_irs_cap_proof: None,
            strict_v1_source_receipt: None,
            calendar,
            precipitation_m: 0.0,
            effective_temperature_c: 0.0,
            interception_m: 0.0,
            erosion_producer_required: false,
            wat5_subhourly_requested: false,
            initial_soil_water_m: None,
            storage_input_inputs: None,
            liquid_input_inputs: None,
            percolation_inputs: None,
            pre_builder_raw_layers: None,
            infiltration_depression_inputs: None,
            subsurface_compute_inputs: None,
            decomposition_inputs: None,
            residue_partition_inputs: None,
            evapotranspiration_compute_inputs: None,
            annual_growth_inputs: None,
            perennial_growth_inputs: None,
            canopy_cover_fraction: None,
            snow_coupling_inputs: None,
            hydrology_projection_inputs: None,
            erosion_inputs: None,
            frost_storage_liquid_delta_m: None,
            winter_frost_compute_inputs: None,
            winter_frost_outcome: None,
            frost_layer_carry_projection: None,
            frost_runtime_carry: None,
            water_balance_pre_frozen_m: None,
            native_ground_day_input: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectFrostLayerCarryProjection {
    pub layer_index: usize,
    pub fine_layer_count: usize,
    pub fine_layer_thickness_m: f64,
}

impl DirectFrostLayerCarryProjection {
    fn validate_for_layer(
        self,
        expected_layer_index: usize,
        layer: &DirectSubsurfaceLayerState,
    ) -> Result<(), DirectRuntimeError> {
        if self.layer_index != expected_layer_index
            || self.fine_layer_count == 0
            || !self.fine_layer_thickness_m.is_finite()
            || self.fine_layer_thickness_m <= WB11_ZERO_THRESHOLD
            || !layer.depth_m.is_finite()
            || layer.depth_m <= WB11_ZERO_THRESHOLD
            || self.fine_layer_thickness_m > layer.depth_m + WB11_ZERO_THRESHOLD
            || !layer.theta_m.is_finite()
            || !layer.residual_theta.is_finite()
            || !layer.frozen_depth_m.is_finite()
            || layer.frozen_depth_m < -WB11_ZERO_THRESHOLD
            || layer.frozen_depth_m > layer.depth_m + WB11_ZERO_THRESHOLD
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "frost_layer_carry_projection",
            });
        }
        Ok(())
    }

    fn projected_theta_m(self, layer: &DirectSubsurfaceLayerState) -> f64 {
        if layer.frozen_depth_m <= WB11_ZERO_THRESHOLD {
            return layer.theta_m;
        }
        let mut remaining_frozen_depth_m = layer.frozen_depth_m.max(0.0);
        let unfrozen_depth_m = (layer.depth_m - layer.frozen_depth_m).max(0.0);
        let slsw_theta = if unfrozen_depth_m > WB11_ZERO_THRESHOLD {
            layer.residual_theta + layer.theta_m / unfrozen_depth_m
        } else {
            layer.residual_theta
        };
        let active_liquid_theta = (slsw_theta - layer.residual_theta).max(0.0);
        let mut active_liquid_m = 0.0_f64;
        for _ in 0..self.fine_layer_count {
            let slfsd_m = remaining_frozen_depth_m
                .min(self.fine_layer_thickness_m)
                .max(0.0);
            remaining_frozen_depth_m = (remaining_frozen_depth_m - slfsd_m).max(0.0);
            let fine_unfrozen_depth_m = (self.fine_layer_thickness_m - slfsd_m).max(0.0);
            active_liquid_m += active_liquid_theta * fine_unfrozen_depth_m;
        }
        active_liquid_m
    }
}

fn apply_direct_frost_carry_projection(
    layers: &mut [DirectSubsurfaceLayerState],
    projection: Option<&[DirectFrostLayerCarryProjection]>,
) -> Result<(), DirectRuntimeError> {
    let Some(projection) = projection else {
        return Ok(());
    };
    if projection.len() != layers.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "frost_layer_carry_projection.layer_count",
        });
    }
    for (layer_offset, layer) in layers.iter_mut().enumerate() {
        let layer_index = layer_offset + 1;
        let projection = projection
            .iter()
            .find(|projection| projection.layer_index == layer_index)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "frost_layer_carry_projection.layer_index",
            })?;
        projection.validate_for_layer(layer_index, layer)?;
        layer.theta_m = projection.projected_theta_m(layer);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectPublicationRunMetadata {
    pub run_name: String,
    pub runtime_selection: String,
    pub output_policy: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectRunPublicationFrame {
    pub identity: DirectRunIdentity,
    pub metadata: DirectPublicationRunMetadata,
    pub rows: Vec<DirectPublicationDayRow>,
}

impl DirectRunPublicationFrame {
    fn new(
        identity: DirectRunIdentity,
        metadata: DirectPublicationRunMetadata,
        expected_row_count: usize,
    ) -> Self {
        Self {
            identity,
            metadata,
            rows: Vec::with_capacity(expected_row_count),
        }
    }

    fn validate_complete(&self) -> Result<(), DirectRuntimeError> {
        let expected_row_count = self
            .identity
            .lane_count
            .checked_mul(self.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        if self.rows.len() != expected_row_count {
            return Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count,
                actual_row_count: self.rows.len(),
            });
        }
        Ok(())
    }

    #[must_use]
    pub fn rows(&self) -> &[DirectPublicationDayRow] {
        &self.rows
    }

    #[must_use]
    pub fn first_day(&self) -> Option<&DirectPublicationDayRow> {
        self.rows.first()
    }

    #[must_use]
    pub fn last_day(&self) -> Option<&DirectPublicationDayRow> {
        self.rows.last()
    }
}

/// Untrusted receipt-derived native daily audit. It deliberately has no legacy
/// daily-row fields and is not an authenticated or publishable RME result.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNativeDailyAudit {
    pub run_id: u64,
    pub hillslope_id: u32,
    pub lane_id: u32,
    pub lane_index: usize,
    pub day_index: usize,
    pub calendar: DirectPublicationCalendarDay,
    pub source_id: String,
    pub receipt_count: usize,
    pub initial_total_water_kg_m2: f64,
    pub final_total_water_kg_m2: f64,
    pub initial_enthalpy_j_m2: f64,
    pub final_enthalpy_j_m2: f64,
    pub rain_mass_in_kg_m2: f64,
    pub floor_drain_mass_out_kg_m2: f64,
    pub vapor_liquid_mass_in_kg_m2: f64,
    pub vapor_liquid_mass_out_kg_m2: f64,
    pub vapor_ice_mass_in_kg_m2: f64,
    pub vapor_ice_mass_out_kg_m2: f64,
    pub rain_energy_in_j_m2: f64,
    pub floor_drain_energy_out_j_m2: f64,
    pub vapor_energy_in_j_m2: f64,
    pub vapor_energy_out_j_m2: f64,
    pub q_sw_j_m2: f64,
    pub q_lw_j_m2: f64,
    pub sensible_energy_out_j_m2: f64,
    pub sealed_ep_m: f64,
    pub sealed_ws: f64,
}

impl DirectNativeDailyAudit {
    #[allow(
        clippy::too_many_lines,
        reason = "The result projection validates every published contract operand at one boundary."
    )]
    pub(crate) fn from_committed_candidate(
        day_frame: &DirectDayFrame,
        day_input: &DirectPublicationDayInput,
        lane: &DirectLaneFrame,
    ) -> Result<Self, DirectRuntimeError> {
        let inventory = day_frame.native_daily_inventory.as_deref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "native daily receipt inventory",
            },
        )?;
        let source_id = day_frame
            .native_ground_owner
            .as_ref()
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native committed owner",
            })?
            .binding
            .source_id
            .clone();
        let total_water = |state: &crate::native_ground::NativeGroundState| {
            state.litter.total_water.as_kg_m2()
                + state
                    .soil
                    .iter()
                    .map(|layer| layer.total_water.as_kg_m2())
                    .sum::<f64>()
        };
        let total_enthalpy = |state: &crate::native_ground::NativeGroundState| {
            state.litter.enthalpy.as_j_m2()
                + state
                    .soil
                    .iter()
                    .map(|layer| layer.enthalpy.as_j_m2())
                    .sum::<f64>()
        };
        let closure = &inventory.closure;
        let result = Self {
            run_id: day_frame.identity.run_id,
            hillslope_id: day_frame.identity.hillslope_id,
            lane_id: lane.lane_id,
            lane_index: day_frame.lane_index,
            day_index: day_frame.day_index,
            calendar: day_input.calendar,
            source_id,
            receipt_count: inventory.receipts.len(),
            initial_total_water_kg_m2: total_water(&inventory.initial),
            final_total_water_kg_m2: total_water(&inventory.final_state),
            initial_enthalpy_j_m2: total_enthalpy(&inventory.initial),
            final_enthalpy_j_m2: total_enthalpy(&inventory.final_state),
            rain_mass_in_kg_m2: closure.rain_mass_in,
            floor_drain_mass_out_kg_m2: closure.floor_drain_mass_out,
            vapor_liquid_mass_in_kg_m2: closure.vapor_liquid_mass_in,
            vapor_liquid_mass_out_kg_m2: closure.vapor_liquid_mass_out,
            vapor_ice_mass_in_kg_m2: closure.vapor_ice_mass_in,
            vapor_ice_mass_out_kg_m2: closure.vapor_ice_mass_out,
            rain_energy_in_j_m2: closure.rain_energy_in,
            floor_drain_energy_out_j_m2: closure.floor_drain_energy_out,
            vapor_energy_in_j_m2: closure.vapor_energy_in,
            vapor_energy_out_j_m2: closure.vapor_energy_out,
            q_sw_j_m2: closure.q_sw,
            q_lw_j_m2: closure.q_lw,
            sensible_energy_out_j_m2: closure.sensible,
            sealed_ep_m: inventory.final_ep_m,
            sealed_ws: inventory.final_ws,
        };
        let finite = [
            result.initial_total_water_kg_m2,
            result.final_total_water_kg_m2,
            result.initial_enthalpy_j_m2,
            result.final_enthalpy_j_m2,
            result.rain_mass_in_kg_m2,
            result.floor_drain_mass_out_kg_m2,
            result.vapor_liquid_mass_in_kg_m2,
            result.vapor_liquid_mass_out_kg_m2,
            result.vapor_ice_mass_in_kg_m2,
            result.vapor_ice_mass_out_kg_m2,
            result.rain_energy_in_j_m2,
            result.floor_drain_energy_out_j_m2,
            result.vapor_energy_in_j_m2,
            result.vapor_energy_out_j_m2,
            result.q_sw_j_m2,
            result.q_lw_j_m2,
            result.sensible_energy_out_j_m2,
            result.sealed_ep_m,
            result.sealed_ws,
        ];
        if result.receipt_count != DIRECT_TRANSFER_HOUR_COUNT
            || result.source_id.is_empty()
            || finite.iter().any(|value| !value.is_finite())
            || result.initial_total_water_kg_m2 < 0.0
            || result.final_total_water_kg_m2 < 0.0
            || result.rain_mass_in_kg_m2 < 0.0
            || result.floor_drain_mass_out_kg_m2 < 0.0
            || result.vapor_liquid_mass_in_kg_m2 < 0.0
            || result.vapor_liquid_mass_out_kg_m2 < 0.0
            || result.vapor_ice_mass_in_kg_m2 < 0.0
            || result.vapor_ice_mass_out_kg_m2 < 0.0
            || result.floor_drain_energy_out_j_m2 < 0.0
            || result.vapor_energy_out_j_m2 < 0.0
            || result.sensible_energy_out_j_m2 < 0.0
            || !(0.0..=1.0).contains(&result.sealed_ws)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_result",
            });
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPublicationDayRow {
    pub run_id: u64,
    pub hillslope_id: u32,
    pub lane_id: u32,
    pub ofe_id: u32,
    pub lane_index: usize,
    pub day_index: usize,
    pub sim_day_index: i32,
    pub calendar: DirectPublicationCalendarDay,
    pub area_m2: f64,
    pub climate: DirectPublicationClimateOperands,
    pub liquid_input: DirectPublicationLiquidInputOperands,
    pub runoff: DirectPublicationRunoffOperands,
    pub evaporation: DirectPublicationEvaporationOperands,
    pub subsurface: DirectPublicationSubsurfaceOperands,
    pub transfer: DirectPublicationTransferOperands,
    pub storage: DirectPublicationStorageOperands,
    pub water_temperature: DirectPublicationWaterTemperatureOperands,
    pub profile: DirectPublicationProfileOperands,
    pub interception: DirectPublicationInterceptionOperands,
    pub erosion: DirectPublicationErosionOperands,
    /// Raw, independently captured operands for the streamed M-E4/M-I water
    /// balance provenance sidecar.  These are intentionally not WB13 aliases.
    pub water_balance: DirectPublicationWaterBalanceOperands,
    /// DC01 unit-normalized hourly weights of THIS lane's OWN surface
    /// runoff (`INV-RUNOFFPART-031` M2 distribution recomputed at
    /// publication over the lane's own `wb14_hourly_excess` +
    /// `ui_SCrunf`-lineage carry — NOT `lane.transfer`, which carries the
    /// downstream INFLOW distribution). In-memory only (the parquet sink
    /// maps named columns); consumed by the Lane D seam shadow to
    /// reconstruct the routed source series (`weights[h] × runvol/area`,
    /// deliberately NOT published `QOFE`, which aliases cumulative `Q`) per
    /// the ADR-0036 weights-times-total hourly-flow authority.
    pub dc01_surface_hourly_weights: [f64; DIRECT_TRANSFER_HOUR_COUNT],
}

/// Publication-module boundary: native days never manufacture the mandatory
/// legacy evaporation/water-balance row just to pass a callback.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Legacy rows are the established direct callback payload; the native audit borrows the frame inventory."
)]
pub(crate) enum DirectPublicationRecord<'a> {
    Legacy(DirectPublicationDayRow),
    Native(&'a crate::direct_runtime::DirectNativeDailyInventory),
}

impl<'a> DirectPublicationRecord<'a> {
    /// Native publication never constructs legacy pre-day water-balance
    /// operands: its receipt inventory is the complete private audit input.
    pub(crate) fn from_native_day_frame(
        day_frame: &'a DirectDayFrame,
    ) -> Result<Self, DirectRuntimeError> {
        let inventory = day_frame.native_daily_inventory.as_deref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "native daily receipt inventory",
            },
        )?;
        Ok(Self::Native(inventory))
    }

    pub(crate) fn from_day_frame_with_water_balance(
        day_frame: &'a DirectDayFrame,
        day_input: &DirectPublicationDayInput,
        lane: &DirectLaneFrame,
        pre_day: DirectPublicationPreDayWaterBalance,
        outgoing: Option<DirectPublishedTransfer>,
        active_routing: Option<DirectPublicationActiveRoutingEvidence>,
    ) -> Result<Self, DirectRuntimeError> {
        if day_frame.native_ground_owner.is_some() || day_frame.native_ground_day_input.is_some() {
            return Self::from_native_day_frame(day_frame);
        }
        Ok(Self::Legacy(
            DirectPublicationDayRow::from_day_frame_with_water_balance(
                day_frame,
                day_input,
                lane,
                pre_day,
                outgoing,
                active_routing,
            )?,
        ))
    }

    pub(crate) fn reject_before_legacy_callback(
        &self,
    ) -> Result<&DirectPublicationDayRow, DirectRuntimeError> {
        match self {
            Self::Legacy(row) => Ok(row),
            Self::Native(_) => Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native daily publication record",
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPublicationWaterBalanceOperands {
    pub storage_pre_liquid_m: f64,
    pub storage_pre_frozen_m: f64,
    pub storage_post_layers_m: f64,
    pub storage_post_reconciled_m: f64,
    pub storage_post_frozen_m: f64,
    pub storage_post_frozen_layers_m: f64,
    pub frost_net_liquid_delta_m: f64,
    pub frost_exchange_frozen_before_m: f64,
    pub frost_exchange_frozen_after_m: f64,
    pub watpdg_m: f64,
    pub watbtm_m: f64,
    /// Authoritative PMET condensation return carried by storage reconciliation.
    pub evapotranspiration_storage_return_m: f64,
    pub incoming_surface_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub incoming_lateral_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub outgoing_surface_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub outgoing_lateral_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub recipient_area_m2: Option<f64>,
    pub incoming_upstream_area_ratio: f64,
    pub local_surface_export_m: f64,
    pub local_lateral_export_m: f64,
    /// Active-router evidence is retained independently of the optional trace.
    /// Volumes are solver/soil books on their declared physical bases (m3).
    pub active_router_owned: bool,
    pub active_soil_release_m3: f64,
    pub active_solver_injected_m3: f64,
    pub active_solver_inflow_m3: f64,
    pub active_solver_outflow_m3: f64,
    pub active_mesh_storage_delta_m3: f64,
    pub active_clamp_m3: f64,
}

impl Default for DirectPublicationWaterBalanceOperands {
    fn default() -> Self {
        Self {
            storage_pre_liquid_m: 0.0,
            storage_pre_frozen_m: 0.0,
            storage_post_layers_m: 0.0,
            storage_post_reconciled_m: 0.0,
            storage_post_frozen_m: 0.0,
            storage_post_frozen_layers_m: 0.0,
            frost_net_liquid_delta_m: 0.0,
            frost_exchange_frozen_before_m: 0.0,
            frost_exchange_frozen_after_m: 0.0,
            watpdg_m: 0.0,
            watbtm_m: 0.0,
            evapotranspiration_storage_return_m: 0.0,
            incoming_surface_hourly_m: [0.0; DIRECT_TRANSFER_HOUR_COUNT],
            incoming_lateral_hourly_m: [0.0; DIRECT_TRANSFER_HOUR_COUNT],
            outgoing_surface_hourly_m: [0.0; DIRECT_TRANSFER_HOUR_COUNT],
            outgoing_lateral_hourly_m: [0.0; DIRECT_TRANSFER_HOUR_COUNT],
            recipient_area_m2: None,
            incoming_upstream_area_ratio: 0.0,
            local_surface_export_m: 0.0,
            local_lateral_export_m: 0.0,
            active_router_owned: false,
            active_soil_release_m3: 0.0,
            active_solver_injected_m3: 0.0,
            active_solver_inflow_m3: 0.0,
            active_solver_outflow_m3: 0.0,
            active_mesh_storage_delta_m3: 0.0,
            active_clamp_m3: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DirectPublicationPreDayWaterBalance {
    pub depths_m: DirectPublicationPreDayWaterDepths,
}

/// Run-scope active routing capture passed directly to publication.  It is
/// deliberately not held in `DirectDayFrame`: active rows need it even when
/// trace output is disabled, while the fixed day-frame layout must not grow.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DirectPublicationActiveRoutingEvidence {
    pub active: bool,
    pub soil_release_m3: f64,
    pub solver_injected_m3: f64,
    pub solver_inflow_m3: f64,
    pub solver_outflow_m3: f64,
    pub mesh_storage_delta_m3: f64,
    pub clamp_m3: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DirectPublicationPreDayWaterDepths {
    pub liquid: f64,
    pub frozen: f64,
    pub frost_net_liquid_delta: f64,
    pub frost_exchange_frozen_before: f64,
    pub frost_exchange_frozen_after: f64,
    pub watpdg: f64,
    pub watbtm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DirectPublishedTransfer {
    pub surface_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub lateral_hourly_m: [f64; DIRECT_TRANSFER_HOUR_COUNT],
    pub recipient_area_m2: f64,
}

/// The lane's OWN surface-runoff hourly weights for the seam shadow:
/// the DC01 M2 distribution over the lane's own post-partition WB14 runoff
/// plus saturation return, against its own runoff total. Routed melt and
/// runon already passed through WB14. Positive runoff without timing fails
/// closed.
fn direct_publication_own_surface_hourly_weights(
    day_frame: &DirectDayFrame,
) -> Result<[f64; DIRECT_TRANSFER_HOUR_COUNT], DirectRuntimeError> {
    let runoff = day_frame.runoff_shadow_projection.as_ref().ok_or(
        DirectRuntimeError::MissingDirectUpstream {
            upstream: "R4A runoff partition producer (publication weights)",
        },
    )?;
    let subsurface = day_frame
        .subsurface_compute_shadow_projection
        .as_ref()
        .ok_or(DirectRuntimeError::MissingDirectUpstream {
            upstream: "R4O subsurface compute producer (publication weights)",
        })?;
    crate::direct_runtime::runoff::dc01_surface_runoff_hourly_weights(
        runoff.q_runoff_m,
        &day_frame.wb14_hourly_excess_m,
        &subsurface.hourly_saturation_carry_m,
    )
}

struct DirectPublicationPrecomputedOperands {
    runoff: DirectPublicationRunoffOperands,
    subsurface_lateral_m: f64,
    interception_m: f64,
    storage: DirectPublicationStorageOperands,
    water_temperature: DirectPublicationWaterTemperatureOperands,
    erosion: DirectPublicationErosionOperands,
}

fn direct_publication_precomputed_operands(
    day_frame: &DirectDayFrame,
    day_input: &DirectPublicationDayInput,
    lane: &DirectLaneFrame,
) -> Result<DirectPublicationPrecomputedOperands, DirectRuntimeError> {
    let runoff = direct_publication_runoff_operands(day_frame, lane)?;
    let subsurface_lateral_m = day_frame.hydrology_projection.lateral_flow_m;
    let interception_m = day_frame.interception_m;
    validate_nonnegative_direct_m("publication.interception_m", interception_m)?;
    let storage = direct_publication_storage_operands(day_frame)?;
    let water_temperature = direct_publication_water_temperature_operands(day_frame)?;
    let erosion = direct_publication_erosion_operands(day_frame, day_input)?;
    Ok(DirectPublicationPrecomputedOperands {
        runoff,
        subsurface_lateral_m,
        interception_m,
        storage,
        water_temperature,
        erosion,
    })
}

impl DirectPublicationDayRow {
    pub(crate) fn from_day_frame_with_water_balance(
        day_frame: &DirectDayFrame,
        day_input: &DirectPublicationDayInput,
        lane: &DirectLaneFrame,
        pre_day: DirectPublicationPreDayWaterBalance,
        outgoing: Option<DirectPublishedTransfer>,
        active_routing: Option<DirectPublicationActiveRoutingEvidence>,
    ) -> Result<Self, DirectRuntimeError> {
        validate_direct_publication_lane(lane)?;
        let sim_day_index = i32::try_from(day_frame.day_index + 1).map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "publication.sim_day_index",
            }
        })?;
        let precomputed = direct_publication_precomputed_operands(day_frame, day_input, lane)?;
        let terminal_groundwater_output =
            direct_publication_terminal_groundwater_output(day_frame, lane);
        let groundwater_baseflow_mm = publication_volume_m3_to_mm(
            "publication.subsurface.groundwater_baseflow_mm",
            terminal_groundwater_output.baseflow_m3,
            lane.area_m2,
        )?;
        let groundwater_deep_seepage_mm = publication_volume_m3_to_mm(
            "publication.subsurface.groundwater_deep_seepage_mm",
            terminal_groundwater_output.deep_seepage_m3,
            lane.area_m2,
        )?;

        Ok(Self {
            run_id: day_frame.identity.run_id,
            hillslope_id: day_frame.identity.hillslope_id,
            dc01_surface_hourly_weights: direct_publication_own_surface_hourly_weights(day_frame)?,
            lane_id: lane.lane_id,
            ofe_id: lane.lane_id,
            lane_index: day_frame.lane_index,
            day_index: day_frame.day_index,
            sim_day_index,
            calendar: day_input.calendar,
            area_m2: lane.area_m2,
            climate: DirectPublicationClimateOperands {
                precipitation_mm: m_to_mm(day_frame.normalization.precipitation_m)?,
            },
            liquid_input: DirectPublicationLiquidInputOperands {
                rm_mm: m_to_mm(day_frame.liquid_input.liquid_input_m + precomputed.interception_m)?,
                irrigation_mm: 0.0,
            },
            runoff: precomputed.runoff,
            evaporation: DirectPublicationEvaporationOperands {
                ep_mm: m_to_mm(day_frame.hydrology_projection.plant_transpiration_m)?,
                es_mm: m_to_mm(day_frame.hydrology_projection.soil_evaporation_m)?,
                er_mm: m_to_mm(day_frame.hydrology_projection.residue_evaporation_m)?,
                total_evapotranspiration_mm: m_to_mm(
                    day_frame.hydrology_projection.evapotranspiration_m,
                )?,
            },
            subsurface: DirectPublicationSubsurfaceOperands {
                dp_mm: m_to_mm(day_frame.hydrology_projection.deep_percolation_m)?,
                latqcc_mm: m_to_mm(precomputed.subsurface_lateral_m)?,
                tile_mm: m_to_mm(day_frame.hydrology_projection.tile_drainage_m)?,
                sbrunv_m3: publication_mm_to_volume_m3(
                    "publication.subsurface.sbrunv_m3",
                    m_to_mm(precomputed.subsurface_lateral_m)?,
                    lane.area_m2,
                )?,
                groundwater_baseflow_mm,
                groundwater_baseflow_m3: terminal_groundwater_output.baseflow_m3,
                groundwater_deep_seepage_mm,
                groundwater_deep_seepage_m3: terminal_groundwater_output.deep_seepage_m3,
            },
            transfer: DirectPublicationTransferOperands {
                upstream_surface_mm: m_to_mm(day_frame.normalization.surface_transfer_m)?,
                upstream_lateral_mm: m_to_mm(day_frame.normalization.lateral_transfer_m)?,
            },
            storage: precomputed.storage,
            water_temperature: precomputed.water_temperature,
            profile: DirectPublicationProfileOperands {
                depth_mm: option_m_to_mm(day_frame.hydrology_projection.profile_depth_m)?,
                porosity_cap_mm: option_m_to_mm(
                    day_frame.hydrology_projection.profile_porosity_cap_m,
                )?,
                fc_store_mm: option_m_to_mm(
                    day_frame.hydrology_projection.profile_field_capacity_m,
                )?,
                wp_store_mm: option_m_to_mm(
                    day_frame.hydrology_projection.profile_wilting_point_m,
                )?,
            },
            interception: DirectPublicationInterceptionOperands {
                interception_mm: m_to_mm(precomputed.interception_m)?,
                interception_storage_mm: None,
            },
            erosion: precomputed.erosion,
            water_balance: direct_publication_water_balance_operands(
                day_frame,
                pre_day,
                outgoing,
                active_routing,
            )?,
        })
    }
}

fn direct_publication_water_balance_operands(
    day_frame: &DirectDayFrame,
    pre_day: DirectPublicationPreDayWaterBalance,
    outgoing: Option<DirectPublishedTransfer>,
    active_routing: Option<DirectPublicationActiveRoutingEvidence>,
) -> Result<DirectPublicationWaterBalanceOperands, DirectRuntimeError> {
    const MOFE_STORAGE_IDENTITY_TOLERANCE_M: f64 = 1.0e-14;
    let final_layers = day_frame
        .evapotranspiration_compute_shadow_projection
        .as_ref()
        .ok_or(DirectRuntimeError::MissingDirectUpstream {
            upstream: "post-root-uptake layer state for M-E4 provenance",
        })?;
    let storage_post_frozen_layers_m: f64 = final_layers
        .layer_state_after_root_uptake
        .iter()
        .map(|layer| layer.frozen_water_m + layer.residual_theta * layer.frozen_depth_m)
        .sum();
    if !storage_post_frozen_layers_m.is_finite()
        || (storage_post_frozen_layers_m - day_frame.hydrology_projection.frozen_soil_water_m).abs()
            > MOFE_STORAGE_IDENTITY_TOLERANCE_M
    {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "mofe_e4.final_frozen_layer_storage",
        });
    }
    let active_routing = active_routing.unwrap_or_default();
    Ok(DirectPublicationWaterBalanceOperands {
        storage_pre_liquid_m: pre_day.depths_m.liquid,
        storage_pre_frozen_m: pre_day.depths_m.frozen,
        storage_post_layers_m: day_frame
            .hydrology_projection
            .aggregate_storage_from_layers_m,
        storage_post_reconciled_m: day_frame.hydrology_projection.storage_reconciled_m,
        storage_post_frozen_m: day_frame.hydrology_projection.frozen_soil_water_m,
        storage_post_frozen_layers_m,
        frost_net_liquid_delta_m: pre_day.depths_m.frost_net_liquid_delta,
        frost_exchange_frozen_before_m: pre_day.depths_m.frost_exchange_frozen_before,
        frost_exchange_frozen_after_m: pre_day.depths_m.frost_exchange_frozen_after,
        watpdg_m: pre_day.depths_m.watpdg,
        watbtm_m: pre_day.depths_m.watbtm,
        evapotranspiration_storage_return_m: day_frame
            .storage_reconciliation
            .evapotranspiration_storage_return_m,
        incoming_surface_hourly_m: day_frame.transfer.surface_carry_m,
        incoming_lateral_hourly_m: day_frame.transfer.lateral_carry_m,
        outgoing_surface_hourly_m: outgoing
            .as_ref()
            .map_or([0.0; DIRECT_TRANSFER_HOUR_COUNT], |value| {
                value.surface_hourly_m
            }),
        outgoing_lateral_hourly_m: outgoing
            .as_ref()
            .map_or([0.0; DIRECT_TRANSFER_HOUR_COUNT], |value| {
                value.lateral_hourly_m
            }),
        recipient_area_m2: outgoing.map(|value| value.recipient_area_m2),
        incoming_upstream_area_ratio: day_frame.upstream_area_ratio,
        local_surface_export_m: day_frame.hydrology_projection.q_runoff_m,
        local_lateral_export_m: day_frame.hydrology_projection.lateral_flow_m,
        active_router_owned: active_routing.is_active(),
        active_soil_release_m3: active_routing.soil_release_m3,
        active_solver_injected_m3: active_routing.solver_injected_m3,
        active_solver_inflow_m3: active_routing.solver_inflow_m3,
        active_solver_outflow_m3: active_routing.solver_outflow_m3,
        active_mesh_storage_delta_m3: active_routing.mesh_storage_delta_m3,
        active_clamp_m3: active_routing.clamp_m3,
    })
}

impl DirectPublicationActiveRoutingEvidence {
    fn is_active(self) -> bool {
        self.active
    }
}

/// Canonical pre-publication active-day control-volume validation.  The
/// executor calls this before exposing any staged row to a consumer or
/// committing a lane frame; runner-side accumulation remains an independent
/// audit of the published rows.
pub(crate) fn validate_active_publication_day_rows(
    rows: &[DirectPublicationDayRow],
) -> Result<(), DirectRuntimeError> {
    const PER_OFE_TOL_MM: f64 = 1.0e-11;
    const HILLSLOPE_TOL_MM: f64 = 1.0e-9;
    if rows.is_empty() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "active_publication.rows",
        });
    }
    let total_area_m2 = rows.iter().map(|row| row.area_m2).sum::<f64>();
    if !total_area_m2.is_finite() || total_area_m2 <= 0.0 {
        return Err(DirectRuntimeError::InvalidPublicationArea {
            lane_id: 0,
            area_m2: total_area_m2,
        });
    }
    let mut combined_m3 = 0.0;
    for (index, row) in rows.iter().enumerate() {
        let evidence = &row.water_balance;
        if !evidence.active_router_owned {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "active router publication evidence",
            });
        }
        validate_active_publication_handoff(rows, index, PER_OFE_TOL_MM)?;
        let area = row.area_m2;
        let soil_delta_m = evidence.storage_post_layers_m + evidence.storage_post_frozen_layers_m
            - evidence.storage_pre_liquid_m
            - evidence.storage_pre_frozen_m;
        let frost_m = evidence.frost_net_liquid_delta_m + evidence.frost_exchange_frozen_after_m
            - evidence.frost_exchange_frozen_before_m
            + evidence.watpdg_m;
        let base_soil_balance_m = row.liquid_input.rm_mm / 1_000.0
            + frost_m
            + evidence.evapotranspiration_storage_return_m
            - row.interception.interception_mm / 1_000.0
            - row.evaporation.ep_mm / 1_000.0
            - row.evaporation.es_mm / 1_000.0
            - row.evaporation.er_mm / 1_000.0
            - row.subsurface.dp_mm / 1_000.0
            - row.subsurface.tile_mm / 1_000.0
            - evidence.watpdg_m
            - soil_delta_m;
        let lateral_in_m = evidence.incoming_lateral_hourly_m.iter().sum::<f64>()
            * evidence.incoming_upstream_area_ratio;
        // Internal lateral transfer leaves this lane through the dynamic
        // transfer buffers. The terminal lane has no receiver and therefore
        // retains its actual lateral export on the local hydrology surface.
        // Both terms are raw operands; neither is reconstructed from storage.
        let lateral_out_m = evidence.outgoing_lateral_hourly_m.iter().sum::<f64>()
            + if index + 1 == rows.len() {
                evidence.local_lateral_export_m
            } else {
                0.0
            };
        let soil_balance_m = base_soil_balance_m + lateral_in_m
            - lateral_out_m
            - evidence.active_soil_release_m3 / area;
        let router_balance_m3 = evidence.active_solver_injected_m3
            + evidence.active_solver_inflow_m3
            + evidence.active_clamp_m3
            - evidence.active_solver_outflow_m3
            - evidence.active_mesh_storage_delta_m3;
        let release_seam_m3 = evidence.active_solver_injected_m3 - evidence.active_soil_release_m3;
        for (field, residual_m3) in [
            ("active_publication.soil", soil_balance_m * area),
            ("active_publication.router", router_balance_m3),
            ("active_publication.soil_router_seam", release_seam_m3),
        ] {
            if !residual_m3.is_finite() || residual_m3.abs() * 1_000.0 / area > PER_OFE_TOL_MM {
                #[cfg(test)]
                eprintln!(
                    "raw_publication_failure field={field} lane={index} area_m2={area:.17e} residual_m3={residual_m3:.17e} injected_m3={:.17e} inflow_m3={:.17e} clamp_m3={:.17e} outflow_m3={:.17e} mesh_delta_m3={:.17e}",
                    evidence.active_solver_injected_m3,
                    evidence.active_solver_inflow_m3,
                    evidence.active_clamp_m3,
                    evidence.active_solver_outflow_m3,
                    evidence.active_mesh_storage_delta_m3
                );
                return Err(DirectRuntimeError::DirectClosureToleranceExceeded { field });
            }
        }
        combined_m3 += base_soil_balance_m * area + evidence.active_clamp_m3
            - evidence.active_mesh_storage_delta_m3
            - if index + 1 == rows.len() {
                evidence.active_solver_outflow_m3 + evidence.local_lateral_export_m * area
            } else {
                0.0
            };
    }
    if !combined_m3.is_finite() || combined_m3.abs() * 1_000.0 / total_area_m2 > HILLSLOPE_TOL_MM {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "active_publication.hillslope_total",
        });
    }
    Ok(())
}

fn validate_active_publication_handoff(
    rows: &[DirectPublicationDayRow],
    index: usize,
    tolerance_mm: f64,
) -> Result<(), DirectRuntimeError> {
    let row = &rows[index];
    let evidence = &row.water_balance;
    let area = row.area_m2;
    if index == 0 {
        for (field, residual_m3) in [
            (
                "active_publication.first_lane_router_inflow",
                evidence.active_solver_inflow_m3,
            ),
            (
                "active_publication.first_lane_lateral_in",
                evidence.incoming_lateral_hourly_m.iter().sum::<f64>()
                    * evidence.incoming_upstream_area_ratio
                    * area,
            ),
        ] {
            if !residual_m3.is_finite() || residual_m3.abs() * 1_000.0 / area > tolerance_mm {
                return Err(DirectRuntimeError::DirectClosureToleranceExceeded { field });
            }
        }
        return Ok(());
    }
    let upstream = &rows[index - 1].water_balance;
    let upstream_area = rows[index - 1].area_m2;
    let router_handoff_m3 = upstream.active_solver_outflow_m3 - evidence.active_solver_inflow_m3;
    if !router_handoff_m3.is_finite() || router_handoff_m3.abs() * 1_000.0 / area > tolerance_mm {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "active_publication.router_handoff",
        });
    }
    for hour in 0..DIRECT_TRANSFER_HOUR_COUNT {
        let residual_m = (upstream.outgoing_lateral_hourly_m[hour]
            - evidence.incoming_lateral_hourly_m[hour])
            * evidence.incoming_upstream_area_ratio;
        if !residual_m.is_finite() || residual_m.abs() * 1_000.0 > tolerance_mm {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "active_publication.lateral_handoff_hourly",
            });
        }
        let residual_m3 = upstream.outgoing_lateral_hourly_m[hour] * upstream_area
            - evidence.incoming_lateral_hourly_m[hour]
                * evidence.incoming_upstream_area_ratio
                * area;
        if !residual_m3.is_finite() || residual_m3.abs() * 1_000.0 / area > tolerance_mm {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "active_publication.lateral_handoff_volume",
            });
        }
    }
    let residual_m = (upstream.outgoing_lateral_hourly_m.iter().sum::<f64>()
        - evidence.incoming_lateral_hourly_m.iter().sum::<f64>())
        * evidence.incoming_upstream_area_ratio;
    if !residual_m.is_finite() || residual_m.abs() * 1_000.0 > tolerance_mm {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "active_publication.lateral_handoff_total",
        });
    }
    let residual_m3 = upstream.outgoing_lateral_hourly_m.iter().sum::<f64>() * upstream_area
        - evidence.incoming_lateral_hourly_m.iter().sum::<f64>()
            * evidence.incoming_upstream_area_ratio
            * area;
    if !residual_m3.is_finite() || residual_m3.abs() * 1_000.0 / area > tolerance_mm {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "active_publication.lateral_handoff_total_volume",
        });
    }
    Ok(())
}

fn direct_publication_terminal_groundwater_output(
    day_frame: &DirectDayFrame,
    lane: &DirectLaneFrame,
) -> DirectGroundwaterDayOutput {
    if lane.downstream_lane_id == 0 {
        day_frame.groundwater_output
    } else {
        DirectGroundwaterDayOutput::zero()
    }
}

fn validate_direct_publication_lane(lane: &DirectLaneFrame) -> Result<(), DirectRuntimeError> {
    if !lane.area_m2.is_finite() || lane.area_m2 <= 0.0 {
        return Err(DirectRuntimeError::InvalidPublicationArea {
            lane_id: lane.lane_id,
            area_m2: lane.area_m2,
        });
    }
    Ok(())
}

fn direct_publication_runoff_operands(
    day_frame: &DirectDayFrame,
    lane: &DirectLaneFrame,
) -> Result<DirectPublicationRunoffOperands, DirectRuntimeError> {
    let q_publication_mm =
        day_frame.hydrology_projection.q_runoff_m * 1_000.0 * lane.runoff_publication_efflen_m
            / lane.runoff_publication_cumulative_length_m;
    let q_publication_m = q_publication_mm / 1_000.0;
    validate_finite("publication.runoff.q_publication_m", q_publication_m)?;
    validate_nonnegative_direct_m("publication.runoff.q_publication_m", q_publication_m)?;
    // MOFEFID-B02 (INV-RUNOFFPART-032): the published QOFE column adopts the
    // post-wepp_260516 ecosystem convention QOFE == Q (cumulative-length
    // normalization). The per-OFE local-length basis is retained ONLY as the
    // internal runoff volume/peak basis so H.pass.runvol and peak stay
    // byte-invariant (the wepp_260516 fix's preserved property). On single-OFE
    // lanes cumulative_length == ofe_length so QOFE already equalled Q and this
    // is a no-op (single-OFE byte-identity).
    let runvol_basis_mm =
        day_frame.hydrology_projection.q_ofe_m * 1_000.0 * lane.runoff_publication_efflen_m
            / lane.runoff_publication_ofe_length_m;
    let runvol_basis_m = runvol_basis_mm / 1_000.0;
    validate_finite("publication.runoff.runvol_basis_m", runvol_basis_m)?;
    validate_nonnegative_direct_m("publication.runoff.runvol_basis_m", runvol_basis_m)?;
    let qofe_publication_mm = q_publication_mm;
    let (peak_runoff_m3_s, runoff_duration_s) =
        direct_publication_peak_runoff_operands(day_frame, runvol_basis_m, lane.area_m2)?;
    Ok(DirectPublicationRunoffOperands {
        q_mm: q_publication_mm,
        qofe_mm: qofe_publication_mm,
        runvol_m3: publication_mm_to_volume_m3(
            "publication.runoff.runvol_m3",
            runvol_basis_mm,
            lane.area_m2,
        )?,
        peak_runoff_m3_s,
        runoff_duration_s,
    })
}

const WB13_STORAGE_ALIAS_TOLERANCE_M: f64 = 1.0e-9;

fn direct_publication_storage_operands(
    day_frame: &DirectDayFrame,
) -> Result<DirectPublicationStorageOperands, DirectRuntimeError> {
    let total_soil_publication_m = nonnegative_publication_storage_m(
        "publication.storage.total_soil_publication_m",
        day_frame.hydrology_projection.total_soil_m,
    )?;
    let soil_water_total_publication_m = nonnegative_publication_storage_m(
        "publication.storage.soil_water_total_publication_m",
        day_frame.hydrology_projection.soil_water_total_m,
    )?;
    if (soil_water_total_publication_m - total_soil_publication_m).abs()
        > WB13_STORAGE_ALIAS_TOLERANCE_M
    {
        return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "publication.storage.soil_water_total_alias",
        });
    }
    let snow_depth_publication_m = nonnegative_publication_storage_m(
        "publication.storage.snow_depth_publication_m",
        day_frame.winter_column.snow.runtime_depth_m,
    )?;
    Ok(DirectPublicationStorageOperands {
        total_soil_mm: m_to_mm(total_soil_publication_m)?,
        soil_water_total_mm: m_to_mm(soil_water_total_publication_m)?,
        frozwt_mm: m_to_mm(day_frame.hydrology_projection.frozen_soil_water_m)?,
        frdp_mm: Some(m_to_mm(day_frame.hydrology_projection.frost_depth_m)?),
        snow_water_mm: m_to_mm(day_frame.hydrology_projection.snow_water_m)?,
        snow_depth_mm: m_to_mm(snow_depth_publication_m)?,
    })
}

fn direct_publication_water_temperature_operands(
    day_frame: &DirectDayFrame,
) -> Result<DirectPublicationWaterTemperatureOperands, DirectRuntimeError> {
    let meltwater_temperature_c = day_frame
        .snow_coupling_shadow_projection
        .as_ref()
        .and_then(|projection| {
            projection
                .mass_transition_ledgers
                .stage3_outcome()
                .meltwater_temperature_c
        })
        .map(openwepp_unit_boundary::TemperatureCelsius::as_celsius);
    if let Some(value) = meltwater_temperature_c {
        validate_finite(
            "publication.water_temperature.meltwater_temperature_c",
            value,
        )?;
        if value > WB11_ZERO_THRESHOLD {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.water_temperature.meltwater_temperature_c",
            });
        }
    }
    Ok(DirectPublicationWaterTemperatureOperands {
        meltwater_temperature_c,
    })
}

fn nonnegative_publication_storage_m(
    field: &'static str,
    value: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_finite(field, value)?;
    if value < -WB11_ZERO_THRESHOLD {
        return Err(DirectRuntimeError::DirectDomainViolation { field });
    }
    Ok(value.max(0.0))
}

fn direct_publication_erosion_operands(
    day_frame: &DirectDayFrame,
    day_input: &DirectPublicationDayInput,
) -> Result<DirectPublicationErosionOperands, DirectRuntimeError> {
    if let Some(erosion_projection) = day_frame.erosion_shadow_projection.as_ref() {
        if erosion_projection.publication_authority {
            return Ok(erosion_projection.publication);
        }
    }
    if day_input.erosion_producer_required {
        return Err(DirectRuntimeError::MissingDirectUpstream {
            upstream: "R7D5 direct Wave-1 sediment producer",
        });
    }
    Ok(DirectPublicationErosionOperands::zero_authority())
}

fn direct_publication_peak_runoff_operands(
    day_frame: &DirectDayFrame,
    q_runoff_m: f64,
    area_m2: f64,
) -> Result<(Option<f64>, Option<f64>), DirectRuntimeError> {
    validate_finite("publication.runoff.q_runoff_m", q_runoff_m)?;
    validate_nonnegative_direct_m("publication.runoff.q_runoff_m", q_runoff_m)?;
    validate_finite("publication.runoff.area_m2", area_m2)?;
    if area_m2 <= 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "publication.runoff.area_m2",
        });
    }
    if let Some(peak_runoff) = day_frame.peak_runoff_shadow_projection.as_ref() {
        validate_finite(
            "publication.runoff.shadow_q_runoff_m",
            peak_runoff.q_runoff_m,
        )?;
        validate_nonnegative_direct_m(
            "publication.runoff.shadow_q_runoff_m",
            peak_runoff.q_runoff_m,
        )?;
        if peak_runoff.q_runoff_m == 0.0 {
            if q_runoff_m > 0.0 {
                return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                    field: "publication.runoff.peak_runoff_basis_m",
                });
            }
            return Ok((Some(0.0), Some(0.0)));
        }
        if q_runoff_m == 0.0 {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication.runoff.peak_runoff_basis_m",
            });
        }
        validate_finite(
            "publication.runoff.peak_runoff_rate_m_s",
            peak_runoff.peak_runoff_rate_m_s,
        )?;
        if peak_runoff.peak_runoff_rate_m_s <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.runoff.peak_runoff_rate_m_s",
            });
        }
        validate_finite(
            "publication.runoff.runoff_duration_s",
            peak_runoff.runoff_duration_s,
        )?;
        if peak_runoff.runoff_duration_s <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.runoff.runoff_duration_s",
            });
        }
        let peak_runoff_rate_m_s =
            peak_runoff.peak_runoff_rate_m_s * q_runoff_m / peak_runoff.q_runoff_m;
        validate_finite(
            "publication.runoff.basis_adjusted_peak_runoff_rate_m_s",
            peak_runoff_rate_m_s,
        )?;
        let peak_runoff_m3_s = peak_runoff_rate_m_s * area_m2;
        validate_finite("publication.runoff.peak_runoff_m3_s", peak_runoff_m3_s)?;
        return Ok((Some(peak_runoff_m3_s), Some(peak_runoff.runoff_duration_s)));
    }
    if q_runoff_m == 0.0 {
        return Ok((Some(0.0), Some(0.0)));
    }
    Ok((None, None))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationClimateOperands {
    pub precipitation_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationLiquidInputOperands {
    pub rm_mm: f64,
    pub irrigation_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationRunoffOperands {
    pub q_mm: f64,
    pub qofe_mm: f64,
    pub runvol_m3: f64,
    pub peak_runoff_m3_s: Option<f64>,
    pub runoff_duration_s: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationEvaporationOperands {
    pub ep_mm: f64,
    pub es_mm: f64,
    pub er_mm: f64,
    pub total_evapotranspiration_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationSubsurfaceOperands {
    pub dp_mm: f64,
    pub latqcc_mm: f64,
    pub tile_mm: f64,
    pub sbrunv_m3: f64,
    pub groundwater_baseflow_mm: f64,
    pub groundwater_baseflow_m3: f64,
    pub groundwater_deep_seepage_mm: f64,
    pub groundwater_deep_seepage_m3: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationTransferOperands {
    pub upstream_surface_mm: f64,
    pub upstream_lateral_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationStorageOperands {
    pub total_soil_mm: f64,
    pub soil_water_total_mm: f64,
    pub frozwt_mm: f64,
    pub frdp_mm: Option<f64>,
    pub snow_water_mm: f64,
    pub snow_depth_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationWaterTemperatureOperands {
    pub meltwater_temperature_c: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationProfileOperands {
    pub depth_mm: Option<f64>,
    pub porosity_cap_mm: Option<f64>,
    pub fc_store_mm: Option<f64>,
    pub wp_store_mm: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationInterceptionOperands {
    pub interception_mm: f64,
    pub interception_storage_mm: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectPublicationErosionOperands {
    pub peak_runoff_rate_m_s: Option<f64>,
    pub runoff_duration_s: Option<f64>,
    pub total_detachment_kg: Option<f64>,
    pub total_deposition_kg: Option<f64>,
    pub hbp_total_detachment_kg: Option<f64>,
    pub hbp_total_deposition_kg: Option<f64>,
    pub hbp_sediment_concentration_kg_m3: Option<f64>,
    pub sediment_concentration_kg_m3: Option<[f64; 5]>,
    /// ADR-0036 D2: the day's unit-normalized hourly runoff distribution
    /// from the selected water-shape authority. `Some` on hydrograph-
    /// resolved Wave-1 lanes (the HBP writer forms `V_h = runvol · w_h`);
    /// `None` on lanes without the hourly surfaces.
    pub hourly_runoff_fraction: Option<[f64; 24]>,
    /// ADR-0036 D2: hour-integrated exported sediment mass (kg) on the
    /// same time base (`Σ = ` the day's exported mass; all-zero on
    /// non-routed days so the closure holds trivially).
    pub hourly_sediment_mass_kg: Option<[f64; 24]>,
    /// E.4: the specific-surface-area enrichment ratio (`enrich.for`
    /// `enrato`, exit-lane day diagnostic).
    pub enrichment_ratio: Option<f64>,
}

impl DirectPublicationErosionOperands {
    #[must_use]
    pub const fn absent_authority() -> Self {
        Self {
            peak_runoff_rate_m_s: None,
            runoff_duration_s: None,
            total_detachment_kg: None,
            total_deposition_kg: None,
            hbp_total_detachment_kg: None,
            hbp_total_deposition_kg: None,
            hbp_sediment_concentration_kg_m3: None,
            sediment_concentration_kg_m3: None,
            hourly_runoff_fraction: None,
            hourly_sediment_mass_kg: None,
            enrichment_ratio: None,
        }
    }

    #[must_use]
    pub const fn zero_authority() -> Self {
        Self {
            peak_runoff_rate_m_s: Some(0.0),
            runoff_duration_s: Some(0.0),
            total_detachment_kg: Some(0.0),
            total_deposition_kg: Some(0.0),
            hbp_total_detachment_kg: Some(0.0),
            hbp_total_deposition_kg: Some(0.0),
            hbp_sediment_concentration_kg_m3: Some(0.0),
            sediment_concentration_kg_m3: Some([0.0; 5]),
            hourly_runoff_fraction: None,
            hourly_sediment_mass_kg: None,
            enrichment_ratio: None,
        }
    }
}

#[cfg(test)]
mod cqr_publication_tests {
    use super::*;

    fn identity(lane_count: usize, day_count: usize) -> DirectRunIdentity {
        DirectRunIdentity::new(101, 501, lane_count, day_count)
            .expect("valid publication characterization identity")
    }

    fn calendar() -> DirectPublicationCalendarDay {
        DirectPublicationCalendarDay {
            year: 2026,
            julian_day: 1,
            month: 1,
            day_of_month: 1,
            water_year: 2026,
        }
    }

    #[test]
    fn cqr_publication_input_and_frame_accessors_cover_empty_and_complete_states() {
        let input = DirectPublicationDayInput::calendar_only(calendar());
        assert_eq!(input.precipitation_m.to_bits(), 0.0_f64.to_bits());
        assert!(input.initial_soil_water_m.is_none());
        assert!(input.frost_runtime_carry.is_none());
        assert_eq!(
            DirectPublicationFrame::empty().runoff_m.to_bits(),
            0.0_f64.to_bits()
        );

        let metadata = DirectPublicationRunMetadata {
            run_name: "cqr_publication".to_string(),
            runtime_selection: "direct".to_string(),
            output_policy: "test".to_string(),
        };
        let empty = DirectRunPublicationFrame::new(identity(1, 1), metadata.clone(), 1);
        assert!(matches!(
            empty.validate_complete(),
            Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count: 1,
                actual_row_count: 0
            })
        ));
        assert!(empty.rows().is_empty());
        assert!(empty.first_day().is_none());
        assert!(empty.last_day().is_none());

        assert_eq!(empty.metadata, metadata);
    }

    #[test]
    fn cqr_frost_projection_covers_absent_valid_and_invalid_domains() {
        let mut layers = vec![DirectSubsurfaceLayerState::neutral()];
        apply_direct_frost_carry_projection(&mut layers, None).expect("absent projection");
        let original_theta = layers[0].theta_m;
        let valid = DirectFrostLayerCarryProjection {
            layer_index: 1,
            fine_layer_count: 1,
            fine_layer_thickness_m: layers[0].depth_m,
        };
        apply_direct_frost_carry_projection(&mut layers, Some(&[valid]))
            .expect("unfrozen valid projection");
        assert_eq!(layers[0].theta_m.to_bits(), original_theta.to_bits());

        layers[0].frozen_depth_m = layers[0].depth_m / 2.0;
        layers[0].theta_m = 0.1;
        apply_direct_frost_carry_projection(&mut layers, Some(&[valid]))
            .expect("partially frozen valid projection");
        assert!(layers[0].theta_m >= 0.0);

        layers[0].frozen_depth_m = layers[0].depth_m;
        layers[0].theta_m = 0.1;
        apply_direct_frost_carry_projection(&mut layers, Some(&[valid]))
            .expect("fully frozen projection uses residual theta branch");
        assert!(layers[0].theta_m.abs() < f64::EPSILON);

        let mut two_layers = vec![DirectSubsurfaceLayerState::neutral(); 2];
        assert!(matches!(
            apply_direct_frost_carry_projection(&mut two_layers, Some(&[valid])),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "frost_layer_carry_projection.layer_count"
            })
        ));
        assert!(matches!(
            apply_direct_frost_carry_projection(
                &mut two_layers,
                Some(&[
                    valid,
                    DirectFrostLayerCarryProjection {
                        layer_index: 3,
                        ..valid
                    },
                ])
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "frost_layer_carry_projection.layer_index"
            })
        ));
        assert!(DirectFrostLayerCarryProjection {
            fine_layer_count: 0,
            ..valid
        }
        .validate_for_layer(1, &DirectSubsurfaceLayerState::neutral())
        .is_err());
    }

    #[test]
    fn cqr_publication_helpers_cover_guards_and_optional_authority_branches() {
        let run_identity = identity(1, 1);
        let mut frame = DirectRunFrame::skeleton(run_identity).expect("publication frame");
        frame.lanes[0].area_m2 = 100.0;
        let lane = &frame.lanes[0];
        validate_direct_publication_lane(lane).expect("valid publication lane");
        let mut invalid_lane = lane.clone();
        invalid_lane.area_m2 = 0.0;
        assert!(matches!(
            validate_direct_publication_lane(&invalid_lane),
            Err(DirectRuntimeError::InvalidPublicationArea { .. })
        ));

        assert_eq!(
            nonnegative_publication_storage_m("test", -WB11_ZERO_THRESHOLD / 2.0)
                .expect("roundoff storage")
                .to_bits(),
            0.0_f64.to_bits()
        );
        assert!(nonnegative_publication_storage_m("test", -1.0).is_err());
        assert!(nonnegative_publication_storage_m("test", f64::NAN).is_err());

        let mut day = DirectDayFrame::seed(run_identity, 0, 0).expect("publication day");
        let input = DirectPublicationDayInput::calendar_only(calendar());
        let zero_erosion =
            direct_publication_erosion_operands(&day, &input).expect("optional erosion authority");
        assert_eq!(
            zero_erosion,
            DirectPublicationErosionOperands::zero_authority()
        );
        let mut required = input.clone();
        required.erosion_producer_required = true;
        assert!(matches!(
            direct_publication_erosion_operands(&day, &required),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R7D5 direct Wave-1 sediment producer"
            })
        ));
        day.erosion_shadow_projection = Some(DirectErosionShadowProjection {
            lane_index: 0,
            day_index: 0,
            wave1_active: false,
            publication_authority: true,
            publication: DirectPublicationErosionOperands::absent_authority(),
        });
        assert_eq!(
            direct_publication_erosion_operands(&day, &required)
                .expect("authoritative erosion projection"),
            DirectPublicationErosionOperands::absent_authority()
        );

        direct_publication_storage_operands(&day).expect("zero storage operands");
        direct_publication_water_temperature_operands(&day).expect("absent melt temperature");
        assert!(matches!(
            direct_publication_own_surface_hourly_weights(&day),
            Err(DirectRuntimeError::MissingDirectUpstream { .. })
        ));

        day.groundwater_output = DirectGroundwaterDayOutput {
            enabled: true,
            recharge_m3: 1.0,
            storage_before_m3: 4.0,
            storage_after_m3: 4.0,
            storage_delta_m3: 0.0,
            baseflow_m3: 2.0,
            deep_seepage_m3: 3.0,
            baseflow_threshold_area_ha: None,
        };
        assert!(
            (direct_publication_terminal_groundwater_output(&day, lane).baseflow_m3 - 2.0).abs()
                < f64::EPSILON
        );
        let mut upstream_lane = lane.clone();
        upstream_lane.downstream_lane_id = 2;
        assert!(
            direct_publication_terminal_groundwater_output(&day, &upstream_lane)
                .baseflow_m3
                .abs()
                < f64::EPSILON
        );
    }

    #[test]
    fn publication_peak_scales_area_once_and_guards_its_boundary() {
        let run_identity = identity(1, 1);
        let mut day = DirectDayFrame::seed(run_identity, 0, 0).expect("publication day");
        assert_eq!(
            direct_publication_peak_runoff_operands(&day, 0.0, 1.0).expect("dry peak"),
            (Some(0.0), Some(0.0))
        );
        assert_eq!(
            direct_publication_peak_runoff_operands(&day, 0.01, 1.0).expect("missing wet peak"),
            (None, None)
        );
        day.peak_runoff_shadow_projection = Some(DirectPeakRunoffShadowProjection {
            lane_index: 0,
            day_index: 0,
            q_runoff_m: 0.02,
            peak_runoff_rate_m_s: 0.002 / 3_600.0,
            runoff_duration_s: 36_000.0,
            peak_hour_index: Some(4),
            method_branch: 5.0,
            tstar: 0.0,
            qpstar: 0.0,
            vstar: 0.0,
        });
        let (peak_100_m3_s, duration_100_s) =
            direct_publication_peak_runoff_operands(&day, 0.01, 100.0)
                .expect("basis-adjusted public peak");
        let (peak_200_m3_s, duration_200_s) =
            direct_publication_peak_runoff_operands(&day, 0.01, 200.0)
                .expect("area-scaled public peak");
        assert!(
            (peak_100_m3_s.expect("public peak") - (0.002 / 3_600.0) * 0.5 * 100.0).abs() < 1.0e-15
        );
        assert_eq!(
            peak_200_m3_s.expect("public peak").to_bits(),
            (2.0 * peak_100_m3_s.expect("public peak")).to_bits()
        );
        assert_eq!(duration_100_s, duration_200_s);
        for invalid_area_m2 in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(direct_publication_peak_runoff_operands(&day, 0.01, invalid_area_m2).is_err());
        }
        assert!(direct_publication_peak_runoff_operands(&day, f64::NAN, 1.0).is_err());
        day.peak_runoff_shadow_projection
            .as_mut()
            .expect("peak shadow")
            .q_runoff_m = 0.0;
        assert!(matches!(
            direct_publication_peak_runoff_operands(&day, 0.01, 1.0),
            Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication.runoff.peak_runoff_basis_m"
            })
        ));
        day.peak_runoff_shadow_projection
            .as_mut()
            .expect("peak shadow")
            .q_runoff_m = 0.02;
        assert!(matches!(
            direct_publication_peak_runoff_operands(&day, 0.0, 1.0),
            Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication.runoff.peak_runoff_basis_m"
            })
        ));
    }

    fn snow_ledgers_with_temperature(
        value_c: f64,
    ) -> Result<DirectSnowMassTransitionLedgers, DirectSnowMassTransitionLedgerError> {
        let stage3_outcome = DirectSnowStage3Outcome {
            enabled: true,
            meltwater_temperature_c: Some(
                openwepp_unit_boundary::TemperatureCelsius::try_new(value_c)
                    .expect("finite snow temperature"),
            ),
            sublimation_m: 0.0,
        };
        DirectSnowMassTransitionLedgers::try_from_parts(
            DirectSnowSolidToLiquidLedger {
                snowpack_swe_loss_m: 0.01,
                liquid_handoff_m: 0.01,
                ..DirectSnowSolidToLiquidLedger::default()
            },
            DirectSnowLiquidDispositionLedger {
                incoming_liquid_m: 0.01,
                routed_liquid_m: 0.01,
                ..DirectSnowLiquidDispositionLedger::default()
            },
            stage3_outcome,
        )
    }

    fn snow_projection_with_temperature(value_c: f64) -> DirectSnowCouplingShadowProjection {
        DirectSnowCouplingShadowProjection {
            lane_index: 0,
            day_index: 0,
            snow_coupling_m: 0.0,
            active_snow_coupling: true,
            mass_transition_ledgers: snow_ledgers_with_temperature(value_c)
                .expect("nonpositive linked snow mass-transition fixture should validate"),
            sublimation_m: 0.0,
            post_winter_rain_m: 0.0,
            runtime_swe_after_m: 0.0,
            runtime_depth_after_m: 0.0,
            runtime_density_after_kg_m3: 0.0,
            runtime_settle_day_count_after: 0.0,
            coe_boundary_depth_after_m: 0.0,
            coe_boundary_density_after_kg_m3: 0.0,
            coe_boundary_settle_day_count_after: 0.0,
            snow_albedo_state_after: None,
        }
    }

    #[test]
    fn cqr_water_temperature_accepts_nonpositive_and_ledger_rejects_positive_meltwater() {
        let run_identity = identity(1, 1);
        let mut day = DirectDayFrame::seed(run_identity, 0, 0).expect("temperature day");
        day.snow_coupling_shadow_projection =
            Some(Box::new(snow_projection_with_temperature(-0.25)));
        let operands = direct_publication_water_temperature_operands(&day)
            .expect("nonpositive meltwater temperature");
        assert_eq!(operands.meltwater_temperature_c, Some(-0.25));

        assert_eq!(
            snow_ledgers_with_temperature(0.25)
                .expect_err("positive meltwater must fail at the durable ledger boundary"),
            DirectSnowMassTransitionLedgerError::Stage3Outcome
        );
    }

    #[test]
    fn cqr_storage_operands_fail_closed_in_operand_order() {
        let run_identity = identity(1, 1);
        let mut day = DirectDayFrame::seed(run_identity, 0, 0).expect("storage day");

        day.hydrology_projection.total_soil_m = -1.0;
        day.hydrology_projection.soil_water_total_m = -2.0;
        day.winter_column.snow.runtime_depth_m = -3.0;
        assert!(matches!(
            direct_publication_storage_operands(&day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.storage.total_soil_publication_m"
            })
        ));

        day.hydrology_projection.total_soil_m = 0.1;
        assert!(matches!(
            direct_publication_storage_operands(&day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.storage.soil_water_total_publication_m"
            })
        ));

        day.hydrology_projection.soil_water_total_m = 0.1;
        assert!(matches!(
            direct_publication_storage_operands(&day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication.storage.snow_depth_publication_m"
            })
        ));

        day.winter_column.snow.runtime_depth_m = 0.0;
        day.hydrology_projection.frozen_soil_water_m = -0.1;
        assert!(matches!(
            direct_publication_storage_operands(&day),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "publication.depth_m"
            })
        ));

        day.hydrology_projection.frozen_soil_water_m = 0.0;
        direct_publication_storage_operands(&day).expect("valid storage operands after guards");
    }

    fn seed_single_hour_runoff_and_peak(day: &mut DirectDayFrame, runoff_m: f64) {
        day.runoff_shadow_projection
            .as_mut()
            .expect("runoff producer")
            .q_runoff_m = runoff_m;
        day.wb14_hourly_excess_m[0] = runoff_m;
        let peak = day
            .peak_runoff_shadow_projection
            .as_mut()
            .expect("peak producer");
        peak.q_runoff_m = runoff_m;
        peak.peak_runoff_rate_m_s = runoff_m / 3_600.0;
        peak.runoff_duration_s = 3_600.0;
        peak.peak_hour_index = Some(0);
    }

    fn cqr_row_reconstruction_produced_day(mut day: DirectDayFrame) -> DirectDayFrame {
        day.normalization.precipitation_m = 0.011;
        day.normalization.surface_transfer_m = 0.009;
        day.normalization.lateral_transfer_m = 0.010;
        day.liquid_input.liquid_input_m = 0.013;
        day.interception_m = 0.002;
        day.hydrology_projection.q_runoff_m = 0.004;
        day.hydrology_projection.q_ofe_m = 0.006;
        day.hydrology_projection.plant_transpiration_m = 0.003;
        day.hydrology_projection.soil_evaporation_m = 0.005;
        day.hydrology_projection.residue_evaporation_m = 0.007;
        day.hydrology_projection.evapotranspiration_m = 0.015;
        day.hydrology_projection.deep_percolation_m = 0.008;
        day.hydrology_projection.lateral_flow_m = 0.007;
        day.hydrology_projection.tile_drainage_m = 0.006;
        day.hydrology_projection.total_soil_m = 0.021;
        day.hydrology_projection.soil_water_total_m = 0.019;
        day.hydrology_projection.frost_depth_m = 0.012;
        let final_layers = day
            .evapotranspiration_compute_shadow_projection
            .as_mut()
            .expect("producer stream supplies post-root layer state");
        let final_layer = final_layers
            .layer_state_after_root_uptake
            .first_mut()
            .expect("row reconstruction fixture supplies a post-root layer");
        final_layer.frozen_water_m = 0.001;
        day.hydrology_projection.frozen_soil_water_m = final_layers
            .layer_state_after_root_uptake
            .iter()
            .map(|layer| layer.frozen_water_m + layer.residual_theta * layer.frozen_depth_m)
            .sum();
        day.hydrology_projection.snow_water_m = 0.014;
        day.winter_column.snow.runtime_depth_m = 0.016;
        day.groundwater_output = DirectGroundwaterDayOutput {
            enabled: true,
            recharge_m3: 1.0,
            storage_before_m3: 10.0,
            storage_after_m3: 8.0,
            storage_delta_m3: -2.0,
            baseflow_m3: 3.0,
            deep_seepage_m3: 5.0,
            baseflow_threshold_area_ha: Some(0.01),
        };
        seed_single_hour_runoff_and_peak(&mut day, 0.004);
        day
    }

    #[test]
    fn cqr_day_row_reconstructs_distinct_operands_and_rejects_storage_alias_mismatch() {
        let run_identity = identity(1, 1);
        let mut frame = DirectRunFrame::skeleton(run_identity).expect("row reconstruction frame");
        frame.lanes[0].area_m2 = 200.0;
        frame.lanes[0].runoff_publication_efflen_m = 2.0;
        frame.lanes[0].runoff_publication_cumulative_length_m = 4.0;
        frame.lanes[0].runoff_publication_ofe_length_m = 1.0;
        let pre_day_liquid_m = frame.lanes[0].water.soil_water_m;
        let pre_day_frozen_m = frame.lanes[0]
            .winter_column
            .frost
            .frwatc_frozen_water_after_m;
        assert_eq!(pre_day_frozen_m.to_bits(), 0.0_f64.to_bits());
        let lane = frame.lanes[0].clone();
        let mut input = DirectPublicationDayInput::calendar_only(calendar());
        let mut evapotranspiration = DirectEvapotranspirationComputeInputs::zero();
        evapotranspiration.residue_mass_kg_m2 = 0.0;
        evapotranspiration.residue_mass_snapshot_day = Some(0);
        input.evapotranspiration_compute_inputs = Some(evapotranspiration);
        input.water_balance_pre_frozen_m = Some(pre_day_frozen_m);
        let mut reconstructed = None;
        DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
            .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
                &mut frame,
                DirectPublicationRunMetadata {
                    run_name: "cqr_row_reconstruction".to_string(),
                    runtime_selection: "direct".to_string(),
                    output_policy: "test".to_string(),
                },
                |_, _, _| Ok(input.clone()),
                |_, produced_day| {
                    let mut day = cqr_row_reconstruction_produced_day(produced_day.clone());
                    let pre_day = DirectPublicationPreDayWaterBalance {
                        depths_m: DirectPublicationPreDayWaterDepths {
                            liquid: pre_day_liquid_m,
                            frozen: pre_day_frozen_m,
                            frost_net_liquid_delta: 0.0,
                            frost_exchange_frozen_before: 0.0,
                            frost_exchange_frozen_after: 0.0,
                            watpdg: 0.0,
                            watbtm: 0.0,
                        },
                    };
                    let error = DirectPublicationDayRow::from_day_frame_with_water_balance(
                        &day, &input, &lane, pre_day, None, None,
                    )
                    .expect_err("distinct WB13 storage aliases must be rejected");
                    assert!(matches!(
                        error,
                        DirectRuntimeError::DirectClosureToleranceExceeded {
                            field: "publication.storage.soil_water_total_alias"
                        }
                    ));
                    day.hydrology_projection.soil_water_total_m =
                        day.hydrology_projection.total_soil_m;
                    reconstructed = Some(
                        DirectPublicationDayRow::from_day_frame_with_water_balance(
                            &day, &input, &lane, pre_day, None, None,
                        )
                        .expect("canonical equal storage aliases should be accepted"),
                    );
                    Ok(())
                },
            )
            .expect("producer stream for row reconstruction");
        let row = reconstructed.expect("reconstructed row");
        assert!((row.climate.precipitation_mm - 11.0).abs() < f64::EPSILON);
        assert!((row.liquid_input.rm_mm - 15.0).abs() < f64::EPSILON);
        assert!((row.runoff.q_mm - 2.0).abs() < f64::EPSILON);
        assert!((row.runoff.qofe_mm - 2.0).abs() < f64::EPSILON);
        assert!((row.runoff.runvol_m3 - 2.4).abs() < 1.0e-12);
        assert!((row.subsurface.latqcc_mm - 7.0).abs() < f64::EPSILON);
        assert!((row.subsurface.sbrunv_m3 - 1.4).abs() < 1.0e-12);
        assert!((row.subsurface.groundwater_baseflow_mm - 15.0).abs() < f64::EPSILON);
        assert!((row.subsurface.groundwater_deep_seepage_mm - 25.0).abs() < f64::EPSILON);
        assert!((row.storage.total_soil_mm - 21.0).abs() < f64::EPSILON);
        assert!((row.storage.soil_water_total_mm - 21.0).abs() < f64::EPSILON);
        assert!((row.storage.snow_depth_mm - 16.0).abs() < f64::EPSILON);
        let rejected_q_volume_m3 = row.runoff.q_mm * 0.001 * row.area_m2;
        assert!((row.runoff.runvol_m3 - rejected_q_volume_m3).abs() > 1.0);
        assert!((row.subsurface.groundwater_baseflow_m3 - row.subsurface.sbrunv_m3).abs() > 1.0);
        assert_eq!(
            row.storage.total_soil_mm.to_bits(),
            row.storage.soil_water_total_mm.to_bits()
        );

        assert_first_lane_lateral_ingress_rejected(row);
    }

    fn assert_first_lane_lateral_ingress_rejected(row: DirectPublicationDayRow) {
        let mut first_lane = row;
        first_lane.area_m2 = 100.0;
        first_lane.liquid_input.rm_mm = 0.0;
        first_lane.interception.interception_mm = 0.0;
        first_lane.evaporation.ep_mm = 0.0;
        first_lane.evaporation.es_mm = 0.0;
        first_lane.evaporation.er_mm = 0.0;
        first_lane.subsurface.dp_mm = 0.0;
        first_lane.subsurface.tile_mm = 0.0;
        first_lane.water_balance = DirectPublicationWaterBalanceOperands {
            active_router_owned: true,
            ..DirectPublicationWaterBalanceOperands::default()
        };
        validate_active_publication_day_rows(std::slice::from_ref(&first_lane))
            .expect("zero first-lane router operands close");
        first_lane.water_balance.incoming_lateral_hourly_m[0] = 1.0e-4;
        first_lane.water_balance.incoming_upstream_area_ratio = 1.0;
        assert!(matches!(
            validate_active_publication_day_rows(std::slice::from_ref(&first_lane)),
            Err(DirectRuntimeError::DirectClosureToleranceExceeded { .. })
        ));
    }
}
