//! Native floor-drain WB14 receiver (SC-NATIVEGROUND-001 v9).
//! Preserves the approved segmented WB14 recurrence and hourly caloric pool;
//! It retains an explicit proposal/commit boundary for the Direct caller.

use super::{
    DC01_HOUR_BIN_COUNT, DC01_HOUR_BIN_SECONDS, DirectRuntimeError, DirectWb14HyetographInterval,
    DirectWb14InfiltrationProducerInputs, WB14_INTERVAL_CLOSURE_TOLERANCE_M,
    Wb14ChronologicalLedger, advance_wb14_chronological_segment,
};
#[cfg(test)]
use super::{compute_wb14_infiltration_depression_with_profile, wb14_hourly_local_rainfall_m};
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, LinearRateMetersPerSecond, WaterDepthMeters,
};

const RHO_W: f64 = 1_000.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) provider: String,
    pub(crate) tile: String,
    pub(crate) area: String,
    pub(crate) day: usize,
    pub(crate) receiver_lineage: String,
}
#[derive(Debug, Clone, PartialEq)]
struct Hour {
    binding: Binding,
    index: usize,
    start: ElapsedTimeSeconds,
    end: ElapsedTimeSeconds,
}
#[derive(Debug, Clone, PartialEq)]
struct Receipt {
    id: u64,
    provider: String,
    tile: String,
    area: String,
    day: usize,
    hour: usize,
    start: ElapsedTimeSeconds,
    end: ElapsedTimeSeconds,
    source_lineage: String,
    receiver_lineage: String,
    mass: AreaMass,
    energy: AreaEnergy,
}
#[derive(Debug, Clone, PartialEq)]
struct FixedDay {
    conductivity: LinearRateMetersPerSecond,
    psi: WaterDepthMeters,
    storage: WaterDepthMeters,
    depression: WaterDepthMeters,
}
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeWb14DayOrigin {
    start: ElapsedTimeSeconds,
    end: ElapsedTimeSeconds,
}

impl NativeWb14DayOrigin {
    pub(crate) fn new(
        start: ElapsedTimeSeconds,
        end: ElapsedTimeSeconds,
    ) -> Result<Self, DirectRuntimeError> {
        if (end.as_seconds() - start.as_seconds()).to_bits() != 86_400.0_f64.to_bits() {
            return Err(DirectRuntimeError::NativeWb14Invalid {
                field: "native_wb14.day_origin",
            });
        }
        Ok(Self { start, end })
    }
}
struct State {
    fixed: FixedDay,
    origin: NativeWb14DayOrigin,
    ledger: Wb14ChronologicalLedger,
    depression_remaining: WaterDepthMeters,
    cursor: usize,
    binding: Option<Binding>,
    completed: Vec<Report>,
}
#[derive(Debug, Clone, PartialEq)]
struct Report {
    hour: Hour,
    receipts: Vec<Receipt>,
    pool_mass: AreaMass,
    pool_energy: AreaEnergy,
    source: WaterDepthMeters,
    infiltration: WaterDepthMeters,
    retention: WaterDepthMeters,
    runoff: WaterDepthMeters,
    infiltration_energy: AreaEnergy,
    retention_energy: AreaEnergy,
    runoff_energy: AreaEnergy,
}
struct Candidate {
    state: State,
    report: Report,
}

/// Production-facing owner of the v9 segmented WB14 receiver state.  It is
/// intentionally independent from the day-frame mutation: `propose_hour`
/// returns a replacement owner that the enclosing Direct transaction commits.
pub(crate) struct NativeWb14Receiver {
    state: State,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeWb14HourlyReceipt {
    pub id: u64,
    pub provider: String,
    pub tile: String,
    pub area: String,
    pub day: usize,
    pub hour: usize,
    pub start: ElapsedTimeSeconds,
    pub end: ElapsedTimeSeconds,
    pub source_lineage: String,
    pub receiver_lineage: String,
    pub mass: AreaMass,
    pub energy: AreaEnergy,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeWb14HourProposal {
    pub infiltration: WaterDepthMeters,
    pub retention: WaterDepthMeters,
    pub runoff: WaterDepthMeters,
    pub infiltration_energy: AreaEnergy,
    pub retention_energy: AreaEnergy,
    pub runoff_energy: AreaEnergy,
}

impl NativeWb14Receiver {
    pub(crate) fn new(
        conductivity: LinearRateMetersPerSecond,
        psi: WaterDepthMeters,
        storage: WaterDepthMeters,
        depression: WaterDepthMeters,
        origin: NativeWb14DayOrigin,
    ) -> Result<Self, DirectRuntimeError> {
        State::new_at_origin(
            FixedDay {
                conductivity,
                psi,
                storage,
                depression,
            },
            origin,
        )
        .map(|state| Self { state })
        .map_err(receiver_error)
    }

    pub(crate) fn propose_hour(
        &self,
        binding: Binding,
        hour: usize,
        receipts: Vec<NativeWb14HourlyReceipt>,
    ) -> Result<(Self, NativeWb14HourProposal), DirectRuntimeError> {
        if hour >= DC01_HOUR_BIN_COUNT {
            return Err(DirectRuntimeError::NativeWb14Invalid {
                field: "native_wb14.hour_index",
            });
        }
        let hour = u8::try_from(hour).map_err(|_| DirectRuntimeError::NativeWb14Invalid {
            field: "native_wb14.hour_index",
        })?;
        let next_hour = hour
            .checked_add(1)
            .ok_or(DirectRuntimeError::NativeWb14Invalid {
                field: "native_wb14.hour_end",
            })?;
        let hour_frame = Hour {
            binding: Binding {
                provider: binding.provider,
                tile: binding.tile,
                area: binding.area,
                day: binding.day,
                receiver_lineage: binding.receiver_lineage,
            },
            index: usize::from(hour),
            start: ElapsedTimeSeconds::try_new(
                self.state.origin.start.as_seconds() + f64::from(hour) * DC01_HOUR_BIN_SECONDS,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_wb14.hour_start",
            })?,
            end: ElapsedTimeSeconds::try_new(
                self.state.origin.start.as_seconds() + f64::from(next_hour) * DC01_HOUR_BIN_SECONDS,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_wb14.hour_end",
            })?,
        };
        let receipts = receipts
            .into_iter()
            .map(|receipt| Receipt {
                id: receipt.id,
                provider: receipt.provider,
                tile: receipt.tile,
                area: receipt.area,
                day: receipt.day,
                hour: receipt.hour,
                start: receipt.start,
                end: receipt.end,
                source_lineage: receipt.source_lineage,
                receiver_lineage: receipt.receiver_lineage,
                mass: receipt.mass,
                energy: receipt.energy,
            })
            .collect::<Vec<_>>();
        let candidate = self
            .state
            .propose(hour_frame, &receipts)
            .map_err(receiver_error)?;
        let proposal = NativeWb14HourProposal {
            infiltration: candidate.report.infiltration,
            retention: candidate.report.retention,
            runoff: candidate.report.runoff,
            infiltration_energy: candidate.report.infiltration_energy,
            retention_energy: candidate.report.retention_energy,
            runoff_energy: candidate.report.runoff_energy,
        };
        Ok((
            Self {
                state: candidate.state,
            },
            proposal,
        ))
    }
}

