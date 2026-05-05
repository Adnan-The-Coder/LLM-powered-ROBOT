use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RobotCommand {
    pub action: String,
    pub direction: String,
    pub distance_meters: f32,
}

impl RobotCommand {
    pub fn from_llm_response(raw: &str) -> Result<Self, serde_json::Error> {
        let json_text = extract_json_object(raw).unwrap_or(raw).trim();
        serde_json::from_str(json_text)
    }
}

fn extract_json_object(raw: &str) -> Option<&str> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;

    if end <= start {
        return None;
    }

    Some(&raw[start..=end])
}
