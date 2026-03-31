use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use super::{Backend, EventType, Payload};

pub struct ScriptBackend {
    on_stop: String,
    on_notification: String,
    on_stop_failure: String,
}

impl ScriptBackend {
    pub fn new(on_stop: &str, on_notification: &str, on_stop_failure: &str) -> Result<Self, String> {
        if on_stop.is_empty() && on_notification.is_empty() && on_stop_failure.is_empty() {
            return Err("script backend: at least one script path must be configured".into());
        }
        Ok(Self {
            on_stop: on_stop.to_string(),
            on_notification: on_notification.to_string(),
            on_stop_failure: on_stop_failure.to_string(),
        })
    }

    fn resolve_script(&self, event: EventType) -> &str {
        match event {
            EventType::Notification => &self.on_notification,
            EventType::StopFailure => {
                if !self.on_stop_failure.is_empty() {
                    &self.on_stop_failure
                } else {
                    &self.on_stop
                }
            }
            EventType::Stop => &self.on_stop,
        }
    }
}

impl Backend for ScriptBackend {
    fn send(&self, payload: &Payload) -> Result<(), String> {
        let script_path = self.resolve_script(payload.event);
        if script_path.is_empty() {
            return Ok(());
        }

        let meta = fs::metadata(script_path)
            .map_err(|e| format!("script backend: file not found: {script_path}: {e}"))?;

        if meta.permissions().mode() & 0o111 == 0 {
            return Err(format!("script backend: not executable: {script_path}"));
        }

        Command::new(script_path)
            .env("CCN_EVENT", payload.event.as_str())
            .env("CCN_HOSTNAME", &payload.hostname)
            .env("CCN_PROJECT", &payload.project)
            .output()
            .map_err(|e| format!("script backend: execution failed: {script_path}: {e}"))?;

        Ok(())
    }
}
