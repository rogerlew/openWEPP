use crate::{
    DirectEvapotranspirationComputeInputs, DirectEvapotranspirationPmetInputs, DirectExecutorMode,
    DirectFrameExecutor, DirectGroundwaterAuthority, DirectHydrologyProjectionInputs,
    DirectInfiltrationDepressionInputs, DirectLanedActiveConfig, DirectLanedActiveLaneConfig,
    DirectLanedActiveMeshPolicy, DirectLanedActiveTraceDetailFilter, DirectLiquidInputInputs,
    DirectPercolationInputs, DirectPublicationCalendarDay, DirectPublicationDayInput,
    DirectPublicationRunMetadata, DirectRunFrame, DirectRunIdentity, DirectRuntimeError,
    DirectSubsurfaceComputeInputs, DirectSubsurfaceLayerInputs, DirectSubsurfaceLayerState,
    DirectWave1OperandSeed, DirectWave1SlopeSegment, DirectWb14HyetographInterval,
    DirectWb14InfiltrationProducerInputs, ErosionConsolidationBaselines, ErosionParticleClass,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

fn capture_raw_rows(label: &str, rows: &[crate::DirectPublicationDayRow]) {
    let directory = std::env::var("OPENWEPP_ROUTING_RAW_CAPTURE_DIR")
        .or_else(|_| std::env::var("NEXTEST_OPENWEPP_ROUTING_RAW_CAPTURE_DIR"));
    let Ok(directory) = directory else {
        return;
    };
    let path = Path::new(&directory).join(format!("{label}.api-rows.jsonl"));
    fs::create_dir_all(&directory).expect("create opt-in routing capture directory");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect("exclusive raw routing capture");
    for row in rows {
        let e = &row.water_balance;
        let value = serde_json::json!({
            "schema":"openwepp-routing-api-row-extract-v1", "source":"orchestrator-api-row-extract",
            "sim_day_index":row.sim_day_index,"ofe_id":row.ofe_id,"area_m2":row.area_m2,
            "storage_pre_liquid_mm":e.storage_pre_liquid_m*1000.0,"storage_pre_frozen_mm":e.storage_pre_frozen_m*1000.0,
            "storage_post_reconciled_mm":e.storage_post_reconciled_m*1000.0,"storage_post_layers_mm":e.storage_post_layers_m*1000.0,"storage_post_frozen_layers_mm":e.storage_post_frozen_layers_m*1000.0,
            "frost_net_liquid_delta_mm":e.frost_net_liquid_delta_m*1000.0,"frost_exchange_frozen_before_mm":e.frost_exchange_frozen_before_m*1000.0,"frost_exchange_frozen_after_mm":e.frost_exchange_frozen_after_m*1000.0,
            "watpdg_mm":e.watpdg_m*1000.0,"watbtm_mm":e.watbtm_m*1000.0,"evapotranspiration_storage_return_mm":e.evapotranspiration_storage_return_m*1000.0,
            "local_liquid_gross_mm":row.liquid_input.rm_mm,"interception_mm":row.interception.interception_mm,"ep_mm":row.evaporation.ep_mm,"es_mm":row.evaporation.es_mm,"er_mm":row.evaporation.er_mm,"dp_mm":row.subsurface.dp_mm,"tile_mm":row.subsurface.tile_mm,
            "outlet_surface_export_mm":if e.recipient_area_m2.is_none(){e.local_surface_export_m*1000.0}else{0.0},"outlet_lateral_export_mm":if e.recipient_area_m2.is_none(){e.local_lateral_export_m*1000.0}else{0.0},
            "incoming_lateral_hourly_m_upstream_basis":e.incoming_lateral_hourly_m,"outgoing_lateral_hourly_m_sender_basis":e.outgoing_lateral_hourly_m,"incoming_upstream_area_ratio":e.incoming_upstream_area_ratio,
            "active_router_owned":e.active_router_owned,"active_soil_release_m3":e.active_soil_release_m3,"active_solver_injected_m3":e.active_solver_injected_m3,"active_solver_inflow_m3":e.active_solver_inflow_m3,"active_solver_outflow_m3":e.active_solver_outflow_m3,"active_mesh_storage_delta_m3":e.active_mesh_storage_delta_m3,"active_clamp_m3":e.active_clamp_m3});
        serde_json::to_writer(&mut file, &value).expect("serialize raw routing row");
        file.write_all(b"\n").expect("write raw routing row");
    }
}

fn active_config(lane_count: usize, trace_enabled: bool) -> DirectLanedActiveConfig {
    DirectLanedActiveConfig {
        lanes: (0..lane_count)
            .map(|_| DirectLanedActiveLaneConfig {
                slplen_m: 10.0,
                width_m: 10.0,
                mean_gradient: 0.01,
                skin_friction_coefficient_ko: 500.0,
                form_drag_coefficient: 0.0,
                roughness_element_height_m: 0.0,
                roughness_concentration: 0.0,
                vegetation_drag_coefficient: 0.0,
                canopy_height_m: None,
            })
            .collect(),
        mesh_policy: DirectLanedActiveMeshPolicy::FixedCells { cells: 10 },
        max_dt_s: 300.0,
        trace_enabled,
        trace_detail_filter: None,
        step_trace_enabled: false,
    }
}

fn publication_day(theta_m: f64, wet: bool) -> DirectPublicationDayInput {
    let mut day = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
        year: 2026,
        julian_day: 1,
        month: 1,
        day_of_month: 1,
        water_year: 2026,
    });
    let layer_inputs = DirectSubsurfaceLayerInputs {
        theta_m,
        field_capacity_m: 0.100,
        upper_limit_m: 0.500,
        conductivity_m_s: 1.0e-10,
        depth_m: 0.400,
        residual_theta: 0.0,
        frozen_depth_m: 0.0,
        frozen_water_m: 0.0,
        porosity: 0.5,
        field_capacity_theta: 0.25,
        coca: 1.0,
        lateral_conductivity_m_s: 1.0e-10,
    };
    day.precipitation_m = if wet { 0.050 } else { 0.0 };
    day.initial_soil_water_m = Some(theta_m);
    day.water_balance_pre_frozen_m = Some(0.0);
    day.liquid_input_inputs = Some(DirectLiquidInputInputs {
        liquid_input_handoff_m: day.precipitation_m,
    });
    day.percolation_inputs = Some(DirectPercolationInputs {
        water_balance_cadence: crate::DirectWaterBalanceCadence::Daily,
        soil_water_initial_m: theta_m,
        reconcile_legacy_soil_water_from_layers: false,
        same_pass_infiltration_m: 0.0,
        same_pass_infiltration_lineage: false,
        tillage_depth_m: 0.0,
        lane_substeps: 24,
        restrictive_layer_enabled: false,
        restrictive_layer_conductivity_m_s: 0.0,
        restrictive_layer_thickness_m: 0.0,
        layers: vec![DirectSubsurfaceLayerState::from(layer_inputs.clone())],
    });
    day.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs {
        avg_slope: if wet { 0.10 } else { 0.0 },
        slope_length_m: 1.0,
        lateral_anisotropy_ratio: 1.0,
        soil_depth_m: 0.400,
        solwpv_mode: 2006,
        mofe_hourly_carry_arrays_enabled: wet,
        lane_substeps: 24,
        drainage_capacity_m: 0.0,
        drain_enabled: false,
        drain_depth_m: 0.5,
        drain_spacing_m: 1.0,
        drain_diameter_m: 0.1,
        layers: vec![layer_inputs],
    });
    day.evapotranspiration_compute_inputs = Some(zero_residue_evapotranspiration_inputs());
    day.hydrology_projection_inputs = Some(DirectHydrologyProjectionInputs {
        aggregate_storage_tolerance_m: 1.0e-12,
        snow_water_m: 0.0,
        frozen_soil_water_m: 0.0,
        frost_depth_m: 0.0,
        profile_depth_m: Some(0.400),
        profile_porosity_cap_m: Some(0.200),
        profile_field_capacity_m: Some(0.100),
        profile_wilting_point_m: Some(0.050),
    });
    day.infiltration_depression_inputs = Some(DirectInfiltrationDepressionInputs {
        cumulative_infiltration_handoff_m: 0.0,
        depression_storage_delta_handoff_m: 0.0,
        producer_inputs: Some(DirectWb14InfiltrationProducerInputs {
            hyetograph: vec![DirectWb14HyetographInterval {
                start_s: 0.0,
                end_s: 3_600.0,
                intensity_m_s: day.precipitation_m / 3_600.0,
            }],
            hourly_additional_supply_m: [0.0; 24],
            effective_conductivity_m_s: 1.0e-10,
            matric_potential_m: 0.0,
            storage_capacity_m: 0.0,
            depression_storage_capacity_m: 0.0,
        }),
    });
    day
}

