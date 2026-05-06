/// Motor controller: converts velocities to RPM and PWM commands
use crate::robot::config::RobotConfig;
use crate::utils::types::RobotError;
use crate::utils::constants::pwm;

/// Convert velocity in m/s to RPM for a motor
///
/// # Arguments
/// * `velocity_mps` - Velocity in meters per second (can be negative for reverse)
/// * `config` - Robot configuration
///
/// # Returns
/// RPM value (negative for reverse direction)
pub fn velocity_to_rpm(velocity_mps: f32, config: &RobotConfig) -> f32 {
    let circumference = config.wheel_circumference();
    if circumference > 0.0 {
        (velocity_mps * 60.0) / circumference
    } else {
        0.0
    }
}

/// Convert RPM to velocity in m/s
pub fn rpm_to_velocity(rpm: f32, config: &RobotConfig) -> f32 {
    let circumference = config.wheel_circumference();
    (rpm / 60.0) * circumference
}

/// Convert RPM to PWM duty cycle (0-255)
///
/// # Arguments
/// * `rpm` - Target RPM (can be negative for reverse)
/// * `max_rpm` - Maximum RPM the motor can achieve
///
/// # Returns
/// PWM duty cycle (0-255, where sign indicates direction)
pub fn rpm_to_pwm_unsigned(rpm: f32, max_rpm: f32) -> Result<u8, RobotError> {
    if max_rpm <= 0.0 {
        return Err(RobotError::MotorError("Invalid max_rpm".to_string()));
    }

    let normalized = (rpm.abs() / max_rpm).min(1.0).max(0.0);
    let pwm = (normalized * pwm::MAX_DUTY_CYCLE as f32).round() as u8;

    Ok(pwm)
}

/// Convert RPM to signed PWM duty cycle (-255 to +255)
///
/// Positive PWM = forward direction
/// Negative PWM = reverse direction
pub fn rpm_to_pwm_signed(rpm: f32, max_rpm: f32) -> Result<i16, RobotError> {
    let unsigned_pwm = rpm_to_pwm_unsigned(rpm, max_rpm)?;
    let signed = if rpm < 0.0 {
        -(unsigned_pwm as i16)
    } else {
        unsigned_pwm as i16
    };

    Ok(signed)
}

/// Clamp motor velocities to stay within motor limits
///
/// If any motor would exceed limits, scale all motors down proportionally
pub fn clamp_motor_velocities(
    motor_velocities: &[f32],
    config: &RobotConfig,
) -> Result<Vec<f32>, RobotError> {
    // Convert each velocity to RPM and check against limits
    let mut scaling_factor = 1.0f32;

    for (i, velocity) in motor_velocities.iter().enumerate() {
        if let Some(motor) = config.motors.get(i) {
            let rpm = velocity_to_rpm(*velocity, config);
            if rpm.abs() > motor.max_rpm {
                let factor = motor.max_rpm / rpm.abs();
                scaling_factor = scaling_factor.min(factor);
            }
        }
    }

    // Apply scaling factor to all velocities
    Ok(motor_velocities
        .iter()
        .map(|v| v * scaling_factor)
        .collect())
}

/// Apply acceleration ramp to motor velocities
///
/// Smoothly transition from current to target velocity over ramp_time
#[derive(Debug, Clone)]
pub struct RampProfile {
    pub current_rpm: f32,
    pub target_rpm: f32,
    pub ramp_time_ms: u32,
}

impl RampProfile {
    /// Get RPM at a specific time during the ramp
    pub fn rpm_at_time(&self, elapsed_ms: u32) -> f32 {
        if elapsed_ms >= self.ramp_time_ms {
            self.target_rpm
        } else {
            let progress = elapsed_ms as f32 / self.ramp_time_ms as f32;
            self.current_rpm + (self.target_rpm - self.current_rpm) * progress
        }
    }
}

/// S-curve acceleration profile (jerk-limited, smooth)
///
/// This creates a more realistic motion profile by limiting acceleration rate
pub struct SCurveProfile {
    pub distance_m: f32,
    pub max_velocity_mps: f32,
    pub max_acceleration_mps2: f32,
}

impl SCurveProfile {
    /// Calculate minimum time needed for this profile
    pub fn min_time_s(&self) -> f32 {
        // Simplified: assume 3 phases: acceleration, constant, deceleration
        // T_accel = v_max / a
        let t_accel = self.max_velocity_mps / self.max_acceleration_mps2;
        let s_accel = 0.5 * self.max_acceleration_mps2 * t_accel * t_accel;

        if s_accel * 2.0 >= self.distance_m {
            // Can't reach max velocity, triangular profile
            let t_total = (2.0 * self.distance_m / self.max_acceleration_mps2).sqrt();
            t_total
        } else {
            // Trapezoidal profile
            let s_constant = self.distance_m - 2.0 * s_accel;
            let t_constant = s_constant / self.max_velocity_mps;
            2.0 * t_accel + t_constant
        }
    }

    /// Get velocity at a specific time
    pub fn velocity_at_time(&self, time_s: f32) -> f32 {
        let min_time = self.min_time_s();

        if time_s >= min_time {
            return 0.0; // Motion complete
        }

        let t_accel = self.max_velocity_mps / self.max_acceleration_mps2;
        let s_accel = 0.5 * self.max_acceleration_mps2 * t_accel * t_accel;

        if s_accel * 2.0 >= self.distance_m {
            // Triangular profile
            let peak_time = min_time / 2.0;
            if time_s <= peak_time {
                self.max_acceleration_mps2 * time_s
            } else {
                self.max_acceleration_mps2 * (min_time - time_s)
            }
        } else {
            // Trapezoidal profile
            if time_s <= t_accel {
                self.max_acceleration_mps2 * time_s
            } else if time_s <= min_time - t_accel {
                self.max_velocity_mps
            } else {
                self.max_acceleration_mps2 * (min_time - time_s)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_velocity_to_rpm() {
        let config = RobotConfig::default();
        let circumference = config.wheel_circumference();

        // 1 m/s should give us (1 * 60) / circumference RPM
        let rpm = velocity_to_rpm(1.0, &config);
        let expected = 60.0 / circumference;

        assert!((rpm - expected).abs() < 0.01);
    }

    #[test]
    fn test_rpm_to_pwm() {
        // 60 RPM out of 120 max = 50% duty = 127/255
        let pwm = rpm_to_pwm_unsigned(60.0, 120.0).unwrap();
        assert_eq!(pwm, 128); // Rounded 127.5
    }

    #[test]
    fn test_ramp_profile() {
        let ramp = RampProfile {
            current_rpm: 0.0,
            target_rpm: 100.0,
            ramp_time_ms: 1000,
        };

        assert_eq!(ramp.rpm_at_time(0), 0.0);
        assert_eq!(ramp.rpm_at_time(500), 50.0);
        assert_eq!(ramp.rpm_at_time(1000), 100.0);
        assert_eq!(ramp.rpm_at_time(2000), 100.0);
    }
}
