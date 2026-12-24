#![allow(clippy::missing_errors_doc)]

pub mod runtime_inputs;
pub mod supplied_native_contract;

mod constants;
mod direct_runtime;
mod hydrology;
mod native_ground;
mod native_parameters;
pub mod ofe_routing;
pub mod snow_cover;
mod winter_column;

/// Opt-in test receipts proving whether the physical solver entrypoints ran.
///
/// This module is unavailable to ordinary and release builds.  Recovery tests
/// use it to distinguish reconstructed final publication from merely skipped
/// runner packet routing.
#[cfg(feature = "test-instrumentation")]
pub mod test_instrumentation {
    use std::cell::Cell;

    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct ActualSolverEntryCounts {
        pub native_ground: usize,
        pub generic_cold_clock: usize,
        pub hourly_soil_transport: usize,
    }

    thread_local! {
        static NATIVE_GROUND: Cell<usize> = const { Cell::new(0) };
        static GENERIC_COLD_CLOCK: Cell<usize> = const { Cell::new(0) };
        static HOURLY_SOIL_TRANSPORT: Cell<usize> = const { Cell::new(0) };
    }

    pub fn reset_actual_solver_entry_counts() {
        NATIVE_GROUND.with(|count| count.set(0));
        GENERIC_COLD_CLOCK.with(|count| count.set(0));
        HOURLY_SOIL_TRANSPORT.with(|count| count.set(0));
    }

    pub fn actual_solver_entry_counts() -> ActualSolverEntryCounts {
        ActualSolverEntryCounts {
            native_ground: NATIVE_GROUND.with(Cell::get),
            generic_cold_clock: GENERIC_COLD_CLOCK.with(Cell::get),
            hourly_soil_transport: HOURLY_SOIL_TRANSPORT.with(Cell::get),
        }
    }

    pub(crate) fn record_native_ground() {
        NATIVE_GROUND.with(|count| count.set(count.get().saturating_add(1)));
    }

    pub(crate) fn record_generic_cold_clock() {
        GENERIC_COLD_CLOCK.with(|count| count.set(count.get().saturating_add(1)));
    }

    pub(crate) fn record_hourly_soil_transport() {
        HOURLY_SOIL_TRANSPORT.with(|count| count.set(count.get().saturating_add(1)));
    }
}

#[cfg(test)]
mod tests;

use openwepp_kernel_contract::{HillslopeProductionFluxSymbol, HillslopeProductionStateSymbol};

pub use native_ground::{
    ColdRadiationGeometry, ColdRawBasis, ColdRawOpticsError, ColdThermalForcing, ColdThermalOptics,
    ColdThermalPrepared, GenericColdClock, NativeGroundBoundary, NativeGroundCapacityContact,
    NativeGroundCapacityState, NativeGroundCollapseReport, NativeGroundCommonNodeContactProjection,
    NativeGroundCommonNodeIntegralsReport, NativeGroundCommonNodeReport,
    NativeGroundCommonNodeStateReport, NativeGroundConsumer, NativeGroundDryResidueEvent,
    NativeGroundDryResidueEventReport, NativeGroundDrySnow, NativeGroundError,
    NativeGroundEventKey, NativeGroundForcing, NativeGroundGenericColdClock,
    NativeGroundGenericColdClockIdentity, NativeGroundGenericColdEndpoint,
    NativeGroundGenericColdEndpointSeal, NativeGroundHourlyRainReceipt, NativeGroundIdentity,
    NativeGroundInterval, NativeGroundLedger, NativeGroundLiquidCaloricModel,
    NativeGroundLiquidTransfer, NativeGroundLitter, NativeGroundMassOnlyMaterialReceiver,
    NativeGroundMassTemperatureSeed, NativeGroundMaterialClosure, NativeGroundMaterialEvent,
    NativeGroundMaterialEventReport, NativeGroundMaterialLayerReport,
    NativeGroundMaterialTransferReceipt, NativeGroundMayClock, NativeGroundNightReport,
    NativeGroundNumericalProfile, NativeGroundParameters, NativeGroundRadiationCustody,
    NativeGroundRadiationInput, NativeGroundReceipt, NativeGroundRemapReport,
    NativeGroundResolvedReport, NativeGroundResolvedRequest, NativeGroundRunReport,
    NativeGroundRunRequest, NativeGroundSeed, NativeGroundSnowContactReport,
    NativeGroundSnowContactRequest, NativeGroundSnowDepositionRequest,
    NativeGroundSnowExhaustionReport, NativeGroundSnowExhaustionRequest,
    NativeGroundSnowMeltReceipt, NativeGroundSnowMeltReport, NativeGroundSnowMeltRequest,
    NativeGroundSoilLayer, NativeGroundSoilPhase, NativeGroundState, NativeGroundStepTrace,
    SnowTerminalReceipt, advance_native_ground, advance_native_ground_with_profile,
    calculate_dry_residue_event, native_liquid_temperature_from_supplied_enthalpy,
    prepare_cold_radiation_geometry, prepare_cold_thermal_optics,
    project_native_ground_mass_temperature_seed, project_native_ground_seed,
    project_native_ground_soil_phases, validate_boundary_forcing_domain,
    validate_generic_cold_snapshot, validate_generic_endpoint_snapshot,
    validate_native_ground_common_node_state_report,
};