fn zero_residue_evapotranspiration_inputs() -> DirectEvapotranspirationComputeInputs {
    DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: 0.0,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    }
}

fn metadata(name: &str) -> DirectPublicationRunMetadata {
    DirectPublicationRunMetadata {
        run_name: name.to_string(),
        runtime_selection: "laned-active".to_string(),
        output_policy: "test".to_string(),
    }
}

/// Enabled, nonzero Wave-1 production seed for the active two-lane E.3
/// handoff regression. Lane 0 must publish its actual solved qout/qsout
/// before lane 1 begins its same-day erosion solve.
fn enabled_erosion_seed() -> DirectWave1OperandSeed {
    let classes = core::array::from_fn(|index| ErosionParticleClass {
        dia_m: [2.0e-6, 1.0e-5, 3.0e-5, 3.0e-4, 2.0e-4][index],
        spg: [2.60, 2.65, 1.80, 1.60, 2.65][index],
        frac: [0.05, 0.35, 0.25, 0.20, 0.15][index],
        fall_m_s: [1.0e-6, 5.0e-5, 4.0e-4, 2.0e-2, 2.5e-2][index],
        frcly: [1.0, 0.0, 0.4, 0.2, 0.0][index],
        frslt: [0.0, 1.0, 0.6, 0.4, 0.0][index],
        frsnd: [0.0, 0.0, 0.0, 0.4, 1.0][index],
        frorg: [0.02, 0.0, 0.008, 0.004, 0.0][index],
    });
    DirectWave1OperandSeed {
        enabled: true,
        is_cropland: false,
        segments: vec![DirectWave1SlopeSegment {
            xu: 0.0,
            xl: 1.0,
            a: 0.0,
            b: 1.0,
        }],
        slplen_m: 100.0,
        efflen_m: 100.0,
        cntlen_m: 100.0,
        rspace_m: 1.0,
        field_width_m: 30.0,
        avg_slope: 0.30,
        slpend: 0.30,
        sand: 0.25,
        ssasol: 6.0,
        classes,
        veleff_m_s: 0.005,
        baselines: ErosionConsolidationBaselines {
            kicrat: 1.0,
            krcrat: 1.0,
            tccrat: 1.0,
            bconsd: 0.02,
        },
        kr_s_m: 5.0e-4,
        ki: 1.0e6,
        shcrit_pa: 1.0,
        hmax_m: 0.0,
        flivmx: 0.0,
        random_roughness_m: 0.01,
        random_roughness_decay_coefficient: 0.0,
        initial_daydis: 100.0,
    }
}

