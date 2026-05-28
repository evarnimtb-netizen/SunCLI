//! suncli — show a city's sunrise and sunset times, computed entirely offline.

mod cities;
mod solar;

use chrono::NaiveDate;
use chrono_tz::Tz;
use clap::Parser;
use std::process::ExitCode;

/// Show the sunrise and sunset times for a city (computed offline).
#[derive(Parser)]
#[command(name = "suncli", version, about)]
struct Args {
    /// City name. Add a country code to disambiguate, e.g. "Paris, US".
    /// Multi-word names work with or without quotes: New York / "New York".
    #[arg(required = true, num_args = 1.., value_name = "CITY")]
    city: Vec<String>,

    /// Date as YYYY-MM-DD. Defaults to today in the city's timezone.
    #[arg(long, value_name = "YYYY-MM-DD")]
    date: Option<NaiveDate>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let raw = args.city.join(" ");
    let (name, country) = cities::split_query(&raw);

    let Some(city) = cities::find(&name, country.as_deref()) else {
        match &country {
            Some(cc) => eprintln!("No city named \"{name}\" found in country {cc}."),
            None => eprintln!("No city named \"{name}\" found."),
        }
        eprintln!("Tip: add a country code to disambiguate, e.g. \"{name}, US\".");
        return ExitCode::FAILURE;
    };

    let Ok(tz) = city.tz.parse::<Tz>() else {
        eprintln!("Unknown timezone \"{}\" for {}.", city.tz, city.name);
        return ExitCode::FAILURE;
    };

    let date = args.date.unwrap_or_else(|| solar::today_in(tz));

    println!(
        "{}, {}  ({:.4}, {:.4})  ·  {}",
        city.name, city.country, city.lat, city.lon, city.tz
    );
    println!("{}", date.format("%A, %-d %B %Y"));

    match solar::compute(city.lat, city.lon, date, tz) {
        solar::SunTimes::Times { sunrise, sunset } => {
            println!("  Sunrise  {}", sunrise.format("%H:%M %Z"));
            println!("  Sunset   {}", sunset.format("%H:%M %Z"));
        }
        solar::SunTimes::PolarDay => {
            println!("  The sun does not set today (polar day).");
        }
        solar::SunTimes::PolarNight => {
            println!("  The sun does not rise today (polar night).");
        }
    }

    ExitCode::SUCCESS
}
