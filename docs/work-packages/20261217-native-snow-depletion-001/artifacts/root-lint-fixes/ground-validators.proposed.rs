fn valid_ground_clock_shape(ground: &serde_json::Map<String, serde_json::Value>) -> bool {
    const GROUND: &[&str] = &[
        "pre_state",
        "post_state",
        "ledger",
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
        "soil_melt_kg_m2",
        "soil_freeze_kg_m2",
        "snow_contact_out_j_m2",
    ];
    if ground.len() != GROUND.len() || GROUND.iter().any(|key| !ground.contains_key(*key)) {
        return false;
    }
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    for name in ["pre_state", "post_state"] {
        let Some(state) = ground.get(name).and_then(serde_json::Value::as_object) else {
            return false;
        };
        if !valid_ground_clock_state_shape(state) {
            return false;
        }
    }
    if !valid_ground_clock_ledger_shape(ground) {
        return false;
    }
    for key in [
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "snow_contact_out_j_m2",
    ] {
        if !ground.get(key).is_some_and(finite) {
            return false;
        }
    }
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
    ] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|v| v.len() != 9 || v.iter().any(|x| !finite(x)))
        {
            return false;
        }
    }
    for key in ["soil_melt_kg_m2", "soil_freeze_kg_m2"] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|v| {
                v.len() != 10
                    || v.iter()
                        .any(|x| x.as_f64().is_none_or(|n| !n.is_finite() || n < 0.))
            })
        {
            return false;
        }
    }
    true
}

fn valid_ground_clock_state_shape(state: &serde_json::Map<String, serde_json::Value>) -> bool {
    const LITTER: &[&str] = &[
        "total_water_kg_m2",
        "capacity_state",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    const SOIL: &[&str] = &[
        "total_water_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    if state.len() != 2 || !state.contains_key("litter") || !state.contains_key("soil") {
        return false;
    }
    let Some(litter) = state.get("litter").and_then(serde_json::Value::as_object) else {
        return false;
    };
    if litter.len() != LITTER.len()
        || LITTER.iter().any(|key| !litter.contains_key(*key))
        || !matches!(
            litter
                .get("capacity_state")
                .and_then(serde_json::Value::as_str),
            Some("Free" | "CapacityActive")
        )
    {
        return false;
    }
    for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
        if litter
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite() || x < 0.)
        {
            return false;
        }
    }
    if !finite(&litter["enthalpy_j_m2"])
        || litter["temperature_k"]
            .as_f64()
            .is_none_or(|x| !x.is_finite() || x <= 0.)
    {
        return false;
    }
    let Some(soil) = state.get("soil").and_then(serde_json::Value::as_array) else {
        return false;
    };
    if soil.len() != 10 {
        return false;
    }
    for layer in soil {
        let Some(layer) = layer.as_object() else {
            return false;
        };
        if layer.len() != SOIL.len() || SOIL.iter().any(|key| !layer.contains_key(*key)) {
            return false;
        }
        for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
            if layer
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x < 0.)
            {
                return false;
            }
        }
        if !finite(&layer["enthalpy_j_m2"])
            || layer["temperature_k"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x <= 0.)
        {
            return false;
        }
    }
    true
}

fn valid_ground_clock_ledger_shape(ground: &serde_json::Map<String, serde_json::Value>) -> bool {
    const LEDGER: &[&str] = &[
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "liquid_energy_in_j_m2",
        "liquid_energy_out_j_m2",
        "ice_energy_in_j_m2",
        "ice_energy_out_j_m2",
        "rain_energy_in_j_m2",
        "drain_energy_out_j_m2",
        "vapor_energy_in_j_m2",
        "vapor_energy_out_j_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
        "q_sw_j_m2",
        "q_lw_j_m2",
        "sensible_j_m2",
    ];
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    let Some(ledger) = ground.get("ledger").and_then(serde_json::Value::as_object) else {
        return false;
    };
    if ledger.len() != LEDGER.len()
        || LEDGER
            .iter()
            .any(|key| !ledger.get(*key).is_some_and(finite))
    {
        return false;
    }
    // Only gross material magnitudes are nonnegative.  Every enthalpy
    // receipt/storage term has the NG signed convention, including liquid
    // and ice donor/receiver values.
    if [
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
    ]
    .iter()
    .any(|key| ledger[*key].as_f64().is_none_or(|value| value < 0.))
    {
        return false;
    }
    true
}

