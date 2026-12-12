use std::{
    collections::{HashMap, HashSet},
    fs::{File, read_to_string},
    io::{ErrorKind, Write},
    path::PathBuf,
    sync::LazyLock,
    time::SystemTime,
};

use chilen_backend::{
    music_lib::{Library, LibraryItem, TrackId},
    playback::QueueSourceKey,
};
use jiff::Timestamp;
use log::{debug, error, trace, warn};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::gui::{Chilen, playback_view};

static STATE_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut data_dir = crate::CACHE_DIR
        .clone()
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .clone();
    data_dir.push("state.json");
    data_dir
});

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
enum LibraryItemStored {
    Track(TrackId),
    Playlist(String),
    Album(String),
    Artist(String),
    Genre(String),
}

impl From<LibraryItem> for LibraryItemStored {
    fn from(value: LibraryItem) -> Self {
        match value {
            LibraryItem::Track(track) => Self::Track(track.track_id()),
            LibraryItem::Playlist(playlist) => Self::Playlist(playlist.name.clone().into_string()),
            LibraryItem::Album(album) => Self::Album(album.title.clone().into_string()),
            LibraryItem::Artist(artist) => Self::Artist(artist.name.clone().into_string()),
            LibraryItem::Genre(genre) => Self::Genre(genre.name.clone().into_string()),
        }
    }
}

#[derive(Clone)]
struct RecentFavorite {
    item: LibraryItem,
    shown_at: Option<Timestamp>,
}

#[derive(Clone, Serialize, Deserialize)]
struct RecentFavoriteStored {
    item: LibraryItemStored,
    shown_at: Option<Timestamp>,
}

impl From<RecentFavorite> for RecentFavoriteStored {
    fn from(value: RecentFavorite) -> Self {
        Self {
            item: value.item.into(),
            shown_at: value.shown_at,
        }
    }
}

#[derive(Clone)]
pub struct State {
    pub sidebar_opened: bool,
    pub playback_tab: playback_view::Tab,
    /// Recently played cards, rebuilt from the backend's statistics (runtime only).
    recent_items: Vec<LibraryItem>,
    /// The queue source [`Self::recent_items`] was last rebuilt for: a difference means
    /// a new queue start happened. [`None`] until the first library load baselines it.
    recent_source: Option<QueueSourceKey>,
    /// Whether the stored favorites were restored from disk after the first library load.
    favorites_restored: bool,
    tracked_favorites: Vec<RecentFavorite>,
    shown_favorites: Vec<RecentFavorite>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar_opened: true,
            playback_tab: playback_view::Tab::default(),
            recent_items: Vec::new(),
            recent_source: None,
            favorites_restored: false,
            tracked_favorites: Vec::new(),
            shown_favorites: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredState {
    sidebar_opened: bool,
    playback_tab: playback_view::Tab,
    tracked_favorites: Vec<RecentFavoriteStored>,
}

impl From<State> for StoredState {
    fn from(value: State) -> Self {
        Self {
            sidebar_opened: value.sidebar_opened,
            playback_tab: value.playback_tab,
            tracked_favorites: value
                .tracked_favorites
                .into_iter()
                .map(|i| i.into())
                .collect(),
        }
    }
}

impl State {
    const MAX_RECENT_ITEMS: usize = 8;

    fn from_stored(stored: StoredState) -> Self {
        Self {
            sidebar_opened: stored.sidebar_opened,
            playback_tab: stored.playback_tab,
            ..Self::default()
        }
    }

    fn restore_tracked_favorites(&mut self, lib: &Library, items: Vec<RecentFavoriteStored>) {
        trace!("Restoring tracked favorite items");

        if let Ok(favorites) = lib.favorites() {
            let stored_map: HashMap<LibraryItemStored, Option<Timestamp>> =
                items.into_iter().map(|f| (f.item, f.shown_at)).collect();

            self.tracked_favorites = favorites
                .into_iter()
                .map(|item| {
                    let stored_at = stored_map
                        .get(&LibraryItemStored::from(item.clone()))
                        .cloned()
                        .unwrap_or(None);

                    RecentFavorite {
                        item,
                        shown_at: stored_at,
                    }
                })
                .collect();
        }
    }

    fn sync_tracked_favorites(&mut self, lib: &Library) {
        if let Ok(favorites) = lib.favorites() {
            let existing_map: HashMap<LibraryItem, Option<Timestamp>> = self
                .tracked_favorites
                .iter()
                .map(|f| (f.item.clone(), f.shown_at))
                .collect();

            self.tracked_favorites = favorites
                .into_iter()
                .map(|item| {
                    let shown_at = existing_map.get(&item).cloned().unwrap_or(None);
                    RecentFavorite { item, shown_at }
                })
                .collect();
        }
    }

    fn refresh_shown_favorites(&mut self) {
        self.tracked_favorites.sort_by_key(|f| f.shown_at);

        let mut selected_indices: Vec<usize> = (0..self.tracked_favorites.len())
            .take(Self::MAX_RECENT_ITEMS)
            .collect();

        selected_indices.shuffle(&mut rand::rng());

        let now = Timestamp::now();
        self.shown_favorites = selected_indices
            .into_iter()
            .map(|idx| {
                let fav = &mut self.tracked_favorites[idx];
                fav.shown_at = Some(now);
                fav.clone()
            })
            .collect();
    }

