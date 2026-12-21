use std::fmt::Write as _;

use crate::constants::{
    MOFE_HOURLY_CARRY_ARRAY_COUNT, WB11_ZERO_THRESHOLD, WB18_DEEP_PERCOLATION_ROUNDOFF_TOLERANCE_M,
    WB18_PERC_BI_COEFFICIENT, WB18_PERC_MIN_FX, WB18_PERC_SATURATION_THRESHOLD,
    WB18_PERC_TIMESTEP_S, WB18_STORAGE_ROUNDOFF_TOLERANCE_M, WB19_DRAIN_ALPHA,
    WB19_DRAIN_HOURS_PER_DAY,
};

use super::native_pmet::{NativePmetAnchorProjection, NativePmetPlanId};
use super::{
    DIRECT_AUDIT, DIRECT_R4M_PHASE_SPAN_COUNT, DIRECT_R4O_PHASE_SPAN_COUNT, DirectDayFrame,
    DirectDeepSeepageDownstreamOperands, DirectDeepSeepageState, DirectPercolationTraceEvent,
    DirectRuntimeError, DirectSubsurfaceLossDownstreamOperands, DirectSubsurfaceLossState,
    DirectSubsurfaceSaturationTraceEvent, validate_finite, validate_nonnegative_direct_m,
};

#[derive(Debug, Clone)]
struct R7hSubsurfaceSaturationTraceConfig {
    path: std::path::PathBuf,
    exact_day_index: Option<usize>,
    exact_lane_index: Option<usize>,
}

static R7H_SUBSURFACE_SATURATION_TRACE_CONFIG: std::sync::OnceLock<
    Option<R7hSubsurfaceSaturationTraceConfig>,
> = std::sync::OnceLock::new();

#[derive(Debug, Clone)]
struct R7hPercolationTraceConfig {
    path: std::path::PathBuf,
    exact_day_index: Option<usize>,
    exact_lane_index: Option<usize>,
}

static R7H_PERCOLATION_TRACE_CONFIG: std::sync::OnceLock<Option<R7hPercolationTraceConfig>> =
    std::sync::OnceLock::new();

fn r7h_subsurface_saturation_trace_config() -> Option<&'static R7hSubsurfaceSaturationTraceConfig> {
    R7H_SUBSURFACE_SATURATION_TRACE_CONFIG
        .get_or_init(|| {
            let path = std::env::var_os("OPENWEPP_R7H_SUBSURFACE_SATURATION_TRACE_PATH")?;
            if path.is_empty() {
                return None;
            }
            Some(R7hSubsurfaceSaturationTraceConfig {
                path: std::path::PathBuf::from(path),
                exact_day_index: r7h_subsurface_trace_env_usize(
                    "OPENWEPP_R7H_SUBSURFACE_SATURATION_TRACE_DAY_INDEX",
                ),
                exact_lane_index: r7h_subsurface_trace_env_usize(
                    "OPENWEPP_R7H_SUBSURFACE_SATURATION_TRACE_LANE_INDEX",
                ),
            })
        })
        .as_ref()
}

fn r7h_percolation_trace_config() -> Option<&'static R7hPercolationTraceConfig> {
    R7H_PERCOLATION_TRACE_CONFIG
        .get_or_init(|| {
            let path = std::env::var_os("OPENWEPP_R7H_PERCOLATION_TRACE_PATH")?;
            if path.is_empty() {
                return None;
            }
            Some(R7hPercolationTraceConfig {
                path: std::path::PathBuf::from(path),
                exact_day_index: r7h_subsurface_trace_env_usize(
                    "OPENWEPP_R7H_PERCOLATION_TRACE_DAY_INDEX",
                ),
                exact_lane_index: r7h_subsurface_trace_env_usize(
                    "OPENWEPP_R7H_PERCOLATION_TRACE_LANE_INDEX",
                ),
            })
        })
        .as_ref()
}

fn r7h_subsurface_trace_env_usize(name: &str) -> Option<usize> {
    let value = std::env::var(name).ok()?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<usize>().ok()
}

fn r7h_subsurface_trace_number(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.17}")
    } else {
        "null".to_string()
    }
}

fn r7h_subsurface_trace_f64_array(values: impl IntoIterator<Item = f64>) -> String {
    let mut output = String::from("[");
    let mut first = true;
    for value in values {
        if !first {
            output.push(',');
        }
        first = false;
        output.push_str(&r7h_subsurface_trace_number(value));
    }
    output.push(']');
    output
}

fn maybe_write_r7h_percolation_trace(event: &DirectPercolationTraceEvent) {
    let Some(config) = r7h_percolation_trace_config() else {
        return;
    };
    if !r7h_subsurface_trace_matches_filter(
        event.day_index,
        event.lane_index,
        config.exact_day_index,
        config.exact_lane_index,
    ) {
        return;
    }
    r7h_append_trace_line(&config.path, &r7h_percolation_trace_line(event));
}

