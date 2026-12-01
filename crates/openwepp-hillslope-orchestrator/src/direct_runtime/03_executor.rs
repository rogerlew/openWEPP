#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct DirectExecutionCounters {
    spans: u64,
    entries: u64,
    computes: u64,
    mutations: u64,
    downstream_operands: u64,
    shadows: u64,
    compatibility_edges: u64,
    day_frame_commits: u64,
    phase_executed_counts: [u64; DIRECT_PHASE_COUNT],
    phase_hold_counts: [u64; DIRECT_PHASE_COUNT],
}

impl DirectExecutionCounters {
    fn record_span(
        &mut self,
        phase_entry_count: u64,
        direct_compute_count: u64,
        state_mutation_count: u64,
        downstream_operand_count: u64,
        shadow_projection_count: u64,
        compatibility_edge_invocation_count: u64,
    ) {
        self.spans += 1;
        self.entries += phase_entry_count;
        self.computes += direct_compute_count;
        self.mutations += state_mutation_count;
        self.downstream_operands += downstream_operand_count;
        self.shadows += shadow_projection_count;
        self.compatibility_edges += compatibility_edge_invocation_count;
    }

    fn record_phase_status(&mut self, phase: DirectPhaseKind, status: DirectPhaseLifecycleStatus) {
        match status {
            DirectPhaseLifecycleStatus::Executed => {
                self.phase_executed_counts[phase.rank()] += 1;
            }
            DirectPhaseLifecycleStatus::Hold => {
                self.phase_hold_counts[phase.rank()] += 1;
            }
        }
    }

    fn record_day_frame_commit(&mut self) {
        self.day_frame_commits += 1;
    }

    fn record_dynamic_transfer_publication(&mut self) {
        self.mutations += 1;
        self.downstream_operands += 1;
    }

    fn phase_status_counts(&self) -> Vec<DirectPhaseStatusCount> {
        let mut counts = Vec::with_capacity(DIRECT_PHASE_COUNT);
        for phase in DirectPhaseKind::ORDERED {
            let executed_count = self.phase_executed_counts[phase.rank()];
            let hold_count = self.phase_hold_counts[phase.rank()];
            if executed_count > 0 {
                counts.push(DirectPhaseStatusCount {
                    phase,
                    status: DirectPhaseLifecycleStatus::Executed,
                    count: executed_count,
                });
            }
            if hold_count > 0 {
                counts.push(DirectPhaseStatusCount {
                    phase,
                    status: DirectPhaseLifecycleStatus::Hold,
                    count: hold_count,
                });
            }
        }
        counts
    }
}

