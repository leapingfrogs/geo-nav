//! Heading and pitch calculation for aircraft/vehicle orientation.
//!
//! Uses the Haversine formula for bearing calculation between two points.

/// Calculate bearing (true heading) from one point to another.
///
/// Uses the Haversine initial bearing formula:
/// ```text
/// th = atan2(sin(dlon)*cos(lat2), cos(lat1)*sin(lat2) - sin(lat1)*cos(lat2)*cos(dlon))
/// ```
///
/// # Arguments
/// - `lat1`, `lon1`: Starting point in degrees
/// - `lat2`, `lon2`: Ending point in degrees
///
/// # Returns
/// Bearing in degrees (0-360), where 0 = North, 90 = East, etc.
#[must_use]
pub fn calculate_bearing(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f32 {
    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();
    let delta_lon = (lon2 - lon1).to_radians();

    let x = delta_lon.sin() * lat2_rad.cos();
    let y = lat1_rad.cos() * lat2_rad.sin() - lat1_rad.sin() * lat2_rad.cos() * delta_lon.cos();

    let bearing_rad = x.atan2(y);
    let bearing_deg = bearing_rad.to_degrees();

    // Normalize to 0-360
    ((bearing_deg + 360.0) % 360.0) as f32
}

/// Convert grade percentage to pitch angle in degrees.
///
/// Uses: pitch = arctan(grade / 100)
///
/// # Arguments
/// - `grade_percent`: Grade as a percentage (e.g., 10.0 for 10% grade)
///
/// # Returns
/// Pitch angle in degrees (positive = nose up, negative = nose down)
///
/// # Examples
/// - 0% grade -> 0 degrees pitch
/// - 10% grade -> ~5.7 degrees pitch
/// - -10% grade -> ~-5.7 degrees pitch
/// - 100% grade -> 45 degrees pitch
#[must_use]
pub fn grade_to_pitch(grade_percent: f32) -> f32 {
    (grade_percent / 100.0).atan().to_degrees()
}

/// Linearly interpolate between two angles, taking the shortest path.
///
/// Handles the 360/0 degree wraparound correctly (e.g., 350 -> 10 goes through 0).
///
/// # Arguments
/// - `from`: Starting angle in degrees (0-360)
/// - `to`: Target angle in degrees (0-360)
/// - `t`: Interpolation factor (0.0 = from, 1.0 = to)
///
/// # Returns
/// Interpolated angle in degrees (0-360)
#[must_use]
pub fn lerp_angle(from: f32, to: f32, t: f32) -> f32 {
    let mut diff = to - from;
    // Normalize to [-180, 180] for shortest path
    while diff > 180.0 {
        diff -= 360.0;
    }
    while diff < -180.0 {
        diff += 360.0;
    }
    // Interpolate and normalize to [0, 360)
    ((from + diff * t) % 360.0 + 360.0) % 360.0
}

/// Calculate the angular distance between two angles (always positive, shortest path).
///
/// # Arguments
/// - `from`: First angle in degrees
/// - `to`: Second angle in degrees
///
/// # Returns
/// Angular distance in degrees (0-180)
#[must_use]
pub fn angular_distance(from: f32, to: f32) -> f32 {
    let mut diff = (to - from).abs();
    if diff > 180.0 {
        diff = 360.0 - diff;
    }
    diff
}

/// Interpolate heading toward target with rate limiting.
///
/// Smoothly transitions from the current heading to the target heading,
/// respecting a maximum angular velocity to prevent jarring changes.
///
/// # Arguments
/// - `current`: Current heading in degrees (0-360)
/// - `target`: Target heading in degrees (0-360)
/// - `max_rate_deg_per_sec`: Maximum rotation rate in degrees per second
/// - `dt_secs`: Time delta in seconds
///
/// # Returns
/// New heading in degrees (0-360), moved toward target but respecting rate limit
#[must_use]
pub fn interpolate_heading(
    current: f32,
    target: f32,
    max_rate_deg_per_sec: f32,
    dt_secs: f32,
) -> f32 {
    let distance = angular_distance(current, target);
    let max_change = max_rate_deg_per_sec * dt_secs;

    if distance <= max_change {
        // Can reach target within rate limit
        target
    } else {
        // Rate-limited interpolation
        let t = max_change / distance;
        lerp_angle(current, target, t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- Bearing tests --

    #[test]
    fn test_bearing_north() {
        let bearing = calculate_bearing(51.0, 0.0, 52.0, 0.0);
        assert!((bearing - 0.0).abs() < 1.0, "Expected ~0, got {bearing}");
    }

    #[test]
    fn test_bearing_south() {
        let bearing = calculate_bearing(52.0, 0.0, 51.0, 0.0);
        assert!(
            (bearing - 180.0).abs() < 1.0,
            "Expected ~180, got {bearing}"
        );
    }

    #[test]
    fn test_bearing_east() {
        let bearing = calculate_bearing(0.0, 0.0, 0.0, 1.0);
        assert!((bearing - 90.0).abs() < 1.0, "Expected ~90, got {bearing}");
    }

    #[test]
    fn test_bearing_west() {
        let bearing = calculate_bearing(0.0, 0.0, 0.0, -1.0);
        assert!(
            (bearing - 270.0).abs() < 1.0,
            "Expected ~270, got {bearing}"
        );
    }

    #[test]
    fn test_bearing_northeast() {
        let bearing = calculate_bearing(51.0, 0.0, 52.0, 1.0);
        assert!(
            bearing > 0.0 && bearing < 90.0,
            "Expected NE quadrant, got {bearing}"
        );
    }

    #[test]
    fn test_bearing_london_to_paris() {
        let bearing = calculate_bearing(51.5074, -0.1278, 48.8566, 2.3522);
        assert!(
            (bearing - 148.0).abs() < 5.0,
            "Expected ~148, got {bearing}"
        );
    }

    // -- Grade to pitch tests --

    #[test]
    fn test_grade_to_pitch_zero() {
        let pitch = grade_to_pitch(0.0);
        assert!(pitch.abs() < 0.001, "Expected 0, got {pitch}");
    }

    #[test]
    fn test_grade_to_pitch_10_percent() {
        let pitch = grade_to_pitch(10.0);
        assert!((pitch - 5.71).abs() < 0.1, "Expected ~5.71, got {pitch}");
    }

    #[test]
    fn test_grade_to_pitch_negative() {
        let pitch = grade_to_pitch(-10.0);
        assert!(
            (pitch - (-5.71)).abs() < 0.1,
            "Expected ~-5.71, got {pitch}"
        );
    }

    #[test]
    fn test_grade_to_pitch_100_percent() {
        let pitch = grade_to_pitch(100.0);
        assert!((pitch - 45.0).abs() < 0.1, "Expected 45, got {pitch}");
    }

    // -- lerp_angle tests --

    #[test]
    fn test_lerp_angle_same() {
        let result = lerp_angle(90.0, 90.0, 0.5);
        assert!((result - 90.0).abs() < 0.01, "Expected 90, got {result}");
    }

    #[test]
    fn test_lerp_angle_simple() {
        let result = lerp_angle(0.0, 90.0, 0.5);
        assert!((result - 45.0).abs() < 0.01, "Expected 45, got {result}");
    }

    #[test]
    fn test_lerp_angle_wraparound_positive() {
        let result = lerp_angle(350.0, 10.0, 0.5);
        assert!((result - 0.0).abs() < 0.01, "Expected 0, got {result}");
    }

    #[test]
    fn test_lerp_angle_wraparound_negative() {
        let result = lerp_angle(10.0, 350.0, 0.5);
        assert!((result - 0.0).abs() < 0.01, "Expected 0, got {result}");
    }

    #[test]
    fn test_lerp_angle_t_zero() {
        let result = lerp_angle(45.0, 135.0, 0.0);
        assert!((result - 45.0).abs() < 0.01, "Expected 45, got {result}");
    }

    #[test]
    fn test_lerp_angle_t_one() {
        let result = lerp_angle(45.0, 135.0, 1.0);
        assert!((result - 135.0).abs() < 0.01, "Expected 135, got {result}");
    }

    // -- angular_distance tests --

    #[test]
    fn test_angular_distance_same() {
        let result = angular_distance(90.0, 90.0);
        assert!(result.abs() < 0.01, "Expected 0, got {result}");
    }

    #[test]
    fn test_angular_distance_simple() {
        let result = angular_distance(0.0, 90.0);
        assert!((result - 90.0).abs() < 0.01, "Expected 90, got {result}");
    }

    #[test]
    fn test_angular_distance_symmetric() {
        let d1 = angular_distance(45.0, 135.0);
        let d2 = angular_distance(135.0, 45.0);
        assert!((d1 - d2).abs() < 0.01, "Should be symmetric");
    }

    #[test]
    fn test_angular_distance_wraparound() {
        let result = angular_distance(350.0, 10.0);
        assert!((result - 20.0).abs() < 0.01, "Expected 20, got {result}");
    }

    #[test]
    fn test_angular_distance_opposite() {
        let result = angular_distance(0.0, 180.0);
        assert!((result - 180.0).abs() < 0.01, "Expected 180, got {result}");
    }

    // -- interpolate_heading tests --

    #[test]
    fn test_interpolate_heading_within_rate() {
        let result = interpolate_heading(0.0, 5.0, 90.0, 0.1);
        assert!((result - 5.0).abs() < 0.01, "Expected 5, got {result}");
    }

    #[test]
    fn test_interpolate_heading_rate_limited() {
        let result = interpolate_heading(0.0, 90.0, 90.0, 1.0 / 60.0);
        assert!((result - 1.5).abs() < 0.1, "Expected ~1.5, got {result}");
    }

    #[test]
    fn test_interpolate_heading_wraparound_rate_limited() {
        let result = interpolate_heading(350.0, 10.0, 90.0, 0.1);
        assert!((result - 359.0).abs() < 0.5, "Expected ~359, got {result}");
    }

    #[test]
    fn test_interpolate_heading_already_at_target() {
        let result = interpolate_heading(45.0, 45.0, 90.0, 0.1);
        assert!((result - 45.0).abs() < 0.01, "Expected 45, got {result}");
    }

    #[test]
    fn test_interpolate_heading_60hz_rate() {
        let dt = 1.0 / 60.0;
        let max_change = 90.0 * dt;

        let result = interpolate_heading(0.0, 99.0, 90.0, dt);
        let change = angular_distance(0.0, result);
        assert!(
            change <= max_change + 0.01,
            "Change {change} exceeded rate limit {max_change}"
        );
    }
}
