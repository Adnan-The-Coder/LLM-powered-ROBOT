/// ESP32 Communication Protocol Definitions
use serde::{Deserialize, Serialize};

/// Command sent to ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ESP32Command {
    pub cmd_id: u32,
    pub motion_type: u8,        // 0 = velocity, 1 = position
    pub motor_count: u8,
    pub motors: Vec<MotorSpec>, // Motor-specific commands
    pub duration_ms: u32,
    pub checksum: u8,
}

/// Motor-specific command for ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotorSpec {
    pub id: u8,
    pub target_rpm: i16,        // Signed: negative = reverse
    pub ramp_time_ms: u16,
    pub feedback_enabled: u8,
}

/// Feedback from ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ESP32Feedback {
    pub cmd_id: u32,
    pub status: u8,             // 0 = executing, 1 = complete, 2 = error
    pub motor_count: u8,
    pub motors: Vec<MotorFeedback>,
    pub timestamp_ms: u32,
    pub checksum: u8,
}

/// Motor feedback from ESP32
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotorFeedback {
    pub id: u8,
    pub current_rpm: i16,
    pub encoder_ticks: i32,
    pub error_code: u8,         // 0 = ok, 1 = stall, 2 = overcurrent
}

/// Error codes
pub mod error_codes {
    pub const OK: u8 = 0;
    pub const MOTOR_STALL: u8 = 1;
    pub const OVERCURRENT: u8 = 2;
    pub const ENCODER_ERROR: u8 = 3;
    pub const UART_TIMEOUT: u8 = 4;
    pub const INVALID_COMMAND: u8 = 5;
    pub const THERMAL_SHUTDOWN: u8 = 6;
}

/// Motion types
pub const MOTION_VELOCITY: u8 = 0;
pub const MOTION_POSITION: u8 = 1;

/// Execution status
pub const STATUS_EXECUTING: u8 = 0;
pub const STATUS_COMPLETE: u8 = 1;
pub const STATUS_ERROR: u8 = 2;

/// Calculate CRC8 checksum for a command
pub fn calculate_crc8(data: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            if (crc & 0x80) != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Serialize command to JSON for UART transmission
pub fn serialize_command(cmd: &ESP32Command) -> Result<String, serde_json::Error> {
    serde_json::to_string(cmd)
}

/// Deserialize feedback from UART
pub fn deserialize_feedback(json: &str) -> Result<ESP32Feedback, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc8() {
        let data = b"test";
        let crc = calculate_crc8(data);
        assert_ne!(crc, 0);
    }
}
