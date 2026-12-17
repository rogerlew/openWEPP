//! Retained NOAA UTC midpoint geometry for NG37 custody.
//!
//! This is a preparation boundary only. It neither evaluates an optical
//! response nor selects a date-specific solar response.

use super::super::NativeGroundError;

const FINE_SAMPLES_PER_SECOND: usize = 16;
const COARSE_SAMPLES_PER_SECOND: usize = 4;
const COSINE_REFINEMENT_TOLERANCE: f64 = 1.0e-8;

/// Immutable radiation geometry and clock allocation for one UTC hour.
#[derive(Debug, Clone, PartialEq)]
pub struct ColdRadiationGeometry {
    daylight_clock_mask: [bool; 2],
    effective_cosine: Option<f64>,
    hourly_shortwave_w_m2: [f64; 4],
    clock_shortwave_w_m2: [[f64; 4]; 2],
}

impl ColdRadiationGeometry {
    #[must_use]
    pub const fn daylight_clock_mask(&self) -> [bool; 2] {
        self.daylight_clock_mask
    }
    #[must_use]
    pub const fn effective_cosine(&self) -> Option<f64> {
        self.effective_cosine
    }
    #[must_use]
    pub const fn hourly_shortwave_w_m2(&self) -> [f64; 4] {
        self.hourly_shortwave_w_m2
    }
    #[must_use]
    pub const fn clock_shortwave_w_m2(&self) -> [[f64; 4]; 2] {
        self.clock_shortwave_w_m2
    }
}

/// Prepare NOAA UTC geometry and exact two-clock SW allocation for an hourly support.
///
/// `utc_hour` is the explicit, checked UTC hour for the supplied date. The
/// caller retains and independently binds its global epoch support.
#[allow(
    clippy::float_cmp,
    reason = "Daylight and clock-energy custody require exact binary64 branch identity, not a tolerance."
)]
pub fn prepare(
    latitude_deg: f64,
    longitude_deg: f64,
    utc_year: i32,
    utc_day_of_year: u16,
    utc_hour: u8,
    hourly_shortwave_w_m2: [f64; 4],
) -> Result<ColdRadiationGeometry, NativeGroundError> {
    validate_inputs(
        latitude_deg,
        longitude_deg,
        utc_year,
        utc_day_of_year,
        utc_hour,
        hourly_shortwave_w_m2,
    )?;
    let fine = quadrature(
        latitude_deg,
        longitude_deg,
        utc_year,
        utc_day_of_year,
        utc_hour,
        FINE_SAMPLES_PER_SECOND,
    );
    let coarse = quadrature(
        latitude_deg,
        longitude_deg,
        utc_year,
        utc_day_of_year,
        utc_hour,
        COARSE_SAMPLES_PER_SECOND,
    );
    if fine.daylight_clock_mask != coarse.daylight_clock_mask {
        return Err(NativeGroundError::Numerical(
            "radiation quadrature daylight classification",
        ));
    }
    let effective_cosine = match (fine.effective_cosine, coarse.effective_cosine) {
        (None, None) => None,
        (Some(fine_cosine), Some(coarse_cosine))
            if (fine_cosine - coarse_cosine).abs() <= COSINE_REFINEMENT_TOLERANCE =>
        {
            Some(fine_cosine)
        }
        _ => {
            return Err(NativeGroundError::Numerical(
                "radiation quadrature effective cosine",
            ));
        }
    };
    let illuminated_clock_count = fine
        .daylight_clock_mask
        .iter()
        .filter(|&&daylight| daylight)
        .count();
    let clock_shortwave_w_m2 = match illuminated_clock_count {
        2 => [hourly_shortwave_w_m2, hourly_shortwave_w_m2],
        1 => std::array::from_fn(|clock| {
            if fine.daylight_clock_mask[clock] {
                hourly_shortwave_w_m2.map(|value| 2.0 * value)
            } else {
                [0.0; 4]
            }
        }),
        0 if hourly_shortwave_w_m2 == [0.0; 4] => [[0.0; 4]; 2],
        0 => return Err(NativeGroundError::Invalid("shortwave without daylight")),
        _ => {
            return Err(NativeGroundError::Numerical(
                "radiation illuminated clock count",
            ));
        }
    };
    validate_clock_energy(hourly_shortwave_w_m2, clock_shortwave_w_m2)?;
    Ok(ColdRadiationGeometry {
        daylight_clock_mask: fine.daylight_clock_mask,
        effective_cosine,
        hourly_shortwave_w_m2,
        clock_shortwave_w_m2,
    })
}

