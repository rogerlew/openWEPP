//! Raw SC47 owner epochs. No advertised balance is an input.
#![allow(clippy::many_single_char_names)] // H/Q and signed leaf operands follow the contract notation.
use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyClockIdentityV4 {
    pub tile: u64,
    pub provider: u64,
    pub ordinal: u64,
    pub exact_start_seconds: u64,
    pub exact_end_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyBalanceV4 {
    pub residual_j_m2: f64,
    pub scale_j_m2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerEnergyBalancesV4 {
    pub snow: Option<EnergyBalanceV4>,
    pub litter: Option<EnergyBalanceV4>,
    pub joint_surface: Option<EnergyBalanceV4>,
    pub soil: [EnergyBalanceV4; 10],
    pub system: EnergyBalanceV4,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockEnergyBalancesV4 {
    pub identity: EnergyClockIdentityV4,
    pub balances: OwnerEnergyBalancesV4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyOwnershipTransferKindV4 {
    MergeSurface,
    RetireJoint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyOwnershipTransferV4 {
    pub identity: EnergyClockIdentityV4,
    pub kind: EnergyOwnershipTransferKindV4,
    pub elapsed_s: f64,
    pub balance: EnergyBalanceV4,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnergyAccountingV4 {
    pub scope: EnergyAccountingScopeV4,
    pub clocks: Vec<ClockEnergyBalancesV4>,
    pub ownership_transfers: Vec<EnergyOwnershipTransferV4>,
    pub daily: OwnerEnergyBalancesV4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnergyAccountingScopeV4 {
    #[serde(rename = "snow_litter_soil_owner_epochs")]
    SnowLitterSoilOwnerEpochs,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialResidualsV4 {
    pub mass_kg_m2: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub mass_scale_kg_m2: f64,
    pub liquid_scale_kg_m2: f64,
    pub ice_scale_kg_m2: f64,
}

#[derive(Debug)]
pub enum NativeEnergyError {
    Invalid { field: &'static str },
    Serialize,
}
use serde_json::Value;
type Result<T> = std::result::Result<T, NativeEnergyError>;
fn invalid<T>() -> Result<T> {
    Err(NativeEnergyError::Invalid {
        field: "native_daily_v4.owner_energy",
    })
}
fn get<'a>(v: &'a Value, key: &str) -> Result<&'a Value> {
    v.get(key).ok_or(NativeEnergyError::Invalid {
        field: "native_daily_v4.owner_operand",
    })
}
fn n(v: &Value, key: &str) -> Result<f64> {
    num(get(v, key)?)
}
fn num(v: &Value) -> Result<f64> {
    v.as_f64()
        .filter(|x| x.is_finite())
        .ok_or(NativeEnergyError::Invalid {
            field: "native_daily_v4.owner_operand",
        })
}
fn arr<'a>(v: &'a Value, key: &str, len: usize) -> Result<&'a Vec<Value>> {
    let a = get(v, key)?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?;
    if a.len() != len {
        return invalid();
    }
    Ok(a)
}
#[cfg_attr(test, track_caller)]
fn eq(a: f64, b: f64) -> Result<()> {
    if a != b {
        return invalid();
    }
    Ok(())
}
fn checked(r: f64, s: f64) -> Result<EnergyBalanceV4> {
    if !r.is_finite() || !s.is_finite() || s < 0. || r.abs() > 1e-6 + 1e-8 * s {
        return invalid();
    }
    Ok(EnergyBalanceV4 {
        residual_j_m2: r,
        scale_j_m2: s,
    })
}
#[derive(Clone, Default)]
struct Epoch {
    start: f64,
    end: f64,
    terms: Vec<f64>,
    scale_terms: Vec<f64>,
}
#[derive(Clone, Default)]
struct Book {
    epochs: Vec<Epoch>,
    active: bool,
}
impl Book {
    fn leaf(&mut self, start: f64, end: f64, terms: &[f64]) -> Result<()> {
        self.leaf_with_scale(start, end, terms, terms)
    }
    fn leaf_with_scale(
        &mut self,
        start: f64,
        end: f64,
        terms: &[f64],
        scale_terms: &[f64],
    ) -> Result<()> {
        checked(
            end - start + terms.iter().sum::<f64>(),
            start.abs() + end.abs() + scale_terms.iter().map(|x| x.abs()).sum::<f64>(),
        )?;
        if self.active {
            let e = self.epochs.last_mut().ok_or(NativeEnergyError::Serialize)?;
            eq(e.end, start)?;
            e.end = end;
            e.terms.extend_from_slice(terms);
            e.scale_terms.extend_from_slice(scale_terms);
        } else {
            self.epochs.push(Epoch {
                start,
                end,
                terms: terms.to_vec(),
                scale_terms: scale_terms.to_vec(),
            });
            self.active = true;
        }
        Ok(())
    }
    fn finish(&self) -> Result<Option<EnergyBalanceV4>> {
        if self.epochs.is_empty() {
            return Ok(None);
        }
        let mut r = 0.;
        let mut s = 0.;
        for e in &self.epochs {
            r += e.end - e.start;
            s += e.start.abs() + e.end.abs();
            for t in &e.terms {
                r += t;
            }
            for term in &e.scale_terms {
                s += term.abs();
            }
        }
        Ok(Some(checked(r, s)?))
    }
}
#[derive(Clone, Default)]
struct SystemBook {
    start: Option<Vec<f64>>,
    end: Vec<f64>,
    terms: Vec<f64>,
    scale_terms: Vec<f64>,
    faces: Vec<f64>,
}
impl SystemBook {
    fn balance(
        pre: &[f64],
        post: &[f64],
        terms: &[f64],
        scale_terms: &[f64],
        faces: &[f64],
    ) -> Result<EnergyBalanceV4> {
        checked(
            post.iter().sum::<f64>() - pre.iter().sum::<f64>() + terms.iter().sum::<f64>(),
            pre.iter()
                .chain(post)
                .chain(scale_terms)
                .chain(faces)
                .map(|x| x.abs())
                .sum(),
        )
    }
    fn append(
        &mut self,
        pre: &[f64],
        post: &[f64],
        terms: &[f64],
        scale_terms: &[f64],
        faces: &[f64],
    ) -> Result<()> {
        Self::balance(pre, post, terms, scale_terms, faces)?;
        if self.start.is_some() {
            if self.end != pre {
                return invalid();
            }
        } else {
            self.start = Some(pre.to_vec());
        }
        self.end = post.to_vec();
        self.terms.extend_from_slice(terms);
        self.scale_terms.extend_from_slice(scale_terms);
        self.faces.extend_from_slice(faces);
        Ok(())
    }
    fn finish(&self) -> Result<EnergyBalanceV4> {
        Self::balance(
            self.start.as_ref().ok_or(NativeEnergyError::Serialize)?,
            &self.end,
            &self.terms,
            &self.scale_terms,
            &self.faces,
        )
    }
}
#[derive(Clone, Default)]
struct Books {
    owners: [Book; 13],
    system: SystemBook,
}
impl Books {
    fn leaf(&mut self, owner: usize, start: f64, end: f64, terms: &[f64]) -> Result<()> {
        self.owners[owner].leaf(start, end, terms)
    }
    fn close(&mut self, owner: usize) {
        self.owners[owner].active = false;
    }
    fn system(
        &mut self,
        pre: &[f64],
        post: &[f64],
        terms: &[f64],
        scale_terms: &[f64],
        faces: &[f64],
    ) -> Result<()> {
        self.system.append(pre, post, terms, scale_terms, faces)
    }
    fn finish(&self, final_stores: &[f64]) -> Result<OwnerEnergyBalancesV4> {
        if self.system.end != final_stores {
            return invalid();
        }
        let mut soils = Vec::new();
        for b in &self.owners[3..] {
            soils.push(b.finish()?.ok_or(NativeEnergyError::Serialize)?);
        }
        Ok(OwnerEnergyBalancesV4 {
            snow: self.owners[0].finish()?,
            litter: self.owners[1].finish()?,
            joint_surface: self.owners[2].finish()?,
            soil: soils.try_into().map_err(|_| NativeEnergyError::Serialize)?,
            system: self.system.finish()?,
        })
    }
}
#[derive(Clone)]
enum Action {
    Leaf(usize, f64, f64, Vec<f64>, Option<Vec<f64>>),
    Close(usize),
}
#[derive(Default)]
struct RawClock {
    actions: Vec<Action>,
    external: Vec<f64>,
    external_scale_overrides: Vec<(usize, [f64; 2])>,
    faces: Vec<f64>,
}
impl RawClock {
    fn leaf(&mut self, i: usize, a: f64, b: f64, t: Vec<f64>) {
        self.actions.push(Action::Leaf(i, a, b, t, None));
    }
    fn close(&mut self, i: usize) {
        self.actions.push(Action::Close(i));
    }
    fn apply(&self, b: &mut Books, pre: &[f64], post: &[f64]) -> Result<()> {
        for a in &self.actions {
            match a {
                Action::Leaf(i, x, y, t, scale) => {
                    if let Some(scale) = scale {
                        b.owners[*i].leaf_with_scale(*x, *y, t, scale)?;
                    } else {
                        b.leaf(*i, *x, *y, t)?;
                    }
                }
                Action::Close(i) => b.close(*i),
            }
        }
        let mut scale_terms = Vec::new();
        for (index, value) in self.external.iter().enumerate() {
            if let Some((_, components)) = self
                .external_scale_overrides
                .iter()
                .find(|(i, _)| *i == index)
            {
                scale_terms.extend_from_slice(components);
            } else {
                scale_terms.push(*value);
            }
        }
        b.system(pre, post, &self.external, &scale_terms, &self.faces)
    }
}
fn stores(state: &Value, snow: Option<f64>) -> Result<Vec<f64>> {
    let mut out = vec![n(get(state, "litter")?, "enthalpy_j_m2")?];
    for s in arr(state, "soil", 10)? {
        out.push(n(s, "enthalpy_j_m2")?);
    }
    if let Some(h) = snow {
        out.push(h);
    }
    Ok(out)
}
fn snow(v: &Value) -> Result<Option<f64>> {
    if v.is_null() {
        Ok(None)
    } else {
        let m = n(v, "mass_kg_m2")?;
        if m < 0. {
            return invalid();
        }
        let h = n(v, "enthalpy_j_m2")?;
        if m == 0. {
            eq(h, 0.)?;
            Ok(None)
        } else {
            Ok(Some(h))
        }
    }
}
fn soil(g: &Value, r: &mut RawClock) -> Result<()> {
    let pre = arr(get(g, "pre_state")?, "soil", 10)?;
    let post = arr(get(g, "post_state")?, "soil", 10)?;
    let debit = arr(g, "internal_owner_debits_j_m2", 9)?;
    let credit = arr(g, "internal_receiver_credits_j_m2", 9)?;
    let top = n(g, "top_litter_debit_j_m2")?;
    let recv = n(g, "top_soil_credit_j_m2")?;
    eq(top, -recv)?;
    r.faces.extend([top, recv]);
    for i in 0..9 {
        let d = num(&debit[i])?;
        let c = num(&credit[i])?;
        eq(d, -c)?;
        r.faces.extend([d, c]);
    }
    for i in 0..10 {
        r.leaf(
            i + 3,
            n(&pre[i], "enthalpy_j_m2")?,
            n(&post[i], "enthalpy_j_m2")?,
            vec![
                if i == 0 { recv } else { num(&credit[i - 1])? },
                if i == 9 { 0. } else { num(&debit[i])? },
            ],
        );
    }
    Ok(())
}
fn ordinary(g: &Value, drain: f64, r: &mut RawClock) -> Result<()> {
    let l = get(g, "ledger")?;
    let t = vec![
        -n(l, "q_sw_j_m2")?,
        -n(l, "q_lw_j_m2")?,
        n(l, "sensible_j_m2")?,
        n(g, "snow_contact_out_j_m2")?,
        n(g, "top_litter_debit_j_m2")?,
        -n(l, "liquid_energy_in_j_m2")?,
        n(l, "liquid_energy_out_j_m2")?,
        -n(l, "ice_energy_in_j_m2")?,
        n(l, "ice_energy_out_j_m2")?,
        -n(l, "rain_energy_in_j_m2")?,
        n(l, "drain_energy_out_j_m2")?,
        -drain,
    ];
    checked(
        n(l, "vapor_energy_in_j_m2")?
            - n(l, "liquid_energy_in_j_m2")?
            - n(l, "ice_energy_in_j_m2")?,
        n(l, "vapor_energy_in_j_m2")?.abs()
            + n(l, "liquid_energy_in_j_m2")?.abs()
            + n(l, "ice_energy_in_j_m2")?.abs(),
    )?;
    checked(
        n(l, "vapor_energy_out_j_m2")?
            - n(l, "liquid_energy_out_j_m2")?
            - n(l, "ice_energy_out_j_m2")?,
        n(l, "vapor_energy_out_j_m2")?.abs()
            + n(l, "liquid_energy_out_j_m2")?.abs()
            + n(l, "ice_energy_out_j_m2")?.abs(),
    )?;
    r.external.extend(
        t.iter()
            .enumerate()
            .filter_map(|(i, x)| (![3, 4, 11].contains(&i)).then_some(*x)),
    );
    r.faces.extend([t[3], -t[3], drain, -drain]);
    r.leaf(
        1,
        n(get(get(g, "pre_state")?, "litter")?, "enthalpy_j_m2")?,
        n(get(get(g, "post_state")?, "litter")?, "enthalpy_j_m2")?,
        t,
    );
    soil(g, r)
}
fn cold_terms(f: &Value) -> Result<Vec<f64>> {
    Ok(vec![
        -n(f, "vapor_in_j_m2")?,
        n(f, "vapor_out_j_m2")?,
        -n(f, "sw_j_m2")?,
        -n(f, "lw_j_m2")?,
        -n(f, "sensible_in_j_m2")?,
        -n(f, "contact_in_j_m2")?,
    ])
}
fn snow_leaf(r: &mut RawClock, pre: Option<f64>, post: Option<f64>, terms: Vec<f64>) -> Result<()> {
    if pre.is_some() || post.is_some() {
        r.leaf(0, pre.unwrap_or(0.), post.unwrap_or(0.), terms);
        if post.is_none() {
            r.close(0);
        }
    } else if terms.iter().any(|x| *x != 0.) {
        return invalid();
    }
    Ok(())
}
fn separate(body: &Value, phase: bool) -> Result<RawClock> {
    if snow(get(body, "endpoint_receipt")?)?.is_some() && snow(get(body, "post_snow")?)?.is_none() {
        return invalid();
    }
    let mass = |value: &Value| -> Result<f64> {
        if value.is_null() {
            Ok(0.)
        } else {
            n(value, "mass_kg_m2")
        }
    };
    let flux = get(body, if phase { "integrals" } else { "snow" })?;
    let pre_mass = mass(get(body, "pre_snow")?)?;
    let post_mass = mass(get(body, "post_snow")?)?;
    let endpoint_mass = mass(get(body, "endpoint_receipt")?)?;
    let mass_residual = post_mass - pre_mass - endpoint_mass - n(flux, "frost_kg_m2")?
        + n(flux, "sublimation_kg_m2")?
        + if phase { n(flux, "melt_kg_m2")? } else { 0. };
    if !mass_residual.is_finite() || mass_residual.abs() > 1e-9 {
        return invalid();
    }
    let mut r = RawClock::default();
    let g = get(body, "ground")?;
    let hp = snow(get(body, "endpoint_receipt")?)?.unwrap_or(0.);
    let mut t;
    if phase {
        let f = get(body, "integrals")?;
        let d = n(f, "drainage_enthalpy_j_m2")?;
        let actual = get(body, "litter_drainage")?;
        eq(
            d,
            if actual.is_null() {
                0.
            } else {
                n(actual, "enthalpy_j_m2")?
            },
        )?;
        eq(n(f, "litter_to_snow_j_m2")?, n(g, "snow_contact_out_j_m2")?)?;
        ordinary(g, d, &mut r)?;
        t = vec![
            -n(f, "frost_vapor_in_j_m2")?,
            n(f, "sublimation_vapor_out_j_m2")?,
            -n(f, "condensation_vapor_in_j_m2")?,
            n(f, "evaporation_vapor_out_j_m2")?,
            -n(f, "snow_sw_j_m2")?,
            -n(f, "snow_lw_j_m2")?,
            -n(f, "snow_sensible_j_m2")?,
            -n(f, "litter_to_snow_j_m2")?,
            d,
        ];
        r.external.extend_from_slice(&t[..7]);
    } else {
        let f = get(body, "snow")?;
        eq(n(f, "contact_in_j_m2")?, n(g, "snow_contact_out_j_m2")?)?;
        ordinary(g, 0., &mut r)?;
        t = cold_terms(f)?;
        r.external.extend_from_slice(&t[..5]);
    }
    t.push(-hp);
    r.external.push(-hp);
    snow_leaf(
        &mut r,
        snow(get(body, "pre_snow")?)?,
        snow(get(body, "post_snow")?)?,
        t,
    )?;
    Ok(r)
}
#[allow(clippy::too_many_lines)] // One ordered ownership transaction retains all transforms and raw terms.
fn common(
    body: &Value,
    id: &EnergyClockIdentityV4,
    transfers: &mut Vec<EnergyOwnershipTransferV4>,
) -> Result<RawClock> {
    common_material(body)?;
    common_receipt_aliases(body)?;
    let mut r = RawClock::default();
    let prefix = get(body, "prefix_ground")?;
    ordinary(prefix, 0., &mut r)?;
    let f = get(body, "prefix_snow")?;
    eq(
        n(f, "contact_in_j_m2")?,
        n(prefix, "snow_contact_out_j_m2")?,
    )?;
    let t = cold_terms(f)?;
    r.external.extend_from_slice(&t[..5]);
    let hs = n(get(body, "contact_snow")?, "enthalpy_j_m2")?;
    snow_leaf(&mut r, snow(get(get(body, "pre")?, "snow")?)?, Some(hs), t)?;
    let hl = n(get(get(prefix, "post_state")?, "litter")?, "enthalpy_j_m2")?;
    let p = get(body, "contact_projection")?;
    let q = n(p, "litter_to_snow_heat_j_m2")?;
    let d = n(p, "meltwater_enthalpy_to_litter_j_m2")?;
    let event_ground = get(body, "event_ground")?;
    if get(prefix, "pre_state")? != get(get(body, "ground")?, "pre_state")?
        || get(get(prefix, "post_state")?, "soil")? != get(event_ground, "soil")?
        || event_ground != get(get(body, "common_ground")?, "pre_state")?
    {
        return invalid();
    }
    let sp = hs + q - d;
    let lp = hl - q + d;
    let actual_lp = n(get(event_ground, "litter")?, "enthalpy_j_m2")?;
    checked(actual_lp - lp, actual_lp.abs() + lp.abs())?;
    let durations = [
        n(body, "prefix_elapsed_s")?,
        n(body, "common_elapsed_s")?,
        n(body, "remainder_elapsed_s")?,
    ];
    if durations.iter().any(|x| *x < 0.)
        || durations[1] <= 0.
        || (durations.iter().sum::<f64>() - 1800.).abs() > 1e-6
    {
        return invalid();
    }
    r.leaf(0, hs, sp, vec![-q, d]);
    r.leaf(1, hl, lp, vec![q, -d]);
    r.faces.extend([-q, d, q, -d]);
    r.close(0);
    r.close(1);
    let event = get(body, "event")?;
    let post = get(body, "post")?;
    let h0 = n(event, "enthalpy_j_m2")?;
    let h1 = n(post, "enthalpy_j_m2")?;
    let elapsed = n(body, "prefix_elapsed_s")?;
    transfers.push(EnergyOwnershipTransferV4 {
        identity: id.clone(),
        kind: EnergyOwnershipTransferKindV4::MergeSurface,
        elapsed_s: elapsed,
        balance: checked(h0 - sp - lp, h0.abs() + sp.abs() + lp.abs())?,
    });
    let g = get(body, "common_ground")?;
    if get(g, "energy_owner")?.as_str() != Some("joint_surface")
        || get(get(body, "ground")?, "energy_owner")?.as_str() != Some("composite_surface_epochs")
    {
        return invalid();
    }
    eq(n(g, "snow_contact_out_j_m2")?, 0.)?;
    let i = get(body, "integrals")?;
    let t = vec![
        -n(i, "snow_sw_j_m2")?,
        -n(i, "snow_lw_j_m2")?,
        -n(i, "litter_sw_j_m2")?,
        -n(i, "litter_lw_j_m2")?,
        -n(i, "sensible_j_m2")?,
        n(i, "soil_top_debit_j_m2")?,
        -n(i, "ice_vapor_in_j_m2")?,
        n(i, "ice_vapor_out_j_m2")?,
        -n(i, "liquid_vapor_in_j_m2")?,
        n(i, "liquid_vapor_out_j_m2")?,
        -n(i, "litter_ice_vapor_in_j_m2")?,
        n(i, "litter_ice_vapor_out_j_m2")?,
    ];
    eq(t[5], n(g, "top_litter_debit_j_m2")?)?;
    eq(n(i, "soil_top_credit_j_m2")?, n(g, "top_soil_credit_j_m2")?)?;
    let sensible_components = [-n(i, "snow_sensible_j_m2")?, -n(i, "litter_sensible_j_m2")?];
    r.external_scale_overrides
        .push((r.external.len() + 4, sensible_components));
    r.external.extend(
        t.iter()
            .enumerate()
            .filter_map(|(i, x)| (i != 5).then_some(*x)),
    );
    let mut joint_scale = t.clone();
    joint_scale.splice(4..5, sensible_components);
    r.actions
        .push(Action::Leaf(2, h0, h1, t, Some(joint_scale)));
    soil(g, &mut r)?;
    eq(n(post, "snow_ice_kg_m2")?, 0.)?;
    let receiver = n(get(get(g, "post_state")?, "litter")?, "enthalpy_j_m2")?;
    transfers.push(EnergyOwnershipTransferV4 {
        identity: id.clone(),
        kind: EnergyOwnershipTransferKindV4::RetireJoint,
        elapsed_s: elapsed + n(body, "common_elapsed_s")?,
        balance: checked(receiver - h1, receiver.abs() + h1.abs())?,
    });
    r.close(2);
    r.leaf(1, receiver, receiver, vec![]);
    let bare = get(body, "bare_remainder")?;
    if bare.is_null() {
        eq(n(body, "remainder_elapsed_s")?, 0.)?;
        if get(g, "post_state")? != get(get(body, "ground")?, "post_state")? {
            return invalid();
        }
    } else {
        let bg = get(bare, "ground")?;
        if get(bg, "pre_state")? != get(g, "post_state")?
            || get(bg, "post_state")? != get(get(body, "ground")?, "post_state")?
        {
            return invalid();
        }
        eq(n(bare, "elapsed_s")?, n(body, "remainder_elapsed_s")?)?;
        ordinary(bg, 0., &mut r)?;
    }
    if let Some(h) = snow(get(body, "endpoint_receipt")?)? {
        r.leaf(0, 0., h, vec![-h]);
        r.external.push(-h);
    }
    Ok(r)
}
fn bridge(hour: &Value, thermal: &Value, wb: &Value) -> Result<RawClock> {
    let mut r = RawClock::default();
    let mut terms: [Vec<f64>; 10] = std::array::from_fn(|_| Vec::new());
    let mut ingress = 0.;
    for e in get(hour, "edges")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?
    {
        let kind = get(e, "kind")?
            .as_str()
            .ok_or(NativeEnergyError::Serialize)?;
        let gross = n(e, "enthalpy_j_m2")?;
        let sides: &[(&str, &str, f64)] = match kind {
            "external_ingress" => &[("receiver_layer", "receiver_credit_enthalpy_j_m2", -1.)],
            "external_egress" => &[("donor_layer", "donor_debit_enthalpy_j_m2", 1.)],
            "internal" => &[
                ("donor_layer", "donor_debit_enthalpy_j_m2", 1.),
                ("receiver_layer", "receiver_credit_enthalpy_j_m2", -1.),
            ],
            _ => return invalid(),
        };
        for (layer, key, sign) in sides {
            let idx = usize::try_from(
                get(e, layer)?
                    .as_u64()
                    .filter(|i| *i < 10)
                    .ok_or(NativeEnergyError::Serialize)?,
            )
            .map_err(|_| NativeEnergyError::Serialize)?;
            let h = n(e, key)?;
            eq(h, gross)?;
            terms[idx].push(sign * h);
            if kind == "internal" {
                r.faces.push(h);
            } else {
                r.external.push(sign * h);
            }
        }
        if kind == "external_ingress" {
            ingress += gross;
        }
        if kind == "external_egress" && e.get("receiver_credit_enthalpy_j_m2").is_some() {
            return invalid();
        }
    }
    checked(
        ingress - n(wb, "ingress_j_m2")?,
        ingress.abs() + n(wb, "ingress_j_m2")?.abs(),
    )?;
    let post = get(hour, "post_state")?;
    eq(
        n(get(thermal, "litter")?, "enthalpy_j_m2")?,
        n(get(post, "litter")?, "enthalpy_j_m2")?,
    )?;
    for (i, (a, b)) in arr(thermal, "soil", 10)?
        .iter()
        .zip(arr(post, "soil", 10)?)
        .enumerate()
    {
        r.leaf(
            i + 3,
            n(a, "enthalpy_j_m2")?,
            n(b, "enthalpy_j_m2")?,
            std::mem::take(&mut terms[i]),
        );
    }
    Ok(r)
}
/// Reconstruct all 48 thermal clocks and 24 subsequent hydraulic/plant bridges.
///
/// # Errors
/// Rejects missing, nonfinite, discontinuous, or nonconserving raw custody.
#[allow(clippy::too_many_lines)] // All clocks and hourly bridges form one chronological admission.
pub fn reduce_native_daily_energy_v4(document: &Value) -> Result<EnergyAccountingV4> {
    let day_ordinal = get(get(document, "identity")?, "day_ordinal")?
        .as_u64()
        .ok_or(NativeEnergyError::Serialize)?;
    let first_ordinal = day_ordinal
        .checked_mul(48)
        .ok_or(NativeEnergyError::Serialize)?;
    let cold = get(document, "cold_snow")?;
    let clocks = arr(cold, "clocks", 48)?;
    let diagnostics = get(document, "diagnostics")?;
    let hours = arr(diagnostics, "hourly", 24)?;
    let partitions = arr(diagnostics, "wb14_partitions", 24)?;
    let mut day = Books::default();
    let mut hourbook = Books::default();
    let mut reduced = Vec::new();
    let mut transfers = Vec::new();
    let mut prior_ground = get(document, "initial_state")?;
    let mut prior_snow = snow(get(cold, "initial_snow")?)?;
    let mut final_stores = Vec::new();
    let mut prior_id: Option<EnergyClockIdentityV4> = None;
    for (k, record) in clocks.iter().enumerate() {
        let kind = get(record, "kind")?
            .as_str()
            .ok_or(NativeEnergyError::Serialize)?;
        let body = get(
            record,
            match kind {
                "cold_v2" => "cold",
                "phase_v3" => "phase",
                "common_node_v4" => "common_node",
                "litter_phase_v7" => "litter_phase",
                _ => return invalid(),
            },
        )?;
        let identity: EnergyClockIdentityV4 =
            serde_json::from_value(get(body, "identity")?.clone())
                .map_err(|_| NativeEnergyError::Serialize)?;
        if first_ordinal.checked_add(k as u64) != Some(identity.ordinal) {
            return invalid();
        }
        if identity
            .exact_end_seconds
            .checked_sub(identity.exact_start_seconds)
            != Some(1800)
        {
            return invalid();
        }
        if let Some(p) = prior_id {
            if p.tile != identity.tile
                || p.provider != identity.provider
                || p.ordinal.checked_add(1) != Some(identity.ordinal)
                || p.exact_end_seconds != identity.exact_start_seconds
            {
                return invalid();
            }
        }
        prior_id = Some(identity.clone());
        let g = get(body, "ground")?;
        let pre = get(g, "pre_state")?;
        let post = get(g, "post_state")?;
        if pre != prior_ground {
            return invalid();
        }
        let pre_snow = if kind == "common_node_v4" {
            snow(get(get(body, "pre")?, "snow")?)?
        } else {
            snow(get(body, "pre_snow")?)?
        };
        if pre_snow != prior_snow {
            return invalid();
        }
        let post_snow = if kind == "common_node_v4" {
            snow(get(body, "endpoint_receipt")?)?
        } else {
            snow(get(body, "post_snow")?)?
        };
        let raw = if kind == "common_node_v4" {
            common(body, &identity, &mut transfers)?
        } else if kind == "litter_phase_v7" {
            litter_phase_v7(body)?;
            litter_phase_raw(body)?
        } else {
            separate(body, kind == "phase_v3")?
        };
        let a = stores(pre, pre_snow)?;
        let b = stores(post, post_snow)?;
        let mut clockbook = Books::default();
        raw.apply(&mut clockbook, &a, &b)?;
        raw.apply(&mut day, &a, &b)?;
        raw.apply(&mut hourbook, &a, &b)?;
        reduced.push(ClockEnergyBalancesV4 {
            identity,
            balances: clockbook.finish(&b)?,
        });
        prior_ground = post;
        prior_snow = post_snow;
        final_stores = b;
        if k % 2 == 1 {
            let h = k / 2;
            let hour = &hours[h];
            let first = &clocks[k - 1];
            let composite = kind == "common_node_v4" || first.get("common_node").is_some();
            if get(hour, "energy_scope")?.as_str()
                != Some(if composite {
                    "composite_surface_epochs"
                } else {
                    "separate_litter"
                })
            {
                return invalid();
            }
            let firstbody = first
                .get("common_node")
                .or_else(|| first.get("cold"))
                .or_else(|| first.get("phase"))
                .or_else(|| first.get("litter_phase"))
                .ok_or(NativeEnergyError::Serialize)?;
            if get(hour, "pre_state")? != get(get(firstbody, "ground")?, "pre_state")? {
                return invalid();
            }
            let raw = bridge(hour, post, &partitions[h])?;
            let b = stores(get(hour, "post_state")?, post_snow)?;
            raw.apply(&mut day, &final_stores, &b)?;
            raw.apply(&mut hourbook, &final_stores, &b)?;
            hourbook.finish(&b)?;
            hourbook = Books::default();
            prior_ground = get(hour, "post_state")?;
            final_stores = b;
        }
    }
    let has_common = clocks
        .iter()
        .any(|record| record.get("kind").and_then(Value::as_str) == Some("common_node_v4"));
    let has_v7 = clocks
        .iter()
        .any(|record| record.get("kind").and_then(Value::as_str) == Some("litter_phase_v7"));
    if prior_ground != get(document, "final_state")?
        || prior_snow != snow(get(cold, "final_snow")?)?
        || (has_common || !has_v7) && transfers.is_empty()
    {
        return invalid();
    }
    Ok(EnergyAccountingV4 {
        scope: EnergyAccountingScopeV4::SnowLitterSoilOwnerEpochs,
        clocks: reduced,
        ownership_transfers: transfers,
        daily: day.finish(&final_stores)?,
    })
}
/// Pre-commit thermal admission uses the identical raw leaf and epoch equations.
///
/// # Errors
/// Rejects malformed records, invalid owner custody, or failed conservation.
pub fn validate_thermal_record(record: &Value) -> Result<()> {
    let kind = get(record, "kind")?
        .as_str()
        .ok_or(NativeEnergyError::Serialize)?;
    let body = get(
        record,
        match kind {
            "cold_v2" => "cold",
            "phase_v3" => "phase",
            "common_node_v4" => "common_node",
            "litter_phase_v7" => "litter_phase",
            _ => return invalid(),
        },
    )?;
    let id: EnergyClockIdentityV4 = serde_json::from_value(get(body, "identity")?.clone())
        .map_err(|_| NativeEnergyError::Serialize)?;
    let mut transfers = Vec::new();
    let raw = if kind == "common_node_v4" {
        common(body, &id, &mut transfers)?
    } else if kind == "litter_phase_v7" {
        litter_phase_v7(body)?;
        litter_phase_raw(body)?
    } else {
        separate(body, kind == "phase_v3")?
    };
    let pre_snow = if kind == "common_node_v4" {
        snow(get(get(body, "pre")?, "snow")?)?
    } else {
        snow(get(body, "pre_snow")?)?
    };
    let post_snow = if kind == "common_node_v4" {
        snow(get(body, "endpoint_receipt")?)?
    } else {
        snow(get(body, "post_snow")?)?
    };
    let g = get(body, "ground")?;
    let a = stores(get(g, "pre_state")?, pre_snow)?;
    let b = stores(get(g, "post_state")?, post_snow)?;
    let mut book = Books::default();
    raw.apply(&mut book, &a, &b)?;
    book.finish(&b)?;
    Ok(())
}

/// Re-admits every R58 history owner snapshot through the same canonical
/// native-ground seed/inverse path used for physical state construction.  The
/// public reader calls this after closed-history/raw validation, so a closed
/// ledger can never authorize an impossible litter/soil cache.
pub fn validate_litter_phase_history_snapshots(
    record: &Value,
    parameters: &crate::native_ground::NativeGroundParameters,
) -> Result<()> {
    let body = get(record, "litter_phase")?;
    let history = get(body, "phase_history")?;
    let mut snapshots = Vec::new();
    for event in get(history, "events")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?
    {
        snapshots.push(get(event, "state")?);
    }
    for interval in get(history, "intervals")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?
    {
        snapshots.push(get(interval, "start_state")?);
        snapshots.push(get(interval, "end_state")?);
    }
    let whole = get(history, "whole")?;
    snapshots.push(get(whole, "start_state")?);
    snapshots.push(get(whole, "end_state")?);
    for snapshot in snapshots {
        validate_litter_phase_owner_snapshot(snapshot, parameters)?;
    }
    Ok(())
}

/// Bind R58's first/last thermal owners to the ordinary clock snow custody.
/// Positive endpoint provenance is admitted by the source-bound runner before
/// this physical readback; this helper never invents a receipt identity.
pub fn validate_litter_phase_record_snow_custody(record: &Value) -> Result<()> {
    let body = get(record, "litter_phase")?;
    let history = get(body, "phase_history")?;
    let whole = get(history, "whole")?;
    let start = get(get(whole, "start_state")?, "snow")?;
    let end = get(get(whole, "end_state")?, "snow")?;
    let pre = get(body, "pre_snow")?;
    for key in ["mass_kg_m2", "enthalpy_j_m2", "temperature_k", "age_days"] {
        eq(n(start, key)?, n(pre, key)?)?;
    }
    validate_litter_phase_cold_snapshot(pre)?;
    let endpoint = get(body, "endpoint_receipt")?;
    let post = get(body, "post_snow")?;
    // A sealed zero receipt retains source/clock identity but does not change
    // the survivor.  It therefore has the same complete M/H/T/age/geometry
    // readback as null; only a positive endpoint takes the arrival path.
    if endpoint.is_null() || n(endpoint, "mass_kg_m2")? == 0. {
        for key in ["mass_kg_m2", "enthalpy_j_m2", "temperature_k", "age_days"] {
            eq(n(end, key)?, n(post, key)?)?;
        }
        validate_litter_phase_cold_snapshot(post)?;
    }
    Ok(())
}

/// Published snow state is a canonical one-volume generic-cold store, not an
/// independently fitted geometry.  The history stores M/H/T/age while the
/// ordinary record also retains the canonical thickness and density.
fn validate_litter_phase_cold_snapshot(snow: &Value) -> Result<()> {
    let mass = n(snow, "mass_kg_m2")?;
    crate::native_ground::validate_generic_cold_snapshot(
        mass,
        n(snow, "enthalpy_j_m2")?,
        n(snow, "temperature_k")?,
        n(snow, "age_days")?,
    )
    .map_err(|_| NativeEnergyError::Serialize)?;
    eq(n(snow, "thickness_m")?, mass / 100.)?;
    eq(n(snow, "density_kg_m3")?, 100.)
}

fn validate_litter_phase_owner_snapshot(
    snapshot: &Value,
    parameters: &crate::native_ground::NativeGroundParameters,
) -> Result<()> {
    let litter = get(snapshot, "litter")?;
    let soil = get(snapshot, "soil")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?;
    if soil.len() != 10 {
        return invalid();
    }
    let liquid = n(litter, "liquid_kg_m2")?;
    let ice = n(litter, "ice_kg_m2")?;
    let caloric = n(litter, "caloric_enthalpy_j_m2")?;
    let total = n(litter, "total_kg_m2")?;
    let capacity = 1000. * 0.12 * parameters.litter_depth_m;
    if !(total > 0. && total < capacity)
        || litter.get("capacity_state").and_then(Value::as_str) != Some("Free")
    {
        return invalid();
    }
    let capacity_state = crate::native_ground::NativeGroundCapacityState::Free;
    let state = crate::native_ground::NativeGroundState {
        litter: crate::native_ground::NativeGroundLitter {
            total_water: AreaMass::try_new(total).map_err(|_| NativeEnergyError::Serialize)?,
            capacity_state,
            liquid: AreaMass::try_new(liquid).map_err(|_| NativeEnergyError::Serialize)?,
            ice: AreaMass::try_new(ice).map_err(|_| NativeEnergyError::Serialize)?,
            enthalpy: AreaEnergy::try_new(caloric).map_err(|_| NativeEnergyError::Serialize)?,
            temperature: TemperatureKelvin::try_new(n(litter, "temperature_k")?)
                .map_err(|_| NativeEnergyError::Serialize)?,
        },
        soil: soil
            .iter()
            .map(|layer| {
                Ok(crate::native_ground::NativeGroundSoilLayer {
                    total_water: AreaMass::try_new(n(layer, "total_water_kg_m2")?)
                        .map_err(|_| NativeEnergyError::Serialize)?,
                    enthalpy: AreaEnergy::try_new(n(layer, "enthalpy_j_m2")?)
                        .map_err(|_| NativeEnergyError::Serialize)?,
                    temperature: TemperatureKelvin::try_new(n(layer, "temperature_k")?)
                        .map_err(|_| NativeEnergyError::Serialize)?,
                })
            })
            .collect::<Result<Vec<_>>>()?,
    };
    state
        .validate(parameters)
        .map_err(|_| NativeEnergyError::Serialize)?;
    // Revision 58 retains physical H solely as projection/audit lineage.  Hcal
    // is the canonical inverse coordinate; never feed physical H back through
    // the state inverse or turn a retained lower-boundary offset into state.
    if !n(litter, "physical_enthalpy_j_m2")?.is_finite() {
        return invalid();
    }
    let phases = crate::native_ground::project_native_ground_soil_phases(&state, parameters)
        .map_err(|_| NativeEnergyError::Serialize)?;
    for (actual, phase) in soil.iter().zip(phases) {
        if n(actual, "temperature_k")? <= 273.15 || phase.ice.as_kg_m2() != 0. {
            return invalid();
        }
        eq(n(actual, "liquid_kg_m2")?, phase.liquid.as_kg_m2())?;
        eq(n(actual, "ice_kg_m2")?, phase.ice.as_kg_m2())?;
    }
    let snow = get(snapshot, "snow")?;
    let mass = n(snow, "mass_kg_m2")?;
    let enthalpy = n(snow, "enthalpy_j_m2")?;
    let age = n(snow, "age_days")?;
    if enthalpy >= 0. {
        return invalid();
    }
    crate::native_ground::validate_generic_cold_snapshot(
        mass,
        enthalpy,
        n(snow, "temperature_k")?,
        age,
    )
    .map_err(|_| NativeEnergyError::Serialize)?;
    Ok(())
}

/// Validate the closed R58 history before it reaches the shared owner reducer.
/// The physical owner coordinates live only in `phase_history`; the ordinary
/// ground carrier remains caloric and is checked against its raw aliases.
#[allow(clippy::float_cmp, clippy::too_many_lines)] // Exact serialized chronology is custody, not numerical comparison.
fn litter_phase_v7(body: &Value) -> Result<()> {
    let id: EnergyClockIdentityV4 = serde_json::from_value(get(body, "identity")?.clone())
        .map_err(|_| NativeEnergyError::Serialize)?;
    if id.exact_end_seconds.checked_sub(id.exact_start_seconds) != Some(1800) {
        return invalid();
    }
    let history = get(body, "phase_history")?;
    closed(
        history,
        &[
            "initial_regime",
            "final_regime",
            "events",
            "intervals",
            "whole",
        ],
    )?;
    let initial = regime(get(history, "initial_regime")?, true)?;
    let final_regime = regime(get(history, "final_regime")?, false)?;
    let events = get(history, "events")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?;
    let intervals = get(history, "intervals")?
        .as_array()
        .ok_or(NativeEnergyError::Serialize)?;
    if intervals.len()
        != events
            .len()
            .checked_add(1)
            .ok_or(NativeEnergyError::Serialize)?
    {
        return invalid();
    }
    let raw = |value: &Value| -> Result<[f64; 32]> {
        closed(
            value,
            &[
                "snow_frost_in_kg_m2",
                "snow_sublimation_out_kg_m2",
                "snow_vapor_energy_in_j_m2",
                "snow_vapor_energy_out_j_m2",
                "litter_liquid_vapor_in_kg_m2",
                "litter_liquid_vapor_out_kg_m2",
                "litter_liquid_vapor_energy_in_j_m2",
                "litter_liquid_vapor_energy_out_j_m2",
                "litter_ice_vapor_in_kg_m2",
                "litter_ice_vapor_out_kg_m2",
                "litter_ice_vapor_energy_in_j_m2",
                "litter_ice_vapor_energy_out_j_m2",
                "litter_gross_melt_kg_m2",
                "litter_gross_freeze_kg_m2",
                "snow_sw_j_m2",
                "snow_lw_j_m2",
                "snow_sensible_in_j_m2",
                "litter_sw_j_m2",
                "litter_lw_j_m2",
                "litter_sensible_in_j_m2",
                "litter_to_snow_j_m2",
                "soil_faces_down_j_m2",
                "snow_age_increment_days",
            ],
        )?;
        let faces = arr(value, "soil_faces_down_j_m2", 10)?;
        let keys = [
            "snow_frost_in_kg_m2",
            "snow_sublimation_out_kg_m2",
            "snow_vapor_energy_in_j_m2",
            "snow_vapor_energy_out_j_m2",
            "litter_liquid_vapor_in_kg_m2",
            "litter_liquid_vapor_out_kg_m2",
            "litter_liquid_vapor_energy_in_j_m2",
            "litter_liquid_vapor_energy_out_j_m2",
            "litter_ice_vapor_in_kg_m2",
            "litter_ice_vapor_out_kg_m2",
            "litter_ice_vapor_energy_in_j_m2",
            "litter_ice_vapor_energy_out_j_m2",
            "litter_gross_melt_kg_m2",
            "litter_gross_freeze_kg_m2",
            "snow_sw_j_m2",
            "snow_lw_j_m2",
            "snow_sensible_in_j_m2",
            "litter_sw_j_m2",
            "litter_lw_j_m2",
            "litter_sensible_in_j_m2",
            "litter_to_snow_j_m2",
            "snow_age_increment_days",
        ];
        let mut out = [0.; 32];
        for (index, key) in keys.iter().enumerate() {
            out[index] = n(value, key)?;
        }
        for (index, face) in faces.iter().enumerate() {
            out[22 + index] = num(face)?;
        }
        if out[..14].iter().any(|x| *x < 0.) {
            return invalid();
        }
        Ok(out)
    };
    let mut folded = [0.; 32];
    let mut previous_end = 0.;
    let mut previous_state: Option<&Value> = None;
    for (index, interval) in intervals.iter().enumerate() {
        closed(
            interval,
            &[
                "phase",
                "start_elapsed_s",
                "end_elapsed_s",
                "start_state",
                "end_state",
                "raw",
                "assertions",
            ],
        )?;
        regime(get(interval, "phase")?, false)?;
        let start = n(interval, "start_elapsed_s")?;
        let end = n(interval, "end_elapsed_s")?;
        if start != previous_end || end < start || end > 1800. || (end == start && end != 1800.) {
            return invalid();
        }
        previous_end = end;
        let current = raw(get(interval, "raw")?)?;
        if end == start
            && (current.iter().any(|value| *value != 0.)
                || get(interval, "start_state")? != get(interval, "end_state")?)
        {
            return invalid();
        }
        for (total, term) in folded.iter_mut().zip(current) {
            *total += term;
        }
        let start_state = get(interval, "start_state")?;
        let end_state = get(interval, "end_state")?;
        snapshot(start_state)?;
        snapshot(end_state)?;
        if previous_state.is_some_and(|state| state != start_state) {
            return invalid();
        }
        previous_state = Some(end_state);
        assertions(
            start_state,
            end_state,
            get(interval, "raw")?,
            get(interval, "assertions")?,
        )?;
        if index == 0 && start != 0. {
            return invalid();
        }
    }
    if previous_end != 1800. {
        return invalid();
    }
    let whole = get(history, "whole")?;
    closed(whole, &["start_state", "end_state", "raw", "assertions"])?;
    let total = raw(get(whole, "raw")?)?;
    for (a, b) in folded.iter().zip(total) {
        eq(*a, b)?;
    }
    assertions(
        get(whole, "start_state")?,
        get(whole, "end_state")?,
        get(whole, "raw")?,
        get(whole, "assertions")?,
    )?;
    if get(whole, "start_state")? != get(&intervals[0], "start_state")?
        || get(whole, "end_state")? != get(&intervals[intervals.len() - 1], "end_state")?
    {
        return invalid();
    }
    event_sequence(initial, final_regime, events, intervals)?;
    let g = get(body, "ground")?;
    history_joins(body, whole, events, intervals)?;
    let ledger = get(g, "ledger")?;
    eq(n(ledger, "liquid_in_kg_m2")?, total[4])?;
    eq(n(ledger, "liquid_out_kg_m2")?, total[5])?;
    eq(n(ledger, "ice_in_kg_m2")?, total[8])?;
    eq(n(ledger, "ice_out_kg_m2")?, total[9])?;
    eq(n(ledger, "liquid_energy_in_j_m2")?, total[6])?;
    eq(n(ledger, "liquid_energy_out_j_m2")?, total[7])?;
    eq(n(ledger, "ice_energy_in_j_m2")?, total[10])?;
    eq(n(ledger, "ice_energy_out_j_m2")?, total[11])?;
    eq(n(ledger, "vapor_energy_in_j_m2")?, total[6] + total[10])?;
    eq(n(ledger, "vapor_energy_out_j_m2")?, total[7] + total[11])?;
    eq(n(ledger, "litter_melt_kg_m2")?, total[12])?;
    eq(n(ledger, "litter_freeze_kg_m2")?, total[13])?;
    eq(n(ledger, "q_sw_j_m2")?, total[17])?;
    eq(n(ledger, "q_lw_j_m2")?, total[18])?;
    eq(n(ledger, "sensible_j_m2")?, -total[19])?;
    eq(n(g, "snow_contact_out_j_m2")?, total[20])?;
    let snow_report = get(body, "snow")?;
    eq(n(snow_report, "frost_kg_m2")?, total[0])?;
    eq(n(snow_report, "sublimation_kg_m2")?, total[1])?;
    eq(n(snow_report, "vapor_in_j_m2")?, total[2])?;
    eq(n(snow_report, "vapor_out_j_m2")?, total[3])?;
    eq(n(snow_report, "sw_j_m2")?, total[14])?;
    eq(n(snow_report, "lw_j_m2")?, total[15])?;
    eq(n(snow_report, "sensible_in_j_m2")?, total[16])?;
    eq(n(snow_report, "contact_in_j_m2")?, total[20])?;
    for key in [
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "rain_energy_in_j_m2",
        "drain_energy_out_j_m2",
    ] {
        eq(n(ledger, key)?, 0.)?;
    }
    let whole_raw = get(whole, "raw")?;
    let faces = arr(whole_raw, "soil_faces_down_j_m2", 10)?;
    eq(n(g, "top_litter_debit_j_m2")?, num(&faces[0])?)?;
    eq(n(g, "top_soil_credit_j_m2")?, -num(&faces[0])?)?;
    let owners = arr(g, "internal_owner_debits_j_m2", 9)?;
    let credits = arr(g, "internal_receiver_credits_j_m2", 9)?;
    for index in 0..9 {
        eq(num(&owners[index])?, num(&faces[index + 1])?)?;
        eq(num(&credits[index])?, -num(&faces[index + 1])?)?;
    }
    Ok(())
}

/// The V7 history is independently closed above; this is deliberately the same
/// ordinary SC47 receipt reconstruction used by the other separate-litter tags.
fn litter_phase_raw(body: &Value) -> Result<RawClock> {
    separate(body, false)
}

fn history_joins(body: &Value, whole: &Value, events: &[Value], intervals: &[Value]) -> Result<()> {
    let g = get(body, "ground")?;
    for (owner, ordinary) in [
        (get(whole, "start_state")?, get(g, "pre_state")?),
        (get(whole, "end_state")?, get(g, "post_state")?),
    ] {
        let litter = get(owner, "litter")?;
        let public = get(ordinary, "litter")?;
        for (history, wire) in [
            ("total_kg_m2", "total_water_kg_m2"),
            ("liquid_kg_m2", "liquid_kg_m2"),
            ("ice_kg_m2", "ice_kg_m2"),
            ("caloric_enthalpy_j_m2", "enthalpy_j_m2"),
            ("temperature_k", "temperature_k"),
        ] {
            eq(n(litter, history)?, n(public, wire)?)?;
        }
        for (left, right) in arr(owner, "soil", 10)?
            .iter()
            .zip(arr(ordinary, "soil", 10)?)
        {
            for key in [
                "total_water_kg_m2",
                "enthalpy_j_m2",
                "temperature_k",
                "liquid_kg_m2",
                "ice_kg_m2",
            ] {
                if key == "liquid_kg_m2" || key == "ice_kg_m2" {
                    continue;
                }
                eq(n(left, key)?, n(right, key)?)?;
            }
        }
    }
    let start_snow = get(get(whole, "start_state")?, "snow")?;
    let pre_snow = get(body, "pre_snow")?;
    eq(n(start_snow, "mass_kg_m2")?, n(pre_snow, "mass_kg_m2")?)?;
    eq(
        n(start_snow, "enthalpy_j_m2")?,
        n(pre_snow, "enthalpy_j_m2")?,
    )?;
    let survivor = get(get(whole, "end_state")?, "snow")?;
    let endpoint = get(body, "endpoint_receipt")?;
    let endpoint_mass = if endpoint.is_null() {
        0.
    } else {
        n(endpoint, "mass_kg_m2")?
    };
    let endpoint_h = if endpoint.is_null() {
        0.
    } else {
        n(endpoint, "enthalpy_j_m2")?
    };
    let post_snow = get(body, "post_snow")?;
    eq(
        n(post_snow, "mass_kg_m2")?,
        n(survivor, "mass_kg_m2")? + endpoint_mass,
    )?;
    eq(
        n(post_snow, "enthalpy_j_m2")?,
        n(survivor, "enthalpy_j_m2")? + endpoint_h,
    )?;
    let start_litter = get(get(whole, "start_state")?, "litter")?;
    eq(
        n(start_litter, "physical_enthalpy_j_m2")?,
        n(start_litter, "caloric_enthalpy_j_m2")?,
    )?;
    if events
        .iter()
        .any(|event| get(event, "kind").ok().and_then(Value::as_str) == Some("lower"))
    {
        let lower = events
            .iter()
            .find(|event| get(event, "kind").ok().and_then(Value::as_str) == Some("lower"))
            .ok_or(NativeEnergyError::Serialize)?;
        let lower_litter = get(get(lower, "state")?, "litter")?;
        eq(n(lower_litter, "caloric_enthalpy_j_m2")?, 0.)?;
        let retained_offset = -n(lower_litter, "physical_enthalpy_j_m2")?;
        let lower_index = events
            .iter()
            .position(|event| get(event, "kind").ok().and_then(Value::as_str) == Some("lower"))
            .ok_or(NativeEnergyError::Serialize)?;
        for interval in intervals.iter().skip(lower_index.saturating_add(1)) {
            let litter = get(get(interval, "end_state")?, "litter")?;
            eq(
                n(litter, "caloric_enthalpy_j_m2")?,
                n(litter, "physical_enthalpy_j_m2")? + retained_offset,
            )?;
        }
    }
    Ok(())
}

fn closed(value: &Value, names: &[&str]) -> Result<()> {
    let object = value.as_object().ok_or(NativeEnergyError::Serialize)?;
    if object.len() != names.len() || names.iter().any(|name| !object.contains_key(*name)) {
        return invalid();
    }
    Ok(())
}
fn regime(value: &Value, initial: bool) -> Result<&str> {
    let name = value.as_str().ok_or(NativeEnergyError::Serialize)?;
    if matches!(name, "warm" | "plateau" | "cold")
        || (initial && matches!(name, "upper_boundary" | "lower_boundary"))
    {
        Ok(name)
    } else {
        invalid()
    }
}
fn snapshot(value: &Value) -> Result<()> {
    closed(value, &["litter", "snow", "soil"])?;
    let litter = get(value, "litter")?;
    closed(
        litter,
        &[
            "total_kg_m2",
            "liquid_kg_m2",
            "ice_kg_m2",
            "caloric_enthalpy_j_m2",
            "physical_enthalpy_j_m2",
            "temperature_k",
            "capacity_state",
        ],
    )?;
    for key in [
        "total_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "caloric_enthalpy_j_m2",
        "physical_enthalpy_j_m2",
        "temperature_k",
    ] {
        n(litter, key)?;
    }
    if get(litter, "capacity_state")?.as_str() != Some("Free") {
        return invalid();
    }
    let snow = get(value, "snow")?;
    closed(
        snow,
        &["mass_kg_m2", "enthalpy_j_m2", "temperature_k", "age_days"],
    )?;
    for key in ["mass_kg_m2", "enthalpy_j_m2", "temperature_k", "age_days"] {
        n(snow, key)?;
    }
    if n(snow, "mass_kg_m2")? <= 0. || n(snow, "age_days")? < 0. {
        return invalid();
    }
    for soil in arr(value, "soil", 10)? {
        closed(
            soil,
            &[
                "total_water_kg_m2",
                "enthalpy_j_m2",
                "temperature_k",
                "liquid_kg_m2",
                "ice_kg_m2",
            ],
        )?;
        for key in [
            "total_water_kg_m2",
            "enthalpy_j_m2",
            "temperature_k",
            "liquid_kg_m2",
            "ice_kg_m2",
        ] {
            n(soil, key)?;
        }
        eq(n(soil, "liquid_kg_m2")?, n(soil, "total_water_kg_m2")?)?;
        eq(n(soil, "ice_kg_m2")?, 0.)?;
    }
    Ok(())
}
#[allow(clippy::too_many_lines)] // The closed R58 assertion grammar is one independent reconstruction.
fn assertions(a: &Value, b: &Value, raw: &Value, published: &Value) -> Result<()> {
    closed(
        published,
        &[
            "snow_mass_kg_m2",
            "litter_mass_kg_m2",
            "litter_liquid_kg_m2",
            "litter_ice_kg_m2",
            "soil_water_kg_m2",
            "column_water_kg_m2",
            "snow_energy_j_m2",
            "litter_physical_energy_j_m2",
            "soil_energy_j_m2",
            "column_energy_j_m2",
            "litter_caloric_projection_j_m2",
            "snow_age_days",
        ],
    )?;
    let al = get(a, "litter")?;
    let bl = get(b, "litter")?;
    let asn = get(a, "snow")?;
    let bsn = get(b, "snow")?;
    let check = |key: &str, value: f64, tolerance: f64| -> Result<()> {
        let advertised = n(published, key)?;
        // Assertions are recomputed from the ordered raw operands. They are
        // not custody aliases: permit only the canonical dimensional residual
        // bound, never bitwise equality across independent summation order.
        if !advertised.is_finite()
            || !value.is_finite()
            || (advertised - value).abs() > tolerance
            || advertised.abs() > tolerance
            || value.abs() > tolerance
        {
            return invalid();
        }
        Ok(())
    };
    check(
        "snow_mass_kg_m2",
        n(bsn, "mass_kg_m2")? - n(asn, "mass_kg_m2")? - n(raw, "snow_frost_in_kg_m2")?
            + n(raw, "snow_sublimation_out_kg_m2")?,
        1e-9,
    )?;
    check(
        "litter_mass_kg_m2",
        n(bl, "total_kg_m2")? - n(al, "total_kg_m2")? - n(raw, "litter_liquid_vapor_in_kg_m2")?
            + n(raw, "litter_liquid_vapor_out_kg_m2")?
            - n(raw, "litter_ice_vapor_in_kg_m2")?
            + n(raw, "litter_ice_vapor_out_kg_m2")?,
        1e-9,
    )?;
    check(
        "litter_liquid_kg_m2",
        n(bl, "liquid_kg_m2")? - n(al, "liquid_kg_m2")? - n(raw, "litter_liquid_vapor_in_kg_m2")?
            + n(raw, "litter_liquid_vapor_out_kg_m2")?
            - n(raw, "litter_gross_melt_kg_m2")?
            + n(raw, "litter_gross_freeze_kg_m2")?,
        1e-9,
    )?;
    check(
        "litter_ice_kg_m2",
        n(bl, "ice_kg_m2")? - n(al, "ice_kg_m2")? - n(raw, "litter_ice_vapor_in_kg_m2")?
            + n(raw, "litter_ice_vapor_out_kg_m2")?
            + n(raw, "litter_gross_melt_kg_m2")?
            - n(raw, "litter_gross_freeze_kg_m2")?,
        1e-9,
    )?;
    check(
        "snow_energy_j_m2",
        n(bsn, "enthalpy_j_m2")?
            - n(asn, "enthalpy_j_m2")?
            - n(raw, "snow_sw_j_m2")?
            - n(raw, "snow_lw_j_m2")?
            - n(raw, "snow_sensible_in_j_m2")?
            - n(raw, "snow_vapor_energy_in_j_m2")?
            + n(raw, "snow_vapor_energy_out_j_m2")?
            - n(raw, "litter_to_snow_j_m2")?,
        1e-6,
    )?;
    check(
        "litter_physical_energy_j_m2",
        n(bl, "physical_enthalpy_j_m2")?
            - n(al, "physical_enthalpy_j_m2")?
            - n(raw, "litter_sw_j_m2")?
            - n(raw, "litter_lw_j_m2")?
            - n(raw, "litter_sensible_in_j_m2")?
            - n(raw, "litter_liquid_vapor_energy_in_j_m2")?
            + n(raw, "litter_liquid_vapor_energy_out_j_m2")?
            - n(raw, "litter_ice_vapor_energy_in_j_m2")?
            + n(raw, "litter_ice_vapor_energy_out_j_m2")?
            + n(raw, "litter_to_snow_j_m2")?
            + num(&arr(raw, "soil_faces_down_j_m2", 10)?[0])?,
        1e-6,
    )?;
    eq(
        n(published, "litter_caloric_projection_j_m2")?,
        n(bl, "caloric_enthalpy_j_m2")? - n(bl, "physical_enthalpy_j_m2")?,
    )?;
    check(
        "snow_age_days",
        n(bsn, "age_days")? - n(asn, "age_days")? - n(raw, "snow_age_increment_days")?,
        1e-9,
    )?;
    for (i, (aw, bw)) in arr(a, "soil", 10)?
        .iter()
        .zip(arr(b, "soil", 10)?)
        .enumerate()
    {
        let water = n(bw, "total_water_kg_m2")? - n(aw, "total_water_kg_m2")?;
        let advertised_water = num(&arr(published, "soil_water_kg_m2", 10)?[i])?;
        if !water.is_finite()
            || !advertised_water.is_finite()
            || (advertised_water - water).abs() > 1e-9
            || advertised_water.abs() > 1e-9
            || water.abs() > 1e-9
        {
            return invalid();
        }
        let faces = arr(raw, "soil_faces_down_j_m2", 10)?;
        let energy = n(bw, "enthalpy_j_m2")? - n(aw, "enthalpy_j_m2")? - num(&faces[i])?
            + if i == 9 { 0. } else { num(&faces[i + 1])? };
        let advertised_energy = num(&arr(published, "soil_energy_j_m2", 10)?[i])?;
        if !energy.is_finite()
            || !advertised_energy.is_finite()
            || (advertised_energy - energy).abs() > 1e-6
            || advertised_energy.abs() > 1e-6
            || energy.abs() > 1e-6
        {
            return invalid();
        }
    }
    let water_a = n(asn, "mass_kg_m2")?
        + n(al, "total_kg_m2")?
        + arr(a, "soil", 10)?
            .iter()
            .map(|soil| n(soil, "total_water_kg_m2"))
            .collect::<Result<Vec<_>>>()?
            .iter()
            .sum::<f64>();
    let water_b = n(bsn, "mass_kg_m2")?
        + n(bl, "total_kg_m2")?
        + arr(b, "soil", 10)?
            .iter()
            .map(|soil| n(soil, "total_water_kg_m2"))
            .collect::<Result<Vec<_>>>()?
            .iter()
            .sum::<f64>();
    check(
        "column_water_kg_m2",
        water_b - water_a - n(raw, "snow_frost_in_kg_m2")? + n(raw, "snow_sublimation_out_kg_m2")?
            - n(raw, "litter_liquid_vapor_in_kg_m2")?
            + n(raw, "litter_liquid_vapor_out_kg_m2")?
            - n(raw, "litter_ice_vapor_in_kg_m2")?
            + n(raw, "litter_ice_vapor_out_kg_m2")?,
        1e-9,
    )?;
    let energy_a = n(asn, "enthalpy_j_m2")?
        + n(al, "physical_enthalpy_j_m2")?
        + arr(a, "soil", 10)?
            .iter()
            .map(|soil| n(soil, "enthalpy_j_m2"))
            .collect::<Result<Vec<_>>>()?
            .iter()
            .sum::<f64>();
    let energy_b = n(bsn, "enthalpy_j_m2")?
        + n(bl, "physical_enthalpy_j_m2")?
        + arr(b, "soil", 10)?
            .iter()
            .map(|soil| n(soil, "enthalpy_j_m2"))
            .collect::<Result<Vec<_>>>()?
            .iter()
            .sum::<f64>();
    check(
        "column_energy_j_m2",
        energy_b
            - energy_a
            - n(raw, "snow_sw_j_m2")?
            - n(raw, "litter_sw_j_m2")?
            - n(raw, "snow_lw_j_m2")?
            - n(raw, "litter_lw_j_m2")?
            - n(raw, "snow_sensible_in_j_m2")?
            - n(raw, "litter_sensible_in_j_m2")?
            - n(raw, "snow_vapor_energy_in_j_m2")?
            + n(raw, "snow_vapor_energy_out_j_m2")?
            - n(raw, "litter_liquid_vapor_energy_in_j_m2")?
            + n(raw, "litter_liquid_vapor_energy_out_j_m2")?
            - n(raw, "litter_ice_vapor_energy_in_j_m2")?
            + n(raw, "litter_ice_vapor_energy_out_j_m2")?,
        1e-6,
    )?;
    Ok(())
}
#[allow(clippy::float_cmp)] // Event timestamps are exact copied custody joins.
fn event_sequence(
    initial: &str,
    final_regime: &str,
    events: &[Value],
    intervals: &[Value],
) -> Result<()> {
    let kinds: Vec<&str> = events
        .iter()
        .map(|event| {
            closed(event, &["kind", "elapsed_s", "state"])?;
            snapshot(get(event, "state")?)?;
            let elapsed = n(event, "elapsed_s")?;
            if !(elapsed > 0. && elapsed <= 1800.) {
                return invalid();
            }
            get(event, "kind")?
                .as_str()
                .filter(|v| matches!(*v, "upper" | "lower"))
                .ok_or(NativeEnergyError::Serialize)
        })
        .collect::<Result<_>>()?;
    let allowed = match initial {
        "warm" => kinds.is_empty() || kinds == ["upper"] || kinds == ["upper", "lower"],
        "plateau" | "upper_boundary" => kinds.is_empty() || kinds == ["lower"],
        "lower_boundary" | "cold" => kinds.is_empty(),
        _ => false,
    };
    let phases: Vec<&str> = intervals
        .iter()
        .map(|interval| regime(get(interval, "phase")?, false))
        .collect::<Result<_>>()?;
    let expected = match initial {
        "warm" if kinds.is_empty() => (vec!["warm"], "warm"),
        "warm" if kinds == ["upper"] => (vec!["warm", "plateau"], "plateau"),
        "warm" if kinds == ["upper", "lower"] => (vec!["warm", "plateau", "cold"], "cold"),
        "plateau" | "upper_boundary" if kinds.is_empty() => (vec!["plateau"], "plateau"),
        "plateau" | "upper_boundary" if kinds == ["lower"] => (vec!["plateau", "cold"], "cold"),
        "lower_boundary" | "cold" if kinds.is_empty() => (vec!["cold"], "cold"),
        _ => return invalid(),
    };
    if !allowed || phases != expected.0 || final_regime != expected.1 {
        return invalid();
    }
    for (index, event) in events.iter().enumerate() {
        let at = n(event, "elapsed_s")?;
        if index > 0 && at <= n(&events[index - 1], "elapsed_s")? {
            return invalid();
        }
        if at != n(&intervals[index], "end_elapsed_s")?
            || at != n(&intervals[index + 1], "start_elapsed_s")?
            || get(event, "state")? != get(&intervals[index], "end_state")?
            || get(event, "state")? != get(&intervals[index + 1], "start_state")?
        {
            return invalid();
        }
    }
    Ok(())
}
#[allow(clippy::too_many_lines)] // Projection, joint material, and retirement are one custody transaction.
fn common_material(body: &Value) -> Result<()> {
    let prefix = get(body, "prefix_ground")?;
    let before = get(get(prefix, "post_state")?, "litter")?;
    let p = get(body, "contact_projection")?;
    let event = get(body, "event")?;
    let post = get(body, "post")?;
    let i = get(body, "integrals")?;
    let snow_start = get(get(body, "pre")?, "snow")?;
    let prefix_snow = get(body, "prefix_snow")?;
    let prefix_mass = n(get(body, "contact_snow")?, "mass_kg_m2")?
        - n(snow_start, "mass_kg_m2")?
        - n(prefix_snow, "frost_kg_m2")?
        + n(prefix_snow, "sublimation_kg_m2")?;
    if !prefix_mass.is_finite() || prefix_mass.abs() > 1e-9 {
        return invalid();
    }
    let melt = n(p, "snow_to_litter_melt_kg_m2")?;
    let freeze = n(p, "litter_freeze_kg_m2")?;
    if melt < 0. || freeze < 0. {
        return invalid();
    }
    checked(
        n(p, "meltwater_enthalpy_to_litter_j_m2")? - 333_600. * melt,
        n(p, "meltwater_enthalpy_to_litter_j_m2")?.abs() + (333_600. * melt).abs(),
    )?;
    let close = |a: f64, b: f64| -> Result<()> {
        if !a.is_finite() || !b.is_finite() || (a - b).abs() > 1e-9 {
            return invalid();
        }
        Ok(())
    };
    close(
        n(event, "snow_ice_kg_m2")?,
        n(get(body, "contact_snow")?, "mass_kg_m2")? - melt,
    )?;
    close(
        n(event, "litter_total_kg_m2")?,
        n(before, "total_water_kg_m2")? + melt,
    )?;
    close(
        n(event, "litter_liquid_kg_m2")?,
        n(before, "liquid_kg_m2")? + melt - freeze,
    )?;
    close(
        n(event, "litter_ice_kg_m2")?,
        n(before, "ice_kg_m2")? + freeze,
    )?;
    let phase_melt = n(i, "melt_kg_m2")?;
    let phase_freeze = n(i, "freeze_kg_m2")?;
    if phase_melt < 0. || phase_freeze < 0. {
        return invalid();
    }
    let liquid_in = n(i, "litter_liquid_vapor_in_kg_m2")?;
    let liquid_out = n(i, "litter_liquid_vapor_out_kg_m2")?;
    let ice_in = n(i, "litter_ice_vapor_in_kg_m2")?;
    let ice_out = n(i, "litter_ice_vapor_out_kg_m2")?;
    close(
        n(post, "snow_ice_kg_m2")?,
        n(event, "snow_ice_kg_m2")? + n(i, "snow_ice_vapor_in_kg_m2")?
            - n(i, "snow_ice_vapor_out_kg_m2")?
            - phase_melt,
    )?;
    close(
        n(post, "litter_total_kg_m2")?,
        n(event, "litter_total_kg_m2")? + liquid_in - liquid_out + ice_in - ice_out + phase_melt,
    )?;
    close(
        n(post, "litter_liquid_kg_m2")?,
        n(event, "litter_liquid_kg_m2")? + liquid_in - liquid_out + phase_melt - phase_freeze,
    )?;
    close(
        n(post, "litter_ice_kg_m2")?,
        n(event, "litter_ice_kg_m2")? + ice_in - ice_out + phase_freeze,
    )?;
    for (node, state) in [
        (event, get(body, "event_ground")?),
        (post, get(get(body, "common_ground")?, "post_state")?),
    ] {
        let litter = get(state, "litter")?;
        for (node_key, state_key) in [
            ("litter_total_kg_m2", "total_water_kg_m2"),
            ("litter_liquid_kg_m2", "liquid_kg_m2"),
            ("litter_ice_kg_m2", "ice_kg_m2"),
            ("enthalpy_j_m2", "enthalpy_j_m2"),
            ("temperature_k", "temperature_k"),
        ] {
            eq(n(node, node_key)?, n(litter, state_key)?)?;
        }
        for key in [
            "snow_ice_kg_m2",
            "litter_total_kg_m2",
            "litter_liquid_kg_m2",
            "litter_ice_kg_m2",
        ] {
            if n(node, key)? < 0. {
                return invalid();
            }
        }
        close(
            n(node, "litter_total_kg_m2")?,
            n(node, "litter_liquid_kg_m2")? + n(node, "litter_ice_kg_m2")?,
        )?;
    }
    Ok(())
}
/// Validate every serialized alias against the same typed receipt constructor
/// used by the producer; this routine contains no second physical sign table.
fn validate_common_receipt_wire(
    ground: &Value,
    expected: &crate::NativeGroundReceipt,
) -> Result<()> {
    let ledger = get(ground, "ledger")?;
    let expected_ledger = &expected.ledger;
    for (key, value) in [
        ("liquid_in_kg_m2", expected_ledger.liquid_in),
        ("liquid_out_kg_m2", expected_ledger.liquid_out),
        ("ice_in_kg_m2", expected_ledger.ice_in),
        ("ice_out_kg_m2", expected_ledger.ice_out),
        ("rain_mass_in_kg_m2", expected_ledger.rain_mass_in),
        ("drain_mass_out_kg_m2", expected_ledger.drain_mass_out),
        ("liquid_energy_in_j_m2", expected_ledger.liquid_energy_in),
        ("liquid_energy_out_j_m2", expected_ledger.liquid_energy_out),
        ("ice_energy_in_j_m2", expected_ledger.ice_energy_in),
        ("ice_energy_out_j_m2", expected_ledger.ice_energy_out),
        ("rain_energy_in_j_m2", expected_ledger.rain_energy_in),
        ("drain_energy_out_j_m2", expected_ledger.drain_energy_out),
        ("vapor_energy_in_j_m2", expected_ledger.vapor_energy_in),
        ("vapor_energy_out_j_m2", expected_ledger.vapor_energy_out),
        ("litter_melt_kg_m2", expected_ledger.melt),
        ("litter_freeze_kg_m2", expected_ledger.freeze),
        ("q_sw_j_m2", expected.q_sw),
        ("q_lw_j_m2", expected.q_lw),
        ("sensible_j_m2", expected.sensible),
    ] {
        eq(n(ledger, key)?, value)?;
    }
    for (key, value) in [
        ("top_litter_debit_j_m2", expected.top_litter_debit),
        ("top_soil_credit_j_m2", expected.top_soil_credit),
        ("snow_contact_out_j_m2", expected.snow_contact_out),
    ] {
        eq(n(ground, key)?, value)?;
    }
    for (key, values) in [
        (
            "internal_owner_debits_j_m2",
            &expected.internal_owner_debits,
        ),
        (
            "internal_receiver_credits_j_m2",
            &expected.internal_receiver_credits,
        ),
        ("soil_melt_kg_m2", &expected.soil_melt),
        ("soil_freeze_kg_m2", &expected.soil_freeze),
    ] {
        for (actual, expected) in arr(ground, key, values.len())?.iter().zip(values) {
            eq(num(actual)?, *expected)?;
        }
    }
    Ok(())
}
pub(crate) fn validate_sensible_components(total: f64, snow: f64, litter: f64) -> Result<()> {
    checked(
        total - snow - litter,
        total.abs() + snow.abs() + litter.abs(),
    )?;
    Ok(())
}
fn common_receipt_aliases(body: &Value) -> Result<()> {
    let i = get(body, "integrals")?;
    let g = get(body, "common_ground")?;
    let mut faces = vec![n(g, "top_litter_debit_j_m2")?];
    for v in arr(g, "internal_owner_debits_j_m2", 9)? {
        faces.push(num(v)?);
    }
    let integral = crate::NativeGroundCommonNodeIntegralsReport {
        soil_faces_j_m2: faces.try_into().map_err(|_| NativeEnergyError::Serialize)?,
        snow_ice_vapor_in_kg_m2: n(i, "snow_ice_vapor_in_kg_m2")?,
        snow_ice_vapor_out_kg_m2: n(i, "snow_ice_vapor_out_kg_m2")?,
        litter_liquid_vapor_in_kg_m2: n(i, "litter_liquid_vapor_in_kg_m2")?,
        litter_liquid_vapor_out_kg_m2: n(i, "litter_liquid_vapor_out_kg_m2")?,
        litter_ice_vapor_in_kg_m2: n(i, "litter_ice_vapor_in_kg_m2")?,
        litter_ice_vapor_out_kg_m2: n(i, "litter_ice_vapor_out_kg_m2")?,
        melt_kg_m2: n(i, "melt_kg_m2")?,
        freeze_kg_m2: n(i, "freeze_kg_m2")?,
        snow_shortwave_j_m2: n(i, "snow_sw_j_m2")?,
        snow_longwave_j_m2: n(i, "snow_lw_j_m2")?,
        litter_shortwave_j_m2: n(i, "litter_sw_j_m2")?,
        litter_longwave_j_m2: n(i, "litter_lw_j_m2")?,
        snow_sensible_j_m2: n(i, "snow_sensible_j_m2")?,
        litter_sensible_j_m2: n(i, "litter_sensible_j_m2")?,
        sensible_j_m2: n(i, "sensible_j_m2")?,
        soil_top_debit_j_m2: n(i, "soil_top_debit_j_m2")?,
        soil_top_credit_j_m2: n(i, "soil_top_credit_j_m2")?,
        ice_vapor_in_energy_j_m2: n(i, "ice_vapor_in_j_m2")?,
        ice_vapor_out_energy_j_m2: n(i, "ice_vapor_out_j_m2")?,
        liquid_vapor_in_energy_j_m2: n(i, "liquid_vapor_in_j_m2")?,
        liquid_vapor_out_energy_j_m2: n(i, "liquid_vapor_out_j_m2")?,
        litter_ice_vapor_in_energy_j_m2: n(i, "litter_ice_vapor_in_j_m2")?,
        litter_ice_vapor_out_energy_j_m2: n(i, "litter_ice_vapor_out_j_m2")?,
    };
    let expected =
        crate::native_ground::common_node_receipt_from_integrals(&integral).map_err(|_| {
            NativeEnergyError::Invalid {
                field: "native_daily_v4.common_aliases",
            }
        })?;
    validate_common_receipt_wire(g, &expected)?;
    eq(
        n(i, "drainage_kg_m2")?,
        expected.ledger.inward_snow_drain_mass,
    )?;
    eq(
        n(i, "drainage_enthalpy_j_m2")?,
        expected.ledger.inward_snow_drain_energy,
    )?;
    let drainage = get(body, "litter_drainage")?;
    if drainage.is_null() {
        eq(expected.ledger.inward_snow_drain_mass, 0.)?;
        eq(expected.ledger.inward_snow_drain_energy, 0.)?;
    } else {
        eq(
            n(drainage, "mass_kg_m2")?,
            expected.ledger.inward_snow_drain_mass,
        )?;
        eq(
            n(drainage, "enthalpy_j_m2")?,
            expected.ledger.inward_snow_drain_energy,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate() -> Value {
        let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-cold-support-candidate-r5/run/native-days/20240501/lane-000/day-2.json");
        let mut raw: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        for k in 0..48 {
            let common = raw["cold_snow"]["clocks"][k].get_mut("common_node");
            if let Some(c) = common {
                let litter_sensible = -c["common_ground"]["ledger"]["sensible_j_m2"]
                    .as_f64()
                    .unwrap();
                let total = c["integrals"]["sensible_j_m2"].as_f64().unwrap();
                // TEST FIXTURE ONLY: algebraic enrichment of historical R5 receipt aliases.
                c["integrals"]["litter_sensible_j_m2"] = serde_json::json!(litter_sensible);
                c["integrals"]["snow_sensible_j_m2"] = serde_json::json!(total - litter_sensible);
                c["common_ground"]["snow_contact_out_j_m2"] = serde_json::json!(0.);
                c["common_ground"]["energy_owner"] = serde_json::json!("joint_surface");
                c["ground"]["energy_owner"] = serde_json::json!("composite_surface_epochs");
            }
        }
        for h in 0..24 {
            let composite = (h * 2..h * 2 + 2)
                .any(|k| raw["cold_snow"]["clocks"][k].get("common_node").is_some());
            raw["diagnostics"]["hourly"][h]["energy_scope"] = serde_json::json!(if composite {
                "composite_surface_epochs"
            } else {
                "separate_litter"
            });
        }
        raw
    }
    #[test]
    fn v7_zero_endpoint_retains_complete_thermal_survivor_custody() {
        let snow = serde_json::json!({
            "mass_kg_m2": 2.0, "enthalpy_j_m2": -4200.0,
            "temperature_k": 272.15, "age_days": 4.0,
            "thickness_m": 0.02, "density_kg_m3": 100.0,
        });
        let mut record = serde_json::json!({"litter_phase": {
            "pre_snow": snow.clone(), "post_snow": snow.clone(),
            "endpoint_receipt": {"mass_kg_m2": 0.0, "enthalpy_j_m2": 0.0},
            "phase_history": {"whole": {"start_state": {"snow": snow.clone()}, "end_state": {"snow": snow}}},
        }});
        assert!(validate_litter_phase_record_snow_custody(&record).is_ok());
        record["litter_phase"]["post_snow"]["age_days"] = 5.0.into();
        assert!(validate_litter_phase_record_snow_custody(&record).is_err());
    }
    #[test]
    fn sc47_raw_epoch_actual_r5_corrected_receipt_reconstruction() {
        let raw = candidate();
        let result = reduce_native_daily_energy_v4(&raw).unwrap();
        assert_eq!(result.clocks.len(), 48);
        assert!(!result.ownership_transfers.is_empty());
    }
    #[test]
    fn sc47_raw_epoch_poison_ignores_advertised_assertions() {
        let mut raw = candidate();
        let baseline = reduce_native_daily_energy_v4(&raw).unwrap();
        raw["energy_accounting"] = serde_json::json!({"fabricated":true});
        assert_eq!(reduce_native_daily_energy_v4(&raw).unwrap(), baseline);
        raw["cold_snow"]["clocks"][0]["cold"]["snow"]["vapor_out_j_m2"] =
            serde_json::json!(999_999.);
        assert!(reduce_native_daily_energy_v4(&raw).is_err());
    }
    #[test]
    fn sc47_projection_joint_scope_and_transport_poison() {
        let baseline = candidate();
        reduce_native_daily_energy_v4(&baseline).unwrap();
        let k = baseline["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c.get("common_node").is_some())
            .unwrap();
        for (path, delta) in [
            ("/contact_projection/litter_to_snow_heat_j_m2", 10.),
            ("/integrals/ice_vapor_out_j_m2", 10.),
            ("/post/enthalpy_j_m2", 10.),
            ("/common_ground/snow_contact_out_j_m2", 10.),
        ] {
            let mut raw = baseline.clone();
            let v = raw["cold_snow"]["clocks"][k]["common_node"]
                .pointer_mut(path)
                .unwrap();
            *v = serde_json::json!(v.as_f64().unwrap() + delta);
            assert!(reduce_native_daily_energy_v4(&raw).is_err(), "{path}");
        }
        let mut raw = baseline.clone();
        raw["diagnostics"]["hourly"][k / 2]["energy_scope"] = serde_json::json!("separate_litter");
        assert!(reduce_native_daily_energy_v4(&raw).is_err());
        // Synthetic zero-energy egress tests structural absence independently of transport heat.
        let mut malformed = baseline.clone();
        malformed["diagnostics"]["hourly"][0]["edges"].as_array_mut().unwrap().push(
            serde_json::json!({"kind":"external_egress","donor_layer":0,"enthalpy_j_m2":0.,"donor_debit_enthalpy_j_m2":0.}));
        reduce_native_daily_energy_v4(&malformed).unwrap();
        malformed["diagnostics"]["hourly"][0]["edges"]
            .as_array_mut()
            .unwrap()
            .last_mut()
            .unwrap()["receiver_credit_enthalpy_j_m2"] = Value::Null;
        assert!(reduce_native_daily_energy_v4(&malformed).is_err());
        let mut raw = baseline;
        raw["diagnostics"]["hourly"][23]["post_state"]["soil"][0]["enthalpy_j_m2"] =
            serde_json::json!(1.);
        assert!(reduce_native_daily_energy_v4(&raw).is_err());
    }

    #[test]
    fn sc47_material_comutations_and_zero_energy_birth() {
        let baseline = candidate();
        reduce_native_daily_energy_v4(&baseline).unwrap();
        let k = baseline["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c.get("common_node").is_some())
            .unwrap();
        for (node, ground) in [("event", "event_ground"), ("post", "common_ground")] {
            let mut raw = baseline.clone();
            let c = &mut raw["cold_snow"]["clocks"][k]["common_node"];
            let amount = c[node]["litter_total_kg_m2"].as_f64().unwrap() + 0.01;
            c[node]["litter_total_kg_m2"] = serde_json::json!(amount);
            if node == "event" {
                c[ground]["litter"]["total_water_kg_m2"] = serde_json::json!(amount);
                c["common_ground"]["pre_state"] = c[ground].clone();
            } else {
                c[ground]["post_state"]["litter"]["total_water_kg_m2"] = serde_json::json!(amount);
            }
            assert!(reduce_native_daily_energy_v4(&raw).is_err(), "{node}");
        }
        let mut raw = baseline.clone();
        assert!(raw["cold_snow"]["clocks"][47]["cold"]["post_snow"].is_null());
        raw["cold_snow"]["clocks"][47]["cold"]["endpoint_receipt"] =
            serde_json::json!({"mass_kg_m2":0.,"enthalpy_j_m2":0.});
        assert!(
            reduce_native_daily_energy_v4(&raw).unwrap().clocks[47]
                .balances
                .snow
                .is_none()
        );
        raw["cold_snow"]["clocks"][47]["cold"]["endpoint_receipt"]["mass_kg_m2"] =
            serde_json::json!(1.);
        assert!(reduce_native_daily_energy_v4(&raw).is_err());
        let arrival = serde_json::json!({"mass_kg_m2":1.,"enthalpy_j_m2":0.});
        raw["cold_snow"]["clocks"][47]["cold"]["post_snow"] = arrival.clone();
        raw["cold_snow"]["final_snow"] = arrival;
        assert!(
            reduce_native_daily_energy_v4(&raw).unwrap().clocks[47]
                .balances
                .snow
                .is_some()
        );
    }
    #[test]
    fn sc47_actual_phase_record_preserves_four_vapor_operands() {
        let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/native-days/2026121701/lane-000/day-2.json");
        let raw: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let phase = raw["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c.get("phase").is_some())
            .unwrap();
        validate_thermal_record(phase).unwrap();
        for key in [
            "frost_vapor_in_j_m2",
            "sublimation_vapor_out_j_m2",
            "condensation_vapor_in_j_m2",
            "evaporation_vapor_out_j_m2",
        ] {
            let mut poison = phase.clone();
            let value = poison["phase"]["integrals"][key].as_f64().unwrap();
            poison["phase"]["integrals"][key] = serde_json::json!(value + 100.);
            assert!(validate_thermal_record(&poison).is_err(), "{key}");
        }
    }
    #[test]
    fn sc48_common_aliases_bind_every_published_operand() {
        let raw = candidate();
        let body = raw["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|clock| clock.get("common_node"))
            .unwrap();
        common_receipt_aliases(body).unwrap();
        let ledger = body["common_ground"]["ledger"].as_object().unwrap();
        assert_eq!(ledger.len(), 19);
        for (key, value) in ledger {
            let mut poisoned = body.clone();
            poisoned["common_ground"]["ledger"][key] =
                serde_json::json!(value.as_f64().unwrap() + 100.);
            assert!(common_receipt_aliases(&poisoned).is_err(), "ledger {key}");
        }
        for key in [
            "top_litter_debit_j_m2",
            "top_soil_credit_j_m2",
            "snow_contact_out_j_m2",
        ] {
            let mut poisoned = body.clone();
            poisoned["common_ground"][key] =
                serde_json::json!(body["common_ground"][key].as_f64().unwrap() + 100.);
            assert!(common_receipt_aliases(&poisoned).is_err(), "{key}");
        }
        for key in [
            "internal_owner_debits_j_m2",
            "internal_receiver_credits_j_m2",
            "soil_melt_kg_m2",
            "soil_freeze_kg_m2",
        ] {
            for index in 0..body["common_ground"][key].as_array().unwrap().len() {
                let mut poisoned = body.clone();
                poisoned["common_ground"][key][index] =
                    serde_json::json!(body["common_ground"][key][index].as_f64().unwrap() + 100.);
                assert!(common_receipt_aliases(&poisoned).is_err(), "{key}[{index}]");
            }
        }
        for key in [
            "snow_sensible_j_m2",
            "litter_sensible_j_m2",
            "sensible_j_m2",
            "drainage_kg_m2",
            "drainage_enthalpy_j_m2",
        ] {
            let mut poisoned = body.clone();
            poisoned["integrals"][key] =
                serde_json::json!(body["integrals"][key].as_f64().unwrap() + 100.);
            assert!(common_receipt_aliases(&poisoned).is_err(), "{key}");
        }
    }
    #[test]
    fn sc48_opposing_sensible_components_keep_gross_period_scales() {
        let raw = candidate();
        let baseline = reduce_native_daily_energy_v4(&raw).unwrap();
        let mut changed = raw.clone();
        let index = changed["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .position(|clock| clock.get("common_node").is_some())
            .unwrap();
        let node = &mut changed["cold_snow"]["clocks"][index]["common_node"];
        let snow = node["integrals"]["snow_sensible_j_m2"].as_f64().unwrap();
        let litter = node["integrals"]["litter_sensible_j_m2"].as_f64().unwrap();
        // Synthetic opposing-component mutation: total and joint trajectory remain fixed.
        let offset = 1_000_000.;
        node["integrals"]["snow_sensible_j_m2"] = serde_json::json!(snow + offset);
        node["integrals"]["litter_sensible_j_m2"] = serde_json::json!(litter - offset);
        node["common_ground"]["ledger"]["sensible_j_m2"] = serde_json::json!(-(litter - offset));
        let changed = reduce_native_daily_energy_v4(&changed).unwrap();
        let delta = (snow + offset).abs() + (litter - offset).abs() - snow.abs() - litter.abs();
        for (before, after) in [
            (
                baseline.clocks[index].balances.joint_surface.unwrap(),
                changed.clocks[index].balances.joint_surface.unwrap(),
            ),
            (
                baseline.clocks[index].balances.system,
                changed.clocks[index].balances.system,
            ),
            (
                baseline.daily.joint_surface.unwrap(),
                changed.daily.joint_surface.unwrap(),
            ),
            (baseline.daily.system, changed.daily.system),
        ] {
            assert_eq!(
                before.residual_j_m2.to_bits(),
                after.residual_j_m2.to_bits()
            );
            assert!((after.scale_j_m2 - before.scale_j_m2 - delta).abs() < 1e-6);
        }
    }
    #[test]
    fn sc47_raw_epoch_no_cancelling_leaves() {
        let mut b = Book::default();
        assert!(b.leaf(1., 3., &[]).is_err());
        assert!(b.epochs.is_empty());
        b.leaf(1., 3., &[-2.]).unwrap();
        b.leaf(3., 2., &[1.]).unwrap();
        let f = b.finish().unwrap().unwrap();
        assert_eq!(f.scale_j_m2.to_bits(), 6_f64.to_bits());
        assert_eq!(f.residual_j_m2.to_bits(), 0_f64.to_bits());
    }
}
