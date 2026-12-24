//! Lossless energy operands from immutable Direct custody for the shared reducer.
use crate::native_ground::{
    NativeGroundDrySnow, NativeGroundEnergyOwnership, NativeGroundError,
    NativeGroundGenericColdClock, NativeGroundGenericColdEndpointSeal, NativeGroundLiquidTransfer,
    NativeGroundParameters, NativeGroundReceipt, NativeGroundState,
};
use serde_json::{Value, json};
fn state(s: &NativeGroundState) -> Value {
    json!({"litter":{"enthalpy_j_m2":s.litter.enthalpy.as_j_m2(),"total_water_kg_m2":s.litter.total_water.as_kg_m2(),"liquid_kg_m2":s.litter.liquid.as_kg_m2(),"ice_kg_m2":s.litter.ice.as_kg_m2(),"temperature_k":s.litter.temperature.as_kelvin()},"soil":s.soil.iter().map(|s|json!({"enthalpy_j_m2":s.enthalpy.as_j_m2(),"total_water_kg_m2":s.total_water.as_kg_m2(),"temperature_k":s.temperature.as_kelvin()})).collect::<Vec<_>>()})
}

fn snow(s: Option<&NativeGroundDrySnow>) -> Value {
    s.map_or(Value::Null,|s|json!({"mass_kg_m2":s.upper_mass().as_kg_m2(),"enthalpy_j_m2":s.upper_enthalpy().as_j_m2()}))
}
fn ground(a: &NativeGroundState, b: &NativeGroundState, r: &NativeGroundReceipt) -> Value {
    let l = &r.ledger;
    json!({"pre_state":state(a),"post_state":state(b),"ledger":{"liquid_in_kg_m2":l.liquid_in,"liquid_out_kg_m2":l.liquid_out,"ice_in_kg_m2":l.ice_in,"ice_out_kg_m2":l.ice_out,"rain_mass_in_kg_m2":l.rain_mass_in,"drain_mass_out_kg_m2":l.drain_mass_out,"litter_melt_kg_m2":l.melt,"litter_freeze_kg_m2":l.freeze,"q_sw_j_m2":r.q_sw,"q_lw_j_m2":r.q_lw,"sensible_j_m2":r.sensible,"liquid_energy_in_j_m2":l.liquid_energy_in,"liquid_energy_out_j_m2":l.liquid_energy_out,"ice_energy_in_j_m2":l.ice_energy_in,"ice_energy_out_j_m2":l.ice_energy_out,"rain_energy_in_j_m2":l.rain_energy_in,"drain_energy_out_j_m2":l.drain_energy_out,"vapor_energy_in_j_m2":l.vapor_energy_in,"vapor_energy_out_j_m2":l.vapor_energy_out},"top_litter_debit_j_m2":r.top_litter_debit,"top_soil_credit_j_m2":r.top_soil_credit,"internal_owner_debits_j_m2":r.internal_owner_debits,"internal_receiver_credits_j_m2":r.internal_receiver_credits,"snow_contact_out_j_m2":r.snow_contact_out,"soil_melt_kg_m2":r.soil_melt,"soil_freeze_kg_m2":r.soil_freeze})
}
fn clock(c: &NativeGroundGenericColdClock) -> Value {
    let id = c.identity().clock();
    let id = json!({"tile":id.tile,"provider":id.provider,"ordinal":id.ordinal,"exact_start_seconds":id.exact_start_seconds,"exact_end_seconds":id.exact_end_seconds});
    let endpoint = match c.identity().endpoint() {
        NativeGroundGenericColdEndpointSeal::Null => Value::Null,
        NativeGroundGenericColdEndpointSeal::Zero { .. } => {
            json!({"mass_kg_m2":0.,"enthalpy_j_m2":0.})
        }
        NativeGroundGenericColdEndpointSeal::Positive(p) => {
            json!({"mass_kg_m2":p.receipt.mass().as_kg_m2(),"enthalpy_j_m2":p.receipt.enthalpy().as_j_m2()})
        }
    };
    let mut g = ground(c.pre_ground(), c.post_ground(), c.ground_receipt());
    if let Some(history) = c.litter_phase_history_json() {
        let snow_report = c.report().map_or(Value::Null, night_report);
        return json!({"kind":"litter_phase_v7","litter_phase":{"identity":id,"request_interval_id":c.request().interval.interval_id,"thermal_interval_id":c.identity().thermal_interval_id(),"cover_proposal_id":c.identity().cover_proposal_id(),"pre_snow":snow(c.pre_snow()),"post_snow":snow(c.post_snow()),"endpoint_receipt":endpoint,"ground":g,"snow":snow_report,"phase_history":history}});
    }
    if let Some(r) = c.common_node() {
        g["energy_owner"] = json!("composite_surface_epochs");
        let mut cg = ground(&r.contact_ground, &r.common_ground, &r.common_receipt);
        cg["energy_owner"] = json!("joint_surface");
        let bare=r.bare.as_ref().map_or(Value::Null,|b|json!({"elapsed_s":r.remainder_elapsed_s,"ground":ground(&r.common_ground,&b.poststate,&b.receipt)}));
        return json!({"kind":"common_node_v4","common_node":{"identity":id,"ground":g,"prefix_ground":ground(c.pre_ground(),&r.prefix_ground,&r.prefix_receipt),"common_ground":cg,"pre":{"snow":snow(c.pre_snow())},"prefix_snow":night_report(&r.prefix_snow),"contact_snow":snow(Some(&r.contact_snow)),"event":common_node_state(&r.contact),"post":common_node_state(&r.common),"integrals":common_node_integrals(&r.integrals),"litter_drainage":if r.integrals.melt_kg_m2==0.{Value::Null}else{json!({"mass_kg_m2":r.integrals.melt_kg_m2,"enthalpy_j_m2":333_600.*r.integrals.melt_kg_m2})},"contact_projection":r.contact_projection,"event_ground":state(&r.contact_ground),"prefix_elapsed_s":r.prefix_elapsed_s,"common_elapsed_s":r.common_elapsed_s,"remainder_elapsed_s":r.remainder_elapsed_s,"bare_remainder":bare,"endpoint_receipt":endpoint}});
    }
    if let Some(p) = c.phase() {
        return json!({"kind":"phase_v3","phase":{"identity":id,"ground":g,"pre_snow":snow(c.pre_snow()),"post_snow":snow(c.post_snow()),"endpoint_receipt":endpoint,"litter_drainage":if p.drainage_kg_m2==0.{Value::Null}else{json!({"enthalpy_j_m2":p.drainage_enthalpy_j_m2})},"integrals":{"frost_kg_m2":p.frost_kg_m2,"sublimation_kg_m2":p.sublimation_kg_m2,"melt_kg_m2":p.melt_kg_m2,"frost_vapor_in_j_m2":p.frost_vapor_in_j_m2,"sublimation_vapor_out_j_m2":p.sublimation_vapor_out_j_m2,"condensation_vapor_in_j_m2":p.condensation_vapor_in_j_m2,"evaporation_vapor_out_j_m2":p.evaporation_vapor_out_j_m2,"snow_sw_j_m2":p.snow_sw_j_m2,"snow_lw_j_m2":p.snow_lw_j_m2,"snow_sensible_j_m2":p.snow_sensible_j_m2,"litter_to_snow_j_m2":p.litter_to_snow_j_m2,"drainage_enthalpy_j_m2":p.drainage_enthalpy_j_m2}}});
    }
    let flux=c.report().map_or_else(||json!({"frost_kg_m2":0.,"sublimation_kg_m2":0.,"vapor_in_j_m2":0.,"vapor_out_j_m2":0.,"sw_j_m2":0.,"lw_j_m2":0.,"sensible_in_j_m2":0.,"contact_in_j_m2":0.}),night_report);
    json!({"kind":"cold_v2","cold":{"identity":id,"ground":g,"pre_snow":snow(c.pre_snow()),"post_snow":snow(c.post_snow()),"endpoint_receipt":endpoint,"snow":flux}})
}
pub(crate) fn reduce(
    inventory: &crate::direct_runtime::DirectNativeDailyInventory,
) -> Result<crate::native_energy_v4::EnergyAccountingV4, crate::native_energy_v4::NativeEnergyError>
{
    let records = &inventory.generic_cold_records;
    for record in records.as_ref() {
        validate_scope(record)
            .map_err(|_| crate::native_energy_v4::NativeEnergyError::Serialize)?;
        if let Some(common) = record.common_node() {
            crate::native_ground::validate_common_node_owner_epoch(
                common,
                inventory.admitted_parameters(),
            )
            .map_err(|_| crate::native_energy_v4::NativeEnergyError::Serialize)?;
        }
    }
    let mut hours = Vec::new();
    let mut wb = Vec::new();
    for (h, r) in inventory.receipts.iter().enumerate() {
        let mut edges = Vec::new();
        for e in &r.completed.transport.edge_receipts {
            let (kind, donor, receiver) = match &e.transfer {
                NativeGroundLiquidTransfer::ExternalIngress { receiver_layer, .. } => {
                    ("external_ingress", None, Some(*receiver_layer))
                }
                NativeGroundLiquidTransfer::ExternalEgress { donor_layer, .. } => {
                    ("external_egress", Some(*donor_layer), None)
                }
                NativeGroundLiquidTransfer::Internal {
                    donor_layer,
                    receiver_layer,
                    ..
                } => ("internal", Some(*donor_layer), Some(*receiver_layer)),
            };
            let mut edge = json!({"kind":kind,"donor_layer":donor,"receiver_layer":receiver,"enthalpy_j_m2":e.enthalpy.as_j_m2(),"donor_debit_enthalpy_j_m2":e.donor_debit_enthalpy.map(openwepp_unit_boundary::AreaEnergy::as_j_m2),"receiver_credit_enthalpy_j_m2":e.receiver_credit_enthalpy.map(openwepp_unit_boundary::AreaEnergy::as_j_m2)});
            // Preserve the wire grammar: a nonexistent edge side is absent.
            edge.as_object_mut()
                .ok_or(crate::native_energy_v4::NativeEnergyError::Serialize)?
                .retain(|_, value| !value.is_null());
            edges.push(edge);
        }
        let pair = records
            .get(h * 2..h * 2 + 2)
            .ok_or(crate::native_energy_v4::NativeEnergyError::Serialize)?;
        let composite = pair.iter().any(|c| c.common_node().is_some());
        hours.push(json!({"pre_state":state(&r.thermal_prestate),"post_state":state(&r.completed.transport.poststate),"edges":edges,"energy_scope":if composite{"composite_surface_epochs"}else{"separate_litter"}}));
        wb.push(json!({"ingress_j_m2":r.wb14_ingress_energy.as_j_m2()}));
    }
    let first = records
        .first()
        .ok_or(crate::native_energy_v4::NativeEnergyError::Serialize)?;
    let last = records
        .last()
        .ok_or(crate::native_energy_v4::NativeEnergyError::Serialize)?;
    crate::native_energy_v4::reduce_native_daily_energy_v4(
        &json!({"identity":{"day_ordinal":first.identity().clock().ordinal/48},"initial_state":state(&inventory.initial),"final_state":state(&inventory.final_state),"diagnostics":{"hourly":hours,"wb14_partitions":wb},"cold_snow":{"initial_snow":snow(first.pre_snow()),"final_snow":snow(last.post_snow()),"clocks":records.iter().map(clock).collect::<Vec<_>>()}}),
    )
}