fn r7h_percolation_trace_line(event: &DirectPercolationTraceEvent) -> String {
    let mut line = String::new();
    line.push('{');
    if let Some(ledger) = event.interleaved_ledger {
        line.push_str("\"schema\":\"openwepp-r7h-percolation-trace-v2\",\"storage_basis\":\"cumulative-shared-hourly\",\"hydrology_commit_scope\":true");
        let _ = write!(
            line,
            ",\"completed_tail_hours\":{}",
            ledger.completed_tail_hours
        );
        let _ = write!(line, ",\"infiltration_m\":{:.17}", ledger.infiltration_m);
        let _ = write!(
            line,
            ",\"depression_retention_m\":{:.17}",
            ledger.depression_retention_m
        );
        let _ = write!(
            line,
            ",\"soil_evaporation_m\":{:.17}",
            ledger.soil_evaporation_m
        );
        let _ = write!(
            line,
            ",\"surface_storage_return_m\":{:.17}",
            ledger.surface_storage_return_m
        );
        let _ = write!(
            line,
            ",\"frost_local_projection_m\":{:.17}",
            ledger.frost_local_projection_m
        );
        let _ = write!(line, ",\"tile_drainage_m\":{:.17}", ledger.tile_drainage_m);
        let _ = write!(line, ",\"lateral_flow_m\":{:.17}", ledger.lateral_flow_m);
        let _ = write!(
            line,
            ",\"saturation_runoff_m\":{:.17}",
            ledger.saturation_runoff_m
        );
    } else {
        line.push_str("\"schema\":\"openwepp-r7h-percolation-trace-v1\"");
    }
    line.push_str(",\"day_index\":");
    line.push_str(&event.day_index.to_string());
    line.push_str(",\"lane_index\":");
    line.push_str(&event.lane_index.to_string());
    line.push_str(",\"lane_substeps\":");
    line.push_str(&event.lane_substeps.to_string());
    line.push_str(",\"same_pass_infiltration_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.same_pass_infiltration_m));
    line.push_str(",\"same_pass_infiltration_lineage\":");
    line.push_str(if event.same_pass_infiltration_lineage {
        "true"
    } else {
        "false"
    });
    line.push_str(",\"tillage_depth_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.tillage_depth_m));
    line.push_str(",\"soil_water_before_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.soil_water_before_m));
    line.push_str(",\"computed_soil_water_before_m\":");
    line.push_str(&r7h_subsurface_trace_number(
        event.computed_soil_water_before_m,
    ));
    line.push_str(",\"soil_water_after_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.soil_water_after_m));
    line.push_str(",\"deep_seepage_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.deep_seepage_m));
    line.push_str(",\"per_layer_flux_m\":");
    line.push_str(&r7h_subsurface_trace_f64_array(
        event.per_layer_flux_m.iter().copied(),
    ));
    line.push_str(",\"layer_theta_after_m\":");
    line.push_str(&r7h_subsurface_trace_f64_array(
        event.layer_state_after.iter().map(|layer| layer.theta_m),
    ));
    line.push_str(",\"layer_upper_limit_m\":");
    line.push_str(&r7h_subsurface_trace_f64_array(
        event
            .layer_state_after
            .iter()
            .map(|layer| layer.upper_limit_m),
    ));
    line.push_str(",\"layer_frozen_water_m\":");
    line.push_str(&r7h_subsurface_trace_f64_array(
        event
            .layer_state_after
            .iter()
            .map(|layer| layer.frozen_water_m),
    ));
    line.push('}');
    line.push('\n');
    line
}

fn maybe_write_r7h_subsurface_saturation_trace(event: &DirectSubsurfaceSaturationTraceEvent) {
    let Some(config) = r7h_subsurface_saturation_trace_config() else {
        return;
    };
    if !r7h_subsurface_trace_matches_filter(
        event.day_index,
        event.lane_index,
        config.exact_day_index,
        config.exact_lane_index,
    ) {
        return;
    }
    r7h_append_trace_line(&config.path, &r7h_subsurface_saturation_trace_line(event));
}

fn r7h_subsurface_saturation_trace_line(event: &DirectSubsurfaceSaturationTraceEvent) -> String {
    let mut line = String::new();
    line.push('{');
    line.push_str("\"schema\":\"openwepp-r7h-subsurface-saturation-trace-v1\"");
    line.push_str(",\"day_index\":");
    line.push_str(&event.day_index.to_string());
    line.push_str(",\"lane_index\":");
    line.push_str(&event.lane_index.to_string());
    line.push_str(",\"substep_index\":");
    line.push_str(&event.substep_index.to_string());
    line.push_str(",\"lane_substeps\":");
    line.push_str(&event.lane_substeps.to_string());
    line.push_str(",\"mofe_hourly_carry_arrays_enabled\":");
    line.push_str(if event.mofe_hourly_carry_arrays_enabled {
        "true"
    } else {
        "false"
    });
    line.push_str(",\"solwpv_mode\":");
    line.push_str(&event.solwpv_mode.to_string());
    line.push_str(",\"theta_before_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.theta_before_m));
    line.push_str(",\"upper_limit_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.upper_limit_m));
    line.push_str(",\"frozen_water_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.frozen_water_m));
    line.push_str(",\"effective_upper_limit_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.effective_upper_limit_m));
    line.push_str(",\"saturation_excess_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.saturation_excess_m));
    line.push_str(",\"current_saturation_runoff_m\":");
    line.push_str(&r7h_subsurface_trace_number(
        event.current_saturation_runoff_m,
    ));
    line.push_str(",\"theta_after_m\":");
    line.push_str(&r7h_subsurface_trace_number(event.theta_after_m));
    line.push('}');
    line.push('\n');
    line
}

fn r7h_subsurface_trace_matches_filter(
    day_index: usize,
    lane_index: usize,
    exact_day_index: Option<usize>,
    exact_lane_index: Option<usize>,
) -> bool {
    if let Some(exact_day_index) = exact_day_index
        && day_index != exact_day_index
    {
        return false;
    }
    if let Some(exact_lane_index) = exact_lane_index
        && lane_index != exact_lane_index
    {
        return false;
    }
    true
}

fn r7h_append_trace_line(path: &std::path::Path, line: &str) {
    super::append_direct_trace(path, line);
}

#[cfg(test)]
mod cqr_row8_trace_tests {
    use super::*;

    fn trace_layer(
        theta_m: f64,
        upper_limit_m: f64,
        frozen_water_m: f64,
    ) -> DirectSubsurfaceLayerState {
        DirectSubsurfaceLayerState {
            theta_m,
            upper_limit_m,
            frozen_water_m,
            ..DirectSubsurfaceLayerState::neutral()
        }
    }

    #[test]
    fn cqr_row8_trace_filter_covers_day_and_lane_selectors() {
        assert!(r7h_subsurface_trace_matches_filter(2, 3, None, None));
        assert!(r7h_subsurface_trace_matches_filter(2, 3, Some(2), None));
        assert!(r7h_subsurface_trace_matches_filter(2, 3, None, Some(3)));
        assert!(r7h_subsurface_trace_matches_filter(2, 3, Some(2), Some(3)));
        assert!(!r7h_subsurface_trace_matches_filter(2, 3, Some(1), Some(3)));
        assert!(!r7h_subsurface_trace_matches_filter(2, 3, Some(2), Some(4)));
    }

    #[test]
    fn cqr_row8_percolation_trace_line_serializes_vectors_and_null_numbers() {
        let event = DirectPercolationTraceEvent {
            interleaved_ledger: None,
            day_index: 2,
            lane_index: 3,
            lane_substeps: 24,
            same_pass_infiltration_m: f64::NAN,
            same_pass_infiltration_lineage: true,
            tillage_depth_m: 0.5,
            soil_water_before_m: 1.0,
            computed_soil_water_before_m: 1.125,
            soil_water_after_m: 0.75,
            deep_seepage_m: 0.03125,
            per_layer_flux_m: vec![0.25, f64::NAN],
            layer_state_after: vec![
                trace_layer(0.125, 0.5, 0.0),
                trace_layer(0.25, 0.75, 0.0625),
            ],
        };

        let line = r7h_percolation_trace_line(&event);

        assert!(line.ends_with('\n'));
        assert!(line.contains("\"schema\":\"openwepp-r7h-percolation-trace-v1\""));
        let mut interleaved = event.clone();
        interleaved.interleaved_ledger = Some(DirectInterleavedHydrologyLedger {
            completed_tail_hours: 23,
            infiltration_m: 0.02,
            depression_retention_m: 0.003,
            saturation_runoff_m: 0.004,
            ..DirectInterleavedHydrologyLedger::default()
        });
        let v2 = r7h_percolation_trace_line(&interleaved);
        assert!(v2.contains("\"schema\":\"openwepp-r7h-percolation-trace-v2\""));
        assert!(v2.contains("\"storage_basis\":\"cumulative-shared-hourly\""));
        assert!(v2.contains("\"completed_tail_hours\":23"));
        assert!(v2.contains("\"infiltration_m\":0.02000000000000000"));
        assert!(v2.contains("\"depression_retention_m\":0.00300000000000000"));
        assert!(v2.contains("\"saturation_runoff_m\":0.00400000000000000"));

        assert!(line.contains("\"day_index\":2"));
        assert!(line.contains("\"lane_index\":3"));
        assert!(line.contains("\"same_pass_infiltration_m\":null"));
        assert!(line.contains("\"same_pass_infiltration_lineage\":true"));
        assert!(line.contains("\"per_layer_flux_m\":[0.25000000000000000,null]"));
        assert!(line.contains("\"layer_theta_after_m\":[0.12500000000000000,0.25000000000000000]"));
        assert!(line.contains("\"layer_upper_limit_m\":[0.50000000000000000,0.75000000000000000]"));
        assert!(
            line.contains("\"layer_frozen_water_m\":[0.00000000000000000,0.06250000000000000]")
        );
    }

    #[test]
    fn cqr_row8_subsurface_saturation_trace_line_serializes_filter_fields() {
        let event = DirectSubsurfaceSaturationTraceEvent {
            day_index: 4,
            lane_index: 5,
            substep_index: 6,
            lane_substeps: 24,
            mofe_hourly_carry_arrays_enabled: true,
            solwpv_mode: 2006,
            theta_before_m: 0.5,
            upper_limit_m: 0.75,
            frozen_water_m: 0.125,
            effective_upper_limit_m: 0.625,
            saturation_excess_m: f64::NAN,
            current_saturation_runoff_m: 0.03125,
            theta_after_m: 0.46875,
        };

        let line = r7h_subsurface_saturation_trace_line(&event);

        assert!(line.ends_with('\n'));
        assert!(line.contains("\"schema\":\"openwepp-r7h-subsurface-saturation-trace-v1\""));
        assert!(line.contains("\"day_index\":4"));
        assert!(line.contains("\"lane_index\":5"));
        assert!(line.contains("\"substep_index\":6"));
        assert!(line.contains("\"mofe_hourly_carry_arrays_enabled\":true"));
        assert!(line.contains("\"solwpv_mode\":2006"));
        assert!(line.contains("\"theta_before_m\":0.50000000000000000"));
        assert!(line.contains("\"effective_upper_limit_m\":0.62500000000000000"));
        assert!(line.contains("\"saturation_excess_m\":null"));
        assert!(line.contains("\"theta_after_m\":0.46875000000000000"));
    }
}

impl DirectDayFrame {
    pub fn run_r4m_percolation_span(
        &mut self,
    ) -> Result<DirectPercolationSpanReport, DirectRuntimeError> {
        let percolation = self.compute_r4m_percolation()?;
        Ok(self.publish_r4m_percolation(&percolation))
    }

    fn publish_r4m_percolation(
        &mut self,
        percolation: &DirectPercolationState,
    ) -> DirectPercolationSpanReport {
        DIRECT_AUDIT.record_phase_span_run();
        let phase_count = DIRECT_R4M_PHASE_SPAN_COUNT;
        let mut phase_entry_count = 0_u64;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        // Event construction clones two layer Vecs; build it only when the
        // trace sink is configured.
        if r7h_percolation_trace_config().is_some() {
            maybe_write_r7h_percolation_trace(&DirectPercolationTraceEvent::from_state(
                self.day_index,
                self.lane_index,
                percolation,
                &self.percolation_inputs,
            ));
        }
        DIRECT_AUDIT.record_direct_compute_operation();

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.water.soil_water_m = percolation.soil_water_after_m;
        self.percolation = percolation.clone();
        self.deep_seepage = DirectDeepSeepageState {
            deep_seepage_m: percolation.deep_seepage_m,
        };
        self.deep_seepage_downstream_operands =
            DirectDeepSeepageDownstreamOperands::from(self.deep_seepage);
        self.storage_reconciliation_inputs.deep_seepage_m = percolation.deep_seepage_m;
        DIRECT_AUDIT.record_direct_state_mutation();

        self.percolation_downstream_operands =
            DirectPercolationDownstreamOperands::from(percolation.clone());
        DIRECT_AUDIT.record_downstream_operand_production();

        let percolation_shadow_projection = DirectPercolationShadowProjection {
            interleaved_ledger: percolation.interleaved_ledger,
            lane_index: self.lane_index,
            day_index: self.day_index,
            soil_water_before_m: self.percolation_downstream_operands.soil_water_before_m,
            soil_water_after_m: self.percolation_downstream_operands.soil_water_after_m,
            deep_seepage_m: self.percolation_downstream_operands.deep_seepage_m,
            recharge_m: self.percolation_downstream_operands.recharge_m,
            per_layer_flux_m: self
                .percolation_downstream_operands
                .per_layer_flux_m
                .clone(),
            layer_state_after: self
                .percolation_downstream_operands
                .layer_state_after
                .clone(),
        };
        self.percolation_shadow_projection = Some(percolation_shadow_projection.clone());
        DIRECT_AUDIT.record_shadow_projection();

        DirectPercolationSpanReport {
            phase_count,
            phase_entry_count,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            percolation_shadow_projection,
        }
    }

    pub fn run_r4o_subsurface_compute_span(
        &mut self,
    ) -> Result<DirectSubsurfaceComputeSpanReport, DirectRuntimeError> {
        let subsurface = self.compute_r4o_subsurface()?;
        Ok(self.publish_r4o_subsurface(&subsurface))
    }

    fn publish_r4o_subsurface(
        &mut self,
        subsurface_compute: &DirectSubsurfaceComputeState,
    ) -> DirectSubsurfaceComputeSpanReport {
        DIRECT_AUDIT.record_phase_span_run();
        let phase_count = DIRECT_R4O_PHASE_SPAN_COUNT;
        let mut phase_entry_count = 0_u64;

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        DIRECT_AUDIT.record_direct_compute_operation();

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.water.soil_water_m = subsurface_compute.soil_water_after_m;
        self.water.drainage_m = subsurface_compute.tile_drainage_m;
        self.water.lateral_flow_m = subsurface_compute.lateral_flow_m;
        self.subsurface_compute = subsurface_compute.clone();
        self.subsurface_loss = DirectSubsurfaceLossState {
            subsurface_loss_m: subsurface_compute.subsurface_loss_m,
        };
        self.subsurface_loss_downstream_operands =
            DirectSubsurfaceLossDownstreamOperands::from(self.subsurface_loss);
        self.storage_reconciliation_inputs.subsurface_loss_m = subsurface_compute.subsurface_loss_m;
        DIRECT_AUDIT.record_direct_state_mutation();

        DIRECT_AUDIT.record_direct_phase_entry();
        phase_entry_count += 1;
        self.subsurface_compute_downstream_operands =
            DirectSubsurfaceComputeDownstreamOperands::from(subsurface_compute.clone());
        DIRECT_AUDIT.record_downstream_operand_production();

        let subsurface_compute_shadow_projection = DirectSubsurfaceComputeShadowProjection {
            interleaved_ledger: subsurface_compute.interleaved_ledger,
            lane_index: self.lane_index,
            day_index: self.day_index,
            soil_water_before_m: self
                .subsurface_compute_downstream_operands
                .soil_water_before_m,
            soil_water_after_m: self
                .subsurface_compute_downstream_operands
                .soil_water_after_m,
            lateral_flow_m: self.subsurface_compute_downstream_operands.lateral_flow_m,
            tile_drainage_m: self.subsurface_compute_downstream_operands.tile_drainage_m,
            subsurface_loss_m: self
                .subsurface_compute_downstream_operands
                .subsurface_loss_m,
            lateral_target_m: self.subsurface_compute_downstream_operands.lateral_target_m,
            drainage_target_m: self
                .subsurface_compute_downstream_operands
                .drainage_target_m,
            lateral_capacity_m: self
                .subsurface_compute_downstream_operands
                .lateral_capacity_m,
            hourly_lateral_carry_m: self
                .subsurface_compute_downstream_operands
                .hourly_lateral_carry_m,
            hourly_saturation_carry_m: self
                .subsurface_compute_downstream_operands
                .hourly_saturation_carry_m,
            layer_state_after: self
                .subsurface_compute_downstream_operands
                .layer_state_after
                .clone(),
            lateral_layer_withdrawal_m: self
                .subsurface_compute_downstream_operands
                .lateral_layer_withdrawal_m
                .clone(),
        };
        self.subsurface_compute_shadow_projection =
            Some(Box::new(subsurface_compute_shadow_projection.clone()));
        DIRECT_AUDIT.record_shadow_projection();

        DirectSubsurfaceComputeSpanReport {
            phase_count,
            phase_entry_count,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            subsurface_compute_shadow_projection,
        }
    }

    /// INV-WATBAL-106: one shared hourly trajectory; existing daily kernels
    /// retain their single-pass schedule. Reports are published only once.
    #[allow(clippy::too_many_lines)]
    pub(super) fn run_hourly_hydrology_span(
        &mut self,
        winter: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<
        (
            DirectPercolationSpanReport,
            super::DirectEvapotranspirationSurfaceSpanReport,
            DirectSubsurfaceComputeSpanReport,
        ),
        DirectRuntimeError,
    > {
        validate_percolation_inputs(&self.percolation_inputs)?;
        validate_subsurface_inputs(&self.subsurface_compute_inputs)?;
        if self.percolation_inputs.lane_substeps != 24
            || self.subsurface_compute_inputs.lane_substeps != 24
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "hourly_hydrology.lane_substeps",
            });
        }
        let ingress = self.current_hourly_ingress()?;
        let mut layers = self.percolation_inputs.layers.clone();
        validate_layers("hourly_hydrology.layers", &layers)?;
        if layers.len() != self.subsurface_compute_inputs.layers.len() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "subsurface.layer_count",
            });
        }
        for (layer, parameters) in layers.iter().zip(&self.subsurface_compute_inputs.layers) {
            let mut expected = DirectSubsurfaceLayerState::from(parameters.clone());
            expected.theta_m = layer.theta_m;
            if *layer != expected {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "hourly_hydrology.layer_parameter_identity",
                });
            }
        }
        let initial_m = aggregate_soil_water(&layers)?;
        let mut deep_m = 0.0;
        let mut per_layer_flux_m = vec![0.0; layers.len()];
        let mut drainage = DrainageRun::default();
        let mut lateral = LateralRun {
            layer_withdrawal_m: vec![0.0; layers.len()],
            ..LateralRun::default()
        };
        let mut reports = None;
        let mut ledger = DirectInterleavedHydrologyLedger {
            infiltration_m: self.infiltration_depression.cumulative_infiltration_m,
            depression_retention_m: self.infiltration_depression.depression_storage_delta_m,
            ..DirectInterleavedHydrologyLedger::default()
        };
        for (hour, ingress_m) in ingress.into_iter().enumerate() {
            apply_same_pass_infiltration(
                &mut layers,
                ingress_m,
                self.percolation_inputs.tillage_depth_m,
                None,
            )?;
            deep_m += run_percolation_substep(
                &mut layers,
                &self.percolation_inputs,
                &mut per_layer_flux_m,
                24.0,
                None,
                None,
            )?;
            validate_nonnegative_direct_m("hourly_hydrology.deep_seepage_m", deep_m)?;
            if hour == 23 {
                canonicalize_deep_percolation_roundoff(
                    &mut layers,
                    &mut per_layer_flux_m,
                    &mut deep_m,
                );
                ledger.deep_seepage_m = deep_m;
                ledger.validate(initial_m, aggregate_soil_water(&layers)?)?;
                let percolation = DirectPercolationState {
                    interleaved_ledger: Some(ledger),
                    soil_water_before_m: initial_m,
                    computed_soil_water_before_m: initial_m,
                    soil_water_after_m: aggregate_soil_water(&layers)?,
                    deep_seepage_m: deep_m,
                    recharge_m: deep_m,
                    per_layer_flux_m: per_layer_flux_m.clone(),
                    layer_state_after: layers.clone(),
                };
                let percolation_report = self.publish_r4m_percolation(&percolation);
                let et_report = self.run_r4n_surface_et_span()?;
                ledger.soil_evaporation_m = self.evapotranspiration_surface.soil_evaporation_m;
                ledger.surface_storage_return_m = self
                    .evapotranspiration_surface
                    .soil_evaporation_storage_return_m
                    + self
                        .evapotranspiration_compute_inputs
                        .residue_interception_m
                    - self.evapotranspiration_surface.residue_evaporation_m;
                self.project_r4x_winter_local_liquid_before_saturation(winter)?;
                ledger.frost_local_projection_m = self
                    .runoff_partition_inputs
                    .frost_preprojected_local_liquid_m;
                layers.clone_from(&self.evapotranspiration_surface.layer_state_after_soil_evap);
                reports = Some((percolation_report, et_report));
            } else {
                self.apply_cap_with_custody(&mut layers)?;
            }
            run_drainage_substep(
                &mut layers,
                &self.subsurface_compute_inputs,
                24.0,
                &mut drainage,
                None,
            )?;
            run_lateral_substep(
                &mut layers,
                &self.subsurface_compute_inputs,
                24.0,
                self.day_index,
                self.lane_index,
                hour,
                &mut lateral,
                None,
                false,
            )?;
            if !self
                .subsurface_compute_inputs
                .mofe_hourly_carry_arrays_enabled
            {
                record_surface_saturation_carry(
                    &mut layers,
                    &self.subsurface_compute_inputs,
                    hour,
                    &mut lateral,
                    self.day_index,
                    self.lane_index,
                )?;
            }
            ledger.completed_tail_hours = hour + 1;
            ledger.tile_drainage_m = drainage.tile_drainage_m;
            ledger.lateral_flow_m = lateral.flow_m;
            ledger.saturation_runoff_m = lateral.hourly_saturation_carry.iter().sum();
            validate_layers("hourly_hydrology.layers_after_tail", &layers)?;
        }
        let soil_water_after_m = aggregate_soil_water(&layers)?;
        ledger.validate(initial_m, soil_water_after_m)?;
        let subsurface_compute = DirectSubsurfaceComputeState {
            interleaved_ledger: Some(ledger),
            soil_water_before_m: initial_m,
            soil_water_after_m,
            lateral_flow_m: lateral.flow_m,
            tile_drainage_m: drainage.tile_drainage_m,
            subsurface_loss_m: lateral.flow_m + drainage.tile_drainage_m,
            lateral_potential_m: lateral.potential_m,
            lateral_target_m: lateral.target_m,
            drainage_target_m: drainage.drainage_target_m,
            lateral_capacity_m: lateral.capacity_m,
            water_yield_m: lateral.water_yield_m,
            saturated_depth_m: lateral.saturated_depth_m,
            unsaturated_depth_m: lateral.unsaturated_depth_m,
            hourly_lateral_carry_m: lateral.hourly_lateral_carry,
            hourly_saturation_carry_m: lateral.hourly_saturation_carry,
            lateral_layer_withdrawal_m: lateral.layer_withdrawal_m,
            layer_state_after: layers,
        };
        let subsurface_report = self.publish_r4o_subsurface(&subsurface_compute);
        let (percolation_report, et_report) =
            reports.ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "hour24 hydrology reports",
            })?;
        Ok((percolation_report, et_report, subsurface_report))
    }

    fn current_hourly_ingress(&self) -> Result<[f64; 24], DirectRuntimeError> {
        let (infiltration, retention) = match (
            self.wb14_hourly_infiltration_m.as_deref().copied(),
            self.wb14_hourly_depression_retention_m.as_deref().copied(),
        ) {
            (Some(i), Some(d)) => (i, d),
            (None, None)
                if self.infiltration_depression.cumulative_infiltration_m == 0.0
                    && self.infiltration_depression.depression_storage_delta_m == 0.0
                    && self.percolation_inputs.same_pass_infiltration_m == 0.0 =>
            {
                return Ok([0.0; 24]);
            }
            _ => {
                return Err(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "WB14 hourly soil ingress",
                });
            }
        };
        let producer = self
            .infiltration_depression_inputs
            .producer_inputs
            .as_ref()
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "WB14 hourly source provenance",
            })?;
        let rainfall = super::runoff::wb14_hourly_local_rainfall_m(&producer.hyetograph);
        let mut ingress = [0.0; 24];
        for hour in 0..24 {
            validate_nonnegative_direct_m("hourly_hydrology.infiltration_m", infiltration[hour])?;
            validate_nonnegative_direct_m("hourly_hydrology.retention_m", retention[hour])?;
            let source_m = rainfall[hour] + producer.hourly_additional_supply_m[hour];
            if (source_m - infiltration[hour] - retention[hour] - self.wb14_hourly_excess_m[hour])
                .abs()
                > WB18_STORAGE_ROUNDOFF_TOLERANCE_M
            {
                return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                    field: "hourly_hydrology.source_closure_m",
                });
            }
            ingress[hour] = infiltration[hour] + retention[hour];
            validate_nonnegative_direct_m("hourly_hydrology.ingress_m", ingress[hour])?;
        }
        for (actual, expected) in [
            (
                infiltration.iter().sum::<f64>(),
                self.infiltration_depression.cumulative_infiltration_m,
            ),
            (
                retention.iter().sum::<f64>(),
                self.infiltration_depression.depression_storage_delta_m,
            ),
            (
                ingress.iter().sum::<f64>(),
                self.percolation_inputs.same_pass_infiltration_m,
            ),
        ] {
            if (actual - expected).abs() > WB18_STORAGE_ROUNDOFF_TOLERANCE_M {
                return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                    field: "hourly_hydrology.ingress_closure_m",
                });
            }
        }
        Ok(ingress)
    }

    fn compute_r4m_percolation(&self) -> Result<DirectPercolationState, DirectRuntimeError> {
        let mut layers = self.percolation_inputs.layers.clone();
        validate_layers("percolation.layers", &layers)?;
        validate_percolation_inputs(&self.percolation_inputs)?;

        let computed_soil_water_before = aggregate_soil_water(&layers)?;
        let mut per_layer_flux_m = vec![0.0; layers.len()];
        let mut deep_seepage_m = 0.0;
        let lane_substeps_f64 = count_to_f64(
            "percolation.lane_substeps",
            self.percolation_inputs.lane_substeps,
        )?;

        for _ in 0..self.percolation_inputs.lane_substeps {
            apply_same_pass_infiltration(
                &mut layers,
                self.percolation_inputs.same_pass_infiltration_m / lane_substeps_f64,
                self.percolation_inputs.tillage_depth_m,
                None,
            )?;
            deep_seepage_m += run_percolation_substep(
                &mut layers,
                &self.percolation_inputs,
                &mut per_layer_flux_m,
                lane_substeps_f64,
                None,
                None,
            )?;
        }

        canonicalize_deep_percolation_roundoff(
            &mut layers,
            &mut per_layer_flux_m,
            &mut deep_seepage_m,
        );
        let soil_water_after_m = reconcile_percolation_soil_water(
            &mut layers,
            self.percolation_inputs.soil_water_initial_m,
            computed_soil_water_before,
            self.percolation_inputs
                .reconcile_legacy_soil_water_from_layers,
            self.percolation_inputs.same_pass_infiltration_m,
            deep_seepage_m,
        )?;

        Ok(DirectPercolationState {
            interleaved_ledger: None,
            soil_water_before_m: self.percolation_inputs.soil_water_initial_m,
            computed_soil_water_before_m: computed_soil_water_before,
            soil_water_after_m,
            deep_seepage_m,
            recharge_m: deep_seepage_m,
            per_layer_flux_m,
            layer_state_after: layers,
        })
    }

    fn compute_r4o_subsurface(&self) -> Result<DirectSubsurfaceComputeState, DirectRuntimeError> {
        let percolation = self.percolation_shadow_projection.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "R4M percolation",
            },
        )?;
        validate_subsurface_inputs(&self.subsurface_compute_inputs)?;
        let (mut layers, soil_water_before_m) =
            if let Some(surface_et) = self.evapotranspiration_surface_shadow_projection.as_ref() {
                (
                    surface_et.layer_state_after_soil_evap.clone(),
                    surface_et.soil_water_after_soil_evap_m,
                )
            } else {
                (
                    percolation.layer_state_after.clone(),
                    percolation.soil_water_after_m,
                )
            };
        validate_layers("subsurface.layers", &layers)?;
        if layers.len() != self.subsurface_compute_inputs.layers.len() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "subsurface.layer_count",
            });
        }
        layers
            .iter_mut()
            .zip(self.subsurface_compute_inputs.layers.iter())
            .for_each(|(layer, inputs)| layer.copy_subsurface_parameters_from(inputs));

        let lane_substeps = self.subsurface_compute_inputs.lane_substeps;
        let lane_substeps_f64 = count_to_f64("subsurface.lane_substeps", lane_substeps)?;
        let drainage = run_drainage(
            &mut layers,
            &self.subsurface_compute_inputs,
            lane_substeps_f64,
            None,
        )?;
        let soil_water_after_drainage =
            apply_soil_water_withdrawal(soil_water_before_m, drainage.tile_drainage_m)?;
        let lateral = run_lateral(
            &mut layers,
            &self.subsurface_compute_inputs,
            lane_substeps_f64,
            self.day_index,
            self.lane_index,
            None,
        )?;
        let subsurface_loss_m = lateral.flow_m + drainage.tile_drainage_m;
        validate_finite("subsurface.subsurface_loss_m", subsurface_loss_m)?;
        let soil_water_after_m =
            apply_soil_water_withdrawal(soil_water_after_drainage, lateral.flow_m)?;

        Ok(DirectSubsurfaceComputeState {
            interleaved_ledger: None,
            soil_water_before_m,
            soil_water_after_m,
            lateral_flow_m: lateral.flow_m,
            tile_drainage_m: drainage.tile_drainage_m,
            subsurface_loss_m,
            lateral_potential_m: lateral.potential_m,
            lateral_target_m: lateral.target_m,
            drainage_target_m: drainage.drainage_target_m,
            lateral_capacity_m: lateral.capacity_m,
            water_yield_m: lateral.water_yield_m,
            saturated_depth_m: lateral.saturated_depth_m,
            unsaturated_depth_m: lateral.unsaturated_depth_m,
            hourly_lateral_carry_m: lateral.hourly_lateral_carry,
            hourly_saturation_carry_m: lateral.hourly_saturation_carry,
            lateral_layer_withdrawal_m: lateral.layer_withdrawal_m,
            layer_state_after: layers,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceLayerInputs {
    pub theta_m: f64,
    pub field_capacity_m: f64,
    pub upper_limit_m: f64,
    pub conductivity_m_s: f64,
    pub depth_m: f64,
    pub residual_theta: f64,
    pub frozen_depth_m: f64,
    pub frozen_water_m: f64,
    pub porosity: f64,
    pub field_capacity_theta: f64,
    pub coca: f64,
    pub lateral_conductivity_m_s: f64,
}

impl DirectSubsurfaceLayerInputs {
    #[must_use]
    pub const fn neutral() -> Self {
        Self {
            theta_m: 0.0,
            field_capacity_m: 0.0,
            upper_limit_m: 1.0,
            conductivity_m_s: 1.0e-6,
            depth_m: 1.0,
            residual_theta: 0.0,
            frozen_depth_m: 0.0,
            frozen_water_m: 0.0,
            porosity: 1.0,
            field_capacity_theta: 0.5,
            coca: 1.0,
            lateral_conductivity_m_s: 1.0e-6,
        }
    }
}

impl From<DirectSubsurfaceLayerState> for DirectSubsurfaceLayerInputs {
    fn from(state: DirectSubsurfaceLayerState) -> Self {
        Self {
            theta_m: state.theta_m,
            field_capacity_m: state.field_capacity_m,
            upper_limit_m: state.upper_limit_m,
            conductivity_m_s: state.conductivity_m_s,
            depth_m: state.depth_m,
            residual_theta: state.residual_theta,
            frozen_depth_m: state.frozen_depth_m,
            frozen_water_m: state.frozen_water_m,
            porosity: state.porosity,
            field_capacity_theta: state.field_capacity_theta,
            coca: state.coca,
            lateral_conductivity_m_s: state.lateral_conductivity_m_s,
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectSubsurfaceLayerState {
    pub theta_m: f64,
    pub field_capacity_m: f64,
    pub upper_limit_m: f64,
    pub conductivity_m_s: f64,
    pub depth_m: f64,
    pub residual_theta: f64,
    pub frozen_depth_m: f64,
    pub frozen_water_m: f64,
    pub porosity: f64,
    pub field_capacity_theta: f64,
    pub coca: f64,
    pub lateral_conductivity_m_s: f64,
}

impl DirectSubsurfaceLayerState {
    #[must_use]
    pub fn neutral() -> Self {
        Self::from(DirectSubsurfaceLayerInputs::neutral())
    }

    fn drain_threshold_m(&self) -> f64 {
        self.field_capacity_m + ((1.0 - self.coca) * self.depth_m)
    }

    fn lateral_withdrawal_threshold_m(&self) -> f64 {
        (self.drain_threshold_m() - self.frozen_water_m).max(0.0)
    }

    fn copy_subsurface_parameters_from(&mut self, inputs: &DirectSubsurfaceLayerInputs) {
        self.field_capacity_m = inputs.field_capacity_m;
        self.upper_limit_m = inputs.upper_limit_m;
        self.conductivity_m_s = inputs.conductivity_m_s;
        self.depth_m = inputs.depth_m;
        self.residual_theta = inputs.residual_theta;
        self.frozen_depth_m = inputs.frozen_depth_m;
        self.frozen_water_m = inputs.frozen_water_m;
        self.porosity = inputs.porosity;
        self.field_capacity_theta = inputs.field_capacity_theta;
        self.coca = inputs.coca;
        self.lateral_conductivity_m_s = inputs.lateral_conductivity_m_s;
    }
}

impl From<DirectSubsurfaceLayerInputs> for DirectSubsurfaceLayerState {
    fn from(inputs: DirectSubsurfaceLayerInputs) -> Self {
        Self {
            theta_m: inputs.theta_m,
            field_capacity_m: inputs.field_capacity_m,
            upper_limit_m: inputs.upper_limit_m,
            conductivity_m_s: inputs.conductivity_m_s,
            depth_m: inputs.depth_m,
            residual_theta: inputs.residual_theta,
            frozen_depth_m: inputs.frozen_depth_m,
            frozen_water_m: inputs.frozen_water_m,
            porosity: inputs.porosity,
            field_capacity_theta: inputs.field_capacity_theta,
            coca: inputs.coca,
            lateral_conductivity_m_s: inputs.lateral_conductivity_m_s,
        }
    }
}

/// Execution cadence is independent of multi-OFE carry-bin cardinality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectWaterBalanceCadence {
    Daily,
    Hourly,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPercolationInputs {
    /// Explicit execution cadence; carry-bin count alone is not cadence.
    pub water_balance_cadence: DirectWaterBalanceCadence,
    pub soil_water_initial_m: f64,
    pub reconcile_legacy_soil_water_from_layers: bool,
    pub same_pass_infiltration_m: f64,
    pub same_pass_infiltration_lineage: bool,
    pub tillage_depth_m: f64,
    pub lane_substeps: usize,
    pub restrictive_layer_enabled: bool,
    pub restrictive_layer_conductivity_m_s: f64,
    pub restrictive_layer_thickness_m: f64,
    pub layers: Vec<DirectSubsurfaceLayerState>,
}

impl DirectPercolationInputs {
    #[must_use]
    pub fn neutral() -> Self {
        Self {
            water_balance_cadence: DirectWaterBalanceCadence::Daily,
            soil_water_initial_m: 0.0,
            reconcile_legacy_soil_water_from_layers: false,
            same_pass_infiltration_m: 0.0,
            same_pass_infiltration_lineage: false,
            tillage_depth_m: 0.0,
            lane_substeps: 1,
            restrictive_layer_enabled: false,
            restrictive_layer_conductivity_m_s: 0.0,
            restrictive_layer_thickness_m: 0.0,
            layers: vec![DirectSubsurfaceLayerState::neutral()],
        }
    }
}

/// Cumulative fluxes from the actual day initial layer storage to this snapshot.
/// R4M has 23 completed tails and no final-hour ET; R4O has all 24 tails.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DirectInterleavedHydrologyLedger {
    pub completed_tail_hours: usize,
    pub infiltration_m: f64,
    pub depression_retention_m: f64,
    pub deep_seepage_m: f64,
    pub soil_evaporation_m: f64,
    pub surface_storage_return_m: f64,
    pub frost_local_projection_m: f64,
    pub tile_drainage_m: f64,
    pub lateral_flow_m: f64,
    pub saturation_runoff_m: f64,
}
impl DirectInterleavedHydrologyLedger {
    fn validate(self, before_m: f64, after_m: f64) -> Result<(), DirectRuntimeError> {
        let expected_m = before_m
            + self.infiltration_m
            + self.depression_retention_m
            + self.surface_storage_return_m
            + self.frost_local_projection_m
            - self.deep_seepage_m
            - self.soil_evaporation_m
            - self.tile_drainage_m
            - self.lateral_flow_m
            - self.saturation_runoff_m;
        validate_finite("hourly_hydrology.ledger_expected_m", expected_m)?;
        if (expected_m - after_m).abs() > WB18_STORAGE_ROUNDOFF_TOLERANCE_M {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "hourly_hydrology.interleaved_ledger_m",
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPercolationState {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub soil_water_before_m: f64,
    pub computed_soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub deep_seepage_m: f64,
    pub recharge_m: f64,
    pub per_layer_flux_m: Vec<f64>,
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
}

impl DirectPercolationState {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            interleaved_ledger: None,
            soil_water_before_m: 0.0,
            computed_soil_water_before_m: 0.0,
            soil_water_after_m: 0.0,
            deep_seepage_m: 0.0,
            recharge_m: 0.0,
            per_layer_flux_m: Vec::new(),
            layer_state_after: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPercolationDownstreamOperands {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub deep_seepage_m: f64,
    pub recharge_m: f64,
    pub per_layer_flux_m: Vec<f64>,
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
}

impl DirectPercolationDownstreamOperands {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            interleaved_ledger: None,
            soil_water_before_m: 0.0,
            soil_water_after_m: 0.0,
            deep_seepage_m: 0.0,
            recharge_m: 0.0,
            per_layer_flux_m: Vec::new(),
            layer_state_after: Vec::new(),
        }
    }
}

impl From<DirectPercolationState> for DirectPercolationDownstreamOperands {
    fn from(state: DirectPercolationState) -> Self {
        Self {
            interleaved_ledger: state.interleaved_ledger,
            soil_water_before_m: state.soil_water_before_m,
            soil_water_after_m: state.soil_water_after_m,
            deep_seepage_m: state.deep_seepage_m,
            recharge_m: state.recharge_m,
            per_layer_flux_m: state.per_layer_flux_m,
            layer_state_after: state.layer_state_after,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPercolationShadowProjection {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub lane_index: usize,
    pub day_index: usize,
    pub soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub deep_seepage_m: f64,
    pub recharge_m: f64,
    pub per_layer_flux_m: Vec<f64>,
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceComputeInputs {
    pub avg_slope: f64,
    pub slope_length_m: f64,
    pub lateral_anisotropy_ratio: f64,
    pub soil_depth_m: f64,
    pub solwpv_mode: i32,
    pub mofe_hourly_carry_arrays_enabled: bool,
    pub lane_substeps: usize,
    pub drainage_capacity_m: f64,
    pub drain_enabled: bool,
    pub drain_depth_m: f64,
    pub drain_spacing_m: f64,
    pub drain_diameter_m: f64,
    pub layers: Vec<DirectSubsurfaceLayerInputs>,
}

impl DirectSubsurfaceComputeInputs {
    #[must_use]
    pub fn neutral() -> Self {
        Self {
            avg_slope: 0.0,
            slope_length_m: 1.0,
            lateral_anisotropy_ratio: 1.0,
            soil_depth_m: 1.0,
            solwpv_mode: 2006,
            mofe_hourly_carry_arrays_enabled: false,
            lane_substeps: 1,
            drainage_capacity_m: 0.0,
            drain_enabled: false,
            drain_depth_m: 0.5,
            drain_spacing_m: 1.0,
            drain_diameter_m: 0.1,
            layers: vec![DirectSubsurfaceLayerInputs::neutral()],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceComputeState {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub lateral_flow_m: f64,
    pub tile_drainage_m: f64,
    pub subsurface_loss_m: f64,
    pub lateral_potential_m: f64,
    pub lateral_target_m: f64,
    pub drainage_target_m: f64,
    pub lateral_capacity_m: f64,
    pub water_yield_m: f64,
    pub saturated_depth_m: f64,
    pub unsaturated_depth_m: f64,
    pub hourly_lateral_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub hourly_saturation_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub lateral_layer_withdrawal_m: Vec<f64>,
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
}

impl DirectSubsurfaceComputeState {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            interleaved_ledger: None,
            soil_water_before_m: 0.0,
            soil_water_after_m: 0.0,
            lateral_flow_m: 0.0,
            tile_drainage_m: 0.0,
            subsurface_loss_m: 0.0,
            lateral_potential_m: 0.0,
            lateral_target_m: 0.0,
            drainage_target_m: 0.0,
            lateral_capacity_m: 0.0,
            water_yield_m: 0.0,
            saturated_depth_m: 0.0,
            unsaturated_depth_m: 0.0,
            hourly_lateral_carry_m: [0.0; MOFE_HOURLY_CARRY_ARRAY_COUNT],
            hourly_saturation_carry_m: [0.0; MOFE_HOURLY_CARRY_ARRAY_COUNT],
            lateral_layer_withdrawal_m: Vec::new(),
            layer_state_after: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceComputeDownstreamOperands {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub lateral_flow_m: f64,
    pub tile_drainage_m: f64,
    pub subsurface_loss_m: f64,
    pub lateral_target_m: f64,
    pub drainage_target_m: f64,
    pub lateral_capacity_m: f64,
    pub hourly_lateral_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub hourly_saturation_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub lateral_layer_withdrawal_m: Vec<f64>,
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
}

impl DirectSubsurfaceComputeDownstreamOperands {
    #[must_use]
    pub fn zero() -> Self {
        Self {
            interleaved_ledger: None,
            soil_water_before_m: 0.0,
            soil_water_after_m: 0.0,
            lateral_flow_m: 0.0,
            tile_drainage_m: 0.0,
            subsurface_loss_m: 0.0,
            lateral_target_m: 0.0,
            drainage_target_m: 0.0,
            lateral_capacity_m: 0.0,
            hourly_lateral_carry_m: [0.0; MOFE_HOURLY_CARRY_ARRAY_COUNT],
            hourly_saturation_carry_m: [0.0; MOFE_HOURLY_CARRY_ARRAY_COUNT],
            lateral_layer_withdrawal_m: Vec::new(),
            layer_state_after: Vec::new(),
        }
    }
}

impl From<DirectSubsurfaceComputeState> for DirectSubsurfaceComputeDownstreamOperands {
    fn from(state: DirectSubsurfaceComputeState) -> Self {
        Self {
            interleaved_ledger: state.interleaved_ledger,
            soil_water_before_m: state.soil_water_before_m,
            soil_water_after_m: state.soil_water_after_m,
            lateral_flow_m: state.lateral_flow_m,
            tile_drainage_m: state.tile_drainage_m,
            subsurface_loss_m: state.subsurface_loss_m,
            lateral_target_m: state.lateral_target_m,
            drainage_target_m: state.drainage_target_m,
            lateral_capacity_m: state.lateral_capacity_m,
            hourly_lateral_carry_m: state.hourly_lateral_carry_m,
            hourly_saturation_carry_m: state.hourly_saturation_carry_m,
            lateral_layer_withdrawal_m: state.lateral_layer_withdrawal_m,
            layer_state_after: state.layer_state_after,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceComputeShadowProjection {
    /// Some denotes cumulative shared-hourly accounting from the day initial state.
    pub interleaved_ledger: Option<DirectInterleavedHydrologyLedger>,
    pub lane_index: usize,
    pub day_index: usize,
    pub soil_water_before_m: f64,
    pub soil_water_after_m: f64,
    pub lateral_flow_m: f64,
    pub tile_drainage_m: f64,
    pub subsurface_loss_m: f64,
    pub lateral_target_m: f64,
    pub drainage_target_m: f64,
    pub lateral_capacity_m: f64,
    pub hourly_lateral_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub hourly_saturation_carry_m: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    pub layer_state_after: Vec<DirectSubsurfaceLayerState>,
    pub lateral_layer_withdrawal_m: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectPercolationSpanReport {
    pub phase_count: usize,
    pub phase_entry_count: u64,
    pub direct_compute_count: u64,
    pub state_mutation_count: u64,
    pub downstream_operand_count: u64,
    pub shadow_projection_count: u64,
    pub compatibility_edge_invocation_count: u64,
    pub percolation_shadow_projection: DirectPercolationShadowProjection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectSubsurfaceComputeSpanReport {
    pub phase_count: usize,
    pub phase_entry_count: u64,
    pub direct_compute_count: u64,
    pub state_mutation_count: u64,
    pub downstream_operand_count: u64,
    pub shadow_projection_count: u64,
    pub compatibility_edge_invocation_count: u64,
    pub subsurface_compute_shadow_projection: DirectSubsurfaceComputeShadowProjection,
}

#[derive(Default)]
struct DrainageRun {
    tile_drainage_m: f64,
    drainage_target_m: f64,
}

#[derive(Default)]
struct LateralRun {
    flow_m: f64,
    potential_m: f64,
    target_m: f64,
    capacity_m: f64,
    water_yield_m: f64,
    saturated_depth_m: f64,
    unsaturated_depth_m: f64,
    hourly_lateral_carry: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    hourly_saturation_carry: [f64; MOFE_HOURLY_CARRY_ARRAY_COUNT],
    layer_withdrawal_m: Vec<f64>,
}

/// Day-persistent source drainage/lateral capacity state for the native
/// 24-hour candidate. A new value is deliberately not constructed per hour.
pub(crate) struct NativeDrainageLateralRun {
    drainage: DrainageRun,
    lateral: LateralRun,
}

impl NativeDrainageLateralRun {
    pub(crate) fn new(layer_count: usize) -> Result<Self, DirectRuntimeError> {
        if layer_count == 0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_subsurface.layer_count",
            });
        }
        Ok(Self {
            drainage: DrainageRun::default(),
            lateral: LateralRun {
                layer_withdrawal_m: vec![0.0; layer_count],
                ..LateralRun::default()
            },
        })
    }

    pub(crate) fn tile_drainage_m(&self) -> f64 {
        self.drainage.tile_drainage_m
    }
}

#[derive(Default)]
struct LateralMetrics {
    saturated_depth_m: f64,
    conductivity_depth_sum: f64,
    conductivity_active_depth_sum: f64,
    avpora: f64,
    avfca: f64,
    avcoca: f64,
    capacity_m: f64,
    legacy_saturation_fraction: f64,
}

fn validate_percolation_inputs(inputs: &DirectPercolationInputs) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m(
        "percolation.soil_water_initial_m",
        inputs.soil_water_initial_m,
    )?;
    validate_nonnegative_direct_m(
        "percolation.same_pass_infiltration_m",
        inputs.same_pass_infiltration_m,
    )?;
    validate_nonnegative_direct_m("percolation.tillage_depth_m", inputs.tillage_depth_m)?;
    if inputs.lane_substeps == 0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "percolation.lane_substeps",
        });
    }
    if inputs.restrictive_layer_enabled {
        validate_nonnegative_direct_m(
            "percolation.restrictive_layer_conductivity_m_s",
            inputs.restrictive_layer_conductivity_m_s,
        )?;
        if inputs.lane_substeps > 1 {
            validate_positive(
                "percolation.restrictive_layer_thickness_m",
                inputs.restrictive_layer_thickness_m,
            )?;
        }
    }
    Ok(())
}

fn validate_subsurface_inputs(
    inputs: &DirectSubsurfaceComputeInputs,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("subsurface.avg_slope", inputs.avg_slope)?;
    validate_positive("subsurface.slope_length_m", inputs.slope_length_m)?;
    validate_positive(
        "subsurface.lateral_anisotropy_ratio",
        inputs.lateral_anisotropy_ratio,
    )?;
    validate_positive("subsurface.soil_depth_m", inputs.soil_depth_m)?;
    if inputs.solwpv_mode < 0 || inputs.lane_substeps == 0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "subsurface.branch_config",
        });
    }
    if inputs.mofe_hourly_carry_arrays_enabled
        && inputs.lane_substeps != MOFE_HOURLY_CARRY_ARRAY_COUNT
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "subsurface.lane_substeps",
        });
    }
    validate_nonnegative_direct_m("subsurface.drainage_capacity_m", inputs.drainage_capacity_m)?;
    validate_positive("subsurface.drain_depth_m", inputs.drain_depth_m)?;
    validate_positive("subsurface.drain_spacing_m", inputs.drain_spacing_m)?;
    validate_positive("subsurface.drain_diameter_m", inputs.drain_diameter_m)?;
    Ok(())
}

fn validate_layers(
    field: &'static str,
    layers: &[DirectSubsurfaceLayerState],
) -> Result<(), DirectRuntimeError> {
    if layers.is_empty() {
        return Err(DirectRuntimeError::DirectDomainViolation { field });
    }
    for layer in layers {
        validate_nonnegative_direct_m("layer.theta_m", layer.theta_m)?;
        validate_nonnegative_direct_m("layer.field_capacity_m", layer.field_capacity_m)?;
        validate_positive("layer.upper_limit_m", layer.upper_limit_m)?;
        validate_positive("layer.conductivity_m_s", layer.conductivity_m_s)?;
        validate_positive("layer.depth_m", layer.depth_m)?;
        validate_nonnegative_direct_m("layer.residual_theta", layer.residual_theta)?;
        validate_nonnegative_direct_m("layer.frozen_depth_m", layer.frozen_depth_m)?;
        validate_nonnegative_direct_m("layer.frozen_water_m", layer.frozen_water_m)?;
        validate_positive_fraction("layer.porosity", layer.porosity)?;
        validate_positive_fraction("layer.field_capacity_theta", layer.field_capacity_theta)?;
        validate_positive_fraction("layer.coca", layer.coca)?;
        validate_positive(
            "layer.lateral_conductivity_m_s",
            layer.lateral_conductivity_m_s,
        )?;
        if layer.field_capacity_m > layer.upper_limit_m + WB11_ZERO_THRESHOLD
            || layer.frozen_depth_m > layer.depth_m + WB11_ZERO_THRESHOLD
        {
            return Err(DirectRuntimeError::DirectDomainViolation { field: "layer" });
        }
    }
    Ok(())
}

fn validate_positive(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if value > WB11_ZERO_THRESHOLD {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

fn validate_positive_fraction(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_positive(field, value)?;
    if value <= 1.0 + WB11_ZERO_THRESHOLD {
        Ok(())
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

fn count_to_f64(field: &'static str, count: usize) -> Result<f64, DirectRuntimeError> {
    let value = count
        .to_string()
        .parse::<f64>()
        .map_err(|_| DirectRuntimeError::DirectDomainViolation { field })?;
    validate_positive(field, value)?;
    Ok(value)
}

fn aggregate_soil_water(layers: &[DirectSubsurfaceLayerState]) -> Result<f64, DirectRuntimeError> {
    let mut soil_water_m = 0.0;
    for layer in layers {
        let unfrozen_depth_m = (layer.depth_m - layer.frozen_depth_m).max(0.0);
        soil_water_m += layer.theta_m + layer.residual_theta * unfrozen_depth_m;
        validate_finite("percolation.aggregate_soil_water_m", soil_water_m)?;
    }
    Ok(soil_water_m.max(0.0))
}

/// Gross mass movement recorded at the source debit/credit operation.  This
/// deliberately carries no enthalpy: the native caloric transport owner binds
/// evolving donor H after the hydraulic plan is sealed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum DirectNativeHydraulicGrossEdge {
    ExternalIngress {
        receiver_layer: usize,
        amount_m: f64,
    },
    Internal {
        donor_layer: usize,
        receiver_layer: usize,
        amount_m: f64,
        source: DirectNativeHydraulicInternalSource,
    },
    ExternalEgress {
        donor_layer: usize,
        amount_m: f64,
        sink: DirectNativeHydraulicExternalSink,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectNativeHydraulicInternalSource {
    Percolation,
    NativePoreCap,
}

impl DirectNativeHydraulicInternalSource {
    /// Canonical adjacent-layer direction, shared by owner and wire admission.
    #[must_use]
    pub fn permits_layer_pair(self, donor: usize, receiver: usize, layers: usize) -> bool {
        if donor >= layers || receiver >= layers {
            return false;
        }
        match self {
            Self::Percolation => donor.checked_add(1) == Some(receiver),
            Self::NativePoreCap => donor.checked_sub(1) == Some(receiver),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectNativeHydraulicExternalSink {
    BottomPercolation,
    TileDrain,
    Lateral,
    TopSaturation,
    Plant,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct DirectNativeHydraulicEdgeRecorder {
    pub(crate) edges: Vec<DirectNativeHydraulicGrossEdge>,
}

fn apply_same_pass_infiltration(
    layers: &mut [DirectSubsurfaceLayerState],
    infiltration_m: f64,
    tillage_depth_m: f64,
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<(), DirectRuntimeError> {
    validate_nonnegative_direct_m("percolation.same_pass_infiltration_m", infiltration_m)?;
    if infiltration_m <= 0.0 {
        return Ok(());
    }
    let first_depth = layers
        .first()
        .ok_or(DirectRuntimeError::DirectDomainViolation {
            field: "percolation.layers",
        })?
        .depth_m;
    let resolved_tillage_depth_m = if tillage_depth_m > WB11_ZERO_THRESHOLD {
        tillage_depth_m
    } else {
        first_depth
    };
    validate_positive(
        "percolation.resolved_tillage_depth_m",
        resolved_tillage_depth_m,
    )?;

    let mut remaining_infiltration_m = infiltration_m;
    let mut cumulative_depth_m = 0.0;
    for (layer_index, layer) in layers.iter_mut().enumerate() {
        if remaining_infiltration_m <= 0.0 {
            break;
        }
        cumulative_depth_m += layer.depth_m;
        let add_to_layer = if cumulative_depth_m < resolved_tillage_depth_m - WB11_ZERO_THRESHOLD {
            remaining_infiltration_m * layer.depth_m / resolved_tillage_depth_m
        } else {
            remaining_infiltration_m
        };
        validate_nonnegative_direct_m("percolation.layer_infiltration_m", add_to_layer)?;
        layer.theta_m += add_to_layer.max(0.0);
        if let Some(recorder) = recorder.as_deref_mut() {
            recorder
                .edges
                .push(DirectNativeHydraulicGrossEdge::ExternalIngress {
                    receiver_layer: layer_index,
                    amount_m: add_to_layer,
                });
        }
        validate_finite("percolation.layer_theta_m", layer.theta_m)?;
        remaining_infiltration_m -= add_to_layer;
    }

    if remaining_infiltration_m > 0.0 {
        let last_index = layers.len() - 1;
        let last = layers
            .last_mut()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "percolation.layers",
            })?;
        last.theta_m += remaining_infiltration_m;
        if let Some(recorder) = recorder {
            recorder
                .edges
                .push(DirectNativeHydraulicGrossEdge::ExternalIngress {
                    receiver_layer: last_index,
                    amount_m: remaining_infiltration_m,
                });
        }
        validate_finite("percolation.layer_theta_m", last.theta_m)?;
    }
    Ok(())
}

fn run_percolation_substep(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectPercolationInputs,
    per_layer_flux_m: &mut [f64],
    lane_substeps_f64: f64,
    native_ice_multiplier: Option<&[f64]>,
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<f64, DirectRuntimeError> {
    let mut substep_deep_seepage_m = 0.0;
    for layer_index in (0..layers.len()).rev() {
        substep_deep_seepage_m += route_percolation_layer(
            layers,
            inputs,
            per_layer_flux_m,
            lane_substeps_f64,
            native_ice_multiplier,
            layer_index,
            recorder.as_deref_mut(),
        )?;
    }
    Ok(substep_deep_seepage_m)
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeIngressPercolationResult {
    pub(crate) plan: super::native_pmet::NativePmetPlan,
    pub(crate) layers: Vec<DirectSubsurfaceLayerState>,
    pub(crate) recorder: DirectNativeHydraulicEdgeRecorder,
    pub(crate) deep_seepage_m: f64,
    pub(crate) per_layer_flux_m: Vec<f64>,
    /// Original native-depth view after the source tail and top saturation,
    /// immediately before the hour-24 SWU debit.  This is transient receipt
    /// custody, never a Direct frame field.
    pub(crate) pre_swu_scratch_m: Option<Vec<f64>>,
}

/// Apply one WB14 hourly ingress to the anchored native source profile and
/// replay the recorder's gross hydraulic edges into the PMET scratch view.
pub(crate) fn run_native_ingress_percolation(
    projection: NativePmetAnchorProjection,
    identity: NativePmetPlanId,
    inputs: &DirectPercolationInputs,
    ingress_m: f64,
) -> Result<NativeIngressPercolationResult, DirectRuntimeError> {
    // WB14 supplies the sole native ingress edge.  The legacy same-pass slot
    // is therefore not a harmless alternate diagnostic here: accepting it
    // would silently discard a second source owner.
    if inputs.same_pass_infiltration_m != 0.0 || inputs.same_pass_infiltration_lineage {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_percolation.legacy_ingress",
        });
    }
    if inputs.water_balance_cadence != super::DirectWaterBalanceCadence::Hourly {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_percolation.cadence",
        });
    }
    validate_percolation_inputs(inputs)?;
    if inputs.lane_substeps != 24 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_percolation.lane_substeps",
        });
    }
    if projection.anchored_scratch_m.len() != inputs.layers.len()
        || projection.anchored_field_capacity_m.len() != inputs.layers.len()
        || projection.anchored_upper_limit_m.len() != inputs.layers.len()
        || projection.anchored_residual_m.len() != inputs.layers.len()
        || projection.anchored_ice_pore_depth_m.len() != inputs.layers.len()
        || projection.anchored_ice_mass_m.len() != inputs.layers.len()
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_percolation.layer_count",
        });
    }
    validate_nonnegative_direct_m("native_percolation.ingress_m", ingress_m)?;
    let mut layers = inputs.layers.clone();
    let mut native_ice_multiplier = Vec::with_capacity(layers.len());
    for (index, layer) in layers.iter_mut().enumerate() {
        layer.theta_m = projection.anchored_scratch_m[index];
        layer.field_capacity_m = projection.anchored_field_capacity_m[index];
        layer.upper_limit_m = projection.anchored_upper_limit_m[index];
        // The immutable PMET R0 remains in the plan; this is only the source
        // percolation scratch threshold for the anchored post-thermal hour.
        layer.residual_theta = projection.anchored_residual_m[index] / layer.depth_m;
        layer.frozen_depth_m = 0.0;
        layer.frozen_water_m = projection.anchored_ice_mass_m[index];
        let multiplier = native_ice_conductivity_factor(
            projection.anchored_ice_pore_depth_m[index],
            layer.depth_m,
            layer.porosity,
        )?;
        native_ice_multiplier.push(multiplier);
    }
    validate_layers("native_percolation.layers", &layers)?;
    let mut recorder = DirectNativeHydraulicEdgeRecorder::default();
    apply_same_pass_infiltration(
        &mut layers,
        ingress_m,
        inputs.tillage_depth_m,
        Some(&mut recorder),
    )?;
    let mut per_layer_flux_m = vec![0.0; layers.len()];
    let lane_substeps_f64 = count_to_f64("native_percolation.lane_substeps", inputs.lane_substeps)?;
    let deep_seepage_m = run_percolation_substep(
        &mut layers,
        inputs,
        &mut per_layer_flux_m,
        lane_substeps_f64,
        Some(&native_ice_multiplier),
        Some(&mut recorder),
    )?;
    let mut plan = projection.plan;
    for edge in &recorder.edges {
        plan = match *edge {
            DirectNativeHydraulicGrossEdge::ExternalIngress {
                receiver_layer,
                amount_m,
            } => plan
                .ingress_credit(identity, receiver_layer, amount_m)
                .map_err(DirectRuntimeError::NativePmetAdmission)?,
            DirectNativeHydraulicGrossEdge::Internal {
                donor_layer,
                receiver_layer,
                amount_m,
                ..
            } => plan
                .percolation_debit(identity, donor_layer, amount_m)
                .and_then(|next| next.ingress_credit(identity, receiver_layer, amount_m))
                .map_err(DirectRuntimeError::NativePmetAdmission)?,
            DirectNativeHydraulicGrossEdge::ExternalEgress {
                donor_layer,
                amount_m,
                ..
            } => plan
                .percolation_debit(identity, donor_layer, amount_m)
                .map_err(DirectRuntimeError::NativePmetAdmission)?,
        };
    }
    Ok(NativeIngressPercolationResult {
        plan,
        layers,
        recorder,
        deep_seepage_m,
        per_layer_flux_m,
        pre_swu_scratch_m: None,
    })
}

pub(crate) fn bind_native_demand_and_pore_cap(
    mut result: NativeIngressPercolationResult,
    identity: NativePmetPlanId,
    root: &crate::direct_runtime::DirectNativeGroundRootDemandWitness,
) -> Result<NativeIngressPercolationResult, DirectRuntimeError> {
    let hour = result.plan.hour();
    let plan = if hour == 24 {
        let root_inputs = super::native_pmet::RootInputs::new(
            root.root_depth_m.as_meters(),
            root.lai.as_f64(),
            root.management_pltol
                .map(openwepp_unit_boundary::FiniteDimensionless::as_f64),
        )
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
        match &root.demand {
            crate::direct_runtime::DirectNativeGroundDemandWitness::Pmet {
                eto_mm_day,
                kcb_adjusted,
                rawp,
            } => {
                let demand = super::native_pmet::PmetDemand::already_adjusted(
                    eto_mm_day.as_millimeters_per_day(),
                    kcb_adjusted.as_f64(),
                    rawp.as_f64(),
                )
                .map_err(DirectRuntimeError::NativePmetAdmission)?;
                result
                    .plan
                    .bind_pmet_demand(identity, root_inputs, demand)
                    .map_err(DirectRuntimeError::NativePmetAdmission)?
            }
            crate::direct_runtime::DirectNativeGroundDemandWitness::Pt { eu_m } => result
                .plan
                .bind_pt_demand(identity, root_inputs, eu_m.as_meters())
                .map_err(DirectRuntimeError::NativePmetAdmission)?,
        }
    } else {
        result
            .plan
            .bind_no_demand(identity)
            .map_err(DirectRuntimeError::NativePmetAdmission)?
    };
    let plan = plan
        .pore_cap(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let scratch = plan
        .capped_scratch_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let field_capacity = plan
        .capped_field_capacity_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let upper_limit = plan
        .capped_upper_limit_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let residual = plan
        .capped_residual_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let ice_mass = plan
        .capped_ice_mass_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let upward_edges = plan
        .capped_upward_edges_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    if result.layers.len() != scratch.len()
        || field_capacity.len() != scratch.len()
        || upper_limit.len() != scratch.len()
        || residual.len() != scratch.len()
        || ice_mass.len() != scratch.len()
        || upward_edges.len() != scratch.len()
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_pore_cap.layer_count",
        });
    }
    for index in 0..result.layers.len() {
        let layer = &mut result.layers[index];
        layer.theta_m = scratch[index];
        layer.field_capacity_m = field_capacity[index];
        layer.upper_limit_m = upper_limit[index];
        layer.residual_theta = residual[index] / layer.depth_m;
        layer.frozen_depth_m = 0.0;
        layer.frozen_water_m = ice_mass[index];
    }
    for donor_layer in (1..upward_edges.len()).rev() {
        let amount_m = upward_edges[donor_layer];
        if amount_m > 0.0 {
            result
                .recorder
                .edges
                .push(DirectNativeHydraulicGrossEdge::Internal {
                    donor_layer,
                    receiver_layer: donor_layer - 1,
                    amount_m,
                    source: DirectNativeHydraulicInternalSource::NativePoreCap,
                });
        }
    }
    result.plan = plan;
    Ok(result)
}

/// Execute the source-owned drainage/lateral tail after the native pore cap,
/// then let the native plan own top saturation and (only at hour 24) SWU.
/// `run` is supplied by the day caller so daily drainage capacity cannot reset
/// at an hourly boundary.
#[allow(
    clippy::too_many_lines,
    reason = "The source hydraulic tail must retain explicit gross-edge chronology."
)]
pub(crate) fn seal_native_drainage_lateral_and_swu(
    mut result: NativeIngressPercolationResult,
    identity: NativePmetPlanId,
    inputs: &DirectSubsurfaceComputeInputs,
    day_index: usize,
    lane_index: usize,
    hour_index: usize,
    run: &mut NativeDrainageLateralRun,
) -> Result<NativeIngressPercolationResult, DirectRuntimeError> {
    if inputs.lane_substeps != 24 || hour_index >= 24 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.hour_grid",
        });
    }
    let expected_plan_hour =
        u8::try_from(hour_index + 1).map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.hour_grid",
        })?;
    if result.plan.hour() != expected_plan_hour {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.plan_hour",
        });
    }
    validate_subsurface_inputs(inputs)?;
    validate_layers("native_subsurface.layers", &result.layers)?;
    if inputs.layers.len() != result.layers.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.layer_count",
        });
    }
    if run.lateral.layer_withdrawal_m.len() != result.layers.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.run_layer_count",
        });
    }

    // The post-thermal ice factor is composed once with each already-selected
    // source conductivity surface. The source tail then retains its ordinary
    // drainage/lateral equations and persistent capacity accounting.
    let ice_pore_depth = result
        .plan
        .capped_ice_pore_depth_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    if ice_pore_depth.len() != result.layers.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.ice_layer_count",
        });
    }
    let mut native_layers = result.layers.clone();
    for (index, layer) in native_layers.iter_mut().enumerate() {
        let factor =
            native_ice_conductivity_factor(ice_pore_depth[index], layer.depth_m, layer.porosity)?;
        layer.conductivity_m_s *= factor;
        layer.lateral_conductivity_m_s *= factor;
        validate_nonnegative_direct_m("native_subsurface.conductivity", layer.conductivity_m_s)?;
        validate_nonnegative_direct_m(
            "native_subsurface.lateral_conductivity",
            layer.lateral_conductivity_m_s,
        )?;
    }
    let lane_substeps_f64 = count_to_f64("native_subsurface.lane_substeps", inputs.lane_substeps)?;
    let edge_start = result.recorder.edges.len();
    run_drainage_substep(
        &mut native_layers,
        inputs,
        lane_substeps_f64,
        &mut run.drainage,
        Some(&mut result.recorder),
    )?;
    run_lateral_substep(
        &mut native_layers,
        inputs,
        lane_substeps_f64,
        day_index,
        lane_index,
        hour_index,
        &mut run.lateral,
        Some(&mut result.recorder),
        true,
    )?;
    let mut plan = result.plan;
    for edge in &result.recorder.edges[edge_start..] {
        if let DirectNativeHydraulicGrossEdge::ExternalEgress {
            donor_layer,
            amount_m,
            sink:
                DirectNativeHydraulicExternalSink::TileDrain
                | DirectNativeHydraulicExternalSink::Lateral,
        } = *edge
        {
            plan = plan
                .drainage_debit(identity, donor_layer, amount_m)
                .map_err(DirectRuntimeError::NativePmetAdmission)?;
        }
    }
    plan = plan
        .top_saturation(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    if hour_index == 23 {
        result.pre_swu_scratch_m = Some(
            plan.saturated_scratch_m(identity)
                .map_err(DirectRuntimeError::NativePmetAdmission)?
                .to_vec(),
        );
    }
    let plan = if hour_index == 23 {
        plan.swu(identity)
            .map_err(DirectRuntimeError::NativePmetAdmission)?
    } else {
        plan
    };
    let plan = plan
        .seal(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    let top_saturation_m = plan
        .sealed_top_saturation_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    if top_saturation_m > 0.0 {
        result
            .recorder
            .edges
            .push(DirectNativeHydraulicGrossEdge::ExternalEgress {
                donor_layer: 0,
                amount_m: top_saturation_m,
                sink: DirectNativeHydraulicExternalSink::TopSaturation,
            });
    }
    if let Some(uptake) = plan
        .sealed_root_uptake_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?
    {
        for (donor_layer, amount_m) in uptake.iter().copied().enumerate() {
            if amount_m > 0.0 {
                result
                    .recorder
                    .edges
                    .push(DirectNativeHydraulicGrossEdge::ExternalEgress {
                        donor_layer,
                        amount_m,
                        sink: DirectNativeHydraulicExternalSink::Plant,
                    });
            }
        }
    }
    let scratch = plan
        .sealed_scratch_m(identity)
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
    if scratch.len() != result.layers.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_subsurface.sealed_layer_count",
        });
    }
    for (layer, theta_m) in result.layers.iter_mut().zip(scratch.iter().copied()) {
        layer.theta_m = theta_m;
    }
    result.plan = plan;
    Ok(result)
}