pub use native_parameters::{
    CuratedRmeLayer, DeclaredHydraulicLayer, DeclaredHydraulicProfile, HydraulicContentBasis,
    HydraulicDeclaration, HydraulicVolumeConvention, ModeledHydraulicLayer, NativeParameterError,
    NativeParameterProvenance, NativeParameterProviderResult, RmeModeledNativeColumn,
    produce_rme_douglas_fir_nrp1, produce_rme_modeled_native_initial_column,
    produce_rme_modeled_native_initial_column_for_analysis,
};

pub use direct_runtime::{
    CroplandResidueCustodyState, CroplandResidueCustodyUpdate, CroplandResidueEnvironments,
    CroplandResidueWaterFactorGrid, DIRECT_PHASE_COUNT, DIRECT_R3A_INPUT_ACCOUNTING_SPAN,
    DIRECT_R3A_PHASE_SPAN_COUNT, DIRECT_R3B_PHASE_SPAN_COUNT, DIRECT_R3B_WATER_LEDGER_SPAN,
    DIRECT_R3C_LANE_TRANSFER_SPAN, DIRECT_R3C_PHASE_SPAN_COUNT, DIRECT_R4A_PHASE_SPAN_COUNT,
    DIRECT_R4A_RUNOFF_PARTITION_SPAN, DIRECT_R4B_PHASE_SPAN_COUNT,
    DIRECT_R4B_STORAGE_RECONCILIATION_SPAN, DIRECT_R4C_PHASE_SPAN_COUNT,
    DIRECT_R4C_STORAGE_INPUT_SPAN, DIRECT_R4D_DEEP_SEEPAGE_SPAN, DIRECT_R4D_PHASE_SPAN_COUNT,
    DIRECT_R4E_PHASE_SPAN_COUNT, DIRECT_R4E_SUBSURFACE_LOSS_SPAN,
    DIRECT_R4F_EVAPOTRANSPIRATION_SPAN, DIRECT_R4F_PHASE_SPAN_COUNT, DIRECT_R4G_PHASE_SPAN_COUNT,
    DIRECT_R4G_SNOW_COUPLING_SPAN, DIRECT_R4I_LIQUID_INPUT_SPAN, DIRECT_R4I_PHASE_SPAN_COUNT,
    DIRECT_R4J_PHASE_SPAN_COUNT, DIRECT_R4J_RUNON_CARRY_SPAN,
    DIRECT_R4K_INFILTRATION_DEPRESSION_SPAN, DIRECT_R4K_PHASE_SPAN_COUNT,
    DIRECT_R4L_PHASE_SPAN_COUNT, DIRECT_R4L_SATURATION_ADDBACK_SPAN, DIRECT_R4M_PERCOLATION_SPAN,
    DIRECT_R4M_PHASE_SPAN_COUNT, DIRECT_R4N_PHASE_SPAN_COUNT, DIRECT_R4N_ROOT_PHASE_SPAN_COUNT,
    DIRECT_R4N_ROOT_UPTAKE_SPAN, DIRECT_R4N_SURFACE_ET_SPAN, DIRECT_R4N_SURFACE_PHASE_SPAN_COUNT,
    DIRECT_R4O_PHASE_SPAN_COUNT, DIRECT_R4O_SUBSURFACE_SPAN,
    DIRECT_R4PQZ_HYDROLOGY_PROJECTION_SPAN, DIRECT_R4PQZ_PHASE_SPAN_COUNT,
    DIRECT_R5B_NORMALIZATION_PHASE_SPAN_COUNT, DIRECT_R5B_NORMALIZATION_SPAN,
    DIRECT_R5B_STORAGE_BOUNDS_PHASE_SPAN_COUNT, DIRECT_R5B_STORAGE_BOUNDS_SPAN,
    DIRECT_R5C_DECOMPOSITION_PHASE_SPAN_COUNT, DIRECT_R5C_DECOMPOSITION_SPAN,
    DIRECT_R5C_RESIDUE_PARTITION_PHASE_SPAN_COUNT, DIRECT_R5C_RESIDUE_PARTITION_SPAN,
    DIRECT_R5D_ANNUAL_GROWTH_PHASE_SPAN_COUNT, DIRECT_R5D_ANNUAL_GROWTH_SPAN,
    DIRECT_R5D_PERENNIAL_GROWTH_PHASE_SPAN_COUNT, DIRECT_R5D_PERENNIAL_GROWTH_SPAN,
    DIRECT_R7D6_EROSION_PHASE_SPAN_COUNT, DIRECT_R7D6_EROSION_SPAN,
    DIRECT_R7D6_PEAK_RUNOFF_PHASE_SPAN_COUNT, DIRECT_R7D6_PEAK_RUNOFF_SPAN,
    DIRECT_TRANSFER_HOUR_COUNT, DIRECT_WAVE1_GRID_POINTS, DeferredEtDemand, DirectBaselineFin,
    DirectCanopyInterceptionInputs, DirectCanopyInterceptionState, DirectDayConstructorInputs,
    DirectDayForcing, DirectDayFrame, DirectDecompositionAction, DirectDecompositionActiveContext,
    DirectDecompositionDownstreamOperands, DirectDecompositionInputs,
    DirectDecompositionShadowProjection, DirectDecompositionSpanReport, DirectDecompositionState,
    DirectDeepSeepageDownstreamOperands, DirectDeepSeepageInputs,
    DirectDeepSeepageShadowProjection, DirectDeepSeepageSpanReport, DirectDeepSeepageState,
    DirectDownstreamOperands, DirectErod13Inputs, DirectErod13State,
    DirectErosionDownstreamOperands, DirectErosionHydrographShapeAuthority, DirectErosionInputs,
    DirectErosionShadowProjection, DirectErosionSpanReport, DirectErosionState,
    DirectEvapotranspirationComputeDownstreamOperands, DirectEvapotranspirationComputeInputs,
    DirectEvapotranspirationComputeShadowProjection, DirectEvapotranspirationComputeSpanReport,
    DirectEvapotranspirationComputeState, DirectEvapotranspirationDownstreamOperands,
    DirectEvapotranspirationInputs, DirectEvapotranspirationPmetComputeInputs,
    DirectEvapotranspirationPmetInputs, DirectEvapotranspirationShadowProjection,
    DirectEvapotranspirationSpanReport, DirectEvapotranspirationStageState,
    DirectEvapotranspirationState, DirectEvapotranspirationSurfaceDownstreamOperands,
    DirectEvapotranspirationSurfaceShadowProjection, DirectEvapotranspirationSurfaceSpanReport,
    DirectEvapotranspirationSurfaceState, DirectEvapotranspirationTraceEvent,
    DirectExecutionReport, DirectExecutorMode, DirectFiveMinuteGenerationEvent,
    DirectFiveMinuteGenerationInterval, DirectFrameExecutor, DirectFrostFineLayerCarry,
    DirectFrostLayerCarryProjection, DirectFrostLayerShadowCarry, DirectFrostRuntimeCarry,
    DirectGenericColdDayInput, DirectGenericColdPublicationCustody, DirectGroundwaterAuthority,
    DirectGroundwaterDayOutput, DirectGroundwaterRunState, DirectGrowthAction,
    DirectGrowthActiveContext, DirectGrowthBiologicalResult, DirectGrowthDownstreamOperands,
    DirectGrowthInputs, DirectGrowthShadowProjection, DirectGrowthSpanReport, DirectGrowthState,
    DirectGrowthStateSurface, DirectHydrologyProjectionDownstreamOperands,
    DirectHydrologyProjectionInputs, DirectHydrologyProjectionShadowProjection,
    DirectHydrologyProjectionSpanReport, DirectHydrologyProjectionState,
    DirectInfiltrationDepressionDownstreamOperands, DirectInfiltrationDepressionInputs,
    DirectInfiltrationDepressionShadowProjection, DirectInfiltrationDepressionSpanReport,
    DirectInfiltrationDepressionState, DirectInputAccountingState,
    DirectInterleavedHydrologyLedger, DirectLaneConstructorInputs, DirectLaneFrame,
    DirectLaneTransferLedger, DirectLanedActiveConfig, DirectLanedActiveDayRouting,
    DirectLanedActiveLaneConfig, DirectLanedActiveMeshPolicy, DirectLanedActiveMeshPolicySummary,
    DirectLanedActiveRunSummary, DirectLanedActiveStageLimiterTrace,
    DirectLanedActiveStepTraceRecord, DirectLanedActiveTraceDetail,
    DirectLanedActiveTraceDetailFilter, DirectLanedActiveTraceRecord, DirectLanedActiveTvdTrace,
    DirectLedgerDownstreamOperands, DirectLedgerShadowProjection, DirectLedgerSpanReport,
    DirectLiquidInputDownstreamOperands, DirectLiquidInputInputs,
    DirectLiquidInputShadowProjection, DirectLiquidInputSpanReport, DirectLiquidInputState,
    DirectMayArrival, DirectMayDaylight, DirectMayHour, DirectMayNight, DirectMayNoon,
    DirectMaySix, DirectMaySunrise, DirectMayTransport, DirectNativeDailyAudit,
    DirectNativeDailyAuditExecution, DirectNativeDailyInventory, DirectNativeGrossEdgeSnapshot,
    DirectNativeGroundBinding, DirectNativeGroundDayIdentity, DirectNativeGroundDemandWitness,
    DirectNativeGroundHourlyDayInput, DirectNativeGroundInitialColumn,
    DirectNativeGroundInterOfeLiquidComponent, DirectNativeGroundInterOfeLiquidReceipt,
    DirectNativeGroundRootDemandWitness, DirectNativeGroundWb14Witness,
    DirectNativeHourlyReceiptSnapshot, DirectNativeHydraulicInternalSource,
    DirectNativeInitialBiologyReceipt, DirectNativeMaterialDay, DirectNativeMaterialEvent,
    DirectNativeMaterialFlatReceiver, DirectNativeMaterialGenesis,
    DirectNativeMaterialGenesisProjection, DirectNativeMaterialMassReceiver,
    DirectNativeMaterialReceivers, DirectNativeMidnightCheckpoint,
    DirectNativeTransportEdgeSnapshot, DirectNativeWb14PartitionSnapshot, DirectNoIrsCapProof,
    DirectNoIrsDiscoveryMode, DirectNoIrsInterceptionBiomassMode, DirectNoIrsRunAudit,
    DirectNoIrsRunScope, DirectNormalizationDownstreamOperands, DirectNormalizationInputs,
    DirectNormalizationShadowProjection, DirectNormalizationSpanReport, DirectNormalizationState,
    DirectPeakRunoffDownstreamOperands, DirectPeakRunoffShadowProjection,
    DirectPeakRunoffSpanReport, DirectPeakRunoffState, DirectPercolationDownstreamOperands,
    DirectPercolationInputs, DirectPercolationShadowProjection, DirectPercolationSpanReport,
    DirectPercolationState, DirectPercolationTraceEvent, DirectPhaseKind,
    DirectPhaseLifecycleStatus, DirectPhasePlan, DirectPhaseSpanReport, DirectPhaseStatusCount,
    DirectPhaseView, DirectPmetAtmosphericResult, DirectPublicationCalendarDay,
    DirectPublicationClimateOperands, DirectPublicationDayInput, DirectPublicationDayRow,
    DirectPublicationErosionOperands, DirectPublicationEvaporationOperands,
    DirectPublicationExecution, DirectPublicationFrame, DirectPublicationInterceptionOperands,
    DirectPublicationLiquidInputOperands, DirectPublicationProfileOperands,
    DirectPublicationRunMetadata, DirectPublicationRunoffOperands,
    DirectPublicationStorageOperands, DirectPublicationSubsurfaceOperands,
    DirectPublicationTransferOperands, DirectPublicationWaterBalanceOperands,
    DirectPublicationWaterTemperatureOperands, DirectResidueCustodyRegime,
    DirectResiduePartitionDownstreamOperands, DirectResiduePartitionInputs,
    DirectResiduePartitionShadowProjection, DirectResiduePartitionSpanReport,
    DirectResiduePartitionState, DirectRunConstructorInputs, DirectRunFrame, DirectRunIdentity,
    DirectRunPublicationFrame, DirectRunTransferDownstreamOperands,
    DirectRunTransferShadowProjection, DirectRunTransferSpanReport, DirectRunoffDownstreamOperands,
    DirectRunoffPartitionInputs, DirectRunoffPartitionSpanReport, DirectRunoffPartitionState,
    DirectRunoffShadowProjection, DirectRunonCarryDownstreamOperands, DirectRunonCarryInputs,
    DirectRunonCarryShadowProjection, DirectRunonCarrySpanReport, DirectRunonCarryState,
    DirectRuntimeAuditSnapshot, DirectRuntimeError, DirectSaturationAddbackDownstreamOperands,
    DirectSaturationAddbackInputs, DirectSaturationAddbackShadowProjection,
    DirectSaturationAddbackSpanReport, DirectSaturationAddbackState, DirectShadowProjection,
    DirectSnowCouplingDownstreamOperands, DirectSnowCouplingInputs,
    DirectSnowCouplingShadowProjection, DirectSnowCouplingSpanReport, DirectSnowCouplingState,
    DirectSnowRuntimeCarry, DirectSourceCaptureError, DirectStorageBoundsDownstreamOperands,
    DirectStorageBoundsInputs, DirectStorageBoundsShadowProjection, DirectStorageBoundsSpanReport,
    DirectStorageBoundsState, DirectStorageDownstreamOperands,
    DirectStorageInputDownstreamOperands, DirectStorageInputInputs,
    DirectStorageInputShadowProjection, DirectStorageInputSpanReport, DirectStorageInputState,
    DirectStorageReconciliationInputs, DirectStorageReconciliationSpanReport,
    DirectStorageReconciliationState, DirectStorageShadowProjection,
    DirectStreamingPublicationExecution, DirectStrictV1DayBinding, DirectStrictV1PmetComputation,
    DirectStrictV1Wb15Computation, DirectSubsurfaceComputeDownstreamOperands,
    DirectSubsurfaceComputeInputs, DirectSubsurfaceComputeShadowProjection,
    DirectSubsurfaceComputeSpanReport, DirectSubsurfaceComputeState, DirectSubsurfaceLayerInputs,
    DirectSubsurfaceLayerState, DirectSubsurfaceLossDownstreamOperands, DirectSubsurfaceLossInputs,
    DirectSubsurfaceLossShadowProjection, DirectSubsurfaceLossSpanReport,
    DirectSubsurfaceLossState, DirectSubsurfaceSaturationTraceEvent,
    DirectSuppliedNativeAnnualBiology, DirectSuppliedNativeDailyOrigin,
    DirectSuppliedNativeDailyResult, DirectSuppliedNativeV2ExpectedV4,
    DirectSuppliedNativeV2ExpectedV7, DirectSuppliedNativeV2RestartContext,
    DirectSuppliedNativeV2RestoreInputs, DirectSuppliedNativeV3ExpectedV5,
    DirectSuppliedNativeV3RestartContext, DirectSuppliedNativeV3RestoreInputs,
    DirectTransferBuffers, DirectV2DailyResult, DirectVegetatedNativeDailyResult,
    DirectVegetatedPlantEgress, DirectWaterBalanceCadence, DirectWaterLedgerState,
    DirectWaterState, DirectWave1ContinuityInputs, DirectWave1ContinuityState,
    DirectWave1SlopeSegment, DirectWb14HyetographInterval, DirectWb14InfiltrationProducerInputs,
    LANED_ACTIVE_MAX_DT_S, MaterialHistoryV5, NativeCroplandWcf, NativeCroplandWcfCell,
    NativeHydraulicReadbackEdge, NativeHydraulicReadbackHour, NativeHydraulicReadbackInput,
    NativeHydraulicReadbackSession, NativeMaterialCustody, NativeMaterialPool,
    NativeMaterialPoolOperation, NativeMaterialSplitMass, NativeMaterialTransition,
    NativeMaterialTransitionInput, NativePmetError, NativePmetLayerUptakeAudit,
    NativePmetSealedAudit, NativeWb14ReadbackDay, NativeWb14ReadbackHour,
    NativeWb14ReadbackInterOfeReceipt, NativeWb14ReadbackProposal, NativeWb14ReadbackSession,
    Wave1InterOfeContinuity, Wave1ShearClassification, Wave1ShearRegime, capture_strict_v1_pmet,
    compute_direct_canopy_interception, compute_direct_wave1_continuity,
    compute_direct_wave1_continuity_quantum, compute_strict_v1_wb15,
    cropland_flat_residue_water_factor, cropland_residue_environment_audit,
    cropland_residue_environments, derive_pmet_atmospheric, derive_wave1_slope_segments,
    direct_native_canopy_height_m, direct_runtime_audit_snapshot, erosion_sheart,
    native_cropland_flat_residue_water_factor, native_material_dry_event,
    native_material_transition, project_material_history_v5,
    project_native_cropland_material_genesis, record_direct_runtime_compatibility_edge_invocation,
    record_direct_runtime_ksatadj_effective_conductivity_evaluation,
    reset_direct_runtime_audit_counters, residue_ground_cover_fraction,
    validate_direct_native_canopy_height_parameters, wave1_classifier_shear,
    wave1_day_routes_sediment, wave1_depc, wave1_depend, wave1_depeqs,
    wave1_quantum_is_hydraulically_active, wave1_runge_step, wave1_xcrit,
    wp2_frost_pair_trace_path, write_wp2_frost_pair_trace,
};
pub use direct_runtime::{
    DirectErosionConsolidationCarry, ErosionAdjustmentFactors, ErosionAdjustmentInputs,
    ErosionConsolidationBaselines, ErosionConsolidationInputs, ErosionFrostInputs,
    ErosionFrostRegime, ErosionIfrostCarry, ErosionRfcumInputs, advance_erosion_consolidation,
    erosion_adjustment_factors, erosion_consolidation_baselines, erosion_daily_random_roughness,
    resolve_erosion_frost_regime,
};
pub use direct_runtime::{
    DirectErosionInflowIntake, DirectErosionRuntimeCarry, DirectWave1DailyState,
    DirectWave1OperandSeed, Wave1InflowOperands, assemble_wave1_continuity_inputs,
    assemble_wave1_continuity_inputs_quantum,
};
pub use direct_runtime::{
    EROSION_PARTICLE_CLASS_COUNT, ErosionEffectiveIntensity, ErosionExcessInterval,
    ErosionParticleClass, ErosionRillCoverInputs, ErosionRillHydraulics, ErosionShearSlopes,
    ErosionTextureInputs, ErosionTransportCoefficients, erosion_detinr,
    erosion_effective_intensity, erosion_effective_particle, erosion_falvel,
    erosion_interrill_delivery_ratio, erosion_particle_composition, erosion_rill_hydraulics,
    erosion_shield, erosion_surface_soil_ssa, erosion_transport_coefficients, erosion_trcoef,
    erosion_yalin, erosion_yalin_with_class_shares,
};
pub use direct_runtime::{
    Wave1EnrichmentInputs, Wave1EnrichmentRegionOperands, Wave1EnrichmentState,
};
pub use hydrology::{
    DirectActiveFrostPartitionInputs, DirectActiveSnowPartitionInputs, DirectFrostControlInputs,
    DirectFrostFineLayerProjection, DirectFrostHourlyForcing, DirectFrostLayerInput,
    DirectFrostLayerProjection, DirectFrostLayerShadowProjection, DirectFrostPriorStateInput,
    DirectFrostThermalInputs, DirectKsatadjEffectiveConductivityInputs,
    DirectKsatadjEffectiveConductivityOutcome, DirectKsatadjLayerInputs,
    DirectSnowAccumulationMeltDiagnostics, DirectSnowDiagnosticCapture, DirectSnowHourlyForcing,
    DirectSnowLiquidDispositionLedger, DirectSnowLiquidPartition,
    DirectSnowMassTransitionLedgerError, DirectSnowMassTransitionLedgers,
    DirectSnowMeltHourDiagnostics, DirectSnowSolidToLiquidLedger, DirectSnowStage3Diagnostics,
    DirectSnowStage3EvaluationDiagnostics, DirectSnowStage3EvaluationError,
    DirectSnowStage3EvaluationHourDiagnostics, DirectSnowStage3EvaluationResult,
    DirectSnowStage3EvaluationWithReconciliationResult, DirectSnowStage3OperatorReconciliation,
    DirectSnowStage3Outcome, DirectSnowStage3PersistentDayResult, DirectSnowStage3PersistentState,
    DirectSnowStage3ReconciliationHourStatus, DirectSnowStage3ReconciliationTuple,
    DirectSnowSurfaceEnergyHourDiagnostics, DirectSnowSurfaceEnergyOptions,
    DirectSnowTerminalEventModel, DirectSnowTerminalEventRequest, DirectSnowTerminalEventResult,
    DirectSnowTurbulentGeometry, DirectSnowVerboseDiagnostics, DirectWinterFrostComputeInputs,
    DirectWinterFrostPartitionOutcome, FrostSeasonalTemperatureCurve, FrozenHydraulicFineLayer,
    FrozenHydraulicKfactorSelector, FrozenHydraulicLayerInput, FrozenHydraulicLayerOutput,
    STURM1995_CDM_CRITICAL_TEMPERATURE_C, STURM1995_EPHEMERAL_CDM_THRESHOLD_C_MONTH,
    STURM1995_HIGH_LOW_CDM_THRESHOLD_C_MONTH, STURM1995_HIGH_PRECIP_SPR_THRESHOLD_MM_DAY,
    STURM1995_HIGH_WIND_MIN_M_S, STURM1995_LOW_WIND_MAX_M_S, SnowAlbedoError, SnowAlbedoModel,
    SnowAlbedoState, SnowAlbedoUpdateInputs, SnowAlbedoUpdateOutcome, SnowClimateClass,
    SnowDensityCompactionConstants, SnowDensityError, SnowDensityModel,
    SnowDensityProcessDiagnostics, SnowDensityRuntimeInputs, SnowDensityRuntimeOutcome,
    SnowLayerAggregateMismatchError, SnowMeltModel, SnowStage3ConductivityError,
    SnowStage3EvaluationOperator, SnowStage3LiquidRoutingModel, SnowStage3TurbulentTransferError,
    SnowSurfaceLongwaveModel, SnowSurfaceSublimationModel, SnowTerminalNumericsFailure,
    Sturm1995ClimateClassAssignmentError, Sturm1995ClimateNormals, Sturm2010DensityParameters,
    Wb11HydrologyKernel, Wb11HydrologyKernelGuardError, compute_frozen_layer_conductivities,
    snow_density_compaction_v1_constants, snow_density_shallow_guard_v1_constants,
    snow_density_spring_densification_v1_constants, sturm1995_climate_class_from_normals,
    sturm2010_bulk_density_kg_m3, sturm2010_density_parameters_for_class, update_snow_albedo_state,
    update_snow_density_runtime_state,
};
pub use runtime_inputs::{
    DIRECT_WINTER_HOURLY_FORCING_COUNT, DirectWinterHourlyContext, DirectWinterHourlyForcing,
    ForestLanuseReconciliationError, STARTUP_SCON_CONDUCTIVITY_ESTIMATION_CUTOFF_MM_H,
    SnowPhasePartitionModel, StartupSoilSourceLayer, StartupTillageGridError,
    StartupTillageGridInput, project_default_startup_tillage_grid,
    project_default_startup_tillage_soil_wb11_runtime, reconcile_forest_lanuse_authority,
    startup_scon_conductivity_estimation_is_absent,
};
pub use winter_column::{
    DIRECT_WINTER_HOURS_PER_DAY, DirectFrostFineLayerState, DirectFrostLaneState,
    DirectFrostLayerShadowState, DirectSnowLaneState, DirectSnowLayerState,
    DirectWinterColumnState, DirectWinterDayForcing, DirectWinterDayOutcome,
    DirectWinterFrostOutcome, DirectWinterPublicationOutcome, DirectWinterSnowOutcome,
    DirectWinterStorageOutcome,
};

pub mod native_energy_v4;

mod native_energy_v4_typed;
pub use native_ground::NativeGroundEnergyOwnership;

pub use native_ground::{
    HourlySoilTransportClosure, LitterPhaseCoverReplay, NativeGroundCommonNodeContactOperands,
    NativeGroundPhysicalOperandView, NativeGroundV6BareReceiptExtra, TransportClosureEdgeView,
    replay_litter_phase_cover, transport_closure_view,
    validate_native_ground_common_node_contact_report, validate_transport_closure,
    validate_v6_bare_physical_closure,
};
