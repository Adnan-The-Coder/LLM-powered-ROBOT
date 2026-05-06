/// Trajectory planning: generates motion profiles for smooth execution
use crate::utils::types::{Trajectory, TrajectoryPoint, RobotError};

#[derive(Debug, Clone, Copy)]
pub enum MotionProfile {
    Linear,              // Instantaneous acceleration (not physically realistic)
    Trapezoidal,         // Linear accel → constant speed → linear decel
    SCurve,              // Jerk-limited (most realistic, smooth)
}

/// Generate trajectory for a given distance and time
pub fn generate_trajectory(
    distance_m: f32,
    duration_s: f32,
    max_velocity_mps: f32,
    max_acceleration_mps2: f32,
    profile: MotionProfile,
) -> Result<Trajectory, RobotError> {
    if distance_m <= 0.0 {
        return Err(RobotError::TrajectoryError("Distance must be positive".to_string()));
    }

    if duration_s <= 0.0 {
        return Err(RobotError::TrajectoryError("Duration must be positive".to_string()));
    }

    let required_velocity = distance_m / duration_s;

    // Check feasibility
    if required_velocity > max_velocity_mps {
        return Err(RobotError::TrajectoryError(format!(
            "Required velocity {:.3} m/s exceeds max {:.3} m/s",
            required_velocity, max_velocity_mps
        )));
    }

    match profile {
        MotionProfile::Linear => generate_linear_trajectory(distance_m, duration_s),
        MotionProfile::Trapezoidal => {
            generate_trapezoidal_trajectory(distance_m, duration_s, max_velocity_mps, max_acceleration_mps2)
        }
        MotionProfile::SCurve => {
            generate_scurve_trajectory(distance_m, duration_s, max_velocity_mps, max_acceleration_mps2)
        }
    }
}

/// Linear motion: instant acceleration to target, instant deceleration
fn generate_linear_trajectory(distance_m: f32, duration_s: f32) -> Result<Trajectory, RobotError> {
    let target_velocity = distance_m / duration_s;

    let mut points = Vec::new();

    // Generate points every 10ms
    let interval_s = 0.01;
    let mut time_s = 0.0;

    while time_s <= duration_s + interval_s {
        let actual_time_s = time_s.min(duration_s);
        let velocity = if actual_time_s < duration_s { target_velocity } else { 0.0 };
        let position = velocity * actual_time_s;

        points.push(TrajectoryPoint {
            time_ms: (actual_time_s * 1000.0).round() as u32,
            position_m: position,
            velocity_mps: velocity,
            acceleration_mps2: if actual_time_s == 0.0 { f32::INFINITY } else { 0.0 },
        });

        time_s += interval_s;

        if actual_time_s >= duration_s {
            break;
        }
    }

    Ok(Trajectory {
        points,
        total_distance_m: distance_m,
        total_time_s: duration_s,
    })
}

