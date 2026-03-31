use std::process::Command;

use super::{Backend, Payload};

pub struct SystemBackend;

impl Backend for SystemBackend {
    fn send(&self, payload: &Payload) -> Result<(), String> {
        if cfg!(target_os = "macos") {
            send_darwin(payload)
        } else if cfg!(target_os = "linux") {
            send_linux(payload)
        } else {
            Err(format!("system backend: unsupported platform: {}", std::env::consts::OS))
        }
    }
}

fn send_darwin(payload: &Payload) -> Result<(), String> {
    let safe_title = payload.title.replace('\\', "\\\\").replace('"', "\\\"");
    let safe_body = payload.body.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(r#"display notification "{safe_body}" with title "{safe_title}""#);

    Command::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|e| format!("system backend: osascript failed: {e}"))?;
    Ok(())
}

fn send_linux(payload: &Payload) -> Result<(), String> {
    which("notify-send").ok_or("system backend: notify-send not found")?;

    Command::new("notify-send")
        .args([&payload.title, &payload.body])
        .output()
        .map_err(|e| format!("system backend: notify-send failed: {e}"))?;
    Ok(())
}

fn which(name: &str) -> Option<String> {
    Command::new("which")
        .arg(name)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}
