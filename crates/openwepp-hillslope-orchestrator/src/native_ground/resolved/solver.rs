//! Conservative cold evolution, warm-up and drainage of resolved ice.
use super::super::{
    CPV, LF, NativeGroundConsumer, NativeGroundDrySnow, NativeGroundError as Error,
    NativeGroundRunRequest, NativeGroundState, TF, TrialFailure, cfl_limit, energy, litter_inverse,
    mass, qsat, soil_inverse, stage_rates, temp,
};
use super::{
    NativeGroundRemapReport, NativeGroundResolvedReport as Report,
    coefficients::{
        BOUNDARY, DARK_SKY, DAYLIGHT, NIGHT_SKY, PLANCK, SUNRISE, THIN_BOUNDARY, THIN_PLANCK,
    },
};
use openwepp_meteorology::snow_conduction::{
    PressurePascals, snow_effective_thermal_conductivity_snobal,
};
use openwepp_unit_boundary::TemperatureCelsius;

fn chebyshev<const N: usize>(rows: &[[f64; N]], x: f64) -> [f64; N] {
    let mut a = [0.; N];
    let mut b = [0.; N];
    for row in rows.iter().rev() {
        let next = std::array::from_fn(|i| row[i] + 2. * x * a[i] - b[i]);
        b = a;
        a = next;
    }
    std::array::from_fn(|i| a[i] - x * b[i])
}

#[derive(Clone, Copy)]
enum Optics {
    Arrival,
    Depletion(f64),
    MayNight(f64),
    MayNoon { fraction: f64, sky: usize },
    MayDaylight { fraction: f64, ordinal: u64 },
}

impl Optics {
    fn accepts_cold_flux(self, vapor: f64, bare: f64, snow: f64, change: f64) -> bool {
        match self {
            Self::MayNight(_) => vapor < 0. && bare == 0.,
            Self::MayNoon { .. } => bare == 0.,
            Self::MayDaylight { ordinal: 24, .. } => {
                vapor > 0. && bare == 0. && snow == 0. && change == 0.
            }
            Self::MayDaylight { ordinal: 25, .. } => vapor > 0. && snow > 0. && bare + change > 0.,
            Self::MayDaylight {
                ordinal: 26..=31, ..
            } => vapor < 0. && snow > 0. && bare + change > 0.,
            _ => false,
        }
    }
}

fn require_thawed_soil(t: f64, ice: f64) -> Result<(), Error> {
    if t > TF && ice == 0. {
        Ok(())
    } else {
        Err(Error::Unsupported("resolved soil phase"))
    }
}

// Return solar snow, thermal snow and the changes from bare litter.
// The c(Bl-Bs) exchange enters the two receivers with opposite signs.
fn radiation(optics: Optics, m: f64, snow: f64, litter: f64) -> Result<[f64; 4], Error> {
    let (x, boundary, planck, scale) = match optics {
        Optics::Arrival if (4.0..=11.).contains(&m) => {
            let x = (m - 7.5) / 3.5;
            (x, chebyshev(&BOUNDARY, x), PLANCK.as_slice(), 1.)
        }
        Optics::Depletion(f) if (1.0..=3.).contains(&m) && f > 0. && f <= 0.04 => (
            m - 2.,
            chebyshev(&THIN_BOUNDARY, m - 2.),
            THIN_PLANCK.as_slice(),
            f / 0.0125_f64.tanh(),
        ),
        Optics::MayNight(f) if (4.0..=11.).contains(&m) && f > 0. && f <= 0.04 => {
            let x = (m - 7.5) / 3.5;
            let [sky, floor] = chebyshev(&NIGHT_SKY, x);
            (
                x,
                [0., 0., sky, floor],
                PLANCK.as_slice(),
                f / 0.0125_f64.tanh(),
            )
        }
        Optics::MayNoon { fraction, sky }
            if (4.0..=11.).contains(&m)
                && fraction > 0.
                && fraction <= 0.04
                && sky < DARK_SKY.len() =>
        {
            let x = (m - 7.5) / 3.5;
            let [sky_snow, sky_floor] = chebyshev(&DARK_SKY[sky], x);
            (
                x,
                [0., 0., sky_snow, sky_floor],
                PLANCK.as_slice(),
                fraction / 0.0125_f64.tanh(),
            )
        }
        Optics::MayDaylight { fraction, ordinal }
            if (4.0..=11.).contains(&m) && fraction > 0. && fraction <= 0.04 =>
        {
            let x = (m - 7.5) / 3.5;
            let table = match ordinal {
                24 | 25 => &SUNRISE,
                26 | 27 => &DAYLIGHT[0],
                28 | 29 => &DAYLIGHT[1],
                30 | 31 => &DAYLIGHT[2],
                _ => return Err(Error::Unsupported("May daylight optical clock")),
            };
            let illuminated = ordinal != 24;
            let [solar, change, sky_snow, sky_floor] = chebyshev(table, x);
            (
                x,
                [
                    if illuminated { solar } else { 0. },
                    if illuminated { change } else { 0. },
                    sky_snow,
                    sky_floor,
                ],
                PLANCK.as_slice(),
                fraction / 0.0125_f64.tanh(),
            )
        }
        _ => return Err(Error::Unsupported("resolved optical domain")),
    };
    let min_litter = if matches!(
        optics,
        Optics::MayNight(_) | Optics::MayNoon { .. } | Optics::MayDaylight { .. }
    ) {
        snow
    } else {
        TF
    };
    if !(265.0..=TF).contains(&snow) || !(min_litter..=320.).contains(&litter) {
        return Err(Error::Unsupported("resolved optical domain"));
    }
    let [solar, change, sky_snow, sky_floor] = boundary;
    let width = planck.len() / 11;
    let rows: [[f64; 3]; 11] =
        std::array::from_fn(|j| chebyshev(&planck[width * j..width * (j + 1)], x));
    let [out_snow, _, up] = chebyshev(&rows, (snow - 292.5) / 27.5);
    let [_, out_floor, down] = chebyshev(&rows, (litter - 292.5) / 27.5);
    let exchange = down - up;
    let result = [
        solar,
        sky_snow - out_snow + exchange,
        change,
        sky_floor - out_floor - exchange,
    ];
    if result.iter().any(|x| !x.is_finite()) || solar < 0. || change > 0. || exchange < 0. {
        return Err(Error::Numerical("resolved optical response"));
    }
    Ok(result.map(|power| power * scale))
}