    pub fn repair_shown_favorites(&mut self, lib: &Library) {
        if let Ok(favorites) = lib.favorites() {
            let current_favs: HashSet<&LibraryItem> = favorites.iter().collect();

            self.shown_favorites
                .retain(|f| current_favs.contains(&f.item));

            if self.shown_favorites.len() < Self::MAX_RECENT_ITEMS {
                let gap = Self::MAX_RECENT_ITEMS - self.shown_favorites.len();

                let mut candidates: Vec<_> = self
                    .tracked_favorites
                    .clone()
                    .into_iter()
                    .filter(|tf| !self.shown_favorites.iter().any(|sf| sf.item == tf.item))
                    .collect();

                candidates.sort_by_key(|f| f.shown_at);

                let now = Timestamp::now();
                for candidate in candidates.into_iter().take(gap) {
                    if let Some(master_fav) = self
                        .tracked_favorites
                        .iter_mut()
                        .find(|f| f.item == candidate.item)
                    {
                        master_fav.shown_at = Some(now);
                    }

                    self.shown_favorites.push(RecentFavorite {
                        item: candidate.item.clone(),
                        shown_at: Some(now),
                    });
                }
            }
        }
    }

    pub(super) fn save(self) -> Result<(), String> {
        let state: StoredState = self.into();
        let data = match serde_json::to_string_pretty(&state) {
            Ok(data) => data,
            Err(e) => return Err(e.to_string()),
        };

        let mut handle = match File::create(STATE_FILE.clone()) {
            Ok(handle) => handle,
            Err(e) => return Err(e.to_string()),
        };

        if let Err(e) = handle.write_all(data.as_bytes()) {
            return Err(e.to_string());
        }

        Ok(())
    }

    pub fn load() -> Result<Self, String> {
        let data = match read_to_string(STATE_FILE.clone()) {
            Ok(data) => data,
            Err(e) => {
                if e.kind() == ErrorKind::NotFound {
                    let msg = "Failed to load app state because the state file was not found. This is normal if the app state hasn't been modified yet.".to_string();
                    warn!("{}", msg.clone());
                    return Err(msg);
                } else {
                    let msg = format!("Failed to load app state: {e}");
                    error!("{}", msg.clone());
                    return Err(msg);
                }
            }
        };

        let stored_state: StoredState = match serde_json::from_str(&data) {
            Ok(state) => state,
            Err(e) => {
                let msg = format!("Failed to deserialize app state: {e}");
                error!("{}", msg.clone());
                return Err(msg);
            }
        };

        debug!("App state loaded");

        Ok(State::from_stored(stored_state))
    }

    pub fn recent_items(&self) -> &Vec<LibraryItem> {
        &self.recent_items
    }

    pub fn favorites(&self) -> Vec<LibraryItem> {
        self.shown_favorites
            .iter()
            .map(|f| f.item.clone())
            .collect()
    }
}

pub fn library_loaded(state: &mut Chilen) {
    if !state.backend.library.is_initialized() {
        return;
    }

    if !state.persistent.favorites_restored {
        match read_to_string(STATE_FILE.clone()) {
            Ok(data) => match serde_json::from_str::<StoredState>(&data) {
                Ok(stored) => {
                    state.persistent.restore_tracked_favorites(
                        &state.backend.library,
                        stored.tracked_favorites,
                    );
                    state.persistent.refresh_shown_favorites();
                    state.persistent.favorites_restored = true;
                }
                Err(e) => {
                    error!("Failed to deserialize app state: {e}");
                    return;
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {
                warn!(
                    "Failed to load app state because the state file was not found. This is normal if the app state hasn't been modified yet."
                );
                state.persistent.favorites_restored = true;
            }
            Err(e) => {
                error!("Failed to load app state: {e}");
                return;
            }
        }
    } else {
        state
            .persistent
            .sync_tracked_favorites(&state.backend.library);
        state
            .persistent
            .repair_shown_favorites(&state.backend.library);
    }

    refresh_recent_items(state);
    state.persistent.recent_source = Some(state.backend.player.queue_source());
    state.save_persistent();
}

/// Rebuilds the cached recently played cards from the backend's statistics.
///
/// Queue-start events are the source of truth: only playlist/album/artist/genre
/// sources become cards, newest first, deduplicated, capped at [`State::MAX_RECENT_ITEMS`].
/// Resolving against the live library drops anything that no longer exists.
pub(super) fn refresh_recent_items(state: &mut Chilen) {
    let events = state
        .backend
        .statistics
        .queue_events_between(SystemTime::UNIX_EPOCH, SystemTime::now());
    let library = &state.backend.library;

    let mut items: Vec<LibraryItem> = Vec::new();
    for event in events.iter().rev() {
        if items.len() == State::MAX_RECENT_ITEMS {
            break;
        }
        let item = match &event.queue {
            QueueSourceKey::Playlist(id) => library
                .find_playlist_by_id(*id)
                .ok()
                .map(LibraryItem::Playlist),
            QueueSourceKey::Album { title } => {
                library.find_album(title).ok().map(LibraryItem::Album)
            }
            QueueSourceKey::Artist { name } => {
                library.find_artist(name).ok().map(LibraryItem::Artist)
            }
            QueueSourceKey::Genre { name } => library.find_genre(name).ok().map(LibraryItem::Genre),
            QueueSourceKey::None | QueueSourceKey::Library | QueueSourceKey::Custom { .. } => None,
        };
        let Some(item) = item else { continue };
        if !items.contains(&item) {
            items.push(item);
        }
    }

    state.persistent.recent_items = items;
}

/// Rebuilds the recent cache when a new queue start becomes observable.
pub fn sync_recent_items(state: &mut Chilen) {
    let Some(baseline) = state.persistent.recent_source.clone() else {
        return;
    };
    let current = state.backend.player.queue_source();
    if current == baseline {
        return;
    }

    let newest = state
        .backend
        .statistics
        .queue_events_between(SystemTime::UNIX_EPOCH, SystemTime::now())
        .pop();
    if newest.is_some_and(|event| event.queue == current) {
        refresh_recent_items(state);
        state.persistent.recent_source = Some(current);
    }
}
