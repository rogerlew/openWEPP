#[cfg(test)]
mod tests {
    use super::*;
    use crate::SidecarPolicy;
    use crate::hillslope::HillslopeDirectClimateDayForcing;
    use openwepp_hillslope_orchestrator::{
        DIRECT_R3B_PHASE_SPAN_COUNT, DIRECT_R3C_PHASE_SPAN_COUNT, DIRECT_R4A_PHASE_SPAN_COUNT,
        DIRECT_R4B_PHASE_SPAN_COUNT, DIRECT_R4C_PHASE_SPAN_COUNT, DIRECT_R4G_PHASE_SPAN_COUNT,
        DIRECT_R4I_PHASE_SPAN_COUNT, DIRECT_R4J_PHASE_SPAN_COUNT, DIRECT_R4K_PHASE_SPAN_COUNT,
        DIRECT_R4L_PHASE_SPAN_COUNT, DIRECT_R4M_PHASE_SPAN_COUNT, DIRECT_R4N_PHASE_SPAN_COUNT,
        DIRECT_R4O_PHASE_SPAN_COUNT, DIRECT_R4PQZ_PHASE_SPAN_COUNT,
        DIRECT_R5B_NORMALIZATION_PHASE_SPAN_COUNT, DIRECT_R5B_STORAGE_BOUNDS_PHASE_SPAN_COUNT,
        DIRECT_R5C_DECOMPOSITION_PHASE_SPAN_COUNT, DIRECT_R5C_RESIDUE_PARTITION_PHASE_SPAN_COUNT,
        DIRECT_R5D_ANNUAL_GROWTH_PHASE_SPAN_COUNT, DIRECT_R5D_PERENNIAL_GROWTH_PHASE_SPAN_COUNT,
        DirectPublicationCalendarDay, DirectPublicationClimateOperands, DirectPublicationDayRow,
        DirectPublicationErosionOperands, DirectPublicationEvaporationOperands,
        DirectPublicationInterceptionOperands, DirectPublicationLiquidInputOperands,
        DirectPublicationProfileOperands, DirectPublicationRunMetadata,
        DirectPublicationRunoffOperands, DirectPublicationStorageOperands,
        DirectPublicationSubsurfaceOperands, DirectPublicationTransferOperands,
        DirectPublicationWaterTemperatureOperands, DirectRunIdentity, DirectRunPublicationFrame,
        direct_runtime_audit_snapshot, reset_direct_runtime_audit_counters,
        DirectLaneConstructorInputs, DirectRunConstructorInputs, DirectRunFrame,
    };
    use openwepp_input_contract::parsers::hbp::{
        HbpParseOptions, parse_hbp_from_bytes_with_latest_event_payload, parse_hbp_from_path,
    };
    use openwepp_input_contract::parsers::slope::{
        DatverSource, DistanceMode, SlopeOfe, SlopePoint, SlopeProfile,
    };
    use std::fs;
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::path::Path;
    use std::sync::{Mutex, OnceLock};
    use std::{cell::RefCell, rc::Rc};

    mod simimpl {
        include!("tests03/simimpl.rs");
    }
    mod cqr_growth_authority {
        include!("tests03/cqr_growth_authority.rs");
    }
    mod cqr_laned_active_outputs {
        include!("tests03/cqr_laned_active_outputs.rs");
    }
    include!("tests03/direct_publication_source_guards.rs");
    include!("tests03/rme.rs");
    include!("tests03/canopy_litter_boundary_helpers.rs");
    include!("tests03/eb04w2b_warm_snow.rs");
    include!("tests03/stage3_evaluation_publication_parity.rs");
    include!("tests03/wat5_output_transaction.rs");
    include!("tests03/mofe_mi_provenance.rs");
    include!("tests03/residue_runner_custody.rs");
    include!("tests03/r0_input_admission.rs");

    #[test]
    fn wat5_named_unit_conversions_validate_known_vectors_and_domains() {
        assert!((wat5_depth_mm(0.001).expect("depth conversion") - 1.0).abs() <= f64::EPSILON);
        assert!((wat5_rate_mm_h(1.0e-6).expect("rate conversion") - 3.6).abs() <= f64::EPSILON);
        assert!(
            (wat5_signed_depth_mm(-1.0e-6).expect("signed residual conversion") + 0.001).abs()
                <= f64::EPSILON
        );
        assert!(wat5_depth_mm(-1.0).is_err());
        assert!(wat5_rate_mm_h(f64::NAN).is_err());
        assert!(wat5_signed_depth_mm(f64::INFINITY).is_err());
    }

    fn canonical_calendar_day_probe() -> ClimateDayProjection {
        ClimateDayProjection {
            year: 2000,
            month: 1,
            day_of_month: 1,
            julian_day: 1,
            precipitation_mm: 4.0,
            effective_temperature_c: 2.0,
        }
    }

    fn execute_fixture_run(prefix: &str) -> (HillslopeRunReport, PathBuf) {
        execute_fixture_run_with_runtime_selection(
            prefix,
            HillslopeRuntimeSelection::DirectProductionExecutor,
        )
    }

    fn execute_fixture_run_with_runtime_selection(
        prefix: &str,
        runtime_selection: HillslopeRuntimeSelection,
    ) -> (HillslopeRunReport, PathBuf) {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        execute_fixture_run_with_runtime_selection_unlocked(prefix, runtime_selection)
    }

    fn execute_fixture_run_with_runtime_selection_unlocked(
        prefix: &str,
        runtime_selection: HillslopeRuntimeSelection,
    ) -> (HillslopeRunReport, PathBuf) {
        execute_fixture_run_with_runtime_policy_unlocked(
            prefix,
            HillslopeRuntimeSelectionPolicy::new(
                runtime_selection,
                HillslopeDefaultRuntimeActivation::default(),
            ),
        )
    }

    fn execute_fixture_run_with_runtime_policy_unlocked(
        prefix: &str,
        runtime_policy: HillslopeRuntimeSelectionPolicy,
    ) -> (HillslopeRunReport, PathBuf) {
        execute_fixture_run_with_runtime_policy_and_legacy_discovery_unlocked(
            prefix,
            runtime_policy,
            false,
        )
    }

    fn execute_fixture_run_with_runtime_policy_and_legacy_discovery_unlocked(
        prefix: &str,
        runtime_policy: HillslopeRuntimeSelectionPolicy,
        legacy_sidecar_discovery: bool,
    ) -> (HillslopeRunReport, PathBuf) {
        reset_direct_runtime_audit_counters();

        let source_fixture_dir = fixture_path("hillslope_run_dir");
        let temp_run_dir = copy_fixture_to_temp(&source_fixture_dir, prefix);
        let output_dir = temp_run_dir.join("output");

        let report = execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: temp_run_dir.clone(),
                run_file: PathBuf::from("case.run"),
                output_dir,
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            runtime_policy,
        )
        .expect("fixture run should complete");

