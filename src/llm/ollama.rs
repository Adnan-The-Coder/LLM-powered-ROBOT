use reqwest::Client;
use serde_json::json;

pub async fn query_llm(
    user_input: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new();

    let system_prompt = r#"
You are a robot command parser. You MUST RETURN EXACTLY one JSON object and NOTHING else.
Respond with valid JSON only — no explanations, no markdown, no surrounding text, and no code fences.
The JSON MUST contain exactly these keys with these types:
- "action": string (e.g., "move")
- "direction": string (one of "forward", "backward", "left", "right")
- "distance_meters": number (meters as a numeric value, e.g., 5)

Return the JSON object in compact form (no pretty-printing). Example:
{"action":"move","direction":"forward","distance_meters":5}

If you cannot interpret the user's command, still return a valid JSON object but set a sensible default numeric value for "distance_meters" (e.g., 0).
Now parse the user's command below and output only the JSON object.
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
