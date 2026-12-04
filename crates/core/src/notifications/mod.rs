//! Notifications about the library, sent through a `Notifier`.

pub mod ports;

use std::{
    collections::{HashMap, hash_map::Entry},
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp, civil::Date};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};
use yokoku_domain::{
    Artwork, ArtworkKind, Clock, EpisodeRef, EpisodeSpan, ExternalId, FileTarget, ItemId, ItemName, Live, Movie,
    Series, StorageError,
    events::{DownloadCompleted, Event, FilesImported, ImportFailed, ImportNeedsReview, TorrentAdded},
};

use self::ports::{Notification, NotificationKind, NotificationLine, Notifier, NotifyError};
use crate::{
    events::{HandlerError, Subscriber},
    jobs::{Job, JobError},
    library::ports::{ArtworkSource, MovieRepo, SeriesRepo},
    media::detect::{EpisodeHint, ParsedName},
};

/// A notification waits this long without another of its kind about the same item before it is
/// sent.
const QUIET: SignedDuration = SignedDuration::from_secs(30);
/// Sends tried before a notification is dropped.
const ATTEMPTS: u32 = 5;
/// Episodes a sample notification lists.
const SAMPLE_EPISODES: usize = 5;

/// Which events notify.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct NotificationSettings {
    /// Files placed in the library.
    pub imported: bool,
    pub needs_review: bool,
    pub failed: bool,
    /// Torrents added to the download client.
    pub grabbed: bool,
    /// Torrents that finished downloading.
    pub downloaded: bool,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self { imported: true, needs_review: true, failed: true, grabbed: true, downloaded: true }
    }
}

/// Notifies about imports, imports that need review or failed, and torrents grabbed or
/// downloaded. Those of one kind about one item go out as one notification once `QUIET` passes
/// without another; they wait in memory, so a stop loses the ones not sent yet.
pub struct Notifications {
    notifier: Arc<dyn Notifier>,
    series: Arc<dyn SeriesRepo>,
    movies: Arc<dyn MovieRepo>,
    artwork: Arc<dyn ArtworkSource>,
    settings: Live<NotificationSettings>,
    /// The address Yokoku is opened at; notifications link to it when set.
    web_url: Live<Option<String>>,
    clock: Arc<dyn Clock>,
    /// In the order they started.
    pending: Mutex<Vec<Batch>>,
}

impl NotificationKind {
    /// The title of a notification about no one item; for imports, grabs and downloads also the
    /// word a summary starts with.
    fn title(self) -> &'static str {
        match self {
            Self::Imported => "Imported",
            Self::NeedsReview => "Import needs review",
            Self::Failed => "Import failed",
            Self::Grabbed => "Grabbed",
            Self::Downloaded => "Downloaded",
        }
    }

    /// The summary of a notification of `count` lines.
    fn many(self, count: usize) -> String {
        match self {
            Self::Imported => format!("Imported {count} files"),
            Self::NeedsReview => format!("{count} imports need review"),
            Self::Failed => format!("{count} imports failed"),
            Self::Grabbed => format!("Grabbed {count} torrents"),
            Self::Downloaded => format!("Downloaded {count} torrents"),
        }
    }
}

/// A series or movie in the library.
enum Item {
    Series(Series),
    Movie(Movie),
}

impl Item {
    fn id(&self) -> ItemId {
        match self {
            Self::Series(series) => ItemId::Series(series.id),
            Self::Movie(movie) => ItemId::Movie(movie.id),
        }
    }

    fn name(&self) -> String {
        match self {
            Self::Series(series) => ItemName::new(&series.title, series.year).to_string(),
            Self::Movie(movie) => ItemName::new(&movie.title, movie.year).to_string(),
        }
    }

    fn series(&self) -> Option<&Series> {
        match self {
            Self::Series(series) => Some(series),
            Self::Movie(_) => None,
        }
    }

    fn artwork(&self) -> (ExternalId, &Artwork) {
        match self {
            Self::Series(series) => (series.source, &series.artwork),
            Self::Movie(movie) => (movie.source, &movie.artwork),
        }
    }
}

