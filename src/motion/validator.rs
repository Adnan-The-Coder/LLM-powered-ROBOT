/// Motion validation: checks if commands are feasible
use crate::parser::command::RobotCommand;
use crate::robot::config::RobotConfig;
use crate::utils::types::{ValidationResult, RobotError};

/// Validate if a command is physically feasible
pub fn validate_motion(command: &RobotCommand, config: &RobotConfig) -> ValidationResult {
    // Check distance
    if command.distance_meters <= 0.0 {
        return ValidationResult {
            is_feasible: false,
            reason: "Distance must be positive".to_string(),
            suggested_duration_s: None,
        };
    }

    // If duration is specified, validate feasibility
    if let Some(duration_s) = command.duration_seconds {
        if duration_s <= 0.0 {
            return ValidationResult {
                is_feasible: false,
                reason: "Duration must be positive".to_string(),
                suggested_duration_s: None,
            };
        }

        let required_velocity = command.distance_meters / duration_s;
        let max_velocity = config.max_velocity_mps();

        if required_velocity > max_velocity {
            let min_duration = config.min_duration_for_distance(command.distance_meters);

            return ValidationResult {
                is_feasible: false,
                reason: format!(
                    "Cannot achieve {:.3} m/s (max: {:.3} m/s). Minimum time for {:.1}m: {:.2}s",
                    required_velocity, max_velocity, command.distance_meters, min_duration
                ),
                suggested_duration_s: Some(min_duration),
            };
        }

        ValidationResult {
            is_feasible: true,
            reason: "Command is feasible".to_string(),
            suggested_duration_s: None,
        }
    } else {
        // No specific duration: check against default speed
        let max_velocity = config.max_velocity_mps();
        let min_duration = config.min_duration_for_distance(command.distance_meters);

        ValidationResult {
            is_feasible: true,
            reason: format!(
                "Command feasible. Distance: {:.1}m, Min time needed: {:.2}s at max speed {:.3} m/s",
                command.distance_meters, min_duration, max_velocity
            ),
            suggested_duration_s: Some(min_duration),
        }
    }
}

/// Get detailed motion feasibility analysis
pub fn analyze_motion(command: &RobotCommand, config: &RobotConfig) -> String {
    let mut analysis = String::new();

    analysis.push_str(&format!(
        "=== Motion Analysis ===\n"
    ));
    analysis.push_str(&format!(
        "Distance: {:.2}m\n",
        command.distance_meters
    ));

    if let Some(duration) = command.duration_seconds {
        analysis.push_str(&format!("Duration: {:.2}s\n", duration));

        let required_velocity = command.distance_meters / duration;
        analysis.push_str(&format!("Required velocity: {:.3} m/s\n", required_velocity));
    }

    let max_velocity = config.max_velocity_mps();
    analysis.push_str(&format!("Max velocity available: {:.3} m/s\n", max_velocity));

    let min_time = config.min_duration_for_distance(command.distance_meters);
    analysis.push_str(&format!(
        "Minimum time to travel {:.1}m: {:.2}s\n",
        command.distance_meters, min_time
    ));

    let max_rpm = config
        .motors
        .iter()
        .map(|m| m.max_rpm)
        .fold(f32::INFINITY, f32::min);
    analysis.push_str(&format!(
        "Motor specs: {} motors, max {} RPM each\n",
        config.motors.len(),
        max_rpm
    ));

    analysis
}

/// Compute optimal duration for a distance given constraints
pub fn compute_optimal_duration(
    distance_m: f32,
    config: &RobotConfig,
) -> Result<f32, RobotError> {
    if distance_m <= 0.0 {
        return Err(RobotError::ValidationError(
            "Distance must be positive".to_string(),
        ));
    }

    Ok(config.min_duration_for_distance(distance_m))
}

/// Compute maximum distance achievable in a given time
pub fn max_distance_in_time(duration_s: f32, config: &RobotConfig) -> Result<f32, RobotError> {
    if duration_s <= 0.0 {
        return Err(RobotError::ValidationError(
            "Duration must be positive".to_string(),
        ));
    }

    Ok(config.max_velocity_mps() * duration_s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_feasible_command() {
        let config = RobotConfig::default();
        let mut cmd = RobotCommand {
            action: "move".to_string(),
            direction: "forward".to_string(),
            distance_meters: 2.0,
            duration_seconds: Some(10.0),
            rotation_degrees: None,
        };

        let result = validate_motion(&cmd, &config);
        assert!(result.is_feasible);
    }

    #[test]
    fn test_validate_infeasible_command() {
        let config = RobotConfig::default();
        let cmd = RobotCommand {
            action: "move".to_string(),
            direction: "forward".to_string(),
            distance_meters: 10.0,
            duration_seconds: Some(1.0),
            rotation_degrees: None,
        };

        let result = validate_motion(&cmd, &config);
        assert!(!result.is_feasible);
        assert!(result.suggested_duration_s.is_some());
    }

    #[test]
    fn test_max_distance_in_time() {
        let config = RobotConfig::default();
        let distance = max_distance_in_time(5.0, &config).unwrap();

        let max_vel = config.max_velocity_mps();
        assert!((distance - max_vel * 5.0).abs() < 0.01);
    }
}
