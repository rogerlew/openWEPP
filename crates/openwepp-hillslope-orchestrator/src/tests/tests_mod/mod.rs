use std::sync::{Mutex, OnceLock};

use crate::{
    DirectDayConstructorInputs, DirectEvapotranspirationComputeInputs, DirectPublicationDayInput,
    DirectRunFrame,
};

mod cqr_laned_active_executor;
mod direct_runtime;
mod direct_runtime_dc01;
mod direct_runtime_erosion_adjustments;
mod direct_runtime_erosion_operands;
mod direct_runtime_erosion_seed;
mod direct_runtime_r4il;
mod direct_runtime_r4mo;
mod direct_runtime_r4n;
mod direct_runtime_r4pqz;
mod direct_runtime_r5c;
mod direct_runtime_r5d;
mod direct_runtime_r7g_frost;
mod direct_runtime_r7g_snow;
mod direct_runtime_wave1_continuity;

pub(crate) fn direct_runtime_test_lock() -> &'static Mutex<()> {
    static DIRECT_RUNTIME_TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    DIRECT_RUNTIME_TEST_LOCK.get_or_init(|| Mutex::new(()))
}

/// Binds the synthetic zero-residue fixture to the exact executor day.
///
/// Production snapshots are owned by the runner's residue producer.  These
/// direct-runtime fixtures deliberately have no producer, so their zero mass
/// and day identity must be explicit rather than relying on the fail-closed
/// zero constructor.
fn bind_fixture_residue_snapshot_input(day: &mut DirectPublicationDayInput, day_index: usize) {
    let mut inputs = DirectEvapotranspirationComputeInputs::zero();
    inputs.residue_mass_kg_m2 = 0.0;
    inputs.residue_mass_snapshot_day = Some(day_index);
    day.evapotranspiration_compute_inputs = Some(inputs);
}

/// Binds each synthetic skeleton day to its explicit zero-residue snapshot.
fn bind_fixture_residue_snapshots(frame: &mut DirectRunFrame) {
    let day_count = frame.identity.day_count;
    for lane in &mut frame.lanes {
        if lane.day_inputs.is_empty() {
            lane.day_inputs = vec![DirectDayConstructorInputs::zero(); day_count];
        }
        for (day_index, inputs) in lane.day_inputs.iter_mut().enumerate() {
            inputs.evapotranspiration_compute_inputs.residue_mass_kg_m2 = 0.0;
            inputs
                .evapotranspiration_compute_inputs
                .residue_mass_snapshot_day = Some(day_index);
        }
    }
}
