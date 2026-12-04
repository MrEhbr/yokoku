use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, date},
};
use rstest::rstest;
use yokoku_core::{
    events::Subscriber,
    jobs::Job,
    library::ports::{ArtworkSource, MetadataError, MovieRepo, SeriesRepo},
    notifications::{
        NotificationSettings, Notifications,
        ports::{Notification, NotificationKind, NotificationLine, Notifier, NotifyError},
    },
};
use yokoku_domain::{
    Artwork, ArtworkKind, DownloadId, EpisodeSpan, ExternalId, FileTarget, ImportId, ItemFolder, ItemId, Live,
    MediaFileId, MonitorPreset, Movie, MovieId, MovieMetadata, Releases, Series, SeriesId, SeriesMetadata,
    SourceStatus,
    events::{DownloadCompleted, Event, FilesImported, ImportFailed, ImportNeedsReview, LinkedFile, TorrentAdded},
};
use yokoku_infra::db::Database;
use yokoku_test_support::{
    clock::TestClock,
    metadata::{movie_metadata, series_metadata},
};

const QUIET: SignedDuration = SignedDuration::from_secs(30);
const WEB_URL: &str = "https://yokoku.lan";

/// Records what it sends; can fail a number of sends, or be unconfigured.
#[derive(Default)]
struct RecordingNotifier {
    sent: Mutex<Vec<Notification>>,
    attempts: Mutex<u32>,
    failures_left: Mutex<u32>,
    unconfigured: Mutex<bool>,
}

impl RecordingNotifier {
    fn sent(&self) -> Vec<Notification> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl Notifier for RecordingNotifier {
    async fn send(&self, notification: &Notification) -> Result<(), NotifyError> {
        *self.attempts.lock().unwrap() += 1;
        if *self.unconfigured.lock().unwrap() {
            return Err(NotifyError::NotConfigured);
        }
        let mut failures_left = self.failures_left.lock().unwrap();
        if *failures_left > 0 {
            *failures_left -= 1;
            return Err(NotifyError::Unavailable("connection refused".into()));
        }
        self.sent.lock().unwrap().push(notification.clone());
        Ok(())
    }
}

/// Image servers that put every image under `https://img`.
struct ImageServers;

#[async_trait]
impl ArtworkSource for ImageServers {
    async fn fetch(&self, source: ExternalId, _kind: ArtworkKind, _path: &str) -> Result<Vec<u8>, MetadataError> {
        Err(MetadataError::NotFound(source))
    }

    async fn fetch_thumbnail(
        &self,
        source: ExternalId,
        _kind: ArtworkKind,
        _path: &str,
    ) -> Result<Vec<u8>, MetadataError> {
        Err(MetadataError::NotFound(source))
    }

    fn url(&self, _source: ExternalId, _kind: ArtworkKind, path: &str) -> Option<String> {
        Some(format!("https://img{path}"))
    }
}

struct Setup {
    clock: Arc<TestClock>,
    notifier: Arc<RecordingNotifier>,
    notifications: Notifications,
    frieren: SeriesId,
    dune: MovieId,
}

impl Setup {
    async fn handle(&self, event: impl Into<Event>) {
        self.notifications.handle(&event.into()).await.unwrap();
    }

    /// Moves the clock past the quiet period, then sends what is due.
    async fn send_after_quiet(&self) {
        self.clock.advance(QUIET);
        self.notifications.run().await.unwrap();
    }

    /// What was sent, without images and links.
    fn sent_text(&self) -> Vec<Notification> {
        let sent = self.notifier.sent().into_iter();
        sent.map(|notification| Notification { image: None, poster: None, link: None, ..notification }).collect()
    }

    /// An import of `episodes` of season 1 of Frieren, a file each.
    fn episodes(&self, episodes: impl IntoIterator<Item = u16>) -> FilesImported {
        imported(
            episodes
                .into_iter()
                .map(|episode| LinkedFile {
                    file: MediaFileId::generate(),
                    path: format!("/tv/Frieren (2023)/Season 01/Frieren (2023) - S01E{episode:02}.mkv").into(),
                    target: FileTarget::Episodes {
                        series: self.frieren,
                        span: EpisodeSpan::new(1, episode, episode).unwrap(),
                    },
                })
                .collect(),
        )
    }

