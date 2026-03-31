use std::path::Path;

use crate::backend::{EventType, Payload};

pub fn build(event_name: &str, cwd: &str) -> Payload {
    let hostname = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_default();

    let project = Path::new(cwd)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let title = match event_name {
        "Stop" => "Claude Finished",
        "Notification" => "Claude Needs Input",
        "StopFailure" => "Claude Error",
        _ => "Claude Notification",
    };

    let body = format!("[{hostname}] Project: {project}");

    Payload {
        title: title.to_string(),
        body,
        event: EventType::from_str(event_name).unwrap_or(EventType::Stop),
        hostname,
        project,
    }
}