macro_rules! record_direct_span_report {
    ($counters:expr, $span:expr) => {{
        let report = $span?;
        $counters.record_span(
            report.phase_entry_count,
            report.direct_compute_count,
            report.state_mutation_count,
            report.downstream_operand_count,
            report.shadow_projection_count,
            report.compatibility_edge_invocation_count,
        );
    }};
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectFrameExecutor {
    mode: DirectExecutorMode,
}

impl DirectFrameExecutor {
    #[must_use]
    pub fn new(mode: DirectExecutorMode) -> Self {
        DIRECT_AUDIT.record_executor_construction();
        Self { mode }
    }

    #[must_use]
    pub const fn mode(&self) -> DirectExecutorMode {
        self.mode
    }

    pub fn run_skeleton(
        &self,
        frame: &mut DirectRunFrame,
    ) -> Result<DirectExecutionReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_skeleton_run();
        // D15A: the active owner is a publication-stream integration; a
        // skeleton run with the selector present would silently not route,
        // which is exactly the shadow-only-activation shape rev 27 forbids.
        if frame.laned_active.is_some() {
            return Err(DirectRuntimeError::DirectKernelGuardFailure {
                phase: "laned_active_selector",
                detail: "the skeleton executor does not support the active routing owner; use the publication stream".to_string(),
            });
        }
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();

        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            for lane_index in 0..frame.identity.lane_count {
                let winter_frost_compute_inputs = frame
                    .lanes
                    .get(lane_index)
                    .and_then(|lane| lane.day_inputs.get(day_index))
                    .and_then(|day_inputs| day_inputs.winter_frost_compute_inputs.clone());
                let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
                Self::run_day_spans(
                    &mut day_frame,
                    &mut counters,
                    winter_frost_compute_inputs.as_ref(),
                )
                .map_err(|source| {
                    Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
                })?;
                for phase in phase_plan {
                    let view = day_frame.phase_view(phase);
                    let _phase = view.phase();
                    phase_view_count += 1;
                    counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
                }
                if Self::publish_dynamic_transfer_to_downstream(frame, &day_frame)?.is_some() {
                    counters.record_dynamic_transfer_publication();
                }
                if Self::publish_erosion_inflow_to_downstream(frame, &day_frame)? {
                    counters.record_dynamic_transfer_publication();
                }
                frame.commit_day_frame(&day_frame)?;
                counters.record_day_frame_commit();
            }
        }

        Ok(DirectExecutionReport {
            mode: self.mode,
            lane_count: frame.lanes.len(),
            day_count: frame.identity.day_count,
            planned_phase_count: frame.phase_plan.len(),
            canonical_phase_entry_count: phase_view_count,
            phase_view_count,
            phase_status_counts: counters.phase_status_counts(),
            phase_span_run_count: counters.spans,
            direct_phase_entry_count: counters.entries,
            direct_compute_count: counters.computes,
            state_mutation_count: counters.mutations,
            downstream_operand_count: counters.downstream_operands,
            shadow_projection_count: counters.shadows,
            compatibility_edge_invocation_count: counters.compatibility_edges,
            day_frame_commit_count: counters.day_frame_commits,
        })
    }

    pub fn run_publication_capture(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        calendar_days: &[DirectPublicationCalendarDay],
    ) -> Result<DirectPublicationExecution, DirectRuntimeError> {
        let day_inputs = calendar_days
            .iter()
            .copied()
            .map(DirectPublicationDayInput::calendar_only)
            .collect::<Vec<_>>();
        self.run_publication_capture_with_day_inputs(frame, metadata, &day_inputs)
    }

    pub fn run_publication_capture_with_day_inputs(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        day_inputs: &[DirectPublicationDayInput],
    ) -> Result<DirectPublicationExecution, DirectRuntimeError> {
        if day_inputs.len() != frame.identity.day_count {
            return Err(DirectRuntimeError::CalendarDayCountMismatch {
                identity_day_count: frame.identity.day_count,
                calendar_day_count: day_inputs.len(),
            });
        }
        let identity_day_count = frame.identity.day_count;
        let calendar_day_count = day_inputs.len();
        self.run_publication_capture_with_interleaved_day_inputs(
            frame,
            metadata,
            |_frame, day_index, _lane_index| {
                day_inputs.get(day_index).cloned().ok_or(
                    DirectRuntimeError::CalendarDayCountMismatch {
                        identity_day_count,
                        calendar_day_count,
                    },
                )
            },
        )
    }

    pub fn run_publication_capture_with_interleaved_day_inputs<F>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
    ) -> Result<DirectPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
    {
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let mut publication_frame =
            DirectRunPublicationFrame::new(frame.identity, metadata.clone(), expected_row_count);
        let execution = self.run_publication_stream_with_interleaved_day_inputs(
            frame,
            metadata,
            build_day_input,
            |row| {
                publication_frame.rows.push(row.clone());
                Ok(())
            },
        )?;
        publication_frame.validate_complete()?;

        Ok(DirectPublicationExecution {
            report: execution.report,
            publication_frame,
        })
    }

    pub fn run_publication_stream_with_interleaved_day_inputs<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
        mut consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow) -> Result<(), DirectRuntimeError>,
    {
        self.run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            frame,
            metadata,
            build_day_input,
            |row, _day_frame| consume_row(row),
        )
    }

    #[allow(clippy::too_many_lines)]
    pub fn run_publication_stream_with_interleaved_day_inputs_and_day_frames<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
        consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        self.run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
            frame,
            metadata,
            build_day_input,
            consume_row,
            |_frame, _day_index, _lane_index| {},
        )
    }

    /// Observe a day only after its normal frame commit succeeds.  This keeps
    /// narrow runner-owned receipts (which are not water stores) inside the
    /// same transaction boundary as the carried frame state.
    #[allow(clippy::too_many_lines)]
    pub fn run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer<F, S, C>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        mut build_day_input: F,
        mut consume_row: S,
        mut observe_commit: C,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
        C: FnMut(&DirectRunFrame, usize, usize),
    {
        // D15A (rev 27): the opt-in ACTIVE owner takes the two-phase day
        // loop; the default path below is textually untouched
        // (`INV-OFEROUTE-010`).
        if frame.laned_active.is_some() {
            return self.run_laned_active_publication_stream(
                frame,
                metadata,
                build_day_input,
                consume_row,
            );
        }
        DIRECT_AUDIT.record_publication_capture_run();
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let identity = frame.identity;
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();
        let mut row_count = 0_usize;

        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            for lane_index in 0..frame.identity.lane_count {
                let day_input = build_day_input(frame, day_index, lane_index)?;
                let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
                let pre_day_raw_layer_liquid_m = Self::publication_pre_day_raw_liquid(
                    &frame.lanes[lane_index], &day_input, day_index,
                    &day_frame.percolation_inputs.layers,
                )?;
                Self::apply_publication_day_input(&mut day_frame, &day_input)?;
                Self::validate_publication_raw_pre_scalar(&day_frame, pre_day_raw_layer_liquid_m)?;
                let raw_frost = day_frame.winter_frost_outcome.as_ref();
                let pre_day_water_balance = DirectPublicationPreDayWaterBalance {
                    depths_m: DirectPublicationPreDayWaterDepths { liquid: pre_day_raw_layer_liquid_m, frozen: day_input.water_balance_pre_frozen_m.ok_or(
                        DirectRuntimeError::MissingDirectUpstream { upstream: "runner frost pre-day authority" },
                    )?, frost_net_liquid_delta: raw_frost.map_or(0.0, |value| value.frwatc_net_liquid_delta_m), frost_exchange_frozen_before: raw_frost.map_or(0.0, |value| value.frwatc_frozen_water_before_m), frost_exchange_frozen_after: raw_frost.map_or(0.0, |value| value.frwatc_frozen_water_after_m), watpdg: raw_frost.map_or(0.0, |value| value.watpdg_m), watbtm: raw_frost.map_or(0.0, |value| value.watbtm_m) },
                };
                Self::run_day_spans(
                    &mut day_frame,
                    &mut counters,
                    day_input.winter_frost_compute_inputs.as_ref(),
                )
                .map_err(|source| {
                    Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
                })?;
                for phase in phase_plan {
                    let view = day_frame.phase_view(phase);
                    let _phase = view.phase();
                    phase_view_count += 1;
                    counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
                }
                let outgoing = Self::publish_dynamic_transfer_to_downstream(frame, &day_frame)?;
                if outgoing.is_some() {
                    counters.record_dynamic_transfer_publication();
                }
                let lane = frame.lanes.get(lane_index).ok_or(
                    DirectRuntimeError::LaneIndexOutOfRange { lane_index, lane_count: frame.lanes.len() },
                )?;
                let row = DirectPublicationDayRow::from_day_frame_with_water_balance(
                    &day_frame, &day_input, lane, pre_day_water_balance, outgoing, None,
                )?;
                consume_row(&row, &day_frame)?;
                row_count = row_count.checked_add(1).ok_or(
                    DirectRuntimeError::DirectDomainViolation { field: "publication.row_count" },
                )?;
                if Self::publish_erosion_inflow_to_downstream(frame, &day_frame)? {
                    counters.record_dynamic_transfer_publication();
                }
                frame.commit_day_frame(&day_frame)?;
                counters.record_day_frame_commit();
                observe_commit(frame, day_index, lane_index);
            }
        }
        if row_count != expected_row_count {
            return Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count,
                actual_row_count: row_count,
            });
        }

        Ok(DirectStreamingPublicationExecution {
            report: DirectExecutionReport {
                mode: self.mode,
                lane_count: frame.lanes.len(),
                day_count: frame.identity.day_count,
                planned_phase_count: frame.phase_plan.len(),
                canonical_phase_entry_count: phase_view_count,
                phase_view_count,
                phase_status_counts: counters.phase_status_counts(),
                phase_span_run_count: counters.spans,
                direct_phase_entry_count: counters.entries,
                direct_compute_count: counters.computes,
                state_mutation_count: counters.mutations,
                downstream_operand_count: counters.downstream_operands,
                shadow_projection_count: counters.shadows,
                compatibility_edge_invocation_count: counters.compatibility_edges,
                day_frame_commit_count: counters.day_frame_commits,
            },
            identity,
            metadata,
            row_count,
        })
    }

    /// D15A (rev 27): the ACTIVE publication stream — the two-phase day loop
    /// in which Lane D routing OWNS the surface-water path. Phase 1 runs
    /// every lane's hydrology (with the surface transfer suppressed — DC01
    /// disable) so the shared day window is derivable; phase 2 routes each
    /// lane in cascade order, flips the D13 erosion authority to the routed
    /// shape, runs the erosion/ledger tail, publishes rows, and enforces the
    /// day-closure hard-fails.
    fn validate_laned_active_topology(frame: &DirectRunFrame) -> Result<(), DirectRuntimeError> {
        for (lane_index, lane) in frame.lanes.iter().enumerate() {
            let expected_downstream = if lane_index + 1 < frame.lanes.len() {
                u32::try_from(lane_index + 2)
                    .map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?
            } else {
                0
            };
            if lane.downstream_lane_id != expected_downstream {
                return Err(DirectRuntimeError::InvalidLaneTopology {
                    lane_index,
                    lane_id: lane.lane_id,
                    upstream_lane_id: lane.upstream_lane_id,
                    downstream_lane_id: lane.downstream_lane_id,
                });
            }
        }
        Ok(())
    }

    fn run_laned_active_hydrology_day<F>(
        frame: &mut DirectRunFrame,
        day_index: usize,
        lane_count: usize,
        counters: &mut DirectExecutionCounters,
        build_day_input: &mut F,
        pre_day_water_balances: &mut Vec<DirectPublicationPreDayWaterBalance>,
        outgoing_transfers: &mut Vec<Option<DirectPublishedTransfer>>,
    ) -> Result<
        (
            Vec<DirectDayFrame>,
            Vec<DirectPublicationDayInput>,
            DirectGroundwaterDayOutput,
        ),
        DirectRuntimeError,
    >
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
    {
        let mut day_frames: Vec<DirectDayFrame> = Vec::with_capacity(lane_count);
        let mut day_inputs: Vec<DirectPublicationDayInput> = Vec::with_capacity(lane_count);
        pre_day_water_balances.clear();
        outgoing_transfers.clear();
        for lane_index in 0..lane_count {
            let day_input = build_day_input(frame, day_index, lane_index)?;
            let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
            let pre_day_raw_layer_liquid_m = Self::publication_pre_day_raw_liquid(
                &frame.lanes[lane_index], &day_input, day_index,
                &day_frame.percolation_inputs.layers,
            )?;
            Self::apply_publication_day_input(&mut day_frame, &day_input)?;
                Self::validate_publication_raw_pre_scalar(&day_frame, pre_day_raw_layer_liquid_m)?;
            let raw_frost = day_frame.winter_frost_outcome.as_ref();
            pre_day_water_balances.push(DirectPublicationPreDayWaterBalance {
                depths_m: DirectPublicationPreDayWaterDepths {
                    liquid: pre_day_raw_layer_liquid_m,
                    frozen: day_input.water_balance_pre_frozen_m.ok_or(
                        DirectRuntimeError::MissingDirectUpstream {
                            upstream: "runner frost pre-day authority",
                        },
                    )?,
                    frost_net_liquid_delta: raw_frost
                        .map_or(0.0, |value| value.frwatc_net_liquid_delta_m),
                    frost_exchange_frozen_before: raw_frost
                        .map_or(0.0, |value| value.frwatc_frozen_water_before_m),
                    frost_exchange_frozen_after: raw_frost
                        .map_or(0.0, |value| value.frwatc_frozen_water_after_m),
                    watpdg: raw_frost.map_or(0.0, |value| value.watpdg_m),
                    watbtm: raw_frost.map_or(0.0, |value| value.watbtm_m),
                },
            });
            Self::run_day_spans_hydrology(
                &mut day_frame,
                counters,
                day_input.winter_frost_compute_inputs.as_ref(),
            )
            .map_err(|source| {
                Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
            })?;
            let outgoing = Self::publish_dynamic_transfer_to_downstream_with_ownership(
                frame, &day_frame, true,
            )?;
            if outgoing.is_some() {
                counters.record_dynamic_transfer_publication();
            }
            outgoing_transfers.push(outgoing);
            day_inputs.push(day_input);
            day_frames.push(day_frame);
        }

        let groundwater_output = frame
            .run_groundwater_day_from_lane_frames(day_index, &mut day_frames)
            .map_err(|source| {
                let day_frame = &day_frames[0];
                Self::day_execution_failure(day_frame, 0, day_index, &source)
            })?;
        Ok((day_frames, day_inputs, groundwater_output))
    }

    fn laned_active_lane_sources(
        day_frames: &[DirectDayFrame],
        day_index: usize,
    ) -> Result<(Vec<laned_active::LanedActiveLaneSource>, Option<f64>), DirectRuntimeError> {
        let mut last_active_hour: Option<usize> = None;
        let mut lane_sources = Vec::with_capacity(day_frames.len());
        for (lane_index, day_frame) in day_frames.iter().enumerate() {
            let source =
                laned_active::laned_active_lane_source(day_frame).map_err(|source_error| {
                    Self::day_execution_failure(day_frame, lane_index, day_index, &source_error)
                })?;
            for (hour, depth) in source.depths_m.iter().enumerate() {
                if *depth > 0.0 {
                    last_active_hour =
                        Some(last_active_hour.map_or(hour, |current| current.max(hour)));
                }
            }
            lane_sources.push(source);
        }
        Ok((
            lane_sources,
            last_active_hour.map(laned_active::laned_active_window_s),
        ))
    }

    fn mark_laned_active_zero_source_lane(
        day_frame: &mut DirectDayFrame,
        lane_index: usize,
        day_index: usize,
        lane_count: usize,
        area_m2: f64,
        trace_enabled: bool,
        books: &mut laned_active::DirectLanedActiveDayBooks,
    ) -> Result<(), DirectRuntimeError> {
        laned_active::laned_active_assert_no_dc01_surface_feed(day_frame).map_err(|source| {
            Self::day_execution_failure(day_frame, lane_index, day_index, &source)
        })?;
        day_frame.erosion_inputs.hydrograph_shape_authority =
            DirectErosionHydrographShapeAuthority::RoutedHydrograph;
        day_frame.erosion_inputs.routed_hydrograph_runoff_fraction = Some(Box::new([0.0; 24]));
        if trace_enabled {
            day_frame.laned_active_routing =
                Some(Box::new(laned_active::DirectLanedActiveDayRouting {
                    canopy_height_m_consumed: None,
                    source_m3: 0.0,
                    soil_release_m3: 0.0,
                    solver_injected_m3: 0.0,
                    solver_inflow_m3: 0.0,
                    outlet_m3: 0.0,
                    mesh_end_storage_m3: 0.0,
                    clamp_m3: 0.0,
                    tail_fold_m3: 0.0,
                    routed_weights: [0.0; 24],
                    uniform_shape: false,
                    erosion_source_shape_degenerate: false,
                    trace_detail: None,
                }));
        }
        if lane_index + 1 == lane_count {
            books.latqcc_outlet_m3 = day_frame
                .subsurface_compute_shadow_projection
                .as_ref()
                .map_or(0.0, |subsurface| subsurface.lateral_flow_m * area_m2);
        }
        Ok(())
    }

    fn route_laned_active_day(
        frame: &DirectRunFrame,
        config: &laned_active::DirectLanedActiveConfig,
        day_frames: &mut [DirectDayFrame],
        lane_sources: &[laned_active::LanedActiveLaneSource],
        day_index: usize,
        window_s: Option<f64>,
        routing_evidence: &mut Vec<DirectPublicationActiveRoutingEvidence>,
    ) -> Result<laned_active::DirectLanedActiveDayBooks, DirectRuntimeError> {
        let lane_count = frame.identity.lane_count;
        let mut books = laned_active::DirectLanedActiveDayBooks::default();
        routing_evidence.clear();
        let mut upstream: Option<crate::ofe_routing::cascade::UpstreamHandoff> = None;
        for lane_index in 0..lane_count {
            let area_m2 = frame
                .lanes
                .get(lane_index)
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index,
                    lane_count: frame.lanes.len(),
                })?
                .area_m2;
            let day_frame = &mut day_frames[lane_index];
            if let Some(window_s) = window_s {
                let trace_detail = config
                    .trace_detail_filter
                    .is_some_and(|filter| filter.matches(day_index, lane_index));
                let trace_steps = trace_detail && config.step_trace_enabled;
                let handoff = laned_active::laned_active_route_lane(
                    day_frame,
                    &config.lanes[lane_index],
                    &config.mesh_policy,
                    area_m2,
                    upstream.as_ref(),
                    window_s,
                    &mut books,
                    &lane_sources[lane_index],
                    config.max_dt_s,
                    trace_detail,
                    trace_steps,
                )
                .map_err(|source| {
                    Self::day_execution_failure(day_frame, lane_index, day_index, &source)
                })?;
                upstream = Some(handoff);
                let routing = day_frame.laned_active_routing.as_deref().ok_or(
                    DirectRuntimeError::MissingDirectUpstream {
                        upstream: "active router solver ledger capture",
                    },
                )?;
                routing_evidence.push(DirectPublicationActiveRoutingEvidence {
                    active: true,
                    soil_release_m3: routing.soil_release_m3,
                    solver_injected_m3: routing.solver_injected_m3,
                    solver_inflow_m3: routing.solver_inflow_m3,
                    solver_outflow_m3: routing.outlet_m3,
                    mesh_storage_delta_m3: routing.mesh_end_storage_m3,
                    clamp_m3: routing.clamp_m3,
                });
            } else {
                Self::mark_laned_active_zero_source_lane(
                    day_frame,
                    lane_index,
                    day_index,
                    lane_count,
                    area_m2,
                    config.trace_enabled,
                    &mut books,
                )?;
                routing_evidence.push(DirectPublicationActiveRoutingEvidence {
                    active: true,
                    ..DirectPublicationActiveRoutingEvidence::default()
                });
            }
        }
        Ok(books)
    }

    #[allow(clippy::too_many_arguments)]
    fn publish_laned_active_day<S>(
        frame: &mut DirectRunFrame,
        day_frames: &mut [DirectDayFrame],
        day_inputs: &[DirectPublicationDayInput],
        pre_day_water_balances: &[DirectPublicationPreDayWaterBalance],
        outgoing_transfers: &[Option<DirectPublishedTransfer>],
        routing_evidence: &[DirectPublicationActiveRoutingEvidence],
        staged_rows: &mut Vec<DirectPublicationDayRow>,
        books: &laned_active::DirectLanedActiveDayBooks,
        summary: &mut laned_active::DirectLanedActiveRunSummary,
        phase_plan: [DirectPhaseKind; DIRECT_PHASE_COUNT],
        phase_view_count: &mut u64,
        counters: &mut DirectExecutionCounters,
        row_count: &mut usize,
        consume_row: &mut S,
    ) -> Result<(), DirectRuntimeError>
    where
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        let lane_count = frame.identity.lane_count;
        let day_index = day_frames[0].day_index;
        staged_rows.clear();
        for lane_index in 0..lane_count {
            let day_frame = &mut day_frames[lane_index];
            day_frame
                .erosion_inflow_intake
                .clone_from(&frame.lanes[lane_index].erosion_inflow_intake);
            Self::run_day_spans_erosion_and_ledger(day_frame, counters).map_err(|source| {
                Self::day_execution_failure(day_frame, lane_index, day_index, &source)
            })?;
            laned_active::laned_active_record_trace(
                summary,
                day_frame,
                lane_index + 1 == lane_count,
                books.terminal_outlet_m3,
            )
            .map_err(|source| {
                Self::day_execution_failure(day_frame, lane_index, day_index, &source)
            })?;
            for phase in phase_plan {
                let view = day_frame.phase_view(phase);
                let _phase = view.phase();
                *phase_view_count += 1;
                counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
            }
            let lane =
                frame
                    .lanes
                    .get(lane_index)
                    .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: frame.lanes.len(),
                    })?;
            let active_routing = *routing_evidence.get(lane_index).ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "active router publication evidence",
                },
            )?;
            let row = DirectPublicationDayRow::from_day_frame_with_water_balance(
                day_frame,
                &day_inputs[lane_index],
                lane,
                *pre_day_water_balances.get(lane_index).ok_or(
                    DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: pre_day_water_balances.len(),
                    },
                )?,
                outgoing_transfers.get(lane_index).ok_or(
                    DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: outgoing_transfers.len(),
                    },
                )?.clone(),
                Some(active_routing),
            )?;
            staged_rows.push(row);
            // E.3 is a same-day, lane-ordered dependency: publish lane N's
            // completed erosion outflow before lane N+1 seeds and solves its
            // erosion intake. The enclosing day rollback restores this
            // provisional persistent mutation if later preflight fails.
            if Self::publish_erosion_inflow_to_downstream(frame, day_frame)? {
                counters.record_dynamic_transfer_publication();
            }
        }
        validate_active_publication_day_rows(staged_rows)?;
        // All fallible internal mutations finish before callbacks. The caller
        // owns any callback side effects; a callback error still rolls back
        // this day's persistent run state in the enclosing day transaction.
        for day_frame in day_frames.iter() {
            frame.commit_day_frame(day_frame)?;
            counters.record_day_frame_commit();
            *row_count = row_count.checked_add(1).ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "publication.row_count",
                },
            )?;
        }
        for (row, day_frame) in staged_rows.iter().zip(day_frames.iter()) {
            consume_row(row, day_frame)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    fn run_laned_active_publication_stream<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        mut build_day_input: F,
        mut consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        DIRECT_AUDIT.record_publication_capture_run();
        let config =
            frame
                .laned_active
                .clone()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "laned_active configuration",
                })?;
        config.validate(frame.identity.lane_count)?;
        // Active routing requires the linear MOFE chain in lane-index order
        // (the cascade handoff and the closure books assume it).
        Self::validate_laned_active_topology(frame)?;
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let identity = frame.identity;
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();
        let mut row_count = 0_usize;
        let mut summary = laned_active::DirectLanedActiveRunSummary::for_mesh_policy(
            config.mesh_policy,
            config.max_dt_s,
            config.trace_enabled,
        );
        let lane_count = frame.identity.lane_count;
        // Reused run-scope vectors retain raw publication provenance without
        // enlarging the fixed `DirectDayFrame` or allocating trace records.
        let mut pre_day_water_balances = Vec::with_capacity(lane_count);
        let mut outgoing_transfers = Vec::with_capacity(lane_count);
        let mut routing_evidence = Vec::with_capacity(lane_count);
        let mut staged_rows = Vec::with_capacity(lane_count);

        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            // Hydrology transfer and erosion-inflow helpers mutate lane-owned
            // downstream operands before publication.  Retain the complete
            // day-start lane state so any later validation/callback failure
            // cannot expose a partial day through persistent run state.
            let lanes_before_day = frame.lanes.clone();
            let groundwater_before_day = frame.groundwater;
            let day_result = (|| -> Result<(), DirectRuntimeError> {
            // Phase 1: hydrology for every lane, in lane order, with the
            // SURFACE transfer suppressed (router ownership) and the LATERAL
            // transfer published unchanged.
            let (mut day_frames, day_inputs, groundwater_output) =
                Self::run_laned_active_hydrology_day(
                    frame,
                    day_index,
                    lane_count,
                    &mut counters,
                    &mut build_day_input,
                    &mut pre_day_water_balances,
                    &mut outgoing_transfers,
                )?;

            // The shared day window (rev-27 window row): last active source
            // hour over ALL lanes + the drain tail; `None` = zero-source day.
            let (lane_sources, window_s) = Self::laned_active_lane_sources(&day_frames, day_index)?;

            // Phase 2a: route every lane into local day frames/books before
            // any row consumer or committed frame can observe active-routed
            // outputs. Rev 40's clamp-source guard lives in the closure below,
            // so publishing before this point would not be fail-closed.
            let books = Self::route_laned_active_day(
                frame,
                &config,
                &mut day_frames,
                &lane_sources,
                day_index,
                window_s,
                &mut routing_evidence,
            )?;

            laned_active::laned_active_enforce_day_closure(day_index, &books, &mut summary)?;
            laned_active::laned_active_record_groundwater(&mut summary, groundwater_output);

            // Phase 2b: after active route books have passed their fail-closed
            // guards, run erosion/ledger, build rows, publish dynamic transfer
            // operands, and commit in lane order. The erosion-inflow refresh
            // remains here so lane N+1 sees lane N's same-day erosion output.
            Self::publish_laned_active_day(
                frame,
                &mut day_frames,
                &day_inputs,
                &pre_day_water_balances,
                &outgoing_transfers,
                &routing_evidence,
                &mut staged_rows,
                &books,
                &mut summary,
                phase_plan,
                &mut phase_view_count,
                &mut counters,
                &mut row_count,
                &mut consume_row,
            )?;
            Ok(())
            })();
            if let Err(error) = day_result {
                frame.lanes = lanes_before_day;
                frame.groundwater = groundwater_before_day;
                return Err(error);
            }
        }
        if row_count != expected_row_count {
            return Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count,
                actual_row_count: row_count,
            });
        }
        frame.laned_active_summary = Some(Box::new(summary));

        Ok(DirectStreamingPublicationExecution {
            report: DirectExecutionReport {
                mode: self.mode,
                lane_count: frame.lanes.len(),
                day_count: frame.identity.day_count,
                planned_phase_count: frame.phase_plan.len(),
                canonical_phase_entry_count: phase_view_count,
                phase_view_count,
                phase_status_counts: counters.phase_status_counts(),
                phase_span_run_count: counters.spans,
                direct_phase_entry_count: counters.entries,
                direct_compute_count: counters.computes,
                state_mutation_count: counters.mutations,
                downstream_operand_count: counters.downstream_operands,
                shadow_projection_count: counters.shadows,
                compatibility_edge_invocation_count: counters.compatibility_edges,
                day_frame_commit_count: counters.day_frame_commits,
            },
            identity,
            metadata,
            row_count,
        })
    }

    fn publication_pre_day_raw_liquid(
        lane: &DirectLaneFrame,
        day_input: &DirectPublicationDayInput,
        day_index: usize,
        seeded_layers: &[DirectSubsurfaceLayerState],
    ) -> Result<f64, DirectRuntimeError> {
        if day_input.initial_soil_water_m.is_some()
            && day_input.pre_builder_raw_layers.is_none()
            && day_input.percolation_inputs.as_ref().is_none_or(|inputs| inputs.layers.is_empty())
        {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "raw pre-builder layer initialization",
            });
        }
        if day_index > 0 && day_input.pre_builder_raw_layers.is_none()
            && (day_input.percolation_inputs.as_ref().is_some_and(|inputs| !inputs.layers.is_empty())
                || day_input.subsurface_compute_inputs.as_ref().is_some_and(|inputs| !inputs.layers.is_empty()))
        {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "raw pre-builder snapshot for replacement layers",
            });
        }
        let layers = if let Some(layers) = day_input.pre_builder_raw_layers.as_deref() {
            layers
        } else if day_index == 0 {
            day_input.percolation_inputs.as_ref().map_or(
                seeded_layers,
                |inputs| if inputs.layers.is_empty() { seeded_layers } else { inputs.layers.as_slice() },
            )
        } else {
            lane.subsurface_layers.as_slice()
        };
        let (liquid, _) = projection::aggregate_storage_from_layers(layers)?;
        Ok(liquid)
    }

    fn validate_publication_raw_pre_scalar(
        day_frame: &DirectDayFrame,
        raw_liquid_m: f64,
    ) -> Result<(), DirectRuntimeError> {
        let scalar = day_frame.water.soil_water_m;
        let tolerance = day_frame.hydrology_projection_inputs.aggregate_storage_tolerance_m;
        validate_nonnegative_direct_m("publication_input.raw_pre_scalar_m", scalar)?;
        validate_nonnegative_direct_m("publication_input.raw_pre_aggregate_tolerance_m", tolerance)?;
        if (scalar - raw_liquid_m).abs() > tolerance {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication_input.raw_pre_scalar_consistency",
            });
        }
        Ok(())
    }

    fn apply_publication_day_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m(
            "publication_input.precipitation_m",
            day_input.precipitation_m,
        )?;
        validate_finite(
            "publication_input.effective_temperature_c",
            day_input.effective_temperature_c,
        )?;
        if let Some(canopy_cover_fraction) = day_input.canopy_cover_fraction {
            validate_finite(
                "publication_input.canopy_cover_fraction",
                canopy_cover_fraction,
            )?;
            if !(0.0..=1.0).contains(&canopy_cover_fraction) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.canopy_cover_fraction",
                });
            }
        }
        day_frame.forcing.precipitation_m = day_input.precipitation_m;
        day_frame.forcing.effective_temperature_c = day_input.effective_temperature_c;
        day_frame.interception_m = day_input.interception_m;
        day_frame.wat5_subhourly_requested = day_input.wat5_subhourly_requested;
        day_frame.storage_reconciliation_inputs.interception_m = day_input.interception_m;
        if let Some(initial_soil_water_m) = day_input.initial_soil_water_m {
            validate_nonnegative_direct_m(
                "publication_input.initial_soil_water_m",
                initial_soil_water_m,
            )?;
            day_frame.water.soil_water_m = initial_soil_water_m;
        }
        if let Some(storage_input_inputs) = day_input.storage_input_inputs {
            day_frame.storage_input_inputs = storage_input_inputs;
        }
        if let Some(liquid_input_inputs) = day_input.liquid_input_inputs {
            day_frame.liquid_input_inputs = liquid_input_inputs;
        } else {
            day_frame.liquid_input_inputs.liquid_input_handoff_m = day_input.precipitation_m;
        }
        Self::apply_publication_percolation_input(day_frame, day_input)?;
        if let Some(infiltration_depression_inputs) = &day_input.infiltration_depression_inputs {
            day_frame.infiltration_depression_inputs = infiltration_depression_inputs.clone();
        }
        Self::apply_publication_subsurface_input(day_frame, day_input)?;
        if let Some(evapotranspiration_compute_inputs) =
            day_input.evapotranspiration_compute_inputs.clone()
        {
            let mut evapotranspiration_compute_inputs = evapotranspiration_compute_inputs;
            if evapotranspiration_compute_inputs.stage_state.is_none() {
                evapotranspiration_compute_inputs.stage_state =
                    day_frame.evapotranspiration_compute_inputs.stage_state;
            }
            day_frame.evapotranspiration_compute_inputs = evapotranspiration_compute_inputs;
        }
        if let Some(decomposition_inputs) = day_input.decomposition_inputs {
            *day_frame.decomposition_inputs = decomposition_inputs;
        }
        if let Some(residue_partition_inputs) = day_input.residue_partition_inputs {
            day_frame.residue_partition_inputs = residue_partition_inputs;
        }
        if let Some(annual_growth_inputs) = day_input.annual_growth_inputs {
            day_frame.annual_growth_inputs = annual_growth_inputs;
        }
        if let Some(perennial_growth_inputs) = day_input.perennial_growth_inputs {
            day_frame.perennial_growth_inputs = perennial_growth_inputs;
        }
        if let Some(snow_coupling_inputs) = &day_input.snow_coupling_inputs {
            day_frame.snow_coupling_inputs = snow_coupling_inputs.clone();
        }
        if let Some(hydrology_projection_inputs) = day_input.hydrology_projection_inputs {
            day_frame.hydrology_projection_inputs = hydrology_projection_inputs;
        }
        if let Some(erosion_inputs) = &day_input.erosion_inputs {
            day_frame.erosion_inputs = erosion_inputs.clone();
        }
        day_frame
            .winter_frost_outcome
            .clone_from(&day_input.winter_frost_outcome);
        if let Some(frost_storage_liquid_delta_m) = day_input.frost_storage_liquid_delta_m {
            validate_finite(
                "publication_input.frost_storage_liquid_delta_m",
                frost_storage_liquid_delta_m,
            )?;
            day_frame.frost_storage_liquid_delta_m = Some(frost_storage_liquid_delta_m);
        }
        day_frame
            .frost_layer_carry_projection
            .clone_from(&day_input.frost_layer_carry_projection);
        if day_input.frost_runtime_carry.is_some() {
            day_frame
                .frost_runtime_carry
                .clone_from(&day_input.frost_runtime_carry);
        }
        day_frame.accept_strict_v1_source_receipt(day_input.strict_v1_source_receipt.clone())?;
        day_frame.accept_no_irs_proof(day_input.no_irs_cap_proof.clone())?;
        Ok(())
    }

    fn apply_publication_percolation_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let Some(percolation_inputs) = &day_input.percolation_inputs else {
            return Ok(());
        };
        let mut percolation_inputs = percolation_inputs.clone();
        if day_frame.day_index > 0 && !day_frame.percolation_inputs.layers.is_empty() {
            if percolation_inputs.layers.is_empty() {
                percolation_inputs
                    .layers
                    .clone_from(&day_frame.percolation_inputs.layers);
                percolation_inputs.soil_water_initial_m = day_frame.water.soil_water_m;
            } else if percolation_inputs.layers.len() != day_frame.percolation_inputs.layers.len() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.percolation_layers",
                });
            }
        } else if percolation_inputs.layers.is_empty() {
            percolation_inputs
                .layers
                .clone_from(&day_frame.percolation_inputs.layers);
            percolation_inputs.soil_water_initial_m = day_frame.water.soil_water_m;
        }
        day_frame.percolation_inputs = percolation_inputs;
        Ok(())
    }

    fn apply_publication_subsurface_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let Some(subsurface_compute_inputs) = &day_input.subsurface_compute_inputs else {
            return Ok(());
        };
        let mut subsurface_compute_inputs = subsurface_compute_inputs.clone();
        if day_frame.day_index > 0 && !day_frame.subsurface_compute_inputs.layers.is_empty() {
            if subsurface_compute_inputs.layers.is_empty() {
                subsurface_compute_inputs
                    .layers
                    .clone_from(&day_frame.subsurface_compute_inputs.layers);
            } else if subsurface_compute_inputs.layers.len()
                != day_frame.subsurface_compute_inputs.layers.len()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.subsurface_layers",
                });
            }
        } else if subsurface_compute_inputs.layers.is_empty() {
            subsurface_compute_inputs
                .layers
                .clone_from(&day_frame.subsurface_compute_inputs.layers);
        }
        day_frame.subsurface_compute_inputs = subsurface_compute_inputs;
        Ok(())
    }

    /// DC01: unit-normalized hourly distribution of the day's surface runoff
    /// (WB14 post-partition runoff + saturation carry). Positive runoff
    /// without a closing profile fails closed; all-zero when there is no runoff.
    /// Delegates to the shared shape authority
    /// (`runoff::dc01_surface_runoff_hourly_weights`, ADR-0036
    /// `REF-SED-DC01-SHAPE`) so the transfer publication and the
    /// hydrograph-resolved erosion substrate consume ONE hourly shape.
    fn dc01_surface_transfer_weights(
        q_runoff_m: f64,
        wb14_hourly_excess_m: &[f64; DIRECT_TRANSFER_HOUR_COUNT],
        hourly_saturation_carry_m: &[f64; DIRECT_TRANSFER_HOUR_COUNT],
    ) -> Result<[f64; DIRECT_TRANSFER_HOUR_COUNT], DirectRuntimeError> {
        crate::direct_runtime::runoff::dc01_surface_runoff_hourly_weights(
            q_runoff_m,
            wb14_hourly_excess_m,
            hourly_saturation_carry_m,
        )
    }

    /// E.3 (INV-SED-012): publish the inter-OFE erosion inflow to the
    /// downstream lane — the prior lane's hourly outflow discharge and
    /// sediment discharge (EROSION lineage: the Wave-1 solve's own
    /// surfaces, never water-transfer substitutes), its static slopes,
    /// solve-final coefficient sets, and exiting class fractions.
    fn publish_erosion_inflow_to_downstream(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
    ) -> Result<bool, DirectRuntimeError> {
        if !day_frame.erosion_inputs.wave1_operand_seed.enabled
            || day_frame.wave1_hourly_plan.is_empty()
        {
            return Ok(false);
        }
        let (_, _, downstream_lane_id) = {
            let lane = frame.lanes.get(day_frame.lane_index).ok_or(
                DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: day_frame.lane_index,
                    lane_count: frame.lanes.len(),
                },
            )?;
            (lane.lane_id, lane.upstream_lane_id, lane.downstream_lane_id)
        };
        if downstream_lane_id == 0 {
            return Ok(false);
        }
        let downstream_index = usize::try_from(downstream_lane_id - 1).map_err(|_| {
            DirectRuntimeError::LaneIdOverflow {
                lane_index: day_frame.lane_index,
            }
        })?;

        let peak = day_frame.peak_runoff_shadow_projection.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher peak-runoff producer",
            },
        )?;
        let continuity = day_frame.erosion.wave1_continuity.as_deref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher continuity state",
            },
        )?;
        let publication = &day_frame.erosion_downstream_operands.publication;
        let hourly_sediment_kg = publication.hourly_sediment_mass_kg.ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher hourly sediment surface",
            },
        )?;
        let seed = &day_frame.erosion_inputs.wave1_operand_seed;
        if seed.field_width_m <= 0.0 || seed.efflen_m <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "erosion.inflow_publisher.geometry",
            });
        }

        let mut hourly_qout_m2_s = [0.0_f64; 24];
        let mut hourly_qsout_kg_m_s = [0.0_f64; 24];
        for hour in 0..24 {
            hourly_qout_m2_s[hour] =
                peak.q_runoff_m * day_frame.wave1_hourly_weights[hour] / 3600.0 * seed.efflen_m;
            hourly_qsout_kg_m_s[hour] = hourly_sediment_kg[hour] / seed.field_width_m / 3600.0;
        }
        let sedcon = publication.sediment_concentration_kg_m3.unwrap_or([0.0; 5]);
        let sedcon_total: f64 = sedcon.iter().sum();
        let exit_fractions = if sedcon_total > 0.0 {
            core::array::from_fn(|index| sedcon[index] / sedcon_total)
        } else {
            // Legacy `route.for:158`: no exiting flow-load => zero fractions.
            [0.0; 5]
        };

        let intake = DirectErosionInflowIntake {
            hourly_qout_m2_s,
            hourly_qsout_kg_m_s,
            prior_slpend: seed.slpend,
            prior_cnslp: seed.avg_slope,
            prior_end_shear: continuity.end_shear_coefficients,
            prior_end_transport: continuity.end_transport_coefficients,
            exit_fractions,
        };
        let downstream_lane_count = frame.lanes.len();
        let downstream_lane = frame.lanes.get_mut(downstream_index).ok_or(
            DirectRuntimeError::LaneIndexOutOfRange {
                lane_index: downstream_index,
                lane_count: downstream_lane_count,
            },
        )?;
        downstream_lane.erosion_inflow_intake = Some(Box::new(intake));
        Ok(true)
    }

    fn publish_dynamic_transfer_to_downstream(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
    ) -> Result<Option<DirectPublishedTransfer>, DirectRuntimeError> {
        Self::publish_dynamic_transfer_to_downstream_with_ownership(frame, day_frame, false)
    }

    /// D15A (rev 27, `INV-OFEROUTE-009`): when `router_owns_surface` the
    /// SURFACE portion of the dynamic transfer is NOT published — the active
    /// router carries the inter-OFE surface water as the routed hydrograph
    /// handoff, and DC01's daily-lump surface admission must see zero (the
    /// double-feed guard in the routing step enforces it). The LATERAL
    /// (`ui_LfCrf`-lineage) carry is published unchanged: the router
    /// supersedes surface runon only (`GAP-OFEROUTE-006`).
    fn publish_dynamic_transfer_to_downstream_with_ownership(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
        router_owns_surface: bool,
    ) -> Result<Option<DirectPublishedTransfer>, DirectRuntimeError> {
        let (lane_id, upstream_lane_id, downstream_lane_id) = {
            let lane = frame.lanes.get(day_frame.lane_index).ok_or(
                DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: day_frame.lane_index,
                    lane_count: frame.lanes.len(),
                },
            )?;
            (lane.lane_id, lane.upstream_lane_id, lane.downstream_lane_id)
        };
        if downstream_lane_id == 0 {
            return Ok(None);
        }
        let downstream_index = usize::try_from(downstream_lane_id - 1).map_err(|_| {
            DirectRuntimeError::LaneIdOverflow {
                lane_index: day_frame.lane_index,
            }
        })?;
        let downstream_lane_count = frame.lanes.len();
        let downstream_lane = frame.lanes.get_mut(downstream_index).ok_or(
            DirectRuntimeError::LaneIndexOutOfRange {
                lane_index: downstream_index,
                lane_count: downstream_lane_count,
            },
        )?;
        if downstream_lane.upstream_lane_id != lane_id {
            return Err(DirectRuntimeError::InvalidLaneTopology {
                lane_index: day_frame.lane_index,
                lane_id,
                upstream_lane_id,
                downstream_lane_id,
            });
        }
        validate_nonnegative_direct_m(
            "dynamic_transfer.upstream_area_ratio",
            downstream_lane.upstream_area_ratio,
        )?;
        let subsurface = day_frame
            .subsurface_compute_shadow_projection
            .as_ref()
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R4O subsurface compute producer",
            })?;
        let runoff = day_frame.runoff_shadow_projection.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "R4A runoff partition producer",
            },
        )?;
        let mut surface_carry_m = [0.0; DIRECT_TRANSFER_HOUR_COUNT];
        let mut lateral_carry_m = [0.0; DIRECT_TRANSFER_HOUR_COUNT];
        validate_nonnegative_direct_m("dynamic_transfer.surface_runoff_m", runoff.q_runoff_m)?;
        // DC01 (INV-RUNOFFPART-031 / M2): the transferred TOTAL stays the exact
        // slot-0 lump (bitwise-identical R4J totals); the hourly DISTRIBUTION
        // rides separately as unit-normalized weights shaped by the WB14
        // infiltration-excess profile plus the hourly saturation carry. Nothing
        // consumes the weights until M3 supply admission.
        // D15A: with `router_owns_surface` the surface lump and weights stay
        // zero — the routed hydrograph handoff is the surface carrier.
        let surface_hourly_weights = if router_owns_surface {
            [0.0; DIRECT_TRANSFER_HOUR_COUNT]
        } else {
            surface_carry_m[0] = runoff.q_runoff_m;
            Self::dc01_surface_transfer_weights(
                runoff.q_runoff_m,
                &day_frame.wb14_hourly_excess_m,
                &subsurface.hourly_saturation_carry_m,
            )?
        };
        for (target, source) in lateral_carry_m
            .iter_mut()
            .zip(subsurface.hourly_lateral_carry_m.iter())
        {
            validate_nonnegative_direct_m("dynamic_transfer.lateral_carry_m", *source)?;
            *target = *source;
        }
        downstream_lane.transfer.surface_carry_m = surface_carry_m;
        downstream_lane.transfer.surface_hourly_weights = surface_hourly_weights;
        downstream_lane.transfer.lateral_carry_m = lateral_carry_m;
        downstream_lane.transfer.upstream_flow_m = 0.0;
        downstream_lane.transfer.subsurface_input_m = 0.0;
        DIRECT_AUDIT.record_downstream_operand_production();
        DIRECT_AUDIT.record_direct_state_mutation();
        Ok(Some(DirectPublishedTransfer {
            surface_hourly_m: surface_carry_m,
            lateral_hourly_m: lateral_carry_m,
            recipient_area_m2: downstream_lane.area_m2,
        }))
    }

    fn day_execution_failure(
        day_frame: &DirectDayFrame,
        lane_index: usize,
        day_index: usize,
        source: &DirectRuntimeError,
    ) -> DirectRuntimeError {
        let mut detail = source.to_string();
        if matches!(
            source,
            DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "hydrology_projection.aggregate_storage_delta_m"
                    | "hydrology_projection.frozen_layer_storage_m"
            }
        ) {
            if let (Some(storage), Some(evapotranspiration)) = (
                day_frame.storage_shadow_projection.as_ref(),
                day_frame
                    .evapotranspiration_compute_shadow_projection
                    .as_ref(),
            ) {
                if let Ok((aggregate_storage_from_layers_m, frozen_layer_storage_m)) =
                    projection::aggregate_storage_from_layers(
                        &evapotranspiration.layer_state_after_root_uptake,
                    )
                {
                    let aggregate_storage_delta_m =
                        aggregate_storage_from_layers_m - storage.storage_reconciled_m;
                    detail = format!(
                        "{detail}; aggregate_storage_from_layers_m={aggregate_storage_from_layers_m}; storage_reconciled_m={}; aggregate_storage_delta_m={aggregate_storage_delta_m}; frozen_layer_storage_m={frozen_layer_storage_m}; projected_frozen_soil_water_m={}; tolerance_m={}; storage_initial_m={}; precip_input_m={}; q_runoff_m={}; evapotranspiration_m={}; deep_seepage_m={}; subsurface_loss_m={}; frost_liquid_delta_m={}; liquid_input_m={}; cumulative_infiltration_m={}; depression_storage_delta_m={}; surface_saturation_runoff_m={}",
                        storage.storage_reconciled_m,
                        day_frame.hydrology_projection_inputs.frozen_soil_water_m,
                        day_frame
                            .hydrology_projection_inputs
                            .aggregate_storage_tolerance_m,
                        storage.storage_initial_m,
                        storage.precip_input_m,
                        storage.q_runoff_m,
                        storage.evapotranspiration_m,
                        storage.deep_seepage_m,
                        storage.subsurface_loss_m,
                        storage.frost_liquid_delta_m,
                        day_frame.liquid_input.liquid_input_m,
                        day_frame.infiltration_depression.cumulative_infiltration_m,
                        day_frame.infiltration_depression.depression_storage_delta_m,
                        day_frame.saturation_addback.surface_saturation_runoff_m
                    );
                }
            }
        } else if matches!(
            source,
            DirectRuntimeError::NegativeDirectValue {
                field: "runoff_partition.partition_runoff_m"
            }
        ) {
            detail = format!(
                "{detail}; liquid_input_m={}; runon_input_m={}; cumulative_infiltration_m={}; depression_storage_delta_m={}; surface_saturation_runoff_m={}; interception_m={}; storage_precip_input_m={}",
                day_frame.runoff_partition_inputs.liquid_input_m,
                day_frame.runoff_partition_inputs.runon_input_m,
                day_frame.runoff_partition_inputs.cumulative_infiltration_m,
                day_frame.runoff_partition_inputs.depression_storage_delta_m,
                day_frame
                    .runoff_partition_inputs
                    .surface_saturation_runoff_m,
                day_frame.interception_m,
                day_frame.storage_reconciliation_inputs.precip_input_m
            );
        }
        DirectRuntimeError::DirectDayExecutionFailure {
            lane_index,
            day_index,
            detail,
        }
    }

    #[must_use]
    const fn phase_lifecycle_status(phase: DirectPhaseKind) -> DirectPhaseLifecycleStatus {
        match phase {
            DirectPhaseKind::Normalization
            | DirectPhaseKind::StorageBounds
            | DirectPhaseKind::DecompositionTransition
            | DirectPhaseKind::ResiduePartitionTransition
            | DirectPhaseKind::AnnualGrowthTransition
            | DirectPhaseKind::PerennialGrowthTransition
            | DirectPhaseKind::PercolationDeepSeepage
            | DirectPhaseKind::Evapotranspiration
            | DirectPhaseKind::Drainage
            | DirectPhaseKind::LateralTransfer
            | DirectPhaseKind::PlantRootUptake
            | DirectPhaseKind::RunoffReconciliation
            | DirectPhaseKind::StorageReconciliation
            | DirectPhaseKind::ClosureDiagnostics => DirectPhaseLifecycleStatus::Executed,
        }
    }

    fn run_day_spans(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        Self::run_day_spans_hydrology(day_frame, counters, winter_frost_compute_inputs)?;
        Self::run_day_spans_erosion_and_ledger(day_frame, counters)
    }

    /// The day pipeline through the hydrology projection (everything before
    /// the erosion span). D15A (rev 27): split point for the active owner —
    /// the routed source operands (`wb14_hourly_excess`, the R4O hourly
    /// carries, `q_runoff`) are all committed here, and the
    /// routing step must run after this half and before the erosion half so
    /// the D13 consumer sees the routed shape. The default path calls both
    /// halves back-to-back (identical span sequence).
    fn run_day_spans_hydrology(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        let diagnostics = HydrologyDiagnosticsGuard::begin()?;
        let mut candidate = day_frame.clone();
        let mut candidate_counters = *counters;
        Self::run_day_spans_hydrology_candidate(&mut candidate, &mut candidate_counters, winter_frost_compute_inputs)?;
        *day_frame = candidate;
        *counters = candidate_counters;
        diagnostics.commit();
        Ok(())
    }

    fn run_day_spans_hydrology_candidate(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        day_frame.frost_daily_consumers = winter_frost_compute_inputs.map(|inputs| {
            DirectFrostDailyConsumers {
                residue_depth_m: inputs.thermal.residue_depth_m,
                canopy_height_m: inputs.thermal.canopy_height_m,
            }
        });
        record_direct_span_report!(counters, day_frame.run_r5b_normalization_phase());
        record_direct_span_report!(counters, day_frame.run_r5b_storage_bounds_phase());
        record_direct_span_report!(counters, day_frame.run_r5c_decomposition_phase());
        record_direct_span_report!(counters, day_frame.run_r5c_residue_partition_phase());
        record_direct_span_report!(counters, day_frame.run_r5d_annual_growth_phase());
        record_direct_span_report!(counters, day_frame.run_r5d_perennial_growth_phase());
        record_direct_span_report!(counters, day_frame.run_r4c_storage_input_span());
        if day_frame.apply_r4w_winter_frost_ingress()? {
            counters.record_dynamic_transfer_publication();
        }
        record_direct_span_report!(counters, day_frame.run_r4i_liquid_input_span());
        record_direct_span_report!(counters, day_frame.run_r4j_runon_carry_span());
        record_direct_span_report!(counters, day_frame.run_r4k_infiltration_depression_span());
        if day_frame.percolation_inputs.water_balance_cadence == crate::DirectWaterBalanceCadence::Hourly {
            let (percolation, et, subsurface) = day_frame.run_hourly_hydrology_span(winter_frost_compute_inputs)?;
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(percolation));
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(et));
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(subsurface));
        } else {
            record_direct_span_report!(counters, day_frame.run_r4m_percolation_span());
            record_direct_span_report!(counters, day_frame.run_r4n_surface_et_span());
            day_frame.project_r4x_winter_local_liquid_before_saturation(winter_frost_compute_inputs)?;
            record_direct_span_report!(counters, day_frame.run_r4o_subsurface_compute_span());
        }
        record_direct_span_report!(counters, day_frame.run_r4n_root_uptake_span());
        record_direct_span_report!(counters, day_frame.run_r4g_snow_coupling_span());
        record_direct_span_report!(counters, day_frame.run_r4l_saturation_addback_span());
        record_direct_span_report!(
            counters,
            day_frame.run_r4a_runoff_partition_span_with_winter_frost(winter_frost_compute_inputs)
        );
        record_direct_span_report!(counters, day_frame.run_r7d6_peak_runoff_span());
        day_frame.run_wat5_subhourly_generation()?;
        record_direct_span_report!(counters, day_frame.run_r4b_storage_reconciliation_span());
        record_direct_span_report!(counters, day_frame.run_r4pqz_hydrology_projection_span());

        Ok(())
    }

    /// The erosion span + the water-ledger span (the day pipeline tail after
    /// the D15A routing split point).
    fn run_day_spans_erosion_and_ledger(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
    ) -> Result<(), DirectRuntimeError> {
        record_direct_span_report!(counters, day_frame.run_r7d6_erosion_span());
        record_direct_span_report!(counters, day_frame.run_r3b_water_ledger_span());

        Ok(())
    }
}