#[derive(Clone, Copy, Default)]
struct Ledger {
    seconds: f64,
    // Signed ice vapor input, snow condensation, drainage, litter condensation, litter evaporation.
    water: [f64; 5],
    // Each surface retains shortwave, longwave, sensible and vapor heat.
    snow: [f64; 4],
    litter: [f64; 4],
    contact: f64,
    faces: [f64; 10],
    // Revision 32 retains gross, direction-specific ice exchange and the
    // increment of the diagnostic mean age independently of net vapor.
    frost: f64,
    sublimation: f64,
    vapor_in: f64,
    vapor_out: f64,
    age_days: f64,
}

impl Ledger {
    // Mixing zero-age frost dilutes mean age. Uniform sublimation exports
    // the existing mean, leaving only the ordinary passage of time.
    fn record_ice_exchange(&mut self, vapor: f64, ice: f64, age: f64) -> Result<(), Error> {
        if !age.is_finite() || age < 0. || !vapor.is_finite() || !ice.is_finite() || ice <= 0. {
            return Err(Error::Invalid("cold ice exchange"));
        }
        if vapor > 0. {
            self.frost = vapor;
            self.vapor_in = self.snow[3];
        } else {
            self.sublimation = -vapor;
            self.vapor_out = -self.snow[3];
        }
        self.age_days = 1. / 86_400. - self.frost * age / ice;
        Ok(())
    }
    fn crosses(self) -> bool {
        self.frost > 0. && self.sublimation > 0.
    }

    fn add(mut self, other: Self, factor: f64) -> Self {
        self.seconds += factor * other.seconds;
        self.contact += factor * other.contact;
        self.frost += factor * other.frost;
        self.sublimation += factor * other.sublimation;
        self.vapor_in += factor * other.vapor_in;
        self.vapor_out += factor * other.vapor_out;
        self.age_days += factor * other.age_days;
        for (value, change) in self
            .water
            .iter_mut()
            .chain(&mut self.snow)
            .chain(&mut self.litter)
            .chain(&mut self.faces)
            .zip(
                other
                    .water
                    .into_iter()
                    .chain(other.snow)
                    .chain(other.litter)
                    .chain(other.faces),
            )
        {
            *value += factor * change;
        }
        self
    }
    fn agrees(self, other: Self, fraction: f64) -> bool {
        let d = self.add(other, -1.);
        d.seconds.abs() <= fraction * 1e-6
            && d.contact.abs() <= fraction * 1e-6
            && d.water.iter().all(|x| x.abs() <= fraction * 1e-9)
            && [d.frost, d.sublimation]
                .iter()
                .all(|x| x.abs() <= fraction * 1e-9)
            && [d.vapor_in, d.vapor_out]
                .iter()
                .all(|x| x.abs() <= fraction * 1e-6)
            && d.age_days.abs() <= fraction * 1e-9
            && d.snow
                .iter()
                .chain(&d.litter)
                .chain(&d.faces)
                .all(|x| x.abs() <= fraction * 1e-6)
    }
    fn ice(&self, initial: f64) -> f64 {
        initial + self.water[0] + self.water[1] - self.water[2]
    }
    fn heat(&self) -> f64 {
        self.snow.iter().sum::<f64>() + self.contact
    }
}

struct Clock<'a> {
    owner: &'a NativeGroundConsumer,
    interval: &'a NativeGroundRunRequest,
    fraction: f64,
    initial_heat: f64,
    initial_ice: f64,
    density_kg_m3: f64,
}

#[derive(Clone, Copy)]
enum Segment {
    Cold {
        optics: Optics,
        initial_age: f64,
    },
    Warming,
    Draining(f64),
    Depleting {
        target: f64,
        lower_initial: Option<f64>,
    },
}

