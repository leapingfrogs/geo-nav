# geo-nav

[![Crates.io](https://img.shields.io/crates/v/geo-nav.svg)](https://crates.io/crates/geo-nav)
[![Docs.rs](https://docs.rs/geo-nav/badge.svg)](https://docs.rs/geo-nav)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Dependency-free geographic primitives and math for working with GPS routes.

This crate gives you the small, sharp tools you need to process a sequence of
WGS84 lat/lon points — measuring distance along a route, telling a loop from a
point-to-point, computing bearings, and smoothing a heading as a vehicle or
camera moves along a polyline. It has **no dependencies** (not even any
optional ones) and is a single build unit.

## Features

- `GeoPoint` — a range-checked lat/lon/elevation point
- `haversine_distance` — great-circle distance in metres
- `calculate_distances` — cumulative distance along a polyline
- `detect_route_type` — classify a route as circular or linear from its endpoints
- `calculate_bearing` — initial true bearing from one point to another
- `grade_to_pitch` — convert a road gradient percentage to a pitch angle
- `lerp_angle`, `angular_distance`, `interpolate_heading` — angle arithmetic
  that handles the 360°/0° wraparound, including rate-limited heading
  interpolation for smooth camera/vehicle orientation

## Example

```rust
use geo_nav::{
    GeoPoint, calculate_distances, detect_route_type, calculate_bearing,
    interpolate_heading,
};

// A tiny three-point route.
let points = vec![
    GeoPoint::new_unchecked(51.5074, -0.1278, None), // London
    GeoPoint::new_unchecked(50.9097, 1.4044,  None), // Dover
    GeoPoint::new_unchecked(48.8566, 2.3522,  None), // Paris
];

let with_distance = calculate_distances(&points);
let total_m = with_distance.last().unwrap().distance;
println!("Total length: {:.1} km", total_m / 1000.0);

// Is this a loop?
let kind = detect_route_type(&points[0], points.last().unwrap());
println!("Route type: {:?}", kind);

// Initial bearing London -> Dover.
let bearing = calculate_bearing(
    points[0].lat, points[0].lon,
    points[1].lat, points[1].lon,
);
println!("Heading out of London: {bearing:.1}°");

// Smoothly rotate a camera toward that bearing at up to 90°/sec.
let current = 0.0_f32;
let next = interpolate_heading(current, bearing, 90.0, 1.0 / 60.0);
println!("Next camera heading: {next:.2}°");
```

## Design notes

- All angle functions normalise to `[0, 360)` and take the short way around.
- `haversine_distance` uses a mean Earth radius of 6 371 000 m; it is accurate
  to about 0.5% over most of the globe and is the right choice for route
  lengths up to a few thousand kilometres. If you need millimetre-level
  accuracy over long distances, use a Vincenty or Karney implementation (e.g.
  the [`geographiclib-rs`](https://crates.io/crates/geographiclib-rs) crate)
  instead.
- `GeoPoint::new` validates latitude to `[-90, 90]` and longitude to
  `[-180, 180]`. If you already have trusted inputs, `GeoPoint::new_unchecked`
  skips the range check.
- There is no `serde` feature — the types are small enough that consumers who
  need serialisation typically wrap them in their own newtype.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
