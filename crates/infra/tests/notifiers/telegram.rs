use rstest::rstest;
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_partial_json, method, path},
};
use yokoku_core::notifications::ports::{Notification, NotificationKind, NotificationLine, Notifier, NotifyError};
use yokoku_domain::{Live, Secret};
use yokoku_infra::notifiers::{TelegramClient, TelegramSettings};

const TOKEN: &str = "123456:dev";
const CHAT: &str = "-1001234567890";
const IMAGE: &str = "https://image.tmdb.org/t/p/w1280/frieren.jpg";
const LINK: &str = "https://yokoku.home.lan/series/1";

fn settings(url: String) -> TelegramSettings {
    TelegramSettings { url, token: Some(Secret::new(TOKEN)), chat_id: Some(CHAT.to_owned()), topic_id: None }
}

fn client(server: &MockServer) -> TelegramClient {
    TelegramClient::new(Live::fixed(settings(format!("{}/", server.uri()))))
}

fn notification(kind: NotificationKind, title: &str, summary: &str, lines: &[&str]) -> Notification {
    Notification {
        kind,
        title: title.to_owned(),
        summary: summary.to_owned(),
        lines: lines.iter().map(|line| NotificationLine::Text((*line).to_owned())).collect(),
        image: None,
        poster: None,
        link: None,
        test: false,
    }
}

fn imported() -> Notification {
    notification(NotificationKind::Imported, "Frieren (2023)", "Imported S01E05", &[])
}

fn with(image: Option<&str>, link: Option<&str>) -> Notification {
    Notification { image: image.map(str::to_owned), link: link.map(str::to_owned), ..imported() }
}

fn button() -> Value {
    json!({"inline_keyboard": [[{"text": "Open in Yokoku", "url": LINK}]]})
}

fn sent() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": {}}))
}

fn bad_request() -> ResponseTemplate {
    ResponseTemplate::new(400).set_body_json(json!({
        "ok": false,
        "error_code": 400,
        "description": "Bad Request: wrong HTTP URL specified",
    }))
}

/// The text Telegram shows for `html`.
fn visible(html: &str) -> String {
    ["<b>", "</b>", "<i>", "</i>", "<code>", "</code>", "<blockquote expandable>", "</blockquote>"]
        .iter()
        .fold(html.to_owned(), |text, tag| text.replace(tag, ""))
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[tokio::test]
async fn an_item_notification_is_its_image_with_a_caption_and_a_button() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendPhoto")))
        .and(body_json(json!({
            "chat_id": CHAT,
            "photo": IMAGE,
            "caption": "✅ <b>Frieren (2023)</b>\nImported 2 episodes\n\nS01E05 · Phantoms of the Dead\nS01E06 · A Real Hero",
            "parse_mode": "HTML",
            "disable_notification": true,
            "reply_markup": button(),
        })))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let lines = ["S01E05 · Phantoms of the Dead", "S01E06 · A Real Hero"];
    let item = Notification {
        image: Some(IMAGE.to_owned()),
        link: Some(LINK.to_owned()),
        ..notification(NotificationKind::Imported, "Frieren (2023)", "Imported 2 episodes", &lines)
    };
    client(&server).send(&item).await.unwrap();
}

#[rstest]
#[case::imported_is_silent(NotificationKind::Imported, "✅", true)]
#[case::review_rings(NotificationKind::NeedsReview, "⚠️", false)]
#[tokio::test]
async fn without_image_or_link_a_message_is_sent_without_previews_or_buttons(
    #[case] kind: NotificationKind,
    #[case] emoji: &str,
    #[case] silent: bool,
) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendMessage")))
        .and(body_json(json!({
            "chat_id": CHAT,
            "text": format!("{emoji} <b>Frieren (2023)</b>\nImported 2 files\n\nS01E05\nS01E06"),
            "parse_mode": "HTML",
            "disable_notification": silent,
            "link_preview_options": {"is_disabled": true},
        })))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .send(&notification(kind, "Frieren (2023)", "Imported 2 files", &["S01E05", "S01E06"]))
        .await
        .unwrap();
}

