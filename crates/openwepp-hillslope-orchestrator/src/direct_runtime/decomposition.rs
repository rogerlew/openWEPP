use super::{
    DIRECT_AUDIT, DIRECT_R5C_DECOMPOSITION_PHASE_SPAN_COUNT,
    DIRECT_R5C_RESIDUE_PARTITION_PHASE_SPAN_COUNT, DirectDayFrame, DirectRuntimeError,
    DirectSubsurfaceLayerState, validate_finite, validate_nonnegative_direct_m,
};

const DECOMPOSITION_TEMP_OFFSET_C: f64 = 6.1;
const DECOMPOSITION_TEMP_ACTIVE_UPPER_C: f64 = 49.2;
const DECOMPOSITION_TEMP_T2: f64 = 1528.81;
const STANDING_RAIN_SATURATION_M: f64 = 0.004;
const CROPLAND_NUMERICAL_FLOOR_KG_M2: f64 = 1.0e-5;

/// Canonical source-array order for the bounded V3 native material operator.
/// This is deliberately different from the Ridge-then-Rill order used only by
/// the weighted flat projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(usize)]
pub enum NativeMaterialPool {
    Standing = 0,
    Rill = 1,
    Ridge = 2,
    Buried = 3,
    Root = 4,
}

impl NativeMaterialPool {
    pub const ALL: [Self; 5] = [
        Self::Standing,
        Self::Rill,
        Self::Ridge,
        Self::Buried,
        Self::Root,
    ];
}

/// A source TOTAL and its independently retained physical and numerical
/// custody. `total_kg_m2` is never reconstructed from the other two fields.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeMaterialSplitMass {
    pub total_kg_m2: f64,
    pub physical_kg_m2: f64,
    pub numerical_kg_m2: f64,
}

impl NativeMaterialSplitMass {
    const ZERO: Self = Self {
        total_kg_m2: 0.0,
        physical_kg_m2: 0.0,
        numerical_kg_m2: 0.0,
    };
}

/// The complete retained NP24 `PoolOperationV5` precursor.  It intentionally
/// contains every primitive needed by a later material receiver, report, or
/// independent replay; no consumer infers P or N from TOTAL.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeMaterialPoolOperation {
    pub pool: NativeMaterialPool,
    pub cohort: u8,
    pub source_residue_index: u32,
    pub before: NativeMaterialSplitMass,
    pub decayed: NativeMaterialSplitMass,
    pub floored: NativeMaterialSplitMass,
    pub after: NativeMaterialSplitMass,
    pub environment: f64,
    pub rate_per_day: f64,
    pub fi: f64,
    pub ps: f64,
    pub x: f64,
    pub exp_factor: f64,
    pub loss_factor: f64,
    pub total_floor_addition_kg_m2: f64,
    pub fact: f64,
    pub fact_debit: NativeMaterialSplitMass,
    pub fact_credit: NativeMaterialSplitMass,
    pub physical_loss_kg_m2: f64,
    pub split_residual_kg_m2: f64,
    pub decay_residual_kg_m2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeMaterialTransitionInput {
    pub pools: [NativeMaterialSplitMass; 5],
    pub environment: [f64; 5],
    pub oratea_per_day: f64,
    pub orater_per_day: f64,
    pub fact: f64,
    pub source_residue_index: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeMaterialTransition {
    pub pools: [NativeMaterialSplitMass; 5],
    pub operations: [NativeMaterialPoolOperation; 5],
}

/// Private source custody for the pure native recurrence.  Its retained
/// operation history is validated by recomputation, rather than trusted as a
/// self-validating residual ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeMaterialCustody {
    initial_pools: [NativeMaterialSplitMass; 5],
    pools: [NativeMaterialSplitMass; 5],
    history: Vec<[NativeMaterialPoolOperation; 5]>,
    history_inputs: Vec<NativeMaterialTransitionInput>,
}

/// Closed V3 persistence grammar for the native material recurrence.  This is
/// deliberately a DTO rather than `NativeMaterialCustody: Serialize`: the
/// private owner remains the only route which can install a restored history.
/// Every operation primitive is retained so that restore can replay rather
/// than trusting a terminal-pool snapshot or residual ledger.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeMaterialCustodyV3Dto {
    initial_pools: [NativeMaterialSplitMass; 5],
    pools: [NativeMaterialSplitMass; 5],
    history: Vec<[NativeMaterialPoolOperation; 5]>,
    history_inputs: Vec<NativeMaterialTransitionInput>,
}

impl NativeMaterialCustody {
    /// Authenticated source pools from before the first native-material day.
    /// Restore compares them with the fresh parser-owned genesis rather than
    /// trusting the duplicated display genesis in a checkpoint DTO.
    pub(crate) const fn initial_pools(&self) -> &[NativeMaterialSplitMass; 5] {
        &self.initial_pools
    }

    pub fn new(pools: [NativeMaterialSplitMass; 5]) -> Result<Self, DirectRuntimeError> {
        validate_native_material_pools(&pools)?;
        Ok(Self {
            initial_pools: pools,
            pools,
            history: Vec::new(),
            history_inputs: Vec::new(),
        })
    }

    #[must_use]
    pub fn pools(&self) -> &[NativeMaterialSplitMass; 5] {
        &self.pools
    }

    #[must_use]
    pub(crate) fn history_len(&self) -> usize {
        self.history.len()
    }

    pub(crate) fn history_input(&self, index: usize) -> Option<NativeMaterialTransitionInput> {
        self.history_inputs.get(index).copied()
    }

    pub(crate) fn history_pools_after(&self, index: usize) -> Option<[NativeMaterialSplitMass; 5]> {
        let input = self.history_inputs.get(index).copied()?;
        native_material_transition(input)
            .ok()
            .map(|transition| transition.pools)
    }

    pub(crate) fn history_entry_matches(
        &self,
        index: usize,
        pools: &[NativeMaterialSplitMass; 5],
        environment: &[f64; 5],
        operations: &[NativeMaterialPoolOperation; 5],
    ) -> bool {
        let Some(input) = self.history_inputs.get(index) else {
            return false;
        };
        same_split_array(&input.pools, pools)
            && input
                .environment
                .iter()
                .zip(environment)
                .all(|(a, b)| same_f64(*a, *b))
            && self
                .history
                .get(index)
                .is_some_and(|stored| same_operations(stored, operations))
    }

    pub fn advance(
        &mut self,
        input: NativeMaterialTransitionInput,
    ) -> Result<NativeMaterialTransition, DirectRuntimeError> {
        if !same_split_array(&input.pools, &self.pools) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.prestate",
            });
        }
        let transition = native_material_transition(input)?;
        self.pools = transition.pools;
        self.history.push(transition.operations);
        self.history_inputs.push(input);
        Ok(transition)
    }

    /// Replays every retained day from authenticated operation primitives.
    /// This catches altered, omitted, reordered, or discontinuous history.
    pub fn validate_history(&self) -> Result<(), DirectRuntimeError> {
        if self.history.len() != self.history_inputs.len() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_prefix",
            });
        }
        let mut expected = self.initial_pools;
        for (operations, retained_input) in self.history.iter().zip(&self.history_inputs) {
            if !same_split_array(&retained_input.pools, &expected) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.history_prefix",
                });
            }
            let replay = native_material_transition(*retained_input)?;
            if !same_operations(&replay.operations, operations) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.history_replay",
                });
            }
            expected = replay.pools;
        }
        if !same_split_array(&expected, &self.pools) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_terminal",
            });
        }
        Ok(())
    }

    /// Produces the closed V3 custody DTO only after replay has established
    /// that the retained history is complete and reaches the current pools.
    pub(crate) fn export_v3_dto(&self) -> Result<NativeMaterialCustodyV3Dto, DirectRuntimeError> {
        self.validate_history()?;
        Ok(NativeMaterialCustodyV3Dto {
            initial_pools: self.initial_pools,
            pools: self.pools,
            history: self.history.clone(),
            history_inputs: self.history_inputs.clone(),
        })
    }

    /// Reconstructs private custody from the complete V3 DTO.  The candidate
    /// is never installed by this method; callers validate all surrounding
    /// genesis, hydraulic and identity custody before replacing their owner.
    pub(crate) fn restore_v3_dto(
        dto: NativeMaterialCustodyV3Dto,
    ) -> Result<Self, DirectRuntimeError> {
        validate_native_material_pools(&dto.initial_pools)?;
        validate_native_material_pools(&dto.pools)?;
        let restored = Self {
            initial_pools: dto.initial_pools,
            pools: dto.pools,
            history: dto.history,
            history_inputs: dto.history_inputs,
        };
        restored.validate_history()?;
        Ok(restored)
    }

    /// Canonical private byte codec for the enclosing V3 midnight record.
    /// The enclosing owner still validates genesis, hydraulics, dated history,
    /// and consumed receiver identities before it installs this candidate.
    #[cfg(test)]
    pub(crate) fn serialize_v3_checkpoint(&self) -> Result<Vec<u8>, DirectRuntimeError> {
        serde_json::to_vec(&self.export_v3_dto()?).map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.serialize",
            }
        })
    }

    #[cfg(test)]
    pub(crate) fn restore_v3_checkpoint(bytes: &[u8]) -> Result<Self, DirectRuntimeError> {
        let dto: NativeMaterialCustodyV3Dto = serde_json::from_slice(bytes).map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.deserialize",
            }
        })?;
        let canonical =
            serde_json::to_vec(&dto).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.encoding",
            })?;
        if canonical != bytes {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.encoding",
            });
        }
        Self::restore_v3_dto(dto)
    }
}

/// Exact five-pool source recurrence for the bounded V3 material route.
/// Floor addition is TOTAL-only custody: it enters N and never P.  All decay
/// and floor operations occur before the one standing FACT transfer.
#[allow(
    clippy::too_many_lines,
    reason = "Preserve the canonical five-pool decay, floor, and FACT operation order."
)]
pub fn native_material_transition(
    input: NativeMaterialTransitionInput,
) -> Result<NativeMaterialTransition, DirectRuntimeError> {
    validate_native_material_pools(&input.pools)?;
    if input.source_residue_index == 0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_material.source_residue_index",
        });
    }
    validate_nonnegative_direct_m("native_material.oratea_per_day", input.oratea_per_day)?;
    validate_nonnegative_direct_m("native_material.orater_per_day", input.orater_per_day)?;
    validate_unit_fraction("native_material.fact", input.fact)?;
    for environment in input.environment {
        validate_unit_fraction("native_material.environment", environment)?;
    }

    let mut decayed = [NativeMaterialSplitMass::ZERO; 5];
    let mut floored = [NativeMaterialSplitMass::ZERO; 5];
    let mut x = [0.0; 5];
    let mut exp_factor = [0.0; 5];
    let mut loss_factor = [0.0; 5];
    let mut physical_loss = [0.0; 5];
    let mut floor_addition = [0.0; 5];
    let mut decay_residual = [0.0; 5];
    for pool in NativeMaterialPool::ALL {
        let index = pool as usize;
        let rate = if pool == NativeMaterialPool::Root {
            input.orater_per_day
        } else {
            input.oratea_per_day
        };
        // Retain source multiplication order even though FI=PS=1 for this route.
        let rate_fi = rate * 1.0;
        let rate_fi_ps = rate_fi * 1.0;
        x[index] = input.environment[index] * rate_fi_ps;
        exp_factor[index] = (-x[index]).exp();
        loss_factor[index] = -(-x[index]).exp_m1();
        let before = input.pools[index];
        decayed[index] = NativeMaterialSplitMass {
            total_kg_m2: before.total_kg_m2 * exp_factor[index],
            physical_kg_m2: before.physical_kg_m2 * exp_factor[index],
            numerical_kg_m2: before.numerical_kg_m2 * exp_factor[index],
        };
        // Source operation order matters: first round the max result, then
        // subtract that retained result from Tdec to obtain F.
        let total_floor = decayed[index]
            .total_kg_m2
            .max(CROPLAND_NUMERICAL_FLOOR_KG_M2);
        floor_addition[index] = total_floor - decayed[index].total_kg_m2;
        floored[index] = NativeMaterialSplitMass {
            total_kg_m2: total_floor,
            physical_kg_m2: decayed[index].physical_kg_m2,
            numerical_kg_m2: decayed[index].numerical_kg_m2 + floor_addition[index],
        };
        physical_loss[index] = before.physical_kg_m2 * loss_factor[index];
        if before.physical_kg_m2 > 0.0
            && x[index] > 0.0
            && loss_factor[index] > 0.0
            && physical_loss[index] == 0.0
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.positive_physical_loss_underflow",
            });
        }
        decay_residual[index] =
            (decayed[index].physical_kg_m2 - before.physical_kg_m2) + physical_loss[index];
    }

    let standing = NativeMaterialPool::Standing as usize;
    let standing_after = scale_split(floored[standing], input.fact);
    let fact_debit = subtract_split(floored[standing], standing_after);
    let mut after = floored;
    after[standing] = standing_after;
    for pool in [NativeMaterialPool::Rill, NativeMaterialPool::Ridge] {
        let index = pool as usize;
        after[index] = add_split(floored[index], fact_debit)?;
    }
    validate_native_material_pools(&after)?;
    let split_residual = after.map(|value| {
        let component_sum = value.physical_kg_m2 + value.numerical_kg_m2;
        if !component_sum.is_finite() {
            return Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "native_material.split_components",
            });
        }
        let residual = value.total_kg_m2 - component_sum;
        if !residual.is_finite() {
            return Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "native_material.split_residual",
            });
        }
        Ok(residual)
    });
    let split_residual: [f64; 5] = split_residual
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "native_material.split_residual_cardinality",
        })?;

    let operations = NativeMaterialPool::ALL.map(|pool| {
        let index = pool as usize;
        let credit = if matches!(pool, NativeMaterialPool::Rill | NativeMaterialPool::Ridge) {
            fact_debit
        } else {
            NativeMaterialSplitMass::ZERO
        };
        NativeMaterialPoolOperation {
            pool,
            cohort: 1,
            source_residue_index: input.source_residue_index,
            before: input.pools[index],
            decayed: decayed[index],
            floored: floored[index],
            after: after[index],
            environment: input.environment[index],
            rate_per_day: if pool == NativeMaterialPool::Root {
                input.orater_per_day
            } else {
                input.oratea_per_day
            },
            fi: 1.0,
            ps: 1.0,
            x: x[index],
            exp_factor: exp_factor[index],
            loss_factor: loss_factor[index],
            total_floor_addition_kg_m2: floor_addition[index],
            fact: if pool == NativeMaterialPool::Standing {
                input.fact
            } else {
                1.0
            },
            fact_debit: if pool == NativeMaterialPool::Standing {
                fact_debit
            } else {
                NativeMaterialSplitMass::ZERO
            },
            fact_credit: credit,
            physical_loss_kg_m2: physical_loss[index],
            split_residual_kg_m2: split_residual[index],
            decay_residual_kg_m2: decay_residual[index],
        }
    });
    Ok(NativeMaterialTransition {
        pools: after,
        operations,
    })
}

