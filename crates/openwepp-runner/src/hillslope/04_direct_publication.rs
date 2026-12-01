const DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS: usize = 8192;

#[cfg(test)]
static FORCE_WAT5_CLOSE_FAILURE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
fn force_wat5_close_failure_once() {
    FORCE_WAT5_CLOSE_FAILURE.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn wat5_depth_mm(value_m: f64) -> Result<f64, HillslopeCliError> {
    meters_to_millimeters(value_m).map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
        surface: "outputs.wat_subhourly",
        detail: format!("WAT5 depth conversion failed: {error}"),
    })
}

fn wat5_rate_mm_h(value_m_s: f64) -> Result<f64, HillslopeCliError> {
    ProcessRateMillimetersPerHour::from_meters_per_second(value_m_s)
        .map(ProcessRateMillimetersPerHour::as_millimeters_per_hour)
        .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
            surface: "outputs.wat_subhourly",
            detail: format!("WAT5 rate conversion failed: {error}"),
        })
}

fn wat5_signed_depth_mm(value_m: f64) -> Result<f64, HillslopeCliError> {
    let magnitude_mm = wat5_depth_mm(value_m.abs())?;
    Ok(magnitude_mm.copysign(value_m))
}

struct DirectPublicationStreamingSink {
    summary: DirectPublicationOutputSummary,
    expected_row_count: usize,
    outlet_ofe_id: u32,
    simulation_start_year: Option<i32>,
    wat_writer: Option<HillslopeWatParquetRowGroupWriter>,
    wat_chunk: Vec<HillslopeWatRow>,
    wat_rows_written: usize,
    wat_subhourly_writer: Option<HillslopeWatSubhourlyParquetRowGroupWriter>,
    wat_subhourly_chunk: Vec<HillslopeWatSubhourlyRow>,
    pass_writer: Option<HillslopePassParquetRowGroupWriter>,
    pass_chunk: Vec<HillslopePassRow>,
    pass_projection_rows_written: usize,
    water_balance_writer: Option<BufWriter<fs::File>>,
    water_balance_identity: MofeMiIdentityAccumulator,
}

impl DirectPublicationStreamingSink {
    fn create(
        identity: DirectRunIdentity,
        metadata: DirectPublicationRunMetadata,
        targets: &DirectPublicationStreamingTargets,
    ) -> Result<Self, HillslopeCliError> {
        let expected_row_count =
            identity
                .lane_count
                .checked_mul(identity.day_count)
                .ok_or_else(|| {
                    direct_publication_output_failure(
                        "direct publication expected row count overflow",
                    )
                })?;
        let outlet_ofe_id = u32::try_from(identity.lane_count).map_err(|_| {
            direct_publication_output_failure(format!(
                "direct publication lane count out of u32 range: {}",
                identity.lane_count
            ))
        })?;
        let wat_writer = targets
            .wat
            .as_deref()
            .map(|path| {
                HillslopeWatParquetRowGroupWriter::create(path, InterchangeVersion::default())
                    .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                        surface: "outputs.wat",
                        detail: error.to_string(),
                    })
            })
            .transpose()?;
        let pass_writer = targets
            .pass_parquet
            .as_deref()
            .map(|path| {
                HillslopePassParquetRowGroupWriter::create(path, InterchangeVersion::default())
                    .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                        surface: "outputs.pass_parquet",
                        detail: error.to_string(),
                    })
            })
            .transpose()?;
        let wat_subhourly_writer = targets
            .wat_subhourly
            .as_deref()
            .map(|path| {
                HillslopeWatSubhourlyParquetRowGroupWriter::create(path).map_err(|error| {
                    HillslopeCliError::RuntimeSurfaceFailure {
                        surface: "outputs.wat_subhourly",
                        detail: error.to_string(),
                    }
                })
            })
            .transpose()?;
        let water_balance_writer = targets.water_balance_provenance_jsonl.as_deref().map(|path| {
            fs::File::create(path).map(BufWriter::new).map_err(|source| HillslopeCliError::Io {
                path: path.to_path_buf(), source,
            })
        }).transpose()?;
        Ok(Self {
            summary: DirectPublicationOutputSummary::new(identity, metadata),
            expected_row_count,
            outlet_ofe_id,
            simulation_start_year: None,
            wat_writer,
            wat_chunk: Vec::with_capacity(DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS),
            wat_rows_written: 0,
            wat_subhourly_writer,
            wat_subhourly_chunk: Vec::with_capacity(DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS),
            pass_writer,
            pass_chunk: Vec::with_capacity(DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS),
            pass_projection_rows_written: 0,
            water_balance_writer,
            water_balance_identity: MofeMiIdentityAccumulator::new(identity.lane_count)?,
        })
    }

    fn observe_row(
        &mut self,
        row: &DirectPublicationDayRow,
    ) -> Result<(), HillslopeCliError> {
        require_direct_publication_output_family_authority_row(row)?;
        // MOFEFID-B02 (INV-RUNOFFPART-032): guard EVERY streamed production row
        // (not just the summary sample rows) before it becomes a WAT row, so a
        // middle row cannot bypass the QOFE == Q publication boundary.
        validate_publication_qofe_equals_q(row)?;
        let simulation_start_year = *self
            .simulation_start_year
            .get_or_insert(row.calendar.year);
        self.summary.observe(row)?;
        let operands = MofeMiDayOperands::from_publication_row(row, self.outlet_ofe_id);
        self.water_balance_identity.observe(operands)?;
        if let Some(writer) = self.water_balance_writer.as_mut() {
            write_water_balance_jsonl_row(writer, row)?;
        }
        if self.wat_writer.is_some() {
            let wat_row =
                build_hillslope_wat_row_from_direct_publication(row, simulation_start_year)?;
            self.wat_chunk.push(wat_row);
            if self.wat_chunk.len() >= DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS {
                self.flush_wat_chunk()?;
            }
        }
        if self.pass_writer.is_some() && row.ofe_id == self.outlet_ofe_id {
            let pass_row =
                build_hillslope_pass_row_from_direct_publication(row, simulation_start_year)?;
            self.pass_chunk.push(pass_row);
            if self.pass_chunk.len() >= DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS {
                self.flush_pass_chunk()?;
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Result<DirectPublicationStreamResult, HillslopeCliError> {
        self.summary.validate_complete(self.expected_row_count)?;
        self.flush_wat_chunk()?;
        self.flush_pass_chunk()?;
        self.flush_wat_subhourly_chunk()?;
        self.water_balance_identity.finish_day()?;
        let (transfer_max, per_element_max, cancellation_max, hillslope_max) = self.water_balance_identity.maxima();
        self.summary.transfer_identity_max_abs_mm = transfer_max;
        self.summary.per_element_identity_max_abs_mm = per_element_max;
        self.summary.aggregate_transfer_cancellation_max_abs_mm = cancellation_max;
        self.summary.hillslope_total_identity_max_abs_mm = hillslope_max;
        if let Some(mut writer) = self.water_balance_writer.take() {
            writer.flush().map_err(|source| HillslopeCliError::RuntimeSurfaceFailure {
                surface: "water_balance_provenance", detail: source.to_string(),
            })?;
        }
        let wat_rows_written = self
            .wat_writer
            .take()
            .map(|writer| {
                writer.close().map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                    surface: "outputs.wat",
                    detail: error.to_string(),
                })
            })
            .transpose()?
            .map(|summary| summary.rows_written);
        let pass_projection_rows_written = self
            .pass_writer
            .take()
            .map(|writer| {
                writer.close().map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                    surface: "outputs.pass_parquet",
                    detail: error.to_string(),
                })
            })
            .transpose()?
            .map(|summary| summary.rows_written);
        #[cfg(test)]
        if self.wat_subhourly_writer.is_some()
            && FORCE_WAT5_CLOSE_FAILURE.swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            return Err(HillslopeCliError::RuntimeSurfaceFailure {
                surface: "outputs.wat_subhourly",
                detail: "forced WAT5 close failure for output-transaction regression".to_string(),
            });
        }
        self.wat_subhourly_writer
            .take()
            .map(|writer| {
                writer.close().map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                    surface: "outputs.wat_subhourly",
                    detail: error.to_string(),
                })
            })
            .transpose()?;
        Ok(DirectPublicationStreamResult {
            summary: self.summary,
            wat_rows_written,
            pass_projection_rows_written,
        })
    }

    fn flush_wat_chunk(&mut self) -> Result<(), HillslopeCliError> {
        if self.wat_chunk.is_empty() {
            return Ok(());
        }
        let writer = self.wat_writer.as_mut().ok_or_else(|| {
            direct_publication_output_failure("direct WAT chunk exists without a WAT writer")
        })?;
        writer
            .write_rows(&self.wat_chunk)
            .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                surface: "outputs.wat",
                detail: error.to_string(),
            })?;
        self.wat_rows_written =
            self.wat_rows_written
                .checked_add(self.wat_chunk.len())
                .ok_or_else(|| {
                    direct_publication_output_failure("direct WAT row count overflow")
                })?;
        self.wat_chunk.clear();
        Ok(())
    }

    fn flush_pass_chunk(&mut self) -> Result<(), HillslopeCliError> {
        if self.pass_chunk.is_empty() {
            return Ok(());
        }
        let writer = self.pass_writer.as_mut().ok_or_else(|| {
            direct_publication_output_failure("direct PASS chunk exists without a PASS writer")
        })?;
        writer
            .write_rows(&self.pass_chunk)
            .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                surface: "outputs.pass_parquet",
                detail: error.to_string(),
            })?;
        self.pass_projection_rows_written = self
            .pass_projection_rows_written
            .checked_add(self.pass_chunk.len())
            .ok_or_else(|| direct_publication_output_failure("direct PASS row count overflow"))?;
        self.pass_chunk.clear();
        Ok(())
    }

    fn observe_subhourly_generation(
        &mut self,
        row: &DirectPublicationDayRow,
        day_frame: &DirectDayFrame,
    ) -> Result<(), HillslopeCliError> {
        if self.wat_subhourly_writer.is_none() {
            return Ok(());
        }
        let event = day_frame.wat5_subhourly_generation.as_ref().ok_or_else(|| {
            direct_publication_output_failure(
                "outputs.wat_subhourly requested without a runtime WAT5 ledger",
            )
        })?;
        let ofe_id = i32::try_from(row.ofe_id)
            .map_err(|_| direct_publication_output_failure("WAT5 OFE identity exceeds i32"))?;
        let event_ordinal = i32::try_from(event.event_ordinal)
            .map_err(|_| direct_publication_output_failure("WAT5 event ordinal exceeds i32"))?;
        for interval in &event.intervals {
            let hour_index = i32::try_from(interval.hour_index)
                .map_err(|_| direct_publication_output_failure("WAT5 hour index exceeds i32"))?;
            let subinterval_index = i32::try_from(interval.subinterval_index).map_err(|_| {
                direct_publication_output_failure("WAT5 subinterval index exceeds i32")
            })?;
            self.wat_subhourly_chunk.push(HillslopeWatSubhourlyRow {
                wepp_id: DIRECT_WAT_WEPP_ID,
                ofe_id,
                year: row.calendar.year,
                sim_day_index: row.sim_day_index,
                julian: i32::from(row.calendar.julian_day),
                event_ordinal,
                hour_index,
                subinterval_index,
                interval_start_s: interval.interval_start_s,
                interval_duration_s: interval.interval_duration_s,
                rainfall_depth_mm: wat5_depth_mm(interval.rainfall_depth_m)?,
                additional_supply_depth_mm: wat5_depth_mm(
                    interval.additional_supply_depth_m,
                )?,
                raw_green_ampt_infiltration_depth_mm: wat5_depth_mm(
                    interval.raw_green_ampt_infiltration_depth_m,
                )?,
                depression_storage_retention_depth_mm: wat5_depth_mm(
                    interval.depression_storage_retention_depth_m,
                )?,
                raw_wb14_post_depression_generation_depth_mm: wat5_depth_mm(
                    interval.raw_wb14_post_depression_generation_depth_m,
                )?,
                closed_wb14_generation_depth_mm: wat5_depth_mm(
                    interval.closed_wb14_generation_depth_m,
                )?,
                saturation_return_depth_mm: wat5_depth_mm(
                    interval.saturation_return_depth_m,
                )?,
                closing_surface_generation_depth_mm: wat5_depth_mm(
                    interval.closing_surface_generation_depth_m,
                )?,
                closing_surface_generation_intensity_mm_h: wat5_rate_mm_h(
                    interval.closing_surface_generation_intensity_m_s,
                )?,
                hourly_authoritative_runoff_depth_mm: wat5_depth_mm(
                    interval.hourly_authoritative_runoff_depth_m,
                )?,
                hourly_mean_generation_intensity_mm_h: wat5_rate_mm_h(
                    interval.hourly_mean_generation_intensity_m_s,
                )?,
                hourly_power_equivalent_generation_intensity_mm_h: interval
                    .hourly_power_equivalent_generation_intensity_m_s
                    .map(wat5_rate_mm_h)
                    .transpose()?,
                hourly_power_equivalent_duration_s: interval
                    .hourly_power_equivalent_duration_s,
                power_exponent: interval.power_exponent,
                method_code: interval.method_code.to_string(),
                source_completeness_code: interval.source_completeness_code.to_string(),
                hourly_closure_residual_mm: wat5_signed_depth_mm(
                    interval.hourly_closure_residual_m,
                )?,
            });
            if self.wat_subhourly_chunk.len() >= DIRECT_PUBLICATION_PARQUET_ROW_GROUP_ROWS {
                self.flush_wat_subhourly_chunk()?;
            }
        }
        Ok(())
    }

    fn flush_wat_subhourly_chunk(&mut self) -> Result<(), HillslopeCliError> {
        if self.wat_subhourly_chunk.is_empty() {
            return Ok(());
        }
        let writer = self.wat_subhourly_writer.as_mut().ok_or_else(|| {
            direct_publication_output_failure("WAT5 chunk exists without its writer")
        })?;
        writer
            .write_rows(&self.wat_subhourly_chunk)
            .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
                surface: "outputs.wat_subhourly",
                detail: error.to_string(),
            })?;
        self.wat_subhourly_chunk.clear();
        Ok(())
    }
}