fn common_node_state(value: &crate::NativeGroundCommonNodeStateReport) -> serde_json::Value {
    serde_json::json!({"snow_ice_kg_m2":value.snow_ice_kg_m2,"litter_total_kg_m2":value.litter_total_kg_m2,"litter_liquid_kg_m2":value.litter_liquid_kg_m2,"litter_ice_kg_m2":value.litter_ice_kg_m2,"enthalpy_j_m2":value.enthalpy_j_m2,"temperature_k":value.temperature_k})
}

fn common_node_integrals(
    value: &crate::NativeGroundCommonNodeIntegralsReport,
) -> serde_json::Value {
    serde_json::json!({"snow_ice_vapor_in_kg_m2":value.snow_ice_vapor_in_kg_m2,"snow_ice_vapor_out_kg_m2":value.snow_ice_vapor_out_kg_m2,"litter_liquid_vapor_in_kg_m2":value.litter_liquid_vapor_in_kg_m2,"litter_liquid_vapor_out_kg_m2":value.litter_liquid_vapor_out_kg_m2,"litter_ice_vapor_in_kg_m2":value.litter_ice_vapor_in_kg_m2,"litter_ice_vapor_out_kg_m2":value.litter_ice_vapor_out_kg_m2,"melt_kg_m2":value.melt_kg_m2,"freeze_kg_m2":value.freeze_kg_m2,"drainage_kg_m2":value.melt_kg_m2,"drainage_enthalpy_j_m2":333_600.0*value.melt_kg_m2,"snow_sw_j_m2":value.snow_shortwave_j_m2,"snow_lw_j_m2":value.snow_longwave_j_m2,"litter_sw_j_m2":value.litter_shortwave_j_m2,"litter_lw_j_m2":value.litter_longwave_j_m2,"sensible_j_m2":value.sensible_j_m2,"snow_sensible_j_m2":value.snow_sensible_j_m2,"litter_sensible_j_m2":value.litter_sensible_j_m2,"soil_top_debit_j_m2":value.soil_top_debit_j_m2,"soil_top_credit_j_m2":value.soil_top_credit_j_m2,"ice_vapor_in_j_m2":value.ice_vapor_in_energy_j_m2,"ice_vapor_out_j_m2":value.ice_vapor_out_energy_j_m2,"liquid_vapor_in_j_m2":value.liquid_vapor_in_energy_j_m2,"liquid_vapor_out_j_m2":value.liquid_vapor_out_energy_j_m2,"litter_ice_vapor_in_j_m2":value.litter_ice_vapor_in_energy_j_m2,"litter_ice_vapor_out_j_m2":value.litter_ice_vapor_out_energy_j_m2})
}

