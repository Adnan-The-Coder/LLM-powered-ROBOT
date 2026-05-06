mod comms;
mod llm;
mod motion;
mod parser;
mod robot;
mod utils;

use std::io::{self, Write};

use comms::esp_serial::ESP32Mock;
use llm::ollama::query_llm;
use motion::kinematics::direction_to_velocities;
use motion::motor_controller::{rpm_to_pwm_unsigned, clamp_motor_velocities};
use motion::validator::validate_motion;
use parser::command::RobotCommand;
use robot::config::RobotConfig;
use utils::types::{MotorCommand, RobotMotionCommand, RobotError};
use comms::protocol::{ESP32Command, MotorSpec, MOTION_VELOCITY};

#[tokio::main]
async fn main() {
    println!("===========================================");
    println!("Robot LLM Controller - Omnidirectional v2.0");
    println!("===========================================");
    println!("Hardware: 3x Mechanum wheels (triangular chassis)");
    println!("Motors: 775 planetary motors with DM42 encoders");
    println!("Type a command like: Move 4 meters forward in 10 seconds");
    println!("Type 'exit' or 'quit' to stop");
    println!("Type 'config' to show robot configuration");
    println!("Type 'help' for more commands");
    println!("===========================================\n");

    let config = RobotConfig::default();
    let mut esp32_mock = ESP32Mock::new();
    let mut cmd_counter = 1u32;

    loop {
        print!(">> ");
        if let Err(error) = io::stdout().flush() {
            eprintln!("Failed to flush stdout: {error}");
            continue;
        }

        let mut input = String::new();
        if let Err(error) = io::stdin().read_line(&mut input) {
            eprintln!("Failed to read input: {error}");
            continue;
        }

        let user_input = input.trim();
        if user_input.is_empty() {
            continue;
        }

        match user_input.to_lowercase().as_str() {
            "exit" | "quit" => {
                println!("Shutting down. Goodbye!");
                break;
            }
            "config" => {
                print_config(&config);
                continue;
            }
            "help" => {
                print_help();
                continue;
            }
            _ => {}
        }

        // Process command through LLM
        match query_llm(user_input).await {
            Ok(llm_response) => {
                println!("\n[LLM Output]: {}", llm_response);

                // Parse LLM response into RobotCommand
                match RobotCommand::from_llm_response(&llm_response) {
                    Ok(command) => {
                        println!("[Parsed Command]:");
                        println!("  Action: {}", command.action);
                        println!("  Direction: {}", command.direction);
                        println!("  Distance: {:.2}m", command.distance_meters);
                        if let Some(duration) = command.duration_seconds {
                            println!("  Duration: {:.2}s", duration);
                        } else {
                            println!("  Duration: Not specified (will use max speed)");
                        }

                        // Validate motion feasibility
                        let validation = validate_motion(&command, &config);
                        println!("\n[Feasibility Check]:");
                        println!("  Status: {}", if validation.is_feasible { "✓ FEASIBLE" } else { "✗ INFEASIBLE" });
                        println!("  Message: {}", validation.reason);
                        if let Some(suggested) = validation.suggested_duration_s {
                            println!("  Suggested duration: {:.2}s (at max speed)", suggested);
                        }

                        if validation.is_feasible {
                            // Execute motion
                            match execute_motion(&command, &config, &mut esp32_mock, &mut cmd_counter).await {
                                Ok(_) => {
                                    println!("\n[✓ Motion Executed Successfully]");
                                }
                                Err(e) => {
                                    println!("\n[✗ Motion Execution Failed]: {}", e);
                                }
                            }
                        } else {
                            println!("\n[✗ Command rejected due to feasibility issues]");
                        }
                    }
                    Err(error) => {
                        eprintln!("Failed to parse LLM response: {error}");
                        eprintln!("Raw response: {llm_response}");
                    }
                }
            }
            Err(error) => {
                eprintln!("Failed to query Ollama: {error}");
                eprintln!("Make sure Ollama is running: 'ollama serve'");
            }
        }

        println!();
    }
}

