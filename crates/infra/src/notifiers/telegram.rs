use std::{borrow::Cow, fmt::Write, time::Duration};

use async_trait::async_trait;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};
use yokoku_core::notifications::ports::{
    Notification, NotificationKind, NotificationLine, Notifier, NotifyError, Priority,
};
use yokoku_domain::{Live, Secret};

const TIMEOUT: Duration = Duration::from_secs(10);
/// Caption length `sendPhoto` accepts.
const CAPTION: usize = 1024;
/// Text length `sendMessage` accepts.
const MESSAGE: usize = 4096;
/// Lines shown as they are; more fold into an expandable quote.
const UNQUOTED: usize = 3;
/// The line atop a test notification.
const TEST_MARK: &str = "🧪 Test notification";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelegramSettings {
    /// The Bot API's address.
    pub url: String,
    /// The bot's token from BotFather; notifications are off while unset.
    pub token: Option<Secret>,
    /// The chat the bot writes to: a numeric id, or `@name` for a public channel. Notifications are
    /// off while unset.
    pub chat_id: Option<String>,
    /// The topic the bot writes to in a group with topics; the General topic while unset.
    pub topic_id: Option<i64>,
}

impl Default for TelegramSettings {
    fn default() -> Self {
        Self { url: "https://api.telegram.org".to_owned(), token: None, chat_id: None, topic_id: None }
    }
}

/// Sends notifications to a chat through a Telegram bot.
pub struct TelegramClient {
    http: reqwest::Client,
    settings: Live<TelegramSettings>,
}

impl TelegramClient {
    pub fn new(settings: Live<TelegramSettings>) -> Self {
        crate::tls::install_crypto_provider();
        let http = reqwest::Client::builder().timeout(TIMEOUT).build().expect("TLS backend initializes");
        Self { http, settings }
    }

    /// Posts `request` to the bot's address `bot`; the inner error is Telegram's refusal.
    async fn post(&self, bot: &str, request: &Request<'_>) -> Result<Result<(), Refused>, NotifyError> {
        let response = self
            .http
            .post(format!("{bot}/{}", request.content.method()))
            .json(request)
            .send()
            .await
            .map_err(|error| NotifyError::Unavailable(error.without_url().into()))?;
        let status = response.status();
        debug!(status = status.as_u16(), "telegram send");
        if status.is_success() {
            return Ok(Ok(()));
        }
        let reason = match response.json::<Refusal>().await {
            Ok(Refusal { description, parameters: Some(Parameters { migrate_to_chat_id: Some(chat) }) }) => {
                format!("HTTP {status}: {description}; its chat id is now {chat}")
            },
            Ok(refusal) => format!("HTTP {status}: {}", refusal.description),
            Err(_) => format!("HTTP {status}"),
        };
        Ok(Err(Refused { status, reason }))
    }
}

/// A Bot API request: a photo with a caption, or a text message.
#[derive(Serialize)]
struct Request<'a> {
    chat_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    parse_mode: &'static str,
    /// Delivered without a sound.
    disable_notification: bool,
    #[serde(flatten)]
    content: Content<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<Keyboard<'a>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Content<'a> {
    Photo { photo: &'a str, caption: String },
    Message { text: String, link_preview_options: LinkPreviewOptions },
}

impl Content<'_> {
    /// A text message without link previews.
    fn message(text: String) -> Self {
        Self::Message { text, link_preview_options: LinkPreviewOptions { is_disabled: true } }
    }

    fn method(&self) -> &'static str {
        match self {
            Self::Photo { .. } => "sendPhoto",
            Self::Message { .. } => "sendMessage",
        }
    }
}

#[derive(Serialize)]
struct LinkPreviewOptions {
    is_disabled: bool,
}

/// One inline button that opens a URL.
#[derive(Serialize)]
struct Keyboard<'a> {
    inline_keyboard: [[Button<'a>; 1]; 1],
}

impl<'a> Keyboard<'a> {
    fn open(kind: NotificationKind, url: &'a str) -> Self {
        Self { inline_keyboard: [[Button { text: super::open_label(kind), url }]] }
    }
}

#[derive(Serialize)]
struct Button<'a> {
    text: &'static str,
    url: &'a str,
}

#[derive(Deserialize)]
struct Refusal {
    description: String,
    parameters: Option<Parameters>,
}

#[derive(Deserialize)]
struct Parameters {
    /// The supergroup a group became; its id replaces the group's.
    migrate_to_chat_id: Option<i64>,
}

/// An error status Telegram answered with.
struct Refused {
    status: StatusCode,
    reason: String,
}

impl From<Refused> for NotifyError {
    fn from(refused: Refused) -> Self {
        Self::Refused(refused.reason)
    }
}

/// Escapes the characters Telegram's HTML parse mode reserves.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Length as Telegram counts it, in UTF-16 code units.
fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `text` cut to at most `limit` UTF-16 units, ending in `…` when cut.
fn truncate(text: &str, limit: usize) -> Cow<'_, str> {
    if units(text) <= limit {
        return Cow::Borrowed(text);
    }
    if limit == 0 {
        return Cow::Borrowed("");
    }
    let mut used = 0;
    let kept: String = text
        .chars()
        .take_while(|c| {
            used += c.len_utf16();
            used < limit
        })
        .collect();
    Cow::Owned(kept + "…")
}