impl Clock<'_> {
    fn ground(&self, y: &Ledger, cold: bool) -> Result<NativeGroundState, Error> {
        let p = &self.owner.parameters;
        let mut state = self.owner.state.clone();
        let l = &mut state.litter;
        let [_, _, drain, incoming, outgoing] = y.water;
        let total = l.total_water.as_kg_m2() + drain + incoming - outgoing;
        if !(0.0..1000. * 0.12 * p.litter_depth_m).contains(&total) {
            return Err(Error::Unsupported("resolved litter water"));
        }
        let h = l.enthalpy.as_j_m2() + y.litter.iter().sum::<f64>() + LF * drain
            - y.contact
            - y.faces[0];
        let (t, _, ice) = litter_inverse(h, total, 0., p)?;
        if ice != 0. || (cold && total != 0.) || (!cold && t <= TF) {
            return Err(Error::Unsupported("resolved litter phase"));
        }
        l.total_water = mass(total)?;
        l.liquid = l.total_water;
        l.enthalpy = energy(h)?;
        l.temperature = temp(t)?;
        for (i, soil) in state.soil.iter_mut().enumerate() {
            let outgoing = if i == 9 { 0. } else { y.faces[i + 1] };
            let h = soil.enthalpy.as_j_m2() + (y.faces[i] - outgoing);
            let (t, _, ice) = soil_inverse(h, soil.total_water.as_kg_m2(), p, i)?;
            require_thawed_soil(t, ice)?;
            soil.enthalpy = energy(h)?;
            soil.temperature = temp(t)?;
        }
        state.validate(p)?;
        Ok(state)
    }

    // Tile mass determines optical depth. Only the volume touching litter
    // contributes its half-depth to the conductive resistance.
    fn geometry(&self, y: &Ledger, segment: Segment, x: f64) -> (f64, f64, Optics) {
        let f = self.fraction;
        match segment {
            Segment::Depleting {
                target,
                lower_initial,
            } => {
                let ice = target + (self.initial_ice - target) * (1. - x);
                match lower_initial {
                    // Evaluate the incoming limit at exactly one covered kg/m².
                    Some(lower) => (ice, (f + (lower - f) * (1. - x)) / f, Optics::Arrival),
                    None => (ice, ice / f, Optics::Depletion(f)),
                }
            }
            Segment::Cold { optics, .. } => {
                let ice = y.ice(self.initial_ice);
                (ice, ice / f, optics)
            }
            Segment::Warming | Segment::Draining(_) => {
                let ice = y.ice(self.initial_ice);
                (ice, ice / f, Optics::Arrival)
            }
        }
    }

    fn segment_rates(
        &self,
        segment: Segment,
        power: f64,
        vapor: f64,
    ) -> Result<(f64, f64, f64, f64), Error> {
        Ok(match segment {
            Segment::Cold { .. } => (self.interval.duration_s, vapor, 0., 0.),
            Segment::Warming => (-self.initial_heat / power, vapor, 0., 0.),
            Segment::Depleting { target, .. } => {
                let loss = power / LF - vapor;
                if loss <= 0. || !loss.is_finite() {
                    return Err(Error::Unsupported("resolved reverse melt"));
                }
                ((self.initial_ice - target) / loss, 0., vapor, power / LF)
            }
            Segment::Draining(span) => {
                if power / LF <= vapor {
                    return Err(Error::Unsupported("resolved reverse melt"));
                }
                (span, 0., vapor, power / LF)
            }
        })
    }

    fn conductivity(&self, offset: f64) -> Result<f64, Error> {
        Ok(snow_effective_thermal_conductivity_snobal(
            self.density_kg_m3,
            TemperatureCelsius::try_new(offset)
                .map_err(|_| Error::Invalid("resolved snow temperature"))?,
            PressurePascals::try_new(self.interval.boundary.pressure_pa)
                .map_err(|_| Error::Invalid("resolved pressure"))?,
        )
        .map_err(|_| Error::Numerical("resolved conductivity"))?
        .as_watts_per_meter_kelvin())
    }

    #[allow(
        clippy::float_cmp,
        reason = "The prescribed density selects the exact isothermal trajectory."
    )]
    fn stage(&self, y: &Ledger, segment: Segment, x: f64) -> Result<(Ledger, f64), Error> {
        let cold = matches!(segment, Segment::Cold { .. });
        let state = self.ground(y, cold)?;
        let p = &self.owner.parameters;
        let b = &self.interval.boundary;
        let forcing = &self.interval.forcing;
        let r = stage_rates(&state, p, b, forcing, None).map_err(|err| match err {
            TrialFailure::Guard(e) => e,
            _ => Error::Unsupported("resolved ground rates"),
        })?;
        let f = self.fraction;
        let (ice, contact_m, optics) = self.geometry(y, segment, x);
        let m = ice / f;
        let warming = matches!(segment, Segment::Warming);
        let offset = if cold {
            (self.initial_heat + y.heat()) / (2100. * ice)
        } else if warming {
            self.initial_heat * (1. - x) / (2100. * ice)
        } else {
            0.
        };
        let ts = TF + offset;
        let tl = state.litter.temperature.as_kelvin();
        let [solar, thermal, change, infrared] = radiation(optics, m, ts, tl)?;
        let ks = self.conductivity(offset)?;
        let kl = 0.1 + 0.03 * state.litter.liquid.as_kg_m2() / (1000. * p.litter_depth_m);
        let contact =
            2. * f * (tl - ts) / (contact_m / self.density_kg_m3 / ks + p.litter_depth_m / kl);
        let air = forcing.boundary_temperature.as_kelvin();
        let transfer =
            f * b.pressure_pa / (287.05 * air) * b.wind_m_s * (0.4 / 1000_f64.ln()).powi(2);
        let vapor = transfer
            * (forcing.specific_humidity_kg_kg - qsat(ts, b.pressure_pa, warming || cold)?);
        let donor = if cold && vapor < 0. { ts } else { air };
        let snow = [
            solar,
            thermal,
            transfer * 1004.64 * (air - ts),
            vapor * (LF + 2.501e6 + CPV * (donor - TF)),
        ];
        if self.density_kg_m3 == 25.
            && !(thermal >= 0.
                && snow[2] > 0.
                && vapor > 0.
                && contact > 0.
                && forcing.lw_down_w_m2 > super::super::SIGMA * TF.powi(4))
        {
            return Err(Error::Unsupported("resolved isothermal heating"));
        }
        let power = snow.iter().sum::<f64>() + contact;
        let phase_ok = if cold {
            ts < TF && r.el == 0. && optics.accepts_cold_flux(vapor, r.qsw, solar, change)
        } else {
            power > 0. && vapor >= 0. && r.qsw + change >= 0.
        };
        if !power.is_finite() || !phase_ok || r.ei != 0. {
            return Err(Error::Unsupported("resolved snow phase"));
        }
        let (seconds, ice_vapor, condensation, drain) =
            self.segment_rates(segment, power, vapor)?;
        let exposed = 1. - f;
        let (incoming, outgoing) = if r.el > 0. {
            (0., exposed * r.el)
        } else {
            (-exposed * r.el, 0.)
        };
        let mut rates = Ledger {
            seconds: 1.,
            water: [ice_vapor, condensation, drain, incoming, outgoing],
            snow,
            litter: [
                r.qsw + change,
                r.qlw + infrared,
                -exposed * r.sensible,
                -exposed * r.el * r.hv_l,
            ],
            contact,
            faces: r
                .faces
                .try_into()
                .map_err(|_| Error::Invalid("resolved soil faces"))?,
            ..Ledger::default()
        };
        if let Segment::Cold { initial_age, .. } = segment
            && !matches!(optics, Optics::MayNight(_))
        {
            rates.record_ice_exchange(vapor, ice, initial_age + y.age_days)?;
        }
        Ok((
            Ledger::default().add(rates, seconds),
            cfl_limit(&state, p)?.min(60.),
        ))
    }

    // Return an increment, so the error estimate never subtracts two
    // nearly equal large stored soil energies. None is a time-cap retry.
    fn rk4(
        &self,
        start: Ledger,
        segment: Segment,
        x: f64,
        dx: f64,
    ) -> Result<Option<Ledger>, Error> {
        let (a, cap) = self.stage(&start, segment, x)?;
        if a.seconds * dx > cap {
            return Ok(None);
        }
        let (b, cap) = self.stage(&start.add(a, dx / 2.), segment, x + dx / 2.)?;
        if b.seconds * dx > cap {
            return Ok(None);
        }
        let (c, cap) = self.stage(&start.add(b, dx / 2.), segment, x + dx / 2.)?;
        if c.seconds * dx > cap {
            return Ok(None);
        }
        let (d, cap) = self.stage(&start.add(c, dx), segment, x + dx)?;
        if d.seconds * dx > cap {
            return Ok(None);
        }
        Ok(Some(
            Ledger::default()
                .add(a, dx / 6.)
                .add(b, dx / 3.)
                .add(c, dx / 3.)
                .add(d, dx / 6.),
        ))
    }

    fn integrate(
        &self,
        segment: Segment,
        mut start: Ledger,
        counts: &mut Counts,
    ) -> Result<Ledger, Error> {
        let mut x = 0.;
        // Bound the first cold trial during rapid dry-litter cooling (revision 30).
        let mut dx = if matches!(segment, Segment::Cold { .. }) {
            1. / 64.
        } else {
            1. / 32.
        };
        let mut streak = 0;
        while x < 1. {
            if x + dx / 2. <= x {
                return Err(Error::Numerical("resolved coordinate support"));
            }
            if let Some(coarse) = self.rk4(start, segment, x, dx)?
                && let Some(first) = self.rk4(start, segment, x, dx / 2.)?
                && let Some(last) = self.rk4(start.add(first, 1.), segment, x + dx / 2., dx / 2.)?
                && let fine = first.add(last, 1.)
                && fine.agrees(coarse, dx)
                && (!fine.crosses() || fine.seconds <= 5e-7)
            {
                if fine.seconds < 1e-9 || !fine.seconds.is_finite() {
                    return Err(Error::Numerical("resolved time support"));
                }
                if fine.crosses() {
                    if counts.reversal_s.is_some() || start.frost > 0. {
                        return Err(Error::Unsupported("multiple cold vapor reversals"));
                    }
                    counts.reversal_s = Some(start.seconds + fine.seconds / 2.);
                }
                if start.frost > 0. && fine.sublimation > 0. {
                    return Err(Error::Unsupported("reverse frost trajectory"));
                }
                start = start.add(fine, 1.);
                x += dx;
                counts.accepted += 1;
                if streak == 0 && fine.agrees(coarse, dx / 32.) {
                    dx *= 2.;
                }
                dx = dx.min(1. - x);
                streak = 0;
            } else {
                streak += 1;
                counts.rejected += 1;
                if streak > 64 {
                    return Err(Error::Numerical("resolved refinement"));
                }
                dx /= 2.;
            }
        }
        Ok(start)
    }

    fn close(
        &self,
        y: Ledger,
        state: &NativeGroundState,
        final_ice: f64,
        final_heat: f64,
    ) -> Result<(), Error> {
        let before = &self.owner.state;
        let dl = state.litter.enthalpy.as_j_m2() - before.litter.enthalpy.as_j_m2();
        let db = state.litter.total_water.as_kg_m2() - before.litter.total_water.as_kg_m2();
        let [frost, cond, drain, incoming, outgoing] = y.water;
        let heat = |v: f64| v.abs() <= 1e-6;
        let water = |v: f64| v.abs() <= 1e-9;
        let litter = y.litter.iter().sum::<f64>();
        let snow = y.snow.iter().sum::<f64>();
        if !heat(self.initial_heat + y.heat() - LF * drain - final_heat)
            || !heat(dl - litter - LF * drain + y.contact + y.faces[0])
            || !water(final_ice - self.initial_ice - frost - cond + drain)
            || !water(db - drain - incoming + outgoing)
            || !water(final_ice - self.initial_ice + db - frost - cond - incoming + outgoing)
        {
            return Err(Error::Conservation("resolved surface closure"));
        }
        let mut column = dl - self.initial_heat + final_heat;
        for (i, (a, b)) in before.soil.iter().zip(&state.soil).enumerate() {
            let delta = b.enthalpy.as_j_m2() - a.enthalpy.as_j_m2();
            let out = if i == 9 { 0. } else { y.faces[i + 1] };
            if !heat(delta - y.faces[i] + out) || a.total_water != b.total_water {
                return Err(Error::Conservation("resolved layer closure"));
            }
            column += delta;
        }
        if !heat(column - snow - litter) {
            return Err(Error::Conservation("resolved column closure"));
        }
        Ok(())
    }
}