impl DirectPublicationOutputSummary {
    fn new(identity: DirectRunIdentity, metadata: DirectPublicationRunMetadata) -> Self {
        Self {
            identity,
            metadata,
            row_count: 0,
            first_row: None,
            last_row: None,
            hbp_sediment_row: None,
            hbp_event_chain_totals_kg: None,
            hbp_current_day_index: None,
            hbp_current_day_tdet_kg: 0.0,
            hbp_current_day_tdep_kg: 0.0,
            parity_grade_row_seen: false,
            area_by_ofe: BTreeMap::new(),
            sim_day_index_monotonic: true,
            previous_sim_day_index: None,
            upstream_carry_total_mm: 0.0,
            transfer_identity_max_abs_mm: 0.0,
            per_element_identity_max_abs_mm: 0.0,
            aggregate_transfer_cancellation_max_abs_mm: 0.0,
            hillslope_total_identity_max_abs_mm: 0.0,
        }
    }

    fn observe(&mut self, row: &DirectPublicationDayRow) -> Result<(), HillslopeCliError> {
        self.observe_manifest_aggregates(row)?;
        if self.row_count == 0 {
            self.first_row = Some(row.clone());
        }
        // E.3 (2c-3b): the HBP EVENT describes the hillslope EXIT — the
        // candidate is the OUTLET lane's row, carrying CHAIN-AGGREGATED
        // tdet/tdep (the per-day sums across lanes), so the intake closure
        // generalizes to its chain form Σ S_h(exit) = Σ_lanes(tdet − tdep)
        // (per-lane inflows telescope out). Single-OFE degenerates to the
        // row's own totals — byte-identical to the E.2 shape.
        let row_detach_kg = row
            .erosion
            .hbp_total_detachment_kg
            .or(row.erosion.total_detachment_kg)
            .unwrap_or(0.0);
        let row_deposit_kg = row
            .erosion
            .hbp_total_deposition_kg
            .or(row.erosion.total_deposition_kg)
            .unwrap_or(0.0);
        if self.hbp_current_day_index != Some(row.sim_day_index) {
            self.hbp_current_day_index = Some(row.sim_day_index);
            self.hbp_current_day_tdet_kg = 0.0;
            self.hbp_current_day_tdep_kg = 0.0;
        }
        self.hbp_current_day_tdet_kg += row_detach_kg;
        self.hbp_current_day_tdep_kg += row_deposit_kg;
        let outlet_ofe_id = u32::try_from(self.identity.lane_count).map_err(|_| {
            direct_publication_output_failure(format!(
                "direct publication lane count out of u32 range: {}",
                self.identity.lane_count
            ))
        })?;
        // The serialized EVENT is the latest EXPORTING day — a
        // full-deposition day (chain tdet == tdep exactly, the telescoped
        // zero-export case) delivers nothing to the channel and is not a
        // routed event. Minor-0 sediment presence keeps the legacy arm.
        let chain_exported_kg = self.hbp_current_day_tdet_kg - self.hbp_current_day_tdep_kg;
        // Material-export qualification (TOL-SED-005 relative basis): a
        // full-deposition day's chain export is ±1e-13 accumulation dust —
        // `> 0.0` would serialize a numerically-zero-export "event". The
        // day qualifies only when the export is material against its own
        // mass scale.
        let chain_scale_kg = self
            .hbp_current_day_tdet_kg
            .max(self.hbp_current_day_tdep_kg);
        let qualifies = if row.erosion.hourly_runoff_fraction.is_some() {
            chain_exported_kg > 1.0e-9 * chain_scale_kg && chain_exported_kg > 0.0
        } else {
            direct_publication_row_has_hbp_sediment(row)
        };
        if row.ofe_id == outlet_ofe_id && qualifies {
            if std::env::var("OPENWEPP_DEBUG_HBP_CAPTURE").is_ok() {
                eprintln!(
                    "DBG capture: day={} julian={} chain_tdet={:.10} chain_tdep={:.10} exported={:e} minor1={}",
                    row.sim_day_index,
                    row.calendar.julian_day,
                    self.hbp_current_day_tdet_kg,
                    self.hbp_current_day_tdep_kg,
                    chain_exported_kg,
                    row.erosion.hourly_runoff_fraction.is_some()
                );
            }
            self.hbp_sediment_row = Some(row.clone());
            self.hbp_event_chain_totals_kg =
                Some((self.hbp_current_day_tdet_kg, self.hbp_current_day_tdep_kg));
        }
        if !direct_publication_row_lacks_parity_grade_output_producers(row) {
            self.parity_grade_row_seen = true;
        }
        self.last_row = Some(row.clone());
        self.row_count = self.row_count.checked_add(1).ok_or_else(|| {
            direct_publication_output_failure("direct publication summary row count overflow")
        })?;
        Ok(())
    }

    fn observe_manifest_aggregates(
        &mut self,
        row: &DirectPublicationDayRow,
    ) -> Result<(), HillslopeCliError> {
        if !row.area_m2.is_finite() || row.area_m2 <= 0.0 {
            return Err(direct_publication_cutover_blocked(format!(
                "direct publication manifest row area must be finite and > 0.0, observed {}",
                row.area_m2
            )));
        }
        if let Some(existing) = self.area_by_ofe.insert(row.ofe_id, row.area_m2) {
            if existing.to_bits() != row.area_m2.to_bits() {
                return Err(direct_publication_cutover_blocked(format!(
                    "direct publication manifest area changed for OFE {}: first={}, observed={}",
                    row.ofe_id, existing, row.area_m2
                )));
            }
        }
        if self
            .previous_sim_day_index
            .is_some_and(|previous| previous > row.sim_day_index)
        {
            self.sim_day_index_monotonic = false;
        }
        self.previous_sim_day_index = Some(row.sim_day_index);
        let upstream_surface_mm = row.transfer.upstream_surface_mm;
        let upstream_lateral_mm = row.transfer.upstream_lateral_mm;
        if !upstream_surface_mm.is_finite()
            || upstream_surface_mm < 0.0
            || !upstream_lateral_mm.is_finite()
            || upstream_lateral_mm < 0.0
        {
            return Err(direct_publication_cutover_blocked(format!(
                "direct publication manifest carry totals require finite nonnegative transfer operands, observed upstream_surface_mm={} upstream_lateral_mm={} for OFE {} sim day {}",
                upstream_surface_mm, upstream_lateral_mm, row.ofe_id, row.sim_day_index
            )));
        }
        self.upstream_carry_total_mm += upstream_surface_mm + upstream_lateral_mm;
        if !self.upstream_carry_total_mm.is_finite() || self.upstream_carry_total_mm < 0.0 {
            return Err(direct_publication_cutover_blocked(
                "direct publication manifest carry total is invalid",
            ));
        }
        Ok(())
    }

