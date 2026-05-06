/// Real UART communication with ESP32
use serialport::SerialPort;
use std::io::{Read, Write};
use std::time::Duration;
use crate::utils::types::RobotError;
use crate::comms::protocol::{ESP32Command, ESP32Feedback, serialize_command, deserialize_feedback};
use crate::utils::constants::comms as comms_const;

pub struct ESP32Controller {
    port: Box<dyn SerialPort>,
    read_timeout_ms: u32,
}

impl ESP32Controller {
    /// Create a new ESP32 controller
    pub fn new(port_path: &str, baud_rate: u32) -> Result<Self, RobotError> {
        let port = serialport::new(port_path, baud_rate)
            .timeout(Duration::from_millis(1000))
            .open()
            .map_err(|e| RobotError::CommunicationError(format!(
                "Failed to open serial port {}: {}",
                port_path, e
            )))?;

        Ok(Self {
            port,
            read_timeout_ms: comms_const::UART_READ_TIMEOUT_MS,
        })
    }

    /// Send command to ESP32
    pub fn send_command(&mut self, cmd: &ESP32Command) -> Result<(), RobotError> {
        let json = serialize_command(cmd).map_err(|e| RobotError::CommunicationError(
            format!("Failed to serialize command: {}", e)
        ))?;

        // Add newline as message delimiter
        let message = format!("{}\n", json);

        self.port
            .write_all(message.as_bytes())
            .map_err(|e| RobotError::CommunicationError(format!(
                "Failed to send command: {}",
                e
            )))?;

        Ok(())
    }

    /// Receive feedback from ESP32
    pub fn receive_feedback(&mut self) -> Result<ESP32Feedback, RobotError> {
        let mut buffer = vec![0; comms_const::MAX_PACKET_SIZE];
        let mut message = String::new();
        let start_time = std::time::Instant::now();

        // Read until newline or timeout
        loop {
            match self.port.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    message.push_str(&String::from_utf8_lossy(&buffer[..n]));

                    if message.ends_with('\n') {
                        break;
                    }
                }
                Ok(_) => {
                    // No data
                    if start_time.elapsed().as_millis() > self.read_timeout_ms as u128 {
                        return Err(RobotError::CommunicationError(
                            "Read timeout: no response from ESP32".to_string(),
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if start_time.elapsed().as_millis() > self.read_timeout_ms as u128 {
                        return Err(RobotError::CommunicationError(
                            "Read timeout: no response from ESP32".to_string(),
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    return Err(RobotError::CommunicationError(format!(
                        "Read error: {}",
                        e
                    )))
                }
            }
        }

        let json = message.trim();
        deserialize_feedback(json).map_err(|e| RobotError::CommunicationError(format!(
            "Failed to parse feedback: {}",
            e
        )))
    }

    /// Execute a complete motion command and monitor execution
    pub async fn execute_motion(
        &mut self,
        cmd: &ESP32Command,
    ) -> Result<ESP32Feedback, RobotError> {
        // Send command
        self.send_command(cmd)?;

        // Poll for completion
        let mut final_feedback = None;
        let start_time = std::time::Instant::now();
        let timeout_duration = Duration::from_secs(10);

        loop {
            match self.receive_feedback() {
                Ok(feedback) => {
                    if feedback.cmd_id == cmd.cmd_id {
                        final_feedback = Some(feedback.clone());

                        // Check if execution is complete
                        if feedback.status == 1 {
                            // STATUS_COMPLETE
                            return Ok(feedback);
                        }
                    }
                }
                Err(_) => {
                    // Timeout or error reading - check if we should retry
                }
            }

            if start_time.elapsed() > timeout_duration {
                if let Some(feedback) = final_feedback {
                    return Ok(feedback);
                }
                return Err(RobotError::CommunicationError(
                    "Motion execution timeout".to_string(),
                ));
            }

            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

/// Mock ESP32 controller for simulation/testing
pub struct ESP32Mock {
    last_command: Option<ESP32Command>,
    next_feedback_status: u8,
}

impl ESP32Mock {
    pub fn new() -> Self {
        Self {
            last_command: None,
            next_feedback_status: 0, // EXECUTING
        }
    }

    pub fn send_command(&mut self, cmd: &ESP32Command) -> Result<(), RobotError> {
        self.last_command = Some(cmd.clone());
        Ok(())
    }

    pub fn receive_feedback(&mut self) -> Result<ESP32Feedback, RobotError> {
        if let Some(cmd) = &self.last_command {
            // Simulate motion completion after first feedback request
            let status = if self.next_feedback_status == 0 { 0 } else { 1 };
            self.next_feedback_status = (self.next_feedback_status + 1) % 2;

            Ok(ESP32Feedback {
                cmd_id: cmd.cmd_id,
                status,
                motor_count: cmd.motor_count,
                motors: cmd
                    .motors
                    .iter()
                    .map(|m| crate::comms::protocol::MotorFeedback {
                        id: m.id,
                        current_rpm: m.target_rpm,
                        encoder_ticks: 1000, // Simulate encoder ticks
                        error_code: 0,
                    })
                    .collect(),
                timestamp_ms: 0,
                checksum: 0,
            })
        } else {
            Err(RobotError::CommunicationError(
                "No command sent yet".to_string(),
            ))
        }
    }
}