    fn dune_imported(&self) -> FilesImported {
        imported(vec![LinkedFile {
            file: MediaFileId::generate(),
            path: "/movies/Dune (2021)/Dune (2021).mkv".into(),
            target: FileTarget::Movie(self.dune),
        }])
    }
}

async fn setup() -> Setup {
    setup_with(NotificationSettings::default(), None).await
}

/// Frieren has twelve episodes in season 1, named `Episode N` but for the untitled fifth, weekly
/// from 2023-09-29 with the last two not aired yet, and a backdrop and poster; Dune only a poster.
async fn setup_with(settings: NotificationSettings, web_url: Option<&str>) -> Setup {
    let db = Database::open_in_memory().await.unwrap();
    let season: Vec<Option<Date>> = (0..12)
        .map(|week| {
            Some(if week < 10 {
                date(2023, 9, 29) + SignedDuration::from_hours(24 * 7 * week)
            } else {
                date(2027, 1, 1)
            })
        })
        .collect();
    let artwork = Artwork {
        poster: Some("/frieren-poster.jpg".into()),
        backdrop: Some("/frieren-backdrop.jpg".into()),
        logo: None,
    };
    let mut frieren = Series::new(
        SeriesMetadata { artwork, ..series_metadata(209867, "Frieren", SourceStatus::Returning, &[(1, &season)]) },
        ItemFolder::new("/tv".into(), "Frieren (2023)".into()).unwrap(),
        MonitorPreset::All,
        date(2023, 9, 29),
        Timestamp::UNIX_EPOCH,
    );
    frieren.seasons[0].episodes[4].title.clear();
    let artwork = Artwork { poster: Some("/dune-poster.jpg".into()), ..Artwork::default() };
    let mut dune = Movie::new(
        MovieMetadata { artwork, ..movie_metadata(438631, "Dune", Releases::default()) },
        ItemFolder::new("/movies".into(), "Dune (2021)".into()).unwrap(),
        true,
        Timestamp::UNIX_EPOCH,
    );
    SeriesRepo::save(&db, &mut frieren).await.unwrap();
    MovieRepo::save(&db, &mut dune).await.unwrap();
    let clock = Arc::new(TestClock::default());
    let notifier = Arc::new(RecordingNotifier::default());
    let notifications = Notifications::new(
        notifier.clone(),
        Arc::new(db.clone()),
        Arc::new(db),
        Arc::new(ImageServers),
        Live::fixed(settings),
        Live::fixed(web_url.map(str::to_owned)),
        clock.clone(),
    );
    Setup { clock, notifier, notifications, frieren: frieren.id, dune: dune.id }
}

fn imported(files: Vec<LinkedFile>) -> FilesImported {
    FilesImported { import: ImportId::generate(), download: Some(DownloadId::generate()), files, sources: Vec::new() }
}

fn grabbed(name: &str, item: Option<ItemId>) -> TorrentAdded {
    TorrentAdded { download: DownloadId::generate(), name: name.into(), item }
}

fn downloaded(name: &str, item: Option<ItemId>, season: Option<u16>) -> DownloadCompleted {
    DownloadCompleted { download: DownloadId::generate(), name: name.into(), content_path: name.into(), item, season }
}

fn needs_review(file: &str) -> ImportNeedsReview {
    ImportNeedsReview { import: ImportId::generate(), source: format!("/downloads/{file}").into() }
}

/// A notification without an image or link.
fn notification(kind: NotificationKind, title: &str, summary: &str, lines: &[&str]) -> Notification {
    Notification {
        kind,
        title: title.to_owned(),
        summary: summary.to_owned(),
        lines: texts(lines),
        image: None,
        poster: None,
        link: None,
        test: false,
    }
}

fn texts(lines: &[&str]) -> Vec<NotificationLine> {
    lines.iter().map(|line| NotificationLine::Text((*line).to_owned())).collect()
}

fn file(name: &str, reason: Option<&str>) -> NotificationLine {
    NotificationLine::File { name: name.to_owned(), reason: reason.map(str::to_owned) }
}

#[tokio::test]
async fn a_season_imported_at_once_is_one_notification() {
    let setup = setup().await;

    setup.handle(setup.episodes(1..=3)).await;
    setup.send_after_quiet().await;

    assert_eq!(
        setup.sent_text(),
        [notification(
            NotificationKind::Imported,
            "Frieren (2023)",
            "Imported 3 episodes",
            &["S01E01 · Episode 1", "S01E02 · Episode 2", "S01E03 · Episode 3"]
        )]
    );
}

#[tokio::test]
async fn imports_of_one_series_merge_until_none_arrives_for_the_quiet_period() {
    let setup = setup().await;
    let wait = |seconds| setup.clock.advance(SignedDuration::from_secs(seconds));

    setup.handle(setup.episodes([1])).await;
    wait(20);
    setup.notifications.run().await.unwrap();
    setup.handle(setup.episodes([2])).await;
    wait(20);
    setup.notifications.run().await.unwrap();
    let before_quiet = setup.notifier.sent();
    wait(10);
    setup.notifications.run().await.unwrap();

    assert!(before_quiet.is_empty(), "{before_quiet:?}");
    assert_eq!(
        setup.sent_text(),
        [notification(
            NotificationKind::Imported,
            "Frieren (2023)",
            "Imported 2 episodes",
            &["S01E01 · Episode 1", "S01E02 · Episode 2"]
        )]
    );
}

#[tokio::test]
async fn each_kind_about_each_item_is_its_own_notification_oldest_first() {
    let setup = setup().await;

    setup.handle(setup.episodes([1])).await;
    setup.handle(grabbed("Frieren S01E02 1080p", Some(ItemId::Series(setup.frieren)))).await;
    setup.handle(setup.dune_imported()).await;
    setup.send_after_quiet().await;

    assert_eq!(
        setup.sent_text(),
        [
            notification(NotificationKind::Imported, "Frieren (2023)", "Imported", &["S01E01 · Episode 1"]),
            notification(NotificationKind::Grabbed, "Frieren (2023)", "Grabbed", &["S01E02 · Episode 2"]),
            notification(NotificationKind::Imported, "Dune", "Imported", &[]),
        ]
    );
}

#[rstest]
#[case::named_episode(|setup: &Setup| setup.episodes([4]).into(), "Imported", &["S01E04 · Episode 4"])]
#[case::untitled_episode(|setup: &Setup| setup.episodes([5]).into(), "Imported", &["S01E05"])]
#[case::episode_not_in_the_series(|setup: &Setup| setup.episodes([30]).into(), "Imported", &["S01E30"])]
#[case::multi_episode_file(
    |setup: &Setup| {
        let span = EpisodeSpan::new(1, 1, 2).unwrap();
        let target = FileTarget::Episodes { series: setup.frieren, span };
        imported(vec![LinkedFile { file: MediaFileId::generate(), path: "/tv/a.mkv".into(), target }]).into()
    },
    "Imported 2 episodes",
    &["S01E01 · Episode 1", "S01E02 · Episode 2"]
)]
#[case::grabbed_release(
    |setup: &Setup| grabbed("Frieren.S01E04.1080p.WEB-DL-GROUP", Some(ItemId::Series(setup.frieren))).into(),
    "Grabbed",
    &["S01E04 · Episode 4"]
)]
#[case::downloaded_season_pack(
    |setup: &Setup| downloaded("Frieren S01 1080p", Some(ItemId::Series(setup.frieren)), Some(1)).into(),
    "Downloaded",
    &["Season 1"]
)]
#[case::downloaded_without_a_season(
    |setup: &Setup| downloaded("Frieren Complete 1080p", Some(ItemId::Series(setup.frieren)), None).into(),
    "Downloaded",
    &[]
)]
#[tokio::test]
async fn a_series_notification_lists_episodes_by_their_library_names(
    #[case] event: fn(&Setup) -> Event,
    #[case] summary: &str,
    #[case] lines: &[&str],
) {
    let setup = setup().await;

    setup.handle(event(&setup)).await;
    setup.send_after_quiet().await;

    let sent = setup.sent_text();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!((sent[0].title.as_str(), sent[0].summary.as_str()), ("Frieren (2023)", summary));
    assert_eq!(sent[0].lines, texts(lines));
}