fn route_percolation_layer(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectPercolationInputs,
    per_layer_flux_m: &mut [f64],
    lane_substeps_f64: f64,
    native_ice_multiplier: Option<&[f64]>,
    layer_index: usize,
    recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<f64, DirectRuntimeError> {
    let layer_theta_m = layers[layer_index].theta_m;
    let layer_field_capacity_m = layers[layer_index].field_capacity_m;
    let layer_upper_limit_m = layers[layer_index].upper_limit_m;
    let layer_frozen_water_m = layers[layer_index].frozen_water_m;
    let layer_count = layers.len();
    let effective_field_capacity_m = (layer_field_capacity_m - layer_frozen_water_m).max(0.0);
    let excess_m = layer_theta_m - effective_field_capacity_m;
    if excess_m <= WB11_ZERO_THRESHOLD {
        return Ok(0.0);
    }
    let saturation_ratio = (layer_theta_m + layer_frozen_water_m) / layer_upper_limit_m;
    validate_nonnegative_direct_m("percolation.saturation_ratio", saturation_ratio)?;
    let is_bottom_layer = layer_index == layer_count - 1;
    let lower_ratio = if is_bottom_layer {
        0.0
    } else {
        let lower_layer = &layers[layer_index + 1];
        (lower_layer.theta_m + lower_layer.frozen_water_m) / lower_layer.upper_limit_m
    };
    validate_nonnegative_direct_m("percolation.lower_saturation_ratio", lower_ratio)?;
    let saturated_lower_boundary = is_bottom_layer || lower_ratio >= WB18_PERC_SATURATION_THRESHOLD;
    let fx = percolation_layer_fx(
        layer_field_capacity_m,
        layer_upper_limit_m,
        saturation_ratio,
        inputs.lane_substeps == 1,
        saturated_lower_boundary,
    )?;
    let effective_conductivity_m_s = effective_percolation_conductivity(
        layers,
        inputs,
        layer_index,
        is_bottom_layer,
        native_ice_multiplier,
    )?;
    let ks_adjusted_m_s = effective_conductivity_m_s * fx;
    validate_nonnegative_direct_m("percolation.ks_adjusted_m_s", ks_adjusted_m_s)?;
    let pei_pre_m = (WB18_PERC_TIMESTEP_S * ks_adjusted_m_s).min(excess_m);
    validate_nonnegative_direct_m("percolation.pei_pre_m", pei_pre_m)?;
    let pei_unscaled_m = if is_bottom_layer {
        pei_pre_m
    } else {
        pei_pre_m * (1.0 - lower_ratio.min(WB18_PERC_SATURATION_THRESHOLD)).sqrt()
    };
    let pei_m = pei_unscaled_m / lane_substeps_f64;
    validate_nonnegative_direct_m("percolation.per_layer_flux_m", pei_m)?;

    layers[layer_index].theta_m -= pei_m;
    validate_nonnegative_direct_m(
        "percolation.layer_theta_after_m",
        layers[layer_index].theta_m,
    )?;
    if is_bottom_layer {
        per_layer_flux_m[layer_index] += pei_m;
        validate_finite(
            "percolation.per_layer_flux_m",
            per_layer_flux_m[layer_index],
        )?;
        if pei_m > 0.0 {
            if let Some(recorder) = recorder {
                recorder
                    .edges
                    .push(DirectNativeHydraulicGrossEdge::ExternalEgress {
                        donor_layer: layer_index,
                        amount_m: pei_m,
                        sink: DirectNativeHydraulicExternalSink::BottomPercolation,
                    });
            }
        }
        Ok(pei_m)
    } else {
        layers[layer_index + 1].theta_m += pei_m;
        validate_finite(
            "percolation.lower_layer_theta_after_m",
            layers[layer_index + 1].theta_m,
        )?;
        if pei_m > 0.0 {
            if let Some(recorder) = recorder {
                recorder
                    .edges
                    .push(DirectNativeHydraulicGrossEdge::Internal {
                        donor_layer: layer_index,
                        receiver_layer: layer_index + 1,
                        amount_m: pei_m,
                        source: DirectNativeHydraulicInternalSource::Percolation,
                    });
            }
        }
        per_layer_flux_m[layer_index] += pei_m;
        validate_finite(
            "percolation.per_layer_flux_m",
            per_layer_flux_m[layer_index],
        )?;
        Ok(0.0)
    }
}

fn percolation_layer_fx(
    field_capacity_m: f64,
    upper_limit_m: f64,
    saturation_ratio: f64,
    daily_lane: bool,
    saturated_lower_boundary: bool,
) -> Result<f64, DirectRuntimeError> {
    let mut fx = if saturation_ratio < WB18_PERC_SATURATION_THRESHOLD {
        let fc_ul_ratio = field_capacity_m / upper_limit_m;
        validate_finite("percolation.fc_ul_ratio", fc_ul_ratio)?;
        if fc_ul_ratio >= 1.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "percolation.fc_ul_ratio",
            });
        }
        let bi = if fc_ul_ratio <= 0.0 {
            0.0
        } else {
            let derived = -WB18_PERC_BI_COEFFICIENT / fc_ul_ratio.log10();
            validate_nonnegative_direct_m("percolation.bi", derived)?;
            derived
        };
        saturation_ratio.powf(bi).max(WB18_PERC_MIN_FX)
    } else {
        1.0
    };
    if !daily_lane && saturated_lower_boundary {
        fx = 1.0;
    }
    validate_positive("percolation.fx", fx)?;
    Ok(fx)
}

