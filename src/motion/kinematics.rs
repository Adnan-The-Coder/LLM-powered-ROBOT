use crate::parser::command::RobotCommand;
use crate::robot::config::RobotConfig;

#[derive(Debug, Clone)]
pub struct MotionPlan {
    pub action: String,
    pub direction: String,
    pub distance_meters: f32,
    pub wheel_rotations: f32,
    pub rpm: f32,
    pub duration_sec: f32,
}

pub fn compute_motion(cmd: &RobotCommand, config: &RobotConfig) -> MotionPlan {
    let wheel_radius = config.wheel_diameter / 2.0;
    let circumference = 2.0 * std::f32::consts::PI * wheel_radius;
    let wheel_rotations = if circumference > 0.0 {
        cmd.distance_meters / circumference
    } else {
        0.0
    };

    let rpm = config.drive_rpm.min(config.max_rpm);
    let rotations_per_second = rpm / 60.0;
    let duration_sec = if rotations_per_second > 0.0 {
        wheel_rotations / rotations_per_second
    } else {
        0.0
    };

    MotionPlan {
        action: cmd.action.clone(),
        direction: cmd.direction.clone(),
        distance_meters: cmd.distance_meters,
        wheel_rotations,
        rpm,
        duration_sec,
    }
}