#[rstest]
#[case::imported(|setup: &Setup| setup.dune_imported().into(), NotificationKind::Imported, "Imported")]
#[case::grabbed(
    |setup: &Setup| grabbed("Dune.2021.2160p.UHD.BluRay-GROUP", Some(ItemId::Movie(setup.dune))).into(),
    NotificationKind::Grabbed,
    "Grabbed"
)]
#[tokio::test]
async fn a_movie_notification_lists_nothing(
    #[case] event: fn(&Setup) -> Event,
    #[case] kind: NotificationKind,
    #[case] summary: &str,
) {
    let setup = setup().await;

    setup.handle(event(&setup)).await;
    setup.send_after_quiet().await;

    assert_eq!(setup.sent_text(), [notification(kind, "Dune", summary, &[])]);
}

#[rstest]
#[case::needs_review(
    needs_review("Frieren.S01E05.mkv").into(),
    Notification {
        lines: vec![file("Frieren.S01E05.mkv", None)],
        ..notification(NotificationKind::NeedsReview, "Import needs review", "Import needs review", &[])
    }
)]
#[case::failed(
    ImportFailed {
        import: ImportId::generate(),
        source: "/downloads/Frieren.S01E05.mkv".into(),
        reason: "no space left on device".into(),
    }
    .into(),
    Notification {
        lines: vec![file("Frieren.S01E05.mkv", Some("no space left on device"))],
        ..notification(NotificationKind::Failed, "Import failed", "Import failed", &[])
    }
)]
#[case::grabbed(
    grabbed("Frieren S01 1080p", None).into(),
    notification(NotificationKind::Grabbed, "Grabbed", "Grabbed", &["Frieren S01 1080p"])
)]
#[case::downloaded(
    downloaded("Frieren S01 1080p", None, None).into(),
    notification(NotificationKind::Downloaded, "Downloaded", "Downloaded", &["Frieren S01 1080p"])
)]
#[case::removed_item(
    grabbed("Frieren S01 1080p", Some(ItemId::Series(SeriesId::generate()))).into(),
    notification(NotificationKind::Grabbed, "Grabbed", "Grabbed", &["Frieren S01 1080p"])
)]
#[tokio::test]
async fn an_event_about_no_item_in_the_library_is_titled_by_its_kind(
    #[case] event: Event,
    #[case] expected: Notification,
) {
    let setup = setup().await;

    setup.handle(event).await;
    setup.send_after_quiet().await;

    assert_eq!(setup.notifier.sent(), [expected]);
}

