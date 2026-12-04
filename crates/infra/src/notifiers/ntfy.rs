use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::debug;
use yokoku_core::notifications::ports::{Notification, NotificationKind, Notifier, NotifyError, Priority};
use yokoku_domain::{Live, Secret};

const TIMEOUT: Duration = Duration::from_secs(10);
/// Lines a message lists; the rest are counted.
const LISTED: usize = 10;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NtfySettings {
    /// Server address: the public `https://ntfy.sh` or a self-hosted one.
    pub url: String,
    /// Notifications are off while unset.
    pub topic: Option<String>,
    /// An access token, for a topic that needs one.
    pub token: Option<Secret>,
}

impl Default for NtfySettings {
    fn default() -> Self {
        Self { url: "https://ntfy.sh".to_owned(), topic: None, token: None }
    }
}

/// Publishes notifications to a topic on an ntfy server.
pub struct NtfyClient {
    http: reqwest::Client,
    settings: Live<NtfySettings>,
}

impl NtfyClient {
    pub fn new(settings: Live<NtfySettings>) -> Self {
        crate::tls::install_crypto_provider();
        let http = reqwest::Client::builder().timeout(TIMEOUT).build().expect("TLS backend initializes");
        Self { http, settings }
    }
}

/// A message as ntfy publishes it from JSON, posted to the server's root.
#[derive(Serialize)]
struct Message<'a> {
    topic: &'a str,
    title: &'a str,
    message: &'a str,
    /// 1 to 5; ntfy's default is 3.
    priority: u8,
    /// Emoji shortcodes shown before the title.
    tags: Vec<&'static str>,
    /// An image URL the clients show as a picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    attach: Option<&'a str>,
    /// An image URL the clients show next to the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<&'a str>,
    /// Opened on tap.
    #[serde(skip_serializing_if = "Option::is_none")]
    click: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    actions: Vec<Action<'a>>,
}

/// A button that opens a URL.
#[derive(Serialize)]
struct Action<'a> {
    action: &'static str,
    label: &'static str,
    url: &'a str,
}

impl<'a> Action<'a> {
    fn open(kind: NotificationKind, url: &'a str) -> Self {
        Self { action: "view", label: super::open_label(kind), url }
    }
}

#[derive(Deserialize)]
struct Refusal {
    error: String,
}

#[async_trait]
impl Notifier for NtfyClient {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        let settings = self.settings.current();
        let topic = settings.topic.as_deref().ok_or(NotifyError::NotConfigured)?;
        let mut text = message(notification);
        if notification.test {
            text.insert_str(0, "Test notification\n");
        }
        let message = Message {
            topic,
            title: &notification.title,
            message: &text,
            priority: match notification.kind.priority() {
                Priority::Normal => 3,
                Priority::High => 4,
            },
            tags: [match notification.kind {
                NotificationKind::Imported => "white_check_mark",
                NotificationKind::Downloaded => "inbox_tray",
                NotificationKind::Grabbed => "mag",
                NotificationKind::NeedsReview => "warning",
                NotificationKind::Failed => "x",
            }]
            .into_iter()
            .chain(notification.test.then_some("test_tube"))
            .collect(),
            attach: notification.image.as_deref().filter(|_| !super::is_compact(notification.kind)),
            icon: notification.poster.as_deref(),
            click: notification.link.as_deref(),
            actions: notification
                .link
                .as_deref()
                .map(|link| Action::open(notification.kind, link))
                .into_iter()
                .collect(),
        };
        let mut request = self.http.post(format!("{}/", settings.url.trim_end_matches('/'))).json(&message);
        if let Some(token) = &settings.token {
            request = request.bearer_auth(token.expose());
        }
        let response = request.send().await.map_err(|error| NotifyError::Unavailable(error.into()))?;
        let status = response.status();
        debug!(status = status.as_u16(), "ntfy publish");
        if status.is_success() {
            return Ok(());
        }
        let reason = match response.json::<Refusal>().await {
            Ok(refusal) => format!("HTTP {status}: {}", refusal.error),
            Err(_) => format!("HTTP {status}"),
        };
        Err(NotifyError::Refused(reason))
    }
}

/// The summary unless it repeats the title above lines, then up to `LISTED` lines and a count of the
/// rest.
fn message(notification: &Notification) -> String {
    let lines = &notification.lines;
    let summary =
        (notification.summary != notification.title || lines.is_empty()).then(|| notification.summary.clone());
    summary
        .into_iter()
        .chain(lines.iter().take(LISTED).map(ToString::to_string))
        .chain((lines.len() > LISTED).then(|| format!("…and {} more", lines.len() - LISTED)))
        .collect::<Vec<_>>()
        .join("\n")
}
