//! Bounded unresolved dry-ice melt carrier for SC-NATIVEGROUND-001 rev.22.

mod coefficients;

use super::{
    AreaEnergy, AreaMass, LF, NativeGroundBinding, NativeGroundCapacityState, NativeGroundConsumer,
    NativeGroundError, NativeGroundIdentity, NativeGroundRunReport, NativeGroundRunRequest,
    NativeGroundState, SnowCoverMaterialObservation, SnowCoverStartObservation, SnowCoverState,
    SnowMassKgM2, SnowReceiptIdentity, SnowRepresentation, TF, TrialFailure, begin_cover_clock,
    cfl_limit, complete_cover_clock, energy, mass, qsat, soil_inverse, stage_rates, temp,
    validate_pretrial,
};

/// Move-only prescribed unresolved-ice clock.
#[derive(Debug)]
pub struct NativeGroundSnowMeltRequest {
    pub event_id: u64,
    pub source: SnowReceiptIdentity,
    pub ice: AreaMass,
    pub bare: NativeGroundRunRequest,
}

/// Separate integrated receipts for the bounded melting prefix.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSnowMeltReceipt {
    pub external_shortwave: AreaEnergy,
    pub external_longwave: AreaEnergy,
    pub external_sensible: AreaEnergy,
    pub external_vapor: AreaEnergy,
    pub top_conduction: AreaEnergy,
    pub internal_litter_to_snow: AreaEnergy,
    pub snow_shortwave: AreaEnergy,
    pub snow_longwave: AreaEnergy,
    pub condensation: AreaMass,
    /// Downward flux integral at the top of each soil layer.
    pub soil_faces: Vec<AreaEnergy>,
    pub melt_mass: AreaMass,
    pub melt_enthalpy: AreaEnergy,
}

/// Successful prefix exhaustion and bare-clock remainder.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSnowMeltReport {
    pub event_time_s: f64,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
    pub intermediate: NativeGroundState,
    pub receipt: NativeGroundSnowMeltReceipt,
    pub bare: NativeGroundRunReport,
}

fn response(snow: f64) -> Result<[f64; 4], NativeGroundError> {
    if !snow.is_finite() || !(0.0..=0.001).contains(&snow) {
        return Err(NativeGroundError::Invalid("snow melt optical mass"));
    }
    if snow == 0.0 {
        return Ok([0.0; 4]);
    }
    let y = 2.0 * (snow / 0.001).sqrt() - 1.0;
    let mut out = [0.0; 4];
    for column in 0..4 {
        let mut b_k1 = 0.0;
        let mut b_k2 = 0.0;
        for row in coefficients::RESPONSE.iter().rev() {
            let b = row[column] + 2.0 * y * b_k1 - b_k2;
            b_k2 = b_k1;
            b_k1 = b;
        }
        out[column] = snow * (b_k1 - y * b_k2);
    }
    if out.iter().any(|value| !value.is_finite()) {
        return Err(NativeGroundError::Numerical("snow melt optical response"));
    }
    Ok(out)
}