    fn validate_complete(&self, expected_row_count: usize) -> Result<(), HillslopeCliError> {
        if self.row_count != expected_row_count {
            return Err(direct_publication_output_failure(format!(
                "direct publication row count {} does not match expected row count {expected_row_count}",
                self.row_count
            )));
        }
        if self.first_row.is_none() || self.last_row.is_none() {
            return Err(direct_publication_output_failure(
                "direct publication summary requires first and last rows",
            ));
        }
        if self.area_by_ofe.len() != self.identity.lane_count {
            return Err(direct_publication_cutover_blocked(format!(
                "direct publication manifest area lane count mismatch: expected {}, observed {}",
                self.identity.lane_count,
                self.area_by_ofe.len()
            )));
        }
        Ok(())
    }

    fn first_row(&self) -> Result<&DirectPublicationDayRow, HillslopeCliError> {
        self.first_row.as_ref().ok_or_else(|| {
            direct_publication_output_failure("missing first direct publication row")
        })
    }

    fn last_row(&self) -> Result<&DirectPublicationDayRow, HillslopeCliError> {
        self.last_row.as_ref().ok_or_else(|| {
            direct_publication_output_failure("missing last direct publication row")
        })
    }

    fn hbp_sediment_row(&self) -> Option<&DirectPublicationDayRow> {
        self.hbp_sediment_row.as_ref()
    }

    fn publication_area_m2(&self) -> f64 {
        self.area_by_ofe.values().sum()
    }

    fn upstream_carry_total_m(&self) -> f64 {
        self.upstream_carry_total_mm / 1_000.0
    }
}

const MOFE_IDENTITY_TOLERANCE_MM: f64 = 1.0e-11;
const MI_HILLSLOPE_TOTAL_IDENTITY_TOLERANCE_MM: f64 = 1.0e-9;

/// Raw, producer-owned daily operands for the MOFE closure identities.  This
/// deliberately retains no trajectory rows: callers stream one record per
/// OFE/day into the bounded accumulator below.
#[derive(Clone, Copy)]
struct MofeMiDayOperands {
    ofe_id: u32,
    sim_day_index: i32,
    area_m2: f64,
    local_liquid_input_mm: f64,
    frost_net_liquid_delta_mm: f64,
    frozen_water_before_mm: f64,
    frozen_water_after_mm: f64,
    interception_mm: f64,
    ep_mm: f64,
    es_mm: f64,
    er_mm: f64,
    dp_mm: f64,
    tile_mm: f64,
    frost_upper_overflow_mm: f64,
    frost_bottom_drainage_mm: f64,
    evapotranspiration_storage_return_mm: f64,
    outlet_surface_export_mm: f64,
    outlet_lateral_export_mm: f64,
    storage_before_mm: f64,
    storage_after_mm: f64,
    upstream_surface_mm: f64,
    upstream_lateral_mm: f64,
    downstream_surface_mm: f64,
    downstream_lateral_mm: f64,
    downstream_area_m2: Option<f64>,
    upstream_surface_hourly_mm: [f64; 24],
    upstream_lateral_hourly_mm: [f64; 24],
    downstream_surface_hourly_mm: [f64; 24],
    downstream_lateral_hourly_mm: [f64; 24],
    active_router_owned: bool,
    active_soil_release_m3: f64,
    active_solver_injected_m3: f64,
    active_solver_inflow_m3: f64,
    active_solver_outflow_m3: f64,
    active_mesh_storage_delta_m3: f64,
    active_clamp_m3: f64,
}

// Test-only, default-off capture for investigating a failed M-I identity
// check.  It records the exact producer-owned operands immediately before the
// guard, rather than recreating a closure from a published error string.
#[cfg(test)]
std::thread_local! {
    static MOFE_MI_TEST_OPERAND_CAPTURES: std::cell::RefCell<Vec<serde_json::Value>> = const { std::cell::RefCell::new(Vec::new()) };
    static MOFE_MI_TEST_OPERAND_CAPTURE_ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static MOFE_MI_TEST_OPERAND_CAPTURE_MAX_DAY: std::cell::Cell<usize> = const { std::cell::Cell::new(2) };
}

#[cfg(test)]
struct MofeMiTestOperandCaptureGuard;

#[cfg(test)]
impl MofeMiTestOperandCaptureGuard {
    fn enable() -> Self {
        MOFE_MI_TEST_OPERAND_CAPTURE_ENABLED.with(|enabled| {
            assert!(!enabled.replace(true), "M-I test operand capture already enabled");
        });
        Self
    }

    fn capture_through_day(max_day: usize) {
        assert!(max_day >= 2, "M-I capture limit must retain the standard two-day window");
        assert!(
            MOFE_MI_TEST_OPERAND_CAPTURE_ENABLED.with(std::cell::Cell::get),
            "M-I capture limit requires an active scoped capture guard"
        );
        MOFE_MI_TEST_OPERAND_CAPTURE_MAX_DAY.with(|limit| limit.set(max_day));
    }
}

#[cfg(test)]
impl Drop for MofeMiTestOperandCaptureGuard {
    fn drop(&mut self) {
        MOFE_MI_TEST_OPERAND_CAPTURE_ENABLED.with(|enabled| enabled.set(false));
        MOFE_MI_TEST_OPERAND_CAPTURE_MAX_DAY.with(|limit| limit.set(2));
    }
}

#[cfg(test)]
fn reset_mofe_mi_test_operand_captures() {
    MOFE_MI_TEST_OPERAND_CAPTURES.with(|captures| captures.borrow_mut().clear());
}

#[cfg(test)]
fn take_mofe_mi_test_operand_captures() -> Vec<serde_json::Value> {
    MOFE_MI_TEST_OPERAND_CAPTURES.with(|captures| std::mem::take(&mut *captures.borrow_mut()))
}

#[cfg(test)]
fn capture_mofe_mi_test_operands(operands: &MofeMiDayOperands) {
    if !MOFE_MI_TEST_OPERAND_CAPTURE_ENABLED.with(std::cell::Cell::get) {
        return;
    }
    if operands.sim_day_index <= 0
        || usize::try_from(operands.sim_day_index)
            .ok()
            .is_none_or(|day| day > MOFE_MI_TEST_OPERAND_CAPTURE_MAX_DAY.with(std::cell::Cell::get))
    {
        return;
    }
    let mut values = serde_json::Map::new();
    for (name, value) in [
        ("area_m2", operands.area_m2),
        ("local_liquid_input_mm", operands.local_liquid_input_mm),
        ("frost_net_liquid_delta_mm", operands.frost_net_liquid_delta_mm),
        ("frozen_water_before_mm", operands.frozen_water_before_mm),
        ("frozen_water_after_mm", operands.frozen_water_after_mm),
        ("interception_mm", operands.interception_mm),
        ("ep_mm", operands.ep_mm), ("es_mm", operands.es_mm), ("er_mm", operands.er_mm),
        ("dp_mm", operands.dp_mm), ("tile_mm", operands.tile_mm),
        ("frost_upper_overflow_mm", operands.frost_upper_overflow_mm),
        ("frost_bottom_drainage_mm", operands.frost_bottom_drainage_mm),
        ("evapotranspiration_storage_return_mm", operands.evapotranspiration_storage_return_mm),
        ("outlet_surface_export_mm", operands.outlet_surface_export_mm),
        ("outlet_lateral_export_mm", operands.outlet_lateral_export_mm),
        ("storage_before_mm", operands.storage_before_mm),
        ("storage_after_mm", operands.storage_after_mm),
        ("upstream_surface_mm", operands.upstream_surface_mm),
        ("upstream_lateral_mm", operands.upstream_lateral_mm),
        ("downstream_surface_mm", operands.downstream_surface_mm),
        ("downstream_lateral_mm", operands.downstream_lateral_mm),
        ("active_soil_release_m3", operands.active_soil_release_m3),
        ("active_solver_injected_m3", operands.active_solver_injected_m3),
        ("active_solver_inflow_m3", operands.active_solver_inflow_m3),
        ("active_solver_outflow_m3", operands.active_solver_outflow_m3),
        ("active_mesh_storage_delta_m3", operands.active_mesh_storage_delta_m3),
        ("active_clamp_m3", operands.active_clamp_m3),
    ] {
        values.insert(name.to_string(), serde_json::json!(value));
        values.insert(format!("{name}_bits"), serde_json::json!(value.to_bits()));
    }
    values.insert("upstream_surface_hourly_mm".to_string(), serde_json::json!(operands.upstream_surface_hourly_mm));
    values.insert("upstream_lateral_hourly_mm".to_string(), serde_json::json!(operands.upstream_lateral_hourly_mm));
    values.insert("downstream_surface_hourly_mm".to_string(), serde_json::json!(operands.downstream_surface_hourly_mm));
    values.insert("downstream_lateral_hourly_mm".to_string(), serde_json::json!(operands.downstream_lateral_hourly_mm));
    values.insert("ofe_id".to_string(), serde_json::json!(operands.ofe_id));
    values.insert("sim_day_index".to_string(), serde_json::json!(operands.sim_day_index));
    values.insert("downstream_area_m2".to_string(), serde_json::json!(operands.downstream_area_m2));
    values.insert("active_router_owned".to_string(), serde_json::json!(operands.active_router_owned));
    MOFE_MI_TEST_OPERAND_CAPTURES.with(|captures| captures.borrow_mut().push(serde_json::Value::Object(values)));
}