#[derive(Default)]
struct Counts {
    reversal_s: Option<f64>,
    accepted: usize,
    rejected: usize,
}

pub(super) fn advance(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, Report), Error> {
    if let (Some(lower_mass), Some(lower_enthalpy)) =
        (deposit.lower_mass(), deposit.lower_enthalpy())
    {
        return advance_two_volume(
            owner,
            interval,
            deposit,
            fraction,
            lower_mass.as_kg_m2(),
            lower_enthalpy.as_j_m2(),
        );
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: deposit.upper_enthalpy().as_j_m2(),
        initial_ice: deposit.upper_mass().as_kg_m2(),
        density_kg_m3: deposit.layer().density_kg_m3,
    };
    let mut counts = Counts::default();
    let warm = clock.integrate(Segment::Warming, Ledger::default(), &mut counts)?;
    if !(warm.seconds > 0.
        && warm.seconds < 1800.
        && (clock.initial_heat + warm.heat()).abs() <= 1e-6)
    {
        return Err(Error::Conservation("resolved melt onset"));
    }
    let y = clock.integrate(Segment::Draining(1800. - warm.seconds), warm, &mut counts)?;
    let state = clock.ground(&y, false)?;
    if (y.seconds - 1800.).abs() > 1e-6 || !y.seconds.is_finite() {
        return Err(Error::Conservation("resolved end time"));
    }
    let ice = y.ice(clock.initial_ice);
    if !(4.0..=11.).contains(&(ice / fraction)) {
        return Err(Error::Unsupported("resolved end mass"));
    }
    clock.close(y, &state, ice, 0.)?;
    Ok((state, report(y, &counts, warm.seconds, ice)?))
}