fn validate_native_material_pools(
    pools: &[NativeMaterialSplitMass; 5],
) -> Result<(), DirectRuntimeError> {
    for pool in pools {
        validate_nonnegative_direct_m("native_material.total_kg_m2", pool.total_kg_m2)?;
        validate_nonnegative_direct_m("native_material.physical_kg_m2", pool.physical_kg_m2)?;
        validate_nonnegative_direct_m("native_material.numerical_kg_m2", pool.numerical_kg_m2)?;
    }
    Ok(())
}

fn scale_split(value: NativeMaterialSplitMass, factor: f64) -> NativeMaterialSplitMass {
    NativeMaterialSplitMass {
        total_kg_m2: value.total_kg_m2 * factor,
        physical_kg_m2: value.physical_kg_m2 * factor,
        numerical_kg_m2: value.numerical_kg_m2 * factor,
    }
}

fn subtract_split(
    left: NativeMaterialSplitMass,
    right: NativeMaterialSplitMass,
) -> NativeMaterialSplitMass {
    NativeMaterialSplitMass {
        total_kg_m2: left.total_kg_m2 - right.total_kg_m2,
        physical_kg_m2: left.physical_kg_m2 - right.physical_kg_m2,
        numerical_kg_m2: left.numerical_kg_m2 - right.numerical_kg_m2,
    }
}

fn add_split(
    left: NativeMaterialSplitMass,
    right: NativeMaterialSplitMass,
) -> Result<NativeMaterialSplitMass, DirectRuntimeError> {
    let result = NativeMaterialSplitMass {
        total_kg_m2: left.total_kg_m2 + right.total_kg_m2,
        physical_kg_m2: left.physical_kg_m2 + right.physical_kg_m2,
        numerical_kg_m2: left.numerical_kg_m2 + right.numerical_kg_m2,
    };
    validate_native_material_pools(&[result; 5])?;
    Ok(result)
}

fn same_f64(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits()
}

fn same_split(left: NativeMaterialSplitMass, right: NativeMaterialSplitMass) -> bool {
    same_f64(left.total_kg_m2, right.total_kg_m2)
        && same_f64(left.physical_kg_m2, right.physical_kg_m2)
        && same_f64(left.numerical_kg_m2, right.numerical_kg_m2)
}

fn same_split_array(
    left: &[NativeMaterialSplitMass; 5],
    right: &[NativeMaterialSplitMass; 5],
) -> bool {
    left.iter()
        .zip(right)
        .all(|(&left, &right)| same_split(left, right))
}

fn same_operations(
    left: &[NativeMaterialPoolOperation; 5],
    right: &[NativeMaterialPoolOperation; 5],
) -> bool {
    left.iter().zip(right).all(|(left, right)| {
        left.pool == right.pool
            && left.cohort == right.cohort
            && left.source_residue_index == right.source_residue_index
            && same_split(left.before, right.before)
            && same_split(left.decayed, right.decayed)
            && same_split(left.floored, right.floored)
            && same_split(left.after, right.after)
            && same_f64(left.environment, right.environment)
            && same_f64(left.rate_per_day, right.rate_per_day)
            && same_f64(left.fi, right.fi)
            && same_f64(left.ps, right.ps)
            && same_f64(left.x, right.x)
            && same_f64(left.exp_factor, right.exp_factor)
            && same_f64(left.loss_factor, right.loss_factor)
            && same_f64(
                left.total_floor_addition_kg_m2,
                right.total_floor_addition_kg_m2,
            )
            && same_f64(left.fact, right.fact)
            && same_split(left.fact_debit, right.fact_debit)
            && same_split(left.fact_credit, right.fact_credit)
            && same_f64(left.physical_loss_kg_m2, right.physical_loss_kg_m2)
            && same_f64(left.split_residual_kg_m2, right.split_residual_kg_m2)
            && same_f64(left.decay_residual_kg_m2, right.decay_residual_kg_m2)
    })
}

/// Persistent baseline cropland custody.  This intentionally is not used by
/// the native litter recurrence, whose S/I/R ownership is separate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CroplandResidueCustodyState {
    pub standing_kg_m2: f64,
    pub ridge_kg_m2: [f64; 3],
    pub rill_kg_m2: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CroplandResidueCustodyUpdate {
    pub state: CroplandResidueCustodyState,
    /// Exact physical loss from the standing pool before numerical-floor and
    /// FACT handling.  This is an operator diagnostic, never inferred from a
    /// rounded poststate.
    pub gross_decay_standing_kg_m2: f64,
    /// Exact physical loss from each active ridge pool before its named floor.
    pub gross_decay_ridge_kg_m2: [f64; 3],
    /// Exact physical loss from each active rill pool before its named floor.
    pub gross_decay_rill_kg_m2: [f64; 3],
    /// Stable-diagnostic loss minus the loss represented by the pinned
    /// rounded recurrence. This is floating arithmetic residual, never a
    /// numerical-floor or physical tissue term.
    pub decay_roundoff_residual_kg_m2: f64,
    pub floor_added_standing_kg_m2: f64,
    pub floor_added_ridge_kg_m2: [f64; 3],
    pub floor_added_rill_kg_m2: [f64; 3],
    pub flat_mass_kg_m2: [f64; 3],
}

/// Explicit decomposition ownership. Native recurrence remains separate from
/// baseline cropland custody; neither regime may infer the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DirectResidueCustodyRegime {
    Native,
    Cropland {
        state_before: CroplandResidueCustodyState,
        residue_ids: [u32; 3],
        oratea: [f64; 3],
        fact: f64,
        standing_environment: f64,
        flat_environment: f64,
        interrill_weight: f64,
        active_cohort_count: u8,
    },
}

impl CroplandResidueCustodyState {
    /// Pinned `decomp.for:575-633,645-661`: decay, named numerical floors,
    /// then FACT flattening into cohort one’s regional per-area pools.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the ordered source decay, numerical floors, and flattening together."
    )]
    pub fn advance(
        self,
        standing_environment: f64,
        flat_environment: f64,
        oratea: f64,
        fact: f64,
        interrill_weight: f64,
        active_cohort_count: u8,
    ) -> Result<CroplandResidueCustodyUpdate, DirectRuntimeError> {
        for (field, value) in [
            (
                "cropland_residue.standing_environment",
                standing_environment,
            ),
            ("cropland_residue.flat_environment", flat_environment),
            ("cropland_residue.fact", fact),
            ("cropland_residue.interrill_weight", interrill_weight),
        ] {
            validate_unit_fraction(field, value)?;
        }
        validate_nonnegative_direct_m("cropland_residue.oratea", oratea)?;
        if !(1..=3).contains(&active_cohort_count) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "cropland_residue.active_cohort_count",
            });
        }
        let active_count = usize::from(active_cohort_count);
        validate_nonnegative_direct_m("cropland_residue.standing_kg_m2", self.standing_kg_m2)?;
        for index in 0..active_count {
            validate_nonnegative_direct_m("cropland_residue.ridge_kg_m2", self.ridge_kg_m2[index])?;
            validate_nonnegative_direct_m("cropland_residue.rill_kg_m2", self.rill_kg_m2[index])?;
        }
        let standing_factor = (-standing_environment * oratea).exp();
        let flat_factor = (-flat_environment * oratea).exp();
        // `exp(-x)` may round to one for a positive x.  The operator retains
        // its pinned rounded poststate, but admission diagnostics must retain
        // the positive real gross loss and must never turn it into a
        // no-transfer alias.
        let standing_loss_fraction = -(-standing_environment * oratea).exp_m1();
        let flat_loss_fraction = -(-flat_environment * oratea).exp_m1();
        let gross_decay_standing_kg_m2 = self.standing_kg_m2 * standing_loss_fraction;
        let gross_decay_ridge_kg_m2 = std::array::from_fn(|index| {
            if index < active_count {
                self.ridge_kg_m2[index] * flat_loss_fraction
            } else {
                0.0
            }
        });
        let gross_decay_rill_kg_m2 = std::array::from_fn(|index| {
            if index < active_count {
                self.rill_kg_m2[index] * flat_loss_fraction
            } else {
                0.0
            }
        });
        let rounded_decay_standing_kg_m2 =
            self.standing_kg_m2 - (self.standing_kg_m2 * standing_factor);
        let rounded_decay_ridge_kg_m2 = (0..active_count)
            .map(|index| self.ridge_kg_m2[index] - self.ridge_kg_m2[index] * flat_factor)
            .sum::<f64>();
        let rounded_decay_rill_kg_m2 = (0..active_count)
            .map(|index| self.rill_kg_m2[index] - self.rill_kg_m2[index] * flat_factor)
            .sum::<f64>();
        let decay_roundoff_residual_kg_m2 = gross_decay_standing_kg_m2
            + gross_decay_ridge_kg_m2.iter().sum::<f64>()
            + gross_decay_rill_kg_m2.iter().sum::<f64>()
            - rounded_decay_standing_kg_m2
            - rounded_decay_ridge_kg_m2
            - rounded_decay_rill_kg_m2;
        let mut state = Self {
            standing_kg_m2: self.standing_kg_m2 * standing_factor,
            ridge_kg_m2: std::array::from_fn(|index| {
                if index < active_count {
                    self.ridge_kg_m2[index] * flat_factor
                } else {
                    self.ridge_kg_m2[index]
                }
            }),
            rill_kg_m2: std::array::from_fn(|index| {
                if index < active_count {
                    self.rill_kg_m2[index] * flat_factor
                } else {
                    self.rill_kg_m2[index]
                }
            }),
        };
        let floor = |mass: &mut f64| {
            let addition = (CROPLAND_NUMERICAL_FLOOR_KG_M2 - *mass).max(0.0);
            *mass += addition;
            addition
        };
        let floor_added_standing_kg_m2 = floor(&mut state.standing_kg_m2);
        let mut floor_added_ridge_kg_m2 = [0.0; 3];
        let mut floor_added_rill_kg_m2 = [0.0; 3];
        for index in 0..active_count {
            floor_added_ridge_kg_m2[index] = floor(&mut state.ridge_kg_m2[index]);
            floor_added_rill_kg_m2[index] = floor(&mut state.rill_kg_m2[index]);
        }
        let before_fact = state.standing_kg_m2;
        state.standing_kg_m2 *= fact;
        let transferred = before_fact - state.standing_kg_m2;
        state.ridge_kg_m2[0] += transferred;
        state.rill_kg_m2[0] += transferred;
        validate_nonnegative_direct_m(
            "cropland_residue.standing_after_fact_kg_m2",
            state.standing_kg_m2,
        )?;
        for index in 0..active_count {
            validate_nonnegative_direct_m(
                "cropland_residue.ridge_after_fact_kg_m2",
                state.ridge_kg_m2[index],
            )?;
            validate_nonnegative_direct_m(
                "cropland_residue.rill_after_fact_kg_m2",
                state.rill_kg_m2[index],
            )?;
        }
        let flat_mass_kg_m2 = std::array::from_fn(|index| {
            if index < active_count {
                interrill_weight * state.ridge_kg_m2[index]
                    + (1.0 - interrill_weight) * state.rill_kg_m2[index]
            } else {
                0.0
            }
        });
        for mass in flat_mass_kg_m2.iter().take(active_count) {
            validate_nonnegative_direct_m("cropland_residue.flat_mass_kg_m2", *mass)?;
        }
        Ok(CroplandResidueCustodyUpdate {
            state,
            gross_decay_standing_kg_m2,
            gross_decay_ridge_kg_m2,
            gross_decay_rill_kg_m2,
            decay_roundoff_residual_kg_m2,
            floor_added_standing_kg_m2,
            floor_added_ridge_kg_m2,
            floor_added_rill_kg_m2,
            flat_mass_kg_m2,
        })
    }
}