impl MofeMiDayOperands {
    fn from_publication_row(
        row: &DirectPublicationDayRow,
        outlet_ofe_id: u32,
    ) -> Self {
        let evidence = &row.water_balance;
        let incoming_surface_mm = evidence.incoming_surface_hourly_m.iter().sum::<f64>() * evidence.incoming_upstream_area_ratio * 1_000.0;
        let incoming_lateral_mm = evidence.incoming_lateral_hourly_m.iter().sum::<f64>() * evidence.incoming_upstream_area_ratio * 1_000.0;
        let downstream_surface_mm = evidence.outgoing_surface_hourly_m.iter().sum::<f64>() * 1_000.0;
        let downstream_lateral_mm = evidence.outgoing_lateral_hourly_m.iter().sum::<f64>() * 1_000.0;
        Self {
            ofe_id: row.ofe_id,
            sim_day_index: row.sim_day_index,
            area_m2: row.area_m2,
            // RM is liquid input plus interception at this publication seam.
            local_liquid_input_mm: row.liquid_input.rm_mm,
            frost_net_liquid_delta_mm: evidence.frost_net_liquid_delta_m * 1_000.0,
            frozen_water_before_mm: evidence.frost_exchange_frozen_before_m * 1_000.0,
            frozen_water_after_mm: evidence.frost_exchange_frozen_after_m * 1_000.0,
            interception_mm: row.interception.interception_mm,
            ep_mm: row.evaporation.ep_mm,
            es_mm: row.evaporation.es_mm,
            er_mm: row.evaporation.er_mm,
            dp_mm: row.subsurface.dp_mm,
            tile_mm: row.subsurface.tile_mm,
            frost_upper_overflow_mm: evidence.watpdg_m * 1_000.0,
            frost_bottom_drainage_mm: evidence.watbtm_m * 1_000.0,
            evapotranspiration_storage_return_mm: evidence.evapotranspiration_storage_return_m * 1_000.0,
            outlet_surface_export_mm: if row.ofe_id == outlet_ofe_id { evidence.local_surface_export_m * 1_000.0 } else { 0.0 },
            outlet_lateral_export_mm: if row.ofe_id == outlet_ofe_id { evidence.local_lateral_export_m * 1_000.0 } else { 0.0 },
            storage_before_mm: (evidence.storage_pre_liquid_m + evidence.storage_pre_frozen_m) * 1_000.0,
            storage_after_mm: (evidence.storage_post_layers_m + evidence.storage_post_frozen_layers_m) * 1_000.0,
            upstream_surface_mm: incoming_surface_mm,
            upstream_lateral_mm: incoming_lateral_mm,
            downstream_surface_mm,
            downstream_lateral_mm,
            downstream_area_m2: evidence.recipient_area_m2,
            upstream_surface_hourly_mm: evidence.incoming_surface_hourly_m.map(|value| value * evidence.incoming_upstream_area_ratio * 1_000.0),
            upstream_lateral_hourly_mm: evidence.incoming_lateral_hourly_m.map(|value| value * evidence.incoming_upstream_area_ratio * 1_000.0),
            downstream_surface_hourly_mm: evidence.outgoing_surface_hourly_m.map(|value| value * 1_000.0),
            downstream_lateral_hourly_mm: evidence.outgoing_lateral_hourly_m.map(|value| value * 1_000.0),
            active_router_owned: evidence.active_router_owned,
            active_soil_release_m3: evidence.active_soil_release_m3,
            active_solver_injected_m3: evidence.active_solver_injected_m3,
            active_solver_inflow_m3: evidence.active_solver_inflow_m3,
            active_solver_outflow_m3: evidence.active_solver_outflow_m3,
            active_mesh_storage_delta_m3: evidence.active_mesh_storage_delta_m3,
            active_clamp_m3: evidence.active_clamp_m3,
        }
    }
    #[cfg(test)]
    fn missing_storage_before(ofe_id: u32, sim_day_index: i32) -> Self {
        Self { ofe_id, sim_day_index, area_m2: 1.0, local_liquid_input_mm: 0.0, frost_net_liquid_delta_mm: 0.0, frozen_water_before_mm: 0.0, frozen_water_after_mm: 0.0, interception_mm: 0.0, ep_mm: 0.0, es_mm: 0.0, er_mm: 0.0, dp_mm: 0.0, tile_mm: 0.0, frost_upper_overflow_mm: 0.0, frost_bottom_drainage_mm: 0.0, evapotranspiration_storage_return_mm: 0.0, outlet_surface_export_mm: 0.0, outlet_lateral_export_mm: 0.0, storage_before_mm: f64::NAN, storage_after_mm: 0.0, upstream_surface_mm: 0.0, upstream_lateral_mm: 0.0, downstream_surface_mm: 0.0, downstream_lateral_mm: 0.0, downstream_area_m2: None, upstream_surface_hourly_mm: [0.0; 24], upstream_lateral_hourly_mm: [0.0; 24], downstream_surface_hourly_mm: [0.0; 24], downstream_lateral_hourly_mm: [0.0; 24], active_router_owned: false, active_soil_release_m3: 0.0, active_solver_injected_m3: 0.0, active_solver_inflow_m3: 0.0, active_solver_outflow_m3: 0.0, active_mesh_storage_delta_m3: 0.0, active_clamp_m3: 0.0 }
    }

    #[cfg(test)]
    fn nonfinite_local_input(ofe_id: u32, sim_day_index: i32) -> Self {
        let mut operands = Self::missing_storage_before(ofe_id, sim_day_index);
        operands.storage_before_mm = 0.0;
        operands.local_liquid_input_mm = f64::NAN;
        operands
    }

    fn frost_adjustment_mm(self) -> f64 {
        self.frost_net_liquid_delta_mm
            + (self.frozen_water_after_mm - self.frozen_water_before_mm)
            + self.frost_upper_overflow_mm
    }
}

fn write_water_balance_jsonl_row(
    writer: &mut BufWriter<fs::File>,
    row: &DirectPublicationDayRow,
) -> Result<(), HillslopeCliError> {
    let evidence = &row.water_balance;
    let value = serde_json::json!({
        "schema": "openwepp-hillslope-water-balance-provenance-v2",
        "sim_day_index": row.sim_day_index, "ofe_id": row.ofe_id, "area_m2": row.area_m2,
        "recipient_area_m2": evidence.recipient_area_m2,
        "storage_pre_liquid_mm": evidence.storage_pre_liquid_m * 1_000.0,
        "storage_pre_frozen_mm": evidence.storage_pre_frozen_m * 1_000.0,
        "storage_post_layers_mm": evidence.storage_post_layers_m * 1_000.0,
        "storage_post_reconciled_mm": evidence.storage_post_reconciled_m * 1_000.0,
        "storage_post_frozen_mm": evidence.storage_post_frozen_m * 1_000.0,
        "storage_post_frozen_layers_mm": evidence.storage_post_frozen_layers_m * 1_000.0,
        "frost_net_liquid_delta_mm": evidence.frost_net_liquid_delta_m * 1_000.0,
        "frost_exchange_frozen_before_mm": evidence.frost_exchange_frozen_before_m * 1_000.0,
        "frost_exchange_frozen_after_mm": evidence.frost_exchange_frozen_after_m * 1_000.0,
        "watpdg_mm": evidence.watpdg_m * 1_000.0, "watbtm_mm": evidence.watbtm_m * 1_000.0,
        "evapotranspiration_storage_return_mm": evidence.evapotranspiration_storage_return_m * 1_000.0,
        "local_liquid_gross_mm": row.liquid_input.rm_mm,
        "interception_mm": row.interception.interception_mm, "ep_mm": row.evaporation.ep_mm,
        "es_mm": row.evaporation.es_mm, "er_mm": row.evaporation.er_mm, "dp_mm": row.subsurface.dp_mm,
        "tile_mm": row.subsurface.tile_mm,
        "outlet_surface_export_mm": if evidence.recipient_area_m2.is_none() { evidence.local_surface_export_m * 1_000.0 } else { 0.0 },
        "outlet_lateral_export_mm": if evidence.recipient_area_m2.is_none() { evidence.local_lateral_export_m * 1_000.0 } else { 0.0 },
        "incoming_surface_hourly_m_upstream_basis": evidence.incoming_surface_hourly_m,
        "incoming_lateral_hourly_m_upstream_basis": evidence.incoming_lateral_hourly_m,
        "incoming_upstream_area_ratio": evidence.incoming_upstream_area_ratio,
        "outgoing_surface_hourly_m_sender_basis": evidence.outgoing_surface_hourly_m,
        "outgoing_lateral_hourly_m_sender_basis": evidence.outgoing_lateral_hourly_m,
        "active_router_owned": evidence.active_router_owned,
        "active_soil_release_m3": evidence.active_soil_release_m3,
        "active_solver_injected_m3": evidence.active_solver_injected_m3,
        "active_solver_inflow_m3": evidence.active_solver_inflow_m3,
        "active_solver_outflow_m3": evidence.active_solver_outflow_m3,
        "active_mesh_storage_delta_m3": evidence.active_mesh_storage_delta_m3,
        "active_clamp_m3": evidence.active_clamp_m3,
    });
    serde_json::to_writer(&mut *writer, &value).map_err(|source| HillslopeCliError::RuntimeSurfaceFailure {
        surface: "water_balance_provenance", detail: source.to_string(),
    })?;
    writer.write_all(b"\n").map_err(|source| HillslopeCliError::RuntimeSurfaceFailure {
        surface: "water_balance_provenance", detail: source.to_string(),
    })
}

#[derive(Clone, Copy)]
struct MofeTransferExpectation {
    day: i32,
    recipient_ofe: u32,
    surface_mm: f64,
    lateral_mm: f64,
    surface_hourly_mm: [f64; 24],
    lateral_hourly_mm: [f64; 24],
    active_router_outflow_m3: Option<f64>,
}

