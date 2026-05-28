#!/usr/bin/env bash
#
# Downloads the GeoNames "cities5000" dump (all cities with population >= 5000)
# and reduces it to the compact TSV that gets embedded into the binary.
#
# Output columns (tab-separated):
#   asciiname  country_code  latitude  longitude  population  timezone
#
# This only needs to be run when refreshing the bundled dataset; the resulting
# data/cities.tsv is committed so normal builds need no network access.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
DATA_DIR="$ROOT_DIR/data"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

URL="https://download.geonames.org/export/dump/cities5000.zip"

echo "Downloading $URL ..."
curl -fSL "$URL" -o "$TMP_DIR/cities5000.zip"

echo "Unzipping ..."
unzip -o "$TMP_DIR/cities5000.zip" -d "$TMP_DIR" >/dev/null

mkdir -p "$DATA_DIR"

# GeoNames columns (0-based): 2=asciiname 8=country_code 4=lat 5=lon 14=population 17=timezone
# Skip rows missing a timezone (column 18 in 1-based awk) so downstream parsing is simple.
echo "Reducing -> $DATA_DIR/cities.tsv ..."
awk -F '\t' 'BEGIN{OFS="\t"} $18 != "" && $3 != "" { print $3, $9, $5, $6, $15, $18 }' \
    "$TMP_DIR/cities5000.txt" > "$DATA_DIR/cities.tsv"

ROWS="$(wc -l < "$DATA_DIR/cities.tsv" | tr -d ' ')"
BYTES="$(wc -c < "$DATA_DIR/cities.tsv" | tr -d ' ')"
echo "Done: $ROWS cities, $BYTES bytes."