#[test]
fn cqr_laned_active_publication_rejects_non_linear_topology_before_input_build() {
    let identity = DirectRunIdentity::new(17, 501, 2, 1).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.laned_active = Some(Box::new(active_config(2, false)));
    frame.lanes[0].downstream_lane_id = 0;
    let mut input_builds = 0;
    let result = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_bad_topology"),
            |_, _, _| {
                input_builds += 1;
                unreachable!("topology must fail before input construction")
            },
            |_, _| Ok(()),
        );
    assert!(matches!(
        result,
        Err(DirectRuntimeError::InvalidLaneTopology { lane_index: 0, .. })
    ));
    assert_eq!(input_builds, 0);
}

#[test]
fn cqr_laned_active_zero_source_publication_commits_summary_and_trace() {
    let identity = DirectRunIdentity::new(17, 501, 1, 1).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    frame.laned_active = Some(Box::new(active_config(1, true)));
    let day_input = publication_day(0.700, false);
    let mut consumed = 0;
    let mut captured_rows = Vec::new();
    let execution = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_zero_source"),
            |_, _, _| Ok(day_input.clone()),
            |row, day_frame| {
                consumed += 1;
                captured_rows.push(row.clone());
                assert_eq!(
                    day_frame.erosion_inputs.hydrograph_shape_authority,
                    crate::DirectErosionHydrographShapeAuthority::RoutedHydrograph
                );
                assert!(day_frame.laned_active_routing.is_some());
                Ok(())
            },
        )
        .expect("zero-source active stream");
    assert_eq!(execution.row_count, 1);
    assert_eq!(execution.report.day_frame_commit_count, 1);
    assert_eq!(consumed, 1);
    let summary = frame.laned_active_summary.as_ref().expect("active summary");
    assert_eq!(summary.days_seen, 1);
    assert_eq!(summary.days_routed, 0);
    assert_eq!(summary.trace_records.as_ref().map(Vec::len), Some(1));
    capture_raw_rows("zero-source-publication", &captured_rows);
}