#[rstest]
#[case::backdrop(
    |setup: &Setup| setup.episodes([1]).into(),
    Some("https://img/frieren-backdrop.jpg"),
    Some("https://img/frieren-poster.jpg")
)]
#[case::poster_without_a_backdrop(
    |setup: &Setup| setup.dune_imported().into(),
    Some("https://img/dune-poster.jpg"),
    Some("https://img/dune-poster.jpg")
)]
#[case::no_item(|_: &Setup| needs_review("a.mkv").into(), None, None)]
#[tokio::test]
async fn the_image_is_the_backdrop_or_poster_and_the_poster_is_sent_too(
    #[case] event: fn(&Setup) -> Event,
    #[case] image: Option<&str>,
    #[case] poster: Option<&str>,
) {
    let setup = setup().await;

    setup.handle(event(&setup)).await;
    setup.send_after_quiet().await;

    let sent = &setup.notifier.sent()[0];
    assert_eq!((sent.image.as_deref(), sent.poster.as_deref()), (image, poster));
}

#[rstest]
#[case::without_a_web_url(None, |setup: &Setup| setup.episodes([1]).into(), |_: &Setup| None)]
#[case::series(
    Some(WEB_URL),
    |setup: &Setup| setup.episodes([1]).into(),
    |setup: &Setup| Some(format!("{WEB_URL}/series/{}", setup.frieren))
)]
#[case::movie_with_a_trailing_slash(
    Some("https://yokoku.lan/"),
    |setup: &Setup| setup.dune_imported().into(),
    |setup: &Setup| Some(format!("{WEB_URL}/movies/{}", setup.dune))
)]
#[case::queue(Some(WEB_URL), |_: &Setup| needs_review("a.mkv").into(), |_: &Setup| Some(format!("{WEB_URL}/queue")))]
#[case::grab_of_no_item(Some(WEB_URL), |_: &Setup| grabbed("Frieren S01 1080p", None).into(), |_: &Setup| None)]
#[tokio::test]
async fn the_link_opens_the_item_or_queue_in_yokoku(
    #[case] web_url: Option<&str>,
    #[case] event: fn(&Setup) -> Event,
    #[case] link: fn(&Setup) -> Option<String>,
) {
    let setup = setup_with(NotificationSettings::default(), web_url).await;

    setup.handle(event(&setup)).await;
    setup.send_after_quiet().await;

    assert_eq!(setup.notifier.sent()[0].link, link(&setup));
}

