mod comms;
mod llm;
mod motion;
mod parser;
mod robot;

use std::io::{self, Write};

use comms::esp_mock::send_to_esp;
use llm::ollama::query_llm;
use motion::kinematics::compute_motion;
use parser::command::RobotCommand;
use robot::config::RobotConfig;

#[tokio::main]
async fn main() {
    println!("Robot LLM Controller Started");
    println!("Type a command like: Move forward 5m");
    println!("Type 'exit' or 'quit' to stop");

    let config = RobotConfig::default();

    loop {
        print!("Enter command: ");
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

        if matches!(user_input.to_lowercase().as_str(), "exit" | "quit") {
            println!("Shutting down.");
            break;
        }

        match query_llm(user_input).await {
            Ok(llm_response) => {
                println!("LLM RAW: {llm_response}");

                let parsed = match RobotCommand::from_llm_response(&llm_response) {
                    Ok(command) => command,
                    Err(error) => {
                        eprintln!("Invalid JSON from LLM: {error}");
                        continue;
                    }
                };

                let motion = compute_motion(&parsed, &config);
                send_to_esp(&motion);
            }
            Err(error) => {
                eprintln!("Failed to query Ollama: {error}");
            }
        }
    }
}
