//! Geographic point types and distance calculations.

use crate::RouteType;

/// Threshold in meters for considering a route circular (start ≈ end)
pub const CIRCULAR_THRESHOLD_M: f32 = 50.0;

/// Earth's radius in meters for haversine calculation
const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Errors from geographic point operations
#[derive(Debug)]
pub enum GeoError {
    /// Coordinates outside valid ranges
    InvalidCoordinates { lat: f64, lon: f64 },
}

impl std::fmt::Display for GeoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCoordinates { lat, lon } => {
                write!(f, "Invalid coordinates: lat={lat}, lon={lon}")
            }
        }
    }
}

impl std::error::Error for GeoError {}

/// A geographic point with optional elevation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    /// Latitude in degrees [-90, 90]
    pub lat: f64,
    /// Longitude in degrees [-180, 180]
    pub lon: f64,
    /// Elevation in meters (optional, may come from DEM)
    pub elevation: Option<f32>,
}

impl GeoPoint {
    /// Create a new `GeoPoint` with validation.
    ///
    /// # Errors
    /// Returns an error if lat or lon are out of range.
    pub fn new(lat: f64, lon: f64, elevation: Option<f32>) -> Result<Self, GeoError> {
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(GeoError::InvalidCoordinates { lat, lon });
        }
        Ok(Self {
            lat,
            lon,
            elevation,
        })
    }

    /// Create a `GeoPoint` without validation (for use with known-good data)
    #[must_use]
    pub fn new_unchecked(lat: f64, lon: f64, elevation: Option<f32>) -> Self {
        Self {
            lat,
            lon,
            elevation,
        }
    }
}

/// A `GeoPoint` with its cumulative distance along a route
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointWithDistance {
    pub point: GeoPoint,
    /// Cumulative distance in meters from route start
    pub distance: f32,
}