/// Authoritative grid custody for the cropland flat-residue WCF operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CroplandResidueWaterFactorGrid {
    /// Compatibility grid: the first direct layer is the complete `.20 m`
    /// legacy tillage cell.
    CompatibilityNormalizedCell,
    /// Explicitly selected baseline-IDAT startup: the first two `.10 m`
    /// TILAGE layers are the legacy first-two-layer operands.
    SelectedStartupTillagePair,
    /// V3 native material authority: exactly four aligned `.05 m` cells
    /// covering the physical upper `.20 m` source support.
    NativeFourCellUpperTwentyCm,
}

/// One exact primitive cell of the NG51/NP25 native-liquid WCF projection.
/// This is audit custody, not a hydrology state or a frost-front estimate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeCroplandWcfCell {
    pub layer_index: u32,
    /// `st=L0-Ra`, the liquid above the instantaneous availability anchor.
    pub above_residual_liquid_m: f64,
    /// `Ra=min(L0,R0)`, retained independently of both st and R0.
    pub residual_anchor_m: f64,
    pub residual_reference_m: f64,
    pub residual_theta: f64,
    pub depth_m: f64,
    pub frozen_depth_m: f64,
    pub porosity: f64,
    pub total_liquid_contribution_m: f64,
    pub liquid_projection_residual_m: f64,
}

/// Exact native-liquid WCF projection retained by the material owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeCroplandWcf {
    pub cells: [NativeCroplandWcfCell; 4],
    pub flat_water_factor: f64,
}

/// NG51/NP25 phase-based four-cell cropland flat-residue WCF projection.
///
/// The input phases are the actual native pre-material liquid/ice state.  The
/// source layers contribute only immutable hydraulic references; in particular
/// their `theta_m` and frozen fields are deliberately not read here.
pub fn native_cropland_flat_residue_water_factor(
    phases: &[crate::native_ground::NativeGroundSoilPhase],
    parameters: &crate::native_ground::NativeGroundParameters,
    source_layers: &[DirectSubsurfaceLayerState],
) -> Result<NativeCroplandWcf, DirectRuntimeError> {
    if phases.len() < 4
        || parameters.soil_depth_m.len() < 4
        || parameters.soil_porosity.len() < 4
        || source_layers.len() < 4
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_material.upper_twenty_cm_four_cells",
        });
    }
    let mut cell_values = Vec::with_capacity(4);
    for index in 0..4 {
        let phase = &phases[index];
        let layer = &source_layers[index];
        let depth_m = parameters.soil_depth_m[index];
        let porosity = parameters.soil_porosity[index];
        let residual_reference_m = layer.residual_theta * layer.depth_m;
        let liquid_m = phase.liquid.as_kg_m2() / 1000.0;
        if !liquid_m.is_finite()
            || liquid_m < 0.0
            || !depth_m.is_finite()
            || depth_m.to_bits() != 0.05_f64.to_bits()
            || !(porosity.is_finite() && 0.0 < porosity && porosity <= 1.0)
            || layer.depth_m.to_bits() != depth_m.to_bits()
            || layer.porosity.to_bits() != porosity.to_bits()
            || !residual_reference_m.is_finite()
            || residual_reference_m < 0.0
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.upper_twenty_cm_four_cell_domain",
            });
        }
        let residual_anchor_m = liquid_m.min(residual_reference_m);
        let st = liquid_m - residual_anchor_m;
        let residual_theta = residual_anchor_m / depth_m;
        // NG51's displayed source expression.  The zero is representation
        // convention only: native ice remains in the phase snapshot.
        let frozen_depth_m = 0.0;
        let total_liquid_contribution_m = st + residual_theta * (depth_m - frozen_depth_m);
        let liquid_projection_residual_m = total_liquid_contribution_m - liquid_m;
        let residual_kg_m2 = 1000.0 * liquid_projection_residual_m;
        let bound = 1.0e-9
            + 1.0e-8 * (1000.0 * total_liquid_contribution_m.abs() + phase.liquid.as_kg_m2().abs());
        if !residual_anchor_m.is_finite()
            || !residual_theta.is_finite()
            || !total_liquid_contribution_m.is_finite()
            || !liquid_projection_residual_m.is_finite()
            || !residual_kg_m2.is_finite()
            || !bound.is_finite()
            || residual_kg_m2.abs() > bound
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.liquid_projection",
            });
        }
        cell_values.push(NativeCroplandWcfCell {
            layer_index: u32::try_from(index).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.layer_index",
                }
            })?,
            above_residual_liquid_m: st,
            residual_anchor_m,
            residual_reference_m,
            residual_theta,
            depth_m,
            frozen_depth_m,
            porosity,
            total_liquid_contribution_m,
            liquid_projection_residual_m,
        });
    }
    let cells: [NativeCroplandWcfCell; 4] =
        cell_values
            .try_into()
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_material.upper_twenty_cm_four_cells",
            })?;
    let avpor = cells
        .iter()
        .map(|cell| cell.porosity * cell.depth_m)
        .sum::<f64>()
        / 0.20;
    let optwat = 0.60 * avpor;
    let sumwat = cells
        .iter()
        .map(|cell| cell.total_liquid_contribution_m)
        .sum::<f64>()
        / 0.20;
    if !optwat.is_finite() || optwat <= 0.0 || !sumwat.is_finite() || sumwat < 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_material.wcf_projection",
        });
    }
    Ok(NativeCroplandWcf {
        cells,
        flat_water_factor: if sumwat <= optwat {
            sumwat / optwat
        } else {
            optwat / sumwat
        },
    })
}

/// Pinned `infpar.for:237-265` and `decomp.for:470-484` first-two-layer
/// liquid water and porosity calculation for cropland flat-residue WCF.
pub fn cropland_flat_residue_water_factor(
    layers: &[DirectSubsurfaceLayerState],
    grid: CroplandResidueWaterFactorGrid,
) -> Result<f64, DirectRuntimeError> {
    let selected_layers: &[DirectSubsurfaceLayerState] = match grid {
        CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell => {
            layers
                .get(..1)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "cropland_residue.first_complete_normalized_cell",
                })?
        }
        CroplandResidueWaterFactorGrid::SelectedStartupTillagePair => {
            layers
                .get(..2)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "cropland_residue.selected_startup_tillage_pair",
                })?
        }
        CroplandResidueWaterFactorGrid::NativeFourCellUpperTwentyCm => {
            layers
                .get(..4)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.upper_twenty_cm_four_cells",
                })?
        }
    };
    let expected_depth_m: f64 = match grid {
        CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell => 0.20,
        CroplandResidueWaterFactorGrid::SelectedStartupTillagePair => 0.10,
        CroplandResidueWaterFactorGrid::NativeFourCellUpperTwentyCm => 0.05,
    };
    let mut avpor_numerator = 0.0;
    let mut sumwat_numerator = 0.0;
    for layer in selected_layers {
        validate_nonnegative_direct_m("cropland_residue.layer.theta_m", layer.theta_m)?;
        validate_nonnegative_direct_m(
            "cropland_residue.layer.residual_theta",
            layer.residual_theta,
        )?;
        validate_nonnegative_direct_m("cropland_residue.layer.depth_m", layer.depth_m)?;
        validate_finite("cropland_residue.layer.porosity", layer.porosity)?;
        validate_nonnegative_direct_m(
            "cropland_residue.layer.frozen_depth_m",
            layer.frozen_depth_m,
        )?;
        if layer.depth_m.to_bits() != expected_depth_m.to_bits()
            || !(0.0 < layer.porosity && layer.porosity <= 1.0)
            || layer.frozen_depth_m > layer.depth_m
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: match grid {
                    CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell => {
                        "cropland_residue.first_complete_normalized_cell_domain"
                    }
                    CroplandResidueWaterFactorGrid::SelectedStartupTillagePair => {
                        "cropland_residue.selected_startup_tillage_pair_domain"
                    }
                    CroplandResidueWaterFactorGrid::NativeFourCellUpperTwentyCm => {
                        "native_material.upper_twenty_cm_four_cell_domain"
                    }
                },
            });
        }
        avpor_numerator += layer.porosity * layer.depth_m;
        sumwat_numerator +=
            layer.theta_m + layer.residual_theta * (layer.depth_m - layer.frozen_depth_m);
    }
    let avpor = avpor_numerator / 0.20;
    let optwat = 0.60 * avpor;
    if !optwat.is_finite() || optwat <= 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "cropland_residue.optwat",
        });
    }
    let sumwat = sumwat_numerator / 0.20;
    validate_nonnegative_direct_m("cropland_residue.sumwat", sumwat)?;
    Ok(if sumwat <= optwat {
        sumwat / optwat
    } else {
        optwat / sumwat
    })
}

/// Baseline cropland environmental factors: rainfall for standing, canonical
/// normalized-cell liquid water for flat residue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CroplandResidueEnvironments {
    pub temperature_factor: f64,
    pub standing_water_factor: f64,
    pub flat_water_factor: f64,
    pub standing_environment: f64,
    pub flat_environment: f64,
}

/// Preserve the established standing/flat environment API. Native auditing
/// uses the same calculation and retains its intermediate factors.
pub fn cropland_residue_environments(
    temperature_max_c: f64,
    temperature_min_c: f64,
    precipitation_m: f64,
    flat_water_factor: f64,
) -> Result<(f64, f64), DirectRuntimeError> {
    let audit = cropland_residue_environment_audit(
        temperature_max_c,
        temperature_min_c,
        precipitation_m,
        flat_water_factor,
    )?;
    Ok((audit.standing_environment, audit.flat_environment))
}

pub fn cropland_residue_environment_audit(
    temperature_max_c: f64,
    temperature_min_c: f64,
    precipitation_m: f64,
    flat_water_factor: f64,
) -> Result<CroplandResidueEnvironments, DirectRuntimeError> {
    validate_finite("cropland_residue.temperature_max_c", temperature_max_c)?;
    validate_finite("cropland_residue.temperature_min_c", temperature_min_c)?;
    validate_nonnegative_direct_m("cropland_residue.precipitation_m", precipitation_m)?;
    validate_unit_fraction("cropland_residue.flat_water_factor", flat_water_factor)?;
    let temperature_factor = cropland_temperature_factor(temperature_max_c, temperature_min_c)?;
    let tave = f64::midpoint(temperature_max_c, temperature_min_c);
    let standing_water_factor = if tave <= 0.0 {
        0.0
    } else {
        (precipitation_m / STANDING_RAIN_SATURATION_M).min(1.0)
    };
    validate_unit_fraction(
        "cropland_residue.standing_water_factor",
        standing_water_factor,
    )?;
    Ok(CroplandResidueEnvironments {
        temperature_factor,
        standing_water_factor,
        flat_water_factor,
        standing_environment: temperature_factor.min(standing_water_factor),
        flat_environment: temperature_factor.min(flat_water_factor),
    })
}

impl DirectDayFrame {
    pub fn run_r5c_decomposition_phase(
        &mut self,
    ) -> Result<DirectDecompositionSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        DIRECT_AUDIT.record_direct_phase_entry();

        let decomposition = self.compute_r5c_decomposition()?;
        DIRECT_AUDIT.record_direct_compute_operation();

        *self.decomposition_inputs = DirectDecompositionInputs::from_frame(self)?;
        self.decomposition = decomposition;
        DIRECT_AUDIT.record_direct_state_mutation();

        self.decomposition_downstream_operands =
            DirectDecompositionDownstreamOperands::from(decomposition);
        DIRECT_AUDIT.record_downstream_operand_production();