/// Native v13 conductivity impedance, composed once after the ordinary source
/// conductivity selection from the canonical I/917 pore-depth projection.
fn native_ice_conductivity_factor(
    ice_pore_depth_m: f64,
    depth_m: f64,
    porosity: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_nonnegative_direct_m("native_ice.pore_depth_m", ice_pore_depth_m)?;
    validate_positive("native_ice.depth_m", depth_m)?;
    validate_positive_fraction("native_ice.porosity", porosity)?;
    let factor = 10.0_f64.powf(-6.0 * (ice_pore_depth_m / depth_m) / porosity);
    validate_finite("native_ice.conductivity_factor", factor)?;
    Ok(factor)
}

fn effective_percolation_conductivity(
    layers: &[DirectSubsurfaceLayerState],
    inputs: &DirectPercolationInputs,
    layer_index: usize,
    is_bottom_layer: bool,
    native_ice_multiplier: Option<&[f64]>,
) -> Result<f64, DirectRuntimeError> {
    let layer_conductivity_m_s = layers[layer_index].conductivity_m_s;
    let selected = if !(inputs.restrictive_layer_enabled && is_bottom_layer) {
        layer_conductivity_m_s
    } else if inputs.restrictive_layer_conductivity_m_s == 0.0 {
        0.0
    } else if inputs.lane_substeps == 1 {
        let denominator = layer_conductivity_m_s + inputs.restrictive_layer_conductivity_m_s;
        validate_positive("percolation.restrictive_denominator", denominator)?;
        let harmonic_mean =
            (2.0 * layer_conductivity_m_s * inputs.restrictive_layer_conductivity_m_s)
                / denominator;
        validate_positive("percolation.restrictive_harmonic_m_s", harmonic_mean)?;
        harmonic_mean
    } else {
        let denominator = (layers[layer_index].depth_m / layer_conductivity_m_s)
            + (inputs.restrictive_layer_thickness_m / inputs.restrictive_layer_conductivity_m_s);
        validate_positive("percolation.restrictive_weighted_denominator", denominator)?;
        let thickness_weighted =
            (layers[layer_index].depth_m + inputs.restrictive_layer_thickness_m) / denominator;
        validate_positive("percolation.restrictive_weighted_m_s", thickness_weighted)?;
        thickness_weighted
    };
    if let Some(multipliers) = native_ice_multiplier {
        let multiplier =
            *multipliers
                .get(layer_index)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "percolation.native_ice_multiplier",
                })?;
        validate_nonnegative_direct_m("percolation.native_ice_multiplier", multiplier)?;
        return Ok(selected * multiplier);
    }
    Ok(selected)
}

