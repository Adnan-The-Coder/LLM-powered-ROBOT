use std::f32::consts::PI;

/// Motor specifications for each motor on the robot
#[derive(Debug, Clone)]
pub struct MotorSpec {
    pub id: u8,
    /// Position angle in degrees (0-360): 90=Front, 210=Rear-Left, 330=Rear-Right
    pub position_angle_deg: f32,
    pub max_rpm: f32,
    /// Gear ratio (output/input) - for calculation purposes
    pub gear_ratio: f32,
    /// Encoder resolution: counts per revolution (42 for DM42)
    pub encoder_cpr: u16,
}

/// Chassis specifications
#[derive(Debug, Clone)]
pub struct ChassisSpec {
    /// Wheel diameter in meters
    pub wheel_diameter_m: f32,
    /// Distance from center to motor in meters (chassis radius)
    pub chassis_radius_m: f32,
    pub motor_count: u8,
    /// Number of wheels (typically same as motors for Mechanum)
    pub wheel_count: u8,
}

/// Complete robot configuration
#[derive(Debug, Clone)]
pub struct RobotConfig {
    pub motors: Vec<MotorSpec>,
    pub chassis: ChassisSpec,
    /// Maximum acceleration in m/s²
    pub max_acceleration_mps2: f32,
    /// Minimum ramp time in milliseconds
    pub min_ramp_time_ms: u32,
    /// Position tolerance for validation (as percentage)
    pub position_tolerance_percent: f32,
}

impl Default for RobotConfig {
    fn default() -> Self {
        // Triangular 3-motor configuration with 120° spacing
        let motors = vec![
            MotorSpec {
                id: 1,
                position_angle_deg: 90.0,  // Front
                max_rpm: 120.0,
                gear_ratio: 1.0,
                encoder_cpr: 42,           // DM42 Magnetic encoder
            },
            MotorSpec {
                id: 2,
                position_angle_deg: 210.0, // Rear-Left
                max_rpm: 120.0,
                gear_ratio: 1.0,
                encoder_cpr: 42,
            },
            MotorSpec {
                id: 3,
                position_angle_deg: 330.0, // Rear-Right
                max_rpm: 120.0,
                gear_ratio: 1.0,
                encoder_cpr: 42,
            },
        ];

        let chassis = ChassisSpec {
            wheel_diameter_m: 0.10,  // 100mm wheels
            chassis_radius_m: 0.15,  // 150mm radius
            motor_count: 3,
            wheel_count: 3,           // Mechanum wheels on each motor
        };

        Self {
            motors,
            chassis,
            max_acceleration_mps2: 0.5,
            min_ramp_time_ms: 500,
            position_tolerance_percent: 5.0,
        }
    }
}

impl RobotConfig {
    /// Get motor by ID
    pub fn get_motor(&self, motor_id: u8) -> Option<&MotorSpec> {
        self.motors.iter().find(|m| m.id == motor_id)
    }

    /// Calculate wheel circumference in meters
    pub fn wheel_circumference(&self) -> f32 {
        PI * self.chassis.wheel_diameter_m
    }

    /// Calculate maximum achievable linear velocity in m/s
    pub fn max_velocity_mps(&self) -> f32 {
        let max_rpm = self
            .motors
            .iter()
            .map(|m| m.max_rpm)
            .fold(f32::INFINITY, f32::min);
        let circumference = self.wheel_circumference();
        (max_rpm / 60.0) * circumference
    }

    /// Estimate minimum duration for a distance given constraints
    pub fn min_duration_for_distance(&self, distance_m: f32) -> f32 {
        let max_vel = self.max_velocity_mps();
        if max_vel > 0.0 {
            distance_m / max_vel
        } else {
            f32::INFINITY
        }
    }

    /// Convert encoder ticks to distance traveled (for single motor)
    pub fn encoder_ticks_to_distance(&self, motor_id: u8, ticks: i32) -> f32 {
        if let Some(motor) = self.get_motor(motor_id) {
            let revolutions = ticks as f32 / motor.encoder_cpr as f32;
            revolutions * self.wheel_circumference()
        } else {
            0.0
        }
    }

    /// Convert distance to expected encoder ticks for a motor
    pub fn distance_to_encoder_ticks(&self, motor_id: u8, distance_m: f32) -> i32 {
        if let Some(motor) = self.get_motor(motor_id) {
            let revolutions = distance_m / self.wheel_circumference();
            (revolutions * motor.encoder_cpr as f32).round() as i32
        } else {
            0
        }
    }

    /// Get motor position as unit vector for kinematics calculations
    pub fn motor_position_vector(&self, motor_id: u8) -> Option<(f32, f32)> {
        self.get_motor(motor_id).map(|motor| {
            let angle_rad = motor.position_angle_deg.to_radians();
            (
                self.chassis.chassis_radius_m * angle_rad.cos(),
                self.chassis.chassis_radius_m * angle_rad.sin(),
            )
        })
    }
}
