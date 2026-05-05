use crate::motion::kinematics::MotionPlan;

pub fn send_to_esp(plan: &MotionPlan) {
    println!("Simulated ESP32 command:");
    println!(
        "{{ \"action\": \"{}\", \"direction\": \"{}\", \"distance_meters\": {}, \"wheel_rotations\": {}, \"rpm\": {}, \"duration_sec\": {} }}",
        plan.action,
        plan.direction,
        plan.distance_meters,
        plan.wheel_rotations,
        plan.rpm,
        plan.duration_sec
    );
    println!("Simulation complete");
}