/// Execute a motion command
async fn execute_motion(
    command: &RobotCommand,
    config: &RobotConfig,
    esp32: &mut ESP32Mock,
    cmd_counter: &mut u32,
) -> Result<(), RobotError> {
    // Determine execution time
    let duration_s = if let Some(d) = command.duration_seconds {
        d
    } else {
        // Use maximum speed
        config.min_duration_for_distance(command.distance_meters)
    };

    println!("\n[Motion Planning]:");
    println!("  Final Duration: {:.2}s", duration_s);

    // Get required velocity
    let required_velocity = command.distance_meters / duration_s;
    println!("  Required Velocity: {:.3} m/s", required_velocity);

    // Get motor velocities for this direction
    let motor_velocities = direction_to_velocities(&command.direction, required_velocity, config)?;

    // Clamp to motor limits
    let clamped_velocities = clamp_motor_velocities(&motor_velocities, config)?;

    println!("\n[Motor Velocities (m/s)]:");
    for (i, vel) in clamped_velocities.iter().enumerate() {
        println!("  Motor {}: {:.3} m/s", i + 1, vel);
    }

    // Convert to RPM
    let mut motor_commands = Vec::new();
    println!("\n[Motor Commands (RPM)]:");

    for (i, velocity) in clamped_velocities.iter().enumerate() {
        let rpm = motion::motor_controller::velocity_to_rpm(*velocity, config);
        let pwm = rpm_to_pwm_unsigned(rpm, config.motors[i].max_rpm)?;

        println!("  Motor {}: {} RPM (PWM: {})", i + 1, rpm as i32, pwm);

        motor_commands.push(MotorCommand {
            motor_id: config.motors[i].id,
            target_rpm: rpm,
            ramp_time_ms: config.min_ramp_time_ms,
            feedback_enabled: true,
        });
    }

    // Build ESP32 command
    let esp32_cmd = ESP32Command {
        cmd_id: *cmd_counter,
        motion_type: MOTION_VELOCITY,
        motor_count: config.motors.len() as u8,
        motors: motor_commands
            .iter()
            .map(|mc| MotorSpec {
                id: mc.motor_id,
                target_rpm: mc.target_rpm as i16,
                ramp_time_ms: mc.ramp_time_ms as u16,
                feedback_enabled: mc.feedback_enabled as u8,
            })
            .collect(),
        duration_ms: (duration_s * 1000.0) as u32,
        checksum: 0,
    };

    *cmd_counter += 1;

    println!("\n[Sending to ESP32]:");
    println!("  Command ID: {}", esp32_cmd.cmd_id);
    println!("  Duration: {}ms", esp32_cmd.duration_ms);

    // Send to ESP32 (mock for now)
    esp32.send_command(&esp32_cmd)?;

    // Get feedback
    println!("\n[Receiving Feedback]:");
    let feedback = esp32.receive_feedback()?;
    println!("  Status: {}", if feedback.status == 1 { "Complete" } else { "Executing" });
    println!("  Timestamp: {}ms", feedback.timestamp_ms);

    println!("\n[Motor Feedback]:");
    for motor_fb in feedback.motors.iter() {
        println!(
            "  Motor {}: {} RPM, {} ticks, Error: {}",
            motor_fb.id, motor_fb.current_rpm, motor_fb.encoder_ticks, motor_fb.error_code
        );
    }

    // Validate execution
    let total_distance: f32 = feedback
        .motors
        .iter()
        .zip(config.motors.iter())
        .map(|(fb, motor)| {
            config.encoder_ticks_to_distance(motor.id, fb.encoder_ticks)
        })
        .sum::<f32>()
        / feedback.motors.len() as f32;

    println!("\n[Execution Results]:");
    println!("  Expected Distance: {:.2}m", command.distance_meters);
    println!("  Estimated Distance: {:.2}m", total_distance);
    
    let error = (total_distance - command.distance_meters).abs();
    let tolerance = command.distance_meters * config.position_tolerance_percent / 100.0;
    println!("  Distance Error: {:.2}m (Tolerance: ±{:.2}m)", error, tolerance);
    println!("  Status: {}", if error <= tolerance { "✓ PASS" } else { "⚠ WARNING" });

    Ok(())
}

fn print_config(config: &RobotConfig) {
    println!("\n========== Robot Configuration ==========");
    println!("Chassis:");
    println!("  Wheel Diameter: {:.2}m", config.chassis.wheel_diameter_m);
    println!("  Wheel Circumference: {:.3}m", config.wheel_circumference());
    println!("  Chassis Radius: {:.2}m", config.chassis.chassis_radius_m);
    println!("  Motor Count: {}", config.motors.len());

    println!("\nMotors:");
    for motor in &config.motors {
        println!(
            "  Motor {}: Angle={}°, Max RPM={}, Encoder={}CPR",
            motor.id, motor.position_angle_deg, motor.max_rpm, motor.encoder_cpr
        );
    }

    println!("\nPerformance:");
    println!("  Max Velocity: {:.3} m/s", config.max_velocity_mps());
    println!("  Max Acceleration: {:.2} m/s²", config.max_acceleration_mps2);
    println!("  Min Ramp Time: {} ms", config.min_ramp_time_ms);
    println!("  Position Tolerance: {:.1}%", config.position_tolerance_percent);
    
    println!("\nDirection Capabilities:");
    println!("  • Forward, Backward");
    println!("  • Left, Right (Strafe)");
    println!("  • Diagonals (Forward-Left, Forward-Right, Backward-Left, Backward-Right)");
    println!("  • In-place Rotation (Clockwise, Counter-clockwise)");
    println!("========================================\n");
}

fn print_help() {
    println!("\n========== Command Help ==========");
    println!("Examples:");
    println!("  move 4 meters forward in 10 seconds");
    println!("  move 2m left");
    println!("  rotate 90 degrees clockwise");
    println!("  strafe 1.5 meters right in 3 seconds");
    println!("\nBuilt-in Commands:");
    println!("  config - Show robot configuration");
    println!("  help   - Show this help message");
    println!("  exit   - Exit the program");
    println!("=================================\n");
}
