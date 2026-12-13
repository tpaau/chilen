use std::sync::Arc;

use chilen_backend::{
    music_lib::{Album, Artist, Genre, Playlist, Track},
    playback::{Queue, QueueSourceKey, ShuffleState},
};
use iced::Task;
use log::error;

use crate::gui::{Chilen, event_loop};

#[derive(Clone)]
pub enum Message {
    /// Plays all tracks in the music library with the current shuffle state.
    PlayAllTracks { initial_position: usize },
    /// Enables shuffling and plays all tracks in the music library.
    ShuffleAllTracks {
        /// The initial position in the queue. Random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays all tracks in the music library.
    PlayAllTracksNoShuffle { initial_position: usize },
    /// Plays favorite tracks in the music library with the current shuffle state.
    PlayFavoriteTracks { initial_position: usize },
    /// Enables shuffling and plays favorite tracks in the music library.
    ShuffleFavoriteTracks {
        /// The initial position in the queue. Will be random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays favorite tracks in the music library.
    PlayFavoriteTracksNoShuffle { initial_position: usize },
    /// Plays tracks in the given album with the current shuffle state.
    PlayAlbum {
        album: Arc<Album>,
        initial_position: usize,
    },
    /// Enables shuffling and plays tracks in the given album.
    ShuffleAlbum {
        album: Arc<Album>,
        /// The initial position in the queue. Will be random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays tracks in the given album.
    PlayAlbumNoShuffle {
        album: Arc<Album>,
        initial_position: usize,
    },
    /// Plays tracks of the given artist with the current shuffle state.
    PlayArtist {
        artist: Arc<Artist>,
        initial_position: usize,
    },
    /// Enables shuffling and plays tracks of the given artist.
    ShuffleArtist {
        artist: Arc<Artist>,
        /// The initial position in the queue. Will be random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays tracks of the given artist.
    PlayArtistNoShuffle {
        artist: Arc<Artist>,
        initial_position: usize,
    },
    /// Plays tracks with the given genre with the current shuffle state.
    PlayGenre {
        genre: Arc<Genre>,
        initial_position: usize,
    },
    /// Enables shuffling and plays tracks with the given genre.
    ShuffleGenre {
        genre: Arc<Genre>,
        /// The initial position in the queue. Will be random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays tracks with the given genre.
    PlayGenreNoShuffle {
        genre: Arc<Genre>,
        initial_position: usize,
    },
    /// Plays tracks in the given playlist with the current shuffle state.
    PlayPlaylist {
        playlist: Arc<Playlist>,
        initial_position: usize,
    },
    /// Enables shuffling and plays tracks in the given playlist.
    ShufflePlaylist {
        playlist: Arc<Playlist>,
        /// The initial position in the queue. Will be random if let at `None`.
        initial_position: Option<usize>,
    },
    /// Disables shuffling and plays tracks in the given playlist.
    PlayPlaylistNoShuffle {
        playlist: Arc<Playlist>,
        initial_position: usize,
    },
    /// Plays all favorite tracks, starting at `track`.
    PlayFavoriteTracksFrom(Arc<Track>),
    /// Appends the given queue to the playback queue.
    AppendToQueue(Queue),
    /// Appends all tracks in the given album to the queue.
    AddAlbumToQueue(Arc<Album>),
    /// Appends all tracks of the given artist to the queue.
    AddArtistToQueue(Arc<Artist>),
    /// Appends all tracks with the given genre to the queue.
    AddGenreToQueue(Arc<Genre>),
    /// Appends all tracks in the given playlists to the queue.
    AddPlaylistToQueue(Arc<Playlist>),
}

pub const ALL_FAVORITE_TRACKS_QUEUE_NAME: &str = "Favorite tracks";
const UNLOADED_ERROR_MESSAGE: &str = "Cannot play the track, the library is not loaded";

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::PlayAllTracks { initial_position } => match state.backend.library.tracks() {
            Ok(tracks) => {
                let _ = state
                    .backend
                    .player
                    .play_new_queue(Queue::Library(tracks), Some(initial_position));
            }
            Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
        },
        Message::ShuffleAllTracks { initial_position } => match state.backend.library.tracks() {
            Ok(tracks) => {
                let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
                let _ = state
                    .backend
                    .player
                    .play_new_queue(Queue::Library(tracks), initial_position);
            }
            Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
        },
        Message::PlayAllTracksNoShuffle { initial_position } => {
            match state.backend.library.tracks() {
                Ok(tracks) => {
                    let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
                    let _ = state
                        .backend
                        .player
                        .play_new_queue(Queue::Library(tracks), Some(initial_position));
                }
                Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
            }
        }
        Message::PlayFavoriteTracks { initial_position } => {
            match state.backend.library.favorite_tracks() {
                Ok(tracks) => {
                    let _ = state.backend.player.play_new_queue(
                        Queue::Custom {
                            key: QueueSourceKey::Custom {
                                label: ALL_FAVORITE_TRACKS_QUEUE_NAME.to_string(),
                            },
                            tracks,
                        },
                        Some(initial_position),
                    );
                }
                Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
            }
        }
        Message::ShuffleFavoriteTracks { initial_position } => {
            match state.backend.library.favorite_tracks() {
                Ok(tracks) => {
                    let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
                    let _ = state.backend.player.play_new_queue(
                        Queue::Custom {
                            key: QueueSourceKey::Custom {
                                label: ALL_FAVORITE_TRACKS_QUEUE_NAME.to_string(),
                            },
                            tracks,
                        },
                        initial_position,
                    );
                }
                Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
            }
        }
        Message::PlayFavoriteTracksNoShuffle { initial_position } => {
            match state.backend.library.favorite_tracks() {
                Ok(tracks) => {
                    let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
                    let _ = state.backend.player.play_new_queue(
                        Queue::Custom {
                            key: QueueSourceKey::Custom {
                                label: ALL_FAVORITE_TRACKS_QUEUE_NAME.to_string(),
                            },
                            tracks,
                        },
                        Some(initial_position),
                    );
                }
                Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
            }
        }
        Message::PlayFavoriteTracksFrom(track) => match state.backend.library.favorite_tracks() {
            Ok(tracks) => {
                let start = tracks
                    .iter()
                    .position(|t| t.track_id() == track.track_id())
                    .unwrap_or(0);
                let _ = state.backend.player.play_new_queue(
                    Queue::Custom {
                        key: QueueSourceKey::Custom {
                            label: ALL_FAVORITE_TRACKS_QUEUE_NAME.to_string(),
                        },
                        tracks,
                    },
                    Some(start),
                );
            }
            Err(_) => error!("{UNLOADED_ERROR_MESSAGE}"),
        },
        Message::PlayAlbum {
            album,
            initial_position,
        } => {
            let _ = state
                .backend
                .player
                .play_new_queue(album, Some(initial_position));
        }
        Message::ShuffleAlbum {
            album,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
            let _ = state.backend.player.play_new_queue(album, initial_position);
        }
        Message::PlayAlbumNoShuffle {
            album,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
            let _ = state
                .backend
                .player
                .play_new_queue(album, Some(initial_position));
        }
        Message::PlayArtist {
            artist,
            initial_position,
        } => {
            let _ = state
                .backend
                .player
                .play_new_queue(artist, Some(initial_position));
        }
        Message::ShuffleArtist {
            artist,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
            let _ = state
                .backend
                .player
                .play_new_queue(artist, initial_position);
        }
        Message::PlayArtistNoShuffle {
            artist,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
            let _ = state
                .backend
                .player
                .play_new_queue(artist, Some(initial_position));
        }
        Message::PlayGenre {
            genre,
            initial_position,
        } => {
            let _ = state
                .backend
                .player
                .play_new_queue(genre, Some(initial_position));
        }
        Message::ShuffleGenre {
            genre,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
            let _ = state.backend.player.play_new_queue(genre, initial_position);
        }
        Message::PlayGenreNoShuffle {
            genre,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
            let _ = state
                .backend
                .player
                .play_new_queue(genre, Some(initial_position));
        }
        Message::PlayPlaylist {
            playlist,
            initial_position,
        } => {
            let _ = state
                .backend
                .player
                .play_new_queue(playlist, Some(initial_position));
        }
        Message::ShufflePlaylist {
            playlist,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::On);
            let _ = state
                .backend
                .player
                .play_new_queue(playlist, initial_position);
        }
        Message::PlayPlaylistNoShuffle {
            playlist,
            initial_position,
        } => {
            let _ = state.backend.player.set_shuffle_state(ShuffleState::Off);
            let _ = state
                .backend
                .player
                .play_new_queue(playlist, Some(initial_position));
        }
        Message::AppendToQueue(queue) => {
            let _ = state.backend.player.append_to_queue(queue);
        }
        Message::AddAlbumToQueue(album) => {
            let _ = state.backend.player.append_to_queue(album);
        }
        Message::AddArtistToQueue(artist) => {
            let _ = state.backend.player.append_to_queue(artist);
        }
        Message::AddGenreToQueue(genre) => {
            let _ = state.backend.player.append_to_queue(genre);
        }
        Message::AddPlaylistToQueue(playlist) => {
            let _ = state.backend.player.append_to_queue(playlist);
        }
    }
    Task::none()
}