/// What an event is about, before its item is looked up.
enum Subject {
    Episodes(EpisodeSpan),
    /// A torrent's name, and the season of its files whose names give none.
    Torrent(String, Option<u16>),
    /// A file to import, and why its import failed.
    File(String, Option<String>),
    Movie,
}

impl Subject {
    /// `item` is `None` for an event about no item in the library.
    fn lines(self, item: Option<&Item>) -> Vec<Line> {
        match (self, item) {
            (Self::Episodes(span), Some(Item::Series(series))) => {
                span.refs().map(|episode| Line::episode(episode, Some(series))).collect()
            },
            (Self::Episodes(span), _) => span.refs().map(|episode| Line::episode(episode, None)).collect(),
            (Self::Torrent(name, _), None) => vec![Line::Text(name)],
            (Self::Torrent(name, season), Some(Item::Series(series))) => {
                match ParsedName::parse(Path::new(&name)).episode_hint {
                    EpisodeHint::Episodes { season, episodes } => episodes
                        .into_iter()
                        .map(|episode| Line::episode(EpisodeRef { season, episode }, Some(series)))
                        .collect(),
                    _ => season.map(Line::Season).into_iter().collect(),
                }
            },
            (Self::File(name, reason), _) => vec![Line::File(name, reason)],
            (Self::Torrent(..) | Self::Movie, _) => Vec::new(),
        }
    }
}

/// One line of a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    /// The title is empty when unknown.
    Episode(EpisodeRef, String),
    Season(u16),
    Text(String),
    File(String, Option<String>),
}

impl Line {
    fn episode(episode: EpisodeRef, series: Option<&Series>) -> Self {
        let title = series.and_then(|series| series.episode(episode)).map(|found| found.title.clone());
        Self::Episode(episode, title.unwrap_or_default())
    }
}

impl From<&Line> for NotificationLine {
    fn from(line: &Line) -> Self {
        match line {
            Line::Episode(episode, title) if title.is_empty() => Self::Text(episode.to_string()),
            Line::Episode(episode, title) => Self::Text(format!("{episode} · {title}")),
            Line::Season(season) => Self::Text(format!("Season {season}")),
            Line::Text(text) => Self::Text(text.clone()),
            Line::File(name, reason) => Self::File { name: name.clone(), reason: reason.clone() },
        }
    }
}

/// One notification waiting for more lines.
struct Batch {
    kind: NotificationKind,
    item: Option<ItemId>,
    title: String,
    image: Option<String>,
    poster: Option<String>,
    lines: Vec<Line>,
    last: Timestamp,
    failed_attempts: u32,
}

impl Batch {
    fn is_for(&self, kind: NotificationKind, item: Option<ItemId>) -> bool {
        self.kind == kind && self.item == item
    }

    /// Adds the `lines` not listed yet.
    fn add(&mut self, lines: Vec<Line>, now: Timestamp) {
        for line in lines {
            if !self.lines.contains(&line) {
                self.lines.push(line);
            }
        }
        self.last = now;
    }

    fn summary(&self) -> String {
        let title = self.kind.title();
        match self.lines.as_slice() {
            [] | [_] => title.to_owned(),
            lines if lines.iter().all(|line| matches!(line, Line::Episode(..))) => {
                format!("{title} {} episodes", lines.len())
            },
            lines => self.kind.many(lines.len()),
        }
    }

    /// The item's page in Yokoku at `web_url`, or the queue for imports to look at.
    fn link(&self, web_url: &str) -> Option<String> {
        let page = match (self.item, self.kind) {
            (Some(ItemId::Series(id)), _) => format!("series/{id}"),
            (Some(ItemId::Movie(id)), _) => format!("movies/{id}"),
            (None, NotificationKind::NeedsReview | NotificationKind::Failed) => "queue".to_owned(),
            (None, _) => return None,
        };
        Some(format!("{}/{page}", web_url.trim_end_matches('/')))
    }

    fn notification(&self, web_url: Option<&str>) -> Notification {
        Notification {
            kind: self.kind,
            title: self.title.clone(),
            summary: self.summary(),
            lines: self.lines.iter().map(NotificationLine::from).collect(),
            image: self.image.clone(),
            poster: self.poster.clone(),
            link: web_url.and_then(|url| self.link(url)),
            test: false,
        }
    }
}

