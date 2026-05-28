//! Lookup over the embedded GeoNames city dataset.
//!
//! The dataset (`data/cities.tsv`) is reduced from GeoNames `cities5000` by
//! `scripts/build_dataset.sh` and baked into the binary with `include_str!`, so
//! lookups need no network or filesystem access at runtime.

use std::sync::OnceLock;

/// Tab-separated rows: name, country, lat, lon, population, timezone.
const RAW: &str = include_str!("../data/cities.tsv");

#[derive(Clone)]
pub struct City {
    pub name: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    pub population: u64,
    pub tz: String,
}

/// Parse the embedded dataset once, on first use.
fn cities() -> &'static Vec<City> {
    static CITIES: OnceLock<Vec<City>> = OnceLock::new();
    CITIES.get_or_init(|| {
        RAW.lines()
            .filter_map(|line| {
                let mut f = line.split('\t');
                let name = f.next()?.to_string();
                let country = f.next()?.to_string();
                let lat = f.next()?.parse().ok()?;
                let lon = f.next()?.parse().ok()?;
                let population = f.next()?.parse().unwrap_or(0);
                let tz = f.next()?.to_string();
                Some(City { name, country, lat, lon, population, tz })
            })
            .collect()
    })
}

/// Split a raw argument like `"Paris, US"` into `("Paris", Some("US"))`.
/// With no comma, the country filter is `None`.
pub fn split_query(input: &str) -> (String, Option<String>) {
    if let Some((city, country)) = input.rsplit_once(',') {
        let country = country.trim();
        if !country.is_empty() {
            return (city.trim().to_string(), Some(country.to_uppercase()));
        }
    }
    (input.trim().to_string(), None)
}

/// Find the best match for a city name: case-insensitive, optionally filtered by
/// country code, breaking ties by highest population.
///
/// An exact name match is preferred. Failing that, we fall back to names that
/// begin with the query followed by a space, so "New York" still resolves to
/// "New York City".
pub fn find(name: &str, country: Option<&str>) -> Option<City> {
    let name_lc = name.to_lowercase();
    let country_uc = country.map(str::to_uppercase);
    let in_country = |c: &&City| country_uc.as_deref().map_or(true, |cc| c.country == cc);

    let prefix = format!("{name_lc} ");
    let best = |matches: bool| {
        cities()
            .iter()
            .filter(in_country)
            .filter(|c| {
                let n = c.name.to_lowercase();
                if matches { n == name_lc } else { n.starts_with(&prefix) }
            })
            .max_by_key(|c| c.population)
            .cloned()
    };

    best(true).or_else(|| best(false))
}