#[cfg(test)]
mod cqr_executor_tests {
    use super::*;

    fn day_frame(day_index: usize, day_count: usize) -> DirectDayFrame {
        let identity = DirectRunIdentity::new(91, 501, 2, day_count)
            .expect("valid executor characterization identity");
        DirectDayFrame::seed(identity, 0, day_index).expect("valid executor day frame")
    }

    fn calendar_input() -> DirectPublicationDayInput {
        let mut input = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
            year: 2026,
            julian_day: 1,
            month: 1,
            day_of_month: 1,
            water_year: 2026,
        });
        let mut evapotranspiration = DirectEvapotranspirationComputeInputs::zero();
        evapotranspiration.residue_mass_kg_m2 = 0.0;
        evapotranspiration.residue_mass_snapshot_day = Some(0);
        input.evapotranspiration_compute_inputs = Some(evapotranspiration);
        input
    }

    #[test]
    fn raw_pre_liquid_separates_initial_carried_and_post_frost_sources() {
        let identity = DirectRunIdentity::new(91, 501, 1, 2).expect("identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("frame");
        let lane = &mut frame.lanes[0];
        let mut layer = DirectSubsurfaceLayerState::neutral();
        layer.theta_m = 0.12;
        layer.residual_theta = 0.05;
        layer.depth_m = 0.4;
        layer.frozen_depth_m = 0.1;
        layer.frozen_water_m = 0.005;
        let raw_liquid_m = 0.12 + 0.05 * (0.4 - 0.1);
        let mut input = calendar_input();
        input.initial_soil_water_m = Some(raw_liquid_m);
        assert!(matches!(
            DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[]),
            Err(DirectRuntimeError::MissingDirectUpstream { .. })
        ));
        let mut initial = DirectPercolationInputs::neutral();
        initial.layers = vec![layer.clone()];
        input.percolation_inputs = Some(initial);
        assert_eq!(DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[]).expect("initialized raw").to_bits(), raw_liquid_m.to_bits());
        let mut selected = day_frame(0, 2);
        selected.water.soil_water_m = raw_liquid_m + 1.0e-5;
        selected.hydrology_projection_inputs.aggregate_storage_tolerance_m = 1.0e-9;
        assert!(matches!(DirectFrameExecutor::validate_publication_raw_pre_scalar(&selected, raw_liquid_m),
            Err(DirectRuntimeError::DirectClosureToleranceExceeded { field: "publication_input.raw_pre_scalar_consistency" })));
        selected.water.soil_water_m = raw_liquid_m + 1.0e-12;
        DirectFrameExecutor::validate_publication_raw_pre_scalar(&selected, raw_liquid_m).expect("existing projection tolerance only, not raw identity acceptance");
        input.initial_soil_water_m = Some(raw_liquid_m);
        assert!(matches!(DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 1, &[]),
            Err(DirectRuntimeError::MissingDirectUpstream { upstream: "raw pre-builder snapshot for replacement layers" })));
        lane.subsurface_layers = vec![layer.clone()];
        lane.water.soil_water_m = raw_liquid_m + 1.0e-12;
        input.initial_soil_water_m = None;
        input.percolation_inputs = None;
        let carried = DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 1, &[]).expect("carried raw");
        assert_eq!(carried.to_bits(), raw_liquid_m.to_bits());
        assert_ne!(carried.to_bits(), lane.water.soil_water_m.to_bits());
        // The builder preserves the pre-exchange inventory even when its
        // hydrology payload already contains a thawed/adjusted layer vector.
        input.pre_builder_raw_layers = Some(vec![layer]);
        input.water_balance_pre_frozen_m = Some(0.005);
        let mut post_frost = DirectPercolationInputs::neutral();
        post_frost.layers[0].theta_m = raw_liquid_m + 0.005;
        post_frost.layers[0].residual_theta = 0.0;
        post_frost.layers[0].frozen_water_m = 0.0;
        input.percolation_inputs = Some(post_frost);
        assert_eq!(DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[]).expect("pre-frost snapshot").to_bits(), raw_liquid_m.to_bits());
        assert_eq!(input.water_balance_pre_frozen_m, Some(0.005));
    }

    #[test]
    fn cqr_apply_publication_input_covers_optional_payloads_and_guard_priority() {
        let mut day = day_frame(0, 1);
        let mut input = calendar_input();
        input.precipitation_m = 0.01;
        input.effective_temperature_c = 2.0;
        input.interception_m = 0.001;
        input.canopy_cover_fraction = Some(0.5);
        input.initial_soil_water_m = Some(0.2);
        input.storage_input_inputs = Some(day.storage_input_inputs);
        input.liquid_input_inputs = Some(day.liquid_input_inputs);
        input.percolation_inputs = Some(DirectPercolationInputs::neutral());
        input.infiltration_depression_inputs = Some(day.infiltration_depression_inputs.clone());
        input.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs::neutral());
        input.decomposition_inputs = Some(*day.decomposition_inputs);
        input.residue_partition_inputs = Some(day.residue_partition_inputs);
        input.annual_growth_inputs = Some(day.annual_growth_inputs);
        input.perennial_growth_inputs = Some(day.perennial_growth_inputs);
        let mut et = day.evapotranspiration_compute_inputs.clone();
        et.stage_state = None;
        input.evapotranspiration_compute_inputs = Some(et);
        input.snow_coupling_inputs = Some(day.snow_coupling_inputs.clone());
        input.hydrology_projection_inputs = Some(day.hydrology_projection_inputs);
        input.erosion_inputs = Some(day.erosion_inputs.clone());
        input.frost_storage_liquid_delta_m = Some(-0.001);
        input.frost_layer_carry_projection = Some(Vec::new());
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("complete optional publication payload");
        assert!((day.forcing.precipitation_m - 0.01).abs() < f64::EPSILON);
        assert!((day.water.soil_water_m - 0.2).abs() < f64::EPSILON);
        assert_eq!(day.frost_storage_liquid_delta_m, Some(-0.001));

        let mut fallback = calendar_input();
        fallback.precipitation_m = 0.02;
        DirectFrameExecutor::apply_publication_day_input(&mut day, &fallback)
            .expect("precipitation fallback liquid handoff");
        assert!(
            (day.liquid_input_inputs.liquid_input_handoff_m - 0.02).abs() < f64::EPSILON
        );

        let mut invalid = calendar_input();
        invalid.precipitation_m = -1.0;
        invalid.effective_temperature_c = f64::NAN;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "publication_input.precipitation_m"
            })
        ));
        invalid.precipitation_m = 0.0;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.effective_temperature_c"
            })
        ));
        invalid.effective_temperature_c = 0.0;
        invalid.canopy_cover_fraction = Some(1.1);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.canopy_cover_fraction"
            })
        ));
        invalid.canopy_cover_fraction = Some(f64::NAN);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.canopy_cover_fraction"
            })
        ));
        invalid.canopy_cover_fraction = None;
        invalid.initial_soil_water_m = Some(-0.1);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "publication_input.initial_soil_water_m"
            })
        ));
        invalid.initial_soil_water_m = None;
        invalid.frost_storage_liquid_delta_m = Some(f64::NAN);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.frost_storage_liquid_delta_m"
            })
        ));
    }

    #[test]
    fn cqr_executor_mode_and_phase_status_cover_both_lifecycle_arms() {
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        assert_eq!(executor.mode(), DirectExecutorMode::ProductionDirect);

        let mut counters = DirectExecutionCounters::default();
        counters.record_phase_status(
            DirectPhaseKind::Normalization,
            DirectPhaseLifecycleStatus::Executed,
        );
        counters.record_phase_status(
            DirectPhaseKind::StorageBounds,
            DirectPhaseLifecycleStatus::Hold,
        );
        let counts = counters.phase_status_counts();
        assert!(counts.iter().any(|count| {
            count.phase == DirectPhaseKind::Normalization
                && count.status == DirectPhaseLifecycleStatus::Executed
                && count.count == 1
        }));
        assert!(counts.iter().any(|count| {
            count.phase == DirectPhaseKind::StorageBounds
                && count.status == DirectPhaseLifecycleStatus::Hold
                && count.count == 1
        }));
    }

    #[test]
    fn cqr_active_selector_and_first_day_empty_layer_payloads_take_guarded_branches() {
        let identity = DirectRunIdentity::new(94, 501, 1, 1)
            .expect("valid selector characterization identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("selector frame");
        frame.laned_active = Some(Box::new(laned_active::DirectLanedActiveConfig {
            lanes: vec![laned_active::DirectLanedActiveLaneConfig {
                slplen_m: 10.0,
                width_m: 10.0,
                mean_gradient: 0.01,
                skin_friction_coefficient_ko: 500.0,
                form_drag_coefficient: 0.0,
                roughness_element_height_m: 0.0,
                roughness_concentration: 0.0,
                vegetation_drag_coefficient: 0.0,
                canopy_height_m: None,
            }],
            mesh_policy: laned_active::DirectLanedActiveMeshPolicy::FixedCells { cells: 10 },
            max_dt_s: 300.0,
            trace_enabled: false,
            trace_detail_filter: None,
            step_trace_enabled: false,
        }));
        assert!(matches!(
            DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly).run_skeleton(&mut frame),
            Err(DirectRuntimeError::DirectKernelGuardFailure {
                phase: "laned_active_selector",
                ..
            })
        ));

        let mut day = day_frame(0, 1);
        day.percolation_inputs = DirectPercolationInputs::neutral();
        day.subsurface_compute_inputs = DirectSubsurfaceComputeInputs::neutral();
        let mut input = calendar_input();
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.layers.clear();
        input.percolation_inputs = Some(percolation);
        let mut subsurface = DirectSubsurfaceComputeInputs::neutral();
        subsurface.layers.clear();
        input.subsurface_compute_inputs = Some(subsurface);
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("first-day empty layers inherit seeded layers");
        assert_eq!(day.percolation_inputs.layers.len(), 1);
        assert_eq!(day.subsurface_compute_inputs.layers.len(), 1);
    }

    #[test]
    fn cqr_publication_layer_inputs_cover_carry_forward_and_cardinality_guards() {
        let mut day = day_frame(1, 2);
        day.percolation_inputs = DirectPercolationInputs::neutral();
        day.subsurface_compute_inputs = DirectSubsurfaceComputeInputs::neutral();
        day.water.soil_water_m = 0.25;

        let mut input = calendar_input();
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.layers.clear();
        input.percolation_inputs = Some(percolation);
        let mut subsurface = DirectSubsurfaceComputeInputs::neutral();
        subsurface.layers.clear();
        input.subsurface_compute_inputs = Some(subsurface);
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("empty later-day layer payloads carry forward");
        assert_eq!(day.percolation_inputs.layers.len(), 1);
        assert!((day.percolation_inputs.soil_water_initial_m - 0.25).abs() < f64::EPSILON);
        assert_eq!(day.subsurface_compute_inputs.layers.len(), 1);

        let mut bad_percolation = DirectPercolationInputs::neutral();
        bad_percolation
            .layers
            .push(DirectSubsurfaceLayerState::neutral());
        input.percolation_inputs = Some(bad_percolation);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_percolation_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.percolation_layers"
            })
        ));

        let mut bad_subsurface = DirectSubsurfaceComputeInputs::neutral();
        bad_subsurface
            .layers
            .push(DirectSubsurfaceLayerInputs::neutral());
        input.subsurface_compute_inputs = Some(bad_subsurface);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_subsurface_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.subsurface_layers"
            })
        ));
    }

    fn erosion_publisher_fixture() -> (DirectRunFrame, DirectDayFrame) {
        let identity =
            DirectRunIdentity::new(92, 501, 2, 1).expect("valid erosion publisher identity");
        let frame = DirectRunFrame::skeleton(identity).expect("erosion publisher frame");
        let mut day = DirectDayFrame::seed(identity, 0, 0).expect("erosion publisher day");
        day.erosion_inputs.wave1_operand_seed.enabled = true;
        day.erosion_inputs.wave1_operand_seed.efflen_m = 2.0;
        day.erosion_inputs.wave1_operand_seed.field_width_m = 4.0;
        day.wave1_hourly_plan
            .push((0, DirectWave1ContinuityInputs::zero()));
        (frame, day)
    }

    #[test]
    fn cqr_erosion_inflow_publisher_covers_errors_and_downstream_publication() {
        let (mut frame, mut day) = erosion_publisher_fixture();
        let mut inactive = day.clone();
        inactive.erosion_inputs.wave1_operand_seed.enabled = false;
        assert!(
            !DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &inactive)
                .expect("inactive erosion lane")
        );
        let downstream_lane_id = frame.lanes[0].downstream_lane_id;
        frame.lanes[0].downstream_lane_id = 0;
        assert!(
            !DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
                .expect("terminal erosion lane")
        );
        frame.lanes[0].downstream_lane_id = downstream_lane_id;
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher peak-runoff producer"
            })
        ));
        day.peak_runoff_shadow_projection = Some(DirectPeakRunoffShadowProjection {
            lane_index: 0,
            day_index: 0,
            q_runoff_m: 0.024,
            peak_runoff_rate_m_s: 1.0,
            runoff_duration_s: 3600.0,
            peak_hour_index: Some(0),
            method_branch: 1.0,
            tstar: 0.0,
            qpstar: 0.0,
            vstar: 0.0,
        });
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher continuity state"
            })
        ));
        day.erosion.wave1_continuity = Some(Box::new(DirectWave1ContinuityState::inactive()));
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher hourly sediment surface"
            })
        ));
        day.erosion_downstream_operands
            .publication
            .hourly_sediment_mass_kg = Some([3.6; 24]);
        day.wave1_hourly_weights = [1.0 / 24.0; 24];
        assert!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
                .expect("erosion inflow publication")
        );
        let intake = frame.lanes[1]
            .erosion_inflow_intake
            .as_ref()
            .expect("downstream erosion intake");
        assert!((intake.hourly_qsout_kg_m_s[0] - 0.00025).abs() < f64::EPSILON);
        assert!(intake.exit_fractions.iter().all(|value| value.abs() < f64::EPSILON));

        day.erosion_downstream_operands
            .publication
            .sediment_concentration_kg_m3 = Some([1.0, 1.0, 2.0, 0.0, 0.0]);
        DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
            .expect("positive concentration publication");
        let expected = [0.25, 0.25, 0.5, 0.0, 0.0];
        let actual = frame.lanes[1]
            .erosion_inflow_intake
            .as_ref()
            .expect("updated intake")
            .exit_fractions;
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(actual, expected)| (actual - expected).abs() < f64::EPSILON)
        );

        day.erosion_inputs.wave1_operand_seed.field_width_m = 0.0;
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "erosion.inflow_publisher.geometry"
            })
        ));
    }

    #[test]
    fn cqr_day_execution_failure_preserves_context_and_runoff_diagnostics() {
        let mut day = day_frame(0, 1);
        let ordinary = DirectFrameExecutor::day_execution_failure(
            &day,
            1,
            2,
            &DirectRuntimeError::DirectDomainViolation { field: "ordinary" },
        );
        assert!(matches!(
            ordinary,
            DirectRuntimeError::DirectDayExecutionFailure {
                lane_index: 1,
                day_index: 2,
                ..
            }
        ));

        day.runoff_partition_inputs.liquid_input_m = 0.1;
        day.runoff_partition_inputs.runon_input_m = 0.2;
        day.storage_reconciliation_inputs.precip_input_m = 0.3;
        let detailed = DirectFrameExecutor::day_execution_failure(
            &day,
            0,
            0,
            &DirectRuntimeError::NegativeDirectValue {
                field: "runoff_partition.partition_runoff_m",
            },
        );
        let DirectRuntimeError::DirectDayExecutionFailure { detail, .. } = detailed else {
            panic!("expected wrapped day failure")
        };
        assert!(detail.contains("liquid_input_m=0.1"));
        assert!(detail.contains("runon_input_m=0.2"));
        assert!(detail.contains("storage_precip_input_m=0.3"));
    }

    #[test]
    fn cqr_day_execution_failure_enriches_aggregate_storage_context() {
        let identity =
            DirectRunIdentity::new(93, 501, 1, 1).expect("valid aggregate diagnostic identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("aggregate diagnostic frame");
        frame.lanes[0].area_m2 = 100.0;
        // This skeleton fixture explicitly has no frozen store; bind the
        // required evidence operand from that fixture state rather than
        // weakening the production missing-authority guard.
        let frozen_pre_day_m = frame.lanes[0]
            .winter_column
            .frost
            .frwatc_frozen_water_after_m;
        assert_eq!(frozen_pre_day_m.to_bits(), 0.0_f64.to_bits());
        let mut input = calendar_input();
        input.water_balance_pre_frozen_m = Some(frozen_pre_day_m);
        let mut enriched = false;
        DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
            .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
                &mut frame,
                DirectPublicationRunMetadata {
                    run_name: "cqr_aggregate_diagnostic".to_string(),
                    runtime_selection: "direct".to_string(),
                    output_policy: "test".to_string(),
                },
                |_, _, _| Ok(input.clone()),
                |_, day_frame| {
                    let wrapped = DirectFrameExecutor::day_execution_failure(
                        day_frame,
                        0,
                        0,
                        &DirectRuntimeError::DirectClosureToleranceExceeded {
                            field: "hydrology_projection.aggregate_storage_delta_m",
                        },
                    );
                    let DirectRuntimeError::DirectDayExecutionFailure { detail, .. } = wrapped
                    else {
                        panic!("expected wrapped aggregate diagnostic")
                    };
                    enriched = detail.contains("aggregate_storage_from_layers_m=")
                        && detail.contains("frozen_layer_storage_m=");
                    Ok(())
                },
            )
            .expect("aggregate diagnostic publication stream");
        assert!(enriched);
    }
}

