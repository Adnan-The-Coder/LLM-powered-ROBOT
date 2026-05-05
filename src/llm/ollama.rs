use reqwest::Client;
use serde_json::json;

pub async fn query_llm(
    user_input: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new();

    let system_prompt = r#"
You are a robot command parser.
Return ONLY valid JSON with this shape:
{ "action": "move", "direction": "forward", "distance_meters": 5 }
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