impl NativeGroundConsumer {
    /// Resolve the selected, isothermal, free-draining unresolved-ice branch.
    #[allow(clippy::too_many_lines, clippy::float_cmp)]
    pub fn consume_snow_melt(
        &mut self,
        cover: &mut SnowCoverState,
        request: &mut Option<NativeGroundSnowMeltRequest>,
    ) -> Result<NativeGroundSnowMeltReport, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("snow melt donor"))?;
        let clock = cover.next_clock();
        let expected_provider = format!("provider:{}", clock.provider);
        let expected_area = format!("tile:{}", clock.tile);
        let ice = input.ice.as_kg_m2();
        if input.event_id == 0
            || input.event_id == input.bare.interval.interval_id
            || input.source.clock != *clock
            || input.source.receipt_id.trim().is_empty()
            || ice <= 0.0
            || ice > 0.001
            || !ice.is_finite()
            || cover.fraction().get() != 0.4
            || input.bare.interval.interval_id == 0
            || clock.exact_end_seconds != 1800
            || cover.prior_drainage().get() != 0.0
            || clock.provider != 2
            || clock.tile != 1
            || cover.site().sigma_topo_m != 25.
            || clock.ordinal != 0
            || clock.exact_start_seconds != 0
            || input.bare.start_time_s != 0.0
            || input.bare.duration_s != 1800.0
            || input.bare.interval.provider_id != expected_provider
            || input.bare.interval.area_id != expected_area
            || input.bare.boundary.provider_id != expected_provider
            || input.bare.boundary.area_id != expected_area
            || input.bare.boundary.pai != 0.0
            || !input.bare.boundary.neutral
            || input.bare.forcing.rain_kg_m2_s != 0.0
            || input.bare.forcing.ground_snow_kg_m2 != 0.0
            || input.bare.forcing.terminal_packet
            || self.last_end_time_s.is_some()
            || self.binding.is_some()
            || !self.consumed_interval_ids.is_empty()
        {
            return Err(NativeGroundError::Invalid("snow melt lineage"));
        }
        self.validate_june_column(&input.bare, false)?;
        let litter = &self.state.litter;
        if litter.capacity_state != NativeGroundCapacityState::Free
            || litter.temperature.as_kelvin() != TF
            || litter.enthalpy.as_j_m2() != LF * litter.total_water.as_kg_m2()
            || litter.ice.as_kg_m2() != 0.0
            || self
                .state
                .soil
                .iter()
                .any(|soil| soil.temperature.as_kelvin() < TF)
        {
            return Err(NativeGroundError::Unsupported("snow melt initial regime"));
        }
        let proposal = begin_cover_clock(
            cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::UnresolvedIce,
                snow: SnowMassKgM2::new(ice)
                    .map_err(|_| NativeGroundError::Invalid("snow melt ice"))?,
                snowfall: SnowMassKgM2::new(0.0)
                    .map_err(|_| NativeGroundError::Invalid("snow melt snowfall"))?,
                snowfall_id: input.source.clone(),
            },
            input.event_id,
        )
        .map_err(|_| NativeGroundError::Invalid("snow melt cover"))?;
        if proposal.f_pre_flux().get() != 0.4 {
            return Err(NativeGroundError::Invalid("snow melt cover"));
        }

        let (prefix, accepted_pairs, rejected_pairs) = self.integrate_melt(input)?;
        let receipt = prefix.close(&self.state, ice)?;
        let intermediate = prefix.state;
        let event_time_s = prefix.time;
        let completion = SnowCoverMaterialObservation {
            proposal_id: input.event_id,
            end_representation: SnowRepresentation::Absent,
            end_snow: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow melt end"))?,
            current_drainage: SnowMassKgM2::new(ice)
                .map_err(|_| NativeGroundError::Invalid("snow melt drainage"))?,
            snowfall_id: input.source.clone(),
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow melt snowfall"))?,
            history_receipts: Vec::new(),
        };
        let candidate_cover = complete_cover_clock(&proposal, completion)
            .map_err(|_| NativeGroundError::Invalid("snow melt cover"))?;
        let mut remainder = input.bare.clone();
        remainder.start_time_s = event_time_s;
        remainder.duration_s = 1800.0 - event_time_s;
        let mut candidate = self.clone();
        candidate.state = intermediate.clone();

        candidate.binding = Some(NativeGroundBinding {
            provider_id: expected_provider.clone(),
            area_id: expected_area.clone(),
        });
        candidate.last = Some(NativeGroundIdentity {
            interval_id: input.event_id,
            provider_id: expected_provider,
            area_id: expected_area,
        });
        candidate.last_end_time_s = Some(event_time_s);
        candidate.consumed_interval_ids.insert(input.event_id);
        let bare = candidate.consume(&remainder)?;
        *self = candidate;
        *cover = candidate_cover.state;
        *request = None;
        Ok(NativeGroundSnowMeltReport {
            event_time_s,
            accepted_pairs,
            rejected_pairs,
            intermediate,
            receipt,
            bare,
        })
    }

    #[allow(
        clippy::float_cmp,
        reason = "The tabulated response requires the exact June source operands."
    )]
    pub(super) fn validate_june_column(
        &self,
        bare: &NativeGroundRunRequest,
        require_original_litter: bool,
    ) -> Result<(), NativeGroundError> {
        let model = crate::produce_rme_modeled_native_initial_column_for_analysis(
            "20240630T00Z",
            "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1",
        )
        .map_err(|_| NativeGroundError::Invalid("snow melt June provider"))?;
        if model.provider().parameters() != &self.parameters
            || model.state().soil != self.state.soil
            || (require_original_litter && model.state().litter != self.state.litter)
        {
            return Err(NativeGroundError::Invalid("snow melt June column"));
        }
        validate_june_melt_forcing(&self.state, &self.parameters, bare)
    }
}