        let decomposition_shadow_projection = DirectDecompositionShadowProjection {
            lane_index: self.lane_index,
            day_index: self.day_index,
            active_context: decomposition.active_context,
            active_action: decomposition.active_action,
            surface_litter_input_kg_m2: decomposition.surface_litter_input_kg_m2,
            surface_residue_kg_m2: self.decomposition_downstream_operands.surface_residue_kg_m2,
            root_residue_kg_m2: self.decomposition_downstream_operands.root_residue_kg_m2,
            residue_depth_m: self.decomposition_downstream_operands.residue_depth_m,
            environment_index: self.decomposition_downstream_operands.environment_index,
            surface_decay_factor: self.decomposition_downstream_operands.surface_decay_factor,
            root_decay_factor: self.decomposition_downstream_operands.root_decay_factor,
        };
        self.decomposition_shadow_projection = Some(decomposition_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();

        Ok(DirectDecompositionSpanReport {
            phase_count: DIRECT_R5C_DECOMPOSITION_PHASE_SPAN_COUNT,
            phase_entry_count: 1,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            decomposition_shadow_projection,
        })
    }

    pub fn run_r5c_residue_partition_phase(
        &mut self,
    ) -> Result<DirectResiduePartitionSpanReport, DirectRuntimeError> {
        DIRECT_AUDIT.record_phase_span_run();
        DIRECT_AUDIT.record_direct_phase_entry();

        let residue_partition = self.compute_r5c_residue_partition()?;
        DIRECT_AUDIT.record_direct_compute_operation();

        self.residue_partition_inputs = DirectResiduePartitionInputs::from_frame(self)?;
        self.residue_partition = residue_partition;
        DIRECT_AUDIT.record_direct_state_mutation();

        self.residue_partition_downstream_operands =
            DirectResiduePartitionDownstreamOperands::from(residue_partition);
        DIRECT_AUDIT.record_downstream_operand_production();

        let residue_partition_shadow_projection = DirectResiduePartitionShadowProjection {
            lane_index: self.lane_index,
            day_index: self.day_index,
            standing_residue_kg_m2: self
                .residue_partition_downstream_operands
                .standing_residue_kg_m2,
            flat_residue_kg_m2: self
                .residue_partition_downstream_operands
                .flat_residue_kg_m2,
            buried_residue_kg_m2: self
                .residue_partition_downstream_operands
                .buried_residue_kg_m2,
            root_residue_kg_m2: self
                .residue_partition_downstream_operands
                .root_residue_kg_m2,
            total_residue_kg_m2: self
                .residue_partition_downstream_operands
                .total_residue_kg_m2,
            cover_fraction: self.residue_partition_downstream_operands.cover_fraction,
        };
        self.residue_partition_shadow_projection = Some(residue_partition_shadow_projection);
        DIRECT_AUDIT.record_shadow_projection();

        Ok(DirectResiduePartitionSpanReport {
            phase_count: DIRECT_R5C_RESIDUE_PARTITION_PHASE_SPAN_COUNT,
            phase_entry_count: 1,
            direct_compute_count: 1,
            state_mutation_count: 1,
            downstream_operand_count: 1,
            shadow_projection_count: 1,
            compatibility_edge_invocation_count: 0,
            residue_partition_shadow_projection,
        })
    }

    fn compute_r5c_decomposition(&self) -> Result<DirectDecompositionState, DirectRuntimeError> {
        if self.storage_bounds_shadow_projection.is_none() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R5B storage bounds phase",
            });
        }
        let inputs = DirectDecompositionInputs::from_frame(self)?;
        inputs.compute_state()
    }

    fn compute_r5c_residue_partition(
        &self,
    ) -> Result<DirectResiduePartitionState, DirectRuntimeError> {
        if self.decomposition_shadow_projection.is_none() {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R5C decomposition transition",
            });
        }

        let inputs = DirectResiduePartitionInputs::from_frame(self)?;
        let producer_cohort_count = match &self.decomposition_inputs.custody_regime {
            DirectResidueCustodyRegime::Native => 0,
            DirectResidueCustodyRegime::Cropland {
                active_cohort_count,
                ..
            } => *active_cohort_count,
        };
        if inputs.cropland_active_cohort_count != producer_cohort_count {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "residue_partition.cropland_active_cohort_count_mismatch",
            });
        }
        // `cv` custody is standing `rmagt` plus the area-weighted flat
        // `rmogt` cohort.  The legacy surface/submerged seed is deliberately
        // not an alias for either contributor.
        let flat_residue_kg_m2 = inputs.flat_residue_offset_kg_m2
            + inputs.rescov_interrill_weight
                * self
                    .decomposition_downstream_operands
                    .interrill_ground_residue_kg_m2
            + (1.0 - inputs.rescov_interrill_weight)
                * self
                    .decomposition_downstream_operands
                    .rill_ground_residue_kg_m2;
        validate_nonnegative_direct_m("residue_partition.flat_residue_kg_m2", flat_residue_kg_m2)?;

        let root_residue_kg_m2 = self.decomposition_downstream_operands.root_residue_kg_m2;
        validate_nonnegative_direct_m("residue_partition.root_residue_kg_m2", root_residue_kg_m2)?;

        let total_residue_kg_m2 = inputs.standing_residue_kg_m2
            + flat_residue_kg_m2
            + inputs.buried_residue_kg_m2
            + root_residue_kg_m2;
        validate_nonnegative_direct_m(
            "residue_partition.total_residue_kg_m2",
            total_residue_kg_m2,
        )?;

        let downstream = &self.decomposition_downstream_operands;
        let (interrill_cover_fraction, rill_cover_fraction) = if inputs.cropland_active_cohort_count
            == 0
        {
            (
                residue_ground_cover_fraction(
                    downstream.residue_cover_factor,
                    downstream.interrill_ground_residue_kg_m2,
                )?,
                residue_ground_cover_fraction(
                    downstream.residue_cover_factor,
                    downstream.rill_ground_residue_kg_m2,
                )?,
            )
        } else {
            let active = usize::from(inputs.cropland_active_cohort_count);
            let custody = self.decomposition.cropland_custody_update.ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "R5C cropland residue custody update",
                },
            )?;
            let ridge_exponent = (0..active)
                .map(|index| {
                    inputs.cropland_cover_factors[index] * custody.state.ridge_kg_m2[index]
                })
                .sum::<f64>();
            let rill_exponent = (0..active)
                .map(|index| inputs.cropland_cover_factors[index] * custody.state.rill_kg_m2[index])
                .sum::<f64>();
            validate_nonnegative_direct_m(
                "residue_partition.cropland_ridge_cover_exponent",
                ridge_exponent,
            )?;
            validate_nonnegative_direct_m(
                "residue_partition.cropland_rill_cover_exponent",
                rill_exponent,
            )?;
            (
                (1.0 - (-ridge_exponent).exp()).clamp(0.0, 0.999),
                (1.0 - (-rill_exponent).exp()).clamp(0.0, 0.999),
            )
        };

        // `covcal.for:176`: the published composite is the legacy
        // `rescov` area-weighted blend of the two covers. The weight is
        // fail-closed to [0, 1] at the input boundary (`validate`), so no
        // silent canonicalization happens here.
        let weight = inputs.rescov_interrill_weight;
        let composite_cover_fraction =
            weight * interrill_cover_fraction + (1.0 - weight) * rill_cover_fraction;
        validate_unit_fraction(
            "residue_partition.composite_cover_fraction",
            composite_cover_fraction,
        )?;

        Ok(DirectResiduePartitionState {
            standing_residue_kg_m2: inputs.standing_residue_kg_m2,
            interrill_cover_fraction,
            rill_cover_fraction,
            flat_residue_kg_m2,
            buried_residue_kg_m2: inputs.buried_residue_kg_m2,
            root_residue_kg_m2,
            total_residue_kg_m2,
            cover_fraction: composite_cover_fraction,
        })
    }
}

fn decomposition_temperature_factor(
    inputs: &DirectDecompositionInputs,
) -> Result<f64, DirectRuntimeError> {
    let tave = f64::midpoint(inputs.temperature_max_c, inputs.temperature_min_c);
    validate_finite("decomposition.average_temperature_c", tave)?;
    let tmpfac =
        if tave <= -DECOMPOSITION_TEMP_OFFSET_C || tave >= DECOMPOSITION_TEMP_ACTIVE_UPPER_C {
            0.0
        } else {
            let t1 = (tave + DECOMPOSITION_TEMP_OFFSET_C).powi(2);
            let numerator = t1 * (2.0 * DECOMPOSITION_TEMP_T2 - t1);
            let denominator = DECOMPOSITION_TEMP_T2.powi(2);
            validate_finite("decomposition.temperature_factor_numerator", numerator)?;
            numerator / denominator
        };
    validate_unit_fraction("decomposition.temperature_factor", tmpfac)?;
    Ok(tmpfac)
}

pub(crate) fn cropland_temperature_factor(
    temperature_max_c: f64,
    temperature_min_c: f64,
) -> Result<f64, DirectRuntimeError> {
    decomposition_temperature_factor(&DirectDecompositionInputs {
        temperature_max_c,
        temperature_min_c,
        ..DirectDecompositionInputs::zero()
    })
}

fn standing_surface_water_factor(
    inputs: &DirectDecompositionInputs,
) -> Result<f64, DirectRuntimeError> {
    let tave = f64::midpoint(inputs.temperature_max_c, inputs.temperature_min_c);
    validate_finite("decomposition.average_temperature_c", tave)?;
    let swatfc = if tave <= 0.0 {
        0.0
    } else if inputs.precipitation_m < STANDING_RAIN_SATURATION_M {
        inputs.precipitation_m / STANDING_RAIN_SATURATION_M
    } else {
        1.0
    };
    validate_unit_fraction("decomposition.surface_water_factor", swatfc)?;
    Ok(swatfc)
}

fn decay_factor(
    field: &'static str,
    environment_index: f64,
    decomposition_rate: f64,
) -> Result<f64, DirectRuntimeError> {
    let exponent = -environment_index * decomposition_rate;
    validate_finite(field, exponent)?;
    let factor = exponent.exp();
    validate_unit_fraction(field, factor)?;
    Ok(factor)
}

fn apply_decomposition_action(
    inputs: &DirectDecompositionInputs,
    mut surface_residue_kg_m2: f64,
    mut root_residue_kg_m2: f64,
) -> Result<(f64, f64), DirectRuntimeError> {
    match inputs.active_context {
        DirectDecompositionActiveContext::AnnualOrFallow { .. } => match inputs.active_action {
            DirectDecompositionAction::Burn => {
                surface_residue_kg_m2 *= 1.0 - inputs.burn_surface_fraction;
            }
            DirectDecompositionAction::Remove => {
                surface_residue_kg_m2 *= 1.0 - inputs.remove_surface_fraction;
            }
            DirectDecompositionAction::Cut => {
                let transfer = surface_residue_kg_m2 * inputs.cut_transfer_fraction;
                validate_nonnegative_direct_m("decomposition.cut_transfer_kg_m2", transfer)?;
                surface_residue_kg_m2 -= transfer;
                root_residue_kg_m2 += transfer;
            }
            DirectDecompositionAction::None
            | DirectDecompositionAction::Herbicide
            | DirectDecompositionAction::Silage => {}
            DirectDecompositionAction::Grazing => {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "decomposition.active_action",
                });
            }
        },
        DirectDecompositionActiveContext::Perennial { .. } => match inputs.active_action {
            DirectDecompositionAction::Grazing => {
                surface_residue_kg_m2 *= 1.0 - inputs.grazing_digest_fraction;
            }
            DirectDecompositionAction::None | DirectDecompositionAction::Cut => {}
            DirectDecompositionAction::Herbicide
            | DirectDecompositionAction::Burn
            | DirectDecompositionAction::Silage
            | DirectDecompositionAction::Remove => {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "decomposition.active_action",
                });
            }
        },
        DirectDecompositionActiveContext::Inactive
        | DirectDecompositionActiveContext::Missing
        | DirectDecompositionActiveContext::Ambiguous => {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "decomposition.active_context",
            });
        }
    }

    validate_finite("decomposition.surface_residue_kg_m2", surface_residue_kg_m2)?;
    validate_finite("decomposition.root_residue_kg_m2", root_residue_kg_m2)?;
    Ok((surface_residue_kg_m2, root_residue_kg_m2))
}

/// Ground-pool action rules (`decomp.for`): burn/remove/graze fractions
/// apply to `rigrm`/`rilrm`; **Cut ADDS the cut material to both ground
/// pools** (`decomp.for:689-693` — `rilrm/rigrm/rmogt += tmpvr4`). Our
/// pool topology has no standing mat, so the cut-mass basis is the
/// surface-pool transfer (`surface·cut_transfer_fraction`) — a labeled
/// mapping; the ground-pool RULE (addition to both) is source-true.
fn apply_ground_pool_action(
    inputs: &DirectDecompositionInputs,
    mut pool_kg_m2: f64,
    cut_mass_kg_m2: f64,
) -> Result<f64, DirectRuntimeError> {
    match inputs.active_action {
        DirectDecompositionAction::Burn => {
            pool_kg_m2 *= 1.0 - inputs.burn_surface_fraction;
        }
        DirectDecompositionAction::Remove => {
            pool_kg_m2 *= 1.0 - inputs.remove_surface_fraction;
        }
        DirectDecompositionAction::Grazing => {
            pool_kg_m2 *= 1.0 - inputs.grazing_digest_fraction;
        }
        DirectDecompositionAction::Cut => {
            pool_kg_m2 += cut_mass_kg_m2;
        }
        DirectDecompositionAction::None
        | DirectDecompositionAction::Herbicide
        | DirectDecompositionAction::Silage => {}
    }
    validate_nonnegative_direct_m("decomposition.ground_pool_kg_m2", pool_kg_m2)?;
    Ok(pool_kg_m2)
}