fn canonicalize_deep_percolation_roundoff(
    layers: &mut [DirectSubsurfaceLayerState],
    per_layer_flux_m: &mut [f64],
    deep_seepage_m: &mut f64,
) {
    if (0.0..=WB18_DEEP_PERCOLATION_ROUNDOFF_TOLERANCE_M).contains(deep_seepage_m) {
        if *deep_seepage_m > 0.0 {
            let bottom_index = layers.len() - 1;
            layers[bottom_index].theta_m += *deep_seepage_m;
            per_layer_flux_m[bottom_index] =
                (per_layer_flux_m[bottom_index] - *deep_seepage_m).max(0.0);
        }
        *deep_seepage_m = 0.0;
    }
}

fn reconcile_percolation_soil_water(
    layers: &mut [DirectSubsurfaceLayerState],
    soil_water_initial_m: f64,
    computed_soil_water_before_m: f64,
    reconcile_legacy_soil_water_from_layers: bool,
    same_pass_infiltration_m: f64,
    deep_seepage_m: f64,
) -> Result<f64, DirectRuntimeError> {
    let mut computed_soil_water_after_m = aggregate_soil_water(layers)?;
    let preserve_scalar_ledger = !reconcile_legacy_soil_water_from_layers
        && (soil_water_initial_m.max(0.0) - computed_soil_water_before_m).abs()
            <= WB18_STORAGE_ROUNDOFF_TOLERANCE_M;
    let soil_water_after_m = if preserve_scalar_ledger {
        let ledger_after_m =
            soil_water_initial_m.max(0.0) + same_pass_infiltration_m - deep_seepage_m;
        validate_nonnegative_direct_m("percolation.ledger_soil_water_after_m", ledger_after_m)?;
        ledger_after_m.max(0.0)
    } else {
        computed_soil_water_after_m
    };

    if preserve_scalar_ledger {
        let storage_roundoff_delta_m = soil_water_after_m - computed_soil_water_after_m;
        if storage_roundoff_delta_m.abs() <= WB18_STORAGE_ROUNDOFF_TOLERANCE_M {
            apply_storage_roundoff_delta(layers, storage_roundoff_delta_m)?;
            computed_soil_water_after_m = aggregate_soil_water(layers)?;
        }
        if (computed_soil_water_after_m - soil_water_after_m).abs()
            > WB18_STORAGE_ROUNDOFF_TOLERANCE_M
        {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "percolation.soil_water_after_m",
            });
        }
    }
    Ok(soil_water_after_m)
}

fn apply_storage_roundoff_delta(
    layers: &mut [DirectSubsurfaceLayerState],
    delta_m: f64,
) -> Result<(), DirectRuntimeError> {
    if delta_m.abs() <= f64::EPSILON {
        return Ok(());
    }
    if delta_m > 0.0 {
        let bottom = layers
            .last_mut()
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "percolation.layers",
            })?;
        bottom.theta_m += delta_m;
        validate_nonnegative_direct_m("percolation.roundoff_theta_m", bottom.theta_m)?;
        return Ok(());
    }
    let debit_m = -delta_m;
    if let Some(index) = layers
        .iter()
        .rposition(|layer| layer.theta_m + WB11_ZERO_THRESHOLD >= debit_m)
    {
        layers[index].theta_m = (layers[index].theta_m - debit_m).max(0.0);
        validate_nonnegative_direct_m("percolation.roundoff_theta_m", layers[index].theta_m)?;
        return Ok(());
    }
    Err(DirectRuntimeError::DirectDomainViolation {
        field: "percolation.roundoff_delta_m",
    })
}