/// Reconstruct one `GroundClock` at its receiver supports. `ColdV2` uses the
/// same grammar with no V3 drainage receipt (`d = hd = 0`).
fn valid_ground_clock_physical(
    ground: &serde_json::Map<String, serde_json::Value>,
    d: f64,
    hd: f64,
) -> bool {
    let check = || -> Option<()> {
        let pre = ground.get("pre_state")?.as_object()?;
        let post = ground.get("post_state")?.as_object()?;
        let ledger = ground.get("ledger")?.as_object()?;
        let pre_litter = pre.get("litter")?.as_object()?;
        let post_litter = post.get("litter")?.as_object()?;
        if ground_clock_water_is_partitioned(pre_litter) != Some(true)
            || ground_clock_water_is_partitioned(post_litter) != Some(true)
        {
            return None;
        }
        let li = ground_clock_number(ledger, "liquid_in_kg_m2")?;
        let lo = ground_clock_number(ledger, "liquid_out_kg_m2")?;
        let ii = ground_clock_number(ledger, "ice_in_kg_m2")?;
        let io = ground_clock_number(ledger, "ice_out_kg_m2")?;
        let rm = ground_clock_number(ledger, "rain_mass_in_kg_m2")?;
        let dm = ground_clock_number(ledger, "drain_mass_out_kg_m2")?;
        let melt = ground_clock_number(ledger, "litter_melt_kg_m2")?;
        let freeze = ground_clock_number(ledger, "litter_freeze_kg_m2")?;
        if ((ground_clock_number(post_litter, "total_water_kg_m2")?
            - ground_clock_number(pre_litter, "total_water_kg_m2")?)
            - (li + ii + rm + d - lo - io - dm))
            .abs()
            > 1e-9
            || ((ground_clock_number(post_litter, "liquid_kg_m2")?
                - ground_clock_number(pre_litter, "liquid_kg_m2")?)
                - (li - lo + rm - dm + d + melt - freeze))
                .abs()
                > 1e-9
            || ((ground_clock_number(post_litter, "ice_kg_m2")?
                - ground_clock_number(pre_litter, "ice_kg_m2")?)
                - (ii - io - melt + freeze))
                .abs()
                > 1e-9
        {
            return None;
        }
        if (ground_clock_number(ledger, "vapor_energy_in_j_m2")?
            - ground_clock_number(ledger, "liquid_energy_in_j_m2")?
            - ground_clock_number(ledger, "ice_energy_in_j_m2")?)
        .abs()
            > 1e-6
            || (ground_clock_number(ledger, "vapor_energy_out_j_m2")?
                - ground_clock_number(ledger, "liquid_energy_out_j_m2")?
                - ground_clock_number(ledger, "ice_energy_out_j_m2")?)
            .abs()
                > 1e-6
        {
            return None;
        }
        let energy = ground_clock_number(ledger, "liquid_energy_in_j_m2")?
            - ground_clock_number(ledger, "liquid_energy_out_j_m2")?
            + ground_clock_number(ledger, "ice_energy_in_j_m2")?
            - ground_clock_number(ledger, "ice_energy_out_j_m2")?
            + ground_clock_number(ledger, "rain_energy_in_j_m2")?
            - ground_clock_number(ledger, "drain_energy_out_j_m2")?
            + ground_clock_number(ledger, "q_sw_j_m2")?
            + ground_clock_number(ledger, "q_lw_j_m2")?
            - ground_clock_number(ledger, "sensible_j_m2")?
            - ground_clock_number(ground, "top_litter_debit_j_m2")?
            - ground_clock_number(ground, "snow_contact_out_j_m2")?
            + hd;
        if ((ground_clock_number(post_litter, "enthalpy_j_m2")?
            - ground_clock_number(pre_litter, "enthalpy_j_m2")?)
            - energy)
            .abs()
            > 1e-6
        {
            return None;
        }
        valid_ground_clock_soil_physical(ground, pre, post)?;
        Some(())
    };
    check().is_some()
}