#[rstest]
#[case::three_are_listed(3, "\n\nS01E01\nS01E02\nS01E03")]
#[case::more_fold_into_a_quote(4, "\n\n<blockquote expandable>S01E01\nS01E02\nS01E03\nS01E04</blockquote>")]
#[tokio::test]
async fn more_than_three_lines_fold_into_an_expandable_quote(#[case] count: u8, #[case] expected: &str) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(
            json!({"text": format!("✅ <b>Frieren (2023)</b>\nImported {count} episodes{expected}")}),
        ))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let lines = (1..=count).map(|episode| NotificationLine::Text(format!("S01E{episode:02}"))).collect();
    let batch = Notification { lines, summary: format!("Imported {count} episodes"), ..imported() };
    client(&server).send(&batch).await.unwrap();
}

/// Long lines naming episodes 1 to `count`, as files that failed to import when `files`.
fn long_lines(count: usize, files: bool) -> Vec<NotificationLine> {
    (1..=count)
        .map(|episode| format!("S01E{episode:03} · Tom & <Jerry> 🎬 {}", "long title ".repeat(4)))
        .map(|text| match files {
            false => NotificationLine::Text(text),
            true => NotificationLine::File { name: text, reason: Some("no space left on device".to_owned()) },
        })
        .collect()
}

#[rstest]
#[tokio::test]
async fn a_long_batch_fits_telegram_and_counts_the_lines_left_out(
    #[values((Some(IMAGE), "caption", 1024), (None, "text", 4096))] sent_as: (Option<&str>, &str, usize),
    #[values(false, true)] files: bool,
) {
    let (image, field, limit) = sent_as;
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(sent()).expect(1).mount(&server).await;
    let batch = Notification {
        lines: long_lines(300, files),
        summary: "Imported 300 episodes".to_owned(),
        test: true,
        ..with(image, None)
    };

    client(&server).send(&batch).await.unwrap();

    let body: Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    let html = body[field].as_str().unwrap();
    assert!(visible(html).encode_utf16().count() <= limit, "{html}");
    let shown = html.matches("S01E").count();
    assert!(shown > 0, "{html}");
    assert!(html.ends_with(&format!("…and {} more</blockquote>", 300 - shown)), "{html}");
}

#[rstest]
#[case::caption(Some(IMAGE), "caption", 1024)]
#[case::message(None, "text", 4096)]
#[tokio::test]
async fn a_title_too_long_is_cut_to_leave_room_for_the_count_of_lines(
    #[case] image: Option<&str>,
    #[case] field: &str,
    #[case] limit: usize,
) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(sent()).expect(1).mount(&server).await;
    let batch = Notification { title: "Frieren ".repeat(1000), lines: long_lines(1, false), ..with(image, None) };

    client(&server).send(&batch).await.unwrap();

    let body: Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    let html = body[field].as_str().unwrap();
    assert_eq!(visible(html).encode_utf16().count(), limit, "{html}");
    assert!(html.ends_with("\n\n…and 1 more"), "{html}");
}

#[tokio::test]
async fn a_long_batch_resent_as_text_fits_with_the_link() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendPhoto")))
        .respond_with(bad_request())
        .mount(&server)
        .await;
    Mock::given(method("POST")).and(path(format!("/bot{TOKEN}/sendMessage"))).respond_with(sent()).mount(&server).await;
    let batch = Notification { lines: long_lines(300, true), test: true, ..with(Some(IMAGE), Some(LINK)) };

    client(&server).send(&batch).await.unwrap();

    let body: Value = server.received_requests().await.unwrap()[1].body_json().unwrap();
    let html = body["text"].as_str().unwrap();
    assert!(visible(html).encode_utf16().count() <= 4096, "{html}");
    assert!(html.ends_with(&format!("more</blockquote>\n\n{LINK}")), "{html}");
}

