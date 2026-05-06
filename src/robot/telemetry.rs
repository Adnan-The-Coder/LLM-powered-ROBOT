/// Robot telemetry: tracks position and validates execution
use crate::utils::types::RobotError;
use crate::robot::config::RobotConfig;
use crate::comms::protocol::MotorFeedback;

#[derive(Debug, Clone)]
pub struct RobotTelemetry {
    /// Current position in meters (X, Y)
    pub robot_position: (f32, f32),
    /// Current heading in degrees (0-360)
    pub robot_heading: f32,
    /// Motor encoder ticks (one per motor)
    pub motor_encoder_ticks: Vec<i32>,
    /// Motor velocities in RPM
    pub motor_velocities_rpm: Vec<f32>,
}

impl RobotTelemetry {
    pub fn new(motor_count: usize) -> Self {
        Self {
            robot_position: (0.0, 0.0),
            robot_heading: 0.0,
            motor_encoder_ticks: vec![0; motor_count],
            motor_velocities_rpm: vec![0.0; motor_count],
        }
    }

    /// Update telemetry from encoder feedback
    pub fn update_from_feedback(
        &mut self,
        feedback: &[MotorFeedback],
        _config: &RobotConfig,
    ) -> Result<(), RobotError> {
        if feedback.len() != self.motor_encoder_ticks.len() {
            return Err(RobotError::ConfigurationError(
                "Feedback motor count mismatch".to_string(),
            ));
        }

        for (i, fb) in feedback.iter().enumerate() {
            self.motor_encoder_ticks[i] = fb.encoder_ticks;
            self.motor_velocities_rpm[i] = fb.current_rpm as f32;
        }

        // TODO: Update robot position from encoder data
        // This requires odometry calculations from motor data

        Ok(())
    }

    /// Get distance traveled by a specific motor
    pub fn motor_distance_traveled(&self, motor_id: usize, config: &RobotConfig) -> f32 {
        if let Some(ticks) = self.motor_encoder_ticks.get(motor_id) {
            config.encoder_ticks_to_distance(motor_id as u8 + 1, *ticks)
        } else {
            0.0
        }
    }
}

/// Motion execution result
#[derive(Debug, Clone)]
pub struct MotionExecutionResult {
    pub success: bool,
    pub expected_distance: f32,
    pub actual_distance: f32,
    pub error_message: Option<String>,
    pub execution_time_ms: u32,
}

impl MotionExecutionResult {
    pub fn validate_completion(
        &self,
        tolerance_percent: f32,
    ) -> bool {
        if !self.success {
            return false;
        }

        let error = (self.actual_distance - self.expected_distance).abs();
        let tolerance = self.expected_distance * tolerance_percent / 100.0;

        error <= tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_telemetry_creation() {
        let telemetry = RobotTelemetry::new(3);
        assert_eq!(telemetry.motor_encoder_ticks.len(), 3);
        assert_eq!(telemetry.robot_position, (0.0, 0.0));
    }
}
