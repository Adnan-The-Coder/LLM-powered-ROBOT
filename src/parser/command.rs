use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RobotCommand {
    pub action: String,
    pub direction: String,
    pub distance_meters: f32,
    /// Optional: execution duration in seconds. If specified, motion must complete in this time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f32>,
    /// Optional: rotation angle in degrees (for rotation commands)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation_degrees: Option<f32>,
}

impl RobotCommand {
    pub fn from_llm_response(raw: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let json_text = extract_json_object(raw).unwrap_or(raw).trim();

        // First try strict deserialization to catch correct responses quickly.
        if let Ok(cmd) = serde_json::from_str(json_text) {
            return Ok(cmd);
        }

        // Fallback: be permissive and accept alternate field names/shapes.
        let v: serde_json::Value = serde_json::from_str(json_text)
            .map_err(|e| Box::<dyn std::error::Error + Send + Sync>::from(e))?;

        let action = match v.get("action").and_then(serde_json::Value::as_str) {
            Some(s) => s.to_string(),
            None => return Err(Box::from("missing field `action".to_string())),
        };

        let direction = match v.get("direction").and_then(serde_json::Value::as_str) {
            Some(s) => s.to_string(),
            None => return Err(Box::from("missing field `direction".to_string())),
        };

        // Try multiple possible names and shapes for the distance value.
        let distance_f = || -> Option<f32> {
            // distance_meters: could be number or string
            if let Some(d) = v.get("distance_meters") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }

            // distance_meter: number, string, or object like {"value": 7}
            if let Some(d) = v.get("distance_meter") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
                if d.is_object() {
                    if let Some(val) = d.get("value") {
                        if let Some(n) = val.as_f64() { return Some(n as f32); }
                        if let Some(s) = val.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
                    }
                }
            }

            // British spelling or other variants
            if let Some(d) = v.get("distance_metres") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }

            None
        }();

        let distance_meters = match distance_f {
            Some(v) => v,
            None => return Err(Box::from("missing field `distance_meters".to_string())),
        };

        // Parse optional duration
        let duration_seconds = || -> Option<f32> {
            if let Some(d) = v.get("duration_seconds") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }
            if let Some(d) = v.get("duration") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }
            if let Some(d) = v.get("time_seconds") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }
            None
        }();

        // Parse optional rotation
        let rotation_degrees = || -> Option<f32> {
            if let Some(d) = v.get("rotation_degrees") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }
            if let Some(d) = v.get("rotation") {
                if let Some(n) = d.as_f64() { return Some(n as f32); }
                if let Some(s) = d.as_str() { if let Ok(n) = s.parse::<f32>() { return Some(n); } }
            }
            None
        }();

        Ok(RobotCommand {
            action,
            direction,
            distance_meters,
            duration_seconds,
            rotation_degrees,
        })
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