#[tokio::test]
async fn a_summary_that_repeats_the_title_is_left_out() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(
            json!({"text": "❌ <b>Import failed</b>\n\nFrieren.S01E05.mkv: no space left on device"}),
        ))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let failed = notification(
        NotificationKind::Failed,
        "Import failed",
        "Import failed",
        &["Frieren.S01E05.mkv: no space left on device"],
    );
    client(&server).send(&failed).await.unwrap();
}

#[tokio::test]
async fn markup_in_the_notification_is_escaped() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"text": "✅ <b>Tom &amp; Jerry</b>\nImported\n\n&lt;i&gt;Tom.mkv&lt;/i&gt;"})))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let markup = notification(NotificationKind::Imported, "Tom & Jerry", "Imported", &["<i>Tom.mkv</i>"]);
    client(&server).send(&markup).await.unwrap();
}

#[rstest]
#[case::photo(with(Some(IMAGE), Some(LINK)))]
#[case::button(with(None, Some(LINK)))]
#[tokio::test]
async fn a_refused_photo_or_button_is_resent_as_text_with_the_link(#[case] rich: Notification) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"reply_markup": button()})))
        .respond_with(bad_request())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST")).and(path(format!("/bot{TOKEN}/sendMessage"))).respond_with(sent()).mount(&server).await;

    client(&server).send(&rich).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].url.path(), format!("/bot{TOKEN}/sendMessage"));
    assert_eq!(
        requests[1].body_json::<Value>().unwrap(),
        json!({
            "chat_id": CHAT,
            "text": format!("✅ <b>Frieren (2023)</b>\nImported S01E05\n\n{LINK}"),
            "parse_mode": "HTML",
            "disable_notification": true,
            "link_preview_options": {"is_disabled": true},
        })
    );
}

#[tokio::test]
async fn with_a_topic_the_notification_and_its_text_resend_go_to_the_topic() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"reply_markup": button()})))
        .respond_with(bad_request())
        .mount(&server)
        .await;
    Mock::given(method("POST")).respond_with(sent()).mount(&server).await;
    let topic = TelegramSettings { topic_id: Some(42), ..settings(server.uri()) };

    TelegramClient::new(Live::fixed(topic)).send(&with(Some(IMAGE), Some(LINK))).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    let topics: Vec<Value> =
        requests.iter().map(|request| request.body_json::<Value>().unwrap()["message_thread_id"].clone()).collect();
    assert_eq!(topics, [json!(42), json!(42)]);
}