impl Notifications {
    pub fn new(
        notifier: Arc<dyn Notifier>,
        series: Arc<dyn SeriesRepo>,
        movies: Arc<dyn MovieRepo>,
        artwork: Arc<dyn ArtworkSource>,
        settings: Live<NotificationSettings>,
        web_url: Live<Option<String>>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { notifier, series, movies, artwork, settings, web_url, clock, pending: Mutex::new(Vec::new()) }
    }

    fn pending(&self) -> MutexGuard<'_, Vec<Batch>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The item, or `None` once it is removed.
    async fn item(&self, id: ItemId) -> Result<Option<Item>, HandlerError> {
        Ok(match id {
            ItemId::Series(id) => self.series.get(id).await?.map(Item::Series),
            ItemId::Movie(id) => self.movies.get(id).await?.map(Item::Movie),
        })
    }

    /// One notification of each kind, like those about the series whose last episode aired most
    /// recently: an import of its last `SAMPLE_EPISODES` aired episodes, a grab of the last one, a
    /// download of its season, and an import of a file of it to review and one that failed. About a
    /// movie when no series has aired; none for an empty library.
    pub async fn samples(&self, web_url: Option<&str>) -> Result<Vec<Notification>, StorageError> {
        let now = self.clock.now();
        let today = now.date();
        let aired = |series: &Series| -> Vec<(EpisodeRef, Date)> {
            series
                .numbered_episodes()
                .filter(|(episode, _)| episode.season > 0)
                .filter_map(|(episode, found)| Some((episode, found.air_date.filter(|date| *date <= today)?)))
                .collect()
        };
        let latest = self.series.all().await?.into_iter().filter_map(|series| {
            let episodes = aired(&series);
            Some((episodes.iter().map(|(_, date)| *date).max()?, episodes, series))
        });
        let (item, imported, last) = match latest.max_by_key(|(date, ..)| *date) {
            Some((_, episodes, series)) => {
                let recent = &episodes[episodes.len().saturating_sub(SAMPLE_EPISODES)..];
                let imported = recent.iter().map(|&(episode, _)| Line::episode(episode, Some(&series))).collect();
                let last = recent.last().map(|&(episode, _)| episode);
                (Item::Series(series), imported, last)
            },
            None => match self.movies.all().await?.into_iter().next() {
                Some(movie) => (Item::Movie(movie), Vec::new(), None),
                None => return Ok(Vec::new()),
            },
        };
        let file = match last {
            Some(episode) => format!("{} - {episode}.mkv", item.name()),
            None => format!("{}.mkv", item.name()),
        };
        let grabbed = last.map(|episode| Line::episode(episode, item.series())).into_iter().collect();
        let downloaded = last.map(|episode| Line::Season(episode.season)).into_iter().collect();
        let now = now.timestamp();
        Ok([
            self.batch(NotificationKind::Imported, Some(&item), imported, now),
            self.batch(NotificationKind::Grabbed, Some(&item), grabbed, now),
            self.batch(NotificationKind::Downloaded, Some(&item), downloaded, now),
            self.batch(NotificationKind::NeedsReview, None, vec![Line::File(file.clone(), None)], now),
            self.batch(
                NotificationKind::Failed,
                None,
                vec![Line::File(file, Some("no space left on device".to_owned()))],
                now,
            ),
        ]
        .iter()
        .map(|batch| batch.notification(web_url))
        .collect())
    }

    /// A batch of `kind` about `item`, or about no item.
    fn batch(&self, kind: NotificationKind, item: Option<&Item>, lines: Vec<Line>, now: Timestamp) -> Batch {
        Batch {
            kind,
            item: item.map(Item::id),
            title: item.map_or_else(|| kind.title().to_owned(), Item::name),
            image: item.and_then(|item| self.image(item)),
            poster: item.and_then(|item| self.artwork_url(item, ArtworkKind::Poster)),
            lines,
            last: now,
            failed_attempts: 0,
        }
    }

    /// The item's backdrop, or its poster without one.
    fn image(&self, item: &Item) -> Option<String> {
        self.artwork_url(item, ArtworkKind::Backdrop).or_else(|| self.artwork_url(item, ArtworkKind::Poster))
    }

