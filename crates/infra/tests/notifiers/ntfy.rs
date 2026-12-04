use rstest::rstest;
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_partial_json, header, method, path},
};
use yokoku_core::notifications::ports::{Notification, NotificationKind, NotificationLine, Notifier, NotifyError};
use yokoku_domain::{Live, Secret};
use yokoku_infra::notifiers::{NtfyClient, NtfySettings};

const TOPIC: &str = "yokoku-dev";
const IMAGE: &str = "https://image.tmdb.org/t/p/w1280/frieren.jpg";
const POSTER: &str = "https://image.tmdb.org/t/p/w342/frieren.jpg";
const LINK: &str = "https://yokoku.home.lan/series/1";

fn client(server: &MockServer, token: Option<&str>) -> NtfyClient {
    NtfyClient::new(Live::fixed(NtfySettings {
        url: format!("{}/", server.uri()),
        topic: Some(TOPIC.to_owned()),
        token: token.map(Secret::new),
    }))
}

fn notification(kind: NotificationKind, lines: Vec<String>) -> Notification {
    Notification {
        kind,
        title: "Frieren".to_owned(),
        summary: "Imported S01E05".to_owned(),
        lines: lines.into_iter().map(NotificationLine::Text).collect(),
        image: None,
        poster: None,
        link: None,
        test: false,
    }
}

fn imported() -> Notification {
    notification(NotificationKind::Imported, Vec::new())
}

#[rstest]
#[case::normal(NotificationKind::Imported, 3, "white_check_mark")]
#[case::high(NotificationKind::Failed, 4, "x")]
#[tokio::test]
async fn a_notification_is_published_to_the_topic_from_the_server_root(
    #[case] kind: NotificationKind,
    #[case] expected: u8,
    #[case] tag: &str,
) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("authorization", "Bearer tk_dev"))
        .and(body_json(json!({
            "topic": TOPIC,
            "title": "Frieren",
            "message": "Imported S01E05",
            "priority": expected,
            "tags": [tag],
        })))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client(&server, Some("tk_dev")).send(&notification(kind, Vec::new())).await.unwrap();
}

#[tokio::test]
async fn a_topic_without_a_token_is_published_without_credentials() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;

    client(&server, None).send(&imported()).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].headers.contains_key("authorization"));
}

#[rstest]
#[case::with_ntfy_error(
    ResponseTemplate::new(403).set_body_json(json!({"code": 40301, "http": 403, "error": "forbidden"})),
    "HTTP 403 Forbidden: forbidden"
)]
#[case::without_a_body(ResponseTemplate::new(502), "HTTP 502 Bad Gateway")]
#[tokio::test]
async fn a_refusal_carries_the_status_and_ntfy_error(#[case] response: ResponseTemplate, #[case] expected: &str) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(response).mount(&server).await;

    let error = client(&server, None).send(&imported()).await.unwrap_err();

    assert!(matches!(&error, NotifyError::Refused(reason) if reason == expected), "{error:?}");
}

#[tokio::test]
async fn nothing_is_published_without_a_topic() {
    let server = MockServer::start().await;
    let client = NtfyClient::new(Live::fixed(NtfySettings { url: server.uri(), ..NtfySettings::default() }));

    let error = client.send(&imported()).await.unwrap_err();

    assert!(matches!(error, NotifyError::NotConfigured), "{error:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unreachable_server_is_unavailable() {
    let settings = NtfySettings { url: "http://127.0.0.1:9".to_owned(), topic: Some(TOPIC.to_owned()), token: None };

    let error = NtfyClient::new(Live::fixed(settings)).send(&imported()).await.unwrap_err();

    assert!(matches!(error, NotifyError::Unavailable(_)), "{error:?}");
}

#[tokio::test]
async fn lines_past_ten_are_counted() {
    let server = MockServer::start().await;
    let lines: Vec<String> = (1..=12).map(|episode| format!("S01E{episode:02}")).collect();
    let listed = lines[..10].join("\n");
    Mock::given(method("POST"))
        .and(body_json(json!({
            "topic": TOPIC,
            "title": "Frieren",
            "message": format!("Imported S01E05\n{listed}\n…and 2 more"),
            "priority": 3,
            "tags": ["white_check_mark"],
        })))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client(&server, None).send(&notification(NotificationKind::Imported, lines)).await.unwrap();
}

#[tokio::test]
async fn an_item_notification_carries_its_images_and_opens_it_in_yokoku() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({
            "attach": IMAGE,
            "icon": POSTER,
            "click": LINK,
            "actions": [{"action": "view", "label": "Open in Yokoku", "url": LINK}],
        })))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let item = Notification {
        image: Some(IMAGE.to_owned()),
        poster: Some(POSTER.to_owned()),
        link: Some(LINK.to_owned()),
        ..imported()
    };
    client(&server, None).send(&item).await.unwrap();
}