#[allow(
    clippy::float_cmp,
    reason = "The two-clock energy projection is an exact custody equality."
)]
fn validate_clock_energy(
    hourly_shortwave_w_m2: [f64; 4],
    clock_shortwave_w_m2: [[f64; 4]; 2],
) -> Result<(), NativeGroundError> {
    for band in 0..4 {
        let hourly_two_clock_energy = hourly_shortwave_w_m2[band] + hourly_shortwave_w_m2[band];
        let clock_energy = clock_shortwave_w_m2[0][band] + clock_shortwave_w_m2[1][band];
        if !hourly_two_clock_energy.is_finite()
            || !clock_shortwave_w_m2[0][band].is_finite()
            || !clock_shortwave_w_m2[1][band].is_finite()
            || !clock_energy.is_finite()
            || clock_energy != hourly_two_clock_energy
        {
            return Err(NativeGroundError::Numerical(
                "radiation clock shortwave energy",
            ));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct Quadrature {
    daylight_clock_mask: [bool; 2],
    effective_cosine: Option<f64>,
}

fn validate_inputs(
    latitude_deg: f64,
    longitude_deg: f64,
    utc_year: i32,
    utc_day_of_year: u16,
    utc_hour: u8,
    hourly_shortwave_w_m2: [f64; 4],
) -> Result<(), NativeGroundError> {
    if !latitude_deg.is_finite() || !(-90.0..=90.0).contains(&latitude_deg) {
        return Err(NativeGroundError::Invalid("radiation latitude"));
    }
    if !longitude_deg.is_finite() || !(0.0..360.0).contains(&longitude_deg) {
        return Err(NativeGroundError::Invalid("radiation longitude"));
    }
    if utc_year < 1 {
        return Err(NativeGroundError::Invalid("radiation Gregorian year"));
    }
    let days_in_year = if is_gregorian_leap_year(utc_year) {
        366
    } else {
        365
    };
    if utc_day_of_year == 0 || utc_day_of_year > days_in_year {
        return Err(NativeGroundError::Invalid("radiation UTC day of year"));
    }
    if utc_hour >= 24 {
        return Err(NativeGroundError::Invalid("radiation UTC hour"));
    }
    if hourly_shortwave_w_m2
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(NativeGroundError::Invalid("radiation hourly shortwave"));
    }
    Ok(())
}

#[allow(
    clippy::cast_precision_loss,
    reason = "Internal quadrature sample counts are fixed bounded refinements and retain the existing binary64 time nodes."
)]
fn quadrature(
    latitude_deg: f64,
    longitude_deg: f64,
    utc_year: i32,
    utc_day_of_year: u16,
    utc_hour: u8,
    samples_per_second: usize,
) -> Quadrature {
    let latitude_rad = latitude_deg.to_radians();
    let samples = 3_600 * samples_per_second;
    let mut daylight_clock_mask = [false; 2];
    let mut squared_sum = CompensatedSum::default();
    let mut sum = CompensatedSum::default();
    for sample in 0..samples {
        let elapsed_seconds = (sample as f64 + 0.5) / samples_per_second as f64;
        let minute = f64::from(utc_hour) * 60.0 + elapsed_seconds / 60.0;
        let cosine = solar_elevation_cosine(
            latitude_rad,
            longitude_deg,
            utc_year,
            utc_day_of_year,
            minute,
        );
        if cosine > 0.0 {
            daylight_clock_mask[usize::from(sample >= samples / 2)] = true;
            sum.add(cosine);
            squared_sum.add(cosine * cosine);
        }
    }
    Quadrature {
        daylight_clock_mask,
        effective_cosine: if sum.total() > 0.0 {
            Some(squared_sum.total() / sum.total())
        } else {
            None
        },
    }
}

/// Neumaier compensated summation is the bounded binary64 counterpart to the
/// retained source's `math.fsum` reductions.
#[derive(Default)]
struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    fn add(&mut self, value: f64) {
        let next = self.sum + value;
        if self.sum.abs() >= value.abs() {
            self.correction += (self.sum - next) + value;
        } else {
            self.correction += (value - next) + self.sum;
        }
        self.sum = next;
    }

    fn total(&self) -> f64 {
        self.sum + self.correction
    }
}

fn solar_elevation_cosine(
    latitude_rad: f64,
    longitude_deg: f64,
    utc_year: i32,
    utc_day_of_year: u16,
    minute: f64,
) -> f64 {
    let days_in_year = if is_gregorian_leap_year(utc_year) {
        366.0
    } else {
        365.0
    };
    let day_zero_based = f64::from(utc_day_of_year - 1);
    let gamma =
        std::f64::consts::TAU / days_in_year * (day_zero_based + (minute / 60.0 - 12.0) / 24.0);
    let equation_of_time = 229.18
        * (0.000_075 + 0.001_868 * gamma.cos()
            - 0.032_077 * gamma.sin()
            - 0.014_615 * (2.0 * gamma).cos()
            - 0.040_849 * (2.0 * gamma).sin());
    let declination = 0.006_918 - 0.399_912 * gamma.cos() + 0.070_257 * gamma.sin()
        - 0.006_758 * (2.0 * gamma).cos()
        + 0.000_907 * (2.0 * gamma).sin()
        - 0.002_697 * (3.0 * gamma).cos()
        + 0.001_48 * (3.0 * gamma).sin();
    let hour_angle =
        ((minute + equation_of_time + 4.0 * (longitude_deg - 360.0)) / 4.0 - 180.0).to_radians();
    latitude_rad.sin() * declination.sin()
        + latitude_rad.cos() * declination.cos() * hour_angle.cos()
}

