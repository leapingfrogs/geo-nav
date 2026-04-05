#![allow(clippy::cast_possible_truncation, clippy::float_cmp)]
//! Geographic primitives and math for route-based navigation.
//!
//! A dependency-free library providing the building blocks for working with
//! routes made of WGS84 lat/lon points:
//!
//! - [`GeoPoint`]: a lat/lon/elevation point with range-checked construction
//! - [`haversine_distance`]: great-circle distance between two points in metres
//! - [`calculate_distances`]: cumulative distance along a polyline
//! - [`RouteType`] + [`detect_route_type`]: classify loops vs point-to-point
//! - [`calculate_bearing`]: initial bearing (true heading) between two points
//! - [`grade_to_pitch`]: convert a road gradient percentage to a pitch angle
//! - [`lerp_angle`] / [`angular_distance`] / [`interpolate_heading`]: angle
//!   arithmetic that handles the 360°/0° wrap and supports rate-limited
//!   heading smoothing
//!
//! The crate is pure: no I/O, no allocations beyond `calculate_distances`,
//! and zero dependencies (not even `std::collections`).

mod heading;
mod point;

pub use heading::{
    angular_distance, calculate_bearing, grade_to_pitch, interpolate_heading, lerp_angle,
};
pub use point::{
    CIRCULAR_THRESHOLD_M, GeoError, GeoPoint, PointWithDistance, calculate_distances,
    detect_route_type, haversine_distance, points_within_distance,
};

/// Type of route based on start/end proximity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteType {
    /// Route forms a loop (start and end within 50m)
    Circular,
    /// Route does not loop back to start
    Linear,
}
