# Robot LLM Control System (Rust + Ollama)

This project simulates a robotics command pipeline:

User input -> TinyLlama via Ollama -> structured JSON -> Rust motion math -> simulated ESP32 command

## Prerequisites

1. Install Ollama.
2. Pull the model with `ollama pull tinyllama`.
3. Start Ollama with `ollama serve`.

## Run

```bash
cargo run
```

Type commands like:

```text
Move forward 5m
```

Type `exit` or `quit` to leave the loop.

## Project Layout

- `src/llm/ollama.rs` handles the Ollama API call.
- `src/parser/command.rs` defines and parses structured robot commands.
- `src/motion/kinematics.rs` turns a command into a motion plan.
- `src/robot/config.rs` stores robot hardware parameters.
- `src/comms/esp_mock.rs` prints the simulated ESP32 command.