#[tokio::test]
async fn without_images_or_link_the_body_has_no_attachment_icon_click_or_actions() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;

    client(&server, None).send(&imported()).await.unwrap();

    let body: serde_json::Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    for field in ["attach", "icon", "click", "actions"] {
        assert!(body.get(field).is_none(), "{body}");
    }
}

#[rstest]
#[case::imported(NotificationKind::Imported, "white_check_mark")]
#[case::downloaded(NotificationKind::Downloaded, "inbox_tray")]
#[case::grabbed(NotificationKind::Grabbed, "mag")]
#[case::needs_review(NotificationKind::NeedsReview, "warning")]
#[case::failed(NotificationKind::Failed, "x")]
#[tokio::test]
async fn a_notification_is_tagged_with_the_emoji_for_its_kind(#[case] kind: NotificationKind, #[case] tag: &str) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"tags": [tag]})))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client(&server, None).send(&notification(kind, Vec::new())).await.unwrap();
}

#[rstest]
#[case::grabbed(NotificationKind::Grabbed)]
#[case::downloaded(NotificationKind::Downloaded)]
#[tokio::test]
async fn a_grab_or_download_shows_only_the_poster(#[case] kind: NotificationKind) {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;

    let notification = Notification {
        image: Some(IMAGE.to_owned()),
        poster: Some(POSTER.to_owned()),
        ..notification(kind, Vec::new())
    };
    client(&server, None).send(&notification).await.unwrap();

    let body: serde_json::Value = server.received_requests().await.unwrap()[0].body_json().unwrap();
    assert_eq!((body.get("attach"), &body["icon"]), (None, &json!(POSTER)), "{body}");
}

#[rstest]
#[case::needs_review(NotificationKind::NeedsReview)]
#[case::failed(NotificationKind::Failed)]
#[tokio::test]
async fn an_import_to_look_at_opens_the_queue(#[case] kind: NotificationKind) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"actions": [{"action": "view", "label": "Open Queue", "url": LINK}]})))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let notification = Notification { link: Some(LINK.to_owned()), ..notification(kind, Vec::new()) };
    client(&server, None).send(&notification).await.unwrap();
}

#[tokio::test]
async fn a_test_notification_is_tagged_and_says_so_first() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({
            "message": "Test notification\nImported S01E05",
            "tags": ["white_check_mark", "test_tube"],
        })))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client(&server, None).send(&Notification { test: true, ..imported() }).await.unwrap();
}

#[rstest]
#[case::left_out_above_lines(vec!["Frieren.S01E05.mkv".to_owned()], "Frieren.S01E05.mkv")]
#[case::kept_without_lines(Vec::new(), "Import needs review")]
#[tokio::test]
async fn a_summary_that_repeats_the_title(#[case] lines: Vec<String>, #[case] message: &str) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(json!({"title": "Import needs review", "message": message})))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    let review = Notification {
        title: "Import needs review".to_owned(),
        summary: "Import needs review".to_owned(),
        ..notification(NotificationKind::NeedsReview, lines)
    };

    client(&server, None).send(&review).await.unwrap();
}