#[rstest]
#[case::plain_with_telegram_description(
    imported(),
    bad_request(),
    "HTTP 400 Bad Request: Bad Request: wrong HTTP URL specified"
)]
#[case::group_upgraded_to_a_supergroup(
    imported(),
    ResponseTemplate::new(400).set_body_json(json!({
        "ok": false,
        "error_code": 400,
        "description": "Bad Request: group chat was upgraded to a supergroup chat",
        "parameters": {"migrate_to_chat_id": -1001234567890_i64},
    })),
    "HTTP 400 Bad Request: Bad Request: group chat was upgraded to a supergroup chat; its chat id is now -1001234567890"
)]
#[case::plain_without_a_body(imported(), ResponseTemplate::new(502), "HTTP 502 Bad Gateway")]
#[case::rich_not_a_bad_request(
    with(Some(IMAGE), Some(LINK)),
    ResponseTemplate::new(401).set_body_json(json!({"ok": false, "error_code": 401, "description": "Unauthorized"})),
    "HTTP 401 Unauthorized: Unauthorized"
)]
#[tokio::test]
async fn a_refusal_carries_the_status_and_telegram_description_without_a_resend(
    #[case] notification: Notification,
    #[case] response: ResponseTemplate,
    #[case] expected: &str,
) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(response).mount(&server).await;

    let error = client(&server).send(&notification).await.unwrap_err();

    assert!(matches!(&error, NotifyError::Refused(reason) if reason == expected), "{error:?}");
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[rstest]
#[case::without_a_token(TelegramSettings { token: None, ..settings(String::new()) })]
#[case::without_a_chat(TelegramSettings { chat_id: None, ..settings(String::new()) })]
#[tokio::test]
async fn nothing_is_sent_without_a_token_and_chat(#[case] unset: TelegramSettings) {
    let server = MockServer::start().await;
    let client = TelegramClient::new(Live::fixed(TelegramSettings { url: server.uri(), ..unset }));

    let error = client.send(&imported()).await.unwrap_err();

    assert!(matches!(error, NotifyError::NotConfigured), "{error:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unreachable_server_is_unavailable_without_the_token_in_the_error() {
    let client = TelegramClient::new(Live::fixed(settings("http://127.0.0.1:9".to_owned())));

    let error = client.send(&imported()).await.unwrap_err();

    assert!(matches!(error, NotifyError::Unavailable(_)), "{error:?}");
    let chain: Vec<String> = std::iter::successors(Some(&error as &dyn std::error::Error), |cause| cause.source())
        .map(|cause| cause.to_string())
        .collect();
    assert!(!chain.iter().any(|cause| cause.contains(TOKEN)), "{chain:?}");
}

#[rstest]
#[case::grabbed(NotificationKind::Grabbed, "🔎", "Grabbed")]
#[case::downloaded(NotificationKind::Downloaded, "📥", "Downloaded")]
#[tokio::test]
async fn a_grab_or_download_is_text_with_its_title_linked_and_no_image_or_button(
    #[case] kind: NotificationKind,
    #[case] emoji: &str,
    #[case] summary: &str,
) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendMessage")))
        .and(body_partial_json(json!({
            "text": format!("{emoji} <a href=\"{LINK}\"><b>Frieren (2023)</b></a> · {summary}\n\nS01E05 · Phantoms of the Dead"),
        })))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let notification = Notification {
        image: Some(IMAGE.to_owned()),
        link: Some(LINK.to_owned()),
        ..notification(kind, "Frieren (2023)", summary, &["S01E05 · Phantoms of the Dead"])
    };
    client(&server).send(&notification).await.unwrap();

    let body: Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    assert!(body.get("reply_markup").is_none(), "{body}");
}

#[rstest]
#[case::needs_review(NotificationKind::NeedsReview)]
#[case::failed(NotificationKind::Failed)]
#[tokio::test]
async fn an_import_to_look_at_opens_the_queue(#[case] kind: NotificationKind) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"reply_markup": {"inline_keyboard": [[{"text": "Open Queue", "url": LINK}]]}})))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let notification = Notification {
        link: Some(LINK.to_owned()),
        ..notification(kind, "Import failed", "Import failed", &["Frieren.S01E05.mkv"])
    };
    client(&server).send(&notification).await.unwrap();
}

#[tokio::test]
async fn a_test_notification_starts_with_a_line_saying_so() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({
            "text": "<i>🧪 Test notification</i>\n\n✅ <b>Frieren (2023)</b>\nImported S01E05",
        })))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    client(&server).send(&Notification { test: true, ..imported() }).await.unwrap();
}

#[tokio::test]
async fn a_file_is_monospace_with_why_its_import_failed_in_bold_below() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({
            "text": "❌ <b>Import failed</b>\n\n<code>Frieren - S01E05.mkv</code>\n\n<b>no space left on device</b>",
        })))
        .respond_with(sent())
        .expect(1)
        .mount(&server)
        .await;

    let failed = Notification {
        lines: vec![NotificationLine::File {
            name: "Frieren - S01E05.mkv".to_owned(),
            reason: Some("no space left on device".to_owned()),
        }],
        ..notification(NotificationKind::Failed, "Import failed", "Import failed", &[])
    };
    client(&server).send(&failed).await.unwrap();
}
