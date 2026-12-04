use std::error::Error;

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub kind: NotificationKind,
    /// The item's name, like `Frieren (2023)`, or the kind's title when it is about no one item.
    pub title: String,
    /// One line, like `Imported 3 episodes`.
    pub summary: String,
    /// Every line, each once, in the order they arrived.
    pub lines: Vec<String>,
    /// The item's artwork, an absolute URL.
    pub image: Option<String>,
    /// The item or the queue in Yokoku, an absolute URL.
    pub link: Option<String>,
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
