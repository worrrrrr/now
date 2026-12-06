# GeoNames data

`cities15000.txt.gz` is the GeoNames `cities15000` dump, gzip-compressed.

- Source: https://download.geonames.org/export/dump/cities15000.zip
- Downloaded: 2026-12-07
- License: Creative Commons Attribution 4.0 (CC BY 4.0)
- Attribution: GeoNames, https://www.geonames.org/
- Records: 34,267 places with population above 15,000 or capitals.

Refresh with `scripts/fetch-geo-data.ps1`. The loader reads this file at first
use; no network call happens at runtime.
