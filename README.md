# suncli

A small command-line tool that prints the **sunrise and sunset times for a city**,
computed entirely offline and shown in the city's own local timezone.

## How it works

- City coordinates and IANA timezones come from a reduced [GeoNames `cities5000`](https://download.geonames.org/export/dump/)
  dataset (~69k cities, population ≥ 5000) embedded directly in the binary
  (`data/cities.tsv` via `include_str!`).
- Sunrise/sunset are computed locally with the [`sunrise`](https://crates.io/crates/sunrise) crate.
- Times are converted to the city's timezone with [`chrono-tz`](https://crates.io/crates/chrono-tz).

No network access is needed at runtime.

## Usage

```sh
cargo run -- London
cargo run -- "New York"          # quotes optional for multi-word names
cargo run -- Tokyo

# Disambiguate same-named cities with a country code (highest population wins by default):
cargo run -- "Paris, US"         # Paris, Texas — vs. plain "Paris" → Paris, France

# Pick a specific date (defaults to today in the city's timezone):
cargo run -- Sydney --date 2026-12-21
```

Example output:

```
Paris, FR  (48.8534, 2.3488)  ·  Europe/Paris
Thursday, 28 May 2026
  Sunrise  05:55 CEST
  Sunset   21:41 CEST
```

High-latitude cities are handled too: during polar day/night the tool reports that
the sun does not set / does not rise.

## Refreshing the city dataset

The dataset is committed, so builds need no network. To regenerate it:

```sh
./scripts/build_dataset.sh
```

This downloads the latest GeoNames `cities5000` dump and rewrites `data/cities.tsv`.