fn ground_clock_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<f64> {
    object.get(key)?.as_f64().filter(|value| value.is_finite())
}

fn ground_clock_water_is_partitioned(
    state: &serde_json::Map<String, serde_json::Value>,
) -> Option<bool> {
    Some(
        (ground_clock_number(state, "total_water_kg_m2")?
            - ground_clock_number(state, "liquid_kg_m2")?
            - ground_clock_number(state, "ice_kg_m2")?)
        .abs()
            <= 1e-9,
    )
}

fn valid_ground_clock_soil_physical(
    ground: &serde_json::Map<String, serde_json::Value>,
    pre: &serde_json::Map<String, serde_json::Value>,
    post: &serde_json::Map<String, serde_json::Value>,
) -> Option<()> {
    let owners = ground.get("internal_owner_debits_j_m2")?.as_array()?;
    let receivers = ground.get("internal_receiver_credits_j_m2")?.as_array()?;
    if owners.len() != 9
        || receivers.len() != 9
        || (ground_clock_number(ground, "top_litter_debit_j_m2")?
            + ground_clock_number(ground, "top_soil_credit_j_m2")?)
        .abs()
            > 1e-6
        || owners.iter().zip(receivers).any(|(owner, receiver)| {
            owner
                .as_f64()
                .zip(receiver.as_f64())
                .is_none_or(|(owner, receiver)| (owner + receiver).abs() > 1e-6)
        })
    {
        return None;
    }
    let pre_soil = pre.get("soil")?.as_array()?;
    let post_soil = post.get("soil")?.as_array()?;
    let melts = ground.get("soil_melt_kg_m2")?.as_array()?;
    let freezes = ground.get("soil_freeze_kg_m2")?.as_array()?;
    if pre_soil.len() != 10 || post_soil.len() != 10 || melts.len() != 10 || freezes.len() != 10 {
        return None;
    }
    for index in 0..10 {
        let before = pre_soil[index].as_object()?;
        let after = post_soil[index].as_object()?;
        let m = melts[index].as_f64()?;
        let f = freezes[index].as_f64()?;
        if ground_clock_water_is_partitioned(before) != Some(true)
            || ground_clock_water_is_partitioned(after) != Some(true)
            || (ground_clock_number(after, "total_water_kg_m2")?
                - ground_clock_number(before, "total_water_kg_m2")?)
            .abs()
                > 1e-9
            || ((ground_clock_number(after, "liquid_kg_m2")?
                - ground_clock_number(before, "liquid_kg_m2")?)
                - (m - f))
                .abs()
                > 1e-9
            || ((ground_clock_number(after, "ice_kg_m2")?
                - ground_clock_number(before, "ice_kg_m2")?)
                + m
                - f)
                .abs()
                > 1e-9
        {
            return None;
        }
        let face = if index == 0 {
            -ground_clock_number(ground, "top_soil_credit_j_m2")? - owners[0].as_f64()?
        } else if index == 9 {
            -receivers[8].as_f64()?
        } else {
            -receivers[index - 1].as_f64()? - owners[index].as_f64()?
        };
        if ((ground_clock_number(after, "enthalpy_j_m2")?
            - ground_clock_number(before, "enthalpy_j_m2")?)
            - face)
            .abs()
            > 1e-6
        {
            return None;
        }
    }
    Some(())
}