#[tokio::test]
async fn a_line_repeated_in_one_batch_is_listed_once() {
    let setup = setup().await;

    setup.handle(setup.episodes([1])).await;
    setup.handle(setup.episodes([1, 2])).await;
    setup.send_after_quiet().await;

    assert_eq!(setup.sent_text()[0].lines, texts(&["S01E01 · Episode 1", "S01E02 · Episode 2"]));
}

#[tokio::test]
async fn a_switched_off_kind_does_not_notify() {
    let setup = setup_with(NotificationSettings { imported: false, ..NotificationSettings::default() }, None).await;

    setup.handle(setup.episodes([1])).await;
    setup.handle(grabbed("Frieren S01E02", None)).await;
    setup.send_after_quiet().await;

    assert_eq!(setup.sent_text(), [notification(NotificationKind::Grabbed, "Grabbed", "Grabbed", &["Frieren S01E02"])]);
}

#[tokio::test]
async fn every_line_is_sent_for_the_notifier_to_trim() {
    let setup = setup().await;

    setup.handle(setup.episodes(1..=12)).await;
    setup.send_after_quiet().await;

    let sent = setup.sent_text();
    assert_eq!(sent[0].summary, "Imported 12 episodes");
    assert_eq!(sent[0].lines.len(), 12, "{:?}", sent[0].lines);
}

#[tokio::test]
async fn a_failed_send_is_tried_again_with_what_arrived_meanwhile() {
    let setup = setup().await;
    *setup.notifier.failures_left.lock().unwrap() = 1;

    setup.handle(setup.episodes([1])).await;
    setup.clock.advance(QUIET);
    let failed = setup.notifications.run().await;
    setup.handle(setup.episodes([2])).await;
    setup.send_after_quiet().await;

    assert!(failed.is_err());
    assert_eq!(
        setup.sent_text(),
        [notification(
            NotificationKind::Imported,
            "Frieren (2023)",
            "Imported 2 episodes",
            &["S01E01 · Episode 1", "S01E02 · Episode 2"]
        )]
    );
}

