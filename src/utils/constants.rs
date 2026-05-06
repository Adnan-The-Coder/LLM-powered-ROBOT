/// Physical and operational constants

/// Pi constant
pub const PI: f32 = std::f32::consts::PI;

/// Degrees to radians conversion factor
pub const DEG_TO_RAD: f32 = PI / 180.0;

/// Radians to degrees conversion factor
pub const RAD_TO_DEG: f32 = 180.0 / PI;

/// Mechanum wheel angle offset (45 degrees)
pub const MECHANUM_ANGLE_OFFSET_RAD: f32 = PI / 4.0;

/// Motor safety constraints
pub mod safety {
    /// Maximum allowed acceleration (m/s²)
    pub const MAX_ACCELERATION: f32 = 0.5;

    /// Minimum ramp time for smooth acceleration (ms)
    pub const MIN_RAMP_TIME_MS: u32 = 500;

    /// Maximum continuous current per motor (Amperes)
    pub const MAX_CONTINUOUS_CURRENT_A: f32 = 10.0;

    /// Motor stall detection timeout (seconds)
    pub const STALL_TIMEOUT_S: f32 = 2.0;

    /// Command reception timeout (seconds) - if no new command in this time, stop
    pub const COMMAND_TIMEOUT_S: f32 = 5.0;
}

/// Tolerance thresholds
pub mod tolerance {
    /// Position tolerance for motion completion (percentage)
    pub const POSITION_TOLERANCE_PERCENT: f32 = 5.0;

    /// Velocity tolerance (percentage)
    pub const VELOCITY_TOLERANCE_PERCENT: f32 = 10.0;

    /// Time tolerance (percentage)
    pub const TIME_TOLERANCE_PERCENT: f32 = 5.0;

    /// Encoder mismatch warning threshold (percentage)
    pub const ENCODER_MISMATCH_THRESHOLD_PERCENT: f32 = 20.0;
}

/// Communication parameters
pub mod comms {
    /// UART baud rate for ESP32 communication
    pub const UART_BAUD_RATE: u32 = 115200;

    /// Feedback polling interval (ms)
    pub const FEEDBACK_INTERVAL_MS: u32 = 50;

    /// UART timeout for single read (ms)
    pub const UART_READ_TIMEOUT_MS: u32 = 1000;

    /// Maximum packet size for commands
    pub const MAX_PACKET_SIZE: usize = 256;

    /// Minimum packet size for validation
    pub const MIN_PACKET_SIZE: usize = 8;
}

/// Encoder specifications
pub mod encoder {
    /// DM42 magnetic encoder counts per revolution
    pub const DM42_CPR: u16 = 42;
}

/// PWM parameters
pub mod pwm {
    /// PWM duty cycle range (0-255)
    pub const MAX_DUTY_CYCLE: u8 = 255;

    /// PWM frequency for BTS7960 (Hz)
    pub const BTS7960_FREQUENCY_HZ: u32 = 16000;

    /// Minimum duty cycle to overcome static friction
    pub const MIN_EFFECTIVE_DUTY_CYCLE: u8 = 20;
}
