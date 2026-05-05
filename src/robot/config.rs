#[derive(Debug, Clone)]
pub struct RobotConfig {
    pub wheel_diameter: f32,
    pub max_rpm: f32,
    pub drive_rpm: f32,
}

impl Default for RobotConfig {
    fn default() -> Self {
        Self {
            wheel_diameter: 0.10,
            max_rpm: 120.0,
            drive_rpm: 60.0,
        }
    }
}