/// `covcal.for:160-176`: cover from a ground pool —
/// `1 − exp(−cf·mass)`, clamped to `[0, 0.999]`. The standing-mat
/// `strcov` term is 0 (the standing pool is not yet modeled; the term is
/// additive-only, so its absence is conservative in the fail-direction
/// of the `GAP-SED-009` defect).
pub fn residue_ground_cover_fraction(
    cover_factor: f64,
    ground_residue_kg_m2: f64,
) -> Result<f64, DirectRuntimeError> {
    validate_finite("residue_cover.cover_factor", cover_factor)?;
    validate_nonnegative_direct_m("residue_cover.ground_residue_kg_m2", ground_residue_kg_m2)?;
    if cover_factor < 0.0 {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "residue_cover.cover_factor",
        });
    }
    let cover = 1.0 - (-cover_factor * ground_residue_kg_m2).exp();
    Ok(cover.clamp(0.0, 0.999))
}

fn validate_unit_fraction(field: &'static str, value: f64) -> Result<(), DirectRuntimeError> {
    validate_finite(field, value)?;
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else if value < 0.0 {
        Err(DirectRuntimeError::NegativeDirectValue { field })
    } else {
        Err(DirectRuntimeError::DirectDomainViolation { field })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectDecompositionActiveContext {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectDecompositionAction {
    None,
    Herbicide,
    Burn,
    Silage,
    Cut,
    Remove,
    Grazing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDecompositionInputs {
    pub active_context: DirectDecompositionActiveContext,
    pub active_action: DirectDecompositionAction,
    pub residue_type_selector: f64,
    pub surface_residue_seed_kg_m2: f64,
    /// Ground-cover authority (E.5 `GAP-SED-009` closure): the interrill
    /// and rill ground-residue pools (`init1.for:295-297` lineage — day-0
    /// back-derived from the declared IC covers; day-N carried from the
    /// prior day's state) and the residue-type cover factor
    /// (`cf(iresd)`), the `covcal.for` operands.
    pub interrill_ground_seed_kg_m2: f64,
    pub rill_ground_seed_kg_m2: f64,
    pub residue_cover_factor: f64,
    pub root_residue_seed_kg_m2: f64,
    pub surface_litter_input_kg_m2: f64,
    pub residue_depth_conversion_m_per_kg_m2: f64,
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    pub precipitation_m: f64,
    pub water_stress_fraction: f64,
    pub surface_decomposition_rate: f64,
    pub root_decomposition_rate: f64,
    pub burn_surface_fraction: f64,
    pub remove_surface_fraction: f64,
    pub cut_transfer_fraction: f64,
    pub grazing_digest_fraction: f64,
    pub custody_regime: DirectResidueCustodyRegime,
}

impl DirectDecompositionInputs {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            active_context: DirectDecompositionActiveContext::Inactive,
            active_action: DirectDecompositionAction::None,
            residue_type_selector: 0.0,
            surface_residue_seed_kg_m2: 0.0,
            interrill_ground_seed_kg_m2: 0.0,
            rill_ground_seed_kg_m2: 0.0,
            residue_cover_factor: 0.0,
            root_residue_seed_kg_m2: 0.0,
            surface_litter_input_kg_m2: 0.0,
            residue_depth_conversion_m_per_kg_m2: 0.0,
            temperature_max_c: 0.0,
            temperature_min_c: 0.0,
            precipitation_m: 0.0,
            water_stress_fraction: 0.0,
            surface_decomposition_rate: 0.0,
            root_decomposition_rate: 0.0,
            burn_surface_fraction: 0.0,
            remove_surface_fraction: 0.0,
            cut_transfer_fraction: 0.0,
            grazing_digest_fraction: 0.0,
            custody_regime: DirectResidueCustodyRegime::Native,
        }
    }

    fn from_frame(frame: &DirectDayFrame) -> Result<Self, DirectRuntimeError> {
        frame.decomposition_inputs.validate()?;
        Ok(*frame.decomposition_inputs)
    }

    fn validate(self) -> Result<(), DirectRuntimeError> {
        self.validate_active_context()?;
        self.validate_action_domain()?;
        self.validate_pool_and_rate_domain()
    }

    pub fn compute_state(self) -> Result<DirectDecompositionState, DirectRuntimeError> {
        self.validate()?;

        if self.active_context == DirectDecompositionActiveContext::Inactive {
            let mut state = DirectDecompositionState::inactive(&self);
            if let Some((update, active)) = self.cropland_custody_update()? {
                apply_cropland_ground_custody(&mut state, update, active)?;
            }
            return Ok(state);
        }

        let temperature_factor = decomposition_temperature_factor(&self)?;
        let surface_water_factor = standing_surface_water_factor(&self)?;
        let flat_water_factor = self.water_stress_fraction;
        let environmental_index = temperature_factor.min(flat_water_factor);
        validate_unit_fraction("decomposition.environment_index", environmental_index)?;

        let surface_decay_factor = decay_factor(
            "decomposition.surface_decay_factor",
            environmental_index,
            self.surface_decomposition_rate,
        )?;
        let root_decay_factor = decay_factor(
            "decomposition.root_decay_factor",
            environmental_index,
            self.root_decomposition_rate,
        )?;

        let surface_before_decay =
            self.surface_residue_seed_kg_m2 + self.surface_litter_input_kg_m2;
        validate_nonnegative_direct_m(
            "decomposition.surface_before_decay_kg_m2",
            surface_before_decay,
        )?;
        let surface_after_decay = surface_before_decay * surface_decay_factor;
        let root_after_decay = self.root_residue_seed_kg_m2 * root_decay_factor;
        let (surface_residue_kg_m2, root_residue_kg_m2) =
            apply_decomposition_action(&self, surface_after_decay, root_after_decay)?;
        // Ground pools (`decomp.for` applies the identical decay law to
        // `rigrm`/`rilrm`; surface-litter fall lands on interrill and
        // rill areas alike): litter + decay + the ground-affecting
        // actions (Burn/Remove/Grazing fractions; Cut ADDS the cut
        // mass to both pools, `decomp.for:689-693`).
        let ground_cut_mass_kg_m2 = if self.active_action == DirectDecompositionAction::Cut {
            surface_after_decay * self.cut_transfer_fraction
        } else {
            0.0
        };
        let interrill_ground_residue_kg_m2 = apply_ground_pool_action(
            &self,
            (self.interrill_ground_seed_kg_m2 + self.surface_litter_input_kg_m2)
                * surface_decay_factor,
            ground_cut_mass_kg_m2,
        )?;
        let rill_ground_residue_kg_m2 = apply_ground_pool_action(
            &self,
            (self.rill_ground_seed_kg_m2 + self.surface_litter_input_kg_m2) * surface_decay_factor,
            ground_cut_mass_kg_m2,
        )?;
        let residue_depth_m = surface_residue_kg_m2 * self.residue_depth_conversion_m_per_kg_m2;

        validate_nonnegative_direct_m(
            "decomposition.surface_residue_kg_m2",
            surface_residue_kg_m2,
        )?;
        validate_nonnegative_direct_m("decomposition.root_residue_kg_m2", root_residue_kg_m2)?;
        validate_nonnegative_direct_m("decomposition.residue_depth_m", residue_depth_m)?;

        let mut state = DirectDecompositionState {
            active_context: self.active_context,
            active_action: self.active_action,
            residue_type_selector: self.residue_type_selector,
            surface_residue_seed_kg_m2: self.surface_residue_seed_kg_m2,
            root_residue_seed_kg_m2: self.root_residue_seed_kg_m2,
            surface_litter_input_kg_m2: self.surface_litter_input_kg_m2,
            residue_depth_conversion_m_per_kg_m2: self.residue_depth_conversion_m_per_kg_m2,
            temperature_factor,
            surface_water_factor,
            flat_water_factor,
            environment_index: environmental_index,
            surface_decay_factor,
            root_decay_factor,
            surface_residue_kg_m2,
            root_residue_kg_m2,
            interrill_ground_residue_kg_m2,
            rill_ground_residue_kg_m2,
            residue_cover_factor: self.residue_cover_factor,
            residue_depth_m,
            cropland_custody_update: None,
        };
        if let Some((update, active)) = self.cropland_custody_update()? {
            apply_cropland_ground_custody(&mut state, update, active)?;
        }
        Ok(state)
    }

    fn cropland_custody_update(
        self,
    ) -> Result<Option<(CroplandResidueCustodyUpdate, usize)>, DirectRuntimeError> {
        let DirectResidueCustodyRegime::Cropland {
            state_before,
            residue_ids,
            oratea,
            fact,
            standing_environment,
            flat_environment,
            interrill_weight,
            active_cohort_count,
        } = self.custody_regime
        else {
            return Ok(None);
        };
        let active = usize::from(active_cohort_count);
        if active == 0
            || active > 3
            || residue_ids[..active].contains(&0)
            || residue_ids[active..].iter().any(|id| *id != 0)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "cropland_residue.ids",
            });
        }
        state_before
            .advance(
                standing_environment,
                flat_environment,
                oratea[0],
                fact,
                interrill_weight,
                active_cohort_count,
            )
            .map(|update| Some((update, active)))
    }

    fn validate_active_context(self) -> Result<(), DirectRuntimeError> {
        match self.active_context {
            DirectDecompositionActiveContext::Inactive => {
                if self.active_action == DirectDecompositionAction::None {
                    Ok(())
                } else {
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "decomposition.active_action",
                    })
                }
            }
            DirectDecompositionActiveContext::AnnualOrFallow {
                runtime_day_of_year,
                ..
            }
            | DirectDecompositionActiveContext::Perennial {
                runtime_day_of_year,
                ..
            } => {
                if (1..=366).contains(&runtime_day_of_year) {
                    Ok(())
                } else {
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "decomposition.runtime_day_of_year",
                    })
                }
            }
            DirectDecompositionActiveContext::Missing
            | DirectDecompositionActiveContext::Ambiguous => {
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "decomposition.active_context",
                })
            }
        }
    }

    fn validate_action_domain(self) -> Result<(), DirectRuntimeError> {
        validate_unit_fraction(
            "decomposition.burn_surface_fraction",
            self.burn_surface_fraction,
        )?;
        validate_unit_fraction(
            "decomposition.remove_surface_fraction",
            self.remove_surface_fraction,
        )?;
        validate_unit_fraction(
            "decomposition.cut_transfer_fraction",
            self.cut_transfer_fraction,
        )?;
        validate_unit_fraction(
            "decomposition.grazing_digest_fraction",
            self.grazing_digest_fraction,
        )
    }

    fn validate_pool_and_rate_domain(self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m("decomposition.iresd_seed", self.residue_type_selector)?;
        validate_nonnegative_direct_m(
            "decomposition.surface_residue_seed_kg_m2",
            self.surface_residue_seed_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.root_residue_seed_kg_m2",
            self.root_residue_seed_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.surface_litter_input_kg_m2",
            self.surface_litter_input_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.interrill_ground_seed_kg_m2",
            self.interrill_ground_seed_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.rill_ground_seed_kg_m2",
            self.rill_ground_seed_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.residue_cover_factor",
            self.residue_cover_factor,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.residue_depth_conversion_m_per_kg_m2",
            self.residue_depth_conversion_m_per_kg_m2,
        )?;
        validate_finite("decomposition.temperature_max_c", self.temperature_max_c)?;
        validate_finite("decomposition.temperature_min_c", self.temperature_min_c)?;
        validate_nonnegative_direct_m("decomposition.precipitation_m", self.precipitation_m)?;
        validate_unit_fraction(
            "decomposition.water_stress_fraction",
            self.water_stress_fraction,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.surface_decomposition_rate",
            self.surface_decomposition_rate,
        )?;
        validate_nonnegative_direct_m(
            "decomposition.root_decomposition_rate",
            self.root_decomposition_rate,
        )
    }
}