fn run_drainage(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    lane_substeps_f64: f64,
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<DrainageRun, DirectRuntimeError> {
    let mut run = DrainageRun::default();
    for _ in 0..inputs.lane_substeps {
        run_drainage_substep(
            layers,
            inputs,
            lane_substeps_f64,
            &mut run,
            recorder.as_deref_mut(),
        )?;
    }
    Ok(run)
}

fn run_drainage_substep(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    lane_substeps_f64: f64,
    run: &mut DrainageRun,
    recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<(), DirectRuntimeError> {
    let lane_hour_fraction = WB19_DRAIN_HOURS_PER_DAY / lane_substeps_f64;
    validate_positive("subsurface.lane_hour_fraction", lane_hour_fraction)?;
    let drain_thresholds = drain_thresholds(layers)?;
    let pool_m = drainable_storage(layers, &drain_thresholds);
    let remaining_capacity_m = (inputs.drainage_capacity_m - run.tile_drainage_m).max(0.0);
    let potential = drainage_potential(layers, inputs, remaining_capacity_m, lane_hour_fraction)?;
    let target_m = potential.0.min(remaining_capacity_m).min(pool_m);
    let withdrawn_m = withdraw_tile_to_surface(
        layers,
        &drain_thresholds,
        potential.1,
        target_m,
        recorder,
        DirectNativeHydraulicExternalSink::TileDrain,
    );
    validate_nonnegative_direct_m("subsurface.tile_drainage_substep_m", withdrawn_m)?;
    run.drainage_target_m += target_m;
    run.tile_drainage_m += withdrawn_m;
    validate_finite("subsurface.drainage_target_m", run.drainage_target_m)?;
    validate_finite("subsurface.tile_drainage_m", run.tile_drainage_m)?;
    Ok(())
}

fn drainage_potential(
    layers: &[DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    remaining_capacity_m: f64,
    lane_hour_fraction: f64,
) -> Result<(f64, usize), DirectRuntimeError> {
    let mut tile_layer_index = layers.len().saturating_sub(1);
    if !inputs.drain_enabled || remaining_capacity_m <= WB11_ZERO_THRESHOLD {
        return Ok((0.0, tile_layer_index));
    }
    let drain_thresholds = drain_thresholds(layers)?;
    let dep2watbl_m = drainage_depth_to_water_table(inputs, layers, &drain_thresholds)?;
    if dep2watbl_m <= inputs.drain_depth_m + WB11_ZERO_THRESHOLD {
        tile_layer_index = drainage_tile_layer_index(layers, inputs.drain_depth_m);
        let potential_m = drainage_potential_flux(inputs, layers, dep2watbl_m, lane_hour_fraction)?;
        validate_nonnegative_direct_m("subsurface.drainage_potential_m", potential_m)?;
        Ok((potential_m, tile_layer_index))
    } else {
        Ok((0.0, tile_layer_index))
    }
}

fn drainage_depth_to_water_table(
    inputs: &DirectSubsurfaceComputeInputs,
    layers: &[DirectSubsurfaceLayerState],
    drain_thresholds: &[f64],
) -> Result<f64, DirectRuntimeError> {
    let mut watbl_m = 0.0;
    let mut hit_unsaturated_zone = false;
    for index in (0..layers.len()).rev() {
        if layers[index].theta_m + WB11_ZERO_THRESHOLD >= drain_thresholds[index] {
            if !hit_unsaturated_zone {
                watbl_m += layers[index].depth_m;
            }
        } else {
            hit_unsaturated_zone = true;
        }
    }
    let dep2watbl_m = inputs.soil_depth_m - watbl_m;
    validate_finite("subsurface.dep2watbl_m", dep2watbl_m)?;
    Ok(dep2watbl_m)
}

fn drainage_tile_layer_index(layers: &[DirectSubsurfaceLayerState], drain_depth_m: f64) -> usize {
    let mut cumulative_depth_m = 0.0;
    let mut tile_layer = 0_usize;
    for (index, layer) in layers.iter().enumerate() {
        cumulative_depth_m += layer.depth_m;
        if cumulative_depth_m <= drain_depth_m + WB11_ZERO_THRESHOLD {
            tile_layer = index;
        }
    }
    (tile_layer + 1).min(layers.len().saturating_sub(1))
}

fn drainage_potential_flux(
    inputs: &DirectSubsurfaceComputeInputs,
    layers: &[DirectSubsurfaceLayerState],
    dep2watbl_m: f64,
    lane_hour_fraction: f64,
) -> Result<f64, DirectRuntimeError> {
    let dranks_cm_h = drainage_saturated_conductivity_cm_h(inputs, layers, dep2watbl_m)?;
    let drain_depth_cm = ((inputs.soil_depth_m - inputs.drain_depth_m).max(0.0) * 100.0).max(1.0);
    let spacing_cm = inputs.drain_spacing_m * 100.0;
    let radius_cm = inputs.drain_diameter_m * 50.0;
    validate_positive("subsurface.drain_spacing_cm", spacing_cm)?;
    validate_positive("subsurface.drain_radius_cm", radius_cm)?;
    let equivalent_depth_cm = drainage_equivalent_depth_cm(drain_depth_cm, spacing_cm, radius_cm)?;
    let water_table_cm = (inputs.drain_depth_m - dep2watbl_m).max(0.0) * 100.0;
    let drainage_cm_h = (8.0 * dranks_cm_h * equivalent_depth_cm * water_table_cm
        + 4.0 * dranks_cm_h * water_table_cm.powi(2))
        / spacing_cm.powi(2);
    validate_nonnegative_direct_m("subsurface.drainage_cm_h", drainage_cm_h)?;
    Ok((drainage_cm_h / 100.0) * lane_hour_fraction)
}

fn drainage_saturated_conductivity_cm_h(
    inputs: &DirectSubsurfaceComputeInputs,
    layers: &[DirectSubsurfaceLayerState],
    dep2watbl_m: f64,
) -> Result<f64, DirectRuntimeError> {
    let mut cumulative_depth_m = 0.0;
    let mut conductivity_depth_sum = 0.0;
    let mut saturated_depth_sum = 0.0;
    for layer in layers {
        cumulative_depth_m += layer.depth_m;
        if cumulative_depth_m + WB11_ZERO_THRESHOLD >= dep2watbl_m {
            conductivity_depth_sum += layer.conductivity_m_s * layer.depth_m;
            saturated_depth_sum += layer.depth_m;
        }
    }
    let dranks_cm_h = if saturated_depth_sum > WB11_ZERO_THRESHOLD {
        let saturated_conductivity_m_s = conductivity_depth_sum / saturated_depth_sum;
        saturated_conductivity_m_s * 100.0 * 3600.0
    } else {
        0.0
    };
    validate_nonnegative_direct_m("subsurface.dranks_cm_h", dranks_cm_h)?;
    if dep2watbl_m > inputs.soil_depth_m + WB11_ZERO_THRESHOLD {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "subsurface.dep2watbl_m",
        });
    }
    Ok(dranks_cm_h)
}

fn drainage_equivalent_depth_cm(
    drain_depth_cm: f64,
    spacing_cm: f64,
    radius_cm: f64,
) -> Result<f64, DirectRuntimeError> {
    let spacing_ratio = drain_depth_cm / spacing_cm;
    let equivalent_depth_cm = if spacing_ratio <= 0.3 && spacing_ratio > 0.0 {
        let radius_ratio = drain_depth_cm / radius_cm;
        validate_positive("subsurface.drain_radius_ratio", radius_ratio)?;
        let denominator = 1.0
            + spacing_ratio * ((8.0 / std::f64::consts::PI) * radius_ratio.ln() - WB19_DRAIN_ALPHA);
        validate_positive("subsurface.drain_shallow_denominator", denominator)?;
        drain_depth_cm / denominator
    } else {
        let log_term = (spacing_cm / radius_cm).ln() - 1.15;
        validate_positive("subsurface.drain_deep_log_term", log_term)?;
        (spacing_cm * std::f64::consts::PI) / (8.0 * log_term)
    };
    validate_nonnegative_direct_m("subsurface.equivalent_depth_cm", equivalent_depth_cm)?;
    Ok(equivalent_depth_cm)
}

fn run_lateral(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    lane_substeps_f64: f64,
    day_index: usize,
    lane_index: usize,
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
) -> Result<LateralRun, DirectRuntimeError> {
    let mut run = LateralRun {
        layer_withdrawal_m: vec![0.0; layers.len()],
        ..LateralRun::default()
    };
    for substep_index in 0..inputs.lane_substeps {
        run_lateral_substep(
            layers,
            inputs,
            lane_substeps_f64,
            day_index,
            lane_index,
            substep_index,
            &mut run,
            recorder.as_deref_mut(),
            false,
        )?;
    }
    Ok(run)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Retain source lateral operands and optional gross-receipt custody explicitly"
)]
fn run_lateral_substep(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    lane_substeps_f64: f64,
    day_index: usize,
    lane_index: usize,
    substep_index: usize,
    run: &mut LateralRun,
    recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
    native_top_saturation: bool,
) -> Result<(), DirectRuntimeError> {
    let active_layers = lateral_active_layers(layers, inputs)?;
    let metrics = lateral_metrics(layers, inputs, &active_layers, lane_substeps_f64)?;
    let potential_m = lateral_potential(inputs, &metrics, lane_substeps_f64)?;
    run.potential_m += potential_m;
    run.capacity_m += metrics.capacity_m;
    let withdrawal_thresholds = lateral_withdrawal_thresholds(layers)?;
    let available_pool_m = drainable_storage(layers, &withdrawal_thresholds);
    let target_m = potential_m.min(available_pool_m).min(metrics.capacity_m);
    let substep_m = withdraw_top_down(
        layers,
        &withdrawal_thresholds,
        target_m,
        &mut run.layer_withdrawal_m,
        recorder,
        DirectNativeHydraulicExternalSink::Lateral,
    );
    run.target_m += target_m;
    run.flow_m += substep_m;
    if inputs.mofe_hourly_carry_arrays_enabled {
        run.hourly_lateral_carry[substep_index] = substep_m;
    }
    if inputs.mofe_hourly_carry_arrays_enabled && !native_top_saturation {
        record_surface_saturation_carry(layers, inputs, substep_index, run, day_index, lane_index)?;
    }
    let depths = lateral_depths(inputs, &metrics, substep_m)?;
    run.water_yield_m = depths.0;
    run.saturated_depth_m = depths.1;
    run.unsaturated_depth_m = depths.2;
    validate_finite("subsurface.lateral_flow_m", run.flow_m)?;
    Ok(())
}

fn lateral_active_layers(
    layers: &[DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
) -> Result<(Vec<bool>, Vec<bool>), DirectRuntimeError> {
    if inputs.lane_substeps == 1 && !inputs.mofe_hourly_carry_arrays_enabled {
        let mut capacity = vec![false; layers.len()];
        let mut conductivity = vec![false; layers.len()];
        let mut top_contiguous_block_open = true;
        for (index, layer) in layers.iter().enumerate() {
            let active =
                layer.theta_m + WB11_ZERO_THRESHOLD >= layer.lateral_withdrawal_threshold_m();
            let accepted = if inputs.solwpv_mode < 2006 {
                let contiguous = top_contiguous_block_open && active;
                if !active {
                    top_contiguous_block_open = false;
                }
                contiguous
            } else {
                active
            };
            capacity[index] = accepted;
            conductivity[index] = accepted;
        }
        return Ok((capacity, conductivity));
    }

    let mut capacity = vec![false; layers.len()];
    let mut conductivity = vec![false; layers.len()];
    for index in 0..layers.len() {
        let lower_saturated = lateral_lower_layer_saturated(layers, index)?;
        capacity[index] = layers[index].theta_m + WB11_ZERO_THRESHOLD
            >= layers[index].lateral_withdrawal_threshold_m()
            && lower_saturated;
        conductivity[index] = layers[index].theta_m + WB11_ZERO_THRESHOLD
            >= layers[index].drain_threshold_m()
            && lower_saturated;
    }
    Ok((capacity, conductivity))
}

fn lateral_lower_layer_saturated(
    layers: &[DirectSubsurfaceLayerState],
    index: usize,
) -> Result<bool, DirectRuntimeError> {
    if index + 1 == layers.len() {
        return Ok(true);
    }
    validate_positive(
        "subsurface.lower_upper_limit_m",
        layers[index + 1].upper_limit_m,
    )?;
    Ok(layers[index + 1].theta_m / layers[index + 1].upper_limit_m >= 1.0 - WB11_ZERO_THRESHOLD)
}

fn lateral_metrics(
    layers: &[DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    active_layers: &(Vec<bool>, Vec<bool>),
    lane_substeps_f64: f64,
) -> Result<LateralMetrics, DirectRuntimeError> {
    let saturated_depth_m = active_layers
        .0
        .iter()
        .zip(layers.iter())
        .filter_map(|(active, layer)| active.then_some(layer.depth_m))
        .sum::<f64>();
    let mut metrics = LateralMetrics {
        saturated_depth_m,
        legacy_saturation_fraction: 1.0,
        ..LateralMetrics::default()
    };
    if saturated_depth_m <= WB11_ZERO_THRESHOLD {
        return Ok(metrics);
    }
    let legacy_daily_lateral = inputs.lane_substeps == 1
        && !inputs.mofe_hourly_carry_arrays_enabled
        && inputs.solwpv_mode < 2006;
    let mut daily_average_storage = 0.0_f64;
    let mut daily_average_upper_limit = 0.0_f64;
    let mut daily_average_hk = 0.0_f64;
    for (index, layer) in layers.iter().enumerate() {
        if active_layers.0[index] {
            metrics.capacity_m += (layer.theta_m - layer.lateral_withdrawal_threshold_m()).max(0.0);
        }
        if !active_layers.1[index] {
            continue;
        }
        let layer_weight = layer.depth_m / saturated_depth_m;
        metrics.conductivity_active_depth_sum += layer.depth_m;
        metrics.avpora += layer.porosity * layer_weight;
        metrics.avfca += layer.field_capacity_theta * layer_weight;
        metrics.avcoca += layer.coca * layer_weight;
        if legacy_daily_lateral {
            let layer_hk = lateral_layer_hk(layer)?;
            let effective_upper_limit_m = (layer.upper_limit_m - layer.frozen_water_m).max(0.0);
            metrics.conductivity_depth_sum += layer.conductivity_m_s * layer.depth_m;
            daily_average_storage += layer.theta_m * layer_weight;
            daily_average_upper_limit += effective_upper_limit_m * layer_weight;
            daily_average_hk += layer_hk * layer_weight;
        } else if inputs.lane_substeps == 1 && !inputs.mofe_hourly_carry_arrays_enabled {
            add_daily_lateral_conductivity(layer, inputs, &mut metrics)?;
        } else {
            let saturation_fraction = hourly_lateral_saturation_fraction(layer)?;
            metrics.legacy_saturation_fraction = saturation_fraction;
            metrics.conductivity_depth_sum +=
                layer.lateral_conductivity_m_s * saturation_fraction * layer.depth_m;
        }
    }
    if legacy_daily_lateral && daily_average_upper_limit > 0.001 {
        let saturation_fraction = daily_average_storage / daily_average_upper_limit;
        metrics.legacy_saturation_fraction = if saturation_fraction < 0.95 {
            saturation_fraction.powf(daily_average_hk).max(0.002)
        } else {
            1.0
        };
        validate_nonnegative_direct_m(
            "subsurface.legacy_saturation_fraction",
            metrics.legacy_saturation_fraction,
        )?;
    }
    validate_finite("subsurface.lane_substeps_f64", lane_substeps_f64)?;
    Ok(metrics)
}

fn add_daily_lateral_conductivity(
    layer: &DirectSubsurfaceLayerState,
    inputs: &DirectSubsurfaceComputeInputs,
    metrics: &mut LateralMetrics,
) -> Result<(), DirectRuntimeError> {
    if inputs.solwpv_mode < 2006 {
        let layer_hk = lateral_layer_hk(layer)?;
        let layer_weight = layer.depth_m / metrics.saturated_depth_m;
        let effective_upper_limit_m = (layer.upper_limit_m - layer.frozen_water_m).max(0.0);
        metrics.conductivity_depth_sum += layer.conductivity_m_s * layer.depth_m;
        let daily_average_storage = layer.theta_m * layer_weight;
        let daily_average_upper_limit = effective_upper_limit_m * layer_weight;
        let daily_average_hk = layer_hk * layer_weight;
        if daily_average_upper_limit > 0.001 {
            let saturation_fraction = daily_average_storage / daily_average_upper_limit;
            metrics.legacy_saturation_fraction = if saturation_fraction < 0.95 {
                saturation_fraction.powf(daily_average_hk).max(0.002)
            } else {
                1.0
            };
            validate_nonnegative_direct_m(
                "subsurface.legacy_saturation_fraction",
                metrics.legacy_saturation_fraction,
            )?;
        }
    } else {
        let layer_hk = lateral_layer_hk(layer)?;
        let effective_upper_limit_m = layer.upper_limit_m - layer.frozen_water_m;
        let saturation_fraction = if effective_upper_limit_m > 0.0 {
            layer.theta_m / effective_upper_limit_m
        } else {
            1.0
        };
        validate_nonnegative_direct_m("subsurface.daily_saturation_fraction", saturation_fraction)?;
        let conductivity_fraction = if saturation_fraction < 0.95 {
            saturation_fraction.powf(layer_hk).max(0.002)
        } else {
            1.0
        };
        validate_nonnegative_direct_m("subsurface.conductivity_fraction", conductivity_fraction)?;
        metrics.conductivity_depth_sum +=
            layer.conductivity_m_s * conductivity_fraction * layer.depth_m;
    }
    Ok(())
}

fn lateral_layer_hk(layer: &DirectSubsurfaceLayerState) -> Result<f64, DirectRuntimeError> {
    let fc_upper_ratio = layer.field_capacity_m / layer.upper_limit_m;
    if fc_upper_ratio <= 0.0 {
        return Ok(0.0);
    }
    let computed_hk = -2.655 / fc_upper_ratio.log10();
    validate_nonnegative_direct_m("subsurface.lateral_hk", computed_hk)?;
    Ok(computed_hk)
}

fn hourly_lateral_saturation_fraction(
    layer: &DirectSubsurfaceLayerState,
) -> Result<f64, DirectRuntimeError> {
    let drain_threshold_m = layer.drain_threshold_m();
    let storage_excess_m = (layer.theta_m - drain_threshold_m).max(0.0);
    let saturation_denominator_m = layer.upper_limit_m - drain_threshold_m;
    validate_positive(
        "subsurface.hourly_saturation_denominator_m",
        saturation_denominator_m,
    )?;
    let saturation_fraction = (storage_excess_m / saturation_denominator_m).clamp(0.0, 1.0);
    validate_nonnegative_direct_m("subsurface.hourly_saturation_fraction", saturation_fraction)?;
    Ok(saturation_fraction)
}

fn lateral_potential(
    inputs: &DirectSubsurfaceComputeInputs,
    metrics: &LateralMetrics,
    lane_substeps_f64: f64,
) -> Result<f64, DirectRuntimeError> {
    if metrics.saturated_depth_m <= WB11_ZERO_THRESHOLD
        || metrics.conductivity_active_depth_sum <= WB11_ZERO_THRESHOLD
    {
        return Ok(0.0);
    }
    let mut ke = (86_400.0 / lane_substeps_f64)
        * (metrics.conductivity_depth_sum / metrics.conductivity_active_depth_sum);
    if inputs.solwpv_mode < 2006 {
        ke *= metrics.legacy_saturation_fraction;
    }
    validate_nonnegative_direct_m("subsurface.ke", ke)?;
    let slope_factor = inputs.avg_slope.atan().sin();
    validate_nonnegative_direct_m("subsurface.slope_factor", slope_factor)?;
    let potential_m =
        (metrics.saturated_depth_m * inputs.lateral_anisotropy_ratio * ke * slope_factor)
            / inputs.slope_length_m;
    validate_nonnegative_direct_m("subsurface.lateral_potential_m", potential_m)?;
    Ok(potential_m)
}

fn lateral_depths(
    inputs: &DirectSubsurfaceComputeInputs,
    metrics: &LateralMetrics,
    lateral_substep_m: f64,
) -> Result<(f64, f64, f64), DirectRuntimeError> {
    if metrics.saturated_depth_m <= WB11_ZERO_THRESHOLD {
        return Ok((0.0, 0.0, inputs.soil_depth_m));
    }
    let water_yield_m = metrics.avpora - (metrics.avfca + (1.0 - metrics.avcoca));
    validate_finite("subsurface.water_yield_m", water_yield_m)?;
    let mut saturated_depth_after_m = metrics.saturated_depth_m;
    if inputs.solwpv_mode < 2006 {
        if lateral_substep_m > WB11_ZERO_THRESHOLD && water_yield_m <= WB11_ZERO_THRESHOLD {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "subsurface.water_yield_m",
            });
        }
        saturated_depth_after_m =
            (metrics.saturated_depth_m - (lateral_substep_m / water_yield_m)).max(0.0);
    }
    let unsaturated_depth_after_m = (inputs.soil_depth_m - saturated_depth_after_m).max(0.0);
    Ok((
        water_yield_m,
        saturated_depth_after_m,
        unsaturated_depth_after_m,
    ))
}

fn record_surface_saturation_carry(
    layers: &mut [DirectSubsurfaceLayerState],
    inputs: &DirectSubsurfaceComputeInputs,
    substep_index: usize,
    run: &mut LateralRun,
    day_index: usize,
    lane_index: usize,
) -> Result<(), DirectRuntimeError> {
    let theta_before_m = layers[0].theta_m;
    let top_effective_upper_limit_m = (layers[0].upper_limit_m - layers[0].frozen_water_m).max(0.0);
    let saturation_excess_m = theta_before_m - top_effective_upper_limit_m;
    let current_saturation_runoff_m = if saturation_excess_m > WB11_ZERO_THRESHOLD {
        layers[0].theta_m = top_effective_upper_limit_m;
        saturation_excess_m
    } else {
        0.0
    };
    validate_nonnegative_direct_m(
        "subsurface.hourly_saturation_carry_m",
        current_saturation_runoff_m,
    )?;
    run.hourly_saturation_carry[substep_index] = current_saturation_runoff_m;
    maybe_write_r7h_subsurface_saturation_trace(
        &DirectSubsurfaceSaturationTraceEvent::from_substep(
            day_index,
            lane_index,
            substep_index,
            inputs,
            theta_before_m,
            layers[0].upper_limit_m,
            layers[0].frozen_water_m,
            top_effective_upper_limit_m,
            saturation_excess_m,
            current_saturation_runoff_m,
            layers[0].theta_m,
        ),
    );
    Ok(())
}