fn night_report(value: &crate::NativeGroundNightReport) -> serde_json::Value {
    serde_json::json!({"frost_kg_m2":value.frost.as_kg_m2(),"sublimation_kg_m2":value.sublimation.as_kg_m2(),"vapor_in_j_m2":value.vapor_in.as_j_m2(),"vapor_out_j_m2":value.vapor_out.as_j_m2(),"sw_j_m2":value.snow_sw.as_j_m2(),"lw_j_m2":value.snow_lw.as_j_m2(),"sensible_in_j_m2":value.snow_sensible.as_j_m2(),"contact_in_j_m2":value.litter_to_snow.as_j_m2()})
}

#[allow(clippy::float_cmp)] // Report age is exact retained history custody.
pub(crate) fn validate_thermal(
    c: &NativeGroundGenericColdClock,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    validate_scope(c)?;
    if let Some(history) = c.litter_phase_history_json() {
        let report = c
            .report()
            .ok_or(NativeGroundError::Conservation("R58 snow report"))?;
        let history_age = history
            .pointer("/whole/end_state/snow/age_days")
            .and_then(Value::as_f64)
            .filter(|age| age.is_finite())
            .ok_or(NativeGroundError::Conservation("R58 snow history age"))?;
        if report.age_days != history_age {
            return Err(NativeGroundError::Conservation("R58 snow age custody"));
        }
    }
    if let Some(common) = c.common_node() {
        crate::native_ground::validate_common_node_owner_epoch(common, parameters)?;
    }
    crate::native_energy_v4::validate_thermal_record(&clock(c))
        .map_err(|_| NativeGroundError::Conservation("SC47 owner epochs"))
}

fn validate_scope(c: &NativeGroundGenericColdClock) -> Result<(), NativeGroundError> {
    let expected = if let Some(common) = c.common_node() {
        if common.common_receipt.energy_ownership != NativeGroundEnergyOwnership::JointSurface
            || common.prefix_receipt.energy_ownership != NativeGroundEnergyOwnership::SeparateLitter
            || common.contact_receipt.energy_ownership
                != NativeGroundEnergyOwnership::SeparateLitter
            || common.bare.as_ref().is_some_and(|b| {
                b.receipt.energy_ownership != NativeGroundEnergyOwnership::SeparateLitter
            })
        {
            return Err(NativeGroundError::Conservation("SC47 segment ownership"));
        }
        NativeGroundEnergyOwnership::CompositeSurfaceEpochs
    } else {
        NativeGroundEnergyOwnership::SeparateLitter
    };
    if c.ground_receipt().energy_ownership != expected {
        return Err(NativeGroundError::Conservation("SC47 clock ownership"));
    }
    Ok(())
}