fn apply_cropland_ground_custody(
    state: &mut DirectDecompositionState,
    update: CroplandResidueCustodyUpdate,
    active: usize,
) -> Result<(), DirectRuntimeError> {
    state.interrill_ground_residue_kg_m2 = update.state.ridge_kg_m2[..active].iter().sum();
    state.rill_ground_residue_kg_m2 = update.state.rill_kg_m2[..active].iter().sum();
    validate_nonnegative_direct_m(
        "cropland_residue.active_ridge_sum",
        state.interrill_ground_residue_kg_m2,
    )?;
    validate_nonnegative_direct_m(
        "cropland_residue.active_rill_sum",
        state.rill_ground_residue_kg_m2,
    )?;
    state.cropland_custody_update = Some(update);
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDecompositionState {
    pub active_context: DirectDecompositionActiveContext,
    pub active_action: DirectDecompositionAction,
    pub residue_type_selector: f64,
    pub surface_residue_seed_kg_m2: f64,
    pub root_residue_seed_kg_m2: f64,
    pub surface_litter_input_kg_m2: f64,
    pub residue_depth_conversion_m_per_kg_m2: f64,
    pub temperature_factor: f64,
    pub surface_water_factor: f64,
    pub flat_water_factor: f64,
    pub environment_index: f64,
    pub surface_decay_factor: f64,
    pub root_decay_factor: f64,
    pub surface_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    /// Evolved ground pools + the cover factor (`covcal` operands).
    pub interrill_ground_residue_kg_m2: f64,
    pub rill_ground_residue_kg_m2: f64,
    pub residue_cover_factor: f64,
    pub residue_depth_m: f64,
    pub cropland_custody_update: Option<CroplandResidueCustodyUpdate>,
}

impl DirectDecompositionState {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            active_context: DirectDecompositionActiveContext::Inactive,
            active_action: DirectDecompositionAction::None,
            residue_type_selector: 0.0,
            surface_residue_seed_kg_m2: 0.0,
            root_residue_seed_kg_m2: 0.0,
            surface_litter_input_kg_m2: 0.0,
            residue_depth_conversion_m_per_kg_m2: 0.0,
            temperature_factor: 0.0,
            surface_water_factor: 0.0,
            flat_water_factor: 0.0,
            environment_index: 0.0,
            surface_decay_factor: 1.0,
            root_decay_factor: 1.0,
            surface_residue_kg_m2: 0.0,
            root_residue_kg_m2: 0.0,
            interrill_ground_residue_kg_m2: 0.0,
            rill_ground_residue_kg_m2: 0.0,
            residue_cover_factor: 0.0,
            residue_depth_m: 0.0,
            cropland_custody_update: None,
        }
    }

    #[must_use]
    fn inactive(inputs: &DirectDecompositionInputs) -> Self {
        Self {
            active_context: inputs.active_context,
            active_action: inputs.active_action,
            residue_type_selector: inputs.residue_type_selector,
            surface_residue_seed_kg_m2: inputs.surface_residue_seed_kg_m2,
            root_residue_seed_kg_m2: inputs.root_residue_seed_kg_m2,
            surface_litter_input_kg_m2: inputs.surface_litter_input_kg_m2,
            residue_depth_conversion_m_per_kg_m2: inputs.residue_depth_conversion_m_per_kg_m2,
            temperature_factor: 0.0,
            surface_water_factor: 0.0,
            flat_water_factor: inputs.water_stress_fraction,
            environment_index: 0.0,
            surface_decay_factor: 1.0,
            root_decay_factor: 1.0,
            surface_residue_kg_m2: inputs.surface_residue_seed_kg_m2,
            root_residue_kg_m2: inputs.root_residue_seed_kg_m2,
            interrill_ground_residue_kg_m2: inputs.interrill_ground_seed_kg_m2,
            rill_ground_residue_kg_m2: inputs.rill_ground_seed_kg_m2,
            residue_cover_factor: inputs.residue_cover_factor,
            residue_depth_m: inputs.surface_residue_seed_kg_m2
                * inputs.residue_depth_conversion_m_per_kg_m2,
            cropland_custody_update: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDecompositionDownstreamOperands {
    pub active_context: DirectDecompositionActiveContext,
    pub active_action: DirectDecompositionAction,
    pub residue_type_selector: f64,
    pub surface_litter_input_kg_m2: f64,
    pub surface_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    pub interrill_ground_residue_kg_m2: f64,
    pub rill_ground_residue_kg_m2: f64,
    pub residue_cover_factor: f64,
    pub residue_depth_m: f64,
    pub temperature_factor: f64,
    pub surface_water_factor: f64,
    pub flat_water_factor: f64,
    pub environment_index: f64,
    pub surface_decay_factor: f64,
    pub root_decay_factor: f64,
}

impl DirectDecompositionDownstreamOperands {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            interrill_ground_residue_kg_m2: 0.0,
            rill_ground_residue_kg_m2: 0.0,
            residue_cover_factor: 0.0,
            active_context: DirectDecompositionActiveContext::Inactive,
            active_action: DirectDecompositionAction::None,
            residue_type_selector: 0.0,
            surface_litter_input_kg_m2: 0.0,
            surface_residue_kg_m2: 0.0,
            root_residue_kg_m2: 0.0,
            residue_depth_m: 0.0,
            temperature_factor: 0.0,
            surface_water_factor: 0.0,
            flat_water_factor: 0.0,
            environment_index: 0.0,
            surface_decay_factor: 1.0,
            root_decay_factor: 1.0,
        }
    }
}