    fn artwork_url(&self, item: &Item, kind: ArtworkKind) -> Option<String> {
        let (source, artwork) = item.artwork();
        self.artwork.url(source, kind, artwork.get(kind)?)
    }
}

#[async_trait]
impl Subscriber for Notifications {
    fn name(&self) -> &'static str {
        "notifications"
    }

    async fn handle(&self, event: &Event) -> Result<(), HandlerError> {
        let settings = self.settings.current();
        let subjects: Vec<(NotificationKind, Option<ItemId>, Subject)> = match event {
            Event::FilesImported(FilesImported { files, .. }) if settings.imported => files
                .iter()
                .map(|file| {
                    let subject = match file.target {
                        FileTarget::Episodes { span, .. } => Subject::Episodes(span),
                        FileTarget::Movie(_) => Subject::Movie,
                    };
                    (NotificationKind::Imported, Some(file.target.item()), subject)
                })
                .collect(),
            Event::ImportNeedsReview(ImportNeedsReview { source, .. }) if settings.needs_review => {
                let file = source.file_name().unwrap_or_default().to_string_lossy();
                vec![(NotificationKind::NeedsReview, None, Subject::File(file.into(), None))]
            },
            Event::ImportFailed(ImportFailed { source, reason, .. }) if settings.failed => {
                let file = source.file_name().unwrap_or_default().to_string_lossy();
                vec![(NotificationKind::Failed, None, Subject::File(file.into(), Some(reason.clone())))]
            },
            Event::TorrentAdded(TorrentAdded { name, item, .. }) if settings.grabbed => {
                vec![(NotificationKind::Grabbed, *item, Subject::Torrent(name.clone(), None))]
            },
            Event::DownloadCompleted(DownloadCompleted { name, item, season, .. }) if settings.downloaded => {
                vec![(NotificationKind::Downloaded, *item, Subject::Torrent(name.clone(), *season))]
            },
            _ => return Ok(()),
        };
        let mut items = HashMap::new();
        for id in subjects.iter().filter_map(|(_, item, _)| *item) {
            if let Entry::Vacant(item) = items.entry(id) {
                item.insert(self.item(id).await?);
            }
        }
        let now = self.clock.now().timestamp();
        let mut pending = self.pending();
        for (kind, id, subject) in subjects {
            let item = id.and_then(|id| items[&id].as_ref());
            let key = item.map(Item::id);
            let index = match pending.iter().position(|batch| batch.is_for(kind, key)) {
                Some(index) => index,
                None => {
                    pending.push(self.batch(kind, item, Vec::new(), now));
                    pending.len() - 1
                },
            };
            pending[index].add(subject.lines(item), now);
        }
        Ok(())
    }
}

/// Sends the notifications `QUIET` has passed for, oldest first; one that fails waits for the
/// next run, up to `ATTEMPTS` sends.
#[async_trait]
impl Job for Notifications {
    fn name(&self) -> &'static str {
        "send-notifications"
    }

    async fn run(&self) -> Result<(), JobError> {
        let quiet_since = self.clock.now().timestamp() - QUIET;
        let due: Vec<Batch> = {
            let mut pending = self.pending();
            let (due, waiting) = pending.drain(..).partition(|batch| batch.last <= quiet_since);
            *pending = waiting;
            due
        };
        let web_url = self.web_url.current();
        let (mut retries, mut failure) = (Vec::new(), None);
        for mut batch in due {
            match self.notifier.send(&batch.notification(web_url.as_deref())).await {
                Ok(()) => info!(title = batch.title, lines = batch.lines.len(), "notification sent"),
                Err(NotifyError::NotConfigured) => {},
                Err(error) if batch.failed_attempts + 1 >= ATTEMPTS => {
                    warn!(%error, title = batch.title, "notification dropped after repeated failures");
                },
                Err(error) => {
                    batch.failed_attempts += 1;
                    retries.push(batch);
                    failure = Some(error);
                },
            }
        }
        let mut pending = self.pending();
        for batch in &mut retries {
            if let Some(index) = pending.iter().position(|newer| newer.is_for(batch.kind, batch.item)) {
                let newer = pending.remove(index);
                batch.add(newer.lines, newer.last);
            }
        }
        pending.splice(0..0, retries);
        failure.map_or(Ok(()), |error| Err(error.into()))
    }
}