struct MofeMiIdentityAccumulator {
    lane_count: usize,
    expected_transfers: Vec<Option<MofeTransferExpectation>>,
    current_day: Option<i32>,
    current_day_area_m2: f64,
    current_day_net_volume_mm_m2: f64,
    current_day_transfer_volume_mm_m2: f64,
    transfer_identity_max_abs_mm: f64,
    per_element_identity_max_abs_mm: f64,
    aggregate_transfer_cancellation_max_abs_mm: f64,
    hillslope_total_identity_max_abs_mm: f64,
}

impl MofeMiIdentityAccumulator {
    fn new(lane_count: usize) -> Result<Self, HillslopeCliError> {
        if lane_count == 0 {
            return Err(mofe_identity_failure("lane count must be nonzero"));
        }
        Ok(Self { lane_count, expected_transfers: vec![None; lane_count], current_day: None, current_day_area_m2: 0.0, current_day_net_volume_mm_m2: 0.0, current_day_transfer_volume_mm_m2: 0.0, transfer_identity_max_abs_mm: 0.0, per_element_identity_max_abs_mm: 0.0, aggregate_transfer_cancellation_max_abs_mm: 0.0, hillslope_total_identity_max_abs_mm: 0.0 })
    }

    fn observe(
        &mut self,
        operands: impl std::borrow::Borrow<MofeMiDayOperands>,
    ) -> Result<(), HillslopeCliError> {
        let operands = operands.borrow();
        #[cfg(test)]
        capture_mofe_mi_test_operands(operands);
        Self::validate_operands(operands)?;
        let ofe_index = usize::try_from(operands.ofe_id).map_err(|_| mofe_identity_failure("OFE identifier overflow"))?;
        if ofe_index == 0 || ofe_index > self.lane_count {
            return Err(mofe_identity_failure("OFE identifier is outside lane cardinality"));
        }
        match self.current_day {
            Some(day) if day == operands.sim_day_index => {}
            Some(_) if operands.ofe_id == 1 => self.finish_day()?,
            Some(_) => return Err(mofe_identity_failure("OFE/day stream is not ordered")),
            None => {}
        }
        if self.current_day.is_none() { self.current_day = Some(operands.sim_day_index); }

        self.observe_incoming_transfer(operands, ofe_index)?;

        let frost_adjustment_mm = operands.frost_adjustment_mm();
        if !frost_adjustment_mm.is_finite() { return Err(mofe_identity_failure("frost adjustment is non-finite")); }
        let storage_delta_mm = operands.storage_after_mm - operands.storage_before_mm;
        if !storage_delta_mm.is_finite() { return Err(mofe_identity_failure("storage delta is non-finite")); }
        let routed_surface_export_mm = if operands.active_router_owned { 0.0 } else { operands.outlet_surface_export_mm };
        let external_out_mm = operands.interception_mm + operands.ep_mm + operands.es_mm + operands.er_mm + operands.dp_mm + operands.tile_mm + operands.frost_upper_overflow_mm + routed_surface_export_mm + operands.outlet_lateral_export_mm;
        if !external_out_mm.is_finite() { return Err(mofe_identity_failure("external output sum is non-finite")); }
        let per_element_residual_mm = operands.local_liquid_input_mm
            + frost_adjustment_mm
            + operands.evapotranspiration_storage_return_mm
            + operands.upstream_surface_mm
            + operands.upstream_lateral_mm
            - external_out_mm
            - operands.downstream_surface_mm
            - operands.downstream_lateral_mm
            - storage_delta_mm;
        let per_element_residual_mm = per_element_residual_mm
            - if operands.active_router_owned {
                operands.active_soil_release_m3 * 1_000.0 / operands.area_m2
            } else {
                0.0
            };
        if !per_element_residual_mm.is_finite() { return Err(mofe_identity_failure("per-element residual is non-finite")); }
        self.per_element_identity_max_abs_mm = self.per_element_identity_max_abs_mm.max(per_element_residual_mm.abs());
        if per_element_residual_mm.abs() > MOFE_IDENTITY_TOLERANCE_MM {
            return Err(mofe_identity_failure(format!(
                "per-element residual exceeds TOL-WATBAL-007: day={} ofe={} residual_mm={per_element_residual_mm} tolerance_mm={MOFE_IDENTITY_TOLERANCE_MM} gross_rm_mm={} interception_mm={} frost_net_mm={} frozen_before_mm={} frozen_after_mm={} watpdg_mm={} et_storage_return_mm={} dp_mm={} incoming_surface_mm={} incoming_lateral_mm={} outgoing_surface_mm={} outgoing_lateral_mm={} storage_before_mm={} storage_after_mm={}",
                operands.sim_day_index, operands.ofe_id, operands.local_liquid_input_mm, operands.interception_mm,
                operands.frost_net_liquid_delta_mm, operands.frozen_water_before_mm, operands.frozen_water_after_mm,
                operands.frost_upper_overflow_mm, operands.evapotranspiration_storage_return_mm, operands.dp_mm, operands.upstream_surface_mm, operands.upstream_lateral_mm,
                operands.downstream_surface_mm, operands.downstream_lateral_mm, operands.storage_before_mm, operands.storage_after_mm
            )));
        }
        let hillslope_net_mm = operands.local_liquid_input_mm
            + frost_adjustment_mm
            + operands.evapotranspiration_storage_return_mm
            - external_out_mm
            - storage_delta_mm;
        self.current_day_net_volume_mm_m2 += hillslope_net_mm * operands.area_m2;
        if operands.active_router_owned {
            self.note_transfer_residual(
                (operands.active_solver_injected_m3
                    + operands.active_solver_inflow_m3
                    + operands.active_clamp_m3
                    - operands.active_solver_outflow_m3
                    - operands.active_mesh_storage_delta_m3)
                    * 1_000.0
                    / operands.area_m2,
            )?;
            let routed_volume_m3 = operands.active_clamp_m3
                - operands.active_mesh_storage_delta_m3
                - if operands.ofe_id == u32::try_from(self.lane_count).map_err(|_| mofe_identity_failure("lane count overflow"))? {
                    operands.active_solver_outflow_m3
                } else {
                    0.0
                };
            self.current_day_net_volume_mm_m2 += routed_volume_m3 * 1_000.0;
            self.note_transfer_residual(
                (operands.active_solver_injected_m3 - operands.active_soil_release_m3)
                    * 1_000.0
                    / operands.area_m2,
            )?;
        }
        self.current_day_area_m2 += operands.area_m2;
        if !self.current_day_net_volume_mm_m2.is_finite() || !self.current_day_area_m2.is_finite() { return Err(mofe_identity_failure("hillslope aggregate overflowed")); }

        if operands.ofe_id < u32::try_from(self.lane_count).map_err(|_| mofe_identity_failure("lane count overflow"))? {
            let recipient_area_m2 = operands.downstream_area_m2.ok_or_else(|| mofe_identity_failure("sender lacks a recipient-area snapshot"))?;
            if !recipient_area_m2.is_finite() || recipient_area_m2 <= 0.0 { return Err(mofe_identity_failure("recipient area snapshot is invalid")); }
            let ratio = operands.area_m2 / recipient_area_m2;
            self.expected_transfers[ofe_index] = Some(MofeTransferExpectation { day: operands.sim_day_index, recipient_ofe: operands.ofe_id + 1, surface_mm: operands.downstream_surface_mm * ratio, lateral_mm: operands.downstream_lateral_mm * ratio, surface_hourly_mm: operands.downstream_surface_hourly_mm.map(|value| value * ratio), lateral_hourly_mm: operands.downstream_lateral_hourly_mm.map(|value| value * ratio), active_router_outflow_m3: operands.active_router_owned.then_some(operands.active_solver_outflow_m3) });
            self.current_day_transfer_volume_mm_m2 += (operands.downstream_surface_mm + operands.downstream_lateral_mm) * operands.area_m2;
        }
        if operands.ofe_id == u32::try_from(self.lane_count).map_err(|_| mofe_identity_failure("lane count overflow"))? { self.finish_day()?; }
        Ok(())
    }

    fn observe_incoming_transfer(
        &mut self,
        operands: &MofeMiDayOperands,
        ofe_index: usize,
    ) -> Result<(), HillslopeCliError> {
        if operands.ofe_id == 1 {
            if operands.upstream_surface_mm != 0.0 || operands.upstream_lateral_mm != 0.0 {
                return Err(mofe_identity_failure("single/upstream-most OFE has nonzero incoming transfer"));
            }
            return Ok(());
        }
        let Some(expected) = self.expected_transfers[ofe_index - 1].take() else {
            return Err(mofe_identity_failure("recipient lacks an adjacent sender transfer"));
        };
        if expected.day != operands.sim_day_index || expected.recipient_ofe != operands.ofe_id {
            return Err(mofe_identity_failure("adjacent transfer day or OFE binding mismatch"));
        }
        self.note_transfer_residual(expected.surface_mm - operands.upstream_surface_mm)?;
        self.note_transfer_residual(expected.lateral_mm - operands.upstream_lateral_mm)?;
        for hour in 0..24 {
            self.note_transfer_residual(expected.surface_hourly_mm[hour] - operands.upstream_surface_hourly_mm[hour])?;
            self.note_transfer_residual(expected.lateral_hourly_mm[hour] - operands.upstream_lateral_hourly_mm[hour])?;
        }
        match (expected.active_router_outflow_m3, operands.active_router_owned) {
            (Some(sender_outflow_m3), true) => self.note_transfer_residual((sender_outflow_m3 - operands.active_solver_inflow_m3) * 1_000.0 / operands.area_m2)?,
            (Some(_), false) | (None, true) => return Err(mofe_identity_failure("active router sender/receiver provenance mode mismatch")),
            (None, false) => {}
        }
        self.current_day_transfer_volume_mm_m2 -= (operands.upstream_surface_mm + operands.upstream_lateral_mm) * operands.area_m2;
        Ok(())
    }