/// Exact prescribed June atmospheric/surface forcing shared by the bounded
/// snow transactions.  The caller remains responsible for its own material
/// and column custody checks.
#[allow(clippy::float_cmp)]
pub(super) fn validate_june_melt_forcing(
    state: &NativeGroundState,
    parameters: &super::NativeGroundParameters,
    bare: &NativeGroundRunRequest,
) -> Result<(), NativeGroundError> {
    let b = &bare.boundary;
    let f = &bare.forcing;
    validate_pretrial(state, parameters, b, f)?;
    if b.canopy_provider_id.is_some()
        || b.pressure_pa != 82_034.731_250_000_01
        || b.wind_m_s != (-1.7_f64).hypot(-2.49)
        || b.reference_height_m != 10.
        || b.displacement_m != 0.
        || b.momentum_roughness_m != 0.01
        || b.ground_roughness_m != 0.01
        || f.boundary_temperature.as_kelvin() != 298.900_000_000_000_03
        || f.specific_humidity_kg_kg != 0.005_375_398_786_315_919
    {
        return Err(NativeGroundError::Invalid("snow melt June atmosphere"));
    }
    if [b.vis_albedo, b.nir_albedo, b.emissivity] != [0.10, 0.18, 0.96]
        || [
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
        ] != [22.184, 175., 26.752, 163.808, 369.2]
    {
        return Err(NativeGroundError::Unsupported("snow melt optical support"));
    }
    if f.specific_humidity_kg_kg < qsat(TF, b.pressure_pa, false)? {
        return Err(NativeGroundError::Unsupported("snow melt vapor regime"));
    }
    Ok(())
}
impl NativeGroundConsumer {
    fn integrate_melt(
        &self,
        input: &NativeGroundSnowMeltRequest,
    ) -> Result<(Prefix, usize, usize), NativeGroundError> {
        let initial = input.ice.as_kg_m2();
        let mut current = Prefix {
            state: self.state.clone(),
            ice: initial,
            time: 0.,
            condensation: 0.,
            heat: [0.; 7],
            faces: vec![0.; self.state.soil.len() + 1],
        };
        let (mut left, mut step) = (1.0_f64, 1.0_f64);
        let (mut accepted, mut rejected, mut streak) = (0, 0, 0);
        while left > 0. {
            let target = (left - step) * initial;
            let mid = (left - step * 0.5) * initial;
            let mut pair = None;
            if let Some(full) = self.melt_step(input, &current, target)?
                && let Some(first) = self.melt_step(input, &current, mid)?
                && let Some(fine) = self.melt_step(input, &first, target)?
                && fine.agrees(&full, (current.ice - target) / initial)
            {
                pair = Some(fine);
            }
            if let Some(fine) = pair {
                if fine.time - current.time < 1e-9 {
                    return Err(NativeGroundError::Numerical("snow melt time resolution"));
                }
                current = fine;
                left -= step;
                if streak == 0 {
                    step = (step * 2.).min(left);
                } else {
                    step = step.min(left);
                }
                accepted += 1;
                streak = 0;
            } else {
                rejected += 1;
                streak += 1;
                if streak > 64 {
                    return Err(NativeGroundError::Numerical("snow melt refinement"));
                }
                step *= 0.5;
            }
        }
        if current.ice != 0. || current.time >= 1800. {
            return Err(NativeGroundError::Unsupported("snow melt event support"));
        }
        Ok((current, accepted, rejected))
    }

