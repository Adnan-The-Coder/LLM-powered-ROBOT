use reqwest::Client;
use serde_json::json;

pub async fn query_llm(
    user_input: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new();

    let system_prompt = r#"
You are a robot command parser for an omnidirectional 3-wheel robot with Mechanum wheels.
You MUST RETURN EXACTLY one valid JSON object and NOTHING else.
Respond with valid JSON only — no explanations, no markdown, no surrounding text, and no code fences.

The robot can move in ANY direction and rotate. Parse the user's command into JSON with:
- "action": string (e.g., "move", "rotate", "strafe")
- "direction": string (one of: "forward", "backward", "left", "right", "forward_left", "forward_right", "backward_left", "backward_right", "clockwise", "counter_clockwise")
- "distance_meters": number (numeric value, e.g., 4.0) - required for movement, 0 for rotation
- "duration_seconds": number (optional, e.g., 10.0) - if specified, robot must complete motion in this time
- "rotation_degrees": number (optional, e.g., 90) - for rotation commands

Examples:
{"action":"move","direction":"forward","distance_meters":4.0,"duration_seconds":10.0}
{"action":"move","direction":"left","distance_meters":2.0}
{"action":"move","direction":"forward_left","distance_meters":3.0}
{"action":"rotate","direction":"clockwise","distance_meters":0,"rotation_degrees":90,"duration_seconds":5.0}
{"action":"strafe","direction":"right","distance_meters":1.5}

If you cannot interpret the command clearly, still return valid JSON with sensible defaults.
NOW PARSE THE USER COMMAND AND OUTPUT ONLY THE JSON OBJECT:
"#;

    let body = json!({
        "model": "tinyllama",
        "prompt": format!("{system_prompt}\nUser: {user_input}"),
        "stream": false,
        "format": "json",
        "options": {
            "temperature": 0
        }
    });

    let response = client
        .post("http://localhost:11434/api/generate")
        .json(&body)
        .send()
        .await?
        .error_for_status()?;

    let json: serde_json::Value = response.json().await?;
    let raw = json
        .get("response")
        .and_then(serde_json::Value::as_str)
        .ok_or("Ollama response did not contain a response string")?;

    Ok(raw.trim().to_string())
}
