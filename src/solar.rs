//! Offline sunrise/sunset computation and conversion to a city's local timezone.

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use sunrise::{Coordinates, SolarDay, SolarEvent};

pub enum SunTimes {
    /// A normal day with both a sunrise and a sunset.
    Times { sunrise: DateTime<Tz>, sunset: DateTime<Tz> },
    /// The sun stays above the horizon all day (midnight sun).
    PolarDay,
    /// The sun stays below the horizon all day.
    PolarNight,
}

/// The current date in the given timezone, so "today" matches the city rather
/// than the machine running the program.
pub fn today_in(tz: Tz) -> NaiveDate {
    Utc::now().with_timezone(&tz).date_naive()
}

/// Compute sunrise/sunset for a location and date, returned in the city's tz.
pub fn compute(lat: f64, lon: f64, date: NaiveDate, tz: Tz) -> SunTimes {
    // Coordinates from our dataset are always valid; fall back gracefully anyway.
    let Some(coord) = Coordinates::new(lat, lon) else {
        return classify_polar(lat, date);
    };
    let day = SolarDay::new(coord, date);
    match (day.event_time(SolarEvent::Sunrise), day.event_time(SolarEvent::Sunset)) {
        (Some(sunrise), Some(sunset)) => SunTimes::Times {
            sunrise: sunrise.with_timezone(&tz),
            sunset: sunset.with_timezone(&tz),
        },
        // No sunrise/sunset crossing means the sun is either up or down all day.
        _ => classify_polar(lat, date),
    }
}

/// Decide polar day vs polar night from latitude and the sun's declination.
///
/// Using culmination altitudes for an observer at latitude `phi` and solar
/// declination `decl`:
///   * upper transit altitude = 90 - |phi - decl|
///   * lower transit altitude = |phi + decl| - 90
/// The sun never sets when the lower transit stays above the horizon, and never
/// rises when the upper transit stays below it.
fn classify_polar(lat: f64, date: NaiveDate) -> SunTimes {
    let decl = solar_declination(date);
    if (lat + decl).abs() >= 90.0 {
        SunTimes::PolarDay
    } else if (lat - decl).abs() >= 90.0 {
        SunTimes::PolarNight
    } else if (lat >= 0.0) == (decl >= 0.0) {
        // Same-sign latitude and declination → local summer → sun up.
        SunTimes::PolarDay
    } else {
        SunTimes::PolarNight
    }
}

/// Approximate solar declination in degrees for the given date.
fn solar_declination(date: NaiveDate) -> f64 {
    let doy = date.ordinal() as f64;
    -23.44 * (2.0 * std::f64::consts::PI * (doy + 10.0) / 365.0).cos()
}