    // None means the explicit time cap requires a smaller mass step.
    fn melt_step(
        &self,
        input: &NativeGroundSnowMeltRequest,
        start: &Prefix,
        target: f64,
    ) -> Result<Option<Prefix>, NativeGroundError> {
        let r = stage_rates(
            &start.state,
            &self.parameters,
            &input.bare.boundary,
            &input.bare.forcing,
            None,
        )
        .map_err(|failure| match failure {
            TrialFailure::Guard(error) => error,
            _ => NativeGroundError::Unsupported("snow melt rates"),
        })?;
        let [snow_solar, floor_solar, snow_lw, floor_lw] = response(start.ice)?;
        let sw = r.qsw + floor_solar + snow_solar;
        let lw = r.qlw + floor_lw + snow_lw;
        if snow_solar < 0. || snow_lw < 0. || sw < snow_solar || lw < snow_lw {
            return Err(NativeGroundError::Numerical("snow melt passivity"));
        }
        let c = -r.el;
        let power = sw + lw - r.sensible - r.faces[0] + c * (r.hv_l - LF);
        if c < 0. || r.ei != 0. || !power.is_finite() || power <= 0. {
            return Err(NativeGroundError::Unsupported("snow melt power or phase"));
        }
        let dt = LF * (start.ice - target) / power;
        if !dt.is_finite() || start.time + dt <= start.time {
            return Err(NativeGroundError::Numerical("snow melt progress"));
        }
        if dt > 60. || dt > cfl_limit(&start.state, &self.parameters)? {
            return Ok(None);
        }
        let mut next = start.clone();
        next.time += dt;
        next.ice = target;
        next.condensation += c * dt;
        let flux = [
            sw,
            lw,
            -r.sensible,
            c * r.hv_l,
            snow_solar,
            snow_lw,
            power - snow_solar - snow_lw,
        ];
        for (sum, rate) in next.heat.iter_mut().zip(flux) {
            *sum += dt * rate;
        }
        for (face, rate) in next.faces.iter_mut().zip(r.faces) {
            *face += dt * rate;
        }
        if next.heat.iter().chain(&next.faces).any(|x| !x.is_finite()) {
            return Err(NativeGroundError::Numerical("snow melt energy"));
        }
        let total = self.state.litter.total_water.as_kg_m2()
            + (input.ice.as_kg_m2() - target)
            + next.condensation;
        if total >= 1000. * 0.12 * self.parameters.litter_depth_m {
            return Err(NativeGroundError::Unsupported("snow melt capacity"));
        }
        let litter = &mut next.state.litter;
        litter.total_water = mass(total)?;
        litter.liquid = litter.total_water;
        litter.enthalpy = energy(LF * total)?;
        // Reconstruct from the original column so roundoff in stored
        // enthalpies is not carried through every accepted substep.
        for (i, soil) in next.state.soil.iter_mut().enumerate() {
            let h = self.state.soil[i].enthalpy.as_j_m2() + (next.faces[i] - next.faces[i + 1]);
            let (t, _, ice) = soil_inverse(h, soil.total_water.as_kg_m2(), &self.parameters, i)?;
            if t < TF || ice != 0. {
                return Err(NativeGroundError::Unsupported("snow melt soil phase"));
            }
            soil.enthalpy = energy(h)?;
            soil.temperature = temp(t)?;
        }
        next.state.validate(&self.parameters)?;
        Ok(Some(next))
    }
}

#[derive(Clone)]
struct Prefix {
    state: NativeGroundState,
    ice: f64,
    time: f64,
    condensation: f64,
    // Signed external SW, LW, sensible, vapor, then snow SW, LW and contact.
    heat: [f64; 7],
    // Includes an explicit insulated lower boundary.
    faces: Vec<f64>,
}

