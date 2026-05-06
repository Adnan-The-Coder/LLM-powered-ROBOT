use crate::motion::kinematics;
use crate::utils::types::RobotMotionCommand;

pub fn send_to_esp(motion: &RobotMotionCommand) {
    println!("Simulated ESP32 command:");
    println!(
        "{{ \"cmd_id\": {}, \"motion_type\": {}, \"duration_ms\": {} }}",
        motion.cmd_id, motion.motion_type, motion.duration_ms
    );
    for motor in &motion.motors {
        println!(
            "  Motor {}: {} RPM, ramp_time_ms: {}",
            motor.motor_id, motor.target_rpm, motor.ramp_time_ms
        );
    }
    println!("Simulation complete");
}