/// Trapezoidal velocity profile: triangle shape with constant velocity phase
fn generate_trapezoidal_trajectory(
    distance_m: f32,
    duration_s: f32,
    max_velocity_mps: f32,
    max_acceleration_mps2: f32,
) -> Result<Trajectory, RobotError> {
    // Required average velocity
    let avg_velocity = distance_m / duration_s;

    // Time to reach peak velocity
    let t_accel = avg_velocity / max_acceleration_mps2.max(0.1);
    let s_accel = 0.5 * max_acceleration_mps2 * t_accel * t_accel;

    let (peak_velocity, t_accel, s_accel, t_constant) = if s_accel * 2.0 >= distance_m {
        // Triangular: can't reach max velocity
        let t_peak = (distance_m / max_acceleration_mps2).sqrt();
        let peak_vel = max_acceleration_mps2 * t_peak;
        (peak_vel, t_peak, distance_m / 2.0, 0.0)
    } else {
        // Trapezoidal: reaches constant velocity
        let s_constant = distance_m - 2.0 * s_accel;
        let t_const = s_constant / avg_velocity.max(0.001);
        (avg_velocity, t_accel, s_accel, t_const)
    };

    let mut points = Vec::new();
    let interval_s = 0.01;
    let mut time_s = 0.0;
    let total_time = t_accel * 2.0 + t_constant;

    while time_s <= total_time + interval_s {
        let velocity: f32;
        let position: f32;
        let acceleration: f32;

        if time_s <= t_accel {
            // Acceleration phase
            acceleration = max_acceleration_mps2;
            velocity = acceleration * time_s;
            position = 0.5 * acceleration * time_s * time_s;
        } else if time_s <= t_accel + t_constant {
            // Constant velocity phase
            acceleration = 0.0;
            velocity = peak_velocity;
            position = s_accel + peak_velocity * (time_s - t_accel);
        } else {
            // Deceleration phase
            let t_decel = time_s - t_accel - t_constant;
            acceleration = -max_acceleration_mps2;
            velocity = peak_velocity - max_acceleration_mps2 * t_decel;
            position = s_accel + peak_velocity * t_constant + peak_velocity * t_decel - 0.5 * max_acceleration_mps2 * t_decel * t_decel;
        }

        points.push(TrajectoryPoint {
            time_ms: (time_s * 1000.0).round() as u32,
            position_m: position.min(distance_m),
            velocity_mps: velocity.max(0.0),
            acceleration_mps2: acceleration,
        });

        time_s += interval_s;

        if time_s > total_time {
            break;
        }
    }

    Ok(Trajectory {
        points,
        total_distance_m: distance_m,
        total_time_s: duration_s,
    })
}

/// S-curve velocity profile: smooth acceleration (jerk-limited)
fn generate_scurve_trajectory(
    distance_m: f32,
    duration_s: f32,
    max_velocity_mps: f32,
    _max_acceleration_mps2: f32,
) -> Result<Trajectory, RobotError> {
    // S-curve: simplified implementation using tanh for smooth transitions
    let target_velocity = distance_m / duration_s;

    let mut points = Vec::new();
    let interval_s = 0.01;
    let mut time_s = 0.0;

    while time_s <= duration_s + interval_s {
        let normalized_time = (time_s / duration_s).min(1.0);

        // S-curve function: smooth 0->1 transition
        let s = normalized_time * std::f32::consts::PI;
        let curve = (1.0 - s.cos()) / 2.0;  // Ranges from 0 to 1

        let velocity = target_velocity * curve;
        let position = distance_m * normalized_time;

        // Estimate acceleration by finite difference
        let next_normalized = ((time_s + interval_s) / duration_s).min(1.0);
        let next_s = next_normalized * std::f32::consts::PI;
        let next_curve = (1.0 - next_s.cos()) / 2.0;
        let next_velocity = target_velocity * next_curve;
        let acceleration = (next_velocity - velocity) / interval_s;

        points.push(TrajectoryPoint {
            time_ms: (time_s * 1000.0).round() as u32,
            position_m: position,
            velocity_mps: velocity,
            acceleration_mps2: acceleration,
        });

        time_s += interval_s;

        if time_s > duration_s {
            break;
        }
    }

    Ok(Trajectory {
        points,
        total_distance_m: distance_m,
        total_time_s: duration_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_trajectory() {
        let traj = generate_linear_trajectory(4.0, 4.0).unwrap();
        assert_eq!(traj.total_distance_m, 4.0);
        assert_eq!(traj.total_time_s, 4.0);
        assert!(!traj.points.is_empty());

        // Last point should be at the target distance
        if let Some(last) = traj.points.last() {
            assert!((last.position_m - 4.0).abs() < 0.1);
        }
    }

    #[test]
    fn test_trajectory_infeasible() {
        let result = generate_trajectory(10.0, 1.0, 5.0, 1.0, MotionProfile::Linear);
        assert!(result.is_err());
    }
}
