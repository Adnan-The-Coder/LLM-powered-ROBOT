use serde::{Deserialize, Serialize};

/// Motor command sent to ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotorCommand {
    pub motor_id: u8,
    pub target_rpm: f32,
    pub ramp_time_ms: u32,
    pub feedback_enabled: bool,
}

/// Complete motion command for robot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotMotionCommand {
    pub cmd_id: u32,
    pub motion_type: MotionType,
    pub motors: Vec<MotorCommand>,
    pub duration_ms: u32,
    pub expect_distance_m: f32,
    pub checksum: u8,
}

/// Type of motion being commanded
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MotionType {
    VelocityMode,
    PositionMode,
}

impl std::fmt::Display for MotionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MotionType::VelocityMode => write!(f, "VelocityMode"),
            MotionType::PositionMode => write!(f, "PositionMode"),
        }
    }
}

/// Encoder feedback from ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderFeedback {
    pub motor_id: u8,
    pub encoder_ticks: i32,
    pub current_rpm: f32,
    pub error_code: u8,
}

/// Status feedback from ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ESP32Feedback {
    pub cmd_id: u32,
    pub status: ExecutionStatus,
    pub motors: Vec<EncoderFeedback>,
    pub timestamp_ms: u32,
}

/// Execution status codes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionStatus {
    Executing = 0,
    Complete = 1,
    Error = 2,
}

/// Motion validation result
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_feasible: bool,
    pub reason: String,
    pub suggested_duration_s: Option<f32>,
}

/// Kinematics calculation result
#[derive(Debug, Clone)]
pub struct KinematicsResult {
    pub motor_velocities: Vec<f32>,  // m/s for each motor
    pub motor_rpms: Vec<f32>,        // RPM for each motor
}

/// Trajectory point for motion planning
#[derive(Debug, Clone)]
pub struct TrajectoryPoint {
    pub time_ms: u32,
    pub position_m: f32,
    pub velocity_mps: f32,
    pub acceleration_mps2: f32,
}

/// Complete trajectory for a motion
#[derive(Debug, Clone)]
pub struct Trajectory {
    pub points: Vec<TrajectoryPoint>,
    pub total_distance_m: f32,
    pub total_time_s: f32,
}

/// Error types for the system
#[derive(Debug, Clone)]
pub enum RobotError {
    KinematicsError(String),
    MotorError(String),
    ValidationError(String),
    CommunicationError(String),
    ConfigurationError(String),
    TrajectoryError(String),
}

impl std::fmt::Display for RobotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RobotError::KinematicsError(e) => write!(f, "Kinematics: {}", e),
            RobotError::MotorError(e) => write!(f, "Motor: {}", e),
            RobotError::ValidationError(e) => write!(f, "Validation: {}", e),
            RobotError::CommunicationError(e) => write!(f, "Communication: {}", e),
            RobotError::ConfigurationError(e) => write!(f, "Configuration: {}", e),
            RobotError::TrajectoryError(e) => write!(f, "Trajectory: {}", e),
        }
    }
}

impl std::error::Error for RobotError {}
