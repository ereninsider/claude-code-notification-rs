use std::process::Command;

use super::{Backend, EventType, Payload};

pub struct SoundBackend {
    on_stop: String,
    on_notification: String,
    on_stop_failure: String,
}

impl SoundBackend {
    pub fn new(on_stop: &str, on_notification: &str, on_stop_failure: &str) -> Self {
        Self {
            on_stop: on_stop.to_string(),
            on_notification: on_notification.to_string(),
            on_stop_failure: on_stop_failure.to_string(),
        }
    }

    fn resolve_file(&self, event: EventType) -> Result<String, String> {
        let path = match event {
            EventType::Notification => &self.on_notification,
            EventType::StopFailure => {
                if !self.on_stop_failure.is_empty() {
                    &self.on_stop_failure
                } else {
                    &self.on_stop
                }
            }
            EventType::Stop => &self.on_stop,
        };
        Ok(path.to_string())
    }
}

fn default_sound_file() -> Result<String, String> {
    if cfg!(target_os = "macos") {
        Ok("/System/Library/Sounds/Glass.aiff".into())
    } else if cfg!(target_os = "linux") {
        if which("paplay").is_some() {
            Ok("/usr/share/sounds/freedesktop/stereo/bell.oga".into())
        } else if which("aplay").is_some() {
            Ok("/usr/share/sounds/freedesktop/stereo/bell.wav".into())
        } else {
            Err("sound backend: no audio player found for default sound".into())
        }
    } else {
        Err(format!("sound backend: unsupported platform: {}", std::env::consts::OS))
    }
}

fn which(name: &str) -> Option<String> {
    Command::new("which")
        .arg(name)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

impl Backend for SoundBackend {
    fn send(&self, payload: &Payload) -> Result<(), String> {
        let mut file_path = self.resolve_file(payload.event)?;
        if file_path.is_empty() {
            file_path = default_sound_file()?;
        }

        if cfg!(target_os = "macos") {
            Command::new("afplay")
                .arg(&file_path)
                .spawn()
                .map_err(|e| format!("sound backend: failed to start playback: {e}"))?;
        } else if cfg!(target_os = "linux") {
            let player = which("paplay")
                .or_else(|| which("aplay"))
                .ok_or("sound backend: no audio player found")?;
            Command::new(player)
                .arg(&file_path)
                .spawn()
                .map_err(|e| format!("sound backend: failed to start playback: {e}"))?;
        } else {
            return Err(format!("sound backend: unsupported platform: {}", std::env::consts::OS));
        }

        Ok(())
    }
}
