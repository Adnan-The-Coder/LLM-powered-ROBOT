# Omnidirectional Robot Automation Documentation

## 1. Overview

This project is an LLM-assisted robot control system for a 3-motor omnidirectional chassis. It transforms natural language commands into structured motion requests, validates whether the request is physically possible, computes motor targets, and sends execution commands to an ESP32-based motor controller.

The system is designed for a triangular Mechanum-wheel platform with:

- Raspberry Pi for orchestration and high-level planning
- ESP32 for PWM generation, encoder reading, and safety checks
- 3x 775 motors with DM42 encoders
- 3x BTS7960 motor drivers
- UART communication at 115200 baud

## 2. Goal

The main goal is to move from a prototype simulation into realistic robot automation. The codebase now supports:

- Forward and backward movement
- Left and right strafe movement
- Diagonal motion
- In-place rotation
- Time-based motion commands such as "move 4 meters forward in 10 seconds"
- Execution checks against motor limits and chassis geometry

## 3. System Architecture

The runtime flow is:

1. User enters a natural language command.
2. Ollama converts the command into structured JSON.
3. The parser maps JSON into a `RobotCommand`.
4. The validator checks if the motion is feasible.
5. Kinematics computes per-motor velocities.
6. The motor controller converts velocity into RPM and PWM.
7. The serial layer sends the command to the ESP32.
8. Feedback returns encoder data and status.
9. Telemetry validates the executed motion.

## 4. Hardware Model

### Chassis

- Triangular layout with 120 degree spacing
- Chassis radius: 0.15 m
- Three Mechanum wheels

### Motors

- 3x 775 planetary motors
- Default max RPM: 120
- Default gear ratio: 1:1
- DM42 encoder resolution: 42 CPR

### Motor Control

- BTS7960 H-bridge drivers
- PWM duty cycle range: 0 to 255
- Recommended PWM frequency: 16 kHz

### Communication

- Raspberry Pi to ESP32 over UART
- JSON-based command and feedback payloads
- CRC8 checksum support for integrity checking

## 5. Motion Model

The robot uses omnidirectional kinematics. For each motor, the system computes a contribution from the requested translational and rotational motion.

The inverse kinematics model used by the codebase is:

$$
v_{motor_i} = v_x \cdot \sin(\theta_i + 45^\circ) + v_y \cdot \cos(\theta_i + 45^\circ) + \omega \cdot R
$$

Where:

- $v_x$ is motion along the X axis
- $v_y$ is motion along the Y axis
- $\omega$ is angular velocity
- $R$ is chassis radius
- $\theta_i$ is the motor position angle

The model supports both inverse and direct kinematics, allowing the system to compute motor outputs and also verify estimated motion from feedback.

## 6. Motion Planning

The system includes three motion profile styles:

- Linear: simplest profile, useful for simulation and simple checks
- Trapezoidal: realistic acceleration, cruise, deceleration behavior
- S-curve: smoothest profile with jerk-limited transitions

Motion feasibility validation checks whether the requested distance and duration can be achieved under the current limits. If not, the system suggests a more realistic duration based on maximum velocity and acceleration constraints.

## 7. Execution Pipeline

The application follows this control sequence:

```text
User input
  -> Ollama parsing
  -> JSON command parsing
  -> Motion feasibility validation
  -> Kinematics calculation
  -> RPM and PWM conversion
  -> ESP32 command serialization
  -> UART transmission
  -> Encoder feedback reception
  -> Execution validation
```

## 8. Key Rust Modules

### `src/main.rs`

Coordinates the full pipeline from input to feedback validation.

### `src/llm/ollama.rs`

Defines the prompt and response shape for turning natural language into motion commands.

### `src/parser/command.rs`

Parses structured commands and supports optional time and rotation fields.

### `src/motion/kinematics.rs`

Implements omnidirectional inverse and direct kinematics.

### `src/motion/motor_controller.rs`

Converts wheel velocities into RPM and PWM, and clamps motor outputs to safe limits.

### `src/motion/trajectory.rs`

Generates linear, trapezoidal, and S-curve motion trajectories.

### `src/motion/validator.rs`

Checks whether a command is physically achievable and returns guidance when it is not.

### `src/comms/protocol.rs`

Defines the ESP32 command and feedback message format.

### `src/comms/esp_serial.rs`

Provides real serial communication plus a mock mode for testing.

### `src/robot/config.rs`

Stores motor, wheel, and chassis specifications.

### `src/robot/telemetry.rs`

Tracks encoder feedback and compares actual motion with expected motion.

## 9. Configuration Summary

The default configuration uses:

- 3 motors
- 100 mm wheel diameter
- 0.15 m chassis radius
- 120 RPM motor limit
- 42 CPR encoders
- 0.5 m/s² max acceleration
- 5 percent position tolerance
- 500 ms minimum ramp time

## 10. Example Commands

### Basic movement

```text
move forward 5 meters
move backward 3 meters
move left 2 meters
move right 1.5 meters
```

### Diagonal movement

```text
move forward-left 2 meters
move forward-right 3 meters
move backward-left 2 meters
move backward-right 2.5 meters
```

### Time-constrained movement

```text
move 4 meters forward in 10 seconds
move 2 meters left in 5 seconds
travel 3 meters right in 2 seconds
```

### Rotation

```text
rotate 90 degrees clockwise
rotate 180 degrees counter-clockwise
spin 360 degrees
```

## 11. Validation and Safety

The runtime validates:

- Maximum achievable velocity
- Maximum acceleration
- Command duration feasibility
- Motor RPM clamping
- Encoder feedback consistency
- Execution tolerances

If a command is not feasible, the system reports why and suggests a safer duration.

## 12. Quick Start

1. Install Rust.
2. Install Ollama and pull TinyLlama.
3. Start Ollama with `ollama serve`.
4. Run `cargo run` in the project root.
5. Try a motion command such as `move 4 meters forward in 10 seconds`.

## 13. Troubleshooting

- If the LLM fails, confirm that Ollama is running.
- If a motion command is rejected, the requested speed is likely above the configured maximum.
- If real hardware does not respond, verify the ESP32 firmware and UART port settings.
- If encoder feedback looks wrong, check wiring, motor direction, and encoder counts.

## 14. Migration Notes

The codebase has been upgraded from a prototype motion simulation into a realistic motion execution architecture. The remaining work for full hardware deployment is ESP32 firmware implementation, physical wiring, and calibration against the actual drivetrain.

## 15. File Index

- [README.md](README.md) - Main project entry point
- [ARCHITECTURE_OMNIDIRECTIONAL.md](ARCHITECTURE_OMNIDIRECTIONAL.md) - Detailed architecture
- [IMPLEMENTATION_SUMMARY.md](IMPLEMENTATION_SUMMARY.md) - Implementation breakdown
- [QUICK_START.md](QUICK_START.md) - Setup and usage guide
- [README_OMNIDIRECTIONAL.md](README_OMNIDIRECTIONAL.md) - Package summary

## 16. Status

The Rust application compiles successfully and includes the full software-side motion pipeline. Hardware execution now depends on the ESP32 firmware and real drivetrain integration.