        (report, temp_run_dir)
    }

    #[test]
    fn runner_management_intake_dispatches_canonical_yaml_path() {
        let management_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../tests/fixtures/infile/management/canonical_forest_nonzero_ow_lanuse_1.man.yaml",
        );
        let request = HillslopeRunRequest {
            run_dir: PathBuf::new(),
            run_file: PathBuf::new(),
            output_dir: PathBuf::new(),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };

        let management = parse_hillslope_management_input(&request, &management_path)
            .expect("runner intake should dispatch YAML management path");
        assert_eq!(management.datver, "ow-lanuse-1");
        let openwepp_input_contract::parsers::management::PlantScenarioData::Forest(plant) =
            &management.registries.plants[0].data
        else {
            panic!("expected YAML native forest plant");
        };
        let routing = plant
            .routing
            .expect("YAML route coefficients should reach runner intake output");
        assert!((routing.skin_friction_coefficient_ko - 500.0).abs() <= 1.0e-12);
    }

    #[test]
    fn canopy_research_trace_configuration_and_io_fail_closed() {
        assert!(
            canopy_research_trace_config_from_values(None, None, None)
                .expect("an absent selector should be valid")
                .is_none(),
            "the research trace must remain default-off"
        );
        let path = Some(std::ffi::OsString::from("trace.jsonl"));
        let missing_site =
            canopy_research_trace_config_from_values(path.clone(), None, Some("arm".to_string()))
                .expect_err("an enabled trace without site identity must fail");
        assert!(missing_site.to_string().contains("SITE_ID"));
        let missing_arm =
            canopy_research_trace_config_from_values(path, Some("site".to_string()), None)
                .expect_err("an enabled trace without arm identity must fail");
        assert!(missing_arm.to_string().contains("ARM_ID"));

        let invalid_parent = std::env::temp_dir()
            .join("openwepp-canopy-research-missing-parent")
            .join("trace.jsonl");
        let io_error = write_canopy_research_trace_line(
            invalid_parent.as_os_str(),
            b"{\"schema\":\"probe\"}\n",
        )
        .expect_err("a missing trace parent must fail closed");
        assert!(io_error.to_string().contains("failed opening"));

        let nonfinite = serde_json::json!({
            "required": serde_json::Value::Null,
            "residue": {
                "needle_litter_input_kg_m2": serde_json::Value::Null,
                "fine_woody_litter_input_kg_m2": serde_json::Value::Null
            },
            "consumers": {
                "erosion_canopy_cover_fraction": serde_json::Value::Null,
                "frost_residue_depth_m": serde_json::Value::Null
            }
        });
        assert!(
            validate_canopy_research_trace_value(&nonfinite)
                .expect_err("a null required number must fail")
                .to_string()
                .contains("required")
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn native_height_contract_vectors_advance_real_gsi_state() {
        use openwepp_plant_phenology::{
            ForestCanopyParameters, ForestCanopyState, GsiDailyForcing, GsiDate, GsiParameters,
        };

        let parameters = |evergreen_fraction: f64, structural_biomass_kg_m2: f64| {
            ForestCanopyParameters {
                gsi: GsiParameters {
                    minimum_temperature_inactive_c: 0.0,
                    minimum_temperature_unconstrained_c: 10.0,
                    vapor_pressure_deficit_unconstrained_pa: 1_000.0,
                    vapor_pressure_deficit_inactive_pa: 4_000.0,
                    photoperiod_inactive_hours: 0.0,
                    photoperiod_unconstrained_hours: 12.0,
                },
                summer_foliar_biomass_kg_m2: 0.8,
                maximum_leaf_area_index: 5.0,
                evergreen_fraction,
                structural_canopy_cover_fraction: 0.0,
                structural_biomass_kg_m2,
                canopy_cover_coefficient_m2_kg: 2.0,
            }
        };
        let forcing = |ordinal_day: u16, minimum_temperature_c: f64| GsiDailyForcing {
            minimum_temperature_c,
            vapor_pressure_deficit_pa: 500.0,
            latitude_degrees: 0.0,
            date: GsiDate {
                year: 2027,
                ordinal_day,
            },
        };
        let independent_height = |foliar: f64, structural: f64| {
            (1.0 - (-3.0_f64 * (foliar + structural)).exp()) * 0.2
        };

        let mut deciduous = ForestCanopyState::new_uninitialized();
        let off = deciduous
            .advance(parameters(0.0, 0.0), forcing(1, -1.0))
            .expect("TV-PLANT-GSI-HC-001 exact inactive state");
        assert_eq!(off.gsi.growing_season_index.to_bits(), 0.0_f64.to_bits());
        assert_eq!(off.canopy.leaf_area_index.to_bits(), 0.0_f64.to_bits());
        let off_height = openwepp_hillslope_orchestrator::direct_native_canopy_height_m(
            off.canopy.live_foliar_biomass_kg_m2,
            off.canopy.structural_biomass_kg_m2,
            3.0,
            0.2,
        )
        .expect("inactive deciduous height");
        assert_eq!(off_height.to_bits(), 0.0_f64.to_bits());

        let on = deciduous
            .advance(parameters(0.0, 0.0), forcing(2, 10.0))
            .expect("TV-PLANT-GSI-HC-001 exact zero-to-positive transition");
        assert!(on.gsi.growing_season_index > 0.0);
        assert!(on.canopy.leaf_area_index > 0.0);
        let on_height = openwepp_hillslope_orchestrator::direct_native_canopy_height_m(
            on.canopy.live_foliar_biomass_kg_m2,
            on.canopy.structural_biomass_kg_m2,
            3.0,
            0.2,
        )
        .expect("active deciduous height");
        assert_eq!(
            on_height.to_bits(),
            independent_height(
                on.canopy.live_foliar_biomass_kg_m2,
                on.canopy.structural_biomass_kg_m2,
            )
            .to_bits()
        );
        assert!(on_height > 0.0);

        let mut leaf_off = on;
        for ordinal_day in 3..=23 {
            leaf_off = deciduous
                .advance(parameters(0.0, 0.0), forcing(ordinal_day, -1.0))
                .expect("TV-PLANT-GSI-HC-002 positive-to-zero sequence");
        }
        assert_eq!(
            leaf_off.gsi.growing_season_index.to_bits(),
            0.0_f64.to_bits()
        );
        assert!(leaf_off.canopy.leaf_off_litter_kg_m2 > 0.0);
        assert_eq!(leaf_off.canopy.leaf_area_index.to_bits(), 0.0_f64.to_bits());
        let leaf_off_height = openwepp_hillslope_orchestrator::direct_native_canopy_height_m(
            leaf_off.canopy.live_foliar_biomass_kg_m2,
            leaf_off.canopy.structural_biomass_kg_m2,
            3.0,
            0.2,
        )
        .expect("deciduous leaf-off height");
        assert_eq!(leaf_off_height.to_bits(), 0.0_f64.to_bits());

        let mut structural = ForestCanopyState::new_uninitialized();
        let structural_off = structural
            .advance(parameters(0.0, 0.1), forcing(1, -1.0))
            .expect("TV-PLANT-GSI-HC-002 structural leaf-off");
        assert_eq!(
            structural_off.canopy.leaf_area_index.to_bits(),
            0.0_f64.to_bits()
        );
        let structural_height = openwepp_hillslope_orchestrator::direct_native_canopy_height_m(
            structural_off.canopy.live_foliar_biomass_kg_m2,
            structural_off.canopy.structural_biomass_kg_m2,
            3.0,
            0.2,
        )
        .expect("structural leaf-off height");
        assert!(structural_height > 0.0);

        let mut evergreen = ForestCanopyState::new_uninitialized();
        let evergreen_off = evergreen
            .advance(parameters(0.25, 0.1), forcing(1, -1.0))
            .expect("TV-PLANT-GSI-HC-003 evergreen GSI21-zero floor");
        assert_eq!(
            evergreen_off.gsi.growing_season_index.to_bits(),
            0.0_f64.to_bits()
        );
        assert!(evergreen_off.canopy.live_foliar_biomass_kg_m2 > 0.0);
        assert!(evergreen_off.canopy.leaf_area_index > 0.0);
        let evergreen_height = openwepp_hillslope_orchestrator::direct_native_canopy_height_m(
            evergreen_off.canopy.live_foliar_biomass_kg_m2,
            evergreen_off.canopy.structural_biomass_kg_m2,
            3.0,
            0.2,
        )
        .expect("evergreen floor height");
        assert!(evergreen_height > 0.0);
    }

    #[test]
    fn structural_height_underflow_leaves_native_gsi_state_uncommitted() {
        use openwepp_plant_phenology::{
            ForestCanopyParameters, ForestCanopyState, GsiDailyForcing, GsiDate, GsiParameters,
        };

        let parameters = ForestCanopyParameters {
            gsi: GsiParameters::generalized(),
            summer_foliar_biomass_kg_m2: f64::MIN_POSITIVE,
            maximum_leaf_area_index: 1.0,
            evergreen_fraction: 0.0,
            structural_canopy_cover_fraction: 0.0,
            structural_biomass_kg_m2: f64::MIN_POSITIVE,
            canopy_cover_coefficient_m2_kg: 1.0,
        };
        let forcing = GsiDailyForcing {
            minimum_temperature_c: -100.0,
            vapor_pressure_deficit_pa: 0.0,
            latitude_degrees: 0.0,
            date: GsiDate {
                year: 2027,
                ordinal_day: 1,
            },
        };
        let mut preview = ForestCanopyState::new_uninitialized();
        let daily = preview
            .advance(parameters, forcing)
            .expect("the provisional GSI candidate itself is valid");
        assert_eq!(daily.canopy.leaf_area_index.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            daily.canopy.live_foliar_biomass_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        assert!(daily.canopy.structural_biomass_kg_m2 > 0.0);

        let mut committed = Some(ForestCanopyState::new_uninitialized());
        let snapshot = committed.clone();
        let error = advance_native_canopy_with_checked_height(
            &mut committed,
            parameters,
            forcing,
            f64::MIN_POSITIVE,
            0.2,
        )
        .expect_err("TV-PLANT-GSI-HC-005 structural-only underflow must fail");
        assert!(error.to_string().contains("growth.native_canopy_height_m"));
        assert_eq!(
            committed, snapshot,
            "failed provisional height must not mutate the committed GSI state"
        );
    }

    fn native_forest_builder_fixture_dir() -> PathBuf {
        let source_fixture_dir = fixture_path("hillslope_run_dir");
        let temp_run_dir = copy_fixture_to_temp(
            &source_fixture_dir,
            "canopy_phenology_02_native_forest_direct",
        );
        let management_source = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../tests/fixtures/infile/management/canonical_forest_nonzero_ow_lanuse_1.man.yaml",
        );
        fs::copy(&management_source, temp_run_dir.join("case.man.yaml"))
            .expect("native forest management should copy into the run directory");
        install_authenticated_litter_forcing(&temp_run_dir);
        let run_path = temp_run_dir.join("case.run");
        let run_text = fs::read_to_string(&run_path).expect("run file should be readable");
        fs::write(
            &run_path,
            run_text.replace(
                "management = \"case.man\"",
                "management = \"case.man.yaml\"",
            ),
        )
        .expect("run file should select native forest YAML");
        let soil_path = temp_run_dir.join("case.sol");
        let soil_text = fs::read_to_string(&soil_path).expect("soil file should be readable");
        fs::write(
            &soil_path,
            soil_text.replace("1 forest silt_loam", "1 forest_high_sev_fire silt_loam"),
        )
        .expect("soil class should match the native forest fixture");
        fs::write(
            temp_run_dir.join("pmetpara.txt"),
            "3\nCORN,1.20,0.55,1,default\nWHEAT,1.05,0.45,2,cover\nForest_High_Severity_Fire,0.20,0.45,1,native forest\n",
        )
        .expect("native forest PMET authority should be explicit");
        let climate_path = temp_run_dir.join("case.cli");
        let climate_text = fs::read_to_string(&climate_path).expect("climate should be readable");
        fs::write(
            &climate_path,
            climate_text
                .replace("45.0 -120.0 1000.0", "0.0 -120.0 1000.0")
                .replace(
                    "1 1 2000 10.0 2.0 0.25 3.0 12.0 2.0 200.0 3.0 180.0 -1.0",
                    "1 1 2000 10.0 2.0 0.25 3.0 20.0 10.0 200.0 3.0 180.0 9.0",
                )
                .replace(
                    "2 1 2000 0.0 0.0 0.0 0.0 10.0 1.0 190.0 2.5 170.0 -2.0",
                    "2 1 2000 0.0 0.0 0.0 0.0 0.0 -5.0 190.0 2.5 170.0 -6.0",
                ),
        )
        .expect("native forest climate cycle should be explicit");

        temp_run_dir
    }

    fn reconstruct_native_pmet_plant_demand(
        direct_builder: &DirectProductionDayInputBuilder<'_>,
        direct_frame: &DirectRunFrame,
        forcing: &HillslopeDirectClimateDayForcing,
        calendar: &ClimateDayProjection,
        residue_interception_m: f64,
        plant_surface: (f64, f64),
    ) -> (f64, f64, bool) {
        let (lai, root_depth_m) = plant_surface;
        let pmet = direct_builder.lane_authority[0]
            .evapotranspiration
            .pmet
            .as_ref()
            .expect("native fixture selects PMET");
        // Independent `evappm.for:181-388` plant-demand reconstruction. The
        // selected PMET branch uses its crop-row `canhgt`; the realized canopy
        // height is still carried by the ET input but is not this equation's
        // height coefficient.
        let tave = 0.5 * (forcing.tmax_c + forcing.tmin_c);
        let svp = |temperature_c: f64| {
            0.6108 * ((17.27 * temperature_c) / (temperature_c + 237.3)).exp()
        };
        let ed = svp(forcing.tdpt_c);
        let emaxt = svp(forcing.tmax_c);
        let ee = 0.5 * (emaxt + svp(forcing.tmin_c));
        let ra = forcing.rad_ly / 23.9;
        let radpot = pmet.radpot_ly.unwrap_or_else(|| legacy_sunmap_horizontal_radpot_ly(
            direct_builder.climate_request.direct_latitude_degrees(), f64::from(calendar.julian_day),
        ));
        let rbo = (0.34 - 0.14 * ed.sqrt()) * 4.9e-9
            * f64::midpoint((forcing.tmax_c + 273.2).powi(4), (forcing.tmin_c + 273.2).powi(4))
            * (1.35 * (ra / (radpot / 23.9)) - 0.35);
        let dlt = 4098.0 * svp(tave) / (tave + 237.3).powi(2);
        let pb = 101.3 * (1.0 - 0.0065 * direct_builder.climate_request.direct_elevation_m() / 293.0).powf(5.26);
        let gma = 0.000_665 * pb;
        let fwv = forcing.vwind_m_s * 4.87 / (67.8_f64.mul_add(10.0, -5.42)).ln();
        let etorc = (0.408 * dlt * (ra * 0.77 - rbo)
            + gma * (900.0 / (tave + 273.0)) * (ee - ed) * fwv)
            / (dlt + gma * (1.0 + 0.34 * fwv));
        let height_factor = (pmet.canhgt / 3.0).powf(0.3);
        let rhd = ed / emaxt * 100.0;
        let kcbadj = if lai > 0.0 && root_depth_m > 0.0 {
            pmet.kcb + (0.04 * (fwv - 2.0) - 0.004 * (rhd - 45.0)) * height_factor
        } else { 0.0 };
        let profile_depth_m = direct_frame.lanes[0].subsurface_layers.iter().map(|layer| layer.depth_m).sum::<f64>();
        let mut wfevp_mm = residue_interception_m * 1_000.0;
        let mut cumulative_m = 0.0;
        for layer in &direct_frame.lanes[0].subsurface_layers {
            let upper_m = cumulative_m + layer.depth_m;
            let fraction = if upper_m <= 0.1 { 1.0 } else if cumulative_m < 0.1 { (0.1 - cumulative_m) / layer.depth_m } else { 0.0 };
            let overlap_depth_m = layer.depth_m * fraction;
            // `theta_m` is a water depth, unlike `residual_theta`.
            // This is the pinned EVAPPM `wfevp` water-depth expression.
            wfevp_mm += 1_000.0
                * (layer.theta_m * fraction + 0.7 * layer.residual_theta * overlap_depth_m);
            cumulative_m = upper_m;
            if cumulative_m >= 0.1 { break; }
        }
        let mut taw_mm = 0.0;
        let mut wftrp_mm = wfevp_mm;
        cumulative_m = 0.0;
        let tpdp_m = root_depth_m.min(profile_depth_m);
        for layer in &direct_frame.lanes[0].subsurface_layers {
            let upper_m = cumulative_m + layer.depth_m;
            let fraction = if upper_m <= tpdp_m { 1.0 } else if cumulative_m < tpdp_m { (tpdp_m - cumulative_m) / layer.depth_m } else { 0.0 };
            taw_mm += (layer.field_capacity_theta - layer.residual_theta) * layer.depth_m * 1_000.0 * fraction;
            wftrp_mm += layer.theta_m * 1_000.0 * fraction;
            cumulative_m = upper_m;
            if cumulative_m >= tpdp_m { break; }
        }
        let raw_mm = (pmet.rawp + 0.04 * (5.0 - kcbadj * etorc)) * taw_mm;
        let etks_unity_branch = taw_mm - raw_mm <= 0.0 || taw_mm - wftrp_mm <= raw_mm;
        let etks = if etks_unity_branch { 1.0 } else { wftrp_mm / (taw_mm - raw_mm) };
        (
            (etorc * etks * kcbadj * (1.0 - (-0.45 * lai).exp()) * 0.001).max(0.0),
            etks,
            etks_unity_branch,
        )
    }

    #[test]
    fn native_builder_raw_pre_survives_wet_no_final_frost_rebalance() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let temp_run_dir = native_forest_builder_fixture_dir();

        let direct_request = HillslopeRunRequest {
            run_dir: temp_run_dir.clone(), run_file: PathBuf::from("case.run"),
            output_dir: temp_run_dir.join("builder-output"), sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false, manifest_path: None,
        };
        let direct_inputs = Box::leak(Box::new(load_hillslope_run_inputs(&direct_request).expect("native inputs")));
        let direct_targets = resolve_hillslope_output_targets(&direct_inputs.runfile).expect("native targets");
        let direct_sidecars = Box::leak(Box::new(resolve_hillslope_sidecars(&direct_request, direct_inputs, &direct_targets).expect("native sidecars")));
        let direct_setup = build_static_hillslope_runtime_setup(&direct_request, direct_inputs, direct_sidecars, HillslopeRuntimeSelection::DirectProductionExecutor).expect("native setup");
        let HillslopeClimateExecutionState { per_ofe_lane_areas_m2, per_ofe_runoff_publication_geometries, lane_context, climate_span } = direct_setup.execution_state;
        let direct_climate = Box::leak(Box::new(build_hillslope_climate_runtime_request(&direct_inputs.climate).expect("native climate")));
        let direct_span = Box::leak(Box::new(climate_span));
        let direct_seed = DirectProductionSeedAuthority::from_typed_inputs(direct_climate, direct_inputs, direct_sidecars, per_ofe_lane_areas_m2.len(), lane_context.lane).expect("native seed");
        let mut direct_frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs { output_hillslope_id: direct_targets.output_hillslope_id, lane_areas_m2: &per_ofe_lane_areas_m2, runoff_publication_geometries: &per_ofe_runoff_publication_geometries, day_count: 2, seed_authority: &direct_seed }).expect("native frame");
        let mut direct_builder = DirectProductionDayInputBuilder::new(direct_climate, direct_span, &direct_seed).expect("native builder");

        direct_builder.lane_authority[0].snow_frost.frost_active = true;
        let raw_layers = direct_frame.lanes[0].subsurface_layers.clone();
        let raw_liquid_m: f64 = raw_layers.iter().map(|layer| {
            layer.theta_m + layer.residual_theta * (layer.depth_m - layer.frozen_depth_m).max(0.0)
        }).sum();
        // A material scalar/raw discrepancy remains a typed input failure.
        direct_frame.lanes[0].water.soil_water_m = raw_liquid_m + 1.0e-5;
        assert!(direct_production_lane_soil_water(&direct_frame.lanes[0], 0).is_err());
        // A small reconciled-scalar offset must not become physical water.
        direct_frame.lanes[0].water.soil_water_m = raw_liquid_m + 1.0e-12;
        let day = direct_builder.build(&direct_frame, 0, 0).expect("wet native builder");
        assert!(day.precipitation_m > 0.0);
        assert_eq!(day.pre_builder_raw_layers.as_ref(), Some(&raw_layers));
        let derived = day.percolation_inputs.as_ref().expect("derived hydrology");
        let derived_liquid_m: f64 = derived.layers.iter().map(|layer| {
            layer.theta_m + layer.residual_theta * (layer.depth_m - layer.frozen_depth_m).max(0.0)
        }).sum();
        assert!((derived_liquid_m - raw_liquid_m).abs() <= 1.0e-14,
            "builder must preserve the raw physical inventory");
        assert!(derived.layers.iter().all(|layer| layer.frozen_depth_m == 0.0 && layer.frozen_water_m == 0.0));
        fs::remove_dir_all(temp_run_dir).expect("remove owned fixture copy");
    }

    #[test]
    fn native_forest_yaml_builder_binds_same_day_canopy_litter_and_et_seed() {
        let _execution_guard = runner_execution_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let temp_run_dir = native_forest_builder_fixture_dir();

        let direct_request = HillslopeRunRequest {
            run_dir: temp_run_dir.clone(),
            run_file: PathBuf::from("case.run"),
            output_dir: temp_run_dir.join("builder-output"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let direct_inputs = Box::leak(Box::new(load_hillslope_run_inputs(&direct_request).expect("native inputs")));
        let direct_targets = resolve_hillslope_output_targets(&direct_inputs.runfile).expect("native targets");
        let direct_sidecars = Box::leak(Box::new(resolve_hillslope_sidecars(&direct_request, direct_inputs, &direct_targets).expect("native sidecars")));
        let direct_setup = build_static_hillslope_runtime_setup(&direct_request, direct_inputs, direct_sidecars, HillslopeRuntimeSelection::DirectProductionExecutor).expect("native setup");
        let HillslopeClimateExecutionState { per_ofe_lane_areas_m2, per_ofe_runoff_publication_geometries, lane_context, climate_span } = direct_setup.execution_state;
        let direct_climate = Box::leak(Box::new(build_hillslope_climate_runtime_request(&direct_inputs.climate).expect("native climate")));
        let direct_span = Box::leak(Box::new(climate_span));
        let direct_seed = DirectProductionSeedAuthority::from_typed_inputs(direct_climate, direct_inputs, direct_sidecars, per_ofe_lane_areas_m2.len(), lane_context.lane).expect("native seed");
        let direct_frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: direct_targets.output_hillslope_id,
            lane_areas_m2: &per_ofe_lane_areas_m2,
            runoff_publication_geometries: &per_ofe_runoff_publication_geometries,
            day_count: 2,
            seed_authority: &direct_seed,
        })
        .expect("native frame");
        let initial_biology = direct_frame.native_initial_biology_receipt(0).expect("actual management producer retains initial biology custody");
        assert_eq!(initial_biology.run_id(), Some(direct_frame.identity.run_id));
        assert_eq!(initial_biology.lane_index(), Some(0));
        assert_eq!(initial_biology.management_ofe_index(), 1);
        assert!(initial_biology.is_inidat_cold_start());
        assert_eq!(initial_biology.water_stress().to_bits(), 1.0_f64.to_bits());
        assert_eq!(initial_biology.state(), direct_frame.lanes[0].plant_growth_state.as_ref());
        let unbound = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&direct_inputs.management, 1).expect("validated management source");
        let unbound_identity_is_panic_free = std::panic::catch_unwind(|| unbound.run_id()).is_ok();
        assert!(openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&direct_inputs.management, 0,).is_err(), "OFE zero is outside parsed-management coordinates");
        assert!(openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&direct_inputs.management, direct_inputs.management.topology_count + 1,).is_err(), "out-of-range OFE must not relabel a primary projection");
        let multiofe_management_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/erosion_multi_ofe_p102/p102.man");
        let multiofe_management_source = fs::read_to_string(&multiofe_management_path).expect("existing multi-OFE management fixture");
        let multiofe_management = openwepp_input_contract::parsers::management::parse_management_from_str(&multiofe_management_source, openwepp_input_contract::parsers::management::ParseMode::Strict).expect("existing multi-OFE management fixture parses");
        let distinct_management_source = multiofe_management_source.replacen("description 1", "description 1 (same datver, distinct documented source)", 1);
        let same_index_different_payload = openwepp_input_contract::parsers::management::parse_management_from_str(&distinct_management_source, openwepp_input_contract::parsers::management::ParseMode::Strict).expect("same-datver management with a distinct documented payload parses");
        assert_eq!(multiofe_management.datver, same_index_different_payload.datver);
        let parsed_payloads_differ = multiofe_management != same_index_different_payload;
        let distinct = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&same_index_different_payload, 1).expect("independently validated same-index management payload");
        let same_index_payload_identity_is_distinct = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&multiofe_management, 1).expect("first parsed management receipt") != distinct;
        let mut transplant_lane_zero = DirectLaneConstructorInputs::from_topology(0, 2, 1).expect("lane zero constructor");
        transplant_lane_zero.area_m2 = 1.0;
        let mut transplant_lane_one = DirectLaneConstructorInputs::from_topology(1, 2, 1).expect("lane one constructor");
        transplant_lane_one.area_m2 = 1.0;
        *transplant_lane_one.plant_growth_state = *initial_biology.state();
        transplant_lane_one.plant_water_stress = initial_biology.water_stress();
        let bound_receipt_transplant_is_rejected = DirectRunFrame::from_constructor_inputs_with_native_initial_biology(DirectRunConstructorInputs::new(DirectRunIdentity::new(direct_frame.identity.run_id, 9_991, 2, 1).expect("transplant identity"), vec![transplant_lane_zero, transplant_lane_one]), vec![None, Some(initial_biology.clone())]).is_err();
        let mut same_binding_lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("same binding constructor");
        same_binding_lane.area_m2 = 1.0;
        *same_binding_lane.plant_growth_state = *initial_biology.state();
        same_binding_lane.plant_water_stress = initial_biology.water_stress();
        let already_bound_same_coordinate_is_rejected = DirectRunFrame::from_constructor_inputs_with_native_initial_biology(DirectRunConstructorInputs::new(DirectRunIdentity::new(direct_frame.identity.run_id, 9_993, 1, 1).expect("same binding identity"), vec![same_binding_lane]), vec![Some(initial_biology.clone())]).is_err();
        let mut tampered_lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("tamper constructor");
        tampered_lane.area_m2 = 1.0;
        *tampered_lane.plant_growth_state = *unbound.state();
        tampered_lane.plant_growth_state.sumgdd += 1.0;
        tampered_lane.plant_water_stress = unbound.water_stress();
        let receipt_state_tamper_is_rejected = DirectRunFrame::from_constructor_inputs_with_native_initial_biology(DirectRunConstructorInputs::new(DirectRunIdentity::new(direct_frame.identity.run_id, 9_992, 1, 1).expect("tamper identity"), vec![tampered_lane]), vec![Some(unbound.clone())]).is_err();
        assert!(
            parsed_payloads_differ && same_index_payload_identity_is_distinct && unbound_identity_is_panic_free && bound_receipt_transplant_is_rejected && already_bound_same_coordinate_is_rejected && receipt_state_tamper_is_rejected,
            "origin custody controls: parsed_payloads_differ={parsed_payloads_differ}, \
             payload_identity={same_index_payload_identity_is_distinct}, \
             unbound_identity_is_panic_free={unbound_identity_is_panic_free}, \
             bound_receipt_transplant_is_rejected={bound_receipt_transplant_is_rejected}, \
             already_bound_same_coordinate_is_rejected={already_bound_same_coordinate_is_rejected}, \
             receipt_state_tamper_is_rejected={receipt_state_tamper_is_rejected}",
        );
        let pre_growth_surface = *direct_frame.lanes[0].plant_growth_state;
        let direct_builder = DirectProductionDayInputBuilder::new(direct_climate, direct_span, &direct_seed).expect("native builder");

        reset_native_canopy_runtime_traces();
        let direct_day = direct_builder.build(&direct_frame, 0, 0).expect("native builder day");
        let traces = native_canopy_builder_traces().lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        assert_eq!(traces.len(), 1, "one native realization per builder day");
        let trace = traces[0];
        let direct_et = direct_day.evapotranspiration_compute_inputs.expect("native ET");
        assert_eq!(direct_day.annual_growth_inputs.expect("native annual handoff").et_demand_m.to_bits(), direct_et.et_demand_m.to_bits(), "native annual handoff must retain the finalized same-day seed");
        assert_eq!(direct_day.perennial_growth_inputs.expect("native perennial handoff").et_demand_m.to_bits(), direct_et.et_demand_m.to_bits(), "native perennial handoff must retain the finalized same-day seed");
        let decomposition = direct_day.decomposition_inputs.expect("native decomposition");
        let residue_partition = direct_day.residue_partition_inputs.expect("native residue partition");
        let decomposed = decomposition.compute_state().expect("native decomposition state");

        let expected_litter = trace.canopy.leaf_off_litter_kg_m2 + trace.needle_litter_input_kg_m2.expect("complete needle litter") + trace.fine_woody_litter_input_kg_m2.expect("complete fine woody litter");
        assert_eq!(decomposition.surface_litter_input_kg_m2.to_bits(), expected_litter.to_bits());
        let final_cv = residue_partition.standing_residue_kg_m2 + residue_partition.rescov_interrill_weight * decomposed.interrill_ground_residue_kg_m2 + (1.0 - residue_partition.rescov_interrill_weight) * decomposed.rill_ground_residue_kg_m2;
        assert!((direct_et.residue_mass_kg_m2 - final_cv).abs() <= 1.0e-12);

        let (calendar, _year, forcing) = direct_builder.climate_day_for_build(0).expect("native forcing");

        let (expected_same_day, same_day_etks, same_day_etks_unity_branch) = reconstruct_native_pmet_plant_demand(&direct_builder, &direct_frame, &forcing, &calendar, direct_et.residue_interception_m, (trace.canopy.leaf_area_index, direct_et.root_depth_m));
        assert!(same_day_etks_unity_branch);
        assert_eq!(same_day_etks.to_bits(), 1.0_f64.to_bits());
        let (prior_surface_seed, _prior_etks, _prior_etks_unity_branch) = reconstruct_native_pmet_plant_demand(&direct_builder, &direct_frame, &forcing, &calendar, direct_et.residue_interception_m, (pre_growth_surface.leaf_area_index, pre_growth_surface.root_depth_m));
        assert!((direct_et.et_demand_m - expected_same_day).abs() <= 1.0e-12, "native actual={} expected={} cv={} same_day_lai={} pmet={:?}", direct_et.et_demand_m, expected_same_day, final_cv, trace.canopy.leaf_area_index, direct_et.pmet);
        assert!((direct_et.et_demand_m - prior_surface_seed).abs() > 1.0e-9);
        assert!((trace.canopy.leaf_area_index - pre_growth_surface.leaf_area_index).abs() > 1.0e-12);
        let _ = fs::remove_dir_all(temp_run_dir);
    }

    #[test]
    fn native_initial_biology_uses_local_lane_state_and_global_management_ofe() {
        let request = HillslopeRunRequest {
            run_dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/erosion_multi_ofe_p102"),
            run_file: PathBuf::from("p102.run"),
            output_dir: PathBuf::from("native-initial-biology-not-executed"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: true,
            manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("existing multi-OFE input");
        assert_eq!(inputs.management.topology_count, 2);
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("multi-OFE targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("multi-OFE sidecars");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("multi-OFE climate request");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(&climate, &inputs, &sidecars, 2, ExecutionLane::Daily).expect("multi-OFE typed seed");
        let second = &seed.lanes[1].constructor;
        let receipt = &second.native_initial_biology;
        assert_eq!(receipt.management_ofe_index(), 2);
        assert_eq!(receipt.state(), &second.plant_growth_state);
        assert_eq!(receipt.water_stress().to_bits(), second.plant_water_stress.to_bits());
    }

    #[test]
    fn native_initial_biology_rejects_a_real_foreign_ofe_state() {
        let management_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/erosion_multi_ofe_p102/p102.man");
        let mut management_source = fs::read_to_string(management_path).expect("existing multi-OFE management fixture");
        let initial_line = "1.10000 0.90000 330 1000 0.00000 1.00000";
        let first = management_source.find(initial_line).expect("first parsed initial-condition line");
        let second = first + initial_line.len() + management_source[first + initial_line.len()..].find(initial_line).expect("second parsed initial-condition line");
        management_source.replace_range(second..second + initial_line.len(), "1.10000 0.20000 330 1000 0.00000 1.00000");
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(&management_source, openwepp_input_contract::parsers::management::ParseMode::Strict).expect("modified actual multi-OFE source remains valid");
        let first_receipt = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&management, 1).expect("first OFE receipt");
        let second_receipt = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&management, 2).expect("second OFE receipt");
        assert_ne!(first_receipt.state(), second_receipt.state());
        assert_eq!(second_receipt.state().canopy_cover_fraction.to_bits(), 0.2_f64.to_bits());
        let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("foreign-state constructor");
        lane.area_m2 = 1.0;
        *lane.plant_growth_state = *second_receipt.state();
        lane.plant_water_stress = second_receipt.water_stress();
        assert!(
            DirectRunFrame::from_constructor_inputs_with_native_initial_biology(DirectRunConstructorInputs::new(DirectRunIdentity::new(9_994, 9_994, 1, 1).expect("foreign-state identity"), vec![lane],), vec![Some(first_receipt)]).is_err(),
            "a selected OFE state cannot be admitted under another OFE's source receipt",
        );
    }

    #[test]
    fn native_initial_biology_rejects_equal_state_receipt_on_wrong_ofe_without_audit_mutation() {
        let management_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/erosion_multi_ofe_p102/p102.man");
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(&fs::read_to_string(management_path).expect("existing multi-OFE management fixture"), openwepp_input_contract::parsers::management::ParseMode::Strict).expect("existing multi-OFE source parses");
        let receipt = openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(&management, 1).expect("first OFE receipt");
        let mut first = DirectLaneConstructorInputs::from_topology(0, 2, 1).expect("first lane constructor");
        first.area_m2 = 1.0;
        let mut second = DirectLaneConstructorInputs::from_topology(1, 2, 1).expect("second lane constructor");
        second.area_m2 = 1.0;
        *second.plant_growth_state = *receipt.state();
        second.plant_water_stress = receipt.water_stress();
        reset_direct_runtime_audit_counters();
        let before = direct_runtime_audit_snapshot();
        let rejected = DirectRunFrame::from_constructor_inputs_with_native_initial_biology(DirectRunConstructorInputs::new(DirectRunIdentity::new(9_995, 9_995, 2, 1).expect("two-OFE identity"), vec![first, second]), vec![None, Some(receipt)]).is_err();
        let after = direct_runtime_audit_snapshot();
        assert!(rejected && after.run_frame_constructions == before.run_frame_constructions, "equal-state wrong-OFE receipt must reject before auditing: rejected={rejected}, before={}, after={}", before.run_frame_constructions, after.run_frame_constructions);
    }

    #[test]
    fn selected_management_ofe_rejects_missing_or_overflowed_rotation_slots() {
        let management_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/erosion_multi_ofe_p102/p102.man");
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(&fs::read_to_string(management_path).expect("existing multi-OFE management fixture"), openwepp_input_contract::parsers::management::ParseMode::Strict).expect("existing multi-OFE source parses");
        let mut missing_slot = management.clone();
        let selected_slot = missing_slot
            .schedule
            .slots
            .iter()
            .position(|slot| slot.ofe_index == 0)
            .expect("first OFE owns a schedule slot");
        missing_slot.schedule.slots.remove(selected_slot);
        let mut overflow = management;
        overflow.schedule.rotation_repeats = usize::MAX;
        overflow.schedule.rotation_years = 2;
        assert!(openwepp_hillslope_orchestrator::runtime_inputs::select_management_ofe(&missing_slot, 1,).is_err() && openwepp_hillslope_orchestrator::runtime_inputs::select_management_ofe(&overflow, 1,).is_err(), "shared OFE selection must retain source slot cardinality and overflow guards");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn native_forest_yaml_executes_through_the_direct_production_consumer() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let temp_run_dir = native_forest_builder_fixture_dir();

        let research_trace_path = temp_run_dir.join("canopy-research.jsonl");
        set_canopy_research_trace_test_config(Some(CanopyResearchTraceConfig {
            path: research_trace_path.clone().into_os_string(),
            site_id: "test_site".to_string(),
            arm_id: "native_forest".to_string(),
        }));
        reset_direct_runtime_audit_counters();
        reset_native_canopy_runtime_traces();
        let report = execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: temp_run_dir.clone(),
                run_file: PathBuf::from("case.run"),
                output_dir: temp_run_dir.join("output"),
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery: false,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            HillslopeRuntimeSelectionPolicy::default(),
        )
        .expect("native GSI forest should execute through direct production");
        set_canopy_research_trace_test_config(None);

        assert!(report.output_pass.is_file());
        if let Ok(directory) = std::env::var("OPENWEPP_ROUTING_RAW_CAPTURE_DIR")
            .or_else(|_| std::env::var("NEXTEST_OPENWEPP_ROUTING_RAW_CAPTURE_DIR")) {
            let output_dir = temp_run_dir.join("output");
            let provenance = fs::read_dir(&output_dir)
                .expect("read native production output")
                .map(|entry| entry.expect("native output entry").path())
                .find(|path| path.to_string_lossy().ends_with(".water-balance-provenance.jsonl"))
                .expect("native production water-balance provenance");
            let bytes = fs::read(provenance).expect("read native production provenance bytes");
            fs::create_dir_all(&directory).expect("create opt-in routing capture directory");
            let mut capture = OpenOptions::new().write(true).create_new(true)
                .open(Path::new(&directory).join("native-forest-production.water-balance-provenance.jsonl"))
                .expect("exclusive native provenance capture");
            capture.write_all(&bytes).expect("copy native provenance bytes");
        }
        let research_text = fs::read_to_string(&research_trace_path)
            .expect("enabled research trace must exercise the actual JSONL writer");
        let first_research: serde_json::Value = serde_json::from_str(
            research_text
                .lines()
                .next()
                .expect("enabled research trace must contain a daily record"),
        )
        .expect("research trace must be valid JSON");
        assert_eq!(
            first_research.pointer("/schema").and_then(serde_json::Value::as_str),
            Some("openwepp-canopy-research-daily-v1")
        );
        assert_eq!(
            first_research.pointer("/site_id").and_then(serde_json::Value::as_str),
            Some("test_site")
        );
        assert_eq!(
            first_research.pointer("/arm_id").and_then(serde_json::Value::as_str),
            Some("native_forest")
        );
        assert_eq!(
            first_research
                .pointer("/residue/needle_litter_status")
                .and_then(serde_json::Value::as_str),
            Some("complete")
        );
        assert_eq!(
            first_research
                .pointer("/residue/needle_litter_source_mode")
                .and_then(serde_json::Value::as_str),
            Some("prescribed_scenario")
        );
        assert_eq!(
            first_research
                .pointer("/residue/fine_woody_litter_status")
                .and_then(serde_json::Value::as_str),
            Some("complete")
        );
        let research_number = |path: &str| {
            first_research
                .pointer(path)
                .and_then(serde_json::Value::as_f64)
                .unwrap_or_else(|| panic!("research trace must expose numeric {path}"))
        };
        assert_eq!(
            research_number("/residue/needle_litter_input_kg_m2").to_bits(),
            0.002_f64.to_bits()
        );
        assert_eq!(
            research_number("/residue/fine_woody_litter_input_kg_m2").to_bits(),
            0.003_f64.to_bits()
        );
        let total_litter = research_number("/residue/total_litter_input_kg_m2");
        let reconstructed_sources =
            research_number("/residue/leaf_litter_input_kg_m2") + 0.002 + 0.003;
        assert!((total_litter - reconstructed_sources).abs() <= 1.0e-15);
        let decay = research_number("/residue/surface_decay_factor");
        for (before, after) in [
            (
                "/residue/surface_residue_before_kg_m2",
                "/residue/surface_residue_after_kg_m2",
            ),
            (
                "/residue/interrill_ground_residue_before_kg_m2",
                "/residue/interrill_ground_residue_after_kg_m2",
            ),
            (
                "/residue/rill_ground_residue_before_kg_m2",
                "/residue/rill_ground_residue_after_kg_m2",
            ),
        ] {
            let independently_reconstructed = (research_number(before) + total_litter) * decay;
            assert!(
                (research_number(after) - independently_reconstructed).abs() <= 1.0e-12,
                "{after} must consume the same independently reconstructed daily source"
            );
        }
        let interrill_mass =
            research_number("/residue/interrill_ground_residue_after_kg_m2");
        let rill_mass = research_number("/residue/rill_ground_residue_after_kg_m2");
        let weight = research_number("/residue/rescov_interrill_weight");
        let cover_factor = research_number("/residue/residue_cover_factor_m2_kg");
        let expected_interrill_cover = (1.0 - (-cover_factor * interrill_mass).exp()).min(0.999);
        let expected_rill_cover = (1.0 - (-cover_factor * rill_mass).exp()).min(0.999);
        let expected_weighted_mass = weight * interrill_mass + (1.0 - weight) * rill_mass;
        let expected_composite_cover =
            weight * expected_interrill_cover + (1.0 - weight) * expected_rill_cover;
        for (label, actual, expected) in [
            (
                "interrill cover reconstruction",
                research_number("/residue/interrill_cover_fraction"),
                expected_interrill_cover,
            ),
            (
                "rill cover reconstruction",
                research_number("/residue/rill_cover_fraction"),
                expected_rill_cover,
            ),
            (
                "weighted ground-mass reconstruction",
                research_number("/residue/weighted_ground_residue_after_kg_m2"),
                expected_weighted_mass,
            ),
            (
                "composite cover reconstruction",
                research_number("/residue/composite_cover_fraction"),
                expected_composite_cover,
            ),
            (
                "residue-depth conversion",
                research_number("/residue/residue_depth_m"),
                research_number("/residue/surface_residue_after_kg_m2")
                    * research_number("/residue/residue_depth_conversion_m_per_kg_m2"),
            ),
        ] {
            assert!(
                (actual - expected).abs() <= 1.0e-12,
                "{label}: expected {expected:.17}, observed {actual:.17}"
            );
        }
        assert_eq!(
            first_research.pointer("/consumers/erosion_interrill_cover_fraction"),
            first_research.pointer("/residue/interrill_cover_fraction")
        );
        assert_eq!(
            first_research.pointer("/consumers/erosion_rill_cover_fraction"),
            first_research.pointer("/residue/rill_cover_fraction")
        );
        assert_eq!(
            first_research.pointer("/canopy/total_foliar_biomass_kg_m2"),
            first_research.pointer("/consumers/growth_live_foliar_biomass_kg_m2")
        );
        assert_eq!(
            first_research.pointer("/canopy/leaf_off_transfer_kg_m2"),
            first_research.pointer("/residue/leaf_litter_input_kg_m2")
        );
        let manifest = read_manifest_json(&report);
        assert_eq!(
            manifest
                .pointer("/runtime_selection/selected")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-executor")
        );

        let traces = take_native_canopy_consumer_traces();
        assert!(
            !traces.is_empty(),
            "the real direct run must produce native canopy consumer traces"
        );
        let assert_close = |label: &str, actual: f64, expected: f64| {
            assert!(
                (actual - expected).abs() <= 1.0e-12,
                "{label}: expected {expected:.17}, observed {actual:.17}"
            );
        };
        let first = traces[0];
        assert_eq!(first.builder.needle_litter_status, "complete");
        assert_eq!(first.builder.needle_litter_source_mode, "prescribed_scenario");
        assert_eq!(first.builder.fine_woody_litter_status, "complete");
        assert_eq!(
            first.builder.fine_woody_litter_source_mode,
            "prescribed_scenario"
        );
        assert_close(
            "cold-start leaf-on allocation",
            first.builder.canopy.leaf_on_allocation_kg_m2,
            0.0,
        );
        assert_close(
            "cold-start leaf-off litter",
            first.builder.canopy.leaf_off_litter_kg_m2,
            0.0,
        );

        let mut observed_erosion_consumer = false;
        let mut observed_leaf_off_frost_consumer = false;
        for trace in &traces {
            let canopy = trace.builder.canopy;
            assert_close(
                "growth live foliar biomass",
                trace.growth_state_after.live_biomass_kg_m2,
                canopy.live_foliar_biomass_kg_m2,
            );
            assert_close(
                "growth interception biomass",
                trace.growth_state_after.interception_live_biomass_kg_m2,
                canopy.live_foliar_biomass_kg_m2,
            );
            assert_close(
                "growth leaf area index",
                trace.growth_state_after.leaf_area_index,
                canopy.leaf_area_index,
            );
            assert_close(
                "growth canopy cover",
                trace.growth_state_after.canopy_cover_fraction,
                canopy.canopy_cover_fraction,
            );
            let total_aboveground_biomass_kg_m2 =
                canopy.live_foliar_biomass_kg_m2 + canopy.structural_biomass_kg_m2;
            assert!(total_aboveground_biomass_kg_m2.is_finite());
            let expected_canopy_height_m =
                (1.0 - (-3.0 * total_aboveground_biomass_kg_m2).exp()) * 0.2;
            assert!(expected_canopy_height_m.is_finite());
            assert_close(
                "growth canopy height",
                trace.growth_state_after.canopy_height_m,
                expected_canopy_height_m,
            );
            assert_close(
                "snow canopy argument",
                trace.builder.snow_canopy_cover_fraction,
                canopy.canopy_cover_fraction,
            );
            assert_close(
                "WB15 canopy argument",
                trace.builder.interception_inputs.canopy_cover_fraction,
                canopy.canopy_cover_fraction,
            );
            assert_close(
                "WB15 leaf-area argument",
                trace.builder.interception_inputs.leaf_area_index,
                canopy.leaf_area_index,
            );
            assert_close(
                "WB15 foliar-biomass argument",
                trace
                    .builder
                    .interception_inputs
                    .interception_live_biomass_kg_m2,
                canopy.live_foliar_biomass_kg_m2,
            );
            let independently_computed_interception =
                compute_direct_canopy_interception(trace.builder.interception_inputs)
                    .expect("the traced WB15 inputs must independently recompute");
            assert_close(
                "WB15 independently reconstructed interception",
                trace.interception_m,
                independently_computed_interception.interception_m,
            );
            assert_close(
                "WB15 builder/executor interception",
                trace.interception_m,
                trace.builder.interception_state.interception_m,
            );
            assert_close(
                "ET leaf area index",
                trace.et_leaf_area_index,
                canopy.leaf_area_index,
            );
            assert_close(
                "ET canopy cover",
                trace.et_canopy_cover_fraction,
                canopy.canopy_cover_fraction,
            );
            assert_close(
                "ET canopy height",
                trace.et_canopy_height_m,
                expected_canopy_height_m,
            );
            assert_close(
                "Lane D shadow canopy height",
                trace.laned_shadow_canopy_height_m_consumed,
                expected_canopy_height_m,
            );
            if let Some(laned_active_height_m) = trace.laned_active_canopy_height_m_consumed {
                assert_close(
                    "Lane D active canopy height",
                    laned_active_height_m,
                    expected_canopy_height_m,
                );
                assert_close(
                    "Lane D active/shadow canopy height",
                    laned_active_height_m,
                    trace.laned_shadow_canopy_height_m_consumed,
                );
            }
            assert_close(
                "three-source litter decomposition handoff",
                trace.decomposition_litter_kg_m2,
                canopy.leaf_off_litter_kg_m2
                    + trace
                        .builder
                        .needle_litter_input_kg_m2
                        .expect("complete needle forcing publishes a number")
                    + trace
                        .builder
                        .fine_woody_litter_input_kg_m2
                        .expect("complete fine-woody forcing publishes a number"),
            );
            assert_close(
                "surface residue consumer",
                trace.decomposition_surface_residue_kg_m2,
                trace.builder.projected_surface_residue_kg_m2,
            );
            assert_close(
                "residue depth consumer",
                trace.decomposition_residue_depth_m,
                trace.builder.projected_residue_depth_m,
            );
            if let Some(frost_residue_depth_m) = trace.builder.frost_residue_depth_m {
                let consumed = trace
                    .frost_residue_depth_m_consumed
                    .expect("the real frost span must consume the traced thermal inputs");
                let canopy_height_consumed = trace
                    .frost_canopy_height_m_consumed
                    .expect("the real frost span must consume dynamic canopy height");
                assert_close(
                    "frost thermal residue depth",
                    consumed,
                    trace.builder.projected_residue_depth_m,
                );
                assert_close(
                    "frost builder/consumer residue depth",
                    consumed,
                    frost_residue_depth_m,
                );
                assert_close(
                    "frost dynamic canopy height",
                    canopy_height_consumed,
                    expected_canopy_height_m,
                );
                assert_close(
                    "frost builder/consumer canopy height",
                    canopy_height_consumed,
                    trace
                        .builder
                        .frost_canopy_height_m
                        .expect("active frost builder must expose canopy height"),
                );
                if canopy.leaf_off_litter_kg_m2 > 1.0e-12 {
                    observed_leaf_off_frost_consumer = true;
                }
            }
            if let Some(erosion_canopy_cover_fraction) = trace.erosion_canopy_cover_fraction {
                observed_erosion_consumer = true;
                assert_close(
                    "erosion canopy cover",
                    erosion_canopy_cover_fraction,
                    canopy.canopy_cover_fraction,
                );
                assert_close(
                    "erosion canopy height",
                    trace
                        .erosion_canopy_height_m
                        .expect("active erosion must consume post-growth canopy height"),
                    expected_canopy_height_m,
                );
            }
        }
        assert!(
            observed_erosion_consumer,
            "the real direct run must exercise the active erosion canopy consumer"
        );
        assert!(
            observed_leaf_off_frost_consumer,
            "the nonzero leaf-off day must reach the active frost residue-depth consumer"
        );
        assert!(
            traces
                .iter()
                .any(|trace| trace.builder.canopy.leaf_off_litter_kg_m2 > 1.0e-12),
            "the real direct run must exercise a nonzero leaf-off residue handoff"
        );

        let management_source = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../tests/fixtures/infile/management/canonical_forest_nonzero_ow_lanuse_1.man.yaml",
        );
        fs::copy(&management_source, temp_run_dir.join("case.man.yaml"))
            .expect("unrepresented-source management should restore");
        let incomplete_trace_path = temp_run_dir.join("canopy-research-incomplete.jsonl");
        set_canopy_research_trace_test_config(Some(CanopyResearchTraceConfig {
            path: incomplete_trace_path.clone().into_os_string(),
            site_id: "test_site".to_string(),
            arm_id: "native_forest_incomplete_sources".to_string(),
        }));
        execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: temp_run_dir.clone(),
                run_file: PathBuf::from("case.run"),
                output_dir: temp_run_dir.join("output-incomplete"),
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery: false,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            HillslopeRuntimeSelectionPolicy::default(),
        )
        .expect("explicit unrepresented litter sources should remain executable and disclosed");
        set_canopy_research_trace_test_config(None);
        let incomplete_text =
            fs::read_to_string(incomplete_trace_path).expect("incomplete trace should exist");
        let incomplete: serde_json::Value = serde_json::from_str(
            incomplete_text
                .lines()
                .next()
                .expect("incomplete trace should contain a record"),
        )
        .expect("incomplete trace should be JSON");
        for tissue in ["needle", "fine_woody"] {
            assert_eq!(
                incomplete
                    .pointer(&format!("/residue/{tissue}_litter_status"))
                    .and_then(serde_json::Value::as_str),
                Some("not_represented")
            );
            assert_eq!(
                incomplete.pointer(&format!("/residue/{tissue}_litter_input_kg_m2")),
                Some(&serde_json::Value::Null),
                "unrepresented tissue must not publish a numeric zero"
            );
        }
        assert_eq!(
            incomplete
                .pointer("/residue/source_completeness")
                .and_then(serde_json::Value::as_str),
            Some("incomplete")
        );

        install_authenticated_litter_forcing(&temp_run_dir);
        let boundary_path = temp_run_dir.join("case.man.yaml");
        let boundary = fs::read_to_string(&boundary_path)
            .expect("authenticated boundary management should read")
            .replace("support_end: \"2000-01-02\"", "support_end: \"2000-01-01\"")
            .replace(
                "ca265fed6835ac2edd0ef88dcf306999820cf8ffbaec83c6da7428a71c5b1e1a",
                "3143a1e140f0e45046aad80cbd94c54dafa60699a20504052d1d0c33514d6b73",
            )
            .replace(
                "b3a5cef1814e4b2729e7e2ee534f2144b50dce03504e973d080830fdfd1ce23c",
                "3ec7442078217509fa5c91642dc6f874456c16bc324592215bd678ab848bbc47",
            );
        fs::write(&boundary_path, boundary).expect("narrow support management should write");
        fs::write(
            temp_run_dir.join("needle.csv"),
            "date,deposited_kg_m2\n2000-01-01,0.002\n",
        )
        .expect("narrow needle forcing should write");
        fs::write(
            temp_run_dir.join("fine-woody.csv"),
            "date,deposited_kg_m2\n2000-01-01,0.003\n",
        )
        .expect("narrow fine-woody forcing should write");
        let outside_error = execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: temp_run_dir.clone(),
                run_file: PathBuf::from("case.run"),
                output_dir: temp_run_dir.join("output-outside-support"),
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery: false,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            HillslopeRuntimeSelectionPolicy::default(),
        )
        .expect_err("runtime access outside authenticated support must fail");
        assert!(outside_error.to_string().contains("outside authenticated support"));
    }

    fn r5c_day_span_run_count() -> u64 {
        22
    }

    fn r5c_day_phase_entry_count() -> u64 {
        (DIRECT_R5B_NORMALIZATION_PHASE_SPAN_COUNT
            + DIRECT_R5B_STORAGE_BOUNDS_PHASE_SPAN_COUNT
            + DIRECT_R5C_DECOMPOSITION_PHASE_SPAN_COUNT
            + DIRECT_R5C_RESIDUE_PARTITION_PHASE_SPAN_COUNT
            + DIRECT_R5D_ANNUAL_GROWTH_PHASE_SPAN_COUNT
            + DIRECT_R5D_PERENNIAL_GROWTH_PHASE_SPAN_COUNT
            + DIRECT_R4A_PHASE_SPAN_COUNT
            + 3
            + DIRECT_R4B_PHASE_SPAN_COUNT
            + DIRECT_R4C_PHASE_SPAN_COUNT
            + DIRECT_R4G_PHASE_SPAN_COUNT
            + DIRECT_R4I_PHASE_SPAN_COUNT
            + DIRECT_R4J_PHASE_SPAN_COUNT
            + DIRECT_R4K_PHASE_SPAN_COUNT
            + DIRECT_R4L_PHASE_SPAN_COUNT
            + DIRECT_R4M_PHASE_SPAN_COUNT
            + DIRECT_R4N_PHASE_SPAN_COUNT
            + DIRECT_R4O_PHASE_SPAN_COUNT
            + DIRECT_R4PQZ_PHASE_SPAN_COUNT
            + 3
            + DIRECT_R3B_PHASE_SPAN_COUNT) as u64
    }

    #[test]
    fn r7e_default_candidate_uses_direct_production_manifest() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (report, _temp_run_dir) = execute_fixture_run_with_runtime_policy_unlocked(
            "r7e_default_candidate_direct_default",
            HillslopeRuntimeSelectionPolicy::default(),
        );

        assert!(report.output_pass.is_file());
        assert!(report.output_loss.is_file());
        let manifest_json = read_manifest_json(&report);
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/requested")
                .and_then(serde_json::Value::as_str),
            Some("default-candidate")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/selected")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-executor")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/default_activation_gate")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-candidate")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/output_policy")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-executor/direct-publication-frame")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/compatibility_rollback_available")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/rollback_runtime")
                .and_then(serde_json::Value::as_str),
            Some("none")
        );
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/scheduler_kernel_executed")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert!(
            manifest_json
                .pointer("/runtime_selection/fallback_reason")
                .is_none_or(serde_json::Value::is_null),
            "default direct production should not report a fallback reason"
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/compatibility_edge_invocations",
            0,
        );
    }

    #[test]
    fn r7e_default_candidate_activation_selects_direct_runtime_manifest() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (report, _temp_run_dir) = execute_fixture_run_with_runtime_policy_unlocked(
            "r7e_default_candidate_activation",
            HillslopeRuntimeSelectionPolicy::new(
                HillslopeRuntimeSelection::DefaultCandidate,
                HillslopeDefaultRuntimeActivation::DirectProductionCandidate,
            ),
        );

        assert!(report.output_pass.is_file());
        assert!(report.output_loss.is_file());
        let manifest_json = read_manifest_json(&report);
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/requested")
                .and_then(serde_json::Value::as_str),
            Some("default-candidate")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/selected")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-executor")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/default_activation_gate")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-candidate")
        );
        assert!(
            manifest_json
                .pointer("/runtime_selection/fallback_reason")
                .is_none_or(serde_json::Value::is_null),
            "activated default candidate should not report a fallback reason"
        );
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/scheduler_kernel_executed")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/compatibility_edge_invocations",
            0,
        );
    }

    #[test]
    fn r7e_default_candidate_legacy_sidecar_discovery_uses_direct_manifest() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (report, _temp_run_dir) =
            execute_fixture_run_with_runtime_policy_and_legacy_discovery_unlocked(
                "r7e_default_candidate_legacy_sidecar_discovery_direct",
                HillslopeRuntimeSelectionPolicy::new(
                    HillslopeRuntimeSelection::DefaultCandidate,
                    HillslopeDefaultRuntimeActivation::DirectProductionCandidate,
                ),
                true,
            );

        assert!(report.output_pass.is_file());
        assert!(report.output_loss.is_file());
        let manifest_json = read_manifest_json(&report);
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/requested")
                .and_then(serde_json::Value::as_str),
            Some("default-candidate")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/selected")
                .and_then(serde_json::Value::as_str),
            Some("direct-production-executor")
        );
        assert_eq!(
            manifest_json
                .pointer("/runtime_selection/selection_reason")
                .and_then(serde_json::Value::as_str),
            Some("default-candidate-direct-production-single-authority")
        );
        assert!(
            manifest_json
                .pointer("/runtime_selection/fallback_reason")
                .is_none_or(serde_json::Value::is_null),
            "legacy sidecar discovery direct default must not report a fallback reason"
        );
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/scheduler_kernel_executed")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/compatibility_edge_invocations",
            0,
        );
    }

    #[test]
    fn r7e_runtime_selection_policy_resolves_only_direct_modes() {
        let default_activated = HillslopeRuntimeSelectionPolicy::default().resolve();
        assert_eq!(
            default_activated.requested(),
            HillslopeRuntimeSelection::DefaultCandidate
        );
        assert_eq!(
            default_activated.selected(),
            HillslopeRuntimeSelection::DirectProductionExecutor
        );
        assert_eq!(
            default_activated.default_activation(),
            HillslopeDefaultRuntimeActivation::DirectProductionCandidate
        );
        assert_eq!(default_activated.fallback_reason(), None);

        let explicit_direct = HillslopeRuntimeSelectionPolicy::new(
            HillslopeRuntimeSelection::DirectProductionExecutor,
            HillslopeDefaultRuntimeActivation::DirectProductionCandidate,
        )
        .resolve();
        assert_eq!(
            explicit_direct.selection_reason(),
            "explicit-direct-production"
        );
        assert_eq!(
            explicit_direct.selected(),
            HillslopeRuntimeSelection::DirectProductionExecutor
        );
    }

    #[test]
    fn r7c_direct_production_executor_reports_no_day_input_compatibility_edges() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (report, _temp_run_dir) = execute_fixture_run_with_runtime_selection_unlocked(
            "r7c_direct_production_executor",
            HillslopeRuntimeSelection::DirectProductionExecutor,
        );

        assert!(report.output_pass.is_file());
        assert!(report.output_loss.is_file());
        let manifest_json = read_manifest_json(&report);
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/scheduler_kernel_executed")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/publication_source")
                .and_then(serde_json::Value::as_str),
            Some("direct-publication-frame")
        );
        assert_eq!(
            manifest_json
                .pointer("/execution_provenance/scheduler_status_message_id")
                .and_then(serde_json::Value::as_str),
            Some("R7C-DIRECT-PRODUCTION-EXECUTOR")
        );
        let expected_day_frames = manifest_json
            .pointer("/execution_provenance/climate_day_count")
            .and_then(serde_json::Value::as_u64)
            .expect("R7C fixture manifest must include direct climate day count");
        let expected_phase_spans = 1 + expected_day_frames * r5c_day_span_run_count();
        let expected_phase_entries =
            DIRECT_R3C_PHASE_SPAN_COUNT as u64 + expected_day_frames * r5c_day_phase_entry_count();
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/run_frame_constructions",
            1,
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/executor_constructions",
            1,
        );
        assert_json_i64(&manifest_json, "/direct_runtime_counters/skeleton_runs", 0);
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/publication_capture_runs",
            1,
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/day_frame_constructions",
            i64::try_from(expected_day_frames).expect("fixture day frame count fits i64"),
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/day_frame_commits",
            i64::try_from(expected_day_frames).expect("fixture day frame count fits i64"),
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/phase_span_runs",
            i64::try_from(expected_phase_spans).expect("fixture phase span count fits i64"),
        );
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/direct_phase_entries",
            i64::try_from(expected_phase_entries).expect("fixture phase entry count fits i64"),
        );
        for counter in [
            "/direct_runtime_counters/direct_compute_operations",
            "/direct_runtime_counters/direct_state_mutations",
            "/direct_runtime_counters/downstream_operand_productions",
            "/direct_runtime_counters/shadow_projections",
        ] {
            let value = manifest_json
                .pointer(counter)
                .and_then(serde_json::Value::as_i64)
                .unwrap_or_else(|| panic!("manifest must include {counter}"));
            assert!(
                value > 0,
                "{counter} must be nonzero for R7C direct production"
            );
        }
        assert_json_i64(
            &manifest_json,
            "/direct_runtime_counters/compatibility_edge_invocations",
            0,
        );
    }

    #[test]
    fn r6f_wat_hold_marker_is_reserved_for_exact_producer_gap_fields() {
        let compatibility = r6f_wat_marker_sample_row();
        let mut direct = compatibility.clone();
        direct.wepp_id = 19;
        direct.year = 2026;
        direct.es = 0.0;
        direct.total_soil_water = 0.0;
        direct.soil_water_total = None;
        direct.profile_depth = None;
        direct.profile_porosity_cap = None;
        direct.profile_fc_store = None;
        direct.profile_wp_store = None;

        let reduced_fields = reduced_wat_mismatch_fields(
            std::slice::from_ref(&direct),
            std::slice::from_ref(&compatibility),
        );
        assert_eq!(
            reduced_fields,
            vec![
                "wepp_id",
                "year",
                "Es",
                "Total-Soil",
                "SoilWaterTotal",
                "ProfileDepth",
                "ProfilePorosityCap",
                "ProfileFCStore",
                "ProfileWPStore",
            ]
        );
        assert!(r6f_wat_direct_process_producer_authority_gap(
            &reduced_fields
        ));

        let mut unrelated_direct = direct;
        unrelated_direct.p = 9.5;
        let unrelated_fields = reduced_wat_mismatch_fields(&[unrelated_direct], &[compatibility]);
        assert!(unrelated_fields.contains(&"P"));
        assert!(!r6f_wat_direct_process_producer_authority_gap(
            &unrelated_fields
        ));
    }

    #[test]
    fn r6g_wat_hold_marker_is_reserved_for_exact_pmet_day_state_carry_fields() {
        let compatibility = r6f_wat_marker_sample_row();
        let mut direct = compatibility.clone();
        direct.es = 0.9;
        direct.total_soil_water = 99.9;
        direct.soil_water_total = Some(99.9);

        let reduced_fields = reduced_wat_mismatch_fields(
            std::slice::from_ref(&direct),
            std::slice::from_ref(&compatibility),
        );
        assert_eq!(reduced_fields, vec!["Es", "Total-Soil", "SoilWaterTotal"]);
        assert!(r6g_wat_direct_et_storage_producer_gap(&reduced_fields));
        assert!(!r6g_wat_pmet_day_state_carry_gap(
            std::slice::from_ref(&direct),
            std::slice::from_ref(&compatibility),
            &reduced_fields
        ));

        let mut unrelated_direct = direct;
        unrelated_direct.dp = 2.0;
        let unrelated_fields = reduced_wat_mismatch_fields(&[unrelated_direct], &[compatibility]);
        assert!(unrelated_fields.contains(&"Dp"));
        assert!(!r6g_wat_direct_et_storage_producer_gap(&unrelated_fields));
    }

    #[test]
    fn r6h_wat_hold_marker_is_reserved_for_exact_pmet_layer_ulp_gap() {
        let compatibility_first = r6f_wat_marker_sample_row();
        let direct_first = compatibility_first.clone();
        let mut compatibility_second = compatibility_first.clone();
        compatibility_second.sim_day_index = 2;
        compatibility_second.es = 0.767_760_184_372_260_8;
        let mut direct_second = compatibility_second.clone();
        direct_second.es = 0.767_760_184_372_260_5;

        let direct_rows = [direct_first, direct_second.clone()];
        let compatibility_rows = [compatibility_first, compatibility_second.clone()];
        let reduced_fields = reduced_wat_mismatch_fields(&direct_rows, &compatibility_rows);
        assert_eq!(reduced_fields, vec!["Es"]);
        assert!(r6h_wat_pmet_layer_carry_ulp_gap(
            &direct_rows,
            &compatibility_rows,
            &reduced_fields
        ));

        direct_second.es = 0.5;
        let direct_rows = [direct_rows[0].clone(), direct_second];
        let reduced_fields = reduced_wat_mismatch_fields(&direct_rows, &compatibility_rows);
        assert_eq!(reduced_fields, vec!["Es"]);
        assert!(!r6h_wat_pmet_layer_carry_ulp_gap(
            &direct_rows,
            &compatibility_rows,
            &reduced_fields
        ));

        let mut direct_first = compatibility_rows[0].clone();
        direct_first.es += 1.0e-13;
        let direct_rows = [direct_first, compatibility_rows[1].clone()];
        let reduced_fields = reduced_wat_mismatch_fields(&direct_rows, &compatibility_rows);
        assert_eq!(reduced_fields, vec!["Es"]);
        assert!(!r6h_wat_pmet_layer_carry_ulp_gap(
            &direct_rows,
            &compatibility_rows,
            &reduced_fields
        ));

        let mut compatibility_third = compatibility_rows[1].clone();
        compatibility_third.sim_day_index = 3;
        compatibility_third.es = 0.9;
        let mut direct_second = compatibility_rows[1].clone();
        direct_second.es = 0.767_760_184_372_260_5;
        let mut direct_third = compatibility_third.clone();
        direct_third.es = 0.5;
        let direct_rows = [compatibility_rows[0].clone(), direct_second, direct_third];
        let compatibility_rows = [
            compatibility_rows[0].clone(),
            compatibility_rows[1].clone(),
            compatibility_third,
        ];
        let reduced_fields = reduced_wat_mismatch_fields(&direct_rows, &compatibility_rows);
        assert_eq!(reduced_fields, vec!["Es"]);
        assert!(!r6h_wat_pmet_layer_carry_ulp_gap(
            &direct_rows,
            &compatibility_rows,
            &reduced_fields
        ));
    }

    #[test]
    fn r7h_growth_authority_selects_current_ofe_slot_not_primary_ofe() {
        let mut day = canonical_calendar_day_probe();
        day.julian_day = 165;
        let forcing = r7g_snow_forcing(20.0, 10.0);
        let authority = DirectProductionGrowthAuthority {
            active: true,
            rotation_years: 1,
            rotation_repeats: 1,
            slots: vec![
                DirectProductionGrowthSlotAuthority {
                    ofe_index: 1,
                    year_in_rotation: 1,
                    rotation_index: 1,
                    crops: vec![r7h_growth_crop_with_bb(0.11)],
                },
                DirectProductionGrowthSlotAuthority {
                    ofe_index: 2,
                    year_in_rotation: 1,
                    rotation_index: 1,
                    crops: vec![r7h_growth_crop_with_bb(0.22)],
                },
            ],
            monthly_temperature_max_c: [20.0; 12],
            monthly_temperature_min_c: [10.0; 12],
            soil_depth_m: 1.0,
        };

        let (annual_inputs, perennial_inputs) = authority
            .inputs(
                &day,
                1,
                2,
                &forcing,
                openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
                    sumgdd: 1.0,
                    live_biomass_kg_m2: 0.1,
                    interception_live_biomass_kg_m2: 0.1,
                    canopy_height_m: 0.15,
                    canopy_cover_fraction: 0.2,
                    leaf_area_index: 0.3,
                    root_mass_kg_m2: 0.4,
                    root_depth_m: 0.5,
                    harvest_index: 0.0,
                },
                1.0,
                &DirectEvapotranspirationComputeInputs::zero(),
            )
            .expect("OFE-specific active growth selection should succeed");

        assert_eq!(annual_inputs.bb.to_bits(), 0.22_f64.to_bits());
        assert_eq!(
            perennial_inputs.active_context,
            DirectGrowthActiveContext::Inactive
        );
    }

    #[test]
    fn r7h_growth_authority_accepts_unambiguous_lane_local_slot() {
        let mut day = canonical_calendar_day_probe();
        day.julian_day = 165;
        let forcing = r7g_snow_forcing(20.0, 10.0);
        let authority = DirectProductionGrowthAuthority {
            active: true,
            rotation_years: 1,
            rotation_repeats: 1,
            slots: vec![DirectProductionGrowthSlotAuthority {
                ofe_index: 1,
                year_in_rotation: 1,
                rotation_index: 1,
                crops: vec![r7h_growth_crop_with_bb(0.33)],
            }],
            monthly_temperature_max_c: [20.0; 12],
            monthly_temperature_min_c: [10.0; 12],
            soil_depth_m: 1.0,
        };

        let (annual_inputs, _) = authority
            .inputs(
                &day,
                1,
                4,
                &forcing,
                openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
                    sumgdd: 1.0,
                    live_biomass_kg_m2: 0.1,
                    interception_live_biomass_kg_m2: 0.1,
                    canopy_height_m: 0.15,
                    canopy_cover_fraction: 0.2,
                    leaf_area_index: 0.3,
                    root_mass_kg_m2: 0.4,
                    root_depth_m: 0.5,
                    harvest_index: 0.0,
                },
                1.0,
                &DirectEvapotranspirationComputeInputs::zero(),
            )
            .expect("lane-local OFE-1 authority should apply to its lane");

        assert_eq!(annual_inputs.bb.to_bits(), 0.33_f64.to_bits());
    }

    fn r7h_growth_crop_with_bb(bb: f64) -> DirectProductionGrowthCropAuthority {
        DirectProductionGrowthCropAuthority {
            itype: 1,
            schedule_imngmt: 1,
            imngmt: 1,
            jdharv: 300,
            jdplt: 1,
            jdstop: 0,
            mgtopt: 1,
            btemp: 0.0,
            otemp: 30.0,
            gddmax: 1_000.0,
            dlai: 0.8,
            dropfc: 1.0,
            decfct: 1.0,
            spriod: 1.0,
            bb,
            bbb: 1.2,
            hmax: 1.1,
            beinp: 1.0,
            yld: Some(0.0),
            extnct: 0.5,
            hi: 0.4,
            xmxlai: 3.0,
            rsr: 0.2,
            rtmmax: 1.0,
            rdmax: 1.0,
            oratea: 0.0,
            orater: 0.0,
            forest_phenology: None,
            forest_litter_forcing: None,
        }
    }

    fn r6f_wat_marker_sample_row() -> HillslopeWatRow {
        HillslopeWatRow {
            wepp_id: 1,
            ofe_id: 1,
            year: 1987,
            sim_day_index: 1,
            julian: 1,
            month: 1,
            day_of_month: 1,
            water_year: 1987,
            ofe: 1,
            p: 10.0,
            rm: 0.0,
            q: 0.0,
            ep: 1.0,
            es: 1.0,
            er: 0.1,
            dp: 0.1,
            up_strm_q: 0.0,
            sub_r_in: 0.0,
            latqcc: 0.0,
            base: Some(0.0),
            total_soil_water: 100.0,
            frozwt: 0.0,
            frdp: 0.0,
            snow_water: 0.0,
            snow_depth: None,
            meltwater_temperature: None,
            qofe: 0.0,
            tile: 0.0,
            irr: 0.0,
            area: 1.0,
            soil_water_total: Some(100.0),
            profile_depth: Some(1_200.0),
            profile_porosity_cap: Some(400.0),
            profile_fc_store: Some(300.0),
            profile_wp_store: Some(150.0),
            interception: Some(0.25),
            interception_storage: None,
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn r6b_absent_operand_detector_suppresses_marker_for_nonzero_direct_operands() {
        let identity =
            DirectRunIdentity::new(19, 2637, 1, 1).expect("valid direct identity should construct");
        let zero_row = DirectPublicationDayRow {
            dc01_surface_hourly_weights: [0.0; 24],
            run_id: 19,
            hillslope_id: 2637,
            lane_id: 1,
            ofe_id: 1,
            lane_index: 0,
            day_index: 0,
            sim_day_index: 1,
            calendar: DirectPublicationCalendarDay {
                year: 2026,
                julian_day: 172,
                month: 6,
                day_of_month: 21,
                water_year: 2026,
            },
            area_m2: 400.0,
            climate: DirectPublicationClimateOperands {
                precipitation_mm: 0.0,
            },
            liquid_input: DirectPublicationLiquidInputOperands {
                rm_mm: 0.0,
                irrigation_mm: 0.0,
            },
            runoff: DirectPublicationRunoffOperands {
                q_mm: 0.0,
                qofe_mm: 0.0,
                runvol_m3: 0.0,
                peak_runoff_m3_s: None,
                runoff_duration_s: None,
            },
            evaporation: DirectPublicationEvaporationOperands {
                ep_mm: 0.0,
                es_mm: 0.0,
                er_mm: 0.0,
                total_evapotranspiration_mm: 0.0,
            },
            subsurface: DirectPublicationSubsurfaceOperands {
                dp_mm: 0.0,
                latqcc_mm: 0.0,
                tile_mm: 0.0,
                sbrunv_m3: 0.0,
                groundwater_baseflow_mm: 0.0,
                groundwater_baseflow_m3: 0.0,
                groundwater_deep_seepage_mm: 0.0,
                groundwater_deep_seepage_m3: 0.0,
            },
            transfer: DirectPublicationTransferOperands {
                upstream_surface_mm: 0.0,
                upstream_lateral_mm: 0.0,
            },
            storage: DirectPublicationStorageOperands {
                total_soil_mm: 0.0,
                soil_water_total_mm: 0.0,
                frozwt_mm: 0.0,
                frdp_mm: None,
                snow_water_mm: 0.0,
                snow_depth_mm: 0.0,
            },
            water_temperature: r6_test_no_water_temperature(),
            profile: r6_test_empty_profile(),
            interception: DirectPublicationInterceptionOperands {
                interception_mm: 0.0,
                interception_storage_mm: None,
            },
            erosion: DirectPublicationErosionOperands::absent_authority(),
            water_balance: openwepp_hillslope_orchestrator::DirectPublicationWaterBalanceOperands::default(),
        };

        assert!(direct_publication_has_only_zero_or_absent_operands(
            &r6b_publication_frame_with_row(identity, zero_row.clone())
        ));
        assert!(direct_publication_lacks_parity_grade_output_producers(
            &r6b_publication_frame_with_row(identity, zero_row.clone())
        ));

        let mut climate_only_row = zero_row.clone();
        climate_only_row.climate.precipitation_mm = 12.5;
        assert!(!direct_publication_has_only_zero_or_absent_operands(
            &r6b_publication_frame_with_row(identity, climate_only_row.clone())
        ));
        assert!(direct_publication_lacks_parity_grade_output_producers(
            &r6b_publication_frame_with_row(identity, climate_only_row)
        ));

        let mut scalar_row = zero_row.clone();
        scalar_row.runoff.q_mm = 1.0;
        assert!(!direct_publication_has_only_zero_or_absent_operands(
            &r6b_publication_frame_with_row(identity, scalar_row.clone())
        ));
        assert!(!direct_publication_lacks_parity_grade_output_producers(
            &r6b_publication_frame_with_row(identity, scalar_row)
        ));

        let mut optional_row = zero_row.clone();
        optional_row.runoff.peak_runoff_m3_s = Some(0.25);
        assert!(!direct_publication_has_only_zero_or_absent_operands(
            &r6b_publication_frame_with_row(identity, optional_row)
        ));

        let mut erosion_row = zero_row;
        erosion_row.erosion.sediment_concentration_kg_m3 = Some([0.0, 0.1, 0.0, 0.0, 0.0]);
        assert!(!direct_publication_has_only_zero_or_absent_operands(
            &r6b_publication_frame_with_row(identity, erosion_row)
        ));
    }

    fn r6b_publication_frame_with_row(
        identity: DirectRunIdentity,
        row: DirectPublicationDayRow,
    ) -> DirectRunPublicationFrame {
        DirectRunPublicationFrame {
            identity,
            metadata: DirectPublicationRunMetadata {
                run_name: "r6b_absent_operands".to_string(),
                runtime_selection: "direct-production-executor".to_string(),
                output_policy: "test".to_string(),
            },
            rows: vec![row],
        }
    }

    #[test]
    fn cqr_row7_retained_publication_frame_validator_covers_count_and_identity_guards() {
        let identity =
            DirectRunIdentity::new(42, 2637, 2, 2).expect("valid direct identity should construct");
        let metadata = DirectPublicationRunMetadata {
            run_name: "cqr_row7_retained".to_string(),
            runtime_selection: "direct-production-executor".to_string(),
            output_policy: "test".to_string(),
        };
        let frame = DirectRunPublicationFrame {
            identity,
            metadata: metadata.clone(),
            rows: vec![
                r6j_multiofe_publication_row(1, 1),
                r6j_multiofe_publication_row(2, 1),
                r6j_multiofe_publication_row(1, 2),
                r6j_multiofe_publication_row(2, 2),
            ],
        };
        validate_retained_direct_publication_frame(&frame)
            .expect("complete retained frame should validate");

        let mut bad_count = frame.clone();
        bad_count.rows.pop();
        assert!(validate_retained_direct_publication_frame(&bad_count).is_err());

        let mut bad_identity = frame;
        bad_identity.rows[0].lane_index = 3;
        assert!(validate_retained_direct_publication_frame(&bad_identity).is_err());
    }

    #[test]
    fn r6a_direct_projection_consumers_read_publication_frame_operands() {
        let frame = r6a_direct_projection_fixture_frame();

        let wat_rows = build_hillslope_wat_rows_from_direct_publication(&frame)
            .expect("direct WAT projection should build");
        let pass_rows = build_hillslope_pass_rows_from_direct_publication(&frame)
            .expect("direct PASS projection should build");
        let loss = build_loss_output_json_from_direct_publication(&frame, 1, false, 0)
            .expect("direct loss projection should build");
        let manifest = build_manifest_text_from_direct_publication(&frame)
            .expect("direct manifest projection should build");

        assert_eq!(wat_rows[0].q.to_bits(), 12.5_f64.to_bits());
        assert_eq!(wat_rows[0].qofe.to_bits(), 12.5_f64.to_bits()); // MOFEFID-B02: QOFE == Q
        assert_eq!(wat_rows[0].rm.to_bits(), 8.25_f64.to_bits());
        assert_eq!(wat_rows[0].base, Some(6.0));
        assert_eq!(pass_rows[0].runvol_m3.to_bits(), 4.0_f64.to_bits());
        assert_eq!(pass_rows[0].peakro_m3_s.to_bits(), 0.75_f64.to_bits());
        let loss_json: serde_json::Value =
            serde_json::from_str(&loss).expect("direct loss projection should be JSON");
        assert_eq!(loss_json["run_name"], "r6a_projection");
        assert!(manifest.contains("row_count=1"));
    }

    #[test]
    fn hb06_wat_projection_consumes_typed_wb13_guard_and_preserves_optional_profile() {
        let mut mismatch = r6a_direct_projection_fixture_frame();
        mismatch.rows[0].runoff.qofe_mm += 1.0;
        let error = build_hillslope_wat_rows_from_direct_publication(&mismatch)
            .expect_err("typed WB13 QOFE identity must guard runner WAT projection");
        assert!(error.to_string().contains("QOFE"));

        let mut storage_mismatch = r6a_direct_projection_fixture_frame();
        storage_mismatch.rows[0].storage.soil_water_total_mm -= 1.0;
        let error = build_hillslope_wat_rows_from_direct_publication(&storage_mismatch)
            .expect_err("typed WB13 storage-alias identity must guard runner WAT projection");
        assert!(error.to_string().contains("SoilWaterTotal"));

        let mut optional = r6a_direct_projection_fixture_frame();
        optional.rows[0].profile.depth_mm = None;
        optional.rows[0].profile.porosity_cap_mm = None;
        optional.rows[0].profile.fc_store_mm = None;
        optional.rows[0].profile.wp_store_mm = None;
        let error = build_hillslope_wat_rows_from_direct_publication(&optional)
            .expect_err("missing canonical WB13 profile fields must fail typed projection");
        assert!(error.to_string().contains("ProfileDepth"));

        let mut partial = r6a_direct_projection_fixture_frame();
        partial.rows[0].profile.fc_store_mm = None;
        let error = build_hillslope_wat_rows_from_direct_publication(&partial)
            .expect_err("partial canonical WB13 profile fields must fail typed projection");
        assert!(error.to_string().contains("ProfileFCStore"));
    }

    #[test]
    fn r6a_direct_hbp_writer_serializes_groundwater_payload_operands() {
        let frame = r6a_direct_projection_fixture_frame();
        let hbp_path = Path::new("H2637.hbp");
        let hbp_bytes = build_hbp_output_from_direct_publication(hbp_path, &frame)
            .expect("direct HBP projection should build");

        let (_parsed, latest_event_payload) = parse_hbp_from_bytes_with_latest_event_payload(
            &hbp_bytes,
            hbp_path,
            HbpParseOptions {
                expected_hillslope_id: Some(2637),
            },
        )
        .expect("direct HBP projection should parse");
        let payload = latest_event_payload.expect("direct HBP should expose latest event payload");

        assert!(
            (payload.baseflow_volume_m3 - 2.4).abs() <= 1.0e-9,
            "expected baseflow 2.4 m3, got {}",
            payload.baseflow_volume_m3
        );
        assert!(
            (payload.deep_seepage_volume_m3 - 1.2).abs() <= 1.0e-9,
            "expected deep seepage 1.2 m3, got {}",
            payload.deep_seepage_volume_m3
        );
    }

    fn r6a_direct_projection_fixture_frame() -> DirectRunPublicationFrame {
        let identity =
            DirectRunIdentity::new(19, 2637, 1, 1).expect("valid direct identity should construct");
        let row = DirectPublicationDayRow {
            dc01_surface_hourly_weights: [0.0; 24],
            run_id: 19,
            hillslope_id: 2637,
            lane_id: 1,
            ofe_id: 1,
            lane_index: 0,
            day_index: 0,
            sim_day_index: 1,
            calendar: DirectPublicationCalendarDay {
                year: 2026,
                julian_day: 172,
                month: 6,
                day_of_month: 21,
                water_year: 2026,
            },
            area_m2: 400.0,
            climate: DirectPublicationClimateOperands {
                precipitation_mm: 7.5,
            },
            liquid_input: DirectPublicationLiquidInputOperands {
                rm_mm: 8.25,
                irrigation_mm: 1.25,
            },
            runoff: DirectPublicationRunoffOperands {
                q_mm: 12.5,
                qofe_mm: 12.5,
                runvol_m3: 4.0,
                peak_runoff_m3_s: Some(0.75),
                runoff_duration_s: Some(1800.0),
            },
            evaporation: DirectPublicationEvaporationOperands {
                ep_mm: 2.0,
                es_mm: 3.0,
                er_mm: 4.0,
                total_evapotranspiration_mm: 9.0,
            },
            subsurface: DirectPublicationSubsurfaceOperands {
                dp_mm: 1.5,
                latqcc_mm: 2.5,
                tile_mm: 0.5,
                sbrunv_m3: 1.0,
                groundwater_baseflow_mm: 6.0,
                groundwater_baseflow_m3: 2.4,
                groundwater_deep_seepage_mm: 3.0,
                groundwater_deep_seepage_m3: 1.2,
            },
            transfer: DirectPublicationTransferOperands {
                upstream_surface_mm: 0.25,
                upstream_lateral_mm: 0.125,
            },
            storage: DirectPublicationStorageOperands {
                total_soil_mm: 110.0,
                soil_water_total_mm: 110.0,
                frozwt_mm: 1.0,
                frdp_mm: Some(2.0),
                snow_water_mm: 3.0,
                snow_depth_mm: 4.0,
            },
            water_temperature: r6_test_no_water_temperature(),
            profile: DirectPublicationProfileOperands {
                depth_mm: Some(1000.0),
                porosity_cap_mm: Some(450.0),
                fc_store_mm: Some(300.0),
                wp_store_mm: Some(150.0),
            },
            interception: DirectPublicationInterceptionOperands {
                interception_mm: 0.75,
                interception_storage_mm: Some(0.5),
            },
            erosion: DirectPublicationErosionOperands {
                peak_runoff_rate_m_s: Some(0.75),
                runoff_duration_s: Some(1800.0),
                total_detachment_kg: Some(2.25),
                total_deposition_kg: Some(1.25),
                hbp_total_detachment_kg: Some(2.25),
                hbp_total_deposition_kg: Some(1.25),
                hbp_sediment_concentration_kg_m3: Some(0.1),
                sediment_concentration_kg_m3: Some([0.1, 0.2, 0.3, 0.4, 0.5]),
                hourly_runoff_fraction: None,
                hourly_sediment_mass_kg: None,
                enrichment_ratio: None,
            },
            water_balance: openwepp_hillslope_orchestrator::DirectPublicationWaterBalanceOperands::default(),
        };
        DirectRunPublicationFrame {
            identity,
            metadata: DirectPublicationRunMetadata {
                run_name: "r6a_projection".to_string(),
                runtime_selection: "direct-production-executor".to_string(),
                output_policy: "test".to_string(),
            },
            rows: vec![row],
        }
    }

    #[test]
    fn r6j_direct_manifest_provenance_accepts_multiofe_direct_rows() {
        let identity =
            DirectRunIdentity::new(42, 2637, 2, 2).expect("valid direct identity should construct");
        let frame = DirectRunPublicationFrame {
            identity,
            metadata: DirectPublicationRunMetadata {
                run_name: "r6j_multiofe_manifest".to_string(),
                runtime_selection: "direct-production-executor".to_string(),
                output_policy: "test".to_string(),
            },
            rows: vec![
                r6j_multiofe_publication_row(1, 1),
                r6j_multiofe_publication_row(2, 1),
                r6j_multiofe_publication_row(1, 2),
                r6j_multiofe_publication_row(2, 2),
            ],
        };

        let (wb13_publication, mofe_hourly_carry) =
            build_direct_publication_manifest_provenance(&frame)
                .expect("direct multi-OFE manifest provenance should build");
        assert_eq!(wb13_publication.source, "direct-publication-frame");
        assert_eq!(wb13_publication.contributor_ofe_count, 2);
        assert_eq!(wb13_publication.row_count, 4);
        assert_eq!(
            wb13_publication.publication_area_m2.to_bits(),
            1200.0_f64.to_bits()
        );
        assert_eq!(wb13_publication.per_ofe_record_count, 4);
        assert_eq!(wb13_publication.per_ofe_internal_day_count, 2);
        assert_eq!(wb13_publication.per_ofe_expected_record_count, 4);
        assert_eq!(wb13_publication.first_row_key.ofe, 1);
        assert_eq!(wb13_publication.first_row_key.sim_day_index, 1);
        assert_eq!(wb13_publication.last_row_key.ofe, 2);
        assert_eq!(wb13_publication.last_row_key.sim_day_index, 2);
        assert!(mofe_hourly_carry.active);
        assert_eq!(mofe_hourly_carry.substep_count, 24);

        let wat_rows = build_hillslope_wat_rows_from_direct_publication(&frame)
            .expect("direct multi-OFE WAT rows should build");
        assert_eq!(wat_rows.len(), 4);
        assert_eq!(wat_rows[0].ofe_id, 1);
        assert_eq!(wat_rows[1].ofe_id, 2);
        assert_eq!(wat_rows[2].sim_day_index, 2);
        assert_eq!(wat_rows[3].ofe_id, 2);
        let pass_rows = build_hillslope_pass_rows_from_direct_publication(&frame)
            .expect("direct multi-OFE PASS rows should build");
        assert_eq!(pass_rows.len(), 2);
        assert_eq!(pass_rows[0].year, 1);
        assert_eq!(pass_rows[0].sim_day_index, 1);
        assert_eq!(pass_rows[1].sim_day_index, 2);
    }

    fn r6j_multiofe_publication_row(ofe_id: u32, sim_day_index: i32) -> DirectPublicationDayRow {
        let lane_index = usize::try_from(ofe_id - 1).expect("test OFE id should fit usize");
        let day_index = usize::try_from(sim_day_index - 1).expect("test day should fit usize");
        let offset = f64::from(ofe_id) + f64::from(sim_day_index) / 10.0;
        DirectPublicationDayRow {
            dc01_surface_hourly_weights: [0.0; 24],
            run_id: 42,
            hillslope_id: 2637,
            lane_id: ofe_id,
            ofe_id,
            lane_index,
            day_index,
            sim_day_index,
            calendar: DirectPublicationCalendarDay {
                year: 2026,
                julian_day: u16::try_from(sim_day_index).expect("test day should fit u16"),
                month: 1,
                day_of_month: i8::try_from(sim_day_index).expect("test day should fit i8"),
                water_year: 2026,
            },
            area_m2: 400.0 * f64::from(ofe_id),
            climate: DirectPublicationClimateOperands {
                precipitation_mm: 7.5 + offset,
            },
            liquid_input: DirectPublicationLiquidInputOperands {
                rm_mm: 8.25 + offset,
                irrigation_mm: 1.25,
            },
            runoff: DirectPublicationRunoffOperands {
                q_mm: 12.5 + offset,
                qofe_mm: 12.5 + offset,
                runvol_m3: 4.0 + offset,
                peak_runoff_m3_s: Some(0.75 + offset),
                runoff_duration_s: Some(1800.0 + offset),
            },
            evaporation: DirectPublicationEvaporationOperands {
                ep_mm: 2.0 + offset,
                es_mm: 3.0 + offset,
                er_mm: 4.0 + offset,
                total_evapotranspiration_mm: 9.0 + offset,
            },
            subsurface: DirectPublicationSubsurfaceOperands {
                dp_mm: 1.5 + offset,
                latqcc_mm: 2.5 + offset,
                tile_mm: 0.5 + offset,
                sbrunv_m3: 1.0 + offset,
                groundwater_baseflow_mm: 0.0,
                groundwater_baseflow_m3: 0.0,
                groundwater_deep_seepage_mm: 0.0,
                groundwater_deep_seepage_m3: 0.0,
            },
            transfer: DirectPublicationTransferOperands {
                upstream_surface_mm: 0.25 + offset,
                upstream_lateral_mm: 0.125 + offset,
            },
            storage: DirectPublicationStorageOperands {
                total_soil_mm: 110.0 + offset,
                soil_water_total_mm: 110.0 + offset,
                frozwt_mm: 1.0 + offset,
                frdp_mm: Some(2.0 + offset),
                snow_water_mm: 3.0 + offset,
                snow_depth_mm: 4.0 + offset,
            },
            water_temperature: r6_test_no_water_temperature(),
            profile: DirectPublicationProfileOperands {
                depth_mm: Some(1000.0 + offset),
                porosity_cap_mm: Some(450.0 + offset),
                fc_store_mm: Some(300.0 + offset),
                wp_store_mm: Some(150.0 + offset),
            },
            interception: DirectPublicationInterceptionOperands {
                interception_mm: 0.75 + offset,
                interception_storage_mm: Some(0.5 + offset),
            },
            erosion: DirectPublicationErosionOperands {
                peak_runoff_rate_m_s: Some(0.75 + offset),
                runoff_duration_s: Some(1800.0 + offset),
                total_detachment_kg: Some(2.25 + offset),
                total_deposition_kg: Some(1.25 + offset),
                hbp_total_detachment_kg: Some(2.25 + offset),
                hbp_total_deposition_kg: Some(1.25 + offset),
                hbp_sediment_concentration_kg_m3: Some(0.1 + offset),
                sediment_concentration_kg_m3: Some([0.1, 0.2, 0.3, 0.4, 0.5]),
                hourly_runoff_fraction: None,
                hourly_sediment_mass_kg: None,
                enrichment_ratio: None,
            },
            water_balance: openwepp_hillslope_orchestrator::DirectPublicationWaterBalanceOperands::default(),
        }
    }

    fn cqr_row7_snow_lane_state(
        layers: Vec<openwepp_hillslope_orchestrator::DirectSnowLayerState>,
    ) -> DirectSnowLaneState {
        let runtime_swe_m = layers.iter().map(|layer| layer.mass_swe_m).sum();
        let runtime_depth_m = layers.iter().map(|layer| layer.thickness_m).sum();
        DirectSnowLaneState {
            runtime_swe_m,
            runtime_depth_m,
            runtime_density_kg_m3: if runtime_depth_m > 0.0 {
                runtime_swe_m / runtime_depth_m * 1_000.0
            } else {
                0.0
            },
            runtime_settle_day_count: 0.0,
            coe_boundary_depth_m: runtime_depth_m,
            coe_boundary_density_kg_m3: 0.0,
            coe_boundary_settle_day_count: 0.0,
            liquid_water_retained_m: 0.0,
            snow_albedo_state: None,
            layers,
        }
    }

    #[test]
    fn cqr_row7_snow_frost_insulation_helpers_cover_layered_and_sturm_paths() {
        let layers = vec![
            openwepp_hillslope_orchestrator::DirectSnowLayerState::new(0.03, 0.10, 300.0, 0.0),
            openwepp_hillslope_orchestrator::DirectSnowLayerState::new(0.08, 0.20, 400.0, 0.0),
        ];
        let snow = cqr_row7_snow_lane_state(layers);
        let (depth_m, density_kg_m3) = layered_snow_frost_insulation_depth_density(&snow, 1.0)
            .expect("layered snow insulation should compute");
        assert_eq!(depth_m.to_bits(), snow.runtime_depth_m.to_bits());
        assert!(density_kg_m3.is_finite() && density_kg_m3 > 0.0);

        let dry_snow = cqr_row7_snow_lane_state(Vec::new());
        assert_eq!(
            layered_snow_frost_insulation_depth_density(&dry_snow, 1.0)
                .expect("zero snow should be inert"),
            (0.0, 0.0)
        );

        let mut missing_layers = dry_snow.clone();
        missing_layers.runtime_swe_m = 0.01;
        missing_layers.runtime_depth_m = 0.05;
        assert!(layered_snow_frost_insulation_depth_density(&missing_layers, 1.0).is_err());

        let mut mismatch = snow.clone();
        mismatch.runtime_depth_m += 0.01;
        assert!(layered_snow_frost_insulation_depth_density(&mismatch, 1.0).is_err());

        let low_density_conductivity =
            sturm1997_snow_conductivity_w_m_k(100.0, 1.0).expect("low density branch");
        let high_density_conductivity =
            sturm1997_snow_conductivity_w_m_k(300.0, 1.0).expect("high density branch");
        assert!(low_density_conductivity > 0.0);
        assert!(high_density_conductivity > low_density_conductivity);
        assert!(sturm1997_snow_conductivity_w_m_k(-1.0, 1.0).is_err());
        assert!(sturm1997_snow_conductivity_w_m_k(100.0, 0.0).is_err());

        let inverted = invert_sturm1997_snow_density_kg_m3(high_density_conductivity, 1.0)
            .expect("conductivity should invert to density");
        assert!((inverted - 300.0).abs() < 1.0e-6);
        assert!(invert_sturm1997_snow_density_kg_m3(0.0, 1.0).is_err());
    }

    #[test]
    fn cqr_row7_snow_selector_parsers_cover_defaults_variants_and_rejections() {
        assert_eq!(
            parse_snowdensity1015_default_snow_density_model(None)
                .expect("missing density selector should default"),
            openwepp_hillslope_orchestrator::SnowDensityModel::PhysicsBulkDensityCompactionV1
        );
        assert_eq!(
            parse_snowdensity1015_default_snow_density_model(Some("legacy_wepp"))
                .expect("legacy density selector should parse"),
            openwepp_hillslope_orchestrator::SnowDensityModel::LegacyWepp
        );
        assert!(parse_snowdensity1015_default_snow_density_model(Some("bad_density")).is_err());

        assert_eq!(
            parse_snowdensity1037_diagnostic_snow_melt_model(None)
                .expect("missing diagnostic melt selector should default"),
            openwepp_hillslope_orchestrator::SnowMeltModel::LegacyCoe
        );
        assert_eq!(
            parse_snowdensity1037_diagnostic_snow_melt_model(
                Some("coe_winter_thaw_state_loss_v1",)
            )
            .expect("diagnostic melt selector should parse"),
            openwepp_hillslope_orchestrator::SnowMeltModel::CoeWinterThawStateLossV1
        );
        assert!(parse_snowdensity1037_diagnostic_snow_melt_model(Some("bad_melt")).is_err());

        assert_eq!(
            parse_snowdensity1015_default_snow_melt_model(None)
                .expect("missing default melt selector should default"),
            openwepp_hillslope_orchestrator::SnowMeltModel::CoeLiquidHoldingCapacityV1
        );
        assert_eq!(
            parse_snowdensity1015_default_snow_melt_model(Some("coe_open_sublimation_stage_b_v1",))
                .expect("default melt selector should parse stage B"),
            openwepp_hillslope_orchestrator::SnowMeltModel::CoeOpenSublimationStageBV1
        );
        assert!(parse_snowdensity1015_default_snow_melt_model(Some("bad_default_melt")).is_err());
    }

    fn cqr_row7_test_climate_file() -> ClimateFile {
        ClimateFile {
            datver: 5.3,
            mode: openwepp_input_contract::parsers::climate::ClimateModeFlags {
                itemp: 1,
                breakpoint_enabled: false,
                iwind: 0,
            },
            station_id: "cqr-row7".to_string(),
            metadata: openwepp_input_contract::parsers::climate::ClimateMetadata {
                deglat: 45.0,
                deglon: -116.0,
                elev: 1_500.0,
                obsyrs: 1,
                ibyear: 2020,
                numyr: 1,
                generator_cmd: None,
            },
            monthly: openwepp_input_contract::parsers::climate::ClimateMonthlyStats {
                obmaxt: [0.0; 12],
                obmint: [0.0; 12],
                radave: [0.0; 12],
                obrain: [0.0; 12],
            },
            daily_records: vec![
                ClimateDailyRecord::NoBreakpoint(
                    openwepp_input_contract::parsers::climate::NoBreakpointDay {
                        day: 1,
                        mon: 1,
                        year: 2020,
                        prcp: 0.012,
                        stmdur: 3_600.0,
                        timep: 0.5,
                        ip: 10.0,
                        tmax: -2.0,
                        tmin: -8.0,
                        rad: 120.0,
                        vwind: 2.0,
                        wind: 180.0,
                        tdpt: -10.0,
                    },
                ),
                ClimateDailyRecord::NoBreakpoint(
                    openwepp_input_contract::parsers::climate::NoBreakpointDay {
                        day: 2,
                        mon: 1,
                        year: 2020,
                        prcp: 0.006,
                        stmdur: 3_600.0,
                        timep: 0.5,
                        ip: 10.0,
                        tmax: 2.0,
                        tmin: -4.0,
                        rad: 140.0,
                        vwind: 4.0,
                        wind: 180.0,
                        tdpt: -6.0,
                    },
                ),
            ],
        }
    }

    fn cqr_row7_climate_span(days: Vec<ClimateDayProjection>) -> ClimateRunSpanSummary {
        let first_day = *days.first().expect("test climate span should be nonempty");
        let last_day = *days.last().expect("test climate span should be nonempty");
        ClimateRunSpanSummary {
            days,
            first_day,
            last_day,
        }
    }

    #[test]
    fn cqr_row7_sturm1995_climate_normals_cover_nominal_and_guard_paths() {
        let climate = cqr_row7_test_climate_file();
        let climate_request = build_hillslope_climate_runtime_request(&climate)
            .expect("test climate should build runtime request");
        let span = cqr_row7_climate_span(vec![
            ClimateDayProjection {
                year: 2020,
                month: 1,
                day_of_month: 1,
                julian_day: 1,
                precipitation_mm: 12.0,
                effective_temperature_c: -5.0,
            },
            ClimateDayProjection {
                year: 2020,
                month: 1,
                day_of_month: 2,
                julian_day: 2,
                precipitation_mm: 6.0,
                effective_temperature_c: -1.0,
            },
        ]);

        let normals = direct_production_sturm1995_climate_normals(&climate_request, &span)
            .expect("valid climate span should produce Sturm normals");
        assert!(normals.cooling_degree_month_c > 0.0);
        assert!(normals.snowfall_precipitation_rate_mm_day > 0.0);
        assert_eq!(normals.winter_wind_m_s.to_bits(), 3.0_f64.to_bits());

        let empty_span = ClimateRunSpanSummary {
            days: Vec::new(),
            first_day: span.first_day,
            last_day: span.last_day,
        };
        assert!(
            direct_production_sturm1995_climate_normals(&climate_request, &empty_span).is_err()
        );

        let bad_month_span = cqr_row7_climate_span(vec![ClimateDayProjection {
            month: 13,
            ..span.first_day
        }]);
        assert!(
            direct_production_sturm1995_climate_normals(&climate_request, &bad_month_span).is_err()
        );
    }

    fn cqr_row7_insert_projection_scalar(
        surface: &mut BTreeMap<BoundarySymbol, BoundaryValue>,
        symbol: String,
        value: f64,
    ) {
        surface.insert(BoundarySymbol::from(symbol), BoundaryValue::scalar(value));
    }

    fn cqr_row7_growth_projection()
    -> openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces {
        let mut projection =
            openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces {
                pl_schedule_surface: BTreeMap::new(),
                pl_growth_surface: BTreeMap::new(),
                pl_decomp_surface: BTreeMap::new(),
                forest_litter_forcing: BTreeMap::new(),
                native_cropland_residue_seed: None,
            };
        cqr_row7_insert_projection_scalar(
            &mut projection.pl_schedule_surface,
            direct_growth_schedule_slot_crop_symbol(1, 1, "imngmt"),
            2.0,
        );
        for (root, value) in [
            ("itype", 1.0),
            ("imngmt", 2.0),
            ("jdplt", 0.0),
            ("jdharv", 100.0),
            ("jdstop", 200.0),
            ("mgtopt", 1.0),
            ("btemp", 0.0),
            ("otemp", 20.0),
            ("gddmax", 100.0),
            ("dlai", 10.0),
            ("dropfc", 0.5),
            ("decfct", 0.8),
            ("spriod", 1.0),
            ("bb", 1.0),
            ("bbb", 1.2),
            ("hmax", 1.1),
            ("beinp", 1.0),
            ("extnct", 0.5),
            ("hi", 0.4),
            ("xmxlai", 2.0),
            ("rsr", 0.2),
            ("rtmmax", 1.0),
            ("rdmax", 1.0),
        ] {
            cqr_row7_insert_projection_scalar(
                &mut projection.pl_growth_surface,
                direct_growth_slot_crop_symbol(1, 1, root),
                value,
            );
        }
        for (root, value) in [("oratea", 0.0), ("orater", 0.03)] {
            cqr_row7_insert_projection_scalar(
                &mut projection.pl_decomp_surface,
                direct_decomp_slot_crop_symbol(1, 1, root),
                value,
            );
        }
        projection
    }

    fn cqr_row7_add_native_phenology(
        projection: &mut openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces,
    ) {
        for (root, value) in [
            ("forest_phenology_model", 1.0),
            ("forest_summer_foliar_biomass_kg_m2", 0.2),
            ("forest_evergreen_fraction", 0.2),
            ("forest_structural_canopy_cover_fraction", 0.2),
            ("forest_structural_biomass_kg_m2", 0.1),
            ("forest_minimum_temperature_inactive_c", -2.0),
            ("forest_minimum_temperature_unconstrained_c", 5.0),
            ("forest_vapor_pressure_deficit_unconstrained_pa", 900.0),
            ("forest_vapor_pressure_deficit_inactive_pa", 4_100.0),
            ("forest_photoperiod_inactive_hours", 10.0),
            ("forest_photoperiod_unconstrained_hours", 11.0),
        ] {
            cqr_row7_insert_projection_scalar(
                &mut projection.pl_growth_surface,
                direct_growth_slot_crop_symbol(1, 1, root),
                value,
            );
        }
    }

    #[test]
    fn native_forest_runtime_authority_rejects_gaps_and_stays_active_across_years() {
        let mut continuous = cqr_row7_growth_projection();
        for (root, value) in [("jdharv", 0.0), ("jdstop", 0.0)] {
            cqr_row7_insert_projection_scalar(
                &mut continuous.pl_growth_surface,
                direct_growth_slot_crop_symbol(1, 1, root),
                value,
            );
        }
        cqr_row7_add_native_phenology(&mut continuous);
        let crop = direct_production_typed_growth_crop_authority(&continuous, 1, 1)
            .expect("continuous native forest authority");
        for _runtime_year in 1..=3 {
            for runtime_day in 1..=365 {
                assert!(crop.active_on_day(runtime_day));
            }
        }

        let mut seasonal_perennial = continuous.clone();
        cqr_row7_insert_projection_scalar(
            &mut seasonal_perennial.pl_growth_surface,
            direct_growth_slot_crop_symbol(1, 1, "jdstop"),
            200.0,
        );
        assert!(direct_production_typed_growth_crop_authority(&seasonal_perennial, 1, 1).is_err());

        let mut annual = continuous;
        cqr_row7_insert_projection_scalar(
            &mut annual.pl_schedule_surface,
            direct_growth_schedule_slot_crop_symbol(1, 1, "imngmt"),
            1.0,
        );
        cqr_row7_insert_projection_scalar(
            &mut annual.pl_growth_surface,
            direct_growth_slot_crop_symbol(1, 1, "jdplt"),
            1.0,
        );
        assert!(direct_production_typed_growth_crop_authority(&annual, 1, 1).is_err());
    }

    fn cqr_row7_growth_surface(live_biomass_kg_m2: f64) -> DirectGrowthStateSurface {
        DirectGrowthStateSurface {
            live_biomass_kg_m2,
            ..DirectGrowthStateSurface::zero()
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn cqr_row7_growth_crop_and_surface_litter_projection_cover_schedule_paths() {
        let projection = cqr_row7_growth_projection();
        let crop = direct_production_typed_growth_crop_authority(&projection, 1, 1)
            .expect("typed growth crop authority should project");
        assert!(crop.uses_fall_litter_drop_schedule());
        assert_eq!(
            crop.surface_decomposition_rate().to_bits(),
            FOREST_LITTER_FALLBACK_DECAY_RATE_PER_DAY.to_bits()
        );

        let mut annual_projection = cqr_row7_growth_projection();
        cqr_row7_insert_projection_scalar(
            &mut annual_projection.pl_schedule_surface,
            direct_growth_schedule_slot_crop_symbol(1, 1, "imngmt"),
            1.0,
        );
        cqr_row7_insert_projection_scalar(
            &mut annual_projection.pl_growth_surface,
            direct_growth_slot_crop_symbol(1, 1, "jdplt"),
            10.0,
        );
        let annual_crop = direct_production_typed_growth_crop_authority(&annual_projection, 1, 1)
            .expect("annual crop authority should project without fall stop management");
        assert_eq!(annual_crop.schedule_imngmt, 1);
        assert_eq!(annual_crop.jdplt, 10);
        assert_eq!(annual_crop.jdstop, 0);

        let mut invalid_schedule = cqr_row7_growth_projection();
        cqr_row7_insert_projection_scalar(
            &mut invalid_schedule.pl_schedule_surface,
            direct_growth_schedule_slot_crop_symbol(1, 1, "imngmt"),
            4.0,
        );
        assert!(direct_production_typed_growth_crop_authority(&invalid_schedule, 1, 1).is_err());

        let mut missing_scalar = cqr_row7_growth_projection();
        missing_scalar
            .pl_growth_surface
            .remove(&BoundarySymbol::from(direct_growth_slot_crop_symbol(
                1, 1, "btemp",
            )));
        assert!(direct_production_typed_growth_crop_authority(&missing_scalar, 1, 1).is_err());

        let mut missing_itype = cqr_row7_growth_projection();
        missing_itype.pl_growth_surface.remove(&BoundarySymbol::from(
            direct_growth_slot_crop_symbol(1, 1, "itype"),
        ));
        assert!(direct_production_typed_growth_crop_authority(&missing_itype, 1, 1).is_err());
        let mut fractional_itype = cqr_row7_growth_projection();
        cqr_row7_insert_projection_scalar(
            &mut fractional_itype.pl_growth_surface,
            direct_growth_slot_crop_symbol(1, 1, "itype"),
            1.5,
        );
        assert!(direct_production_typed_growth_crop_authority(&fractional_itype, 1, 1).is_err());

        let residue = DirectProductionResidueCoverState {
            standing_residue_kg_m2: 0.0,
            cropland_residue_ids: [1, 0, 0],
            cropland_ridge_kg_m2: [0.0; 3],
            cropland_rill_kg_m2: [0.0; 3],
            interrill_ground_residue_kg_m2: 0.0,
            rill_ground_residue_kg_m2: 0.0,
            surface_residue_kg_m2: 0.0,
            root_residue_kg_m2: 0.0,
            pending_surface_litter_kg_m2: 0.2,
            residue_depth_m: 0.0,
        };
        let before = cqr_row7_growth_surface(2.0);
        let after = cqr_row7_growth_surface(1.5);
        let calendar_day = canonical_calendar_day_probe();

        let in_window = direct_production_surface_litter_projection(
            Some(&crop),
            &calendar_day,
            1,
            100,
            residue,
            before,
            after,
            None,
        )
        .expect("in-window litter should drop");
        assert_eq!(
            in_window.surface_litter_input_kg_m2.to_bits(),
            0.7_f64.to_bits()
        );
        assert_eq!(
            in_window.pending_surface_litter_after_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );

        let out_of_window = direct_production_surface_litter_projection(
            Some(&crop),
            &calendar_day,
            1,
            1,
            residue,
            before,
            after,
            None,
        )
        .expect("out-of-window litter should remain pending");
        assert_eq!(
            out_of_window.surface_litter_input_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            out_of_window.pending_surface_litter_after_kg_m2.to_bits(),
            0.7_f64.to_bits()
        );

        let no_crop = direct_production_surface_litter_projection(
            None,
            &calendar_day,
            1,
            1,
            residue,
            before,
            after,
            None,
        )
        .expect("non-scheduled crop should emit daily litter directly");
        let native_residue = DirectProductionResidueCoverState {
            pending_surface_litter_kg_m2: 0.0,
            ..residue
        };
        let native = direct_production_surface_litter_projection(
            Some(&crop),
            &calendar_day,
            1,
            1,
            native_residue,
            before,
            after,
            Some(0.125),
        )
        .expect("native GSI litter should bypass the fall window");
        assert_eq!(
            native.surface_litter_input_kg_m2.to_bits(),
            0.125_f64.to_bits()
        );
        assert_eq!(
            native.pending_surface_litter_after_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        assert!(
            direct_production_surface_litter_projection(
                Some(&crop),
                &calendar_day,
                1,
                1,
                residue,
                before,
                after,
                Some(0.125),
            )
            .is_err(),
            "native GSI must reject the compatibility pending bucket"
        );
        assert_eq!(
            no_crop.surface_litter_input_kg_m2.to_bits(),
            0.5_f64.to_bits()
        );
    }

    fn cqr_row7_forcing(rad_ly: f64, tmax_c: f64, tmin_c: f64) -> HillslopeDirectClimateDayForcing {
        HillslopeDirectClimateDayForcing {
            prcp_m: 0.0,
            tmax_c,
            tmin_c,
            rad_ly,
            vwind_m_s: 1.0,
            wind_deg: 180.0,
            tdpt_c: tmin_c,
            timem_s: Vec::new(),
            intsty_m_s: Vec::new(),
        }
    }

    #[test]
    fn cqr_row7_priestley_taylor_demand_covers_canopy_and_guard_paths() {
        let authority = DirectProductionPriestleyTaylorAuthority { salb: 0.2 };
        let forcing = cqr_row7_forcing(160.0, 12.0, 2.0);
        let bare = authority
            .compute_demand(&forcing, 0.0, 0.0)
            .expect("bare soil ET demand should compute");
        let canopy = authority
            .compute_demand(&forcing, 2.0, 0.6)
            .expect("canopy ET demand should compute");
        assert!(bare.is_finite() && bare > 0.0);
        assert!(canopy.is_finite() && canopy > 0.0);

        assert!(
            authority
                .compute_demand(&cqr_row7_forcing(-1.0, 12.0, 2.0), 0.0, 0.0)
                .is_err()
        );
        assert!(
            DirectProductionPriestleyTaylorAuthority { salb: 1.2 }
                .compute_demand(&forcing, 0.0, 0.0)
                .is_err()
        );
        assert!(
            authority
                .compute_demand(&cqr_row7_forcing(160.0, -300.0, -300.0), 0.0, 0.0)
                .is_err()
        );
    }

    fn cqr_row7_subsurface_layer(theta_m: f64) -> DirectSubsurfaceLayerState {
        let mut layer = DirectSubsurfaceLayerState::neutral();
        layer.theta_m = theta_m;
        layer.residual_theta = 0.10;
        layer.depth_m = 0.20;
        layer
    }

    #[test]
    fn cqr_row7_no_final_frost_rebalance_covers_credit_debit_and_guards() {
        let mut credit_layers = vec![cqr_row7_subsurface_layer(0.02)];
        rebalance_direct_production_no_final_frost_layers_to_storage(0, &mut credit_layers, 0.07)
            .expect("positive delta should credit top layer");
        assert!((credit_layers[0].theta_m - 0.05).abs() < 1.0e-12);

        let mut debit_layers = vec![
            cqr_row7_subsurface_layer(0.05),
            cqr_row7_subsurface_layer(0.04),
        ];
        rebalance_direct_production_no_final_frost_layers_to_storage(0, &mut debit_layers, 0.05)
            .expect("negative delta should debit layers");
        let aggregate: f64 = debit_layers
            .iter()
            .map(|layer| layer.theta_m + layer.residual_theta * layer.depth_m)
            .sum();
        assert!((aggregate - 0.05).abs() < 1.0e-12);

        let mut unchanged_layers = vec![cqr_row7_subsurface_layer(0.02)];
        rebalance_direct_production_no_final_frost_layers_to_storage(
            0,
            &mut unchanged_layers,
            0.04,
        )
        .expect("zero delta should leave storage unchanged");
        assert_eq!(unchanged_layers[0].theta_m.to_bits(), 0.02_f64.to_bits());

        let mut empty = Vec::new();
        assert!(
            rebalance_direct_production_no_final_frost_layers_to_storage(0, &mut empty, 0.01)
                .is_err()
        );

        let mut cannot_debit = vec![cqr_row7_subsurface_layer(0.0)];
        assert!(
            rebalance_direct_production_no_final_frost_layers_to_storage(0, &mut cannot_debit, 0.0)
                .is_err()
        );

        let mut invalid_top_credit = vec![cqr_row7_subsurface_layer(-1.0)];
        assert!(
            rebalance_direct_production_no_final_frost_layers_to_storage(
                0,
                &mut invalid_top_credit,
                0.0
            )
            .is_err()
        );

        let mut invalid = vec![cqr_row7_subsurface_layer(f64::NAN)];
        assert!(
            rebalance_direct_production_no_final_frost_layers_to_storage(0, &mut invalid, 0.01)
                .is_err()
        );
    }

    fn runner_execution_lock() -> &'static Mutex<()> {
        static RUN_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        RUN_LOCK.get_or_init(|| Mutex::new(()))
    }

    fn r6_test_no_water_temperature() -> DirectPublicationWaterTemperatureOperands {
        DirectPublicationWaterTemperatureOperands {
            meltwater_temperature_c: None,
        }
    }

    fn r6_test_empty_profile() -> DirectPublicationProfileOperands {
        DirectPublicationProfileOperands {
            depth_mm: None,
            porosity_cap_mm: None,
            fc_store_mm: None,
            wp_store_mm: None,
        }
    }

    fn fixture_path(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/cli01")
            .join(name)
    }

    fn copy_fixture_to_temp(source_dir: &Path, prefix: &str) -> PathBuf {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("unix epoch should be before now")
            .as_nanos();
        let destination = std::env::temp_dir().join(format!("{prefix}_{timestamp}"));
        copy_dir_recursive(source_dir, &destination);
        destination
    }

    fn copy_dir_recursive(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).expect("destination directory should be creatable");

        for entry in fs::read_dir(source).expect("source directory should be readable") {
            let entry = entry.expect("directory entry should be readable");
            let source_path = entry.path();
            let destination_path = destination.join(entry.file_name());
            if source_path.is_dir() {
                copy_dir_recursive(&source_path, &destination_path);
            } else {
                fs::copy(&source_path, &destination_path).expect("file copy should succeed");
            }
        }
    }

    fn read_manifest_json(report: &HillslopeRunReport) -> serde_json::Value {
        let manifest_text = fs::read_to_string(&report.manifest_path).unwrap_or_else(|error| {
            panic!(
                "manifest should be readable at {}: {error}",
                report.manifest_path.display()
            )
        });
        serde_json::from_str(&manifest_text)
            .unwrap_or_else(|error| panic!("manifest should parse as JSON: {error}"))
    }

    fn assert_json_i64(document: &serde_json::Value, pointer: &str, expected: i64) {
        let observed = document
            .pointer(pointer)
            .and_then(serde_json::Value::as_i64)
            .unwrap_or_else(|| panic!("missing integer JSON pointer {pointer}"));
        assert_eq!(observed, expected, "unexpected value at {pointer}");
    }

    fn zero_winter_frost_outcome()
    -> openwepp_hillslope_orchestrator::DirectWinterFrostPartitionOutcome {
        openwepp_hillslope_orchestrator::DirectWinterFrostPartitionOutcome {
            active_frost_coupling: false,
            dthaw_after_m: 0.0,
            nft_after: 0.0,
            infcap_frz_m_s: 0.0,
            soil_water_after_frwatc_m: None,
            frwatc_soil_water_before_m: 0.0,
            frwatc_soil_water_after_m: 0.0,
            frwatc_frozen_water_before_m: 0.0,
            frwatc_frozen_water_after_m: 0.0,
            frwatc_freeze_debit_m: 0.0,
            frwatc_thaw_credit_m: 0.0,
            frwatc_net_liquid_delta_m: 0.0,
            frozen_water_after_m: 0.0,
            frost_depth_after_m: 0.0,
            thdp_after_m: 0.0,
            tfrdp_after_m: 0.0,
            tthawd_after_m: 0.0,
            fgthwd_flag_after: 0.0,
            total_fine_layer_count: 0.0,
            conductivity_tilled_w_m_k: 0.0,
            conductivity_untilled_w_m_k: 0.0,
            conductivity_residue_w_m_k: 0.0,
            shadow_total_water_before_m: 0.0,
            shadow_total_water_after_m: 0.0,
            shadow_wb_delta_m: 0.0,
            shadow_frwatc_residual_m: 0.0,
            watpdg_m: 0.0,
            watbtm_m: 0.0,
            layer_projection: Vec::new(),
            layer_shadow_projection: Vec::new(),
            fine_layer_projection: Vec::new(),
        }
    }

    fn stale_frost_layer() -> openwepp_hillslope_orchestrator::DirectSubsurfaceLayerState {
        openwepp_hillslope_orchestrator::DirectSubsurfaceLayerState {
            theta_m: 0.180,
            field_capacity_m: 0.200,
            upper_limit_m: 0.500,
            conductivity_m_s: 1.0e-6,
            depth_m: 0.400,
            residual_theta: 0.050,
            frozen_depth_m: 0.100,
            frozen_water_m: 0.005,
            porosity: 0.5,
            field_capacity_theta: 0.25,
            coca: 1.0,
            lateral_conductivity_m_s: 1.0e-6,
        }
    }

    // WP-2 relocated contract (Codex review, accepted candidate): with the
    // single-solve rewire, clearing stale coarse-layer frost projections on
    // no-final-frost days is the runner authority channel's job
    // (same_day_frost_hydrology_layers with clear_no_final_hydrology_layers),
    // no longer R4A's. Pin it here at its owning boundary.
    #[test]
    fn same_day_frost_hydrology_layers_clear_stale_projection_and_preserve_target() {
        let layers = vec![stale_frost_layer()];
        let target_soil_water_m = 0.230;
        let outcome = zero_winter_frost_outcome();

        let cleared = direct_production_same_day_frost_hydrology_layers(
            0,
            &layers,
            &outcome,
            target_soil_water_m,
            true,
        )
        .expect("no-final-frost clear should succeed");
        assert_eq!(cleared.len(), 1);
        assert_eq!(cleared[0].frozen_depth_m.to_bits(), 0.0_f64.to_bits());
        assert_eq!(cleared[0].frozen_water_m.to_bits(), 0.0_f64.to_bits());
        let aggregate_m: f64 = cleared
            .iter()
            .map(|layer| layer.theta_m + layer.residual_theta * layer.depth_m)
            .sum();
        assert!(
            (aggregate_m - target_soil_water_m).abs() <= 1.0e-9,
            "cleared layers must rebalance liquid aggregate to the lane target: {aggregate_m} vs {target_soil_water_m}"
        );
    }

    #[test]
    fn intval_material_thaw_preserves_layer_basis_until_frwatc_projection() {
        let frozen_depth_m = 0.026_064_975_283_605_526;
        let residual_theta = 0.05;
        let depth_m = 0.4;
        let pre_frost_liquid_m = residual_theta * (depth_m - frozen_depth_m);
        let thaw_credit_m = residual_theta * frozen_depth_m;
        let mut layer = stale_frost_layer();
        layer.theta_m = 0.0;
        layer.depth_m = depth_m;
        layer.residual_theta = residual_theta;
        layer.frozen_depth_m = frozen_depth_m;
        layer.frozen_water_m = thaw_credit_m;
        let layers = vec![layer];
        let mut outcome = zero_winter_frost_outcome();
        outcome.active_frost_coupling = true;
        outcome.soil_water_after_frwatc_m = Some(pre_frost_liquid_m + thaw_credit_m);
        outcome.frwatc_soil_water_before_m = pre_frost_liquid_m;
        outcome.frwatc_soil_water_after_m = pre_frost_liquid_m + thaw_credit_m;
        outcome.frwatc_frozen_water_before_m = thaw_credit_m;
        outcome.frwatc_thaw_credit_m = thaw_credit_m;
        outcome.frwatc_net_liquid_delta_m = thaw_credit_m;

        let unchanged = direct_production_same_day_frost_hydrology_layers(
            0,
            &layers,
            &outcome,
            pre_frost_liquid_m,
            true,
        )
        .expect("material thaw outcome must retain its layer basis until R4W ingress");

        assert_eq!(unchanged, layers);
    }

    #[test]
    fn same_day_frost_hydrology_layers_keep_stale_projection_when_frost_is_final() {
        let layers = vec![stale_frost_layer()];
        let mut outcome = zero_winter_frost_outcome();
        outcome.frost_depth_after_m = 0.050;
        outcome.frozen_water_after_m = 0.002;

        let unchanged =
            direct_production_same_day_frost_hydrology_layers(0, &layers, &outcome, 0.230, true)
                .expect("final-frozen outcome must not clear the layer projection");
        assert_eq!(
            unchanged[0].frozen_depth_m.to_bits(),
            layers[0].frozen_depth_m.to_bits()
        );
        assert_eq!(
            unchanged[0].frozen_water_m.to_bits(),
            layers[0].frozen_water_m.to_bits()
        );
        assert_eq!(unchanged[0].theta_m.to_bits(), layers[0].theta_m.to_bits());
    }

    #[test]
    fn no_irs_p313_actual_intake_has_direct_daily_pmet_scope() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "p313-startup-grid-seed");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write selected startup runfile");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(), run_file: PathBuf::from("p313.run.toml"),
            output_dir: std::env::temp_dir().join("no-irs-p313-intake-only"),
            sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).unwrap();
        let targets = resolve_hillslope_output_targets(&inputs.runfile).unwrap();
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).unwrap();
        let setup = build_static_hillslope_runtime_setup(&request, &inputs, &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor).unwrap();
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).unwrap();
        let lane = setup.execution_state.lane_context.lane;
        let seed = DirectProductionSeedAuthority::from_typed_inputs(&climate, &inputs, &sidecars, 1, lane).unwrap();
        assert_eq!(lane, ExecutionLane::Daily);
        assert_eq!(sidecars.pmetpara.iflget, 2);
        assert!(seed.no_irs_scope.is_some(), "lane={lane:?}, discovery={}, climate={}, paths={:?}, mode={:?}",
            sidecars.discovery_mode, inputs.climate.mode.itemp, sidecars.irrigation_paths, sidecars.pmetpara.iflget);
        let frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries,
            day_count: 2, seed_authority: &seed,
        }).unwrap();
        let builder = DirectProductionDayInputBuilder::new(&climate, &setup.execution_state.climate_span, &seed).unwrap();
        let control = DirectProductionDayInputBuilder::new(&climate, &setup.execution_state.climate_span, &seed).unwrap();
        let mut wrong_run = frame.clone(); wrong_run.identity.run_id += 1;
        let error = builder.build(&wrong_run, 0, 0).expect_err("late run custody rejection");
        assert!(
            error
                .to_string()
                .contains("no_irs.strict_v1_binding_identity"),
            "{error}"
        );
        assert_eq!(builder.build(&frame, 0, 0).unwrap(), control.build(&frame, 0, 0).unwrap(),
            "failed late proof binding must not advance residue/canopy/snow input state");

    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn p313_startup_tillage_projection_feeds_the_actual_wb11_seed_and_disables_frostn() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "p313-startup-grid-seed");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write selected startup runfile");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(),
            run_file: PathBuf::from("p313.run.toml"),
            output_dir: std::env::temp_dir().join("p313-startup-grid-seed"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("p313 inputs");
        assert!(!inputs.soil.ksflag, "p313 INPUT preamble retains ksflag=0");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let setup = build_static_hillslope_runtime_setup(
            &request,
            &inputs,
            &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor,
        )
        .expect("selected startup setup");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate,
            &inputs,
            &sidecars,
            1,
            ExecutionLane::Daily,
        )
        .expect("actual p313 startup seed");
        let lane = &seed.lanes[0];
        assert_eq!(lane.constructor.subsurface_layers.len(), 7);
        assert_eq!(lane.constructor.subsurface_layers.len(), lane.day_input.subsurface.layers.len());
        assert_eq!(
            lane.constructor
                .subsurface_layers
                .iter()
                .map(|layer| layer.depth_m)
                .collect::<Vec<_>>(),
            vec![0.1, 0.1, 0.2, 0.2, 0.2, 0.2, 0.2],
        );
        for layer in &lane.constructor.subsurface_layers {
            assert!(layer.theta_m.is_finite() && layer.field_capacity_m.is_finite());
            assert!(layer.upper_limit_m.is_finite() && layer.conductivity_m_s.is_finite());
        }
        let expected_storage_m = [
            0.016_181_152_974_415_313,
            0.016_181_152_974_415_313,
            0.026_425_719_054_856_44,
            0.021_142_480_501_212_618,
            0.021_142_480_501_212_618,
            0.030_468_463_137_461_623,
            0.030_957_916_728_235_946,
        ];
        for (layer, expected) in lane
            .constructor
            .subsurface_layers
            .iter()
            .zip(expected_storage_m)
        {
            assert!((layer.theta_m - expected).abs() < 1e-15);
        }
        let canonical_source =
            openwepp_hillslope_orchestrator::runtime_inputs::project_typed_soil_wb11_runtime(
                &inputs.soil,
            )
                .expect("canonical p313 normalized source projection");
        assert_eq!(canonical_source.layers.len(), 6);
        for (source_index, source_layer) in canonical_source.layers.iter().enumerate() {
            let selected_indices: &[usize] = if source_index == 0 {
                &[0, 1]
            } else {
                &[source_index + 1]
            };
            for selected_index in selected_indices {
                let selected = &lane.constructor.subsurface_layers[*selected_index];
                assert_eq!(selected.conductivity_m_s.to_bits(), source_layer.ssc_m_s.to_bits());
                assert_eq!(
                    selected.lateral_conductivity_m_s.to_bits(),
                    source_layer.lateral_ssh_m_s.to_bits(),
                    "selected layer {} must retain canonical source {} lateral SSH",
                    selected_index + 1,
                    source_index + 1
                );
            }
        }
        assert_eq!(lane.day_input.snow_frost.startup_frost_dispatch_enabled, Some(false));
        assert!(!lane.day_input.snow_frost.frost_active);
        let frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup
                .execution_state
                .per_ofe_runoff_publication_geometries,
            day_count: 1,
            seed_authority: &seed,
        })
        .expect("one-day selected startup frame");
        let builder = DirectProductionDayInputBuilder::new(
            &climate,
            &setup.execution_state.climate_span,
            &seed,
        )
        .expect("selected startup day builder");
        let actual_cold_day = builder
            .build(&frame, 0, 0)
            .expect("actual selected cold day must build snow output");
        let snow = actual_cold_day
            .snow_coupling_inputs
            .as_ref()
            .expect("actual selected cold day publishes snow coupling output");
        assert!(snow.active_snow_coupling, "the fixture's cold precipitation executes snow");
        assert!(snow.runtime_swe_after_m > 0.0, "cold snow execution retains runtime SWE");
        assert!(
            actual_cold_day.winter_frost_compute_inputs.is_none()
                && actual_cold_day.winter_frost_outcome.is_none(),
            "ksflag=0 skips only FROSTN while retaining the selected cold snow execution"
        );
        let cold = HillslopeDirectClimateDayForcing {
            prcp_m: 0.0,
            tmax_c: -1.0,
            tmin_c: -5.0,
            rad_ly: 0.0,
            vwind_m_s: 0.0,
            wind_deg: 0.0,
            tdpt_c: -5.0,
            timem_s: Vec::new(),
            intsty_m_s: Vec::new(),
        };
        assert!(DirectProductionSnowFrostAuthority::active_forcing(0.0, 0.01)
            .expect("snowpack is an outer WINTER trigger"));
        assert!(!lane
            .day_input
            .snow_frost
            .active_frost_forcing(&cold, 0.0, 0.0)
            .expect("selected ksflag=0 blocks inner FROSTN even when cold"));
        fs::remove_dir_all(run_dir).expect("remove owned fixture copy");
    }

    #[test]
    fn selected_startup_rejects_non_v9002_soil_instead_of_using_compatibility_seed() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "selected-startup-non-v9002");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write selected startup runfile");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(),
            run_file: PathBuf::from("p313.run.toml"),
            output_dir: std::env::temp_dir().join("selected-startup-non-v9002"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let mut inputs = load_hillslope_run_inputs(&request).expect("p313 inputs");
        inputs.soil.datver = openwepp_input_contract::parsers::soil::SoilDatver::V9003;
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let Err(error) = DirectProductionSeedAuthority::from_typed_inputs(
            &climate,
            &inputs,
            &sidecars,
            1,
            ExecutionLane::Daily,
        ) else {
            panic!("selected startup must not silently use the compatibility seed");
        };
        assert!(
            error.to_string().contains("UnsupportedSelectedStartupMode"),
            "{error}"
        );
        fs::remove_dir_all(run_dir).expect("remove owned fixture copy");
    }

    fn assert_p313_compatibility_two_day_executor_carry(
        frame: &mut DirectRunFrame,
        builder: &DirectProductionDayInputBuilder,
    ) {
        let snow_before_day_input = Rc::new(RefCell::new(Vec::new()));
        let committed_frames = Rc::new(RefCell::new(Vec::new()));
        let snow_before_day_input_capture = Rc::clone(&snow_before_day_input);
        let committed_frames_capture = Rc::clone(&committed_frames);
        let execution = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                frame,
                DirectPublicationRunMetadata {
                    run_name: "p313-compatibility-frost-disabled-carry".to_string(),
                    runtime_selection: "direct-production-executor".to_string(),
                    output_policy: "test".to_string(),
                },
                |frame, day_index, lane_index| {
                    snow_before_day_input_capture.borrow_mut().push((
                        day_index,
                        frame.lanes[lane_index].winter_column.snow.clone(),
                    ));
                    let day = builder
                        .build(frame, day_index, lane_index)
                        .map_err(|error| direct_publication_day_input_build_error(&error))?;
                    let snow = day.snow_coupling_inputs.as_ref().expect(
                        "each compatibility day retains the outer WINTER/snow input",
                    );
                    if day_index == 0 {
                        assert!(
                            snow.active_snow_coupling && snow.runtime_swe_after_m > 0.0,
                            "the cold precipitation day executes snow and produces positive SWE"
                        );
                    }
                    assert!(
                        day.winter_frost_compute_inputs.is_none()
                            && day.winter_frost_outcome.is_none(),
                        "day {day_index} skips only FROSTN"
                    );
                    Ok(day)
                },
                |_row, _day_frame| Ok(()),
                |frame, day_index, lane_index| {
                    committed_frames_capture.borrow_mut().push((
                        day_index,
                        frame.lanes[lane_index].winter_column.clone(),
                        frame.lanes[lane_index].subsurface_layers.clone(),
                    ));
                },
            )
            .expect("two compatibility cold days commit through the production executor");
        assert_eq!(execution.report.day_frame_commit_count, 2);
        let snow_before_day_input = snow_before_day_input.borrow();
        let committed_frames = committed_frames.borrow();
        assert_eq!(snow_before_day_input.len(), 2);
        assert_eq!(committed_frames.len(), 2);
        assert_eq!(
            snow_before_day_input[1].1,
            committed_frames[0].1.snow,
            "day 1 must build from day 0's committed snow carry rather than a fresh seed"
        );
        assert!(
            snow_before_day_input[1].1.runtime_swe_m > 0.0,
            "the carried snow state remains positive when day 1 is built"
        );
        for (day_index, winter_column, subsurface_layers) in committed_frames.iter() {
            assert!(
                !winter_column.frost.active_frost_coupling
                    && winter_column.frost.layer_shadows.is_empty()
                    && winter_column.frost.fine_layers.is_empty(),
                "committed day {day_index} has no FROSTN state"
            );
            assert!(subsurface_layers.iter().all(|layer| {
                layer.frozen_depth_m.is_finite()
                    && layer.frozen_water_m.is_finite()
                    && layer.frozen_depth_m.to_bits() == 0.0_f64.to_bits()
                    && layer.frozen_water_m.to_bits() == 0.0_f64.to_bits()
            }), "committed day {day_index} retains exact zero per-layer frozen stores");
        }
    }

    fn assert_compatibility_seed_custody(
        actual_soil_water_m: f64,
        actual_layers: &[DirectSubsurfaceLayerState],
        canonical_seed: &DirectProductionTypedLayerSeed,
    ) {
        assert_eq!(
            actual_soil_water_m.to_bits(),
            canonical_seed.soil_water_m.to_bits(),
            "compatibility seed retains the canonical normalized total store bit-for-bit"
        );
        assert_eq!(
            actual_layers.len(),
            canonical_seed.layers.len(),
            "compatibility seed preserves canonical normalized grid cardinality"
        );
        for (layer_index, (actual, expected)) in actual_layers
            .iter()
            .zip(canonical_seed.layers.iter())
            .enumerate()
        {
            for (field, actual, expected) in [
                ("theta_m", actual.theta_m, expected.theta_m),
                ("field_capacity_m", actual.field_capacity_m, expected.field_capacity_m),
                ("upper_limit_m", actual.upper_limit_m, expected.upper_limit_m),
                ("conductivity_m_s", actual.conductivity_m_s, expected.conductivity_m_s),
                ("depth_m", actual.depth_m, expected.depth_m),
                ("residual_theta", actual.residual_theta, expected.residual_theta),
                ("frozen_depth_m", actual.frozen_depth_m, expected.frozen_depth_m),
                ("frozen_water_m", actual.frozen_water_m, expected.frozen_water_m),
                ("porosity", actual.porosity, expected.porosity),
                ("field_capacity_theta", actual.field_capacity_theta, expected.field_capacity_theta),
                ("coca", actual.coca, expected.coca),
                ("lateral_conductivity_m_s", actual.lateral_conductivity_m_s, expected.lateral_conductivity_m_s),
            ] {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "compatibility layer {} must retain canonical normalized {field} bit-for-bit",
                    layer_index + 1
                );
            }
        }
    }

    #[test]
    fn p313_compatibility_seed_retains_the_normalized_source_grid() {
        let run_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(),
            run_file: PathBuf::from("p313.run.toml"),
            output_dir: std::env::temp_dir().join("p313-compatibility-grid-seed"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("p313 compatibility inputs");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate,
            &inputs,
            &sidecars,
            1,
            ExecutionLane::Daily,
        )
        .expect("compatibility seed");
        assert_eq!(seed.lanes[0].constructor.subsurface_layers.len(), 6);
        let canonical_source =
            openwepp_hillslope_orchestrator::runtime_inputs::project_typed_soil_wb11_runtime(
                &inputs.soil,
            )
            .expect("canonical compatibility normalized source projection");
        let canonical_compatibility_seed = super::direct_production_typed_layer_seed(
            &canonical_source,
            ExecutionLane::Daily,
        )
        .expect("canonical compatibility seed projection");
        assert_compatibility_seed_custody(
            seed.lanes[0].constructor.soil_water_m,
            &seed.lanes[0].constructor.subsurface_layers,
            &canonical_compatibility_seed,
        );
        assert_eq!(
            seed.lanes[0].day_input.snow_frost.startup_frost_dispatch_enabled,
            Some(false),
            "the proven V9002/default/no-operation/zero-frost compatibility conjunction must suppress only FROSTN"
        );
        let setup = build_static_hillslope_runtime_setup(
            &request,
            &inputs,
            &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor,
        )
        .expect("compatibility setup");
        let mut frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries,
            day_count: 2,
            seed_authority: &seed,
        })
        .expect("compatibility frame");
        let initial_frost = &frame.lanes[0].winter_column.frost;
        assert!(
            [
                initial_frost.dfrost_m,
                initial_frost.ws_frz_m,
                initial_frost.frdp_m,
                initial_frost.frwatc_frozen_water_before_m,
                initial_frost.frwatc_frozen_water_after_m,
            ]
            .into_iter()
            .all(|value| value.is_finite() && value.to_bits() == 0.0_f64.to_bits())
        );
        assert!(
            initial_frost.layer_shadows.is_empty() && initial_frost.fine_layers.is_empty(),
            "the compatibility cold start has no hidden per-layer frozen state"
        );
        let builder = DirectProductionDayInputBuilder::new(
            &climate,
            &setup.execution_state.climate_span,
            &seed,
        )
        .expect("compatibility day builder");
        assert_p313_compatibility_two_day_executor_carry(&mut frame, &builder);
    }

    #[test]
    fn compatibility_frost_dispatch_exception_rejects_every_near_miss() {
        let run_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let request = HillslopeRunRequest { run_dir, run_file: PathBuf::from("p313.run.toml"), output_dir: std::env::temp_dir().join("p313-compatibility-frost-near-misses"), sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None };
        let inputs = load_hillslope_run_inputs(&request).expect("p313 inputs");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let frost = openwepp_hillslope_orchestrator::runtime_inputs::project_typed_frost_runtime(&sidecars.frost).expect("frost projection");
        let projection = openwepp_hillslope_orchestrator::runtime_inputs::project_typed_soil_wb11_runtime(&inputs.soil).expect("soil projection");
        let eligible = |soil: &openwepp_input_contract::parsers::soil::SoilProfile, management: &openwepp_input_contract::parsers::management::ManagementParseOutput, projection: &openwepp_hillslope_orchestrator::runtime_inputs::TypedSoilWb11RuntimeProjection, frost, lane, cadence| {
            let seed = super::direct_production_typed_layer_seed(projection, cadence).expect("layer seed");
            super::direct_production_compatibility_frost_dispatch_is_disabled(&super::DirectProductionCompatibilityFrostDispatchInputs {
                soil, management, soil_projection: projection, layer_seed: &seed, frost_projection: &frost,
                execution_lane: cadence, contributor_ofe_count: lane, startup_selected: false,
            })
        };
        assert!(eligible(&inputs.soil, &inputs.management, &projection, frost, 1, ExecutionLane::Daily));
        let selection_seed = super::direct_production_typed_layer_seed(&projection, ExecutionLane::Daily)
            .expect("selected-startup comparison seed");
        assert!(!super::direct_production_compatibility_frost_dispatch_is_disabled(
            &super::DirectProductionCompatibilityFrostDispatchInputs {
                soil: &inputs.soil,
                management: &inputs.management,
                soil_projection: &projection,
                layer_seed: &selection_seed,
                frost_projection: &frost,
                execution_lane: ExecutionLane::Daily,
                contributor_ofe_count: 1,
                startup_selected: true,
            },
        ));
        let mut ksflag = inputs.soil.clone(); ksflag.ksflag = true;
        assert!(!eligible(&ksflag, &inputs.management, &projection, frost, 1, ExecutionLane::Daily));
        let mut version = inputs.soil.clone(); version.datver = openwepp_input_contract::parsers::soil::SoilDatver::V9003;
        assert!(!eligible(&version, &inputs.management, &projection, frost, 1, ExecutionLane::Daily));
        assert!(!eligible(&inputs.soil, &inputs.management, &projection, frost, 2, ExecutionLane::Daily));
        assert!(!eligible(&inputs.soil, &inputs.management, &projection, frost, 1, ExecutionLane::Hourly));
        let cutoff = openwepp_hillslope_orchestrator::STARTUP_SCON_CONDUCTIVITY_ESTIMATION_CUTOFF_MM_H / 3.6e6;
        for value in [cutoff, cutoff * 0.5, f64::NAN] { let mut candidate = projection.clone(); candidate.layers[0].ssc_m_s = value; assert!(!eligible(&inputs.soil, &inputs.management, &candidate, frost, 1, ExecutionLane::Daily)); }
        let mut operation = inputs.management.clone(); operation.section_counts.nop = 1;
        assert!(!eligible(&inputs.soil, &operation, &projection, frost, 1, ExecutionLane::Daily));
        let mut surface = inputs.management.clone(); surface.section_counts.nseq = 1;
        assert!(!eligible(&inputs.soil, &surface, &projection, frost, 1, ExecutionLane::Daily));
        let mut operation_registry = inputs.management.clone();
        operation_registry.registries.operations.push(
            openwepp_input_contract::parsers::management::OperationScenario {
                meta: openwepp_input_contract::parsers::management::ScenarioMeta {
                    name: "compatibility-negative-operation".to_string(),
                    description: [String::new(), String::new(), String::new()],
                    landuse: 1,
                },
                data: openwepp_input_contract::parsers::management::OperationScenarioData::Cropland(
                    openwepp_input_contract::parsers::management::OperationCroplandData {
                        mfo1: 0.0, mfo2: 0.0, numof: 0, pcode: 0, cltpos: None,
                        effect_line: Vec::new(), extension_lines: Vec::new(),
                    },
                ),
            },
        );
        assert!(!eligible(&inputs.soil, &operation_registry, &projection, frost, 1, ExecutionLane::Daily));
        let mut surface_registry = inputs.management.clone();
        surface_registry.registries.surfaces.push(
            openwepp_input_contract::parsers::management::SurfaceScenario {
                meta: openwepp_input_contract::parsers::management::ScenarioMeta {
                    name: "compatibility-negative-surface".to_string(),
                    description: [String::new(), String::new(), String::new()],
                    landuse: 1,
                },
                ntill: 0,
                operations: Vec::new(),
            },
        );
        assert!(!eligible(&inputs.soil, &surface_registry, &projection, frost, 1, ExecutionLane::Daily));
        let mut aggregate = frost; aggregate.ws_frz_m = f64::from_bits(1);
        assert!(!eligible(&inputs.soil, &inputs.management, &projection, aggregate, 1, ExecutionLane::Daily));
        let mut aggregate_frdp = frost; aggregate_frdp.frdp_m = f64::from_bits(1);
        assert!(!eligible(&inputs.soil, &inputs.management, &projection, aggregate_frdp, 1, ExecutionLane::Daily));
        let mut frozen_projection = projection.clone();
        let mut frozen_seed = super::direct_production_typed_layer_seed(&frozen_projection, ExecutionLane::Daily).expect("layer seed");
        frozen_seed.layers[0].frozen_water_m = f64::from_bits(1);
        assert!(!super::direct_production_compatibility_frost_dispatch_is_disabled(&super::DirectProductionCompatibilityFrostDispatchInputs {
            soil: &inputs.soil, management: &inputs.management, soil_projection: &frozen_projection,
            layer_seed: &frozen_seed, frost_projection: &frost, execution_lane: ExecutionLane::Daily,
            contributor_ofe_count: 1, startup_selected: false,
        }));
        frozen_projection.layers.clear();
        let empty_seed = super::direct_production_typed_layer_seed(&projection, ExecutionLane::Daily).expect("nonempty comparison seed");
        assert!(!super::direct_production_compatibility_frost_dispatch_is_disabled(&super::DirectProductionCompatibilityFrostDispatchInputs {
            soil: &inputs.soil, management: &inputs.management, soil_projection: &frozen_projection,
            layer_seed: &empty_seed, frost_projection: &frost, execution_lane: ExecutionLane::Daily,
            contributor_ofe_count: 1, startup_selected: false,
        }));
        assert!(!openwepp_hillslope_orchestrator::startup_scon_conductivity_estimation_is_absent(f64::NAN, 1.0e-6));
    }

    #[test]
    fn baseline_idat_tlive_p313_temp_runfile_reaches_actual_wb15_consumer() {
        let _capture = BaselineIdatTliveTestReceiptCaptureGuard::enable();
        reset_baseline_idat_tlive_test_receipts();
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "baseline_idat_tlive_p313");
        let run_path = run_dir.join("p313.run.toml");
        let mut runfile = fs::read_to_string(&run_path).expect("read temporary p313 runfile");
        runfile = runfile.replace(
            "[inputs]",
            "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
        );
        fs::write(&run_path, runfile).expect("write temporary baseline-IDAT selector");

        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(), run_file: PathBuf::from("p313.run.toml"),
            output_dir: run_dir.join("baseline-idat-tlive-output"),
            sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("selected runfile must load");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let setup = build_static_hillslope_runtime_setup(
            &request, &inputs, &sidecars, HillslopeRuntimeSelection::DirectProductionExecutor,
        ).expect("direct setup");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate, &inputs, &sidecars, 1, setup.execution_state.lane_context.lane,
        ).expect("baseline-IDAT seed authority");
        let frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries,
            day_count: 2, seed_authority: &seed,
        }).expect("frame");
        let builder = DirectProductionDayInputBuilder::new(
            &climate, &setup.execution_state.climate_span, &seed,
        ).expect("builder");
        let mut wrong_run = frame.clone();
        wrong_run.identity.run_id += 1;
        let error = builder.build(&wrong_run, 0, 0).expect_err("late receipt rollback");
        assert!(
            error
                .to_string()
                .contains("no_irs.strict_v1_binding_identity"),
            "{error}"
        );
        assert_eq!(
            builder.baseline_idat_tlive_receipts.borrow()[0],
            BaselineIdatTliveReceipt::COLD_START,
            "a post-consumption custody failure must not advance TLIVE history"
        );
        let day = builder.build(&frame, 0, 0).expect("day zero WB15 input");
        assert!(builder.stage_baseline_idat_tlive_candidate(0, 0).is_err(),
            "a pending day cannot be replayed");
        assert!(builder.reconcile_baseline_idat_tlive_receipts(1).is_err(),
            "terminal reconciliation rejects a pending candidate");
        assert_eq!(
            builder.baseline_idat_tlive_receipts.borrow()[0].committed_tlive_kg_m2.to_bits(),
            0.0_f64.to_bits(),
            "the prior committed baseline TLIVE, not vdmt, feeds WB15"
        );
        assert_eq!(day.interception_m.to_bits(), 0.0_f64.to_bits(),
            "zero-increment baseline-IDAT tlive must reach the actual WB15 consumer without vdmt fallback");
        let mut receipts = take_baseline_idat_tlive_test_receipts();
        assert_eq!(receipts.len(), 2, "the failed late build and successful retry each reach the actual pre-growth consumer");
        let mut receipt = receipts.pop().expect("actual pre-growth arithmetic receipt");
        receipt["wb15"] = serde_json::json!({
            "interception_m": day.interception_m,
            "interception_bits": day.interception_m.to_bits(),
            "receipt_pending_after_build": builder.baseline_idat_tlive_receipts.borrow()[0].pending_day_index,
            "receipt_count_after_build": builder.baseline_idat_tlive_receipts.borrow()[0].committed_day_count,
        });
        if let Some(path) = std::env::var_os("NEXTEST_OPENWEPP_TLIVE_RECEIPT_CAPTURE_PATH") {
            fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&receipt).expect("serialize TLIVE receipt")))
                .expect("write requested TLIVE receipt capture");
        }
        eprintln!("TLIVE_RECEIPT={}", serde_json::to_string(&receipt).expect("serialize TLIVE receipt"));
        builder.commit_baseline_idat_tlive_after_day(0, 0);
        assert!(builder.stage_baseline_idat_tlive_candidate(2, 0).is_err(),
            "a committed day count cannot skip a calendar day");
        assert!(builder.reconcile_baseline_idat_tlive_receipts(2).is_err(),
            "terminal reconciliation rejects a missing final committed day");
    }

    #[test]
    fn selected_startup_tillage_oracle_pair_reaches_actual_residue_consumer() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "selected-startup-residue-wcf");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("read p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write selected startup runfile");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(),
            run_file: PathBuf::from("p313.run.toml"),
            output_dir: run_dir.join("selected-startup-residue-wcf-output"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("selected inputs");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let setup = build_static_hillslope_runtime_setup(
            &request,
            &inputs,
            &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor,
        )
        .expect("selected setup");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate,
            &inputs,
            &sidecars,
            1,
            setup.execution_state.lane_context.lane,
        )
        .expect("selected seed");
        let mut frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup
                .execution_state
                .per_ofe_runoff_publication_geometries,
            day_count: 1,
            seed_authority: &seed,
        })
        .expect("selected frame");
        // `selected-startup-residue-wcf-v1` is a bounded synthetic current
        // state on the real selected runner path, not a claim about the
        // untouched p313 fixture chronology.
        let first = &mut frame.lanes[0].subsurface_layers[0];
        first.theta_m = 0.02;
        first.residual_theta = 0.10;
        first.frozen_depth_m = 0.04;
        first.porosity = 0.40;
        let second = &mut frame.lanes[0].subsurface_layers[1];
        second.theta_m = 0.04;
        second.residual_theta = 0.20;
        second.frozen_depth_m = 0.01;
        second.porosity = 0.60;
        frame.lanes[0].water.soil_water_m = frame.lanes[0]
            .raw_liquid_soil_water_m()
            .expect("oracle current stores have a valid aggregate liquid carry");
        let builder = DirectProductionDayInputBuilder::new(
            &climate,
            &setup.execution_state.climate_span,
            &seed,
        )
        .expect("selected builder");
        let day = builder.build(&frame, 0, 0).expect("selected residue consumer input");
        let observed = day
            .decomposition_inputs
            .as_ref()
            .expect("actual selected cropland residue consumer")
            .water_stress_fraction;
        assert!(
            (observed - 0.714_285_714_285_714_3).abs() < 1.0e-15,
            "actual selected residue consumer WCF={observed}"
        );
        fs::remove_dir_all(run_dir).expect("remove owned fixture copy");
    }

    #[test]
    fn baseline_idat_tlive_p313_actual_optin_trajectory_completes() {
        let _execution_guard = runner_execution_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _capture = MofeMiTestOperandCaptureGuard::enable();
        reset_mofe_mi_test_operand_captures();
        let _zero_k_capture = ZeroKSourceTestCaptureGuard::enable();
        reset_zero_k_source_test_captures();
        let _tlive_capture = BaselineIdatTliveTestReceiptCaptureGuard::enable();
        reset_baseline_idat_tlive_test_receipts();
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let default_run_dir = copy_fixture_to_temp(&source, "compatibility_p313_day74_control");
        let default_result = execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: default_run_dir.clone(),
                run_file: PathBuf::from("p313.run.toml"),
                output_dir: default_run_dir.join("compatibility-day74-output"),
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery: false,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            HillslopeRuntimeSelectionPolicy::new(
                HillslopeRuntimeSelection::DirectProductionExecutor,
                HillslopeDefaultRuntimeActivation::default(),
            ),
        )
        ;
        let default_report = default_result.unwrap_or_else(|error| {
            panic!("actual compatibility p313 execution must complete the full trajectory: {error}")
        });
        let default_manifest = read_manifest_json(&default_report);
        assert_json_i64(&default_manifest, "/execution_provenance/executed_day_count", 2191);
        assert_json_i64(&default_manifest, "/wb13_publication/row_count", 2191);
        assert_eq!(default_manifest.pointer("/wb13_publication/sim_day_index_monotonic").and_then(serde_json::Value::as_bool), Some(true));
        let compatibility_operands = take_mofe_mi_test_operand_captures();
        MofeMiTestOperandCaptureGuard::capture_through_day(83);
        let run_dir = copy_fixture_to_temp(&source, "baseline_idat_tlive_p313_day74");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("read temporary p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write temporary baseline-IDAT selector");

        let optin_report = execute_hillslope_run_with_runtime_policy(
            &HillslopeRunRequest {
                run_dir: run_dir.clone(),
                run_file: PathBuf::from("p313.run.toml"),
                output_dir: run_dir.join("baseline-idat-tlive-day74-output"),
                sidecar_policy: SidecarPolicy::Compat,
                legacy_sidecar_discovery: false,
                manifest_path: None,
            },
            &["openwepp-cli-hill".to_string()],
            HillslopeRuntimeSelectionPolicy::new(
                HillslopeRuntimeSelection::DirectProductionExecutor,
                HillslopeDefaultRuntimeActivation::default(),
            ),
        )
        .unwrap_or_else(|error| panic!("actual opt-in p313 execution must complete the full trajectory: {error}"));
        let optin_operands = take_mofe_mi_test_operand_captures();
        let optin_zero_k_sources = take_zero_k_source_test_captures();
        let optin_tlive_receipts = take_baseline_idat_tlive_test_receipts();
        assert!(optin_report.output_pass.is_file());
        let manifest = read_manifest_json(&optin_report);
        assert_json_i64(&manifest, "/execution_provenance/executed_day_count", 2191);
        assert_json_i64(&manifest, "/wb13_publication/row_count", 2191);
        assert_eq!(
            manifest.pointer("/wb13_publication/sim_day_index_monotonic").and_then(serde_json::Value::as_bool),
            Some(true),
            "completed full chronology must retain monotonic publication keys"
        );
        let provenance_path = optin_report
            .output_pass
            .parent()
            .expect("published PASS parent")
            .join("H313.water-balance-provenance.jsonl");
        let provenance = fs::read_to_string(&provenance_path)
            .unwrap_or_else(|error| panic!("actual full-run water-balance provenance at {}: {error}", provenance_path.display()));
        let rows = provenance.lines().map(|line| serde_json::from_str::<serde_json::Value>(line).expect("provenance row JSON")).collect::<Vec<_>>();
        assert_eq!(rows.len(), 2191, "full chronology provenance rows");
        for (offset, row) in rows.iter().enumerate() {
            assert_eq!(row["sim_day_index"].as_u64(), Some((offset + 1) as u64));
        }
        let capture = serde_json::json!({
            "schema": "openwepp-zero-k-p313-mofe-identity-completion-v3",
            "compatibility_manifest": default_report.manifest_path,
            "optin_manifest": optin_report.manifest_path,
            "compatibility_precheck_operands": compatibility_operands,
            "optin_precheck_operands": optin_operands,
            "optin_actual_zero_k_sources": optin_zero_k_sources,
            "optin_actual_tlive_receipts": optin_tlive_receipts,
        });
        if let Some(path) = std::env::var_os("NEXTEST_OPENWEPP_ZERO_K_MI_CAPTURE_PATH") {
            fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&capture).expect("serialize M-I RED capture")))
                .expect("write requested M-I RED capture");
        }
        eprintln!("ZERO_K_MI_COMPLETION_CAPTURE={}", serde_json::to_string(&capture).expect("serialize M-I completion capture"));
    }

    #[test]
    fn interception_biomass_mode_absent_and_explicit_compatibility_are_identical_and_unknown_fails() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam/p313.run.toml");
        let absent = fs::read_to_string(&source).expect("p313 runfile");
        let explicit = absent.replace(
            "[inputs]",
            "interception_biomass_mode = \"compatibility_vdmt\"\n[inputs]",
        );
        let absent_document: HillslopeRunfileDocument = toml::from_str(&absent).expect("absent selector");
        let explicit_document: HillslopeRunfileDocument = toml::from_str(&explicit).expect("explicit compatibility selector");
        assert_eq!(absent_document.interception_biomass_mode, InterceptionBiomassMode::CompatibilityVdmt);
        assert_eq!(explicit_document.interception_biomass_mode, InterceptionBiomassMode::CompatibilityVdmt);
        let invalid = absent.replace(
            "[inputs]",
            "interception_biomass_mode = \"not_a_lane\"\n[inputs]",
        );
        assert!(toml::from_str::<HillslopeRunfileDocument>(&invalid).is_err(),
            "only contract selector spellings are admitted");
    }

    #[test]
    fn compatibility_vdmt_absent_and_explicit_build_bit_identical_p313_day_input() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let build = |explicit: bool| {
            let run_dir = copy_fixture_to_temp(&source, "compatibility_vdmt_runtime");
            let run_path = run_dir.join("p313.run.toml");
            if explicit {
                let runfile = fs::read_to_string(&run_path).expect("p313 runfile").replace(
                    "[inputs]",
                    "interception_biomass_mode = \"compatibility_vdmt\"\n[inputs]",
                );
                fs::write(&run_path, runfile).expect("explicit compatibility selector");
            }
            let request = HillslopeRunRequest { run_dir: run_dir.clone(), run_file: PathBuf::from("p313.run.toml"), output_dir: run_dir.join("output"), sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None };
            let inputs = load_hillslope_run_inputs(&request).expect("compatibility inputs");
            let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
            let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
            let setup = build_static_hillslope_runtime_setup(&request, &inputs, &sidecars, HillslopeRuntimeSelection::DirectProductionExecutor).expect("setup");
            let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
            let seed = DirectProductionSeedAuthority::from_typed_inputs(&climate, &inputs, &sidecars, 1, setup.execution_state.lane_context.lane).expect("seed");
            let frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs { output_hillslope_id: targets.output_hillslope_id, lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2, runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries, day_count: 1, seed_authority: &seed }).expect("frame");
            let builder = DirectProductionDayInputBuilder::new(&climate, &setup.execution_state.climate_span, &seed).expect("builder");
            let day = builder.build(&frame, 0, 0).expect("day input");
            let perennial = day.perennial_growth_inputs.expect("perennial input");
            (day.interception_m.to_bits(), day.canopy_cover_fraction.expect("canopy").to_bits(), perennial.state_before.live_biomass_kg_m2.to_bits(), perennial.state_before.interception_live_biomass_kg_m2.to_bits())
        };
        assert_eq!(build(false), build(true));
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn baseline_idat_tlive_admission_matrix_rejects_all_non_identity_mutations() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "baseline_idat_tlive_admission_matrix");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path).expect("p313 runfile").replace(
            "[inputs]",
            "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
        );
        fs::write(&run_path, runfile).expect("baseline selector");
        let request = HillslopeRunRequest { run_dir, run_file: PathBuf::from("p313.run.toml"), output_dir: std::env::temp_dir().join("tlive-admission"), sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None };
        let inputs = load_hillslope_run_inputs(&request).expect("p313 inputs");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(&climate, &inputs, &sidecars, 1, ExecutionLane::Daily).expect("p313 seed");
        direct_production_validate_baseline_idat_tlive_scope(&inputs, ExecutionLane::Daily, 1, &seed.lanes).expect("unmutated p313 admits");
        let reject = |lanes: Vec<DirectProductionLaneSeedAuthority>, lane, count| {
            assert!(direct_production_validate_baseline_idat_tlive_scope(&inputs, lane, count, &lanes).is_err());
        };
        for mutate in [
            |crop: &mut DirectProductionGrowthCropAuthority| crop.beinp = 1.0,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.beinp = f64::NAN,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.yld = None,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.yld = Some(1.0),
            |crop: &mut DirectProductionGrowthCropAuthority| crop.yld = Some(f64::NAN),
            |crop: &mut DirectProductionGrowthCropAuthority| crop.schedule_imngmt = 1,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.imngmt = 1,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.mgtopt = 2,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.jdplt = 1,
            |crop: &mut DirectProductionGrowthCropAuthority| crop.jdstop = 1,
        ] {
            let mut lanes = seed.lanes.clone();
            mutate(&mut lanes[0].day_input.growth.slots[0].crops[0]);
            reject(lanes, ExecutionLane::Daily, 1);
        }
        reject(seed.lanes.clone(), ExecutionLane::Hourly, 1);
        reject(seed.lanes.clone(), ExecutionLane::Daily, 2);
        let mut different_itype = seed.lanes.clone();
        let mut repeated = different_itype[0].day_input.growth.slots[0].clone();
        repeated.year_in_rotation += 1;
        repeated.crops[0].itype += 1;
        different_itype[0].day_input.growth.slots.push(repeated);
        reject(different_itype, ExecutionLane::Daily, 1);
        let mut same_itype = seed.lanes.clone();
        let mut repeated = same_itype[0].day_input.growth.slots[0].clone();
        repeated.year_in_rotation += 1;
        same_itype[0].day_input.growth.slots.push(repeated);
        direct_production_validate_baseline_idat_tlive_scope(&inputs, ExecutionLane::Daily, 1, &same_itype)
            .expect("identical repeated itype schedule remains admitted");
        let mut native = seed.lanes.clone();
        native[0].day_input.growth.slots[0].crops[0].forest_phenology = Some(
            DirectProductionForestPhenologyAuthority {
                summer_foliar_biomass_kg_m2: 1.0,
                evergreen_fraction: 0.0,
                structural_canopy_cover_fraction: 0.0,
                structural_biomass_kg_m2: 0.0,
                minimum_temperature_inactive_c: 0.0,
                minimum_temperature_unconstrained_c: 1.0,
                vapor_pressure_deficit_unconstrained_pa: 0.0,
                vapor_pressure_deficit_inactive_pa: 1.0,
                photoperiod_inactive_hours: 0.0,
                photoperiod_unconstrained_hours: 1.0,
            },
        );
        reject(native, ExecutionLane::Daily, 1);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn baseline_idat_tlive_commits_only_after_executor_frame_commit_and_retries() {
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "baseline_idat_tlive_executor_commit");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path)
            .expect("read temporary p313 runfile")
            .replace(
                "[inputs]",
                "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
            );
        fs::write(&run_path, runfile).expect("write temporary baseline-IDAT selector");
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(), run_file: PathBuf::from("p313.run.toml"),
            output_dir: run_dir.join("baseline-idat-tlive-output"),
            sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).expect("inputs");
        let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("targets");
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).expect("sidecars");
        let setup = build_static_hillslope_runtime_setup(
            &request, &inputs, &sidecars, HillslopeRuntimeSelection::DirectProductionExecutor,
        ).expect("setup");
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).expect("climate");
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate, &inputs, &sidecars, 1, setup.execution_state.lane_context.lane,
        ).expect("seed");
        let mut frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries,
            day_count: 1, seed_authority: &seed,
        }).expect("one-day frame");
        let frame_before_failure = frame.clone();
        let startup_layers_before_failure = frame_before_failure.lanes[0].subsurface_layers.clone();
        let groundwater_before_failure = frame_before_failure.groundwater;
        assert_eq!(
            frame_before_failure.lanes[0].subsurface_layers.len(),
            7,
            "selected startup transaction begins with the admitted seven-layer grid"
        );
        let builder = DirectProductionDayInputBuilder::new(
            &climate, &setup.execution_state.climate_span, &seed,
        ).expect("builder");
        assert!(reject_baseline_idat_tlive_laned_active(true, &builder).is_err(),
            "the direct production Lane-D guard rejects the strict TLIVE receipt lane");
        let metadata = DirectPublicationRunMetadata {
            run_name: "baseline-idat-tlive-transaction".to_string(),
            runtime_selection: "direct-production-executor".to_string(),
            output_policy: "test".to_string(),
        };
        let failed = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame, metadata.clone(),
                |frame, day_index, lane_index| builder.build(frame, day_index, lane_index)
                    .map_err(|error| direct_publication_day_input_build_error(&error)),
                |_row, _day_frame| Err(DirectRuntimeError::PublicationSinkFailure {
                    detail: "intentional late consumer failure".to_string(),
                }),
                |_frame, day_index, lane_index| builder.commit_baseline_idat_tlive_after_day(day_index, lane_index),
            );
        assert!(failed.is_err(), "late consumer must reject the whole day");
        assert_eq!(
            frame.lanes[0].subsurface_layers, startup_layers_before_failure,
            "late sink failure must retain every selected startup-grid layer and store"
        );
        assert_eq!(frame.groundwater, groundwater_before_failure,
            "late sink failure must not advance carried groundwater state");
        assert_eq!(frame.lanes[0].subsurface_layers.len(), 7,
            "late sink failure retains selected seven-grid custody");
        let pending_before_rollback = builder.baseline_idat_tlive_receipts.borrow()[0];
        builder.rollback_baseline_idat_tlive_pending_candidates();
        let after_rollback = builder.baseline_idat_tlive_receipts.borrow()[0];
        assert_eq!(after_rollback, BaselineIdatTliveReceipt::COLD_START);
        let succeeded = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame, metadata.clone(),
                |frame, day_index, lane_index| builder.build(frame, day_index, lane_index)
                    .map_err(|error| direct_publication_day_input_build_error(&error)),
                |_row, _day_frame| Ok(()),
                |_frame, day_index, lane_index| builder.commit_baseline_idat_tlive_after_day(day_index, lane_index),
            );
        assert!(succeeded.is_ok(), "retry after failed consumer must commit the day");
        let retry_frame = frame.clone();
        let uninterrupted_builder = DirectProductionDayInputBuilder::new(
            &climate,
            &setup.execution_state.climate_span,
            &seed,
        )
        .expect("fresh uninterrupted builder");
        let mut uninterrupted_frame = frame_before_failure.clone();
        DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut uninterrupted_frame,
                metadata.clone(),
                |frame, day_index, lane_index| uninterrupted_builder
                    .build(frame, day_index, lane_index)
                    .map_err(|error| direct_publication_day_input_build_error(&error)),
                |_row, _day_frame| Ok(()),
                |_frame, day_index, lane_index| {
                    uninterrupted_builder.commit_baseline_idat_tlive_after_day(day_index, lane_index);
                },
            )
            .expect("uninterrupted selected frame commits");
        assert_eq!(
            retry_frame, uninterrupted_frame,
            "retry and uninterrupted selected workflows retain identical seven-grid custody"
        );
        let receipt = builder.baseline_idat_tlive_receipts.borrow()[0];
        assert_eq!(receipt.committed_day_count, 1);
        assert_eq!(receipt.pending_day_index, None);
        let transaction = serde_json::json!({
            "schema": "openwepp-baseline-idat-tlive-test-transaction-v1",
            "late_post_consumption_failure": true,
            "pending_before_rollback": pending_before_rollback.pending_day_index,
            "count_before_rollback": pending_before_rollback.committed_day_count,
            "after_rollback": {"pending": after_rollback.pending_day_index, "count": after_rollback.committed_day_count},
            "retry_after_successful_executor_commit": {"pending": receipt.pending_day_index, "count": receipt.committed_day_count}
        });
        if let Some(path) = std::env::var_os("NEXTEST_OPENWEPP_TLIVE_TRANSACTION_CAPTURE_PATH") {
            fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&transaction).expect("serialize TLIVE transaction")))
                .expect("write requested TLIVE transaction capture");
        }
        eprintln!("TLIVE_TRANSACTION={}", serde_json::to_string(&transaction).expect("serialize TLIVE transaction"));
    }

    #[test]
    fn baseline_idat_tlive_real4_receipt_rejects_cast_overflow_before_zero_multiply() {
        let before = DirectGrowthStateSurface {
            canopy_cover_fraction: 0.3,
            leaf_area_index: 1.0,
            ..DirectGrowthStateSurface::zero()
        };
        let mut inputs = DirectGrowthInputs::zero_with_demand(DeferredEtDemand);
        inputs.temperature_max_c = 20.0;
        inputs.temperature_min_c = 10.0;
        inputs.btemp = 0.0;
        inputs.otemp = 30.0;
        inputs.water_stress = 1.0;
        inputs.extnct = 0.5;
        inputs.beinp = 0.0;
        inputs.radiation_mj_m2 = 18.0;
        let f64_receipt = baseline_idat_tlive_zero_increment_receipt_f64(before, &inputs)
            .expect("positive-GDD f64 zero-BE receipt");
        let f32_receipt = baseline_idat_tlive_zero_increment_receipt_f32(before, &inputs)
            .expect("positive-GDD REAL*4 zero-BE receipt");
        assert!(f64_receipt.gdd > 0.0 && f64_receipt.reg > 0.0 && f64_receipt.par > 0.0);
        assert!(f32_receipt.gdd > 0.0 && f32_receipt.reg > 0.0 && f32_receipt.par > 0.0);
        assert_eq!(f64_receipt.ddm.to_bits(), 0.0_f64.to_bits());
        assert_eq!(f32_receipt.ddm.to_bits(), 0.0_f32.to_bits());
        inputs.radiation_mj_m2 = f64::MAX;
        assert!(baseline_idat_tlive_zero_increment_receipt_f32(before, &inputs).is_err(),
            "a finite f64 operand that overflows default REAL*4 must not be hidden by BEINP=0");
    }

    /// Fixed diagnostic protocol; denominator is input builds, not completed OFE-days.
    #[test]
    #[ignore = "explicit frozen release builder cost measurement only"]
    #[allow(clippy::assertions_on_constants)]
    fn baseline_idat_tlive_fixed_release_builder_cost() {
        assert!(!cfg!(debug_assertions), "release build required");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, "baseline_idat_tlive_fixed_cost");
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path).unwrap()
            .replace("[inputs]", "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]");
        fs::write(run_path, runfile).unwrap();
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(), run_file: PathBuf::from("p313.run.toml"),
            output_dir: std::env::temp_dir().join("no-irs-p313-intake-only"),
            sidecar_policy: SidecarPolicy::Compat, legacy_sidecar_discovery: false, manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).unwrap();
        let targets = resolve_hillslope_output_targets(&inputs.runfile).unwrap();
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &targets).unwrap();
        let setup = build_static_hillslope_runtime_setup(&request, &inputs, &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor).unwrap();
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).unwrap();
        let lane = setup.execution_state.lane_context.lane;
        let seed = DirectProductionSeedAuthority::from_typed_inputs(&climate, &inputs, &sidecars, 1, lane).unwrap();
        assert_eq!(lane, ExecutionLane::Daily);
        assert_eq!(sidecars.pmetpara.iflget, 2);
        assert!(seed.no_irs_scope.is_some(), "lane={lane:?}, discovery={}, climate={}, paths={:?}, mode={:?}",
            sidecars.discovery_mode, inputs.climate.mode.itemp, sidecars.irrigation_paths, sidecars.pmetpara.iflget);
        let frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: targets.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup.execution_state.per_ofe_runoff_publication_geometries,
            day_count: 2, seed_authority: &seed,
        }).unwrap();
        reset_baseline_idat_tlive_test_receipts();
        assert_eq!(baseline_idat_tlive_test_receipt_count(), 0, "cost protocol starts with capture disabled");
        let run = || {
            let builder = DirectProductionDayInputBuilder::new(&climate, &setup.execution_state.climate_span, &seed).unwrap();
            std::hint::black_box(builder.build(&frame, 0, 0).unwrap());
        };
        run();
        for batch in 0..5 {
            let start = std::time::Instant::now();
            for _ in 0..2000 { run(); }
            println!("batch={batch} input_builds=2000 wall_ns={}", start.elapsed().as_nanos());
        }
        assert_eq!(baseline_idat_tlive_test_receipt_count(), 0, "cost protocol must not allocate test receipt JSON");
    }

    /// Fixed release-cost unit: one successful real p313 prefix through day
    /// index 82. The bounded frame is test-only; climate and physical fixture
    /// bytes remain the actual parsed p313 inputs.
    #[test]
    #[ignore = "explicit frozen release p313 prefix cost measurement only"]
    #[allow(clippy::assertions_on_constants)]
    fn baseline_idat_tlive_fixed_release_p313_prefix_cost() {
        baseline_idat_tlive_fixed_release_p313_cost(
            83,
            "baseline_idat_tlive_prefix_cost",
            "p313-prefix-cost",
            "prefix.wat.parquet",
            "prefix.pass.parquet",
            "prefix.water-balance.jsonl",
            "prefix_output_dir",
        );
    }

    /// Fixed release-cost unit: the complete real p313 trajectory. The frame,
    /// selector, streaming targets, and parsed fixture inputs are unchanged.
    #[test]
    #[ignore = "explicit frozen release p313 full-trajectory cost measurement only"]
    #[allow(clippy::assertions_on_constants)]
    fn baseline_idat_tlive_fixed_release_p313_trajectory_cost() {
        baseline_idat_tlive_fixed_release_p313_cost(
            2_191,
            "baseline_idat_tlive_trajectory_cost",
            "p313-trajectory-cost",
            "trajectory.wat.parquet",
            "trajectory.pass.parquet",
            "trajectory.water-balance.jsonl",
            "trajectory_output_dir",
        );
    }

    #[allow(clippy::assertions_on_constants, clippy::too_many_lines)]
    fn baseline_idat_tlive_fixed_release_p313_cost(
        day_count: usize,
        temporary_run_label: &str,
        run_name: &str,
        wat_name: &str,
        pass_name: &str,
        water_balance_name: &str,
        output_dir_marker: &str,
    ) {
        assert!(!cfg!(debug_assertions), "release build required");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/disturbed_burn/forest_high_severity_loam");
        let run_dir = copy_fixture_to_temp(&source, temporary_run_label);
        let run_path = run_dir.join("p313.run.toml");
        let runfile = fs::read_to_string(&run_path).unwrap().replace(
            "[inputs]",
            "interception_biomass_mode = \"baseline_idat_tlive\"\n[inputs]",
        );
        fs::write(&run_path, runfile).unwrap();
        let request = HillslopeRunRequest {
            run_dir: run_dir.clone(),
            run_file: PathBuf::from("p313.run.toml"),
            output_dir: run_dir.join("unused-cli-output"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let inputs = load_hillslope_run_inputs(&request).unwrap();
        let output = resolve_hillslope_output_targets(&inputs.runfile).unwrap();
        let sidecars = resolve_hillslope_sidecars(&request, &inputs, &output).unwrap();
        let setup = build_static_hillslope_runtime_setup(
            &request,
            &inputs,
            &sidecars,
            HillslopeRuntimeSelection::DirectProductionExecutor,
        )
        .unwrap();
        let climate = build_hillslope_climate_runtime_request(&inputs.climate).unwrap();
        let seed = DirectProductionSeedAuthority::from_typed_inputs(
            &climate,
            &inputs,
            &sidecars,
            1,
            setup.execution_state.lane_context.lane,
        )
        .unwrap();
        let mut frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
            output_hillslope_id: output.output_hillslope_id,
            lane_areas_m2: &setup.execution_state.per_ofe_lane_areas_m2,
            runoff_publication_geometries: &setup
                .execution_state
                .per_ofe_runoff_publication_geometries,
            day_count,
            seed_authority: &seed,
        })
        .unwrap();
        frame
            .configure_groundwater(
                direct_groundwater_authority_from_gwcoeff(&sidecars.gwcoeff).unwrap(),
            )
            .unwrap();
        let builder = DirectProductionDayInputBuilder::new(
            &climate,
            &setup.execution_state.climate_span,
            &seed,
        )
        .unwrap();
        reset_baseline_idat_tlive_test_receipts();
        let targets = DirectPublicationStreamingTargets {
            wat: Some(run_dir.join(wat_name)),
            wat_subhourly: None,
            pass_parquet: Some(run_dir.join(pass_name)),
            water_balance_provenance_jsonl: Some(run_dir.join(water_balance_name)),
        };
        let retained = execute_direct_publication_stream(
            &mut frame,
            DirectPublicationRunMetadata {
                run_name: run_name.into(),
                runtime_selection: "direct-production-executor".into(),
                output_policy: "test".into(),
            },
            &builder,
            &targets,
        )
        .unwrap();
        let coupling_vectors = build_direct_production_coupling_vector_provenance(
            &seed,
            &frame,
            &retained.stream.summary,
        )
        .unwrap();
        assert_eq!(retained.stream.summary.row_count, day_count);
        assert_eq!(retained.stream.wat_rows_written, Some(day_count));
        assert_eq!(
            retained.stream.pass_projection_rows_written,
            Some(day_count)
        );
        assert!(coupling_vectors.hydout_equivalent.closure_within_tolerance);
        assert_eq!(
            fs::read_to_string(targets.water_balance_provenance_jsonl.unwrap())
                .unwrap()
                .lines()
                .count(),
            day_count,
        );
        let receipt = builder.baseline_idat_tlive_receipts.borrow()[0];
        assert_eq!(receipt.committed_day_count, day_count as u64);
        assert_eq!(receipt.pending_day_index, None);
        assert_eq!(baseline_idat_tlive_test_receipt_count(), 0);
        println!("completed_ofe_days={day_count}");
        println!("{output_dir_marker}={}", run_dir.display());
        std::hint::black_box(retained);
    }

    #[test]
    fn no_irs_intake_audits_both_canonical_irrigation_paths() {
        let root = std::env::temp_dir().join(format!("openwepp-no-irs-path-audit-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        assert!(audit_no_irs_paths(&root).unwrap().iter().all(|(_, present)| !present));
        for (index, name) in ["irrigation_depletion.txt", "irrigation_fixeddate.ifd"].iter().enumerate() {
            fs::write(root.join(name), "present").unwrap();
            assert!(audit_no_irs_paths(&root).unwrap()[index].1);
            fs::remove_file(root.join(name)).unwrap();
        }
        fs::remove_dir(&root).unwrap();
    }
}