/// A line as HTML, and the length of its visible text: a file in monospace, with why its import
/// failed in bold after a blank line.
fn html(line: &NotificationLine) -> (String, usize) {
    match line {
        NotificationLine::Text(text) => (escape(text), units(text)),
        NotificationLine::File { name, reason: None } => (format!("<code>{}</code>", escape(name)), units(name)),
        NotificationLine::File { name, reason: Some(reason) } => {
            let gap = "\n\n";
            let html = format!("<code>{}</code>{gap}<b>{}</b>", escape(name), escape(reason));
            (html, units(name) + units(gap) + units(reason))
        },
    }
}

/// The notification as HTML whose visible text is at most `limit` UTF-16 units: a line marking a
/// test, an emoji and the title in bold, linked to `title_link`, the summary, then the lines, in an
/// expandable quote when there are more than `UNQUOTED`; a blank line between each part. Lines that
/// don't fit are counted.
fn text(notification: &Notification, limit: usize, title_link: Option<&str>) -> String {
    let lines = &notification.lines;
    let more = |hidden: usize| format!("…and {hidden} more");
    let reserved = if lines.is_empty() { 0 } else { 1 + units(&more(lines.len())) };
    let emoji = match notification.kind {
        NotificationKind::Imported => "✅",
        NotificationKind::Downloaded => "📥",
        NotificationKind::Grabbed => "🔎",
        NotificationKind::NeedsReview => "⚠️",
        NotificationKind::Failed => "❌",
    };
    let mut text = String::new();
    let mut left = limit;
    if notification.test {
        _ = write!(text, "<i>{TEST_MARK}</i>\n\n");
        left = left.saturating_sub(units(TEST_MARK) + 2);
    }
    if !lines.is_empty() {
        left = left.saturating_sub(1);
    }
    left = left.saturating_sub(units(emoji) + 1);
    let title = truncate(&notification.title, left.saturating_sub(reserved));
    left -= units(&title);
    match title_link {
        Some(link) => _ = write!(text, "{emoji} <a href=\"{}\"><b>{}</b></a>", escape(link), escape(&title)),
        None => _ = write!(text, "{emoji} <b>{}</b>", escape(&title)),
    }
    let separator = if super::is_compact(notification.kind) { " · " } else { "\n" };
    let summary = truncate(&notification.summary, left.saturating_sub(reserved + units(separator)));
    if notification.summary != notification.title && !summary.is_empty() {
        left -= units(separator) + units(&summary);
        _ = write!(text, "{separator}{}", escape(&summary));
    }

    let rendered: Vec<(String, usize)> = lines.iter().map(html).collect();
    let fitting = |room: usize| {
        rendered
            .iter()
            .scan(0, |used, (_, length)| {
                *used += 1 + length;
                Some(*used)
            })
            .take_while(|&used| used <= room)
            .count()
    };
    let shown = if fitting(left) == lines.len() { lines.len() } else { fitting(left.saturating_sub(reserved)) };
    let mut body: Vec<String> = rendered.into_iter().take(shown).map(|(html, _)| html).collect();
    if shown < lines.len() {
        body.push(more(lines.len() - shown));
    }
    let body = body.join("\n");
    if lines.len() > UNQUOTED {
        _ = write!(text, "\n\n<blockquote expandable>{body}</blockquote>");
    } else if !body.is_empty() {
        _ = write!(text, "\n\n{body}");
    }
    text
}

#[async_trait]
impl Notifier for TelegramClient {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        let settings = self.settings.current();
        let (Some(token), Some(chat_id)) = (&settings.token, settings.chat_id.as_deref()) else {
            return Err(NotifyError::NotConfigured);
        };
        let bot = format!("{}/bot{}", settings.url.trim_end_matches('/'), token.expose());
        let compact = super::is_compact(notification.kind);
        let photo = notification.image.as_deref().filter(|_| !compact);
        let link = notification.link.as_deref();
        let rich = Request {
            chat_id,
            message_thread_id: settings.topic_id,
            parse_mode: "HTML",
            disable_notification: notification.kind.priority() == Priority::Normal,
            content: match photo {
                Some(photo) => Content::Photo { photo, caption: text(notification, CAPTION, None) },
                None => Content::message(text(notification, MESSAGE, link.filter(|_| compact))),
            },
            reply_markup: link.filter(|_| !compact).map(|link| Keyboard::open(notification.kind, link)),
        };
        match self.post(&bot, &rich).await? {
            Err(refused) if refused.status == StatusCode::BAD_REQUEST && (photo.is_some() || link.is_some()) => {
                warn!(reason = %refused.reason, "telegram refused the rich notification; sending it as text");
                let link = link.map(|link| format!("\n\n{link}")).unwrap_or_default();
                let mut text = text(notification, MESSAGE.saturating_sub(units(&link)), None);
                text.push_str(&escape(&link));
                let plain = Request { content: Content::message(text), reply_markup: None, ..rich };
                Ok(self.post(&bot, &plain).await??)
            },
            result => Ok(result?),
        }
    }
}