impl From<DirectDecompositionState> for DirectDecompositionDownstreamOperands {
    fn from(state: DirectDecompositionState) -> Self {
        Self {
            active_context: state.active_context,
            active_action: state.active_action,
            residue_type_selector: state.residue_type_selector,
            surface_litter_input_kg_m2: state.surface_litter_input_kg_m2,
            surface_residue_kg_m2: state.surface_residue_kg_m2,
            root_residue_kg_m2: state.root_residue_kg_m2,
            interrill_ground_residue_kg_m2: state.interrill_ground_residue_kg_m2,
            rill_ground_residue_kg_m2: state.rill_ground_residue_kg_m2,
            residue_cover_factor: state.residue_cover_factor,
            residue_depth_m: state.residue_depth_m,
            temperature_factor: state.temperature_factor,
            surface_water_factor: state.surface_water_factor,
            flat_water_factor: state.flat_water_factor,
            environment_index: state.environment_index,
            surface_decay_factor: state.surface_decay_factor,
            root_decay_factor: state.root_decay_factor,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDecompositionShadowProjection {
    pub lane_index: usize,
    pub day_index: usize,
    pub active_context: DirectDecompositionActiveContext,
    pub active_action: DirectDecompositionAction,
    pub surface_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    pub surface_litter_input_kg_m2: f64,
    pub residue_depth_m: f64,
    pub environment_index: f64,
    pub surface_decay_factor: f64,
    pub root_decay_factor: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDecompositionSpanReport {
    pub phase_count: usize,
    pub phase_entry_count: u64,
    pub direct_compute_count: u64,
    pub state_mutation_count: u64,
    pub downstream_operand_count: u64,
    pub shadow_projection_count: u64,
    pub compatibility_edge_invocation_count: u64,
    pub decomposition_shadow_projection: DirectDecompositionShadowProjection,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectResiduePartitionInputs {
    pub standing_residue_kg_m2: f64,
    pub flat_residue_offset_kg_m2: f64,
    pub buried_residue_kg_m2: f64,
    pub cover_fraction: f64,
    /// `covcal.for:176` `rescov` interrill area weight
    /// `(rspace − width)/rspace`; the composite cover is
    /// `w·inrcov + (1−w)·rilcov`.
    pub rescov_interrill_weight: f64,
    /// Cropland `covcal.for:153-158` operands.  These remain regional
    /// cohorts through exponentiation; they are never collapsed to one CF.
    pub cropland_cover_factors: [f64; 3],
    pub cropland_active_cohort_count: u8,
}

impl DirectResiduePartitionInputs {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            standing_residue_kg_m2: 0.0,
            flat_residue_offset_kg_m2: 0.0,
            buried_residue_kg_m2: 0.0,
            cover_fraction: 0.0,
            rescov_interrill_weight: 0.0,
            cropland_cover_factors: [0.0; 3],
            cropland_active_cohort_count: 0,
        }
    }

    fn from_frame(frame: &DirectDayFrame) -> Result<Self, DirectRuntimeError> {
        frame.residue_partition_inputs.validate()?;
        Ok(frame.residue_partition_inputs)
    }

    fn validate(self) -> Result<(), DirectRuntimeError> {
        validate_nonnegative_direct_m(
            "residue_partition.standing_residue_kg_m2",
            self.standing_residue_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "residue_partition.flat_residue_offset_kg_m2",
            self.flat_residue_offset_kg_m2,
        )?;
        validate_nonnegative_direct_m(
            "residue_partition.buried_residue_kg_m2",
            self.buried_residue_kg_m2,
        )?;
        validate_unit_fraction("residue_partition.cover_fraction", self.cover_fraction)?;
        validate_unit_fraction(
            "residue_partition.rescov_interrill_weight",
            self.rescov_interrill_weight,
        )?;
        if self.cropland_active_cohort_count > 3 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "residue_partition.cropland_active_cohort_count",
            });
        }
        let active = usize::from(self.cropland_active_cohort_count);
        for index in 0..active {
            validate_nonnegative_direct_m(
                "residue_partition.cropland_cover_factor",
                self.cropland_cover_factors[index],
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectResiduePartitionState {
    pub standing_residue_kg_m2: f64,
    /// `covcal.for` covers from the evolved ground pools (E.5
    /// `GAP-SED-009` closure): the erosion interrill/rill operands.
    pub interrill_cover_fraction: f64,
    pub rill_cover_fraction: f64,
    pub flat_residue_kg_m2: f64,
    pub buried_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    pub total_residue_kg_m2: f64,
    pub cover_fraction: f64,
}

impl DirectResiduePartitionState {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            interrill_cover_fraction: 0.0,
            rill_cover_fraction: 0.0,
            standing_residue_kg_m2: 0.0,
            flat_residue_kg_m2: 0.0,
            buried_residue_kg_m2: 0.0,
            root_residue_kg_m2: 0.0,
            total_residue_kg_m2: 0.0,
            cover_fraction: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectResiduePartitionDownstreamOperands {
    pub standing_residue_kg_m2: f64,
    pub flat_residue_kg_m2: f64,
    pub buried_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    pub total_residue_kg_m2: f64,
    pub cover_fraction: f64,
}

impl DirectResiduePartitionDownstreamOperands {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            standing_residue_kg_m2: 0.0,
            flat_residue_kg_m2: 0.0,
            buried_residue_kg_m2: 0.0,
            root_residue_kg_m2: 0.0,
            total_residue_kg_m2: 0.0,
            cover_fraction: 0.0,
        }
    }
}

impl From<DirectResiduePartitionState> for DirectResiduePartitionDownstreamOperands {
    fn from(state: DirectResiduePartitionState) -> Self {
        Self {
            standing_residue_kg_m2: state.standing_residue_kg_m2,
            flat_residue_kg_m2: state.flat_residue_kg_m2,
            buried_residue_kg_m2: state.buried_residue_kg_m2,
            root_residue_kg_m2: state.root_residue_kg_m2,
            total_residue_kg_m2: state.total_residue_kg_m2,
            cover_fraction: state.cover_fraction,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectResiduePartitionShadowProjection {
    pub lane_index: usize,
    pub day_index: usize,
    pub standing_residue_kg_m2: f64,
    pub flat_residue_kg_m2: f64,
    pub buried_residue_kg_m2: f64,
    pub root_residue_kg_m2: f64,
    pub total_residue_kg_m2: f64,
    pub cover_fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectResiduePartitionSpanReport {
    pub phase_count: usize,
    pub phase_entry_count: u64,
    pub direct_compute_count: u64,
    pub state_mutation_count: u64,
    pub downstream_operand_count: u64,
    pub shadow_projection_count: u64,
    pub compatibility_edge_invocation_count: u64,
    pub residue_partition_shadow_projection: DirectResiduePartitionShadowProjection,
}

#[cfg(test)]
mod cropland_custody_tests {
    use super::*;

    // Floor ledger values are exact named additions. Compare IEEE identities
    // rather than introducing a tolerance that would weaken that assertion.
    fn assert_exact_f64(observed: f64, expected: f64) {
        assert_eq!(observed.to_bits(), expected.to_bits());
    }

    fn assert_exact_f64_array(observed: [f64; 3], expected: [f64; 3]) {
        for (observed, expected) in observed.into_iter().zip(expected) {
            assert_exact_f64(observed, expected);
        }
    }

    #[test]
    fn floors_are_named_additions_and_fact_credits_only_cohort_one() {
        let update = CroplandResidueCustodyState {
            standing_kg_m2: 0.0,
            ridge_kg_m2: [0.0; 3],
            rill_kg_m2: [0.0; 3],
        }
        .advance(0.0, 0.0, 0.0, 0.5, 0.25, 3)
        .expect("valid cropland custody");
        assert_exact_f64(update.floor_added_standing_kg_m2, 1.0e-5);
        assert_exact_f64_array(update.floor_added_ridge_kg_m2, [1.0e-5; 3]);
        assert_exact_f64_array(update.floor_added_rill_kg_m2, [1.0e-5; 3]);
        assert_exact_f64(update.state.standing_kg_m2, 5.0e-6);
        assert!((update.state.ridge_kg_m2[0] - 1.5e-5).abs() < 1e-18);
        assert!((update.state.rill_kg_m2[0] - 1.5e-5).abs() < 1e-18);
        assert_exact_f64(update.state.ridge_kg_m2[1], 1.0e-5);
        assert_exact_f64(update.state.rill_kg_m2[2], 1.0e-5);
        assert!((update.flat_mass_kg_m2[0] - 1.5e-5).abs() < 1e-18);
    }

    #[test]
    fn standing_and_all_ground_cohorts_use_separate_environment_factors() {
        let update = CroplandResidueCustodyState {
            standing_kg_m2: 4.0,
            ridge_kg_m2: [1.0, 2.0, 3.0],
            rill_kg_m2: [4.0, 5.0, 6.0],
        }
        .advance(0.5, 0.25, 2.0, 1.0, 0.25, 3)
        .expect("valid cropland custody");
        assert!((update.state.standing_kg_m2 - 4.0 * (-1.0_f64).exp()).abs() < 1e-12);
        assert!((update.state.ridge_kg_m2[2] - 3.0 * (-0.5_f64).exp()).abs() < 1e-12);
        assert!((update.state.rill_kg_m2[2] - 6.0 * (-0.5_f64).exp()).abs() < 1e-12);
        assert!(
            (update.flat_mass_kg_m2[2]
                - (0.25 * update.state.ridge_kg_m2[2] + 0.75 * update.state.rill_kg_m2[2]))
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn gross_decay_diagnostic_rejects_exp_rounded_zero_alias() {
        let update = CroplandResidueCustodyState {
            standing_kg_m2: 1.0,
            ridge_kg_m2: [1.0, 0.0, 0.0],
            rill_kg_m2: [1.0, 0.0, 0.0],
        }
        .advance(1.0, 1.0, f64::EPSILON / 4.0, 1.0, 0.5, 1)
        .expect("positive source factor");
        assert_eq!(update.state.standing_kg_m2.to_bits(), 1.0_f64.to_bits());
        assert!(update.gross_decay_standing_kg_m2 > 0.0);
        assert!(update.gross_decay_ridge_kg_m2[0] > 0.0);
        assert!(update.gross_decay_rill_kg_m2[0] > 0.0);
        assert!(update.decay_roundoff_residual_kg_m2 > 0.0);
    }

    #[test]
    fn two_day_custody_carries_weighted_ground_and_named_floor_ledger() {
        let first = CroplandResidueCustodyState {
            standing_kg_m2: 0.0,
            ridge_kg_m2: [0.0; 3],
            rill_kg_m2: [0.0; 3],
        }
        .advance(0.0, 0.0, 0.0, 0.5, 0.25, 1)
        .expect("first-day custody");
        let second = first
            .state
            .advance(0.0, 0.0, 0.0, 1.0, 0.25, 1)
            .expect("second-day custody");
        assert_exact_f64(first.floor_added_standing_kg_m2, 1.0e-5);
        assert_exact_f64(first.floor_added_ridge_kg_m2[0], 1.0e-5);
        assert_exact_f64(first.floor_added_rill_kg_m2[0], 1.0e-5);
        assert_exact_f64(second.floor_added_standing_kg_m2, 5.0e-6);
        assert_exact_f64(second.floor_added_ridge_kg_m2[0], 0.0);
        assert_exact_f64(second.floor_added_rill_kg_m2[0], 0.0);
        assert!((second.flat_mass_kg_m2[0] - first.flat_mass_kg_m2[0]).abs() < 1e-18);
    }

    #[test]
    fn flat_water_uses_frozen_depth_not_theta_alone() {
        let mut layers = [
            DirectSubsurfaceLayerState::neutral(),
            DirectSubsurfaceLayerState::neutral(),
        ];
        for layer in &mut layers {
            layer.depth_m = 0.20;
            layer.porosity = 0.5;
            layer.theta_m = 0.10;
            layer.residual_theta = 0.20;
            layer.frozen_depth_m = 0.10;
        }
        let factor = cropland_flat_residue_water_factor(
            &layers,
            CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell,
        )
        .expect("valid layers");
        // W=.10+.20*(.20-.10)=.12; sumwat=.60; optwat=.30.
        assert!((factor - 0.5).abs() < 1e-12);
    }

    #[test]
    fn selected_startup_tillage_pair_uses_two_current_half_cells_only() {
        let mut layers = [
            DirectSubsurfaceLayerState::neutral(),
            DirectSubsurfaceLayerState::neutral(),
            DirectSubsurfaceLayerState::neutral(),
        ];
        layers[0].depth_m = 0.10;
        layers[0].porosity = 0.40;
        layers[0].theta_m = 0.02;
        layers[0].residual_theta = 0.10;
        layers[0].frozen_depth_m = 0.04;
        layers[1].depth_m = 0.10;
        layers[1].porosity = 0.60;
        layers[1].theta_m = 0.04;
        layers[1].residual_theta = 0.20;
        layers[1].frozen_depth_m = 0.01;
        layers[2].depth_m = 0.20;
        layers[2].porosity = 1.0;
        layers[2].theta_m = 1.0;
        let factor = cropland_flat_residue_water_factor(
            &layers,
            CroplandResidueWaterFactorGrid::SelectedStartupTillagePair,
        )
        .expect("selected default TILAGE pair is an admitted residue operand");
        // sumwat=(.02+.10(.10-.04)+.04+.20(.10-.01))/.20=.42;
        // avpor=(.40*.10+.60*.10)/.20=.50; optwat=.30.
        assert!((factor - (0.30 / 0.42)).abs() < 1e-12);

        layers[1].depth_m = 0.11;
        assert!(
            cropland_flat_residue_water_factor(
                &layers,
                CroplandResidueWaterFactorGrid::SelectedStartupTillagePair,
            )
            .is_err()
        );
        layers[1].depth_m = 0.10;
        assert!(
            cropland_flat_residue_water_factor(
                &layers,
                CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell,
            )
            .is_err()
        );
    }

    #[test]
    fn native_four_cell_wcf_uses_total_liquid_not_available_water() {
        let mut layers: [DirectSubsurfaceLayerState; 4] =
            std::array::from_fn(|_| DirectSubsurfaceLayerState::neutral());
        for layer in &mut layers {
            layer.depth_m = 0.05;
            layer.porosity = 0.50;
            layer.theta_m = 0.01;
            layer.residual_theta = 0.10;
            layer.frozen_depth_m = 0.02;
        }
        let factor = cropland_flat_residue_water_factor(
            &layers,
            CroplandResidueWaterFactorGrid::NativeFourCellUpperTwentyCm,
        )
        .expect("four aligned physical cells");
        // W=4*(.01+.10*(.05-.02))=.052; sumwat=.26; optwat=.30.
        assert!((factor - (0.26 / 0.30)).abs() < 1e-12);
        layers[3].depth_m = 0.10;
        assert!(
            cropland_flat_residue_water_factor(
                &layers,
                CroplandResidueWaterFactorGrid::NativeFourCellUpperTwentyCm,
            )
            .is_err()
        );
    }

    #[test]
    fn native_phase_wcf_uses_actual_liquid_and_retains_source_r0() {
        let parameters = crate::native_ground::NativeGroundParameters {
            litter_depth_m: 0.01,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1000.0,
            soil_depth_m: vec![0.05; 4],
            soil_porosity: vec![0.50; 4],
            soil_solid_heat_capacity_j_m3_k: vec![1.0; 4],
            soil_suction_m: vec![1.0; 4],
            soil_b: vec![1.0; 4],
            soil_solid_k_w_m_k: vec![1.0; 4],
            soil_dry_k_w_m_k: vec![1.0; 4],
        };
        let mut layers: [DirectSubsurfaceLayerState; 4] =
            std::array::from_fn(|_| DirectSubsurfaceLayerState::neutral());
        for layer in &mut layers {
            layer.depth_m = 0.05;
            layer.porosity = 0.50;
            layer.residual_theta = 0.10; // R0 = 0.005 m
            layer.theta_m = 999.0; // stale packet water must not participate
            layer.frozen_depth_m = 0.049;
        }
        let phases = [0.004, 0.005, 0.009, 0.0].map(|liquid_m| {
            crate::native_ground::NativeGroundSoilPhase {
                liquid: openwepp_unit_boundary::AreaMass::try_new(liquid_m * 1000.0)
                    .expect("finite liquid"),
                ice: openwepp_unit_boundary::AreaMass::try_new(12.0).expect("positive ice"),
            }
        });
        let wcf = native_cropland_flat_residue_water_factor(&phases, &parameters, &layers)
            .expect("actual liquid phase is a valid WCF source");
        assert_eq!(
            wcf.cells[0].above_residual_liquid_m.to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            wcf.cells[1].above_residual_liquid_m.to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            wcf.cells[2].above_residual_liquid_m.to_bits(),
            (0.009_f64 - layers[2].residual_theta * layers[2].depth_m).to_bits()
        );
        assert_eq!(
            wcf.cells[0].residual_anchor_m.to_bits(),
            0.004_f64.to_bits()
        );
        assert_eq!(
            wcf.cells[0].residual_reference_m.to_bits(),
            (layers[0].residual_theta * layers[0].depth_m).to_bits()
        );
        assert_eq!(wcf.cells[0].frozen_depth_m.to_bits(), 0.0_f64.to_bits());
        for (cell, phase) in wcf.cells.iter().zip(phases) {
            let replay = (phase.liquid.as_kg_m2() / 1000.0).min(cell.residual_reference_m);
            let replay = phase.liquid.as_kg_m2() / 1000.0 - replay
                + cell.residual_theta * (cell.depth_m - cell.frozen_depth_m);
            assert_eq!(cell.total_liquid_contribution_m.to_bits(), replay.to_bits());
        }
    }

    #[test]
    fn inactive_cohorts_receive_neither_floor_nor_flat_mass() {
        let update = CroplandResidueCustodyState {
            standing_kg_m2: 0.0,
            ridge_kg_m2: [0.0; 3],
            rill_kg_m2: [0.0; 3],
        }
        .advance(0.0, 0.0, 0.0, 1.0, 0.5, 1)
        .expect("one active cohort");
        assert_exact_f64_array(update.floor_added_ridge_kg_m2, [1.0e-5, 0.0, 0.0]);
        assert_exact_f64_array(update.floor_added_rill_kg_m2, [1.0e-5, 0.0, 0.0]);
        assert_exact_f64_array(update.flat_mass_kg_m2, [1.0e-5, 0.0, 0.0]);
    }

    #[test]
    fn inactive_nonzero_cohorts_are_bitwise_unchanged() {
        let update = CroplandResidueCustodyState {
            standing_kg_m2: 1.0,
            ridge_kg_m2: [2.0, -7.25, f64::NAN],
            rill_kg_m2: [3.0, 9.5, f64::INFINITY],
        }
        .advance(0.5, 0.5, 1.0, 1.0, 0.5, 1)
        .expect("inactive sentinels are not custody operands");
        assert_eq!(update.state.ridge_kg_m2[1].to_bits(), (-7.25_f64).to_bits());
        assert_eq!(update.state.rill_kg_m2[1].to_bits(), 9.5_f64.to_bits());
        assert!(update.state.ridge_kg_m2[2].is_nan());
        assert!(update.state.rill_kg_m2[2].is_infinite());
    }

    #[test]
    fn cropland_keeps_distinct_surface_and_root_recurrence_with_truthful_decay() {
        let inputs = DirectDecompositionInputs {
            active_context: DirectDecompositionActiveContext::AnnualOrFallow {
                active_slot_index: 1,
                active_crop_slot_index: 1,
                runtime_day_of_year: 120,
            },
            surface_residue_seed_kg_m2: 0.8,
            root_residue_seed_kg_m2: 0.6,
            surface_decomposition_rate: 0.4,
            root_decomposition_rate: 0.3,
            water_stress_fraction: 0.5,
            temperature_max_c: 20.0,
            temperature_min_c: 10.0,
            custody_regime: DirectResidueCustodyRegime::Cropland {
                state_before: CroplandResidueCustodyState {
                    standing_kg_m2: 0.2,
                    ridge_kg_m2: [0.1, 0.0, 0.0],
                    rill_kg_m2: [0.1, 0.0, 0.0],
                },
                residue_ids: [1, 0, 0],
                oratea: [0.2, 0.0, 0.0],
                fact: 1.0,
                standing_environment: 0.5,
                flat_environment: 0.5,
                interrill_weight: 0.5,
                active_cohort_count: 1,
            },
            ..DirectDecompositionInputs::zero()
        };
        let state = inputs.compute_state().expect("cropland decomposition");
        assert!(state.surface_residue_kg_m2 < inputs.surface_residue_seed_kg_m2);
        assert!(state.root_residue_kg_m2 < inputs.root_residue_seed_kg_m2);
        assert!(state.surface_decay_factor < 1.0);
        assert!(state.root_decay_factor < 1.0);
        assert!(state.environment_index > 0.0);
        let custody = state.cropland_custody_update.expect("custody");
        assert_exact_f64(custody.state.standing_kg_m2, 0.2 * (-0.1_f64).exp());
        assert_exact_f64(
            custody.gross_decay_standing_kg_m2,
            0.2 * -(-0.1_f64).exp_m1(),
        );
        assert!(custody.gross_decay_ridge_kg_m2[0] > 0.0);
        assert!(custody.gross_decay_rill_kg_m2[0] > 0.0);
    }

    #[test]
    fn cropland_rejects_holes_in_residue_identifier_prefix() {
        let inputs = DirectDecompositionInputs {
            active_context: DirectDecompositionActiveContext::AnnualOrFallow {
                active_slot_index: 1,
                active_crop_slot_index: 1,
                runtime_day_of_year: 1,
            },
            custody_regime: DirectResidueCustodyRegime::Cropland {
                state_before: CroplandResidueCustodyState {
                    standing_kg_m2: 0.1,
                    ridge_kg_m2: [0.1; 3],
                    rill_kg_m2: [0.1; 3],
                },
                residue_ids: [1, 0, 2],
                oratea: [0.0; 3],
                fact: 1.0,
                standing_environment: 0.0,
                flat_environment: 0.0,
                interrill_weight: 0.5,
                active_cohort_count: 1,
            },
            ..DirectDecompositionInputs::zero()
        };
        assert_eq!(
            inputs.compute_state(),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "cropland_residue.ids"
            })
        );
    }

    #[test]
    fn cropland_rejects_post_fact_overflow_before_publication() {
        let error = CroplandResidueCustodyState {
            standing_kg_m2: f64::MAX,
            ridge_kg_m2: [f64::MAX, 0.0, 0.0],
            rill_kg_m2: [f64::MAX, 0.0, 0.0],
        }
        .advance(0.0, 0.0, 0.0, 0.5, 0.5, 1)
        .expect_err("FACT credit overflow must fail before state publication");
        assert_eq!(
            error,
            DirectRuntimeError::NonFiniteDirectValue {
                field: "cropland_residue.ridge_after_fact_kg_m2"
            }
        );
    }

    #[test]
    fn water_factor_rejects_invalid_component_before_aggregation() {
        let mut layers = [
            DirectSubsurfaceLayerState::neutral(),
            DirectSubsurfaceLayerState::neutral(),
        ];
        layers[0].depth_m = 1.0;
        layers[0].porosity = 0.4;
        layers[1].depth_m = 1.0;
        layers[1].porosity = 0.4;
        layers[1].frozen_depth_m = 2.0;
        assert!(
            cropland_flat_residue_water_factor(
                &layers,
                CroplandResidueWaterFactorGrid::CompatibilityNormalizedCell,
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod native_material_operator_tests {
    use super::*;

    fn split(
        total_kg_m2: f64,
        physical_kg_m2: f64,
        numerical_kg_m2: f64,
    ) -> NativeMaterialSplitMass {
        NativeMaterialSplitMass {
            total_kg_m2,
            physical_kg_m2,
            numerical_kg_m2,
        }
    }

    fn input(pools: [NativeMaterialSplitMass; 5]) -> NativeMaterialTransitionInput {
        NativeMaterialTransitionInput {
            pools,
            environment: [0.5; 5],
            oratea_per_day: 0.0085,
            orater_per_day: 0.00425,
            fact: 0.99,
            source_residue_index: 1,
        }
    }

    #[test]
    fn golden_numerical_only_standing_floor_fact_retains_independent_tpn() {
        let transition = native_material_transition(input([split(0.0, 0.0, 0.0); 5]))
            .expect("operator-only numerical floor is valid");
        let standing = transition.operations[NativeMaterialPool::Standing as usize];
        let rill = transition.operations[NativeMaterialPool::Rill as usize];
        let ridge = transition.operations[NativeMaterialPool::Ridge as usize];
        assert_eq!(standing.floored.physical_kg_m2.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            standing.floored.numerical_kg_m2.to_bits(),
            1.0e-5_f64.to_bits()
        );
        assert_eq!(
            standing.total_floor_addition_kg_m2.to_bits(),
            1.0e-5_f64.to_bits()
        );
        assert_eq!(
            standing.fact_debit.physical_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        assert!(standing.fact_debit.numerical_kg_m2 > 0.0);
        assert_eq!(standing.fact.to_bits(), 0.99_f64.to_bits());
        for operation in transition.operations.iter().skip(1) {
            assert_eq!(operation.fact.to_bits(), 1.0_f64.to_bits());
        }
        assert_eq!(rill.fact_credit, standing.fact_debit);
        assert_eq!(ridge.fact_credit, standing.fact_debit);
        assert_eq!(
            transition.pools[NativeMaterialPool::Root as usize]
                .physical_kg_m2
                .to_bits(),
            0.0_f64.to_bits()
        );
    }

    #[test]
    fn golden_positive_loss_when_exp_rounds_one_is_not_a_zero_transfer_alias() {
        let mut pools = [split(0.0, 0.0, 0.0); 5];
        pools[NativeMaterialPool::Rill as usize] = split(1.0, 1.0, 0.0);
        let mut candidate = input(pools);
        candidate.environment = [1.0; 5];
        candidate.oratea_per_day = f64::EPSILON / 4.0;
        candidate.orater_per_day = f64::EPSILON / 4.0;
        candidate.fact = 1.0;
        let transition = native_material_transition(candidate).expect("positive source loss");
        let rill = transition.operations[NativeMaterialPool::Rill as usize];
        assert_eq!(rill.exp_factor.to_bits(), 1.0_f64.to_bits());
        assert!(rill.loss_factor > 0.0);
        assert!(rill.physical_loss_kg_m2 > 0.0);
        assert!(rill.decay_residual_kg_m2 > 0.0);
    }

    #[test]
    fn golden_underflow_positive_physical_loss_rejects_before_publication() {
        let tiny = f64::from_bits(1);
        let mut pools = [split(0.0, 0.0, 0.0); 5];
        pools[NativeMaterialPool::Rill as usize] = split(tiny, tiny, 0.0);
        let mut candidate = input(pools);
        candidate.environment = [0.5; 5];
        candidate.oratea_per_day = 1.0;
        candidate.orater_per_day = 1.0;
        assert_eq!(
            native_material_transition(candidate),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.positive_physical_loss_underflow"
            })
        );
    }

    #[test]
    fn golden_valid_two_day_history_replays_and_corruption_is_rejected() {
        let initial = [
            split(0.0, 0.0, 0.0),
            split(0.041_320_890_348_651_676, 0.041_320_890_348_651_676, 0.0),
            split(0.041_320_890_348_651_676, 0.041_320_890_348_651_676, 0.0),
            split(0.1, 0.1, 0.0),
            split(0.4, 0.4, 0.0),
        ];
        let mut custody = NativeMaterialCustody::new(initial).expect("valid source custody");
        let first = input(initial);
        custody.advance(first).expect("first source day");
        let second = input(custody.pools);
        custody.advance(second).expect("second source day");
        custody
            .validate_history()
            .expect("independent two-day replay");

        custody.history[1][NativeMaterialPool::Ridge as usize]
            .after
            .total_kg_m2 += 1.0e-12;
        assert_eq!(
            custody.validate_history(),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_replay"
            })
        );
    }

    #[test]
    fn omitted_history_prefix_is_rejected_against_authenticated_initial_pools() {
        let initial = [split(0.0, 0.0, 0.0); 5];
        let mut custody = NativeMaterialCustody::new(initial).expect("initial source custody");
        custody.advance(input(initial)).expect("first source day");
        custody
            .advance(input(custody.pools))
            .expect("second source day");
        custody.history.remove(0);
        assert_eq!(
            custody.validate_history(),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_prefix"
            })
        );
    }

    #[test]
    fn clearing_all_history_cannot_reseed_an_evolved_custody() {
        let initial = [split(0.0, 0.0, 0.0); 5];
        let mut custody = NativeMaterialCustody::new(initial).expect("initial source custody");
        custody.advance(input(initial)).expect("first source day");
        custody.history.clear();
        custody.history_inputs.clear();
        assert_eq!(
            custody.validate_history(),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_terminal"
            })
        );
    }

    #[test]
    fn v3_checkpoint_round_trip_retains_complete_tpn_replay_custody() {
        let initial = [
            split(0.0, 0.0, 0.0),
            split(0.04, 0.04, 0.0),
            split(0.05, 0.05, 0.0),
            split(0.1, 0.1, 0.0),
            split(0.4, 0.4, 0.0),
        ];
        let mut custody = NativeMaterialCustody::new(initial).expect("valid source custody");
        custody.advance(input(initial)).expect("first source day");
        custody
            .advance(input(*custody.pools()))
            .expect("second source day");

        let bytes = custody
            .serialize_v3_checkpoint()
            .expect("canonical serializable DTO");
        let restored =
            NativeMaterialCustody::restore_v3_checkpoint(&bytes).expect("replay-valid restore");

        assert_eq!(restored.pools(), custody.pools());
        assert_eq!(restored.history, custody.history);
        assert_eq!(restored.history_inputs, custody.history_inputs);
        let noncanonical = [b" \n".as_slice(), bytes.as_slice()].concat();
        assert_eq!(
            NativeMaterialCustody::restore_v3_checkpoint(&noncanonical),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.v3_checkpoint.encoding"
            })
        );
    }

    #[test]
    fn v3_checkpoint_restore_rejects_changed_terminal_or_unknown_field() {
        let initial = [split(0.0, 0.0, 0.0); 5];
        let mut custody = NativeMaterialCustody::new(initial).expect("initial source custody");
        custody.advance(input(initial)).expect("first source day");
        let mut dto = custody.export_v3_dto().expect("replay-valid DTO");
        dto.pools[NativeMaterialPool::Rill as usize].physical_kg_m2 += 1.0e-12;
        assert_eq!(
            NativeMaterialCustody::restore_v3_dto(dto),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_material.history_terminal"
            })
        );

        let value = serde_json::json!({
            "initial_pools": initial,
            "pools": initial,
            "history": [],
            "history_inputs": [],
            "forged": true
        });
        assert!(serde_json::from_value::<NativeMaterialCustodyV3Dto>(value).is_err());

        let mut nested = serde_json::to_value(
            custody
                .export_v3_dto()
                .expect("replay-valid DTO for nested check"),
        )
        .expect("DTO value");
        nested["initial_pools"][0]["forged"] = serde_json::Value::Bool(true);
        assert!(serde_json::from_value::<NativeMaterialCustodyV3Dto>(nested).is_err());
    }