/// Calculate the distance between two geographic points using the Haversine formula
/// Returns distance in meters
#[must_use]
pub fn haversine_distance(p1: &GeoPoint, p2: &GeoPoint) -> f32 {
    let lat1 = p1.lat.to_radians();
    let lat2 = p2.lat.to_radians();
    let delta_lat = (p2.lat - p1.lat).to_radians();
    let delta_lon = (p2.lon - p1.lon).to_radians();

    let a =
        (delta_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().asin();

    (EARTH_RADIUS_M * c) as f32
}

/// Check if two points are within a threshold distance
#[must_use]
pub fn points_within_distance(p1: &GeoPoint, p2: &GeoPoint, threshold_m: f32) -> bool {
    haversine_distance(p1, p2) <= threshold_m
}

/// Determine if a route is circular based on start/end proximity
#[must_use]
pub fn detect_route_type(first: &GeoPoint, last: &GeoPoint) -> RouteType {
    if points_within_distance(first, last, CIRCULAR_THRESHOLD_M) {
        RouteType::Circular
    } else {
        RouteType::Linear
    }
}

/// Calculate cumulative distances for a sequence of points
#[must_use]
pub fn calculate_distances(points: &[GeoPoint]) -> Vec<PointWithDistance> {
    if points.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::with_capacity(points.len());
    let mut cumulative_distance = 0.0f32;

    result.push(PointWithDistance {
        point: points[0],
        distance: 0.0,
    });

    for i in 1..points.len() {
        cumulative_distance += haversine_distance(&points[i - 1], &points[i]);
        result.push(PointWithDistance {
            point: points[i],
            distance: cumulative_distance,
        });
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geopoint_valid_coordinates() {
        let point = GeoPoint::new(51.5074, -0.1278, Some(10.0));
        assert!(point.is_ok());
        let p = point.unwrap();
        assert_eq!(p.lat, 51.5074);
        assert_eq!(p.lon, -0.1278);
        assert_eq!(p.elevation, Some(10.0));
    }

    #[test]
    fn test_geopoint_boundary_coordinates() {
        // North pole
        assert!(GeoPoint::new(90.0, 0.0, None).is_ok());
        // South pole
        assert!(GeoPoint::new(-90.0, 0.0, None).is_ok());
        // Date line
        assert!(GeoPoint::new(0.0, 180.0, None).is_ok());
        assert!(GeoPoint::new(0.0, -180.0, None).is_ok());
    }

    #[test]
    fn test_geopoint_invalid_latitude() {
        let result = GeoPoint::new(91.0, 0.0, None);
        assert!(matches!(result, Err(GeoError::InvalidCoordinates { .. })));

        let result = GeoPoint::new(-91.0, 0.0, None);
        assert!(matches!(result, Err(GeoError::InvalidCoordinates { .. })));
    }

    #[test]
    fn test_geopoint_invalid_longitude() {
        let result = GeoPoint::new(0.0, 181.0, None);
        assert!(matches!(result, Err(GeoError::InvalidCoordinates { .. })));

        let result = GeoPoint::new(0.0, -181.0, None);
        assert!(matches!(result, Err(GeoError::InvalidCoordinates { .. })));
    }

    #[test]
    fn test_haversine_same_point() {
        let p = GeoPoint::new_unchecked(51.5074, -0.1278, None);
        assert_eq!(haversine_distance(&p, &p), 0.0);
    }

    #[test]
    fn test_haversine_known_distance() {
        // London to Paris is approximately 344 km
        let london = GeoPoint::new_unchecked(51.5074, -0.1278, None);
        let paris = GeoPoint::new_unchecked(48.8566, 2.3522, None);
        let distance = haversine_distance(&london, &paris);
        // Allow 1% tolerance
        assert!((distance - 343_000.0).abs() < 5000.0);
    }

    #[test]
    fn test_haversine_short_distance() {
        // Two points ~111m apart (0.001 degree latitude at equator)
        let p1 = GeoPoint::new_unchecked(0.0, 0.0, None);
        let p2 = GeoPoint::new_unchecked(0.001, 0.0, None);
        let distance = haversine_distance(&p1, &p2);
        // 0.001 degrees latitude ~ 111 meters
        assert!((distance - 111.0).abs() < 1.0);
    }

    #[test]
    fn test_haversine_across_antimeridian() {
        // Points across the 180 meridian
        let p1 = GeoPoint::new_unchecked(0.0, 179.5, None);
        let p2 = GeoPoint::new_unchecked(0.0, -179.5, None);
        let distance = haversine_distance(&p1, &p2);
        // Should be about 1 degree of longitude at equator ~ 111 km
        assert!((distance - 111_000.0).abs() < 5000.0);
    }

    #[test]
    fn test_points_within_distance() {
        let p1 = GeoPoint::new_unchecked(0.0, 0.0, None);
        let p2 = GeoPoint::new_unchecked(0.0004, 0.0, None); // ~44m apart

        assert!(points_within_distance(&p1, &p2, 50.0));
        assert!(!points_within_distance(&p1, &p2, 40.0));
    }

    #[test]
    fn test_detect_route_type_circular() {
        let start = GeoPoint::new_unchecked(51.5074, -0.1278, None);
        // End point ~40m away
        let end = GeoPoint::new_unchecked(51.5077, -0.1278, None);
        assert_eq!(detect_route_type(&start, &end), RouteType::Circular);
    }

    #[test]
    fn test_detect_route_type_linear() {
        let start = GeoPoint::new_unchecked(51.5074, -0.1278, None);
        // End point ~100m away
        let end = GeoPoint::new_unchecked(51.5083, -0.1278, None);
        assert_eq!(detect_route_type(&start, &end), RouteType::Linear);
    }

    #[test]
    fn test_calculate_distances_empty() {
        let points: Vec<GeoPoint> = vec![];
        let result = calculate_distances(&points);
        assert!(result.is_empty());
    }

    #[test]
    fn test_calculate_distances_single() {
        let points = vec![GeoPoint::new_unchecked(0.0, 0.0, Some(100.0))];
        let result = calculate_distances(&points);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].distance, 0.0);
    }

    #[test]
    fn test_calculate_distances_multiple() {
        let points = vec![
            GeoPoint::new_unchecked(0.0, 0.0, None),
            GeoPoint::new_unchecked(0.001, 0.0, None), // ~111m
            GeoPoint::new_unchecked(0.002, 0.0, None), // ~222m total
        ];
        let result = calculate_distances(&points);

        assert_eq!(result.len(), 3);
        assert_eq!(result[0].distance, 0.0);
        assert!((result[1].distance - 111.0).abs() < 1.0);
        assert!((result[2].distance - 222.0).abs() < 2.0);
    }
}