const fn is_gregorian_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::{
        COARSE_SAMPLES_PER_SECOND, FINE_SAMPLES_PER_SECOND, NativeGroundError, prepare, quadrature,
    };
    const LATITUDE: f64 = 43.068_584_402_488_334;
    const LONGITUDE: f64 = 243.241_106_655_292_16;

    #[test]
    fn retained_source_vector_at_may_sunrise() {
        let coarse = quadrature(
            LATITUDE,
            LONGITUDE,
            2024,
            122,
            12,
            COARSE_SAMPLES_PER_SECOND,
        );
        let fine = quadrature(LATITUDE, LONGITUDE, 2024, 122, 12, FINE_SAMPLES_PER_SECOND);
        assert_eq!(coarse.daylight_clock_mask, [false, true]);
        assert_eq!(fine.daylight_clock_mask, [false, true]);
        assert!(
            (coarse.effective_cosine.expect("coarse daylight") - 0.028_534_870_534_7).abs()
                <= 1.0e-12
        );
        assert!(
            (fine.effective_cosine.expect("fine daylight") - 0.028_534_871_106).abs() <= 1.0e-12
        );
        let geometry = prepare(LATITUDE, LONGITUDE, 2024, 122, 12, [1.0; 4])
            .expect("retained NOAA source vector is valid");
        assert_eq!(geometry.daylight_clock_mask(), [false, true]);
        assert!(
            (geometry.effective_cosine().expect("daylight") - 0.028_534_871_106).abs() <= 1.0e-12
        );
    }
    #[test]
    fn darkness_has_no_cosine_and_preserves_zero_energy() {
        let geometry =
            prepare(LATITUDE, LONGITUDE, 2024, 122, 4, [0.0; 4]).expect("dark zero forcing");
        assert_eq!(geometry.daylight_clock_mask(), [false, false]);
        assert_eq!(geometry.effective_cosine(), None);
        assert_eq!(geometry.clock_shortwave_w_m2(), [[0.0; 4]; 2]);
    }
    #[test]
    #[allow(
        clippy::float_cmp,
        clippy::manual_midpoint,
        reason = "The exact two-clock allocation test preserves the production arithmetic order."
    )]
    fn one_illuminated_clock_gets_twice_each_hourly_mean() {
        let hourly = [1.0, 2.0, 3.0, 4.0];
        let geometry =
            prepare(LATITUDE, LONGITUDE, 2024, 122, 12, hourly).expect("one illuminated clock");
        assert_eq!(
            geometry.clock_shortwave_w_m2(),
            [[0.0; 4], [2.0, 4.0, 6.0, 8.0]]
        );
        for band in 0..4 {
            assert_eq!(
                (geometry.clock_shortwave_w_m2()[0][band]
                    + geometry.clock_shortwave_w_m2()[1][band])
                    / 2.0,
                geometry.hourly_shortwave_w_m2()[band]
            );
        }
    }
    #[test]
    fn two_illuminated_clocks_preserve_each_hourly_mean() {
        let hourly = [1.0, 2.0, 3.0, 4.0];
        let geometry =
            prepare(LATITUDE, LONGITUDE, 2024, 122, 0, hourly).expect("two illuminated clocks");
        assert_eq!(geometry.daylight_clock_mask(), [true, true]);
        assert_eq!(geometry.clock_shortwave_w_m2(), [hourly, hourly]);
    }
    #[test]
    fn rejects_finite_shortwave_that_overflows_derived_clock_energy() {
        for hour in [0, 12] {
            assert_eq!(
                prepare(LATITUDE, LONGITUDE, 2024, 122, hour, [f64::MAX; 4]),
                Err(NativeGroundError::Numerical(
                    "radiation clock shortwave energy"
                ))
            );
        }
    }
    #[test]
    fn polar_darkness_rejects_positive_shortwave() {
        assert_eq!(
            prepare(90.0, 0.0, 2023, 355, 0, [1.0; 4]),
            Err(NativeGroundError::Invalid("shortwave without daylight"))
        );
    }
    #[test]
    fn century_and_leap_calendar_rules_are_enforced() {
        assert!(prepare(0.0, 0.0, 2000, 366, 0, [0.0; 4]).is_ok());
        assert_eq!(
            prepare(0.0, 0.0, 1900, 366, 0, [0.0; 4]),
            Err(NativeGroundError::Invalid("radiation UTC day of year"))
        );
    }
    #[test]
    fn rejects_invalid_site_utc_hour_and_nonfinite_shortwave() {
        for result in [
            prepare(-90.1, 0.0, 2024, 1, 0, [0.0; 4]),
            prepare(0.0, 360.0, 2024, 1, 0, [0.0; 4]),
            prepare(0.0, 0.0, 2024, 1, 24, [0.0; 4]),
            prepare(0.0, 0.0, 2024, 1, 0, [f64::NAN, 0.0, 0.0, 0.0]),
        ] {
            assert!(matches!(result, Err(NativeGroundError::Invalid(_))));
        }
    }
}