fn drain_thresholds(layers: &[DirectSubsurfaceLayerState]) -> Result<Vec<f64>, DirectRuntimeError> {
    layers
        .iter()
        .map(|layer| {
            let threshold = layer.drain_threshold_m();
            validate_nonnegative_direct_m("subsurface.drain_threshold_m", threshold)?;
            Ok(threshold)
        })
        .collect()
}

fn lateral_withdrawal_thresholds(
    layers: &[DirectSubsurfaceLayerState],
) -> Result<Vec<f64>, DirectRuntimeError> {
    layers
        .iter()
        .map(|layer| {
            let threshold = layer.lateral_withdrawal_threshold_m();
            validate_nonnegative_direct_m("subsurface.lateral_withdrawal_threshold_m", threshold)?;
            Ok(threshold)
        })
        .collect()
}

fn drainable_storage(layers: &[DirectSubsurfaceLayerState], thresholds: &[f64]) -> f64 {
    layers
        .iter()
        .zip(thresholds.iter())
        .map(|(layer, threshold)| (layer.theta_m - *threshold).max(0.0))
        .sum()
}

fn withdraw_tile_to_surface(
    layers: &mut [DirectSubsurfaceLayerState],
    thresholds: &[f64],
    tile_layer_index: usize,
    amount_m: f64,
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
    sink: DirectNativeHydraulicExternalSink,
) -> f64 {
    let mut remaining_m = amount_m.max(0.0);
    if layers.is_empty() {
        return 0.0;
    }
    let upper_layer = tile_layer_index.min(layers.len() - 1);
    for layer_index in (0..=upper_layer).rev() {
        if remaining_m <= WB11_ZERO_THRESHOLD {
            break;
        }
        let available_m = (layers[layer_index].theta_m - thresholds[layer_index]).max(0.0);
        if available_m > WB11_ZERO_THRESHOLD {
            let withdrawn_m = available_m.min(remaining_m);
            layers[layer_index].theta_m -= withdrawn_m;
            if let Some(recorder) = recorder.as_deref_mut() {
                recorder
                    .edges
                    .push(DirectNativeHydraulicGrossEdge::ExternalEgress {
                        donor_layer: layer_index,
                        amount_m: withdrawn_m,
                        sink,
                    });
            }
            remaining_m -= withdrawn_m;
        }
    }
    amount_m.max(0.0) - remaining_m.max(0.0)
}

fn withdraw_top_down(
    layers: &mut [DirectSubsurfaceLayerState],
    thresholds: &[f64],
    amount_m: f64,
    layer_withdrawal_m: &mut [f64],
    mut recorder: Option<&mut DirectNativeHydraulicEdgeRecorder>,
    sink: DirectNativeHydraulicExternalSink,
) -> f64 {
    let mut remaining_m = amount_m.max(0.0);
    for (index, layer) in layers.iter_mut().enumerate() {
        if remaining_m <= WB11_ZERO_THRESHOLD {
            break;
        }
        let available_m = (layer.theta_m - thresholds[index]).max(0.0);
        if available_m <= WB11_ZERO_THRESHOLD {
            continue;
        }
        let withdrawn_m = available_m.min(remaining_m);
        layer.theta_m -= withdrawn_m;
        if let Some(recorder) = recorder.as_deref_mut() {
            recorder
                .edges
                .push(DirectNativeHydraulicGrossEdge::ExternalEgress {
                    donor_layer: index,
                    amount_m: withdrawn_m,
                    sink,
                });
        }
        layer_withdrawal_m[index] += withdrawn_m;
        remaining_m -= withdrawn_m;
    }
    amount_m.max(0.0) - remaining_m.max(0.0)
}

fn apply_soil_water_withdrawal(
    soil_water_before_m: f64,
    withdrawal_m: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_nonnegative_direct_m("subsurface.withdrawal_m", withdrawal_m)?;
    if withdrawal_m > soil_water_before_m + WB11_ZERO_THRESHOLD {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "subsurface.withdrawal_m",
        });
    }
    let soil_water_after_m = (soil_water_before_m - withdrawal_m).max(0.0);
    validate_nonnegative_direct_m("subsurface.soil_water_after_m", soil_water_after_m)?;
    Ok(soil_water_after_m)
}

#[cfg(test)]
mod native_gross_edge_tests {
    use super::*;

    fn layers() -> Vec<DirectSubsurfaceLayerState> {
        vec![
            DirectSubsurfaceLayerState {
                theta_m: 0.08,
                field_capacity_m: 0.02,
                upper_limit_m: 0.10,
                conductivity_m_s: 1.0e-5,
                depth_m: 0.10,
                residual_theta: 0.0,
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: 0.45,
                field_capacity_theta: 0.2,
                coca: 1.0,
                lateral_conductivity_m_s: 1.0e-5,
            },
            DirectSubsurfaceLayerState {
                theta_m: 0.08,
                field_capacity_m: 0.02,
                upper_limit_m: 0.10,
                conductivity_m_s: 1.0e-5,
                depth_m: 0.10,
                residual_theta: 0.0,
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: 0.45,
                field_capacity_theta: 0.2,
                coca: 1.0,
                lateral_conductivity_m_s: 1.0e-5,
            },
        ]
    }