fn receiver_error(error: Error) -> DirectRuntimeError {
    match error {
        Error::Invalid(field) => DirectRuntimeError::NativeWb14Invalid { field },
        Error::Conservation(field) => DirectRuntimeError::NativeWb14Conservation { field },
        Error::Numerical(source) => source,
        Error::NumericalField(field) => DirectRuntimeError::NativeWb14Numerical { field },
    }
}

impl Clone for State {
    fn clone(&self) -> Self {
        Self {
            fixed: self.fixed.clone(),
            origin: self.origin.clone(),
            ledger: Wb14ChronologicalLedger {
                cumulative_infiltration: self.ledger.cumulative_infiltration,
                total_rainfall: self.ledger.total_rainfall,
                hourly_excess: self.ledger.hourly_excess,
                hourly_infiltration: self.ledger.hourly_infiltration,
            },
            depression_remaining: self.depression_remaining,
            cursor: self.cursor,
            binding: self.binding.clone(),
            completed: self.completed.clone(),
        }
    }
}

#[cfg(test)]
fn same_state(left: &State, right: &State) -> bool {
    left.fixed == right.fixed
        && same_f64(
            left.origin.start.as_seconds(),
            right.origin.start.as_seconds(),
        )
        && same_f64(left.origin.end.as_seconds(), right.origin.end.as_seconds())
        && same_f64(
            left.ledger.cumulative_infiltration,
            right.ledger.cumulative_infiltration,
        )
        && same_f64(left.ledger.total_rainfall, right.ledger.total_rainfall)
        && same_f64_array(&left.ledger.hourly_excess, &right.ledger.hourly_excess)
        && same_f64_array(
            &left.ledger.hourly_infiltration,
            &right.ledger.hourly_infiltration,
        )
        && left.depression_remaining == right.depression_remaining
        && left.cursor == right.cursor
        && left.binding == right.binding
        && left.completed == right.completed
}

/// Candidate rollback preserves the exact binary state, including tiny residuals.
fn same_f64(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits()
}