#[allow(
    clippy::float_cmp,
    reason = "Only the exact isothermal June deposit can enter."
)]
fn advance_two_volume(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
    lower_initial: f64,
    lower_heat: f64,
) -> Result<(NativeGroundState, Report), Error> {
    let initial_ice = deposit.upper_mass().as_kg_m2() + lower_initial;
    let density = deposit.layer().density_kg_m3;
    let upper = fraction * density * 0.25;
    let target = upper + fraction;
    if !(density == 25.
        && deposit.upper_enthalpy().as_j_m2() == 0.
        && lower_heat == 0.
        && initial_ice == 0.125
        && deposit.upper_mass().as_kg_m2() == upper
        && lower_initial > fraction
        && target > fraction
        && target < initial_ice)
    {
        return Err(Error::Unsupported("resolved split support"));
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: 0.,
        initial_ice,
        density_kg_m3: density,
    };
    let mut counts = Counts::default();
    let prefix = clock.integrate(
        Segment::Depleting {
            target,
            lower_initial: Some(lower_initial),
        },
        Ledger::default(),
        &mut counts,
    )?;
    if !(prefix.seconds > 0. && prefix.seconds < 1800.)
        || (prefix.ice(initial_ice) - target).abs() > 1e-9
        || ((prefix.water[2] - prefix.water[1]) - (lower_initial - fraction)).abs() > 1e-9
    {
        return Err(Error::Conservation("resolved split remap"));
    }
    clock.close(prefix, &clock.ground(&prefix, false)?, target, 0.)?;
    let remap = NativeGroundRemapReport {
        elapsed_s: prefix.seconds,
        upper_mass: mass(upper)?,
        lower_mass: mass(fraction)?,
        drainage: mass(prefix.water[2])?,
        condensation: mass(prefix.water[1])?,
        heat: energy(prefix.heat())?,
    };
    let y = clock.integrate(
        Segment::Draining(1800. - prefix.seconds),
        prefix,
        &mut counts,
    )?;
    let state = clock.ground(&y, false)?;
    let ice = y.ice(initial_ice);
    if !((4.0..7.25).contains(&(ice / fraction)) && (y.seconds - 1800.).abs() <= 1e-6) {
        return Err(Error::Unsupported("resolved split end mass"));
    }
    clock.close(y, &state, ice, 0.)?;
    let mut report = report(y, &counts, 0., ice)?;
    report.remap = Some(remap);
    Ok((state, report))
}