#[tokio::test]
async fn a_notification_is_dropped_after_five_failed_sends() {
    let setup = setup().await;
    *setup.notifier.failures_left.lock().unwrap() = u32::MAX;

    setup.handle(setup.episodes([1])).await;
    for _ in 0..6 {
        setup.clock.advance(QUIET);
        _ = setup.notifications.run().await;
    }

    assert_eq!(*setup.notifier.attempts.lock().unwrap(), 5);
}

#[tokio::test]
async fn without_a_notification_service_waiting_notifications_are_dropped() {
    let setup = setup().await;
    *setup.notifier.unconfigured.lock().unwrap() = true;

    setup.handle(setup.episodes([1])).await;
    setup.send_after_quiet().await;
    *setup.notifier.unconfigured.lock().unwrap() = false;
    setup.send_after_quiet().await;

    assert!(setup.notifier.sent().is_empty());
}

#[tokio::test]
async fn samples_are_one_of_each_kind_about_the_series_that_aired_last() {
    let setup = setup_with(NotificationSettings::default(), None).await;

    let samples = setup.notifications.samples(Some("http://yokoku.lan")).await.unwrap();

    let about_frieren = |notification| Notification {
        image: Some("https://img/frieren-backdrop.jpg".to_owned()),
        poster: Some("https://img/frieren-poster.jpg".to_owned()),
        link: Some(format!("http://yokoku.lan/series/{}", setup.frieren)),
        ..notification
    };
    let about_the_queue =
        |notification| Notification { link: Some("http://yokoku.lan/queue".to_owned()), ..notification };
    let sample_file = "Frieren (2023) - S01E10.mkv";
    assert_eq!(
        samples,
        [
            about_frieren(notification(
                NotificationKind::Imported,
                "Frieren (2023)",
                "Imported 5 episodes",
                &[
                    "S01E06 · Episode 6",
                    "S01E07 · Episode 7",
                    "S01E08 · Episode 8",
                    "S01E09 · Episode 9",
                    "S01E10 · Episode 10"
                ]
            )),
            about_frieren(notification(
                NotificationKind::Grabbed,
                "Frieren (2023)",
                "Grabbed",
                &["S01E10 · Episode 10"]
            )),
            about_frieren(notification(NotificationKind::Downloaded, "Frieren (2023)", "Downloaded", &["Season 1"])),
            about_the_queue(Notification {
                lines: vec![file(sample_file, None)],
                ..notification(NotificationKind::NeedsReview, "Import needs review", "Import needs review", &[])
            }),
            about_the_queue(Notification {
                lines: vec![file(sample_file, Some("no space left on device"))],
                ..notification(NotificationKind::Failed, "Import failed", "Import failed", &[])
            }),
        ]
    );
    assert!(setup.notifier.sent().is_empty());
}

#[tokio::test]
async fn samples_are_about_a_movie_while_no_series_has_aired() {
    let setup = setup().await;
    setup.clock.advance(SignedDuration::from_hours(-24 * 365 * 4));

    let samples = setup.notifications.samples(None).await.unwrap();

    let titles: Vec<_> =
        samples.iter().map(|sample| (sample.kind, sample.title.as_str(), sample.lines.clone())).collect();
    assert_eq!(
        titles,
        [
            (NotificationKind::Imported, "Dune", vec![]),
            (NotificationKind::Grabbed, "Dune", vec![]),
            (NotificationKind::Downloaded, "Dune", vec![]),
            (NotificationKind::NeedsReview, "Import needs review", vec![file("Dune.mkv", None)]),
            (NotificationKind::Failed, "Import failed", vec![file("Dune.mkv", Some("no space left on device"))]),
        ]
    );
}

#[tokio::test]
async fn an_empty_library_has_no_samples() {
    let db = Database::open_in_memory().await.unwrap();
    let notifications = Notifications::new(
        Arc::new(RecordingNotifier::default()),
        Arc::new(db.clone()),
        Arc::new(db),
        Arc::new(ImageServers),
        Live::fixed(NotificationSettings::default()),
        Live::fixed(None),
        Arc::new(TestClock::default()),
    );

    assert_eq!(notifications.samples(None).await.unwrap(), []);
}