#[cfg(test)]
// Exact comparisons assert custody and branch equivalence, not numerical fit.
#[allow(clippy::float_cmp)]
mod hourly_coupling_tests {
    use super::*;

    fn timed_day(hour: usize) -> DirectDayFrame {
        let mut day = DirectDayFrame::seed(DirectRunIdentity::new(7, 2637, 1, 1).unwrap(), 0, 0).unwrap();
        let layer = DirectSubsurfaceLayerInputs {
            theta_m: 0.0, field_capacity_m: 0.005, upper_limit_m: 0.1,
            conductivity_m_s: 1e-8, depth_m: 0.2, residual_theta: 0.0,
            frozen_depth_m: 0.0, frozen_water_m: 0.0, porosity: 0.5,
            field_capacity_theta: 0.025, coca: 1.0, lateral_conductivity_m_s: 1e-8,
        };
        day.water.soil_water_m = 0.0;
        day.normalization_inputs.storage_initial_m = 0.0;
        day.normalization_inputs.precipitation_m = 0.02;
        day.forcing.precipitation_m = 0.02;
        day.storage_input_inputs.precip_input_handoff_m = Some(0.02);
        day.storage_reconciliation_inputs.closure_tolerance_m = 1e-12;
        day.hydrology_projection_inputs.aggregate_storage_tolerance_m = 1e-12;
        day.liquid_input_inputs.liquid_input_handoff_m = 0.02;
        day.percolation_inputs.soil_water_initial_m = 0.0;
        day.percolation_inputs.layers = vec![DirectSubsurfaceLayerState::from(layer.clone())];
        day.percolation_inputs.lane_substeps = 24;
        day.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Hourly;
        day.percolation_inputs.restrictive_layer_enabled = false;
        day.subsurface_compute_inputs.layers = vec![layer];
        day.subsurface_compute_inputs.lane_substeps = 24;
        day.subsurface_compute_inputs.avg_slope = 0.0;
        day.subsurface_compute_inputs.soil_depth_m = 0.2;
        day.subsurface_compute_inputs.drain_enabled = false;
        day.evapotranspiration_compute_inputs.residue_mass_snapshot_day = Some(0);
        day.evapotranspiration_compute_inputs.et_demand_m = 0.0;
        let start_s = f64::from(u32::try_from(hour).unwrap()) * 3600.0;
        day.infiltration_depression_inputs.producer_inputs = Some(DirectWb14InfiltrationProducerInputs {
            hyetograph: vec![DirectWb14HyetographInterval { start_s, end_s: start_s + 3600.0, intensity_m_s: 0.02 / 3600.0 }],
            hourly_additional_supply_m: [0.0; 24], effective_conductivity_m_s: 1.0,
            matric_potential_m: 0.01, storage_capacity_m: 0.1, depression_storage_capacity_m: 0.0,
        });
        day
    }