pub(super) fn collapse(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, Report, f64), Error> {
    let initial_ice = deposit.upper_mass().as_kg_m2();
    let initial_heat = deposit.upper_enthalpy().as_j_m2();
    if !(fraction > 0.
        && fraction <= 0.04
        && initial_ice > fraction
        && initial_ice / fraction <= 3.
        && initial_heat == 0.)
    {
        return Err(Error::Unsupported("resolved suspension support"));
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat,
        initial_ice,
        density_kg_m3: deposit.layer().density_kg_m3,
    };
    let mut counts = Counts::default();
    let y = clock.integrate(
        Segment::Depleting {
            target: fraction,
            lower_initial: None,
        },
        Ledger::default(),
        &mut counts,
    )?;
    if !(y.seconds > 0. && y.seconds < 1800.) {
        return Err(Error::Unsupported("resolved suspension time"));
    }
    let state = clock.ground(&y, false)?;
    clock.close(y, &state, fraction, 0.)?;
    Ok((state, report(y, &counts, 0., fraction)?, y.seconds))
}

pub(super) fn may_cold_clock(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, f64, f64, super::NativeGroundNightReport), Error> {
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: deposit.upper_enthalpy().as_j_m2(),
        initial_ice: deposit.upper_mass().as_kg_m2(),
        density_kg_m3: deposit.layer().density_kg_m3,
    };
    let mut counts = Counts::default();
    let optics = if interval.start_time_s >= 43_200. {
        Optics::MayDaylight {
            fraction,
            ordinal: daylight_ordinal(interval)?,
        }
    } else if interval.start_time_s >= 21_600. {
        Optics::MayNoon {
            fraction,
            sky: dark_sky_index(interval.forcing.lw_down_w_m2)?,
        }
    } else {
        Optics::MayNight(fraction)
    };
    let gross = !matches!(optics, Optics::MayNight(_));
    let initial_age = deposit.layer().settle_day_count;
    let segment = Segment::Cold {
        optics,
        initial_age,
    };
    let y = clock.integrate(segment, Ledger::default(), &mut counts)?;
    // Verify the accepted endpoint as well as the four stages of each trial.
    clock.stage(&y, segment, 1.)?;
    let state = clock.ground(&y, true)?;
    let ice = y.ice(clock.initial_ice);
    let heat = clock.initial_heat + y.heat();
    if !y.seconds.is_finite() || (y.seconds - 1800.).abs() > 1e-6 || !(heat < 0. && ice > 0.) {
        return Err(Error::Conservation("cold resolved endpoint"));
    }
    clock.close(y, &state, ice, heat)?;
    Ok((
        state,
        ice,
        heat,
        super::NativeGroundNightReport {
            sublimation: mass(if gross { y.sublimation } else { -y.water[0] })?,
            frost: mass(y.frost)?,
            vapor_in: energy(y.vapor_in)?,
            vapor_out: energy(if gross { y.vapor_out } else { -y.snow[3] })?,
            age_days: initial_age + if gross { y.age_days } else { 1800. / 86_400. },
            reversal_s: counts.reversal_s,
            snow_sw: energy(y.snow[0])?,
            snow_lw: energy(y.snow[1])?,
            snow_sensible: energy(y.snow[2])?,
            snow_vapor: energy(y.snow[3])?,
            litter_sw: energy(y.litter[0])?,
            litter_lw: energy(y.litter[1])?,
            litter_sensible: energy(y.litter[2])?,
            litter_to_snow: energy(y.contact)?,
            soil_faces: y.faces.into_iter().map(energy).collect::<Result<_, _>>()?,
            accepted_pairs: counts.accepted,
            rejected_pairs: counts.rejected,
        },
    ))
}

