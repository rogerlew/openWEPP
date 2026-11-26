mod mofe_mi_provenance {
    use super::*;

    #[test]
    fn independently_accumulates_area_weighted_mi_identity_and_excludes_internal_transfers() {
        let mut accumulator = MofeMiIdentityAccumulator::new(2)
            .expect("two-lane M-I accumulator must construct");
        accumulator
            .observe(MofeMiDayOperands {
                ofe_id: 1,
                sim_day_index: 1,
                area_m2: 10.0,
                local_liquid_input_mm: 5.0,
                frost_net_liquid_delta_mm: 0.0,
                frozen_water_before_mm: 0.0,
                frozen_water_after_mm: 0.0,
                interception_mm: 1.0,
                ep_mm: 1.0,
                es_mm: 0.0,
                er_mm: 0.0,
                dp_mm: 0.0,
                tile_mm: 0.0,
                frost_upper_overflow_mm: 0.0,
                frost_bottom_drainage_mm: 0.0,
                outlet_surface_export_mm: 0.0,
                outlet_lateral_export_mm: 0.0,
                storage_before_mm: 3.0,
                storage_after_mm: 4.2,
                upstream_surface_mm: 0.0,
                upstream_lateral_mm: 0.0,
                downstream_surface_mm: 1.5,
                downstream_lateral_mm: 0.3,
                downstream_area_m2: Some(30.0),
                upstream_surface_hourly_mm: [0.0; 24], upstream_lateral_hourly_mm: [0.0; 24], downstream_surface_hourly_mm: [0.0; 24], downstream_lateral_hourly_mm: [0.0; 24],
            })
            .expect("upstream row should close without counting internal transfer");
        accumulator
            .observe(MofeMiDayOperands {
                ofe_id: 2,
                sim_day_index: 1,
                area_m2: 30.0,
                local_liquid_input_mm: 3.0,
                frost_net_liquid_delta_mm: 0.0,
                frozen_water_before_mm: 0.0,
                frozen_water_after_mm: 0.0,
                interception_mm: 0.0,
                ep_mm: 0.0,
                es_mm: 0.0,
                er_mm: 0.0,
                dp_mm: 0.0,
                tile_mm: 0.0,
                frost_upper_overflow_mm: 0.0,
                frost_bottom_drainage_mm: 0.0,
                outlet_surface_export_mm: 1.0,
                outlet_lateral_export_mm: 0.0,
                storage_before_mm: 2.0,
                storage_after_mm: 4.6,
                upstream_surface_mm: 0.5,
                upstream_lateral_mm: 0.1,
                downstream_surface_mm: 0.0,
                downstream_lateral_mm: 0.0,
                downstream_area_m2: None,
                upstream_surface_hourly_mm: [0.0; 24], upstream_lateral_hourly_mm: [0.0; 24], downstream_surface_hourly_mm: [0.0; 24], downstream_lateral_hourly_mm: [0.0; 24],
            })
            .expect("outlet row should close without treating incoming transfer as external");

        assert!(accumulator.hillslope_total_identity_max_abs_mm() <= 1.0e-9);
    }

    #[test]
    fn uses_actual_frost_adjustment_and_excludes_watbtm_from_mi_external_outflow() {
        let mut accumulator = MofeMiIdentityAccumulator::new(1)
            .expect("single-lane M-I accumulator must construct");
        accumulator
            .observe(MofeMiDayOperands {
                ofe_id: 1,
                sim_day_index: 1,
                area_m2: 1.0,
                local_liquid_input_mm: 2.0,
                frost_net_liquid_delta_mm: 0.5,
                frozen_water_before_mm: 0.25,
                frozen_water_after_mm: 0.5,
                interception_mm: 0.0,
                ep_mm: 0.0,
                es_mm: 0.0,
                er_mm: 0.0,
                // `watbtm` is Dp-owned; it contributes only through Dp.
                dp_mm: 0.4,
                tile_mm: 0.0,
                frost_upper_overflow_mm: 0.25,
                outlet_surface_export_mm: 0.0,
                outlet_lateral_export_mm: 0.0,
                storage_before_mm: 1.0,
                storage_after_mm: 3.35,
                upstream_surface_mm: 0.0,
                upstream_lateral_mm: 0.0,
                frost_bottom_drainage_mm: 0.4,
                downstream_surface_mm: 0.0,
                downstream_lateral_mm: 0.0,
                downstream_area_m2: None,
                upstream_surface_hourly_mm: [0.0; 24], upstream_lateral_hourly_mm: [0.0; 24], downstream_surface_hourly_mm: [0.0; 24], downstream_lateral_hourly_mm: [0.0; 24],
            })
            .expect("frost-adjusted row should close");
        assert!(accumulator.hillslope_total_identity_max_abs_mm() <= 1.0e-9);
    }

    #[test]
    fn rejects_missing_or_nonfinite_operands_and_over_tolerance_residuals() {
        let mut accumulator = MofeMiIdentityAccumulator::new(1).expect("construct");
        let missing = accumulator.observe(MofeMiDayOperands::missing_storage_before(1, 1));
        assert!(missing.is_err(), "missing pre-state must fail closed");

        let nonfinite = accumulator.observe(MofeMiDayOperands::nonfinite_local_input(1, 1));
        assert!(nonfinite.is_err(), "nonfinite operand must fail closed");

        let over_tolerance = accumulator.observe(MofeMiDayOperands {
            ofe_id: 1,
            sim_day_index: 1,
            area_m2: 1.0,
            local_liquid_input_mm: 1.0,
            frost_net_liquid_delta_mm: 0.0,
            frozen_water_before_mm: 0.0,
            frozen_water_after_mm: 0.0,
            interception_mm: 0.0,
            ep_mm: 0.0,
            es_mm: 0.0,
            er_mm: 0.0,
            dp_mm: 0.0,
            tile_mm: 0.0,
            frost_upper_overflow_mm: 0.0,
            frost_bottom_drainage_mm: 0.0,
            outlet_surface_export_mm: 0.0,
            outlet_lateral_export_mm: 0.0,
            storage_before_mm: 0.0,
            storage_after_mm: 0.0,
            upstream_surface_mm: 0.0,
            upstream_lateral_mm: 0.0,
            downstream_surface_mm: 0.0,
            downstream_lateral_mm: 0.0,
            downstream_area_m2: None,
            upstream_surface_hourly_mm: [0.0; 24], upstream_lateral_hourly_mm: [0.0; 24], downstream_surface_hourly_mm: [0.0; 24], downstream_lateral_hourly_mm: [0.0; 24],
        });
        assert!(over_tolerance.is_err(), "M-I residual above 1e-9 mm must fail");
    }

    #[test]
    fn rejects_equal_total_transfer_shifted_to_a_different_hour() {
        let mut accumulator = MofeMiIdentityAccumulator::new(2).expect("construct");
        let mut sender = MofeMiDayOperands::missing_storage_before(1, 1);
        sender.storage_before_mm = 0.0;
        sender.local_liquid_input_mm = 1.0;
        sender.downstream_surface_mm = 1.0;
        sender.downstream_area_m2 = Some(30.0);
        sender.downstream_surface_hourly_mm[0] = 1.0;
        sender.area_m2 = 10.0;
        accumulator.observe(sender).expect("sender closes");

        let mut receiver = MofeMiDayOperands::missing_storage_before(2, 1);
        receiver.storage_before_mm = 0.0;
        receiver.storage_after_mm = 1.0 / 3.0;
        receiver.upstream_surface_mm = 1.0 / 3.0;
        receiver.upstream_surface_hourly_mm[1] = 1.0 / 3.0;
        receiver.area_m2 = 30.0;
        let error = accumulator.observe(receiver).expect_err("shifted hour must fail");
        assert!(error.to_string().contains("adjacent transfer residual"));
    }
}
