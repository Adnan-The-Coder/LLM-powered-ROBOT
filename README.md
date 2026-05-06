# Omnidirectional Robot Automation

LLM-assisted robot motion planning and execution for a 3-motor omnidirectional chassis.

The system turns natural language commands such as "move 4 meters forward in 10 seconds" into validated motion plans, motor RPM targets, and ESP32 serial commands. It supports forward, backward, strafe, diagonal, and rotational movement with realistic kinematics and safety checks.

## What’s Included

- Omnidirectional inverse and direct kinematics for a 3-motor triangular chassis
- Motion feasibility validation with duration suggestions
- RPM and PWM conversion with acceleration limiting
- UART protocol and mock controller for ESP32 integration
- Encoder-based telemetry and execution validation
- Ollama-based natural language command parsing

## Quick Start

1. Install and start Ollama.
2. Pull a model such as TinyLlama with `ollama pull tinyllama`.
3. Run the application with `cargo run`.
4. Try commands like:

```text
move 4 meters forward in 10 seconds
strafe 1.5 meters right
rotate 90 degrees clockwise
move forward-left 2 meters
```

Type `config` to view the robot setup, `help` for examples, or `exit` to quit.

## Documentation

The full consolidated documentation is in [Docs.md](Docs.md). It includes:

- System architecture and hardware assumptions
- Kinematics and motion planning details
- Module-by-module implementation summary
- Setup, usage, troubleshooting, and validation notes

## Project Layout

- `src/main.rs` runs the full parse -> validate -> plan -> execute pipeline.
- `src/llm/ollama.rs` converts natural language into structured commands.
- `src/parser/command.rs` parses command JSON and optional motion fields.
- `src/motion/kinematics.rs` computes omnidirectional motor velocities.
- `src/motion/validator.rs` checks whether a command is physically achievable.
- `src/motion/motor_controller.rs` converts velocities to RPM and PWM.
- `src/comms/protocol.rs` defines the ESP32 command and feedback format.
- `src/comms/esp_serial.rs` handles real UART communication and simulation.
- `src/robot/config.rs` stores chassis and motor configuration.
- `src/robot/telemetry.rs` tracks encoder feedback and motion validation.

## Build

```bash
cargo build
```

## Run

```bash
cargo run
```

## Status

This codebase is currently set up as a realistic motion-control prototype with a clear path to ESP32-backed hardware execution.

Built by [Adnan](https://github.com/adnan-the-coder)