    #[test]
    fn golden_two_day_first_rill_subfloor_matches_artifact_bits() {
        // `native-material-golden.json` two_day_tpn_floor_fact/day1/rill.
        // The expected after bits prove the source max-then-subtract floor
        // order; `Tdec + max(1e-5-Tdec, 0)` is not an equivalent operation.
        let pools = [
            split(0.0, 0.0, 0.0),
            split(0.000_007, 0.000_007, 0.0),
            split(0.031, 0.031, 0.0),
            split(0.1, 0.1, 0.0),
            split(0.4, 0.4, 0.0),
        ];
        let transition = native_material_transition(NativeMaterialTransitionInput {
            pools,
            environment: [0.222_222_222_222_222_2; 5],
            oratea_per_day: 0.0085,
            orater_per_day: 0.0085,
            fact: 0.99,
            source_residue_index: 1,
        })
        .expect("golden source operation");
        let rill = transition.operations[NativeMaterialPool::Rill as usize];
        assert_eq!(rill.floored.total_kg_m2.to_bits(), 0x3ee4_f8b5_88e3_68f1);
        assert_eq!(rill.after.total_kg_m2.to_bits(), 0x3ee5_2e65_6e18_e250);
        assert_eq!(rill.after.physical_kg_m2.to_bits(), 0x3edd_4e02_4842_1713);
        assert_eq!(rill.after.numerical_kg_m2.to_bits(), 0x3eca_1d91_27df_5b1a);
        assert_eq!(
            rill.fact_credit.total_kg_m2.to_bits(),
            0x3e7a_d7f2_9abc_af80
        );
    }

    #[test]
    fn split_residual_is_retained_not_normalized_or_reconstructed() {
        let pools = [
            split(0.0, 0.0, 0.0),
            split(0.10, 0.09, 0.02),
            split(0.10, 0.09, 0.02),
            split(0.10, 0.10, 0.0),
            split(0.40, 0.40, 0.0),
        ];
        let transition = native_material_transition(input(pools)).expect("independent custody");
        assert_ne!(
            transition.operations[NativeMaterialPool::Rill as usize]
                .split_residual_kg_m2
                .to_bits(),
            0.0_f64.to_bits()
        );
    }
}