    fn finish_day(&mut self) -> Result<(), HillslopeCliError> {
        if self.current_day.is_none() { return Ok(()); }
        if self.current_day_area_m2 <= 0.0 { return Err(mofe_identity_failure("day has no positive OFE area")); }
        let residual_mm = self.current_day_net_volume_mm_m2 / self.current_day_area_m2;
        if !residual_mm.is_finite() { return Err(mofe_identity_failure("hillslope total residual is non-finite")); }
        self.hillslope_total_identity_max_abs_mm = self.hillslope_total_identity_max_abs_mm.max(residual_mm.abs());
        if residual_mm.abs() > MI_HILLSLOPE_TOTAL_IDENTITY_TOLERANCE_MM { return Err(mofe_identity_failure("hillslope total residual exceeds TOL-WATBAL-008")); }
        self.aggregate_transfer_cancellation_max_abs_mm = self.aggregate_transfer_cancellation_max_abs_mm.max((self.current_day_transfer_volume_mm_m2 / self.current_day_area_m2).abs());
        if self.current_day_transfer_volume_mm_m2.abs() / self.current_day_area_m2 > MOFE_IDENTITY_TOLERANCE_MM { return Err(mofe_identity_failure("aggregate internal-transfer cancellation exceeds TOL-WATBAL-007")); }
        self.current_day = None; self.current_day_area_m2 = 0.0; self.current_day_net_volume_mm_m2 = 0.0; self.current_day_transfer_volume_mm_m2 = 0.0;
        Ok(())
    }

    fn validate_operands(operands: &MofeMiDayOperands) -> Result<(), HillslopeCliError> {
        for (name, value) in [("area", operands.area_m2), ("local liquid", operands.local_liquid_input_mm), ("frost net", operands.frost_net_liquid_delta_mm), ("frozen before", operands.frozen_water_before_mm), ("frozen after", operands.frozen_water_after_mm), ("interception", operands.interception_mm), ("ep", operands.ep_mm), ("es", operands.es_mm), ("er", operands.er_mm), ("dp", operands.dp_mm), ("tile", operands.tile_mm), ("frost upper overflow", operands.frost_upper_overflow_mm), ("frost bottom drainage", operands.frost_bottom_drainage_mm), ("ET storage return", operands.evapotranspiration_storage_return_mm), ("outlet surface", operands.outlet_surface_export_mm), ("outlet lateral", operands.outlet_lateral_export_mm), ("storage before", operands.storage_before_mm), ("storage after", operands.storage_after_mm), ("incoming surface", operands.upstream_surface_mm), ("incoming lateral", operands.upstream_lateral_mm), ("outgoing surface", operands.downstream_surface_mm), ("outgoing lateral", operands.downstream_lateral_mm), ("active soil release", operands.active_soil_release_m3), ("active solver injection", operands.active_solver_injected_m3), ("active solver inflow", operands.active_solver_inflow_m3), ("active solver outflow", operands.active_solver_outflow_m3), ("active mesh storage", operands.active_mesh_storage_delta_m3), ("active clamp", operands.active_clamp_m3)] {
            if !value.is_finite() || (name != "frost net" && value < 0.0) { return Err(mofe_identity_failure(format!("missing or invalid {name} operand"))); }
        }
        if operands.area_m2 <= 0.0 { return Err(mofe_identity_failure("area must be positive")); }
        Ok(())
    }
    fn maxima(&self) -> (f64, f64, f64, f64) {
        (self.transfer_identity_max_abs_mm, self.per_element_identity_max_abs_mm,
         self.aggregate_transfer_cancellation_max_abs_mm, self.hillslope_total_identity_max_abs_mm)
    }
    fn note_transfer_residual(&mut self, residual_mm: f64) -> Result<(), HillslopeCliError> { self.transfer_identity_max_abs_mm = self.transfer_identity_max_abs_mm.max(residual_mm.abs()); if residual_mm.abs() > MOFE_IDENTITY_TOLERANCE_MM { return Err(mofe_identity_failure("adjacent transfer residual exceeds TOL-WATBAL-007")); } Ok(()) }
    #[cfg(test)] fn hillslope_total_identity_max_abs_mm(&self) -> f64 { self.hillslope_total_identity_max_abs_mm }
}

fn mofe_identity_failure(detail: impl Into<String>) -> HillslopeCliError { HillslopeCliError::RuntimeSurfaceFailure { surface: "mofe_identity", detail: detail.into() } }

struct HbpEventSedimentSurfaces {
    sediment_concentration_classes: Vec<f64>,
    particle_flow_fraction: Vec<f64>,
    particle_diameter_m: Vec<f64>,
    hourly_runoff_volume_m3: Option<[f64; 24]>,
    hourly_sediment_mass_kg: Option<[f64; 24]>,
}

fn build_hbp_output_from_direct_publication_summary(
    output_pass: &Path,
    summary: &DirectPublicationOutputSummary,
    inputs: &ParsedHillslopeRunInputs,
) -> Result<Vec<u8>, HillslopeCliError> {
    let latest_row = summary.last_row()?;
    let sediment_row = summary.hbp_sediment_row().unwrap_or(latest_row);
    let nofe = u16::try_from(summary.identity.lane_count).map_err(|_| {
        direct_publication_output_failure(format!(
            "direct publication lane count out of u16 range: {}",
            summary.identity.lane_count
        ))
    })?;
    if nofe == 0 {
        return Err(direct_publication_output_failure(
            "direct publication lane count must be >= 1",
        ));
    }
    // ADR-0036 D2 (SC-INFILE-HBP-001 v0.2.0): a hydrograph-resolved lane
    // (the paired hourly publication surfaces present on the EVENT row)
    // serializes payload minor 1 — npart = 5 per-class arrays, true-m3
    // hourly volumes `V_h = w_h * runvol` (the SAME runvol basis the pass
    // parquet publishes, so `SUM V_h = runvol` closes by construction),
    // hour-integrated sediment mass. WB16 publication already supplies the
    // true volumetric hourly peak for every payload minor, so HBP must not
    // apply another area multiplier.
    let hourly_pair = match (
        sediment_row.erosion.hourly_runoff_fraction,
        sediment_row.erosion.hourly_sediment_mass_kg,
    ) {
        (Some(fractions), Some(sediment)) => Some((fractions, sediment)),
        (None, None) => None,
        _ => {
            return Err(direct_publication_output_failure(
                "erosion hourly publication surfaces must be present as a pair",
            ));
        }
    };

    let surfaces =
        assemble_hbp_event_sediment_surfaces(sediment_row, inputs, hourly_pair.as_ref())?;

    // Codex E.2 round-1 (Medium): a minor-1 EVENT is single-row-sourced —
    // julian day, peak, duration, water volume, sediment totals, and the
    // hourly pair ALL come from the sediment event row, so the serialized
    // payload is internally consistent. Minor-0 lanes keep the legacy
    // latest-row peak/duration pairing byte-stable.
    let event_row = if hourly_pair.is_some() {
        sediment_row
    } else {
        latest_row
    };

    build_schema1_hbp_event_fixture(HbpEventFixtureInput {
        hillslope_id: parse_hillslope_id_from_output_pass_path(output_pass)?,
        nofe,
        calendar_year: event_row.calendar.year,
        julian_day: event_row.calendar.julian_day,
        peak_runoff_m3_s: direct_publication_required_erosion_scalar(
            "runoff.peak_runoff_m3_s",
            event_row.runoff.peak_runoff_m3_s,
        )?,
        duration_seconds: direct_publication_required_erosion_scalar(
            "runoff.runoff_duration_s or erosion.runoff_duration_s",
            event_row
                .runoff
                .runoff_duration_s
                .or(event_row.erosion.runoff_duration_s),
        )?,
        // E.3: a minor-1 EVENT publishes the CHAIN totals (Σ across lanes
        // for the event day) — single-OFE chains degenerate to the row's
        // own values; minor-0 lanes keep the row-sourced legacy shape.
        total_detachment_kg: match (hourly_pair.as_ref(), summary.hbp_event_chain_totals_kg) {
            (Some(_), Some((chain_tdet_kg, _))) => chain_tdet_kg,
            _ => direct_publication_required_erosion_scalar(
                "erosion.hbp_total_detachment_kg or erosion.total_detachment_kg",
                sediment_row
                    .erosion
                    .hbp_total_detachment_kg
                    .or(sediment_row.erosion.total_detachment_kg),
            )?,
        },
        total_deposition_kg: match (hourly_pair.as_ref(), summary.hbp_event_chain_totals_kg) {
            (Some(_), Some((_, chain_tdep_kg))) => chain_tdep_kg,
            _ => direct_publication_required_erosion_scalar(
                "erosion.hbp_total_deposition_kg or erosion.total_deposition_kg",
                sediment_row
                    .erosion
                    .hbp_total_deposition_kg
                    .or(sediment_row.erosion.total_deposition_kg),
            )?,
        },
        baseflow_volume_m3: event_row.subsurface.groundwater_baseflow_m3,
        deep_seepage_volume_m3: event_row.subsurface.groundwater_deep_seepage_m3,
        sediment_concentration_kg_m3: surfaces.sediment_concentration_classes,
        particle_flow_fraction: surfaces.particle_flow_fraction,
        particle_diameter_m: surfaces.particle_diameter_m,
        hourly_runoff_volume_m3: surfaces.hourly_runoff_volume_m3,
        hourly_sediment_mass_kg: surfaces.hourly_sediment_mass_kg,
    })
}