#[test]
fn cqr_laned_active_positive_source_publication_routes_before_consumption() {
    let identity = DirectRunIdentity::new(17, 501, 1, 1).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    let mut config = active_config(1, true);
    config.trace_detail_filter = Some(DirectLanedActiveTraceDetailFilter {
        day_index: 0,
        lane_index: 0,
    });
    config.step_trace_enabled = true;
    frame.laned_active = Some(Box::new(config));
    let day_input = publication_day(0.700, true);
    let mut captured_rows = Vec::new();
    let execution = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_positive_source"),
            |_, _, _| Ok(day_input.clone()),
            |row, day_frame| {
                captured_rows.push(row.clone());
                let routing = day_frame
                    .laned_active_routing
                    .as_ref()
                    .expect("positive source routing evidence");
                assert!(routing.source_m3 > 0.0);
                assert!(
                    routing
                        .trace_detail
                        .as_ref()
                        .and_then(|detail| detail.step_trace.as_ref())
                        .is_some()
                );
                Ok(())
            },
        )
        .expect("positive-source active stream");
    assert_eq!(execution.row_count, 1);
    let summary = frame.laned_active_summary.as_ref().expect("active summary");
    assert_eq!(summary.days_seen, 1);
    assert_eq!(summary.days_routed, 1);
    assert!(summary.total_source_m3 > 0.0);
    capture_raw_rows("positive-source-publication", &captured_rows);
}

#[test]
fn cqr_laned_active_upstream_pulse_actual_clamp_required_vector() {
    let mut observed = Vec::new();
    for cells in [10, 11, 13, 17] {
        for slope in [0.01, 0.5] {
            let identity = DirectRunIdentity::new(17, 508, 2, 1).expect("identity");
            let mut frame = DirectRunFrame::skeleton(identity).expect("frame");
            frame.lanes[0].area_m2 = 91.0;
            frame.lanes[1].area_m2 = 143.0;
            frame.lanes[1].upstream_area_ratio = 91.0 / 143.0;
            let mut config = active_config(2, true);
            config.step_trace_enabled = true;
            config.trace_detail_filter = Some(DirectLanedActiveTraceDetailFilter {
                day_index: 0,
                lane_index: 0,
            });
            config.lanes[0].width_m = 7.0;
            config.lanes[1].width_m = 13.0;
            for lane in &mut config.lanes {
                lane.mean_gradient = slope;
            }
            config.mesh_policy = DirectLanedActiveMeshPolicy::FixedCells { cells };
            frame.laned_active = Some(Box::new(config));
            let mut rows = Vec::new();
            DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
                .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
                    &mut frame,
                    metadata("cqr_active_clamp_pulse"),
                    |_, _, lane| {
                        Ok(publication_day(
                            if lane == 0 { 0.7 } else { 0.1 },
                            lane == 0,
                        ))
                    },
                    |row, _| {
                        rows.push(row.clone());
                        Ok(())
                    },
                )
                .unwrap_or_else(|error| {
                    panic!("cells={cells} slope={slope} semantic failure: {error}")
                });
            let clamp: f64 = rows
                .iter()
                .map(|row| row.water_balance.active_clamp_m3)
                .sum();
            eprintln!("clamp_probe cells={cells} slope={slope} clamp_m3={clamp:.17e}");
            if clamp > 0.0 {
                capture_raw_rows(&format!("clamp-pulse-{cells}-{slope}"), &rows);
            }
            observed.push((cells, slope, clamp));
        }
    }
    assert!(
        observed.iter().any(|(_, _, clamp)| *clamp > 0.0),
        "bounded upstream pulse cases produced no actual clamp: {observed:?}"
    );
}

