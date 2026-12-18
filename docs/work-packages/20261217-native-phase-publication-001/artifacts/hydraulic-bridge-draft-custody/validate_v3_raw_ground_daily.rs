// UNAPPLIED DRAFT — replacement for validate_v3_raw_ground_daily.
// Derived from SC-NATIVEGROUND-001 NG1677–1724 and the independently held
// v2_ground_fold/audit_v2_ground reconstruction.  Apply only after the
// frozen workspace run leaves the source tree.
fn validate_v3_raw_ground_daily(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let obj = |v: &serde_json::Value| v.as_object().ok_or_else(bad);
    let n = |o: &serde_json::Map<String, serde_json::Value>, k: &str| {
        o.get(k).and_then(serde_json::Value::as_f64).filter(|x| x.is_finite()).ok_or_else(bad)
    };
    let diagnostics = obj(value.get("diagnostics").ok_or_else(bad)?)?;
    let hours = diagnostics.get("hourly").and_then(serde_json::Value::as_array).ok_or_else(bad)?;
    let partitions = diagnostics.get("wb14_partitions").and_then(serde_json::Value::as_array).ok_or_else(bad)?;
    let auth = obj(value.get("authoritative").ok_or_else(bad)?)?;
    let footer = obj(value.get("residuals").ok_or_else(bad)?)?;
    if clocks.len() != 48 || hours.len() != 24 || partitions.len() != 24 { return Err(bad()); }
    let mut totals: std::collections::BTreeMap<&str, f64> =
        auth.keys().map(String::as_str).map(|key| (key, 0.)).collect();
    let mut posting: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::new());
    let mut contact_scale = 0.;
    let mut melt = 0.; let mut freeze = 0.; let mut vapor_in = 0.; let mut vapor_out = 0.;
    const LEDGER: &[(&str, &str, f64, u8)] = &[
        ("liquid_in_kg_m2", "vapor_liquid_mass_in_kg_m2", 1., 3),
        ("liquid_out_kg_m2", "vapor_liquid_mass_out_kg_m2", -1., 3),
        ("ice_in_kg_m2", "vapor_ice_mass_in_kg_m2", 1., 5),
        ("ice_out_kg_m2", "vapor_ice_mass_out_kg_m2", -1., 5),
        ("rain_mass_in_kg_m2", "rain_mass_in_kg_m2", 1., 3),
        ("drain_mass_out_kg_m2", "floor_drain_mass_out_kg_m2", -1., 3),
        ("liquid_energy_in_j_m2", "liquid_energy_in_j_m2", 1., 8),
        ("liquid_energy_out_j_m2", "liquid_energy_out_j_m2", -1., 8),
        ("ice_energy_in_j_m2", "ice_energy_in_j_m2", 1., 8),
        ("ice_energy_out_j_m2", "ice_energy_out_j_m2", -1., 8),
        ("rain_energy_in_j_m2", "rain_energy_in_j_m2", 1., 8),
        ("drain_energy_out_j_m2", "floor_drain_energy_out_j_m2", -1., 8),
        ("q_sw_j_m2", "q_sw_j_m2", 1., 8), ("q_lw_j_m2", "q_lw_j_m2", 1., 8),
        ("sensible_j_m2", "sensible_j_m2", -1., 8),
    ];
    for h in 0..24 {
        let hour = obj(&hours[h])?;
        let partition = obj(&partitions[h])?;
        if partition.get("hour_ordinal").and_then(serde_json::Value::as_u64) != Some(h as u64) { return Err(bad()); }
        let first = v3_clock_body(&clocks[2 * h])?;
        let second = v3_clock_body(&clocks[2 * h + 1])?;
        let fg = obj(first.get("ground").ok_or_else(bad)?)?;
        let sg = obj(second.get("ground").ok_or_else(bad)?)?;
        let next = if h == 23 { value.get("final_state") } else {
            v3_clock_body(&clocks[2 * h + 2])?.get("ground").and_then(|g| g.get("pre_state"))
        };
        if fg.get("pre_state") != hour.get("pre_state") || fg.get("post_state") != sg.get("pre_state")
            || sg.get("post_state").and_then(|s| s.get("litter")) != hour.get("post_state").and_then(|s| s.get("litter"))
            || hour.get("post_state") != next { return Err(bad()); }
        let ledger = obj(hour.get("ledger").ok_or_else(bad)?)?;
        for (unit, drain, absolute) in [("kg_m2", "drain_mass_out_kg_m2", 1e-9), ("j_m2", "drain_energy_out_j_m2", 1e-6)] {
            let ingress = n(partition, &format!("ingress_{unit}"))?;
            let infiltration = n(partition, &format!("infiltration_{unit}"))?;
            let retention = n(partition, &format!("retention_{unit}"))?;
            let runoff = n(partition, &format!("runoff_{unit}"))?;
            let scale = ingress.abs() + infiltration.abs() + retention.abs() + runoff.abs() + n(ledger, drain)?.abs();
            if (ingress - infiltration - retention).abs() > absolute + 1e-8 * scale
                || (n(ledger, drain)? - ingress - runoff).abs() > absolute + 1e-8 * scale { return Err(bad()); }
        }
        let left = obj(fg.get("ledger").ok_or_else(bad)?)?;
        let right = obj(sg.get("ledger").ok_or_else(bad)?)?;
        for &(source, target, sign, mask) in LEDGER {
            let x = n(ledger, source)?;
            if x != n(left, source)? + n(right, source)? { return Err(bad()); }
            *totals.get_mut(target).ok_or_else(bad)? += x;
            for axis in 0..4 { if mask & (1 << axis) != 0 { posting[axis].push(sign * x); } }
        }
        for key in ["top_litter_debit_j_m2", "top_soil_credit_j_m2", "snow_contact_out_j_m2"] {
            if n(hour, key)? != n(fg, key)? + n(sg, key)? { return Err(bad()); }
        }
        for key in ["internal_owner_debits_j_m2", "internal_receiver_credits_j_m2", "soil_melt_kg_m2", "soil_freeze_kg_m2"] {
            let combined = hour.get(key).and_then(serde_json::Value::as_array).ok_or_else(bad)?;
            let a = fg.get(key).and_then(serde_json::Value::as_array).ok_or_else(bad)?;
            let b = sg.get(key).and_then(serde_json::Value::as_array).ok_or_else(bad)?;
            if combined.len() != a.len() || combined.len() != b.len() || combined.iter().zip(a).zip(b).any(|((x, y), z)| {
                x.as_f64().filter(|v| v.is_finite()) != y.as_f64().filter(|v| v.is_finite()).zip(z.as_f64().filter(|v| v.is_finite())).map(|(y, z)| y + z)
            }) { return Err(bad()); }
        }
        for direction in ["in", "out"] {
            if (n(ledger, &format!("vapor_energy_{direction}_j_m2"))?
                - n(ledger, &format!("liquid_energy_{direction}_j_m2"))?
                - n(ledger, &format!("ice_energy_{direction}_j_m2"))?).abs() > 1e-6 { return Err(bad()); }
        }
        vapor_in += n(ledger, "vapor_energy_in_j_m2")?;
        vapor_out += n(ledger, "vapor_energy_out_j_m2")?;
        let contacts = [n(fg, "snow_contact_out_j_m2")?, n(sg, "snow_contact_out_j_m2")?];
        let contact = n(hour, "snow_contact_out_j_m2")?;
        if contact != contacts[0] + contacts[1] { return Err(bad()); }
        posting[3].push(-contact); contact_scale += contacts[0].abs() + contacts[1].abs() - contact.abs();
        for key in ["top_litter_debit_j_m2", "top_soil_credit_j_m2"] { posting[3].push(-n(hour, key)?); }
        for key in ["internal_owner_debits_j_m2", "internal_receiver_credits_j_m2"] {
            for x in hour.get(key).and_then(serde_json::Value::as_array).ok_or_else(bad)? {
                posting[3].push(-x.as_f64().filter(|x| x.is_finite()).ok_or_else(bad)?);
            }
        }
        for phase in ["melt", "freeze"] {
            let sum = if phase == "melt" { &mut melt } else { &mut freeze };
            for key in [format!("litter_{phase}_kg_m2"), format!("soil_{phase}_kg_m2"), format!("transport_soil_{phase}_kg_m2")] {
                let values = if key.starts_with("litter") { vec![n(ledger, &key)?] } else {
                    hour.get(&key).and_then(serde_json::Value::as_array).ok_or_else(bad)?.iter()
                        .map(serde_json::Value::as_f64).collect::<Option<Vec<_>>>().ok_or_else(bad)?
                };
                if values.iter().any(|x| !x.is_finite() || *x < 0.) { return Err(bad()); }
                *sum += values.iter().sum::<f64>();
            }
        }
        for phase in [clocks[2 * h].get("phase"), clocks[2 * h + 1].get("phase")].into_iter().flatten() {
            if let Some(drainage) = phase.get("litter_drainage").filter(|x| !x.is_null()) {
                let drainage = obj(drainage)?; let mass = n(drainage, "mass_kg_m2")?; let energy = n(drainage, "enthalpy_j_m2")?;
                posting[0].push(mass); posting[1].push(mass); posting[3].push(energy);
            }
        }
        let mut bridge = [[0.; 4]; 10];
        for edge in hour.get("edges").and_then(serde_json::Value::as_array).ok_or_else(bad)? {
            let edge = obj(edge)?;
            let kind = edge.get("kind").and_then(serde_json::Value::as_str).ok_or_else(bad)?;
            let (side, total, sign, layer) = match kind {
                "external_ingress" => ("receiver_credit", "external_ingress", 1., "receiver_layer"),
                "external_egress" => ("donor_debit", "external_egress", -1., "donor_layer"),
                "internal" => {
                    let donor = edge.get("donor_layer").and_then(serde_json::Value::as_u64).filter(|i| *i < 10).ok_or_else(bad)?;
                    let receiver = edge.get("receiver_layer").and_then(serde_json::Value::as_u64).filter(|i| *i < 10).ok_or_else(bad)?;
                    if donor == receiver { return Err(bad()); }
                    for (side, total, sign, index) in [("donor_debit", "internal_debit", -1., donor as usize), ("receiver_credit", "internal_credit", 1., receiver as usize)] {
                        for (field, unit, axis) in [("mass", "kg_m2", 0usize), ("enthalpy", "j_m2", 3)] {
                            let x = n(edge, &format!("{field}_{unit}"))?;
                            if x != n(edge, &format!("{side}_{field}_{unit}"))? { return Err(bad()); }
                            *totals.get_mut(&format!("{total}_{}_{}", if axis == 3 { "energy" } else { "mass" }, unit)).ok_or_else(bad)? += x;
                            posting[axis].push(sign * x); if axis == 0 { posting[1].push(sign * x); }
                            bridge[index][axis] += sign * x; if axis == 0 { bridge[index][1] += sign * x; }
                        }
                    }
                    continue;
                }
                _ => return Err(bad()),
            };
            let index = edge.get(layer).and_then(serde_json::Value::as_u64).filter(|i| *i < 10).ok_or_else(bad)? as usize;
            for (field, unit, axis) in [("mass", "kg_m2", 0usize), ("enthalpy", "j_m2", 3)] {
                let x = n(edge, &format!("{field}_{unit}"))?;
                if x != n(edge, &format!("{side}_{field}_{unit}"))? { return Err(bad()); }
                *totals.get_mut(&format!("{total}_{}_{}", if axis == 3 { "energy" } else { "mass" }, unit)).ok_or_else(bad)? += x;
                posting[axis].push(sign * x); if axis == 0 { posting[1].push(sign * x); }
                bridge[index][axis] += sign * x; if axis == 0 { bridge[index][1] += sign * x; }
                if kind == "external_egress" && edge.get("sink").and_then(serde_json::Value::as_str) == Some("Plant") {
                    for debit_credit in ["debit", "credit"] { *totals.get_mut(&format!("plant_export_{}_{}_{}", if axis == 3 { "energy" } else { "mass" }, debit_credit, unit)).ok_or_else(bad)? += x; }
                }
            }
        }
        // The hourly transport is after thermal-2: it is the only allowed delta
        // between thermal-2 soil and the next hourly/native state.
        let thermal = obj(sg.get("post_state").ok_or_else(bad)?)?;
        let hydraulic = obj(hour.get("post_state").ok_or_else(bad)?)?;
        let before = thermal.get("soil").and_then(serde_json::Value::as_array).ok_or_else(bad)?;
        let after = hydraulic.get("soil").and_then(serde_json::Value::as_array).ok_or_else(bad)?;
        if before.len() != 10 || after.len() != 10 { return Err(bad()); }
        // Edge local postings are checked by the daily residual below; phase-only
        // state bridge is additionally checked here so a detached closed clock fails.
        let scalar = |v: &serde_json::Value| v.as_f64().filter(|x| x.is_finite()).ok_or_else(bad);
        for layer in 0..10 {
            let tm = n(obj(&before[layer])?, "total_water_kg_m2")?; let tl = n(obj(&before[layer])?, "liquid_kg_m2")?;
            let ti = n(obj(&before[layer])?, "ice_kg_m2")?; let te = n(obj(&before[layer])?, "enthalpy_j_m2")?;
            let melt_x = scalar(hour.get("transport_soil_melt_kg_m2").and_then(serde_json::Value::as_array).ok_or_else(bad)?.get(layer).ok_or_else(bad)?)?;
            let freeze_x = scalar(hour.get("transport_soil_freeze_kg_m2").and_then(serde_json::Value::as_array).ok_or_else(bad)?.get(layer).ok_or_else(bad)?)?;
            if melt_x < 0. || freeze_x < 0. { return Err(bad()); }
            let post = obj(&after[layer])?;
            let expected = [tm + bridge[layer][0], tl + bridge[layer][1] + melt_x - freeze_x,
                ti + bridge[layer][2] - melt_x + freeze_x, te + bridge[layer][3]];
            for (field, want) in [("total_water_kg_m2", expected[0]), ("liquid_kg_m2", expected[1]),
                ("ice_kg_m2", expected[2]), ("enthalpy_j_m2", expected[3])] {
                let limit = if field == "enthalpy_j_m2" { 1e-6 } else { 1e-9 };
                if (n(post, field)? - want).abs() > limit { return Err(bad()); }
            }
        }
    }
    for (key, expected) in totals { if auth.get(key).and_then(serde_json::Value::as_f64) != Some(expected) { return Err(bad()); } }
    for (key, expected) in [("gross_melt_kg_m2", melt), ("gross_freeze_kg_m2", freeze), ("vapor_energy_in_j_m2", vapor_in), ("vapor_energy_out_j_m2", vapor_out)] {
        if diagnostics.get(key).and_then(serde_json::Value::as_f64) != Some(expected) { return Err(bad()); }
    }
    let state_sum = |state: &serde_json::Value, field: &str| -> Result<f64, NativeDayPublicationError> {
        let state = obj(state)?; let mut total = n(obj(state.get("litter").ok_or_else(bad)?)?, field)?;
        for layer in state.get("soil").and_then(serde_json::Value::as_array).ok_or_else(bad)? { total += n(obj(layer)?, field)?; }
        Ok(total)
    };
    for (axis, field, unit, i) in [("mass", "total_water_kg_m2", "kg_m2", 0), ("liquid", "liquid_kg_m2", "kg_m2", 1), ("ice", "ice_kg_m2", "kg_m2", 2), ("energy", "enthalpy_j_m2", "j_m2", 3)] {
        let start = state_sum(value.get("initial_state").ok_or_else(bad)?, field)?; let end = state_sum(value.get("final_state").ok_or_else(bad)?, field)?;
        let mut residual = end - start; let mut scale = start.abs() + end.abs() + if i == 3 { contact_scale } else { 0. };
        for x in &posting[i] { residual -= x; scale += x.abs(); }
        if i == 1 { residual += -melt + freeze; scale += melt + freeze; }
        if i == 2 { residual += melt - freeze; scale += melt + freeze; }
        let limit = if i == 3 { 1e-6 } else { 1e-9 } + 1e-8 * scale;
        if residual.abs() > limit || (n(footer, &format!("{axis}_{unit}"))? - residual).abs() > if i == 3 { 1e-6 } else { 1e-9 }
            || (n(footer, &format!("{axis}_scale_{unit}"))? - scale).abs() > if i == 3 { 1e-6 } else { 1e-9 } { return Err(bad()); }
    }
    Ok(())
}