    #[test]
    fn hphys0321_real_hourly_consumer_preserves_early_vs_late_ingress() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut early = timed_day(0);
        let mut late = timed_day(23);
        DirectFrameExecutor::run_day_spans_hydrology(&mut early, &mut DirectExecutionCounters::default(), None).unwrap_or_else(|e| panic!("{e:?}; storage={:?}; water={:?}; perc={:?}; et={:?}; sub={:?}",early.storage_reconciliation_inputs,early.water,early.percolation,early.evapotranspiration_compute,early.subsurface_compute));
        DirectFrameExecutor::run_day_spans_hydrology(&mut late, &mut DirectExecutionCounters::default(), None).unwrap();
        // No lateral/ET loss: early ingress permits 24 bottom seepage steps;
        // hour24 ingress permits one. A uniform daily scalar split aliases both.
        assert!((early.percolation.deep_seepage_m - 0.000_864).abs() < 1e-12);
        assert!((late.percolation.deep_seepage_m - 0.000_036).abs() < 1e-12);
        assert!((early.water.soil_water_m + early.percolation.deep_seepage_m - 0.02).abs() < 1e-12);
        assert!((late.water.soil_water_m + late.percolation.deep_seepage_m - 0.02).abs() < 1e-12);
    }
    #[test]
    fn hphys0321_source_bins_close_and_depression_enters_soil_once() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.forcing.precipitation_m = 0.04;
        day.normalization_inputs.precipitation_m = 0.04;
        day.storage_input_inputs.precip_input_handoff_m = Some(0.04);
        day.liquid_input_inputs.liquid_input_handoff_m = 0.04;
        let producer = day.infiltration_depression_inputs.producer_inputs.as_mut().unwrap();
        producer.storage_capacity_m = 0.005;
        producer.depression_storage_capacity_m = 0.003;
        producer.hyetograph.push(DirectWb14HyetographInterval { start_s: 82800.0, end_s: 86400.0, intensity_m_s: 0.02 / 3600.0 });
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut DirectExecutionCounters::default(), None).unwrap();
        let infiltration = day.wb14_hourly_infiltration_m.unwrap();
        let retention = day.wb14_hourly_depression_retention_m.unwrap();
        for h in 0..24 {
            let supplied = if h == 0 || h == 23 { 0.02 } else { 0.0 };
            assert!((supplied - infiltration[h] - retention[h] - day.wb14_hourly_excess_m[h]).abs() < 1e-12);
        }
        assert!((infiltration[0] - 0.005).abs() < 1e-12);
        assert!((retention[0] - 0.003).abs() < 1e-12);
        assert_eq!(infiltration[23], 0.0);
        assert_eq!(retention[23], 0.0);
        assert!((day.water.soil_water_m + day.deep_seepage.deep_seepage_m - 0.008).abs() < 1e-12);
        assert!((day.water.runoff_m - 0.032).abs() < 1e-12);
    }

    #[test]
    fn hphys0321_daily_regime_remains_a_single_pass() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(23);
        day.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        day.percolation_inputs.lane_substeps = 1;
        day.subsurface_compute_inputs.lane_substeps = 1;
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut DirectExecutionCounters::default(), None).unwrap();
        let exponent = -2.655 / (0.005_f64 / 0.1).log10();
        let expected = 86400.0 * 1e-8 * (0.02_f64 / 0.1).powf(exponent).max(0.002);
        assert!((day.percolation.deep_seepage_m - expected).abs() < 1e-12);
        assert!((day.water.soil_water_m + expected - 0.02).abs() < 1e-12);
    }

    #[test]
    fn hphys0321_hour24_missing_selector_rolls_back_complete_day() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(23);
        let mut top = day.percolation_inputs.layers[0].clone();
        top.field_capacity_m = 0.0;
        top.conductivity_m_s = 1.0;
        let mut lower = top.clone();
        lower.theta_m = 0.00599;
        lower.field_capacity_m = 0.01;
        lower.upper_limit_m = 0.01;
        lower.frozen_water_m = 0.004;
        day.percolation_inputs.layers = vec![top, lower];
        day.percolation_inputs.soil_water_initial_m = 0.00599;
        day.water.soil_water_m = 0.00599;
        day.normalization_inputs.storage_initial_m = 0.00599;
        day.percolation_inputs.restrictive_layer_enabled = true;
        day.percolation_inputs.restrictive_layer_conductivity_m_s = 0.0;
        day.percolation_inputs.restrictive_layer_thickness_m = 0.2;
        day.subsurface_compute_inputs.layers = day.percolation_inputs.layers.iter().map(|l| DirectSubsurfaceLayerInputs {
            theta_m: l.theta_m, field_capacity_m: l.field_capacity_m, upper_limit_m: l.upper_limit_m,
            conductivity_m_s: l.conductivity_m_s, depth_m: l.depth_m, residual_theta: l.residual_theta,
            frozen_depth_m: l.frozen_depth_m, frozen_water_m: l.frozen_water_m, porosity: l.porosity,
            field_capacity_theta: l.field_capacity_theta, coca: l.coca, lateral_conductivity_m_s: l.lateral_conductivity_m_s,
        }).collect();
        day.subsurface_compute_inputs.soil_depth_m = 0.4;
        day.hydrology_projection_inputs.frozen_soil_water_m = 0.004;
        let before = day.clone();
        let mut counters = DirectExecutionCounters::default();
        let before_counters = counters;
        let audit_before = direct_runtime_audit_snapshot();
        let trace_path = std::env::var_os("OPENWEPP_R7H_SUBSURFACE_SATURATION_TRACE_PATH").map(std::path::PathBuf::from);
        let trace_before = trace_path.as_ref().and_then(|path| std::fs::read(path).ok());
        let result = DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None);
        assert!(matches!(result, Err(DirectRuntimeError::MissingDirectUpstream { upstream: "baseline fin selector" })), "{result:?}");
        assert_eq!(day, before);
        assert_eq!(counters, before_counters);
        assert_eq!(direct_runtime_audit_snapshot(), audit_before);
        if let Some(path) = &trace_path { assert_eq!(std::fs::read(path).ok(), trace_before); }
        let mut inactive = before.clone();
        inactive.evapotranspiration_compute_inputs.baseline_fin = Some(crate::direct_runtime::DirectBaselineFin::diagnostic(0.0));
        DirectFrameExecutor::run_day_spans_hydrology(&mut inactive, &mut counters, None).unwrap();
        let mut active = before;
        active.evapotranspiration_compute_inputs.baseline_fin = Some(crate::direct_runtime::DirectBaselineFin::diagnostic(2e-6));
        DirectFrameExecutor::run_day_spans_hydrology(&mut active, &mut DirectExecutionCounters::default(), None).unwrap();
        assert!(inactive.subsurface_compute.layer_state_after[1].theta_m > 0.006);
        assert!((active.subsurface_compute.layer_state_after[1].theta_m - 0.006).abs() < 1e-12);
        for candidate in [&inactive, &active] {
            assert!((candidate.water.soil_water_m - 0.02599).abs() < 1e-12);
        }
    }

    #[test]
    fn hphys0321_manual_wetting_includes_retention() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        let producer = day.infiltration_depression_inputs.producer_inputs.as_mut().unwrap();
        producer.storage_capacity_m = 0.005;
        producer.depression_storage_capacity_m = 0.003;
        day.run_r4k_infiltration_depression_span().unwrap();
        assert!((day.evapotranspiration_compute_inputs.same_pass_infiltration_m - 0.008).abs() < 1e-12);
        day.infiltration_depression_inputs.producer_inputs = None;
        day.run_r4k_infiltration_depression_span().unwrap();
        assert!(day.wb14_hourly_infiltration_m.is_none());
        assert!(day.wb14_hourly_depression_retention_m.is_none());
    }

    #[test]
    fn hphys0321_cross_hour_infiltration_matches_explicit_segments() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut whole = timed_day(0);
        let producer = whole.infiltration_depression_inputs.producer_inputs.as_mut().unwrap();
        producer.effective_conductivity_m_s = 1e-6;
        producer.matric_potential_m = 0.02;
        producer.hyetograph = vec![DirectWb14HyetographInterval { start_s: 1800.0, end_s: 5400.0, intensity_m_s: 0.02 / 3600.0 }];
        let mut split = whole.clone();
        split.infiltration_depression_inputs.producer_inputs.as_mut().unwrap().hyetograph = vec![
            DirectWb14HyetographInterval { start_s: 1800.0, end_s: 3600.0, intensity_m_s: 0.02 / 3600.0 },
            DirectWb14HyetographInterval { start_s: 3600.0, end_s: 5400.0, intensity_m_s: 0.02 / 3600.0 },
        ];
        whole.run_r4k_infiltration_depression_span().unwrap();
        split.run_r4k_infiltration_depression_span().unwrap();
        assert_eq!(whole.wb14_hourly_infiltration_m, split.wb14_hourly_infiltration_m);
        assert_eq!(whole.wb14_hourly_excess_m, split.wb14_hourly_excess_m);
    }

    #[test]
    fn hphys0321_daily_mofe_bins_do_not_select_hourly_cadence() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut early = timed_day(0);
        early.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        early.subsurface_compute_inputs.mofe_hourly_carry_arrays_enabled = true;
        let mut late = timed_day(23);
        late.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        late.subsurface_compute_inputs.mofe_hourly_carry_arrays_enabled = true;
        DirectFrameExecutor::run_day_spans_hydrology(&mut early, &mut DirectExecutionCounters::default(), None).unwrap();
        DirectFrameExecutor::run_day_spans_hydrology(&mut late, &mut DirectExecutionCounters::default(), None).unwrap();
        assert_eq!(early.percolation.deep_seepage_m, late.percolation.deep_seepage_m);
        assert_eq!(early.water.soil_water_m, late.water.soil_water_m);
    }

    #[test]
    fn hphys0321_shared_layer_basis_mismatch_is_transactional() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.subsurface_compute_inputs.layers[0].residual_theta = 0.01;
        let before = day.clone();
        let result = DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut DirectExecutionCounters::default(), None);
        assert!(matches!(result, Err(DirectRuntimeError::DirectDomainViolation { field: "hourly_hydrology.layer_parameter_identity" })), "{result:?}");
        assert_eq!(day, before);
    }

    #[test]
    fn hphys0321_single_ofe_hourly_saturation_is_source_timed() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.percolation_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.layers[0].upper_limit_m = 0.01;
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut DirectExecutionCounters::default(), None).unwrap();
        let saturation = day.subsurface_compute.hourly_saturation_carry_m;
        assert!((saturation[0] - 0.009_964).abs() < 1e-12);
        assert!(saturation[1..].iter().all(|s| *s == 0.0));
        assert!((day.water.runoff_m - saturation[0]).abs() < 1e-12);
        assert!((day.water.soil_water_m + day.water.runoff_m + day.deep_seepage.deep_seepage_m - 0.02).abs() < 1e-12);
    }

    #[test]
    fn hphys0321_diagnostic_trace_transaction_discards_failure() {
        let path = std::env::temp_dir().join(format!("openwepp-hphys0321-trace-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        {
            let _candidate = HydrologyDiagnosticsGuard::begin().unwrap();
            append_direct_trace(&path, "failed candidate\n");
            assert!(!path.exists());
        }
        assert!(!path.exists());
        let candidate = HydrologyDiagnosticsGuard::begin().unwrap();
        append_direct_trace(&path, "successful hydrology\n");
        candidate.commit();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "successful hydrology\n");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn hphys0321_interleaved_reports_reconstruct_storage() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.percolation_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.avg_slope = 0.05;
        day.evapotranspiration_compute_inputs.et_demand_m = 0.001;
        DirectFrameExecutor::run_day_spans(&mut day, &mut DirectExecutionCounters::default(), None).unwrap();
        let p = &day.percolation;
        let u = &day.subsurface_compute;
        let before_et = p.interleaved_ledger.unwrap();
        let after_tail = u.interleaved_ledger.unwrap();
        assert_eq!(before_et.completed_tail_hours, 23);
        assert_eq!(after_tail.completed_tail_hours, 24);
        assert_eq!(before_et.soil_evaporation_m, 0.0);
        assert!(after_tail.soil_evaporation_m > 0.0);
        for (initial, final_storage, ledger) in [(p.soil_water_before_m, p.soil_water_after_m, before_et), (u.soil_water_before_m, u.soil_water_after_m, after_tail)] {
            let reconstructed = initial + ledger.infiltration_m + ledger.depression_retention_m
                + ledger.surface_storage_return_m + ledger.frost_local_projection_m
                - ledger.deep_seepage_m - ledger.soil_evaporation_m - ledger.tile_drainage_m
                - ledger.lateral_flow_m - ledger.saturation_runoff_m;
            assert!((reconstructed - final_storage).abs() < 1e-14);
        }
        assert_eq!(after_tail.saturation_runoff_m, u.hourly_saturation_carry_m.iter().sum::<f64>());
        assert_eq!(after_tail.lateral_flow_m, u.lateral_layer_withdrawal_m.iter().sum::<f64>());
        assert_eq!(after_tail.deep_seepage_m, p.per_layer_flux_m[0]);
        let raw_final: f64 = u.layer_state_after.iter().map(|l| l.theta_m + l.residual_theta * (l.depth_m-l.frozen_depth_m)).sum();
        assert_eq!(raw_final, u.soil_water_after_m);
        assert_eq!(day.percolation_downstream_operands.interleaved_ledger, Some(before_et));
        assert_eq!(day.percolation_shadow_projection.as_ref().unwrap().interleaved_ledger, Some(before_et));
        assert_eq!(day.subsurface_compute_downstream_operands.interleaved_ledger, Some(after_tail));
        assert_eq!(day.subsurface_compute_shadow_projection.as_ref().unwrap().interleaved_ledger, Some(after_tail));
    }

    /// Frozen synthetic cost protocol: one warmup, five batches of 2000 full
    /// day pipelines. External process CPU includes startup and warmup.
    #[test]
    #[ignore = "explicit frozen release cost measurement only"]
    #[allow(clippy::assertions_on_constants)] // Ignored debug test must refuse measurement at runtime.
    fn hphys0321_fixed_release_cost() {
        assert!(!cfg!(debug_assertions), "release build required");
        let fixture = timed_day(0);
        let run = || {
            let mut day = fixture.clone();
            DirectFrameExecutor::run_day_spans(&mut day, &mut DirectExecutionCounters::default(), None).unwrap();
            std::hint::black_box(day);
        };
        run();
        for batch in 0..5 {
            let start = std::time::Instant::now();
            for _ in 0..2000 { run(); }
            println!("batch={batch} completed_ofe_days=2000 wall_ns={}", start.elapsed().as_nanos());
        }
    }

    #[test]
    fn hphys0321_consumer_rejects_hourly_mass_moved_between_bins() {
        let _guard = crate::tests::direct_runtime_test_lock().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.run_r4k_infiltration_depression_span().unwrap();
        let infiltration = day.wb14_hourly_infiltration_m.as_mut().unwrap();
        infiltration[0] -= 0.001;
        infiltration[1] += 0.001; // Daily total still closes.
        let result = day.run_hourly_hydrology_span(None);
        assert!(matches!(result, Err(DirectRuntimeError::DirectClosureToleranceExceeded { field: "hourly_hydrology.source_closure_m" })));
    }

}