#[test]
fn cqr_laned_active_same_day_erosion_handoff_is_consumed_by_downstream_solve() {
    let identity = DirectRunIdentity::new(17, 505, 2, 1).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    frame.lanes[1].area_m2 = 100.0;
    frame.laned_active = Some(Box::new(active_config(2, false)));

    let execution = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_same_day_erosion_handoff"),
            |_, _, _| {
                let mut day = publication_day(0.700, true);
                let mut erosion = crate::DirectErosionInputs::zero();
                // The production Wave-1 hourly continuity chain below is
                // enabled by its operand seed; the retained pointwise arm is
                // intentionally disabled for this executor-ordering test.
                erosion.wave1_enabled = false;
                *erosion.wave1_operand_seed = enabled_erosion_seed();
                day.erosion_inputs = Some(erosion);
                Ok(day)
            },
            |_, day_frame| {
                if day_frame.lane_index == 1 {
                    // This is the day frame handed to the completed downstream
                    // solve, not the persistent lane intake after publication.
                    // The old delayed publisher left this value absent here.
                    let intake = day_frame
                        .erosion_inflow_intake
                        .as_ref()
                        .expect("lane 2 erosion solve must consume lane 1 same-day handoff");
                    assert!(
                        intake.hourly_qout_m2_s.iter().any(|value| *value > 0.0),
                        "lane 2 must consume lane 1's nonzero solved water outflow"
                    );
                    assert!(
                        intake.hourly_qsout_kg_m_s.iter().any(|value| *value > 0.0),
                        "lane 2 must consume lane 1's nonzero solved sediment outflow"
                    );
                }
                Ok(())
            },
        )
        .expect("two-lane active erosion stream");
    assert_eq!(execution.row_count, 2);
}

/// Required SC-WATBAL-001 M-I unequal-geometry vector.  The immediately
/// preceding failed attempt (retained in its raw log) omitted the required
/// upstream-area/current-area conversion; this vector binds that conversion
/// explicitly while retaining unequal actual area and mesh width.
fn unequal_geometry_active_frame() -> DirectRunFrame {
    let identity = DirectRunIdentity::new(17, 506, 2, 2).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 91.0;
    frame.lanes[1].area_m2 = 143.0;
    // Explicit actual-area conversion for lane 1: the upstream 91 m² OFE
    // transfers depth on its own basis onto the 143 m² receiving OFE.
    frame.lanes[1].upstream_area_ratio = 91.0 / 143.0;
    let mut config = active_config(2, true);
    config.lanes[0].width_m = 7.0;
    config.lanes[1].width_m = 13.0;
    config.trace_detail_filter = Some(DirectLanedActiveTraceDetailFilter {
        day_index: 1,
        lane_index: 0,
    });
    config.step_trace_enabled = true;
    frame.laned_active = Some(Box::new(config));
    frame
}

