use std::{error::Error, fmt};

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub kind: NotificationKind,
    /// The item's name, like `Frieren (2023)`, or the kind's title when it is about no one item.
    pub title: String,
    /// One line, like `Imported 3 episodes`.
    pub summary: String,
    /// Every line, each once, in the order they arrived.
    pub lines: Vec<NotificationLine>,
    /// The item's artwork, an absolute URL.
    pub image: Option<String>,
    /// The item's poster, an absolute URL.
    pub poster: Option<String>,
    /// The item or the queue in Yokoku, an absolute URL.
    pub link: Option<String>,
    /// Sent from Settings to try the service.
    pub test: bool,
}

/// One line of a notification; shown as `name: reason` for a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotificationLine {
    Text(String),
    /// A file to import, with why its import failed.
    File {
        name: String,
        reason: Option<String>,
    },
}

impl fmt::Display for NotificationLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) | Self::File { name: text, reason: None } => f.write_str(text),
            Self::File { name, reason: Some(reason) } => write!(f, "{name}: {reason}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotificationKind {
    Imported,
    NeedsReview,
    Failed,
    Grabbed,
    Downloaded,
}

impl NotificationKind {
    pub fn priority(self) -> Priority {
        match self {
            Self::NeedsReview | Self::Failed => Priority::High,
            Self::Imported | Self::Grabbed | Self::Downloaded => Priority::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Priority {
    #[default]
    Normal,
    /// Asks for attention, such as an import that failed.
    High,
}

#[derive(Debug, thiserror::Error)]
pub enum NotifyError {
    #[error("notification service unavailable")]
    Unavailable(#[source] Box<dyn Error + Send + Sync>),
    #[error("notification service refused the notification: {0}")]
    Refused(String),
    #[error("no notification service configured")]
    NotConfigured,
}

#[async_trait]
pub trait Notifier: Send + Sync {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError>;
}