/// ADR-0036 D2 sediment-surface assembly for the HBP EVENT: minor-1 lanes
/// get the npart = 5 arrays and `V_h = w_h * runvol`; minor-0 lanes keep the
/// single-class shape. Peak units are already closed by WB16 publication.
fn assemble_hbp_event_sediment_surfaces(
    sediment_row: &DirectPublicationDayRow,
    inputs: &ParsedHillslopeRunInputs,
    hourly_pair: Option<&([f64; 24], [f64; 24])>,
) -> Result<HbpEventSedimentSurfaces, HillslopeCliError> {
    let (
        sediment_concentration_classes,
        particle_flow_fraction,
        particle_diameter_m,
        hourly_runoff_volume_m3,
        hourly_sediment_mass_kg,
    ) = if let Some((fractions, hourly_sediment)) = hourly_pair.copied() {
        let sedcon = direct_publication_required_sediment_concentration(
            sediment_row.erosion.sediment_concentration_kg_m3,
        )?;
        let sedcon_total: f64 = sedcon.iter().sum();
        let frcflw: Vec<f64> = if sedcon_total > 0.0 {
            sedcon.iter().map(|value| value / sedcon_total).collect()
        } else {
            // Legacy `route.for:158`: no exiting flow-load => zero
            // fractions, never a fabricated composition.
            vec![0.0; sedcon.len()]
        };
        let classes = direct_production_erosion_particle_classes(&inputs.soil)?;
        let runvol_m3 = sediment_row.runoff.runvol_m3;
        if !runvol_m3.is_finite() || runvol_m3 < 0.0 {
            return Err(direct_publication_output_failure(format!(
                "hourly EVENT volume basis runoff.runvol_m3 must be finite and >= 0, \
                 observed {runvol_m3}"
            )));
        }
        let mut hourly_volume = [0.0_f64; 24];
        for (slot, fraction) in hourly_volume.iter_mut().zip(fractions.iter()) {
            *slot = fraction * runvol_m3;
        }
        (
            sedcon.to_vec(),
            frcflw,
            classes.iter().map(|class| class.dia_m).collect(),
            Some(hourly_volume),
            Some(hourly_sediment),
        )
    } else {
        let scalar = sediment_row
            .erosion
            .hbp_sediment_concentration_kg_m3
            .map_or_else(
                || {
                    direct_publication_required_sediment_concentration(
                        sediment_row.erosion.sediment_concentration_kg_m3,
                    )
                    .map(|values| values[0])
                },
                |value| {
                    direct_publication_required_erosion_scalar(
                        "erosion.hbp_sediment_concentration_kg_m3",
                        Some(value),
                    )
                },
            )?;
        (
            vec![scalar],
            vec![1.0],
            vec![HBP_DEFAULT_PARTICLE_DIAMETER_M],
            None,
            None,
        )
    };
    Ok(HbpEventSedimentSurfaces {
        sediment_concentration_classes,
        particle_flow_fraction,
        particle_diameter_m,
        hourly_runoff_volume_m3,
        hourly_sediment_mass_kg,
    })
}

fn build_loss_output_json_from_direct_publication_summary(
    summary: &DirectPublicationOutputSummary,
    ofe_count: usize,
    snow_override_applied: bool,
    frost_wint_red: i32,
) -> Result<String, HillslopeCliError> {
    let first_day = summary.first_row()?;
    let last_day = summary.last_row()?;
    let payload = serde_json::json!({
        "schema": "openwepp-hillslope-loss-v1",
        "run_name": summary.metadata.run_name,
        "first_day_year": first_day.calendar.year,
        "first_day_julian": first_day.calendar.julian_day,
        "last_day_year": last_day.calendar.year,
        "last_day_julian": last_day.calendar.julian_day,
        "precipitation_mm": first_day.climate.precipitation_mm,
        "climate_day_count": summary.identity.day_count,
        "executed_day_count": summary.identity.day_count,
        "ofe_count": ofe_count,
        "snow_override_applied": snow_override_applied,
        "frost_wint_red": frost_wint_red,
    });

    serde_json::to_string_pretty(&payload)
        .map_err(|source| HillslopeCliError::ManifestSerialize { source })
}

fn build_manifest_text_from_direct_publication_summary(
    summary: &DirectPublicationOutputSummary,
) -> Result<String, HillslopeCliError> {
    summary.validate_complete(summary.row_count)?;
    Ok(format!(
        "direct_publication_frame_v1\nrun_name={}\nruntime_selection={}\noutput_policy={}\nrow_count={}\nlane_count={}\nday_count={}\n",
        summary.metadata.run_name,
        summary.metadata.runtime_selection,
        summary.metadata.output_policy,
        summary.row_count,
        summary.identity.lane_count,
        summary.identity.day_count
    ))
}

fn build_direct_publication_artifacts(
    runtime_selection: HillslopeRuntimeSelection,
    inputs: &ParsedHillslopeRunInputs,
    targets: &HillslopeOutputTargets,
    sidecars: &HillslopeSidecarResolution,
    execution: &mut HillslopeClimateExecution,
) -> Result<Option<DirectPublicationArtifacts>, HillslopeCliError> {
    debug_assert_eq!(
        runtime_selection,
        HillslopeRuntimeSelection::DirectProductionExecutor
    );
    let retained = execution.retained_direct_publication.take().ok_or_else(|| {
        direct_production_executor_blocked(
            "direct production executor requires retained direct execution artifacts",
        )
    })?;
    validate_streamed_direct_publication(&retained.execution, &retained.stream)?;
    let summary = retained.stream.summary;
    let hbp_bytes =
        build_hbp_output_from_direct_publication_summary(&targets.output_pass, &summary, inputs)?;
    let loss_text = build_loss_output_json_from_direct_publication_summary(
        &summary,
        inputs.soil.ofes.len(),
        sidecars.snow.sidecar_present,
        sidecars.frost.wint_red,
    )?;
    let manifest_text = build_manifest_text_from_direct_publication_summary(&summary)?;
    let artifacts = DirectPublicationArtifacts {
        execution: retained.execution,
        summary,
        hbp_bytes,
        wat_rows_written: retained.stream.wat_rows_written,
        pass_projection_rows_written: retained.stream.pass_projection_rows_written,
        loss_text,
        manifest_text,
    };
    validate_direct_publication_artifacts(&artifacts)?;
    Ok(Some(artifacts))
}

#[cfg(test)]
fn reduced_wat_mismatch_fields(
    direct_rows: &[HillslopeWatRow],
    compatibility_rows: &[HillslopeWatRow],
) -> Vec<&'static str> {
    let mut mismatches = BTreeSet::new();
    if direct_rows.len() != compatibility_rows.len() {
        mismatches.insert("row_count");
    }
    for (direct, compatibility) in direct_rows.iter().zip(compatibility_rows) {
        collect_wat_identity_mismatch_fields(&mut mismatches, direct, compatibility);
        collect_wat_required_scalar_mismatch_fields(&mut mismatches, direct, compatibility);
        collect_wat_optional_scalar_mismatch_fields(&mut mismatches, direct, compatibility);
    }
    wat_mismatch_field_order()
        .iter()
        .copied()
        .filter(|field| mismatches.contains(field))
        .collect()
}

#[cfg(test)]
fn collect_wat_identity_mismatch_fields(
    mismatches: &mut BTreeSet<&'static str>,
    direct: &HillslopeWatRow,
    compatibility: &HillslopeWatRow,
) {
    insert_mismatch_if(mismatches, "wepp_id", direct.wepp_id != compatibility.wepp_id);
    insert_mismatch_if(mismatches, "ofe_id", direct.ofe_id != compatibility.ofe_id);
    insert_mismatch_if(mismatches, "year", direct.year != compatibility.year);
    insert_mismatch_if(
        mismatches,
        "sim_day_index",
        direct.sim_day_index != compatibility.sim_day_index,
    );
    insert_mismatch_if(mismatches, "julian", direct.julian != compatibility.julian);
    insert_mismatch_if(mismatches, "month", direct.month != compatibility.month);
    insert_mismatch_if(
        mismatches,
        "day_of_month",
        direct.day_of_month != compatibility.day_of_month,
    );
    insert_mismatch_if(
        mismatches,
        "water_year",
        direct.water_year != compatibility.water_year,
    );
    insert_mismatch_if(mismatches, "ofe", direct.ofe != compatibility.ofe);
}

#[cfg(test)]
fn collect_wat_required_scalar_mismatch_fields(
    mismatches: &mut BTreeSet<&'static str>,
    direct: &HillslopeWatRow,
    compatibility: &HillslopeWatRow,
) {
    insert_float_mismatch(mismatches, "P", direct.p, compatibility.p);
    insert_float_mismatch(mismatches, "RM", direct.rm, compatibility.rm);
    insert_float_mismatch(mismatches, "Q", direct.q, compatibility.q);
    insert_float_mismatch(mismatches, "Ep", direct.ep, compatibility.ep);
    insert_float_mismatch(mismatches, "Es", direct.es, compatibility.es);
    insert_float_mismatch(mismatches, "Er", direct.er, compatibility.er);
    insert_float_mismatch(mismatches, "Dp", direct.dp, compatibility.dp);
    insert_float_mismatch(
        mismatches,
        "UpStrmQ",
        direct.up_strm_q,
        compatibility.up_strm_q,
    );
    insert_float_mismatch(mismatches, "SubRIn", direct.sub_r_in, compatibility.sub_r_in);
    insert_float_mismatch(mismatches, "latqcc", direct.latqcc, compatibility.latqcc);
    insert_float_mismatch(
        mismatches,
        "Total-Soil",
        direct.total_soil_water,
        compatibility.total_soil_water,
    );
    insert_float_mismatch(mismatches, "frozwt", direct.frozwt, compatibility.frozwt);
    insert_float_mismatch(mismatches, "frdp", direct.frdp, compatibility.frdp);
    insert_float_mismatch(
        mismatches,
        "Snow-Water",
        direct.snow_water,
        compatibility.snow_water,
    );
    insert_float_mismatch(mismatches, "QOFE", direct.qofe, compatibility.qofe);
    insert_float_mismatch(mismatches, "Tile", direct.tile, compatibility.tile);
    insert_float_mismatch(mismatches, "Irr", direct.irr, compatibility.irr);
    insert_float_mismatch(mismatches, "Area", direct.area, compatibility.area);
}