// The first sunrise clock has no direct or diffuse power. Its partner
// carries the full group energies. Later daylight clocks use hourly means.
#[allow(
    clippy::unreadable_literal,
    reason = "Exact binary64 values of the sealed point rows."
)]
fn daylight_ordinal(interval: &NativeGroundRunRequest) -> Result<u64, Error> {
    let invalid = Error::Unsupported("May daylight forcing");
    let id = interval.interval.interval_id;
    if !(54..=68).contains(&id) || id % 2 != 0 {
        return Err(invalid);
    }
    let k = (id - 54) / 2 + 24;
    let expected: [f64; 5] = match k {
        24 => [200., 0., 0., 0., 0.],
        25 => [
            200.0,
            0.0,
            1.9137311278977205,
            0.06188584649399739,
            2.324925624041075,
        ],
        26 | 27 => [
            201.2,
            7.250038311685556,
            32.971220909912844,
            23.51412552970429,
            29.648274029753253,
        ],
        28 | 29 => [
            203.3,
            66.80792319401785,
            64.6727467650649,
            122.10150678999895,
            38.04557368988206,
        ],
        30 | 31 => [
            209.5,
            136.8132214592054,
            90.9713073947885,
            207.48077611575854,
            56.181245855182475,
        ],
        _ => return Err(invalid),
    };
    let f = &interval.forcing;
    let actual = [
        f.lw_down_w_m2,
        f.sw_direct_vis_w_m2,
        f.sw_diffuse_vis_w_m2,
        f.sw_direct_nir_w_m2,
        f.sw_diffuse_nir_w_m2,
    ];
    let start = u32::try_from(k * 1800).map_err(|_| invalid.clone())?;
    if interval.start_time_s.to_bits() != f64::from(start).to_bits()
        || interval.duration_s.to_bits() != 1800_f64.to_bits()
        || actual.map(f64::to_bits) != expected.map(f64::to_bits)
    {
        return Err(invalid);
    }
    Ok(k)
}

fn dark_sky_index(lw_down_w_m2: f64) -> Result<usize, Error> {
    const DARK_LW: [f64; 6] = [204.9, 210.3, 203.4, 200.6, 199.8, 199.0];
    DARK_LW
        .iter()
        .position(|candidate| candidate.to_bits() == lw_down_w_m2.to_bits())
        .ok_or(Error::Unsupported("resolved dark-sky forcing"))
}