#[test]
fn cqr_laned_active_two_day_unequal_geometry_required_vector() {
    let mut frame = unequal_geometry_active_frame();
    let mut callbacks = 0;
    let mut raw_books = Vec::new();
    let mut day2_first_step_storage_m3 = None;
    let mut day0_rows = Vec::new();
    let mut captured_rows = Vec::new();
    let execution = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_two_day_unequal_geometry"),
            |_, day_index, lane_index| {
                let mut day = publication_day(if lane_index == 0 { 0.700 } else { 0.650 }, true);
                day.evapotranspiration_compute_inputs
                    .as_mut()
                    .expect("evapotranspiration inputs")
                    .residue_mass_snapshot_day = Some(day_index);
                let lateral_conductivity_m_s = if lane_index == 0 { 1.0e-8 } else { 2.0e-8 };
                day.percolation_inputs
                    .as_mut()
                    .expect("percolation inputs")
                    .layers[0]
                    .lateral_conductivity_m_s = lateral_conductivity_m_s;
                day.subsurface_compute_inputs
                    .as_mut()
                    .expect("subsurface inputs")
                    .layers[0]
                    .lateral_conductivity_m_s = lateral_conductivity_m_s;
                if day_index == 1 {
                    // Day 2 starts from the committed lane state; only its
                    // forcing and date are supplied here. The routing mesh
                    // remains a per-day window independently.
                    day.initial_soil_water_m = None;
                    day.percolation_inputs = None;
                    day.subsurface_compute_inputs = None;
                }
                Ok(day)
            },
            |row, day_frame| {
                callbacks += 1;
                captured_rows.push(row.clone());
                if day_frame.day_index == 0 {
                    day0_rows.push(row.clone());
                }
                let routing = day_frame
                    .laned_active_routing
                    .as_ref()
                    .expect("active routing evidence");
                raw_books.push((
                    day_frame.day_index,
                    day_frame.lane_index,
                    row.water_balance.storage_pre_liquid_m,
                    row.water_balance.storage_post_layers_m,
                    routing.solver_inflow_m3,
                    routing.mesh_end_storage_m3,
                ));
                if day_frame.day_index == 1 && day_frame.lane_index == 0 {
                    day2_first_step_storage_m3 = routing
                        .trace_detail
                        .as_ref()
                        .and_then(|detail| detail.step_trace.as_ref())
                        .and_then(|steps| steps.first())
                        .map(|step| step.storage_before_m3);
                }
                Ok(())
            },
        )
        .expect("area-scaled unequal-geometry active vector");
    assert_eq!(execution.row_count, 4);
    assert_eq!(callbacks, 4);
    assert!(raw_books.iter().any(|row| row.5.abs() > 0.0));
    assert_eq!(raw_books[2].0, 1);
    assert_eq!(raw_books[2].1, 0);
    assert_eq!(raw_books[2].4, 0.0, "mesh has no inter-day carry");
    assert_eq!(
        day2_first_step_storage_m3,
        Some(0.0),
        "day-two first routed step starts with zero mesh storage"
    );
    assert_eq!(
        raw_books[2].2.to_bits(),
        raw_books[0].3.to_bits(),
        "day-two pre is the prior raw-layer store"
    );
    assert_ne!(
        raw_books[2].2.to_bits(),
        day0_rows[0]
            .water_balance
            .storage_post_reconciled_m
            .to_bits(),
        "this carried-day vector must distinguish raw layers from reconciled storage"
    );
    assert_unequal_lateral_ratio_rejected(day0_rows);
    capture_raw_rows("unequal-two-day-reset", &captured_rows);
}

fn assert_unequal_lateral_ratio_rejected(rows: Vec<crate::DirectPublicationDayRow>) {
    assert!(
        rows[1]
            .water_balance
            .incoming_lateral_hourly_m
            .iter()
            .any(|value| *value > 0.0),
        "negative ratio guard requires a real lateral handoff"
    );
    let mut bad_ratio_rows = rows;
    bad_ratio_rows[1].water_balance.incoming_upstream_area_ratio = 1.0;
    assert!(matches!(
        crate::direct_runtime::validate_active_publication_day_rows(&bad_ratio_rows),
        Err(DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "active_publication.lateral_handoff_volume"
                | "active_publication.lateral_handoff_total_volume"
        })
    ));
}

