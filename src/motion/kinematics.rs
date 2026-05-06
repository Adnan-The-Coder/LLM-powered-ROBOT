use crate::robot::config::RobotConfig;
use crate::utils::types::*;
use crate::utils::constants::*;

/// Compute omnidirectional kinematics for triangular 3-motor robot
///
/// Given desired velocities in the robot frame (vx, vy, ω),
/// calculates required motor velocities using inverse kinematics.
///
/// # Arguments
/// * `vx` - Desired X velocity (left-right, positive = right) in m/s
/// * `vy` - Desired Y velocity (forward-backward, positive = forward) in m/s
/// * `omega` - Desired angular velocity (rotation) in rad/s, positive = counter-clockwise
/// * `config` - Robot configuration with motor positions
///
/// # Returns
/// Vector of motor velocities in m/s (one per motor)
pub fn inverse_kinematics(
    vx: f32,
    vy: f32,
    omega: f32,
    config: &RobotConfig,
) -> Result<Vec<f32>, RobotError> {
    if config.motors.is_empty() {
        return Err(RobotError::KinematicsError("No motors configured".to_string()));
    }

    let mut motor_velocities = Vec::new();

    for motor in &config.motors {
        // Convert motor position angle to radians
        let theta_rad = motor.position_angle_deg.to_radians();

        // Mechanum wheel angle offset (45 degrees)
        let mechanum_offset = theta_rad + MECHANUM_ANGLE_OFFSET_RAD;

        // Inverse kinematics formula:
        // v_motor = vx * sin(θ + 45°) + vy * cos(θ + 45°) + ω * R
        let v_motor = vx * mechanum_offset.sin()
            + vy * mechanum_offset.cos()
            + omega * config.chassis.chassis_radius_m;

        motor_velocities.push(v_motor);
    }

    Ok(motor_velocities)
}

/// Verify kinematics: convert motor velocities back to robot frame
///
/// This computes the actual robot motion from motor velocities,
/// useful for validation and diagnostics.
pub fn direct_kinematics(
    motor_velocities: &[f32],
    config: &RobotConfig,
) -> Result<(f32, f32, f32), RobotError> {
    if motor_velocities.len() != config.motors.len() {
        return Err(RobotError::KinematicsError(
            format!(
                "Motor count mismatch: expected {}, got {}",
                config.motors.len(),
                motor_velocities.len()
            ),
        ));
    }

    let n = motor_velocities.len() as f32;
    let mut vx_sum = 0.0;
    let mut vy_sum = 0.0;
    let mut omega_sum = 0.0;

    for (i, motor) in config.motors.iter().enumerate() {
        let theta_rad = motor.position_angle_deg.to_radians();
        let mechanum_offset = theta_rad + MECHANUM_ANGLE_OFFSET_RAD;
        let v = motor_velocities[i];

        vx_sum += v * mechanum_offset.sin();
        vy_sum += v * mechanum_offset.cos();
        omega_sum += v;
    }

    let vx = vx_sum / n;
    let vy = vy_sum / n;
    let omega = omega_sum / (n * config.chassis.chassis_radius_m);

    Ok((vx, vy, omega))
}

/// Compute motor velocities for a simple directional movement
///
/// # Arguments
/// * `direction` - One of: "forward", "backward", "left", "right", "forward_left", "forward_right", "backward_left", "backward_right", "cw_rotate", "ccw_rotate"
/// * `speed` - Speed in m/s
/// * `config` - Robot configuration
pub fn direction_to_velocities(
    direction: &str,
    speed: f32,
    config: &RobotConfig,
) -> Result<Vec<f32>, RobotError> {
    let (vx, vy, omega) = match direction.to_lowercase().as_str() {
        "forward" => (0.0, speed, 0.0),
        "backward" => (0.0, -speed, 0.0),
        "left" => (-speed, 0.0, 0.0),
        "right" => (speed, 0.0, 0.0),
        "forward_left" | "forward-left" | "forwardleft" => {
            (
                -speed / 1.414,    // Divide by sqrt(2) for 45 degrees
                speed / 1.414,
                0.0,
            )
        }
        "forward_right" | "forward-right" | "forwardright" => {
            (
                speed / 1.414,
                speed / 1.414,
                0.0,
            )
        }
        "backward_left" | "backward-left" | "backwardleft" => {
            (
                -speed / 1.414,
                -speed / 1.414,
                0.0,
            )
        }
        "backward_right" | "backward-right" | "backwardright" => {
            (
                speed / 1.414,
                -speed / 1.414,
                0.0,
            )
        }
        "cw_rotate" | "clockwise" | "rotate_cw" => {
            // All motors same speed = rotation only
            (0.0, 0.0, speed)
        }
        "ccw_rotate" | "counter_clockwise" | "counterclockwise" | "rotate_ccw" => {
            (0.0, 0.0, -speed)
        }
        _ => {
            return Err(RobotError::KinematicsError(format!(
                "Unknown direction: {}",
                direction
            )))
        }
    };

    inverse_kinematics(vx, vy, omega, config)
}

/// Calculate maximum achievable velocity component in a given direction
pub fn max_velocity_in_direction(config: &RobotConfig, direction: &str) -> Result<f32, RobotError> {
    // Get a normalized motor velocity vector for this direction
    let motor_vels = direction_to_velocities(direction, 1.0, config)?;

    // Find the motor with the highest required velocity
    let max_motor_vel = motor_vels
        .iter()
        .map(|v| v.abs())
        .fold(0.0f32, f32::max);

    if max_motor_vel == 0.0 {
        return Ok(0.0);
    }

    // Max RPM all motors can achieve
    let max_rpm = config
        .motors
        .iter()
        .map(|m| m.max_rpm)
        .fold(f32::INFINITY, f32::min);

    // Convert RPM to m/s
    let max_motor_speed_mps = (max_rpm / 60.0) * config.wheel_circumference();

    // Scale by the motor velocity ratio
    Ok(max_motor_speed_mps / max_motor_vel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forward_motion() {
        let config = RobotConfig::default();

        // Forward motion
        let result = inverse_kinematics(0.0, 1.0, 0.0, &config);
        assert!(result.is_ok());

        let velocities = result.unwrap();
        // For forward motion with triangular 3-motor config,
        // motors should have different velocities
        assert_eq!(velocities.len(), 3);
    }

    #[test]
    fn test_direct_kinematics_consistency() {
        let config = RobotConfig::default();

        // Request forward motion
        let ik_result = inverse_kinematics(0.0, 0.5, 0.0, &config).unwrap();

        // Verify with direct kinematics
        let (vx, vy, omega) = direct_kinematics(&ik_result, &config).unwrap();

        // Should be close to original (within floating point error)
        assert!((vx - 0.0).abs() < 0.01);
        assert!((vy - 0.5).abs() < 0.01);
        assert!((omega - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_strafe_left() {
        let config = RobotConfig::default();

        let result = direction_to_velocities("left", 0.5, &config);
        assert!(result.is_ok());

        let velocities = result.unwrap();
        assert_eq!(velocities.len(), 3);
    }
}