#[cfg(test)]
fn collect_wat_optional_scalar_mismatch_fields(
    mismatches: &mut BTreeSet<&'static str>,
    direct: &HillslopeWatRow,
    compatibility: &HillslopeWatRow,
) {
    insert_option_float_mismatch(
        mismatches,
        "SoilWaterTotal",
        direct.soil_water_total,
        compatibility.soil_water_total,
    );
    insert_option_float_mismatch(
        mismatches,
        "Snow-Depth",
        direct.snow_depth,
        compatibility.snow_depth,
    );
    insert_option_float_mismatch(
        mismatches,
        "ProfileDepth",
        direct.profile_depth,
        compatibility.profile_depth,
    );
    insert_option_float_mismatch(
        mismatches,
        "ProfilePorosityCap",
        direct.profile_porosity_cap,
        compatibility.profile_porosity_cap,
    );
    insert_option_float_mismatch(
        mismatches,
        "ProfileFCStore",
        direct.profile_fc_store,
        compatibility.profile_fc_store,
    );
    insert_option_float_mismatch(
        mismatches,
        "ProfileWPStore",
        direct.profile_wp_store,
        compatibility.profile_wp_store,
    );
    insert_option_float_mismatch(
        mismatches,
        "Interception",
        direct.interception,
        compatibility.interception,
    );
    insert_option_float_mismatch(
        mismatches,
        "InterceptionStorage",
        direct.interception_storage,
        compatibility.interception_storage,
    );
}

#[cfg(test)]
fn insert_float_mismatch(
    mismatches: &mut BTreeSet<&'static str>,
    field: &'static str,
    direct: f64,
    compatibility: f64,
) {
    insert_mismatch_if(mismatches, field, direct.to_bits() != compatibility.to_bits());
}

#[cfg(test)]
fn insert_option_float_mismatch(
    mismatches: &mut BTreeSet<&'static str>,
    field: &'static str,
    direct: Option<f64>,
    compatibility: Option<f64>,
) {
    insert_mismatch_if(
        mismatches,
        field,
        direct.map(f64::to_bits) != compatibility.map(f64::to_bits),
    );
}

#[cfg(test)]
fn insert_mismatch_if(
    mismatches: &mut BTreeSet<&'static str>,
    field: &'static str,
    is_different: bool,
) {
    if is_different {
        mismatches.insert(field);
    }
}

#[cfg(test)]
fn r6f_wat_direct_process_producer_authority_gap(fields: &[&str]) -> bool {
    let expected = [
        "wepp_id",
        "year",
        "Es",
        "Total-Soil",
        "SoilWaterTotal",
        "ProfileDepth",
        "ProfilePorosityCap",
        "ProfileFCStore",
        "ProfileWPStore",
    ];
    fields.len() == expected.len() && expected.iter().all(|field| fields.contains(field))
}

#[cfg(test)]
fn r6g_wat_direct_et_storage_producer_gap(fields: &[&str]) -> bool {
    let expected = ["Es", "Total-Soil", "SoilWaterTotal"];
    fields.len() == expected.len() && expected.iter().all(|field| fields.contains(field))
}

#[cfg(test)]
fn r6g_wat_pmet_day_state_carry_gap(
    direct_rows: &[HillslopeWatRow],
    compatibility_rows: &[HillslopeWatRow],
    fields: &[&str],
) -> bool {
    if !r6g_wat_direct_et_storage_producer_gap(fields)
        || direct_rows.len() != compatibility_rows.len()
        || direct_rows.len() < 2
    {
        return false;
    }
    if direct_rows.first() != compatibility_rows.first() {
        return false;
    }
    direct_rows
        .iter()
        .zip(compatibility_rows)
        .skip(1)
        .any(|(direct, compatibility)| {
            direct.es.to_bits() != compatibility.es.to_bits()
                && direct.total_soil_water.to_bits() != compatibility.total_soil_water.to_bits()
                && direct.soil_water_total.map(f64::to_bits)
                    != compatibility.soil_water_total.map(f64::to_bits)
        })
}

#[cfg(test)]
fn r6h_wat_pmet_layer_carry_ulp_gap(
    direct_rows: &[HillslopeWatRow],
    compatibility_rows: &[HillslopeWatRow],
    fields: &[&str],
) -> bool {
    if fields.len() != 1
        || fields[0] != "Es"
        || direct_rows.len() != compatibility_rows.len()
        || direct_rows.len() < 2
    {
        return false;
    }
    if direct_rows.first() != compatibility_rows.first() {
        return false;
    }
    let mut found_ulp_mismatch = false;
    for (direct, compatibility) in direct_rows.iter().zip(compatibility_rows).skip(1) {
        if direct.es.to_bits() == compatibility.es.to_bits() {
            continue;
        }
        if (direct.es - compatibility.es).abs() > 1.0e-12 {
            return false;
        }
        found_ulp_mismatch = true;
    }
    found_ulp_mismatch
}

#[cfg(test)]
fn wat_mismatch_field_order() -> &'static [&'static str] {
    &[
        "row_count",
        "wepp_id",
        "ofe_id",
        "year",
        "sim_day_index",
        "julian",
        "month",
        "day_of_month",
        "water_year",
        "ofe",
        "P",
        "RM",
        "Q",
        "Ep",
        "Es",
        "Er",
        "Dp",
        "UpStrmQ",
        "SubRIn",
        "latqcc",
        "Total-Soil",
        "frozwt",
        "frdp",
        "Snow-Water",
        "Snow-Depth",
        "QOFE",
        "Tile",
        "Irr",
        "Area",
        "SoilWaterTotal",
        "ProfileDepth",
        "ProfilePorosityCap",
        "ProfileFCStore",
        "ProfileWPStore",
        "Interception",
        "InterceptionStorage",
    ]
}

fn direct_publication_output_policy(runtime_selection: HillslopeRuntimeSelection) -> &'static str {
    match runtime_selection {
        HillslopeRuntimeSelection::DirectProductionExecutor
        | HillslopeRuntimeSelection::DefaultCandidate => {
            "direct-production-executor/direct-publication-frame"
        }
    }
}

fn direct_publication_expected_row_count(
    identity: &DirectRunIdentity,
) -> Result<usize, HillslopeCliError> {
    identity
        .lane_count
        .checked_mul(identity.day_count)
        .ok_or_else(|| HillslopeCliError::RuntimeSurfaceFailure {
            surface: "direct_publication_frame",
            detail: format!("{SIMOUT_GUARD_ID} direct publication expected row count overflow"),
        })
}

#[cfg(test)]
#[allow(dead_code)]
fn validate_retained_direct_publication_frame(
    publication_frame: &DirectRunPublicationFrame,
) -> Result<(), HillslopeCliError> {
    let expected_row_count = direct_publication_expected_row_count(&publication_frame.identity)?;
    if publication_frame.rows().len() != expected_row_count {
        return Err(HillslopeCliError::RuntimeSurfaceFailure {
            surface: "direct_publication_frame",
            detail: format!(
                "{SIMOUT_GUARD_ID} retained direct publication row count mismatch: expected {expected_row_count}, actual {}",
                publication_frame.rows().len()
            ),
        });
    }
    for row in publication_frame.rows() {
        if row.run_id != publication_frame.identity.run_id
            || row.hillslope_id != publication_frame.identity.hillslope_id
            || row.lane_index >= publication_frame.identity.lane_count
            || row.day_index >= publication_frame.identity.day_count
        {
            return Err(HillslopeCliError::RuntimeSurfaceFailure {
                surface: "direct_publication_frame",
                detail: format!(
                    "{SIMOUT_GUARD_ID} retained direct publication row identity is inconsistent"
                ),
            });
        }
        validate_publication_qofe_equals_q(row)?;
    }
    Ok(())
}

// MOFEFID-B02 (INV-RUNOFFPART-032): QOFE is published as Q on every WB13 row.
// Enforce it at the publication boundary so no producer path (retained or
// streamed) can emit QOFE != Q, independent of how the operands were built.
fn validate_publication_qofe_equals_q(
    row: &DirectPublicationDayRow,
) -> Result<(), HillslopeCliError> {
    if row.runoff.qofe_mm.to_bits() != row.runoff.q_mm.to_bits() {
        return Err(HillslopeCliError::RuntimeSurfaceFailure {
            surface: "direct_publication_frame",
            detail: format!(
                "{SIMOUT_GUARD_ID} INV-RUNOFFPART-032 requires published QOFE == Q, observed QOFE={} Q={}",
                row.runoff.qofe_mm, row.runoff.q_mm
            ),
        });
    }
    Ok(())
}

fn validate_streamed_direct_publication(
    execution: &DirectStreamingPublicationExecution,
    stream: &DirectPublicationStreamResult,
) -> Result<(), HillslopeCliError> {
    let expected_row_count = direct_publication_expected_row_count(&execution.identity)?;
    if execution.row_count != expected_row_count || stream.summary.row_count != expected_row_count {
        return Err(HillslopeCliError::RuntimeSurfaceFailure {
            surface: "direct_publication_frame",
            detail: format!(
                "{SIMOUT_GUARD_ID} streamed direct publication row count mismatch: expected {expected_row_count}, execution {}, summary {}",
                execution.row_count, stream.summary.row_count
            ),
        });
    }
    if execution.identity != stream.summary.identity || execution.metadata != stream.summary.metadata
    {
        return Err(HillslopeCliError::RuntimeSurfaceFailure {
            surface: "direct_publication_frame",
            detail: format!(
                "{SIMOUT_GUARD_ID} streamed direct publication summary identity is inconsistent"
            ),
        });
    }
    for row in [
        stream.summary.first_row.as_ref(),
        stream.summary.last_row.as_ref(),
        stream.summary.hbp_sediment_row.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        if row.run_id != execution.identity.run_id
            || row.hillslope_id != execution.identity.hillslope_id
            || row.lane_index >= execution.identity.lane_count
            || row.day_index >= execution.identity.day_count
        {
            return Err(HillslopeCliError::RuntimeSurfaceFailure {
                surface: "direct_publication_frame",
                detail: format!(
                    "{SIMOUT_GUARD_ID} streamed direct publication row identity is inconsistent"
                ),
            });
        }
        validate_publication_qofe_equals_q(row)?;
    }
    Ok(())
}

include!("direct_publication/day_input_and_helpers.rs");
