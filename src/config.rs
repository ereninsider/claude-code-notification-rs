use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub ntfy: NtfyConfig,
    #[serde(default)]
    pub system_notification: SystemNotificationConfig,
    #[serde(default)]
    pub sound: SoundConfig,
    #[serde(default)]
    pub custom_script: CustomScriptConfig,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct NtfyConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub server: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemNotificationConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for SystemNotificationConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SoundConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub on_notification: String,
    #[serde(default)]
    pub on_stop: String,
    #[serde(default)]
    pub on_stop_failure: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct CustomScriptConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub on_notification: String,
    #[serde(default)]
    pub on_stop: String,
    #[serde(default)]
    pub on_stop_failure: String,
}

fn default_true() -> bool {
    true
}

fn global_config_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".config/claude-code-notification/config.json"))
}

fn project_config_path(cwd: &str) -> PathBuf {
    Path::new(cwd).join(".claude-code-notification.json")
}

/// Merge a JSON file into an existing config. Fields present in the JSON overwrite;
/// missing fields are inherited from the base.
fn merge_file(base: &mut Config, path: &Path) {
    let Ok(data) = fs::read_to_string(path) else {
        return;
    };
    // Use serde_json::from_str into a Value, then selectively merge
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&data) else {
        eprintln!("config: invalid JSON in {}", path.display());
        return;
    };
    merge_section(&mut base.ntfy, value.get("ntfy"));
    merge_section(&mut base.system_notification, value.get("system_notification"));
    merge_section(&mut base.sound, value.get("sound"));
    merge_section(&mut base.custom_script, value.get("custom_script"));
}

fn merge_section<T: Serialize + for<'de> Deserialize<'de>>(target: &mut T, value: Option<&serde_json::Value>) {
    if let Some(v) = value {
        // Serialize current target to Value, merge incoming, deserialize back
        let mut base_val = serde_json::to_value(&*target).unwrap_or(serde_json::Value::Null);
        if let (Some(base_obj), Some(incoming_obj)) = (base_val.as_object_mut(), v.as_object()) {
            for (k, v) in incoming_obj {
                base_obj.insert(k.clone(), v.clone());
            }
        }
        if let Ok(merged) = serde_json::from_value(base_val) {
            *target = merged;
        }
    }
}

pub fn load(cwd: &str) -> Config {
    let mut cfg = Config::default();

    // Layer 1: global config
    if let Some(global_path) = global_config_path() {
        merge_file(&mut cfg, &global_path);
    }

    // Layer 2: project config
    merge_file(&mut cfg, &project_config_path(cwd));

    cfg
}