impl Prefix {
    fn agrees(&self, other: &Self, fraction: f64) -> bool {
        let close = |a: f64, b: f64, tol: f64| (a - b).abs() <= tol + 1e-8 * a.abs().max(b.abs());
        let a = &self.state.litter;
        let b = &other.state.litter;
        (self.time - other.time).abs() <= 1e-6 * fraction
            && self
                .faces
                .windows(2)
                .zip(other.faces.windows(2))
                .all(|(x, y)| ((x[0] - y[0]) - (x[1] - y[1])).abs() <= 1e-6 * fraction)
            && close(self.condensation, other.condensation, 1e-9)
            && close(a.liquid.as_kg_m2(), b.liquid.as_kg_m2(), 1e-9)
            && close(a.enthalpy.as_j_m2(), b.enthalpy.as_j_m2(), 1e-6)
            && self
                .heat
                .iter()
                .chain(&self.faces)
                .zip(other.heat.iter().chain(&other.faces))
                .all(|(&x, &y)| close(x, y, 1e-6))
            && self
                .state
                .soil
                .iter()
                .zip(&other.state.soil)
                .all(|(x, y)| close(x.enthalpy.as_j_m2(), y.enthalpy.as_j_m2(), 1e-6))
    }

    fn close(
        &self,
        before: &NativeGroundState,
        ice: f64,
    ) -> Result<NativeGroundSnowMeltReceipt, NativeGroundError> {
        let [sw, lw, sensible, vapor, snow_solar, snow_lw, internal] = self.heat;
        let external = sw + lw + sensible + vapor;
        let mut delta = self.state.litter.enthalpy.as_j_m2() - before.litter.enthalpy.as_j_m2();
        let water = self.state.litter.total_water.as_kg_m2() - before.litter.total_water.as_kg_m2();
        let closed = |x: f64| x.is_finite() && x.abs() <= 1e-6;
        if !closed(delta - external + self.faces[0])
            || !closed(ice * LF - snow_solar - snow_lw - internal)
            || (water - ice - self.condensation).abs() > 1e-9
        {
            return Err(NativeGroundError::Conservation("snow melt interface"));
        }
        for (i, (pre, post)) in before.soil.iter().zip(&self.state.soil).enumerate() {
            let dh = post.enthalpy.as_j_m2() - pre.enthalpy.as_j_m2();
            if pre.total_water != post.total_water
                || !closed(dh - self.faces[i] + self.faces[i + 1])
            {
                return Err(NativeGroundError::Conservation("snow melt soil"));
            }
            delta += dh;
        }
        if !closed(delta - external) {
            return Err(NativeGroundError::Conservation("snow melt column"));
        }
        Ok(NativeGroundSnowMeltReceipt {
            external_shortwave: energy(sw)?,
            external_longwave: energy(lw)?,
            external_sensible: energy(sensible)?,
            external_vapor: energy(vapor)?,
            top_conduction: energy(self.faces[0])?,
            internal_litter_to_snow: energy(internal)?,
            snow_shortwave: energy(snow_solar)?,
            snow_longwave: energy(snow_lw)?,
            melt_mass: mass(ice)?,
            melt_enthalpy: energy(LF * ice)?,
            condensation: mass(self.condensation)?,
            soil_faces: self.faces[..before.soil.len()]
                .iter()
                .copied()
                .map(energy)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snow_melt_optical_values_and_endpoints() {
        assert!(response(0.).unwrap().iter().all(|&x| x == 0.));
        for (ice, expected) in [
            (
                0.001,
                [
                    0.113_798_624_275_954_01,
                    -0.539_652_707_641_592_7,
                    0.877_218_785_928_202_3,
                    -0.835_796_416_886_12,
                ],
            ),
            (
                0.000_25,
                [
                    0.028_579_990_615_645_656,
                    -0.135_325_381_165_901_48,
                    0.227_168_090_077_688_43,
                    -0.217_316_029_354_249_8,
                ],
            ),
        ] {
            for (actual, want) in response(ice).unwrap().iter().zip(expected) {
                assert!((actual - want).abs() < 1e-13);
            }
        }
        for ice in [-1., 0.001_f64.next_up(), f64::NAN] {
            assert!(response(ice).is_err());
        }
    }
}