    fn native_root() -> crate::direct_runtime::DirectNativeGroundRootDemandWitness {
        crate::direct_runtime::DirectNativeGroundRootDemandWitness {
            identity: crate::direct_runtime::DirectNativeGroundDayIdentity {
                source_id: "source".to_string(),
                provider_id: "provider".to_string(),
                tile_id: "tile".to_string(),
                area_id: "area".to_string(),
                calendar_date: "2026-01-01".to_string(),
                day_index: 0,
                start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).expect("start"),
                end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0).expect("end"),
            },
            source_lineage: "test".to_string(),
            root_depth_m: openwepp_unit_boundary::WaterDepthMeters::try_new(0.1).expect("root"),
            lai: openwepp_unit_boundary::FiniteDimensionless::try_new(1.0).expect("lai"),
            management_pltol: None,
            demand: crate::direct_runtime::DirectNativeGroundDemandWitness::Pt {
                eu_m: openwepp_unit_boundary::WaterDepthMeters::try_new(0.005).expect("eu"),
            },
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Gross-edge parity covers each source movement."
    )]
    #[allow(
        clippy::similar_names,
        reason = "Legacy and recorder paths are deliberately paired."
    )]
    fn native_recorder_keeps_gross_ingress_internal_and_external_edges_without_changing_legacy_state()
     {
        let inputs = DirectPercolationInputs::neutral();
        let mut legacy = layers();
        let mut recorded = layers();
        let mut legacy_flux = vec![0.0; 2];
        let mut recorded_flux = vec![0.0; 2];
        let mut recorder = DirectNativeHydraulicEdgeRecorder::default();

        apply_same_pass_infiltration(&mut legacy, 0.01, 0.10, None).expect("legacy ingress");
        apply_same_pass_infiltration(&mut recorded, 0.01, 0.10, Some(&mut recorder))
            .expect("recorded ingress");
        route_percolation_layer(&mut legacy, &inputs, &mut legacy_flux, 1.0, None, 0, None)
            .expect("legacy internal");
        route_percolation_layer(
            &mut recorded,
            &inputs,
            &mut recorded_flux,
            1.0,
            None,
            0,
            Some(&mut recorder),
        )
        .expect("recorded internal");
        route_percolation_layer(&mut legacy, &inputs, &mut legacy_flux, 1.0, None, 1, None)
            .expect("legacy egress");
        route_percolation_layer(
            &mut recorded,
            &inputs,
            &mut recorded_flux,
            1.0,
            None,
            1,
            Some(&mut recorder),
        )
        .expect("recorded egress");
        let thresholds = [0.02, 0.02];
        withdraw_tile_to_surface(
            &mut legacy,
            &thresholds,
            1,
            0.01,
            None,
            DirectNativeHydraulicExternalSink::TileDrain,
        );
        withdraw_tile_to_surface(
            &mut recorded,
            &thresholds,
            1,
            0.01,
            Some(&mut recorder),
            DirectNativeHydraulicExternalSink::TileDrain,
        );
        let mut legacy_lateral = [0.0; 2];
        let mut recorded_lateral = [0.0; 2];
        withdraw_top_down(
            &mut legacy,
            &thresholds,
            0.01,
            &mut legacy_lateral,
            None,
            DirectNativeHydraulicExternalSink::Lateral,
        );
        withdraw_top_down(
            &mut recorded,
            &thresholds,
            0.01,
            &mut recorded_lateral,
            Some(&mut recorder),
            DirectNativeHydraulicExternalSink::Lateral,
        );

        assert_eq!(recorded, legacy);
        assert_eq!(recorded_flux, legacy_flux);
        assert!(
            recorder
                .edges
                .iter()
                .any(|edge| matches!(edge, DirectNativeHydraulicGrossEdge::ExternalIngress { .. }))
        );
        assert!(recorder.edges.iter().any(|edge| matches!(
            edge,
            DirectNativeHydraulicGrossEdge::Internal {
                donor_layer: 0,
                receiver_layer: 1,
                ..
            }
        )));
        assert!(
            recorder
                .edges
                .iter()
                .filter(|edge| matches!(
                    edge,
                    DirectNativeHydraulicGrossEdge::ExternalEgress { .. }
                ))
                .count()
                >= 3
        );
        for sink in [
            DirectNativeHydraulicExternalSink::BottomPercolation,
            DirectNativeHydraulicExternalSink::TileDrain,
            DirectNativeHydraulicExternalSink::Lateral,
        ] {
            assert!(recorder.edges.iter().any(|edge| {
                matches!(edge, DirectNativeHydraulicGrossEdge::ExternalEgress { sink: actual, .. } if *actual == sink)
            }));
        }
    }

    #[test]
    fn native_ingress_helper_replays_frozen_anchor_and_restrictive_bottom_once() {
        let identity = NativePmetPlanId(91);
        let projection = super::super::native_pmet::anchor_native_pmet(
            identity,
            1,
            &[crate::NativeGroundSoilPhase {
                liquid: openwepp_unit_boundary::AreaMass::try_new(30.0).expect("liquid"),
                ice: openwepp_unit_boundary::AreaMass::try_new(10.0).expect("ice"),
            }],
            &[0.1],
            &[0.45],
            &[0.0],
            &[0.02],
        )
        .expect("anchor");
        let mut inputs = DirectPercolationInputs::neutral();
        inputs.lane_substeps = 24;
        inputs.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        inputs.layers[0].depth_m = 0.1;
        inputs.layers[0].porosity = 0.45;
        inputs.layers[0].conductivity_m_s = 1.0e-5;
        inputs.layers[0].field_capacity_m = 0.02;
        inputs.layers[0].upper_limit_m = 0.045;
        inputs.layers[0].theta_m = 0.0;
        inputs.restrictive_layer_enabled = true;
        inputs.restrictive_layer_conductivity_m_s = 5.0e-6;
        inputs.restrictive_layer_thickness_m = 0.1;
        let result = run_native_ingress_percolation(projection, identity, &inputs, 0.01)
            .expect("native percolation");
        assert!(!result.recorder.edges.is_empty());
        assert!(result.recorder.edges.iter().any(|edge| matches!(
            edge,
            DirectNativeHydraulicGrossEdge::ExternalEgress {
                sink: DirectNativeHydraulicExternalSink::BottomPercolation,
                ..
            }
        )));
        assert!(result.layers[0].frozen_depth_m.abs() < f64::EPSILON);
        assert!((result.layers[0].frozen_water_m - 0.01).abs() < 1e-12);
        assert!(result.deep_seepage_m >= 0.0);
    }

    #[test]
    fn native_ingress_applies_ice_once_after_restrictive_vertical_selection() {
        fn close(actual: f64, expected: f64) {
            assert!(
                (actual - expected).abs() < 1.0e-12,
                "actual={actual:.17}, expected={expected:.17}"
            );
        }

        let selected_k_m_s = 6.666_666_666_666_667e-6;
        for (identity, ice_kg_m2, factor) in [
            (NativePmetPlanId(191), 0.0, 1.0),
            (NativePmetPlanId(192), 9.17, 0.046_415_888_336_127_795),
        ] {
            let projection = super::super::native_pmet::anchor_native_pmet(
                identity,
                1,
                &[crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(30.0).expect("liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(ice_kg_m2).expect("ice"),
                }],
                &[0.1],
                &[0.45],
                &[0.0],
                &[0.02],
            )
            .expect("anchor");
            let mut native_inputs = DirectPercolationInputs::neutral();
            native_inputs.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
            native_inputs.lane_substeps = 24;
            native_inputs.layers[0].depth_m = 0.1;
            native_inputs.layers[0].porosity = 0.45;
            native_inputs.layers[0].conductivity_m_s = 1.0e-5;
            native_inputs.layers[0].field_capacity_m = 0.02;
            native_inputs.layers[0].upper_limit_m = 0.045;
            native_inputs.layers[0].theta_m = 0.0;
            native_inputs.restrictive_layer_enabled = true;
            native_inputs.restrictive_layer_conductivity_m_s = 5.0e-6;
            native_inputs.restrictive_layer_thickness_m = 0.1;
            let actual =
                run_native_ingress_percolation(projection.clone(), identity, &native_inputs, 0.01)
                    .expect("native ingress");

            let mut reference_inputs = native_inputs.clone();
            reference_inputs.restrictive_layer_enabled = false;
            reference_inputs.layers[0].conductivity_m_s = selected_k_m_s * factor;
            let mut reference_layers = reference_inputs.layers.clone();
            reference_layers[0].theta_m = projection.anchored_scratch_m[0];
            reference_layers[0].field_capacity_m = projection.anchored_field_capacity_m[0];
            reference_layers[0].upper_limit_m = projection.anchored_upper_limit_m[0];
            reference_layers[0].residual_theta = projection.anchored_residual_m[0] / 0.1;
            reference_layers[0].frozen_depth_m = 0.0;
            reference_layers[0].frozen_water_m = projection.anchored_ice_mass_m[0];
            let mut reference_recorder = DirectNativeHydraulicEdgeRecorder::default();
            apply_same_pass_infiltration(
                &mut reference_layers,
                0.01,
                reference_inputs.tillage_depth_m,
                Some(&mut reference_recorder),
            )
            .expect("reference ingress");
            let mut reference_flux = vec![0.0];
            let reference_deep = run_percolation_substep(
                &mut reference_layers,
                &reference_inputs,
                &mut reference_flux,
                24.0,
                None,
                Some(&mut reference_recorder),
            )
            .expect("reference percolation");
            assert!(actual.deep_seepage_m > 0.0);
            close(actual.deep_seepage_m, reference_deep);
            assert_eq!(actual.per_layer_flux_m, reference_flux);
            for (actual_layer, reference_layer) in actual.layers.iter().zip(&reference_layers) {
                close(actual_layer.theta_m, reference_layer.theta_m);
                close(actual_layer.frozen_water_m, reference_layer.frozen_water_m);
            }
            assert_eq!(actual.recorder.edges, reference_recorder.edges);
        }
    }

    #[test]
    fn native_ingress_rejects_competing_legacy_ingress_and_nonhourly_cadence() {
        let projection = super::super::native_pmet::anchor_native_pmet(
            NativePmetPlanId(190),
            1,
            &[crate::NativeGroundSoilPhase {
                liquid: openwepp_unit_boundary::AreaMass::try_new(10.0).expect("liquid"),
                ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("ice"),
            }],
            &[0.1],
            &[0.45],
            &[0.0],
            &[0.02],
        )
        .expect("anchor");
        let mut inputs = DirectPercolationInputs::neutral();
        inputs.lane_substeps = 24;
        inputs.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        inputs.layers[0].depth_m = 0.1;
        inputs.layers[0].porosity = 0.45;
        inputs.same_pass_infiltration_lineage = true;
        assert!(matches!(
            run_native_ingress_percolation(projection, NativePmetPlanId(190), &inputs, 0.0),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_percolation.legacy_ingress"
            })
        ));

        let projection = super::super::native_pmet::anchor_native_pmet(
            NativePmetPlanId(191),
            1,
            &[crate::NativeGroundSoilPhase {
                liquid: openwepp_unit_boundary::AreaMass::try_new(10.0).expect("liquid"),
                ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("ice"),
            }],
            &[0.1],
            &[0.45],
            &[0.0],
            &[0.02],
        )
        .expect("anchor");
        inputs.same_pass_infiltration_lineage = false;
        inputs.water_balance_cadence = DirectWaterBalanceCadence::Daily;
        assert!(matches!(
            run_native_ingress_percolation(projection, NativePmetPlanId(191), &inputs, 0.0),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_percolation.cadence"
            })
        ));
    }

    #[test]
    fn native_pore_cap_records_every_positive_source_debit() {
        let identity = NativePmetPlanId(92);
        let excess_m = WB11_ZERO_THRESHOLD * 0.5;
        let projection = super::super::native_pmet::anchor_native_pmet(
            identity,
            1,
            &[
                crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(45.0).expect("top liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("top ice"),
                },
                crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(45.0).expect("bottom liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("bottom ice"),
                },
            ],
            &[0.1, 0.1],
            &[0.45, 0.45],
            &[0.0, 0.0],
            &[0.045, 0.045],
        )
        .expect("anchor");
        let mut inputs = DirectPercolationInputs::neutral();
        inputs.lane_substeps = 24;
        inputs.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        inputs.layers[0].depth_m = 0.1;
        inputs.layers[0].porosity = 0.45;
        inputs.layers[0].field_capacity_m = 0.045;
        inputs.layers[0].upper_limit_m = 0.045;
        inputs.layers.push(inputs.layers[0].clone());
        inputs.tillage_depth_m = 0.2;
        let ingress = run_native_ingress_percolation(projection, identity, &inputs, excess_m)
            .expect("native ingress");
        let root = native_root();
        let capped = bind_native_demand_and_pore_cap(ingress, identity, &root).expect("cap");
        assert!(capped.recorder.edges.iter().any(|edge| matches!(
            edge,
            DirectNativeHydraulicGrossEdge::Internal {
                source: DirectNativeHydraulicInternalSource::NativePoreCap,
                amount_m,
                ..
            } if *amount_m > 0.0 && *amount_m < WB11_ZERO_THRESHOLD
        )));
    }

    #[test]
    fn native_tail_rejects_hour_plan_mismatch_before_source_mutation() {
        let identity = NativePmetPlanId(93);
        let projection = super::super::native_pmet::anchor_native_pmet(
            identity,
            1,
            &[crate::NativeGroundSoilPhase {
                liquid: openwepp_unit_boundary::AreaMass::try_new(10.0).expect("liquid"),
                ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("ice"),
            }],
            &[0.1],
            &[0.45],
            &[0.0],
            &[0.02],
        )
        .expect("anchor");
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.lane_substeps = 24;
        percolation.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        percolation.layers[0].depth_m = 0.1;
        percolation.layers[0].porosity = 0.45;
        let ingress = run_native_ingress_percolation(projection, identity, &percolation, 0.0)
            .expect("ingress");
        let capped =
            bind_native_demand_and_pore_cap(ingress, identity, &native_root()).expect("cap");
        let mut tail = DirectSubsurfaceComputeInputs::neutral();
        tail.lane_substeps = 24;
        tail.layers[0].depth_m = 0.1;
        tail.layers[0].porosity = 0.45;
        let before = capped.clone();
        assert!(matches!(
            seal_native_drainage_lateral_and_swu(
                capped,
                identity,
                &tail,
                0,
                0,
                1,
                &mut NativeDrainageLateralRun::new(1).expect("native day run"),
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_subsurface.plan_hour"
            })
        ));
        assert_eq!(before.recorder.edges.len(), 0);
        assert!(matches!(
            seal_native_drainage_lateral_and_swu(
                before,
                identity,
                &tail,
                0,
                0,
                0,
                &mut NativeDrainageLateralRun::new(2).expect("wrong cardinality"),
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_subsurface.run_layer_count"
            })
        ));
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "One helper-chain chronology is the asserted subject."
    )]
    fn native_tail_seals_top_saturation_before_hour24_plant_and_reconstructs_each_layer() {
        fn close(actual: f64, expected: f64) {
            assert!(
                (actual - expected).abs() < 1.0e-12,
                "actual={actual:.17}, expected={expected:.17}"
            );
        }

        fn sealed_hour(hour: u8) -> NativeIngressPercolationResult {
            let identity = NativePmetPlanId(u64::from(hour) + 500);
            let projection = super::super::native_pmet::anchor_native_pmet(
                identity,
                hour,
                &[crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(40.0).expect("liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("ice"),
                }],
                &[0.1],
                &[0.5],
                &[0.01],
                &[0.02],
            )
            .expect("anchor");
            let mut percolation = DirectPercolationInputs::neutral();
            percolation.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
            percolation.lane_substeps = 24;
            percolation.layers[0] = DirectSubsurfaceLayerState {
                theta_m: 0.0,
                field_capacity_m: 0.02,
                upper_limit_m: 0.04,
                conductivity_m_s: 1.0e-6,
                depth_m: 0.1,
                residual_theta: 0.1,
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: 0.5,
                field_capacity_theta: 0.3,
                coca: 1.0,
                lateral_conductivity_m_s: 1.0e-6,
            };
            percolation.restrictive_layer_enabled = true;
            percolation.restrictive_layer_conductivity_m_s = 0.0;
            percolation.restrictive_layer_thickness_m = 0.1;
            let ingress = run_native_ingress_percolation(projection, identity, &percolation, 0.02)
                .expect("ingress");
            let mut root = native_root();
            root.lai = openwepp_unit_boundary::FiniteDimensionless::try_new(3.0).expect("lai");
            root.demand = crate::direct_runtime::DirectNativeGroundDemandWitness::Pt {
                eu_m: openwepp_unit_boundary::WaterDepthMeters::try_new(0.003).expect("eu"),
            };
            let capped = bind_native_demand_and_pore_cap(ingress, identity, &root).expect("cap");
            let mut tail = DirectSubsurfaceComputeInputs::neutral();
            tail.lane_substeps = 24;
            tail.avg_slope = 0.0;
            tail.soil_depth_m = 0.1;
            tail.drain_enabled = false;
            tail.layers = percolation.layers.iter().cloned().map(Into::into).collect();
            seal_native_drainage_lateral_and_swu(
                capped,
                identity,
                &tail,
                0,
                0,
                usize::from(hour - 1),
                &mut NativeDrainageLateralRun::new(1).expect("run"),
            )
            .expect("seal")
        }

        let hour24 = sealed_hour(24);
        let sinks: Vec<_> = hour24
            .recorder
            .edges
            .iter()
            .filter_map(|edge| match edge {
                DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, sink, .. } => {
                    Some((*sink, *amount_m))
                }
                _ => None,
            })
            .collect();
        let named_sinks: Vec<_> = sinks
            .iter()
            .filter(|(sink, _)| {
                matches!(
                    sink,
                    DirectNativeHydraulicExternalSink::TopSaturation
                        | DirectNativeHydraulicExternalSink::Plant
                )
            })
            .collect();
        assert_eq!(sinks.len(), 2);
        assert_eq!(
            named_sinks
                .iter()
                .map(|(sink, _)| *sink)
                .collect::<Vec<_>>(),
            vec![
                DirectNativeHydraulicExternalSink::TopSaturation,
                DirectNativeHydraulicExternalSink::Plant,
            ]
        );
        close(named_sinks[0].1, 0.01);
        close(named_sinks[1].1, 0.003);
        close(hour24.layers[0].theta_m, 0.037);
        let mut reconstructed = [0.03];
        for edge in &hour24.recorder.edges {
            match *edge {
                DirectNativeHydraulicGrossEdge::ExternalIngress {
                    receiver_layer,
                    amount_m,
                } => reconstructed[receiver_layer] += amount_m,
                DirectNativeHydraulicGrossEdge::Internal {
                    donor_layer,
                    receiver_layer,
                    amount_m,
                    ..
                } => {
                    reconstructed[donor_layer] -= amount_m;
                    reconstructed[receiver_layer] += amount_m;
                }
                DirectNativeHydraulicGrossEdge::ExternalEgress {
                    donor_layer,
                    amount_m,
                    ..
                } => reconstructed[donor_layer] -= amount_m,
            }
        }
        for (reconstructed_m, layer) in reconstructed.iter().zip(&hour24.layers) {
            close(*reconstructed_m, layer.theta_m);
        }

        let hour1 = sealed_hour(1);
        assert!(hour1.recorder.edges.iter().all(|edge| !matches!(
            edge,
            DirectNativeHydraulicGrossEdge::ExternalEgress {
                sink: DirectNativeHydraulicExternalSink::Plant,
                ..
            }
        )));
        close(hour1.layers[0].theta_m, 0.04);
    }

    #[test]
    fn native_day_persistent_drainage_run_consumes_daily_capacity_over_24_hourly_steps() {
        let mut source_layers = layers();
        for layer in &mut source_layers {
            layer.theta_m = 0.09;
            layer.field_capacity_m = 0.02;
            layer.upper_limit_m = 0.10;
            layer.residual_theta = 0.0;
        }
        let mut inputs = DirectSubsurfaceComputeInputs::neutral();
        inputs.lane_substeps = 24;
        inputs.soil_depth_m = 0.2;
        inputs.drain_enabled = true;
        inputs.drain_depth_m = 0.1;
        inputs.drainage_capacity_m = 0.001;
        let mut run = DrainageRun::default();
        let mut recorder = DirectNativeHydraulicEdgeRecorder::default();
        for _ in 0..24 {
            run_drainage_substep(
                &mut source_layers,
                &inputs,
                24.0,
                &mut run,
                Some(&mut recorder),
            )
            .expect("hourly drainage");
        }
        assert!(run.tile_drainage_m > 0.0);
        assert!(run.tile_drainage_m <= inputs.drainage_capacity_m);
        assert!((run.tile_drainage_m - inputs.drainage_capacity_m).abs() < 1e-12);
        assert!(recorder.edges.iter().all(|edge| matches!(
            edge,
            DirectNativeHydraulicGrossEdge::ExternalEgress {
                sink: DirectNativeHydraulicExternalSink::TileDrain,
                ..
            }
        )));
    }

    #[test]
    fn native_tail_persists_one_drainage_capacity_run_across_all_24_actual_hours() {
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        percolation.lane_substeps = 24;
        percolation.layers[0] = DirectSubsurfaceLayerState {
            theta_m: 0.0,
            field_capacity_m: 0.02,
            upper_limit_m: 0.08,
            conductivity_m_s: 1.0e-5,
            depth_m: 0.2,
            residual_theta: 0.05,
            frozen_depth_m: 0.0,
            frozen_water_m: 0.0,
            porosity: 0.45,
            field_capacity_theta: 0.15,
            coca: 1.0,
            lateral_conductivity_m_s: 1.0e-5,
        };
        percolation.restrictive_layer_enabled = true;
        percolation.restrictive_layer_conductivity_m_s = 0.0;
        percolation.restrictive_layer_thickness_m = 0.1;
        let mut tail = DirectSubsurfaceComputeInputs::neutral();
        tail.lane_substeps = 24;
        tail.soil_depth_m = 0.2;
        tail.avg_slope = 0.0;
        tail.drain_enabled = true;
        tail.drain_depth_m = 0.1;
        tail.drainage_capacity_m = 0.001;
        tail.layers = percolation.layers.iter().cloned().map(Into::into).collect();
        let mut total_liquid_m = 0.088;
        let mut run = NativeDrainageLateralRun::new(1).expect("day run");
        let mut recorded_drain_m = 0.0;
        for hour in 1_u8..=24 {
            let identity = NativePmetPlanId(800 + u64::from(hour));
            let projection = super::super::native_pmet::anchor_native_pmet(
                identity,
                hour,
                &[crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(total_liquid_m * 1000.0)
                        .expect("liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(0.0).expect("ice"),
                }],
                &[0.2],
                &[0.45],
                &[0.01],
                &[0.02],
            )
            .expect("anchor");
            let ingress = run_native_ingress_percolation(projection, identity, &percolation, 0.0)
                .expect("ingress");
            let mut root = native_root();
            root.demand = crate::direct_runtime::DirectNativeGroundDemandWitness::Pt {
                eu_m: openwepp_unit_boundary::WaterDepthMeters::try_new(0.0).expect("zero demand"),
            };
            let capped = bind_native_demand_and_pore_cap(ingress, identity, &root).expect("cap");
            let sealed = seal_native_drainage_lateral_and_swu(
                capped,
                identity,
                &tail,
                0,
                0,
                usize::from(hour - 1),
                &mut run,
            )
            .expect("tail");
            recorded_drain_m += sealed
                .recorder
                .edges
                .iter()
                .fold(0.0, |sum, edge| match edge {
                    DirectNativeHydraulicGrossEdge::ExternalEgress {
                        amount_m,
                        sink: DirectNativeHydraulicExternalSink::TileDrain,
                        ..
                    } => sum + amount_m,
                    _ => sum,
                });
            total_liquid_m = sealed.layers[0].theta_m + 0.01;
        }
        assert!(recorded_drain_m > 0.0);
        assert!((recorded_drain_m - run.drainage.tile_drainage_m).abs() < 1.0e-12);
        assert!(recorded_drain_m <= tail.drainage_capacity_m);
    }

    #[test]
    fn native_lateral_run_has_day_sized_counters_and_records_positive_directed_egress() {
        let mut source_layers = layers();
        let mut inputs = DirectSubsurfaceComputeInputs::neutral();
        inputs.lane_substeps = 24;
        inputs.avg_slope = 0.1;
        inputs.slope_length_m = 10.0;
        inputs.soil_depth_m = 0.2;
        let mut native_run = NativeDrainageLateralRun::new(source_layers.len()).expect("run");
        let mut recorder = DirectNativeHydraulicEdgeRecorder::default();
        for hour in 0..2 {
            run_lateral_substep(
                &mut source_layers,
                &inputs,
                24.0,
                0,
                0,
                hour,
                &mut native_run.lateral,
                Some(&mut recorder),
                true,
            )
            .expect("native lateral");
        }
        assert_eq!(
            native_run.lateral.layer_withdrawal_m.len(),
            source_layers.len()
        );
        assert!(native_run.lateral.flow_m > 0.0);
        assert!(recorder.edges.iter().any(|edge| matches!(
            edge,
            DirectNativeHydraulicGrossEdge::ExternalEgress {
                sink: DirectNativeHydraulicExternalSink::Lateral,
                amount_m,
                ..
            } if *amount_m > 0.0
        )));
        let mut recorded_by_layer = vec![0.0; source_layers.len()];
        for edge in &recorder.edges {
            if let DirectNativeHydraulicGrossEdge::ExternalEgress {
                donor_layer,
                amount_m,
                sink: DirectNativeHydraulicExternalSink::Lateral,
            } = edge
            {
                recorded_by_layer[*donor_layer] += amount_m;
            }
        }
        assert_eq!(recorded_by_layer, native_run.lateral.layer_withdrawal_m);
        assert!(
            (recorded_by_layer.iter().sum::<f64>() - native_run.lateral.flow_m).abs()
                < f64::EPSILON
        );
        assert!(
            native_run
                .lateral
                .hourly_saturation_carry
                .iter()
                .all(|value| value.abs() < f64::EPSILON)
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The actual and independent reference chains stay adjacent."
    )]
    fn native_ice_factor_is_applied_once_to_actual_tail_conductivities() {
        fn close(actual: f64, expected: f64) {
            assert!((actual - expected).abs() < 1.0e-12);
        }
        fn capped(
            ice_kg_m2: f64,
        ) -> (
            NativeIngressPercolationResult,
            DirectSubsurfaceComputeInputs,
        ) {
            let identity = NativePmetPlanId(if ice_kg_m2 == 0.0 { 701 } else { 702 });
            let projection = super::super::native_pmet::anchor_native_pmet(
                identity,
                1,
                &[crate::NativeGroundSoilPhase {
                    liquid: openwepp_unit_boundary::AreaMass::try_new(35.0).expect("liquid"),
                    ice: openwepp_unit_boundary::AreaMass::try_new(ice_kg_m2).expect("ice"),
                }],
                &[0.1],
                &[0.45],
                &[0.01],
                &[0.02],
            )
            .expect("anchor");
            let mut percolation = DirectPercolationInputs::neutral();
            percolation.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
            percolation.lane_substeps = 24;
            percolation.layers[0] = DirectSubsurfaceLayerState {
                theta_m: 0.0,
                field_capacity_m: 0.02,
                upper_limit_m: 0.035,
                conductivity_m_s: 1.0e-5,
                depth_m: 0.1,
                residual_theta: 0.1,
                frozen_depth_m: 0.0,
                frozen_water_m: 0.0,
                porosity: 0.45,
                field_capacity_theta: 0.3,
                coca: 1.0,
                lateral_conductivity_m_s: 1.0e-5,
            };
            let ingress = run_native_ingress_percolation(projection, identity, &percolation, 0.0)
                .expect("ingress");
            let capped =
                bind_native_demand_and_pore_cap(ingress, identity, &native_root()).expect("cap");
            let mut tail = DirectSubsurfaceComputeInputs::neutral();
            tail.lane_substeps = 24;
            tail.avg_slope = 0.1;
            tail.slope_length_m = 10.0;
            tail.soil_depth_m = 0.1;
            tail.drain_enabled = false;
            tail.layers = percolation.layers.iter().cloned().map(Into::into).collect();
            (capped, tail)
        }
        fn lateral_sum(recorder: &DirectNativeHydraulicEdgeRecorder) -> f64 {
            recorder.edges.iter().fold(0.0, |sum, edge| match edge {
                DirectNativeHydraulicGrossEdge::ExternalEgress {
                    amount_m,
                    sink: DirectNativeHydraulicExternalSink::Lateral,
                    ..
                } => sum + amount_m,
                _ => sum,
            })
        }

        let direct_ice_pore_m: f64 = 9.17 / 917.0;
        let reconstructed_ice_pore_m: f64 = (9.17 / 1000.0) * (1000.0 / 917.0);
        assert_ne!(
            direct_ice_pore_m.to_bits(),
            reconstructed_ice_pore_m.to_bits()
        );
        let expected_factor = 0.046_415_888_336_127_795_f64;
        close(
            10.0_f64.powf(-6.0 * (direct_ice_pore_m / 0.1) / 0.45),
            expected_factor,
        );

        for (ice_kg_m2, factor) in [(0.0, 1.0), (9.17, expected_factor)] {
            let identity = NativePmetPlanId(if ice_kg_m2 == 0.0 { 701 } else { 702 });
            let (capped, tail) = capped(ice_kg_m2);
            if ice_kg_m2 > 0.0 {
                assert_eq!(
                    capped
                        .plan
                        .capped_ice_pore_depth_m(identity)
                        .expect("capped pore depth")[0]
                        .to_bits(),
                    direct_ice_pore_m.to_bits()
                );
                assert_ne!(
                    capped
                        .plan
                        .capped_ice_pore_depth_m(identity)
                        .expect("capped pore depth")[0]
                        .to_bits(),
                    reconstructed_ice_pore_m.to_bits()
                );
            }
            let mut source_layers = capped.layers.clone();
            for layer in &mut source_layers {
                layer.conductivity_m_s *= factor;
                layer.lateral_conductivity_m_s *= factor;
            }
            let mut reference_run = NativeDrainageLateralRun::new(1).expect("reference run");
            let mut reference_recorder = DirectNativeHydraulicEdgeRecorder::default();
            run_drainage_substep(
                &mut source_layers,
                &tail,
                24.0,
                &mut reference_run.drainage,
                Some(&mut reference_recorder),
            )
            .expect("reference drainage");
            run_lateral_substep(
                &mut source_layers,
                &tail,
                24.0,
                0,
                0,
                0,
                &mut reference_run.lateral,
                Some(&mut reference_recorder),
                true,
            )
            .expect("reference lateral");
            let actual = seal_native_drainage_lateral_and_swu(
                capped,
                identity,
                &tail,
                0,
                0,
                0,
                &mut NativeDrainageLateralRun::new(1).expect("actual run"),
            )
            .expect("actual tail");
            assert!(lateral_sum(&actual.recorder) > 0.0);
            close(
                lateral_sum(&actual.recorder),
                lateral_sum(&reference_recorder),
            );
        }
    }
}