#[cfg(test)]
fn same_f64_array(left: &[f64; DC01_HOUR_BIN_COUNT], right: &[f64; DC01_HOUR_BIN_COUNT]) -> bool {
    left.iter()
        .zip(right)
        .all(|(left, right)| same_f64(*left, *right))
}
#[derive(Debug, Clone, PartialEq)]
enum Error {
    Invalid(&'static str),
    Conservation(&'static str),
    Numerical(DirectRuntimeError),
    NumericalField(&'static str),
}

impl State {
    #[cfg(test)]
    fn new(fixed: FixedDay) -> Result<Self, Error> {
        Self::new_at_origin(
            fixed,
            NativeWb14DayOrigin::new(
                ElapsedTimeSeconds::try_new(0.0)
                    .map_err(|_| Error::Invalid("native_wb14.day_origin"))?,
                ElapsedTimeSeconds::try_new(86_400.0)
                    .map_err(|_| Error::Invalid("native_wb14.day_origin"))?,
            )
            .map_err(|_| Error::Invalid("native_wb14.day_origin"))?,
        )
    }

    fn new_at_origin(fixed: FixedDay, origin: NativeWb14DayOrigin) -> Result<Self, Error> {
        if fixed.conductivity.as_meters_per_second() <= 0.0 {
            return Err(Error::Invalid("native_wb14.conductivity"));
        }
        Ok(Self {
            depression_remaining: fixed.depression,
            fixed,
            origin,
            ledger: Wb14ChronologicalLedger::new(),
            cursor: 0,
            binding: None,
            completed: Vec::new(),
        })
    }

    /// Immutable proposal.  The vector is the actual source receipt pool, not
    /// a scalar receipt masquerading as a pool; this test-gated API has no
    /// commit surface, so the real Direct transaction remains the only future committer.
    fn propose(&self, hour: Hour, receipts: &[Receipt]) -> Result<Candidate, Error> {
        validate_hour(&hour, self)?;
        let (pool_mass, pool_energy) = pool(&hour, receipts)?;
        let source = depth(
            "native_wb14.source_depth",
            finite("native_wb14.source_depth", pool_mass.as_kg_m2() / RHO_W)?,
        )?;
        let mut next = self.clone();
        let before_i = next.ledger.hourly_infiltration[hour.index];
        let before_x = next.ledger.hourly_excess[hour.index];
        if source.as_meters() > 0.0 {
            let input = DirectWb14InfiltrationProducerInputs {
                hyetograph: Vec::new(),
                hourly_additional_supply_m: [0.0; DC01_HOUR_BIN_COUNT],
                effective_conductivity_m_s: next.fixed.conductivity.as_meters_per_second(),
                matric_potential_m: next.fixed.psi.as_meters(),
                storage_capacity_m: next.fixed.storage.as_meters(),
                depression_storage_capacity_m: next.fixed.depression.as_meters(),
            };
            let duration = hour.end.as_seconds() - hour.start.as_seconds();
            let relative_start = f64::from(
                u32::try_from(hour.index).map_err(|_| Error::Invalid("native_wb14.hour_index"))?,
            ) * DC01_HOUR_BIN_SECONDS;
            let interval = DirectWb14HyetographInterval {
                start_s: relative_start,
                end_s: relative_start + duration,
                intensity_m_s: finite("native_wb14.supply_rate", source.as_meters() / duration)?,
            };
            // A qualified captured-ground carrier, not a local-rain hyetograph.
            advance_wb14_chronological_segment(&input, &mut next.ledger, interval, &mut None)
                .map_err(Error::Numerical)?;
        }
        let infiltration = depth(
            "native_wb14.infiltration",
            next.ledger.hourly_infiltration[hour.index] - before_i,
        )?;
        let excess = depth(
            "native_wb14.pre_depression_excess",
            next.ledger.hourly_excess[hour.index] - before_x,
        )?;
        let retention = depth(
            "native_wb14.retention",
            excess
                .as_meters()
                .min(next.depression_remaining.as_meters()),
        )?;
        let runoff = depth(
            "native_wb14.runoff",
            excess.as_meters() - retention.as_meters(),
        )?;
        next.depression_remaining = depth(
            "native_wb14.depression_remaining",
            next.depression_remaining.as_meters() - retention.as_meters(),
        )?;
        next.ledger.hourly_excess[hour.index] = runoff.as_meters();
        let specific = if pool_mass.as_kg_m2() == 0.0 {
            0.0
        } else {
            finite(
                "native_wb14.pool_specific_energy",
                pool_energy.as_j_m2() / pool_mass.as_kg_m2(),
            )?
        };
        let report = Report {
            hour: hour.clone(),
            receipts: receipts.to_vec(),
            pool_mass,
            pool_energy,
            source,
            infiltration,
            retention,
            runoff,
            infiltration_energy: energy(infiltration, specific)?,
            retention_energy: energy(retention, specific)?,
            runoff_energy: energy(runoff, specific)?,
        };
        validate_report(&report)?;
        next.cursor += 1;
        next.binding = Some(hour.binding);
        next.completed.push(report.clone());
        Ok(Candidate {
            state: next,
            report,
        })
    }
}

fn validate_hour(hour: &Hour, state: &State) -> Result<(), Error> {
    if hour.binding.provider.is_empty()
        || hour.binding.tile.is_empty()
        || hour.binding.area.is_empty()
        || hour.binding.receiver_lineage.is_empty()
        || hour.index != state.cursor
        || hour.index >= DC01_HOUR_BIN_COUNT
    {
        return Err(Error::Invalid("native_wb14.hour_identity_or_cursor"));
    }
    let relative =
        f64::from(u32::try_from(hour.index).map_err(|_| Error::Invalid("native_wb14.hour_index"))?)
            * DC01_HOUR_BIN_SECONDS;
    let expected = state.origin.start.as_seconds() + relative;
    if !same_f64(hour.start.as_seconds(), expected)
        || !same_f64(
            hour.end.as_seconds() - hour.start.as_seconds(),
            DC01_HOUR_BIN_SECONDS,
        )
        || hour.end.as_seconds() > state.origin.end.as_seconds()
    {
        return Err(Error::Invalid("native_wb14.hour_interval"));
    }
    if state
        .binding
        .as_ref()
        .is_some_and(|old| old != &hour.binding)
    {
        return Err(Error::Invalid("native_wb14.binding"));
    }
    Ok(())
}
fn pool(hour: &Hour, receipts: &[Receipt]) -> Result<(AreaMass, AreaEnergy), Error> {
    let (mut m, mut h) = (0.0, 0.0);
    // Matching q and receiver plus producer lineage identify a receipt.
    // Numeric ids are retained diagnostics, not a global namespace.
    let mut lineages = std::collections::BTreeSet::new();
    for r in receipts {
        if r.provider != hour.binding.provider
            || r.tile != hour.binding.tile
            || r.area != hour.binding.area
            || r.day != hour.binding.day
            || r.hour != hour.index
            || r.start != hour.start
            || r.end != hour.end
            || r.source_lineage.is_empty()
            || r.receiver_lineage != hour.binding.receiver_lineage
            || !lineages.insert(r.source_lineage.as_str())
        {
            return Err(Error::Invalid("native_wb14.receipt_identity"));
        }
        if r.mass.as_kg_m2() == 0.0 && r.energy.as_j_m2() != 0.0 {
            return Err(Error::Invalid(
                "native_wb14.zero_receipt_mass_nonzero_energy",
            ));
        }
        m = (m + r.mass.as_kg_m2())
            .is_finite()
            .then_some(m + r.mass.as_kg_m2())
            .ok_or(Error::Invalid("native_wb14.pool_mass"))?;
        h = (h + r.energy.as_j_m2())
            .is_finite()
            .then_some(h + r.energy.as_j_m2())
            .ok_or(Error::Invalid("native_wb14.pool_energy"))?;
    }
    if m == 0.0 && h != 0.0 {
        return Err(Error::Invalid("native_wb14.zero_mass_nonzero_energy"));
    }
    Ok((
        AreaMass::try_new(m).map_err(|_| Error::Invalid("native_wb14.pool_mass"))?,
        AreaEnergy::try_new(h).map_err(|_| Error::Invalid("native_wb14.pool_energy"))?,
    ))
}
fn finite(field: &'static str, x: f64) -> Result<f64, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(Error::NumericalField(field))
    }
}
fn depth(field: &'static str, x: f64) -> Result<WaterDepthMeters, Error> {
    WaterDepthMeters::try_new(x).map_err(|_| Error::NumericalField(field))
}
fn energy(depth: WaterDepthMeters, h: f64) -> Result<AreaEnergy, Error> {
    AreaEnergy::try_new(finite(
        "native_wb14.partition_energy",
        RHO_W * depth.as_meters() * h,
    )?)
    .map_err(|_| Error::NumericalField("native_wb14.partition_energy"))
}
fn validate_report(r: &Report) -> Result<(), Error> {
    let m = finite(
        "native_wb14.mass_closure",
        r.infiltration.as_meters() + r.retention.as_meters() + r.runoff.as_meters(),
    )?;
    if (r.source.as_meters() - m).abs() > WB14_INTERVAL_CLOSURE_TOLERANCE_M {
        return Err(Error::Conservation("native_wb14.mass_closure"));
    }
    let native_mass_residual = finite(
        "native_wb14.native_mass_residual",
        r.pool_mass.as_kg_m2() - RHO_W * m,
    )?;
    let native_mass_scale = finite(
        "native_wb14.native_mass_scale",
        r.pool_mass.as_kg_m2().abs()
            + RHO_W * r.infiltration.as_meters().abs()
            + RHO_W * r.retention.as_meters().abs()
            + RHO_W * r.runoff.as_meters().abs(),
    )?;
    let native_mass_bound = finite(
        "native_wb14.native_mass_bound",
        1e-9 + 1e-8 * native_mass_scale,
    )?;
    if native_mass_residual.abs() > native_mass_bound {
        return Err(Error::Conservation("native_wb14.native_mass_closure"));
    }
    let h = finite(
        "native_wb14.energy_closure",
        r.infiltration_energy.as_j_m2() + r.retention_energy.as_j_m2() + r.runoff_energy.as_j_m2(),
    )?;
    let energy_scale = finite(
        "native_wb14.energy_scale",
        r.pool_energy.as_j_m2().abs()
            + r.infiltration_energy.as_j_m2().abs()
            + r.retention_energy.as_j_m2().abs()
            + r.runoff_energy.as_j_m2().abs(),
    )?;
    let tol = finite("native_wb14.energy_tolerance", 1e-6 + 1e-8 * energy_scale)?;
    let residual = finite("native_wb14.energy_residual", r.pool_energy.as_j_m2() - h)?;
    if residual.abs() > tol {
        return Err(Error::Conservation("native_wb14.energy_closure"));
    }
    Ok(())
}

#[cfg(test)]
fn fixed(storage: f64, depression: f64, k: f64) -> FixedDay {
    FixedDay {
        conductivity: LinearRateMetersPerSecond::try_new(k).expect("test k"),
        psi: WaterDepthMeters::try_new(0.0).expect("test psi"),
        storage: WaterDepthMeters::try_new(storage).expect("test storage"),
        depression: WaterDepthMeters::try_new(depression).expect("test depression"),
    }
}
#[cfg(test)]
fn hour(index: usize) -> Hour {
    let s = f64::from(u32::try_from(index).expect("test hour")) * DC01_HOUR_BIN_SECONDS;
    Hour {
        binding: Binding {
            provider: "provider".into(),
            tile: "tile".into(),
            area: "area".into(),
            day: 4,
            receiver_lineage: "native.floor_drain.to_wb14".into(),
        },
        index,
        start: ElapsedTimeSeconds::try_new(s).expect("test start"),
        end: ElapsedTimeSeconds::try_new(s + DC01_HOUR_BIN_SECONDS).expect("test end"),
    }
}
#[cfg(test)]
fn receipt(id: u64, m: f64, h: f64) -> Receipt {
    let receipt_id_u32 = u32::try_from(id).expect("test receipt id fits u32");
    let receipt_hour = if id == 0 {
        0
    } else {
        usize::try_from(receipt_id_u32 - 1).expect("test receipt hour fits usize")
    };
    let receipt_time_f64 = if id == 0 {
        1.0
    } else {
        f64::from(receipt_id_u32)
    };
    Receipt {
        id,
        provider: "provider".into(),
        tile: "tile".into(),
        area: "area".into(),
        day: 4,
        hour: receipt_hour,
        start: ElapsedTimeSeconds::try_new((receipt_time_f64 - 1.0) * DC01_HOUR_BIN_SECONDS)
            .expect("test receipt start"),
        end: ElapsedTimeSeconds::try_new(receipt_time_f64 * DC01_HOUR_BIN_SECONDS)
            .expect("test receipt end"),
        source_lineage: format!("native.floor_drain.{id}"),
        receiver_lineage: "native.floor_drain.to_wb14".into(),
        mass: AreaMass::try_new(m).expect("test mass"),
        energy: AreaEnergy::try_new(h).expect("test energy"),
    }
}

#[cfg(test)]
fn test_origin(start_s: f64) -> NativeWb14DayOrigin {
    NativeWb14DayOrigin::new(
        ElapsedTimeSeconds::try_new(start_s).expect("test origin start"),
        ElapsedTimeSeconds::try_new(start_s + 86_400.0).expect("test origin end"),
    )
    .expect("test day origin")
}

#[cfg(test)]
fn public_receipt(day: usize, hour: usize, origin_s: f64) -> NativeWb14HourlyReceipt {
    let hour = u32::try_from(hour).expect("test hour");
    NativeWb14HourlyReceipt {
        id: u64::from(hour + 1),
        provider: "provider".into(),
        tile: "tile".into(),
        area: "area".into(),
        day,
        hour: usize::try_from(hour).expect("test hour index"),
        start: ElapsedTimeSeconds::try_new(origin_s + f64::from(hour) * DC01_HOUR_BIN_SECONDS)
            .expect("absolute start"),
        end: ElapsedTimeSeconds::try_new(origin_s + f64::from(hour + 1) * DC01_HOUR_BIN_SECONDS)
            .expect("absolute end"),
        source_lineage: format!("native.floor_drain.{day}.{hour}"),
        receiver_lineage: "native.floor_drain.to_wb14".into(),
        mass: AreaMass::try_new(1.0).expect("mass"),
        energy: AreaEnergy::try_new(0.0).expect("energy"),
    }
}

#[cfg(test)]
fn public_binding(day: usize) -> Binding {
    Binding {
        provider: "provider".into(),
        tile: "tile".into(),
        area: "area".into(),
        day,
        receiver_lineage: "native.floor_drain.to_wb14".into(),
    }
}

#[test]
fn wrapper_rejects_usize_max_hour_before_clock_arithmetic_and_preserves_categories() {
    let receiver = NativeWb14Receiver::new(
        LinearRateMetersPerSecond::try_new(1.0e-7).expect("conductivity"),
        WaterDepthMeters::try_new(0.0).expect("psi"),
        WaterDepthMeters::try_new(0.072).expect("storage"),
        WaterDepthMeters::try_new(0.0).expect("depression"),
        test_origin(0.0),
    )
    .expect("receiver");
    assert!(matches!(
        receiver.propose_hour(
            Binding {
                provider: "provider".into(),
                tile: "tile".into(),
                area: "area".into(),
                day: 4,
                receiver_lineage: "native.floor_drain.to_wb14".into(),
            },
            usize::MAX,
            Vec::new(),
        ),
        Err(DirectRuntimeError::NativeWb14Invalid {
            field: "native_wb14.hour_index"
        })
    ));
    assert!(matches!(
        receiver_error(Error::Invalid("invalid")),
        DirectRuntimeError::NativeWb14Invalid { field: "invalid" }
    ));
    assert!(matches!(
        receiver_error(Error::Conservation("conservation")),
        DirectRuntimeError::NativeWb14Conservation {
            field: "conservation"
        }
    ));
    assert!(matches!(
        receiver_error(Error::NumericalField("numerical")),
        DirectRuntimeError::NativeWb14Numerical { field: "numerical" }
    ));
}

#[test]
fn zero_hour_advances_and_empty_pool_is_valid() {
    let s = State::new(fixed(0.072, 0.001, 1e-7)).expect("valid fixed day");
    let c = s.propose(hour(0), &[]).expect("zero hour");
    assert_eq!(c.state.cursor, 1);
    assert!(same_f64(c.report.pool_mass.as_kg_m2(), 0.0));
}

#[test]
fn nonzero_day_origin_receipt_is_admitted_before_relative_wb14_core_projection() {
    let receiver = NativeWb14Receiver::new(
        LinearRateMetersPerSecond::try_new(1.0e-7).expect("conductivity"),
        WaterDepthMeters::try_new(0.0).expect("psi"),
        WaterDepthMeters::try_new(0.072).expect("storage"),
        WaterDepthMeters::try_new(0.0).expect("depression"),
        test_origin(86_400.0),
    )
    .expect("receiver");
    let origin = 86_400.0;
    let receipt = public_receipt(4, 0, origin);
    receiver
        .propose_hour(public_binding(4), 0, vec![receipt])
        .expect("nonzero absolute receipt must be admitted");
}

#[test]
fn absolute_day_origin_preserves_zero_origin_wb14_outputs_and_rejects_stale_receipts() {
    let receiver = |origin| {
        NativeWb14Receiver::new(
            LinearRateMetersPerSecond::try_new(1.0e-7).expect("conductivity"),
            WaterDepthMeters::try_new(0.0).expect("psi"),
            WaterDepthMeters::try_new(0.072).expect("storage"),
            WaterDepthMeters::try_new(0.0).expect("depression"),
            test_origin(origin),
        )
        .expect("receiver")
    };
    let zero = receiver(0.0);
    let shifted = receiver(86_400.0);
    let (zero_next, zero_report) = zero
        .propose_hour(public_binding(3), 0, vec![public_receipt(3, 0, 0.0)])
        .expect("zero origin");
    let (shifted_next, shifted_report) = shifted
        .propose_hour(public_binding(4), 0, vec![public_receipt(4, 0, 86_400.0)])
        .expect("shifted origin");
    assert_eq!(
        zero_report, shifted_report,
        "relative core is origin-invariant"
    );
    assert!(same_f64_array(
        &zero_next.state.ledger.hourly_infiltration,
        &shifted_next.state.ledger.hourly_infiltration,
    ));

    let before = shifted_next.state.clone();
    assert!(matches!(
        shifted_next.propose_hour(public_binding(4), 1, vec![public_receipt(4, 1, 0.0)]),
        Err(DirectRuntimeError::NativeWb14Invalid {
            field: "native_wb14.receipt_identity"
        })
    ));
    assert!(same_state(&shifted_next.state, &before));
    assert!(
        shifted_next
            .propose_hour(public_binding(4), 1, vec![public_receipt(4, 1, 86_400.0)])
            .is_ok()
    );
}

#[test]
fn consecutive_absolute_receiver_days_each_complete_24_receipts_without_clock_reset_inference() {
    for (day, origin) in [(4, 0.0), (5, 86_400.0)] {
        let mut receiver = NativeWb14Receiver::new(
            LinearRateMetersPerSecond::try_new(1.0e-7).expect("conductivity"),
            WaterDepthMeters::try_new(0.0).expect("psi"),
            WaterDepthMeters::try_new(0.072).expect("storage"),
            WaterDepthMeters::try_new(0.0).expect("depression"),
            test_origin(origin),
        )
        .expect("receiver");
        for hour in 0..DC01_HOUR_BIN_COUNT {
            (receiver, _) = receiver
                .propose_hour(
                    public_binding(day),
                    hour,
                    vec![public_receipt(day, hour, origin)],
                )
                .expect("contiguous receiver day");
        }
        assert_eq!(receiver.state.cursor, DC01_HOUR_BIN_COUNT);
    }
}
#[test]
fn caloric_pool_partitions_one_kg_and_375780_j() {
    let s = State::new(fixed(0.0005, 0.0, 1.0)).expect("valid fixed day");
    let mut second = receipt(2, 0.6, 225_468.0);
    second.hour = 0;
    second.start = ElapsedTimeSeconds::try_new(0.0).expect("test pool start");
    second.end = ElapsedTimeSeconds::try_new(DC01_HOUR_BIN_SECONDS).expect("test pool end");
    let c = s
        .propose(hour(0), &[receipt(1, 0.4, 150_312.0), second])
        .expect("pool");
    assert!((c.report.infiltration.as_meters() - 0.0005).abs() < 1e-15);
    assert!((c.report.runoff.as_meters() - 0.0005).abs() < 1e-15);
    assert!((c.report.infiltration_energy.as_j_m2() - 187_890.0).abs() < 1e-9);
    assert!((c.report.runoff_energy.as_j_m2() - 187_890.0).abs() < 1e-9);
}
#[test]
fn fixed_day_k_and_causal_depression_are_carried() {
    let mut s = State::new(fixed(0.072, 0.001, 1e-7)).expect("valid fixed day");
    let a = s.propose(hour(0), &[receipt(1, 36.0, 0.0)]).expect("first");
    assert!((a.report.infiltration.as_meters() - 0.00036).abs() < 1e-14);
    assert!((a.report.retention.as_meters() - 0.001).abs() < 1e-14);
    s = a.state;
    let b = s
        .propose(hour(1), &[receipt(2, 36.0, 0.0)])
        .expect("second");
    assert!((b.report.infiltration.as_meters() - 0.00036).abs() < 1e-14);
    assert!(same_f64(b.report.retention.as_meters(), 0.0));
}
#[test]
fn duplicate_and_late_failure_rollback() {
    let mut s = State::new(fixed(0.0005, 0.0, 1.0)).expect("valid fixed day");
    let c = s.propose(hour(0), &[receipt(1, 1.0, 0.0)]).expect("first");
    s = c.state;
    let before = s.clone();
    assert!(matches!(
        s.propose(hour(1), &[receipt(1, 1.0, 0.0)]),
        Err(Error::Invalid(_))
    ));
    assert!(same_state(&s, &before));
    assert!(matches!(
        s.propose(hour(1), &[receipt(2, 1.0e-308, f64::MAX)]),
        Err(Error::NumericalField(_))
    ));
    assert!(same_state(&s, &before));
}

#[test]
fn finite_integer_excess_bins_match_causal_receiver() {
    let depths = [0.001_f64, 0.002, 0.001];
    let initial_capacity = 0.002_f64;
    let mut prefix = 0.0;
    let mut retained_total = 0.0;
    let mut runoff_total = 0.0;
    let mut s = State::new(fixed(0.0, initial_capacity, 1.0)).expect("valid fixed day");
    for (index, depth_m) in depths.into_iter().enumerate() {
        let source_kg_m2 = depth_m * RHO_W;
        let c = s
            .propose(
                hour(index),
                &[receipt((index + 1) as u64, source_kg_m2, 0.0)],
            )
            .expect("finite excess bin");
        prefix += depth_m;
        let expected_retention = (prefix.min(initial_capacity) - retained_total).max(0.0);
        retained_total += expected_retention;
        let expected_runoff = depth_m - expected_retention;
        runoff_total += c.report.runoff.as_meters();
        assert_eq!(c.report.source.as_meters().to_bits(), depth_m.to_bits());
        assert_eq!(
            c.report.retention.as_meters().to_bits(),
            expected_retention.to_bits()
        );
        assert_eq!(
            c.report.runoff.as_meters().to_bits(),
            expected_runoff.to_bits()
        );
        assert!((retained_total + runoff_total - prefix).abs() < 1.0e-15);
        assert_eq!(c.report.receipts.len(), 1);
        assert_eq!(c.report.hour.index, index);
        assert_eq!(
            c.report.receipts[0].energy.as_j_m2().to_bits(),
            0.0_f64.to_bits()
        );
        s = c.state;
    }
    assert_eq!(s.cursor, 3);
    assert_eq!(s.completed.len(), 3);
}

#[test]
fn segmented_receiver_matches_all_day_supply_basis_and_rainfall_control() {
    let supplies = [
        0.001_f64, 0.0, 0.002, 0.0005, 0.0, 0.0015, 0.00025, 0.0, 0.001, 0.00075, 0.0, 0.0005,
        0.00125, 0.0, 0.00025, 0.00175, 0.0, 0.0005, 0.001, 0.0, 0.00075, 0.0015, 0.0, 0.00025,
    ];
    let inputs = DirectWb14InfiltrationProducerInputs {
        hyetograph: vec![DirectWb14HyetographInterval {
            start_s: 0.0,
            end_s: 86_400.0,
            intensity_m_s: 0.0,
        }],
        hourly_additional_supply_m: supplies,
        effective_conductivity_m_s: 1.0e-6,
        matric_potential_m: 0.0002,
        storage_capacity_m: 0.012,
        depression_storage_capacity_m: 0.001,
    };
    let expected =
        compute_wb14_infiltration_depression_with_profile(&inputs).expect("all-day supply basis");
    let mut fixed_day = fixed(0.012, 0.001, 1.0e-6);
    fixed_day.psi = WaterDepthMeters::try_new(inputs.matric_potential_m).expect("same psi");
    let mut s = State::new(fixed_day).expect("valid fixed day");
    let mut total_i = 0.0;
    let mut total_d = 0.0;
    let mut total_q = 0.0;
    for (index, depth_m) in supplies.into_iter().enumerate() {
        let c = s
            .propose(
                hour(index),
                &[receipt(
                    (index + 1) as u64,
                    depth_m * RHO_W,
                    depth_m * 375_780.0 * RHO_W,
                )],
            )
            .expect("segmented supply");
        assert!(
            (c.report.infiltration.as_meters() - expected.hourly_infiltration_m[index]).abs()
                <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
        );
        assert!(
            (c.report.retention.as_meters() - expected.hourly_depression_retention_m[index]).abs()
                <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
        );
        assert!(
            (c.report.runoff.as_meters() - expected.hourly_excess_m[index]).abs()
                <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
        );
        assert_eq!(c.report.hour.index, index);
        assert_eq!(
            c.report.receipts[0].energy.as_j_m2().to_bits(),
            (depth_m * 375_780.0 * RHO_W).to_bits()
        );
        total_i += c.report.infiltration.as_meters();
        total_d += c.report.retention.as_meters();
        total_q += c.report.runoff.as_meters();
        s = c.state;
    }
    assert!(
        (total_i - expected.state.cumulative_infiltration_m).abs()
            <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
    );
    assert!(
        (total_d - expected.state.depression_storage_delta_m).abs()
            <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
    );
    assert!(
        (total_q - expected.hourly_excess_m.iter().sum::<f64>()).abs()
            <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
    );
    assert_eq!(s.cursor, DC01_HOUR_BIN_COUNT);
    assert_eq!(s.completed.len(), DC01_HOUR_BIN_COUNT);

    let rainfall = vec![DirectWb14HyetographInterval {
        start_s: 0.0,
        end_s: 3_600.0,
        intensity_m_s: 1.0e-6,
    }];
    let rainfall_inputs = DirectWb14InfiltrationProducerInputs {
        hyetograph: rainfall.clone(),
        hourly_additional_supply_m: [0.001; DC01_HOUR_BIN_COUNT],
        effective_conductivity_m_s: 1.0e-6,
        matric_potential_m: 0.0002,
        storage_capacity_m: 0.2,
        depression_storage_capacity_m: 0.0,
    };
    let rainfall_profile = compute_wb14_infiltration_depression_with_profile(&rainfall_inputs)
        .expect("rainfall control");
    assert_eq!(
        rainfall_profile.hourly_rainfall_m[0].to_bits(),
        (0.0036_f64).to_bits()
    );
    assert_eq!(
        rainfall_profile.hourly_rainfall_m[1].to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        wb14_hourly_local_rainfall_m(&rainfall)[0].to_bits(),
        (0.0036_f64).to_bits()
    );
}

#[test]
fn fixed_conductivity_totals_are_constant_per_hour() {
    for (k, expected_total, expected_hour) in [
        (1.0e-5_f64, 0.072_f64, 0.036_f64),
        (1.0e-7_f64, 0.00072_f64, 0.00036_f64),
    ] {
        let mut s = State::new(fixed(0.072, 0.0, k)).expect("valid conductivity");
        let mut total = 0.0;
        for index in 0..2 {
            let c = s
                .propose(hour(index), &[receipt((index + 1) as u64, 36.0, 0.0)])
                .expect("constant hourly conductivity");
            assert!((c.report.infiltration.as_meters() - expected_hour).abs() < 1.0e-15);
            total += c.report.infiltration.as_meters();
            s = c.state;
        }
        assert!((total - expected_total).abs() < 1.0e-15);
        assert!((total - 0.03636).abs() > 1.0e-6);
    }
}

#[test]
fn invalid_identity_cursor_and_lineage_fail_without_mutation() {
    let mut s = State::new(fixed(0.072, 0.0, 1.0e-7)).expect("valid fixed day");
    let accepted = s
        .propose(hour(0), &[receipt(0, 1.0, 0.0)])
        .expect("opaque id valid");
    s = accepted.state;
    let before = s.clone();
    for mutate in [
        |r: &mut Receipt| r.provider = "other".into(),
        |r: &mut Receipt| r.tile = "other".into(),
        |r: &mut Receipt| r.area = "other".into(),
        |r: &mut Receipt| r.day += 1,
        |r: &mut Receipt| r.hour = 2,
        |r: &mut Receipt| r.start = ElapsedTimeSeconds::try_new(1.0).expect("time"),
        |r: &mut Receipt| r.end = ElapsedTimeSeconds::try_new(3_601.0).expect("time"),
        |r: &mut Receipt| r.source_lineage.clear(),
        |r: &mut Receipt| r.receiver_lineage = "other".into(),
    ] {
        let mut bad = receipt(2, 1.0, 0.0);
        mutate(&mut bad);
        assert!(matches!(s.propose(hour(1), &[bad]), Err(Error::Invalid(_))));
        assert!(same_state(&s, &before));
    }
    let mut duplicate = receipt(2, 1.0, 0.0);
    duplicate.id = 99;
    assert!(matches!(
        s.propose(hour(1), &[receipt(2, 1.0, 0.0), duplicate]),
        Err(Error::Invalid("native_wb14.receipt_identity"))
    ));
    assert!(same_state(&s, &before));
    assert!(matches!(
        s.propose(hour(2), &[receipt(3, 1.0, 0.0)]),
        Err(Error::Invalid(_))
    ));
    assert!(same_state(&s, &before));
}

#[test]
fn finite_pool_guards_and_nonpositive_conductivity_are_typed() {
    let s = State::new(fixed(0.072, 0.0, 1.0e-7)).expect("valid fixed day");
    let before = s.clone();
    assert!(matches!(
        s.propose(hour(0), &[receipt(1, 0.0, 1.0)]),
        Err(Error::Invalid(
            "native_wb14.zero_receipt_mass_nonzero_energy"
        ))
    ));
    assert!(same_state(&s, &before));
    let mut overflow_mass = receipt(2, f64::MAX, 0.0);
    overflow_mass.hour = 0;
    overflow_mass.start = ElapsedTimeSeconds::try_new(0.0).expect("time");
    overflow_mass.end = ElapsedTimeSeconds::try_new(3_600.0).expect("time");
    assert!(matches!(
        s.propose(hour(0), &[receipt(1, f64::MAX, 0.0), overflow_mass]),
        Err(Error::Invalid("native_wb14.pool_mass"))
    ));
    let mut overflow_energy = receipt(2, 1.0, f64::MAX);
    overflow_energy.hour = 0;
    overflow_energy.start = ElapsedTimeSeconds::try_new(0.0).expect("time");
    overflow_energy.end = ElapsedTimeSeconds::try_new(3_600.0).expect("time");
    assert!(matches!(
        s.propose(hour(0), &[receipt(1, 1.0, f64::MAX), overflow_energy]),
        Err(Error::Invalid("native_wb14.pool_energy"))
    ));
    assert!(matches!(
        s.propose(hour(0), &[receipt(1, 1.0e-320, f64::MAX)]),
        Err(Error::NumericalField("native_wb14.pool_specific_energy"))
    ));
    assert!(same_state(&s, &before));
    let overflow = Report {
        hour: hour(0),
        receipts: Vec::new(),
        pool_mass: AreaMass::try_new(0.0).expect("mass"),
        pool_energy: AreaEnergy::try_new(f64::MAX).expect("energy"),
        source: WaterDepthMeters::try_new(0.0).expect("depth"),
        infiltration: WaterDepthMeters::try_new(0.0).expect("depth"),
        retention: WaterDepthMeters::try_new(0.0).expect("depth"),
        runoff: WaterDepthMeters::try_new(0.0).expect("depth"),
        infiltration_energy: AreaEnergy::try_new(f64::MAX).expect("energy"),
        retention_energy: AreaEnergy::try_new(f64::MAX).expect("energy"),
        runoff_energy: AreaEnergy::try_new(f64::MAX).expect("energy"),
    };
    assert!(matches!(
        validate_report(&overflow),
        Err(Error::NumericalField("native_wb14.energy_closure"))
    ));
    assert!(matches!(
        State::new(fixed(0.072, 0.0, 0.0)),
        Err(Error::Invalid("native_wb14.conductivity"))
    ));
}

#[test]
fn ponded_segments_preserve_identical_snapshot_and_accumulated_f() {
    let mut supplies = [0.0; DC01_HOUR_BIN_COUNT];
    supplies[..4].copy_from_slice(&[0.008, 0.006, 0.0, 0.010]);
    let inputs = DirectWb14InfiltrationProducerInputs {
        hyetograph: vec![DirectWb14HyetographInterval {
            start_s: 0.0,
            end_s: 86_400.0,
            intensity_m_s: 0.0,
        }],
        hourly_additional_supply_m: supplies,
        effective_conductivity_m_s: 1.0e-6,
        matric_potential_m: 0.002,
        storage_capacity_m: 0.1,
        depression_storage_capacity_m: 0.0005,
    };
    let expected = compute_wb14_infiltration_depression_with_profile(&inputs)
        .expect("ponded all-day reference");
    let mut without_psi = inputs.clone();
    without_psi.matric_potential_m = 0.0;
    let zero_psi = compute_wb14_infiltration_depression_with_profile(&without_psi)
        .expect("zero-psi discriminator");
    assert!(expected.hourly_infiltration_m[0] > 0.0036);
    assert!(expected.hourly_infiltration_m[0] < supplies[0]);
    assert!((expected.hourly_infiltration_m[0] - zero_psi.hourly_infiltration_m[0]).abs() > 1e-6);
    let mut reset = inputs.clone();
    reset.hourly_additional_supply_m = [0.0; DC01_HOUR_BIN_COUNT];
    reset.hourly_additional_supply_m[0] = supplies[1];
    let reset_f =
        compute_wb14_infiltration_depression_with_profile(&reset).expect("reset-F discriminator");
    assert!((expected.hourly_infiltration_m[1] - reset_f.hourly_infiltration_m[0]).abs() > 1e-6);
    let mut fixed_day = fixed(
        inputs.storage_capacity_m,
        inputs.depression_storage_capacity_m,
        inputs.effective_conductivity_m_s,
    );
    fixed_day.psi = WaterDepthMeters::try_new(inputs.matric_potential_m).expect("same psi");
    let mut state = State::new(fixed_day).expect("same day snapshot");
    for (index, supply) in supplies.into_iter().enumerate() {
        let mass = supply * RHO_W;
        let id = u64::try_from(index + 1).expect("bounded hour");
        let candidate = state
            .propose(hour(index), &[receipt(id, mass, mass * 375_780.0)])
            .expect("ponded segmented proposal");
        for (actual, reference) in [
            (
                candidate.report.infiltration.as_meters(),
                expected.hourly_infiltration_m[index],
            ),
            (
                candidate.report.retention.as_meters(),
                expected.hourly_depression_retention_m[index],
            ),
            (
                candidate.report.runoff.as_meters(),
                expected.hourly_excess_m[index],
            ),
        ] {
            assert!(
                (actual - reference).abs() <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
            );
        }
        state = candidate.state;
    }
    assert!(
        (state.ledger.cumulative_infiltration - expected.state.cumulative_infiltration_m).abs()
            <= crate::constants::WB18_STORAGE_ROUNDOFF_TOLERANCE_M
    );
    assert_eq!(state.cursor, DC01_HOUR_BIN_COUNT);
}
