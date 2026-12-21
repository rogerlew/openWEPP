//! Closed public V5 projection of Direct's private material custody.
//!
//! This is deliberately a wire DTO, separate from the uppercase private V3
//! pool grammar.  It is shared by the emitter and V3 restore witness so neither
//! path can silently retain a smaller material history.
use super::{
    DirectNativeMaterialDay, DirectNativeMaterialGenesis, DirectRuntimeError, NativeMaterialPool,
    NativeMaterialSplitMass,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialHistoryV5 {
    pub genesis: MaterialGenesisV5,
    pub days: Vec<MaterialDayV5>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialGenesisV5 {
    pub management_sha256: String,
    pub management_ofe_index: usize,
    pub initial_source_index: usize,
    pub source_residue_index: u32,
    pub imodel: u8,
    pub rtyp: usize,
    pub raw_rspace_m: f64,
    pub raw_width_m: f64,
    pub raw_ridge_cover: f64,
    pub raw_rill_cover: f64,
    pub cover_coefficient: f64,
    pub oratea_per_day: f64,
    pub orater_per_day: f64,
    pub fact: f64,
    pub raw_dead_root_kg_m2: f64,
    pub raw_buried_kg_m2: f64,
    pub rspace_m: f64,
    pub width_m: f64,
    pub ridge_cover: f64,
    pub rill_cover: f64,
    pub interrill_weight: f64,
    pub dry_density_kg_m3: f64,
    pub initial_pools: [SplitMassV5; 5],
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    clippy::struct_field_names,
    reason = "The fixed V5 wire names retain explicit mass units."
)]
pub struct SplitMassV5 {
    pub total_kg_m2: f64,
    pub physical_kg_m2: f64,
    pub numerical_kg_m2: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialDayV5 {
    pub identity: MaterialIdentityV5,
    pub math_implementation_id: String,
    pub tave_c: f64,
    pub precipitation_m: f64,
    pub temperature_factor: f64,
    pub standing_water_factor: f64,
    pub wcf_cells: Vec<WcfCellV5>,
    pub wcf_support_m: f64,
    pub flat_water_factor: f64,
    pub operations: Vec<MaterialOperationV5>,
    pub before: MaterialGeometryV5,
    pub after: MaterialGeometryV5,
    pub pre_native: NativeStateV5,
    pub post_native: NativeStateV5,
    pub donor_temperature_k: f64,
    pub reference_temperature_k: f64,
    pub flat_receiver: FlatReceiverV5,
    pub buried_receiver: MassReceiverV5,
    pub root_receiver: MassReceiverV5,
    pub mass_residual_kg_m2: f64,
    pub energy_residual_j_m2: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialIdentityV5 {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub utc_date: String,
    pub day_ordinal: u64,
    pub day_interval_id: u64,
    pub start_epoch_s: f64,
    pub end_epoch_s: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WcfCellV5 {
    pub layer_index: u32,
    pub above_residual_liquid_m: f64,
    pub residual_reference_m: f64,
    pub residual_theta: f64,
    pub depth_m: f64,
    pub frozen_depth_m: f64,
    pub porosity: f64,
    pub total_liquid_contribution_m: f64,
    pub liquid_projection_residual_m: f64,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialPoolV5 {
    Standing,
    Rill,
    Ridge,
    Buried,
    Root,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialOperationV5 {
    pub pool: MaterialPoolV5,
    pub cohort: u8,
    pub source_residue_index: u32,
    pub before: SplitMassV5,
    pub decayed: SplitMassV5,
    pub floored: SplitMassV5,
    pub after: SplitMassV5,
    pub environment: f64,
    pub rate_per_day: f64,
    pub fi: f64,
    pub ps: f64,
    pub x: f64,
    pub exp_factor: f64,
    pub loss_factor: f64,
    pub total_floor_addition_kg_m2: f64,
    pub fact: f64,
    pub fact_debit: SplitMassV5,
    pub fact_credit: SplitMassV5,
    pub physical_loss_kg_m2: f64,
    pub split_residual_kg_m2: f64,
    pub decay_residual_kg_m2: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialGeometryV5 {
    pub physical_flat_mass_kg_m2: f64,
    pub depth_m: f64,
    pub dry_mass_kg_m2: f64,
    pub dry_capacity_j_m2_k: f64,
    pub density_kg_m3: f64,
    pub specific_heat_j_kg_k: f64,
    pub projection_residual_kg_m2: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeStateV5 {
    pub litter: LitterV5,
    pub soil: Vec<SoilV5>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LitterV5 {
    pub total_water_kg_m2: f64,
    pub capacity_state: CapacityStateV5,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CapacityStateV5 {
    Free,
    CapacityActive,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoilV5 {
    pub total_water_kg_m2: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlatReceiverV5 {
    pub kind: String,
    pub receiver_id: String,
    pub source_pool_ids: [MaterialPoolV5; 2],
    pub date: String,
    pub area_id: String,
    pub support_id: String,
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub consumed: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MassReceiverV5 {
    pub kind: String,
    pub receiver_id: String,
    pub source_pool_id: MaterialPoolV5,
    pub date: String,
    pub area_id: String,
    pub support_id: String,
    pub mass_kg_m2: f64,
    pub consumed: bool,
}

fn split(x: NativeMaterialSplitMass) -> SplitMassV5 {
    SplitMassV5 {
        total_kg_m2: x.total_kg_m2,
        physical_kg_m2: x.physical_kg_m2,
        numerical_kg_m2: x.numerical_kg_m2,
    }
}
fn pool(x: NativeMaterialPool) -> MaterialPoolV5 {
    match x {
        NativeMaterialPool::Standing => MaterialPoolV5::Standing,
        NativeMaterialPool::Rill => MaterialPoolV5::Rill,
        NativeMaterialPool::Ridge => MaterialPoolV5::Ridge,
        NativeMaterialPool::Buried => MaterialPoolV5::Buried,
        NativeMaterialPool::Root => MaterialPoolV5::Root,
    }
}
fn native_state(
    state: &crate::native_ground::NativeGroundState,
    phases: &[crate::native_ground::NativeGroundSoilPhase],
) -> Result<NativeStateV5, DirectRuntimeError> {
    if state.soil.len() != phases.len() {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "native_material.v5.phase_count",
        });
    }
    let l = &state.litter;
    let capacity_state = match l.capacity_state {
        crate::native_ground::NativeGroundCapacityState::Free => CapacityStateV5::Free,
        crate::native_ground::NativeGroundCapacityState::CapacityActive => {
            CapacityStateV5::CapacityActive
        }
    };
    Ok(NativeStateV5 {
        litter: LitterV5 {
            total_water_kg_m2: l.total_water.as_kg_m2(),
            capacity_state,
            liquid_kg_m2: l.liquid.as_kg_m2(),
            ice_kg_m2: l.ice.as_kg_m2(),
            enthalpy_j_m2: l.enthalpy.as_j_m2(),
            temperature_k: l.temperature.as_kelvin(),
        },
        soil: state
            .soil
            .iter()
            .zip(phases)
            .map(|(s, p)| SoilV5 {
                total_water_kg_m2: s.total_water.as_kg_m2(),
                liquid_kg_m2: p.liquid.as_kg_m2(),
                ice_kg_m2: p.ice.as_kg_m2(),
                enthalpy_j_m2: s.enthalpy.as_j_m2(),
                temperature_k: s.temperature.as_kelvin(),
            })
            .collect(),
    })
}

/// Pure, byte-custody projection used by both V5 publication and V3 restore.
#[allow(
    clippy::too_many_lines,
    reason = "One explicit mapping preserves the complete fixed V5 material wire record without changing arithmetic."
)]
pub fn project_material_history_v5(
    genesis: &DirectNativeMaterialGenesis,
    history: &[DirectNativeMaterialDay],
) -> Result<MaterialHistoryV5, DirectRuntimeError> {
    let days = history
        .iter()
        .map(|day| -> Result<MaterialDayV5, DirectRuntimeError> {
            let ordinal = u64::try_from(day.identity.day_index).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.v5.identity",
                }
            })?;
            let interval =
                ordinal
                    .checked_add(1)
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "native_material.v5.identity",
                    })?;
            if day.operations.iter().any(|x| {
                x.pool != NativeMaterialPool::Standing && x.fact.to_bits() != 1.0_f64.to_bits()
            }) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_material.v5.fact",
                });
            }
            let event = &day.event;
            let report = &event.report;
            let ops = day
                .operations
                .iter()
                .map(|x| MaterialOperationV5 {
                    pool: pool(x.pool),
                    cohort: x.cohort,
                    source_residue_index: x.source_residue_index,
                    before: split(x.before),
                    decayed: split(x.decayed),
                    floored: split(x.floored),
                    after: split(x.after),
                    environment: x.environment,
                    rate_per_day: x.rate_per_day,
                    fi: x.fi,
                    ps: x.ps,
                    x: x.x,
                    exp_factor: x.exp_factor,
                    loss_factor: x.loss_factor,
                    total_floor_addition_kg_m2: x.total_floor_addition_kg_m2,
                    fact: x.fact,
                    fact_debit: split(x.fact_debit),
                    fact_credit: split(x.fact_credit),
                    physical_loss_kg_m2: x.physical_loss_kg_m2,
                    split_residual_kg_m2: x.split_residual_kg_m2,
                    decay_residual_kg_m2: x.decay_residual_kg_m2,
                })
                .collect();
            let cells = event
                .wcf()
                .cells
                .iter()
                .map(|x| WcfCellV5 {
                    layer_index: x.layer_index,
                    above_residual_liquid_m: x.above_residual_liquid_m,
                    residual_reference_m: x.residual_reference_m,
                    residual_theta: x.residual_theta,
                    depth_m: x.depth_m,
                    frozen_depth_m: x.frozen_depth_m,
                    porosity: x.porosity,
                    total_liquid_contribution_m: x.total_liquid_contribution_m,
                    liquid_projection_residual_m: x.liquid_projection_residual_m,
                })
                .collect();
            Ok(MaterialDayV5 {
                identity: MaterialIdentityV5 {
                    source_id: day.identity.source_id.clone(),
                    provider_id: day.identity.provider_id.clone(),
                    tile_id: day.identity.tile_id.clone(),
                    area_id: day.identity.area_id.clone(),
                    utc_date: day.identity.calendar_date.clone(),
                    day_ordinal: ordinal,
                    day_interval_id: interval,
                    start_epoch_s: day.identity.start.as_seconds(),
                    end_epoch_s: day.identity.end.as_seconds(),
                },
                math_implementation_id: "rust-f64-exp-exp_m1-v1".into(),
                tave_c: f64::midpoint(day.temperature_max_c, day.temperature_min_c),
                precipitation_m: day.precipitation_m,
                temperature_factor: day.temperature_factor,
                standing_water_factor: day.standing_water_factor,
                wcf_cells: cells,
                wcf_support_m: 0.20,
                flat_water_factor: day.flat_water_factor,
                operations: ops,
                before: MaterialGeometryV5 {
                    physical_flat_mass_kg_m2: report.event.source_dry_mass_before_kg_m2,
                    depth_m: report.depth_before_m,
                    dry_mass_kg_m2: report.dry_mass_before_kg_m2,
                    dry_capacity_j_m2_k: report.dry_heat_capacity_before_j_m2_k,
                    density_kg_m3: report.dry_density_kg_m3,
                    specific_heat_j_kg_k: report.donor_specific_heat_j_kg_k,
                    projection_residual_kg_m2: report.dry_mass_before_kg_m2
                        - report.event.source_dry_mass_before_kg_m2,
                },
                after: MaterialGeometryV5 {
                    physical_flat_mass_kg_m2: report.source_flat_mass_after_kg_m2,
                    depth_m: report.depth_after_m,
                    dry_mass_kg_m2: report.dry_mass_after_kg_m2,
                    dry_capacity_j_m2_k: report.dry_heat_capacity_after_j_m2_k,
                    density_kg_m3: report.dry_density_kg_m3,
                    specific_heat_j_kg_k: report.donor_specific_heat_j_kg_k,
                    projection_residual_kg_m2: report.projection_residual_kg_m2,
                },
                pre_native: native_state(&report.prestate, &event.pre_soil_phases)?,
                post_native: native_state(&report.poststate, &event.post_soil_phases)?,
                donor_temperature_k: report.donor_temperature_k,
                reference_temperature_k: 273.15,
                flat_receiver: FlatReceiverV5 {
                    kind: "flat_mass_and_sensible_heat".into(),
                    receiver_id: day.receivers.flat.receiver_id.clone(),
                    source_pool_ids: [MaterialPoolV5::Rill, MaterialPoolV5::Ridge],
                    date: report.event.source_date.clone(),
                    area_id: report.event.area_id.clone(),
                    support_id: report.event.support_id.clone(),
                    mass_kg_m2: day.receivers.flat.consumed_mass_kg_m2,
                    enthalpy_j_m2: day.receivers.flat.signed_enthalpy_j_m2,
                    consumed: true,
                },
                buried_receiver: MassReceiverV5 {
                    kind: "buried_mass_only".into(),
                    receiver_id: day.receivers.buried.receiver_id.clone(),
                    source_pool_id: MaterialPoolV5::Buried,
                    date: report.event.source_date.clone(),
                    area_id: report.event.area_id.clone(),
                    support_id: report.event.support_id.clone(),
                    mass_kg_m2: day.receivers.buried.consumed_mass_kg_m2,
                    consumed: true,
                },
                root_receiver: MassReceiverV5 {
                    kind: "root_mass_only".into(),
                    receiver_id: day.receivers.root.receiver_id.clone(),
                    source_pool_id: MaterialPoolV5::Root,
                    date: report.event.source_date.clone(),
                    area_id: report.event.area_id.clone(),
                    support_id: report.event.support_id.clone(),
                    mass_kg_m2: day.receivers.root.consumed_mass_kg_m2,
                    consumed: true,
                },
                mass_residual_kg_m2: report.mass_residual_kg_m2,
                energy_residual_j_m2: report.energy_residual_j_m2,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(MaterialHistoryV5 {
        genesis: MaterialGenesisV5 {
            management_sha256: genesis.management_sha256.clone(),
            management_ofe_index: genesis.management_ofe_index,
            initial_source_index: genesis.initial_source_index,
            source_residue_index: genesis.residue_id,
            imodel: genesis.imodel,
            rtyp: genesis.rtyp,
            raw_rspace_m: genesis.raw_rspace_m,
            raw_width_m: genesis.raw_width_m,
            raw_ridge_cover: genesis.raw_ridge_cover,
            raw_rill_cover: genesis.raw_rill_cover,
            cover_coefficient: genesis.cover_coefficient,
            oratea_per_day: genesis.oratea_per_day,
            orater_per_day: genesis.orater_per_day,
            fact: genesis.fact,
            raw_dead_root_kg_m2: genesis.raw_dead_root_kg_m2,
            raw_buried_kg_m2: genesis.raw_buried_kg_m2,
            rspace_m: genesis.rspace_m,
            width_m: genesis.width_m,
            ridge_cover: genesis.ridge_cover,
            rill_cover: genesis.rill_cover,
            interrill_weight: genesis.interrill_weight,
            dry_density_kg_m3: genesis.dry_density_kg_m3,
            initial_pools: genesis.initial_pools.map(split),
        },
        days,
    })
}