fn report(y: Ledger, counts: &Counts, warming_s: f64, final_ice: f64) -> Result<Report, Error> {
    let [frost, cond, drain, incoming, outgoing] = y.water;
    Ok(Report {
        warming_s,
        final_ice: mass(final_ice)?,
        frost: mass(frost)?,
        condensation: mass(cond)?,
        melted: mass(drain - cond)?,
        drainage: mass(drain)?,
        snow_sw: energy(y.snow[0])?,
        snow_lw: energy(y.snow[1])?,
        snow_sensible: energy(y.snow[2])?,
        snow_vapor: energy(y.snow[3])?,
        litter_sw: energy(y.litter[0])?,
        litter_lw: energy(y.litter[1])?,
        litter_sensible: energy(y.litter[2])?,
        litter_vapor: energy(y.litter[3])?,
        litter_condensation: mass(incoming)?,
        litter_evaporation: mass(outgoing)?,
        litter_to_snow: energy(y.contact)?,
        soil_faces: y.faces.into_iter().map(energy).collect::<Result<_, _>>()?,
        accepted_pairs: counts.accepted,
        rejected_pairs: counts.rejected,
        remap: None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Error, Ledger, Optics, TF, radiation};
    #[test]
    fn depletion_response_checks_both_limits_and_tile_weight() {
        for m in [1.0_f64.next_down(), 3.0_f64.next_up(), f64::NAN] {
            assert!(radiation(Optics::Depletion(0.03), m, TF, 300.).is_err());
        }
        for f in [0., 0.04_f64.next_up(), f64::NAN] {
            assert!(radiation(Optics::Depletion(f), 2., TF, 300.).is_err());
        }
        for m in [1., 2., 3.] {
            let a = radiation(Optics::Depletion(0.02), m, TF, 300.).unwrap();
            let b = radiation(Optics::Depletion(0.04), m, TF, 300.).unwrap();
            assert_eq!(a.map(|v| (v * 2.).to_bits()), b.map(f64::to_bits));
        }
    }
    #[test]
    fn resolved_response_rejects_extrapolation() {
        for m in [4.0_f64.next_down(), 11.0_f64.next_up(), f64::NAN] {
            assert_eq!(
                radiation(Optics::Arrival, m, TF, 300.),
                Err(Error::Unsupported("resolved optical domain"))
            );
        }
        for (s, l) in [(264., 300.), (TF.next_up(), 300.), (TF, 321.), (TF, 272.)] {
            assert!(radiation(Optics::Arrival, 10., s, l).is_err());
        }
        for m in [4., 7.5, 11.] {
            let [solar, thermal, change, _] = radiation(Optics::Arrival, m, TF, 300.).unwrap();
            assert!(solar > 0. && thermal > 0. && change < 0.);
        }
    }
    #[test]
    fn resolved_soil_requires_strictly_thawed_state() {
        assert_eq!(
            super::require_thawed_soil(TF, 0.),
            Err(Error::Unsupported("resolved soil phase"))
        );
        assert!(super::require_thawed_soil(TF.next_up(), 0.).is_ok());
        assert!(super::require_thawed_soil(TF.next_up(), 1e-12).is_err());
    }

    #[test]
    fn may_dark_vapor_exchange_preserves_both_donors() {
        let mut frost = Ledger::default();
        frost.snow[3] = 3.;
        frost.record_ice_exchange(1e-6, 0.004, 0.2).unwrap();
        let mut loss = Ledger::default();
        loss.snow[3] = -3.;
        loss.record_ice_exchange(-1e-6, 0.004, 0.2).unwrap();
        assert!(loss.age_days > frost.age_days);
        let mixed = frost.add(loss, 1.);
        assert!(mixed.crosses());
        assert!(!mixed.agrees(Ledger::default(), 1.));
        assert!(frost.record_ice_exchange(1e-6, 0., 0.).is_err());
        assert!(super::dark_sky_index(199.0_f64.next_up()).is_err());
        assert_eq!(super::dark_sky_index(199.).unwrap(), 5);
    }

    #[test]
    fn may_night_response_uses_the_sealed_sky_and_cover_scale() {
        let f = (0.00036_f64).tanh();
        let cold = radiation(Optics::MayNight(f), 7.5, 265., 280.).unwrap();
        let warm = radiation(Optics::MayNight(f), 7.5, 270., 280.).unwrap();
        assert_eq!(cold[0].to_bits(), 0.0_f64.to_bits());
        assert_eq!(cold[2].to_bits(), 0.0_f64.to_bits());
        assert!(cold[1] > warm[1]);
        assert!(cold[3] > 0.);
        assert!(radiation(Optics::MayNight(f), 10., 268., 271.).is_ok());
        for (m, s, l) in [(10., 268., 267.), (11.1, 268., 271.), (10., 264., 270.)] {
            assert_eq!(
                radiation(Optics::MayNight(f), m, s, l),
                Err(Error::Unsupported("resolved optical domain"))
            );
        }
        let double = radiation(Optics::MayNight(2. * f), 7.5, 265., 280.).unwrap();
        assert_eq!(double.map(f64::to_bits), cold.map(|v| (2. * v).to_bits()));
    }

    #[test]
    fn may_sunrise_response_keeps_the_dark_half_hour_shortwave_free() {
        let f = (0.000_36_f64).tanh();
        let dark = radiation(
            Optics::MayDaylight {
                fraction: f,
                ordinal: 24,
            },
            10.,
            266.,
            269.,
        )
        .unwrap();
        let light = radiation(
            Optics::MayDaylight {
                fraction: f,
                ordinal: 25,
            },
            10.,
            266.,
            269.,
        )
        .unwrap();
        assert_eq!(dark[0].to_bits(), 0_f64.to_bits());
        assert_eq!(dark[2].to_bits(), 0_f64.to_bits());
        assert!(light[0] > 0. && light[2] < 0.);
        assert_eq!(dark[1].to_bits(), light[1].to_bits());
        assert_eq!(dark[3].to_bits(), light[3].to_bits());
    }
    #[test]
    fn may_daylight_requires_the_new_vapor_donor_and_bounded_optics() {
        for ordinal in 26..=31 {
            let optics = Optics::MayDaylight {
                fraction: 0.0006,
                ordinal,
            };
            let [snow, _, change, _] = radiation(optics, 10., 270., 276.).unwrap();
            assert!(snow > 0. && change < 0.);
            assert!(optics.accepts_cold_flux(-1e-9, 80., snow, change));
            assert!(!optics.accepts_cold_flux(1e-9, 80., snow, change));
            assert!(!optics.accepts_cold_flux(0., 80., snow, change));
            assert!(radiation(optics, 11_f64.next_up(), 270., 276.).is_err());
        }
        assert!(
            radiation(
                Optics::MayDaylight {
                    fraction: 0.0006,
                    ordinal: 32
                },
                10.,
                270.,
                276.
            )
            .is_err()
        );
    }
    #[test]
    fn resolved_error_budget_checks_each_receipt() {
        let a = Ledger::default();
        let mut b = a;
        b.water[3] = 6e-10;
        b.water[4] = 6e-10;
        assert!(!b.agrees(a, 0.5));
        assert!(b.agrees(a, 1.));
        b.faces[9] = 2e-6;
        assert!(!b.agrees(a, 1.));
    }
}