#[test]
fn cqr_laned_active_raw_operand_perturbation_has_no_callbacks_or_state_commit() {
    let identity = DirectRunIdentity::new(17, 503, 2, 1).expect("valid identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    frame.lanes[1].area_m2 = 100.0;
    frame.laned_active = Some(Box::new(active_config(2, false)));
    let lanes_before = frame.lanes.clone();
    frame
        .configure_groundwater(
            DirectGroundwaterAuthority::linear_reservoir(0.001, 0.10, 0.20, 0.0)
                .expect("valid groundwater authority"),
        )
        .expect("groundwater should configure");
    let groundwater_before = frame.groundwater;
    let mut callbacks = 0;
    let error = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_raw_operand_perturbation"),
            |_, _, lane_index| {
                let mut day = publication_day(0.700, false);
                if lane_index == 1 {
                    // Raw pre-day frozen evidence is distinct from the
                    // reconciled liquid store. Deliberately perturb only this
                    // provenance operand: preflight must reject it before any
                    // callback or persistent-state commit.
                    day.water_balance_pre_frozen_m = Some(0.001);
                }
                Ok(day)
            },
            |_, _| {
                callbacks += 1;
                Ok(())
            },
        )
        .expect_err("raw operand perturbation must precede callbacks");
    assert!(matches!(
        error,
        DirectRuntimeError::DirectClosureToleranceExceeded { .. }
    ));
    assert_eq!(callbacks, 0);
    assert_eq!(frame.lanes, lanes_before);
    assert_eq!(frame.groundwater, groundwater_before);
}

#[test]
fn cqr_laned_active_zero_source_multilane_callback_failure_commits_nothing() {
    let identity = DirectRunIdentity::new(17, 504, 2, 1).expect("valid identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    frame.lanes[1].area_m2 = 100.0;
    frame.laned_active = Some(Box::new(active_config(2, false)));
    let lanes_before = frame.lanes.clone();
    frame
        .configure_groundwater(
            DirectGroundwaterAuthority::linear_reservoir(0.001, 0.10, 0.20, 0.0)
                .expect("valid groundwater authority"),
        )
        .expect("groundwater should configure");
    let groundwater_before = frame.groundwater;
    let mut callbacks = 0;
    let error = DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_callback_transaction"),
            |_, _, _| Ok(publication_day(0.700, false)),
            |_, _| {
                callbacks += 1;
                if callbacks == 2 {
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "test.callback",
                    })
                } else {
                    Ok(())
                }
            },
        )
        .expect_err("callback failure must precede commits");
    assert!(matches!(
        error,
        DirectRuntimeError::DirectDomainViolation {
            field: "test.callback"
        }
    ));
    assert_eq!(callbacks, 2);
    assert_eq!(frame.lanes, lanes_before);
    assert_eq!(frame.groundwater, groundwater_before);
}

#[test]
fn cqr_laned_active_zero_source_publishes_without_trace_capture() {
    let identity = DirectRunIdentity::new(17, 502, 1, 1).expect("valid active identity");
    let mut frame = DirectRunFrame::skeleton(identity).expect("active frame");
    frame.lanes[0].area_m2 = 100.0;
    frame.laned_active = Some(Box::new(active_config(1, false)));
    let day_input = publication_day(0.700, false);
    DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
        .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            &mut frame,
            metadata("cqr_active_zero_source_trace_off"),
            |_, _, _| Ok(day_input.clone()),
            |row, _| {
                assert!(row.water_balance.active_router_owned);
                assert_eq!(row.water_balance.active_solver_injected_m3, 0.0);
                assert_eq!(row.water_balance.active_mesh_storage_delta_m3, 0.0);
                Ok(())
            },
        )
        .expect("trace-off zero-source active stream");
    assert!(
        frame
            .laned_active_summary
            .as_ref()
            .and_then(|summary| summary.trace_records.as_ref())
            .is_none()
    );
}
