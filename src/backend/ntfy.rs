use super::{Backend, Payload};

pub struct NtfyBackend {
    topic: String,
    server: String,
}

impl NtfyBackend {
    pub fn new(topic: &str, server: &str) -> Result<Self, String> {
        if topic.is_empty() {
            return Err("ntfy backend: topic not configured".into());
        }
        let server = if server.is_empty() {
            "https://ntfy.sh".to_string()
        } else {
            server.to_string()
        };
        Ok(Self { topic: topic.to_string(), server })
    }
}

impl Backend for NtfyBackend {
    fn send(&self, payload: &Payload) -> Result<(), String> {
        let url = format!("{}/{}", self.server.trim_end_matches('/'), self.topic);

        ureq::post(&url)
            .header("Title", &payload.title)
            .send(&payload.body)
            .map_err(|e| format!("ntfy backend: request failed: {e}"))?;

        Ok(())
    }
}
