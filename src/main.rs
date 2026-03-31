mod backend;
mod config;
mod notification;

use backend::{Backend, ntfy::NtfyBackend, script::ScriptBackend, sound::SoundBackend, system::SystemBackend};
use serde::Deserialize;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct HookEvent {
    hook_event_name: String,
    #[serde(default)]
    cwd: String,
    #[serde(default)]
    stop_hook_active: bool,
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{VERSION}");
        return;
    }

    let event: HookEvent = match serde_json::from_reader(std::io::stdin()) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("failed to decode hook event from stdin: {e}");
            return;
        }
    };

    // Guard against Stop hook infinite loop
    if event.hook_event_name == "Stop" && event.stop_hook_active {
        return;
    }

    let cfg = config::load(&event.cwd);
    let payload = notification::build(&event.hook_event_name, &event.cwd);

    let mut backends: Vec<Box<dyn Backend>> = Vec::new();

    if cfg.system_notification.enabled {
        backends.push(Box::new(SystemBackend));
    }

    if cfg.ntfy.enabled {
        match NtfyBackend::new(&cfg.ntfy.topic, &cfg.ntfy.server) {
            Ok(b) => backends.push(Box::new(b)),
            Err(e) => eprintln!("backend init error: {e}"),
        }
    }

    if cfg.sound.enabled {
        backends.push(Box::new(SoundBackend::new(
            &cfg.sound.on_stop,
            &cfg.sound.on_notification,
            &cfg.sound.on_stop_failure,
        )));
    }

    if cfg.custom_script.enabled {
        match ScriptBackend::new(
            &cfg.custom_script.on_stop,
            &cfg.custom_script.on_notification,
            &cfg.custom_script.on_stop_failure,
        ) {
            Ok(b) => backends.push(Box::new(b)),
            Err(e) => eprintln!("backend init error: {e}"),
        }
    }

    for b in &backends {
        if let Err(e) = b.send(&payload) {
            eprintln!("backend send error: {e}");
        }
    }
}
