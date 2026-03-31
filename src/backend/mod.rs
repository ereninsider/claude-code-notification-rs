pub mod ntfy;
pub mod script;
pub mod sound;
pub mod system;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    Stop,
    Notification,
    StopFailure,
}

impl EventType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Stop" => Some(Self::Stop),
            "Notification" => Some(Self::Notification),
            "StopFailure" => Some(Self::StopFailure),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stop => "Stop",
            Self::Notification => "Notification",
            Self::StopFailure => "StopFailure",
        }
    }
}

pub struct Payload {
    pub title: String,
    pub body: String,
    pub event: EventType,
    pub hostname: String,
    pub project: String,
}

pub trait Backend {
    fn send(&self, payload: &Payload) -> Result<(), String>;
}
