use std::ops::Not;

use chilen_backend::{music_lib::LibraryItem, playback::QueueSource};
use chilen_widget::virtual_list::VirtualList;
use iced::{Element, Length};
use iced_core::text::IntoFragment;
use iced_m3::{theme::ColorScheme, widget::spacer};
use iced_widget::{center, column, space};

use crate::gui::{
    Chilen, SPACING_LARGE, SPACING_REGULAR, dialog,
    event_loop::{Message, library, playback},
    font::bold_text,
    icons,
    main_view::{
        self, NO_FAVORITES_LABEL, NavTab, TOOLBAR_OFFSET,
        top_view::{self, TopView},
    },
    widget::{
        icon_shape::IconShape,
        list::{
            BUTTON_HEIGHT, BUTTON_SPACING,
            album_button::{self, AlbumButton},
            artist_button::ArtistButton,
            genre_button::GenreButton,
            playlist_button::{self, PlaylistButton},
            track_button::{self, TrackButton},
        },
    },
};

pub const ALL_FAVORITE_TRACKS_QUEUE_NAME: &str = "Favorite tracks";

fn section<'a>(
    title: impl IntoFragment<'a>,
    theme: &(impl ColorScheme + ?Sized),
    content: Element<'a, Message>,
    show_spacer: bool,
) -> Element<'a, Message> {
    column![
        show_spacer.then_some(spacer(theme.outline_variant())),
        bold_text(title).color(theme.on_surface()).size(24),
        content,
    ]
    .spacing(SPACING_REGULAR)
    .into()
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    if let Ok(favorites) = state.backend.library.favorites()
        && !favorites.is_empty()
    {
        let mut playlists = Vec::new();
        let mut tracks = Vec::new();
        let mut albums = Vec::new();
        let mut artists = Vec::new();
        let mut genres = Vec::new();

        for item in favorites {
            match item {
                LibraryItem::Playlist(p) => playlists.push(p),
                LibraryItem::Track(t) => tracks.push(t),
                LibraryItem::Album(a) => albums.push(a),
                LibraryItem::Artist(a) => artists.push(a),
                LibraryItem::Genre(g) => genres.push(g),
            }
        }

        state.backend.sorter.sort_playlists(&mut playlists);
        state.backend.sorter.sort_tracks(&mut tracks);
        state.backend.sorter.sort_albums(&mut albums);
        state.backend.sorter.sort_artists(&mut artists);
        state.backend.sorter.sort_genres(&mut genres);

        let track_offset = playlists.len();
        let album_offset = track_offset + tracks.len();
        let artist_offset = album_offset + albums.len();
        let genre_offset = artist_offset + artists.len();

        let playlists = playlists.is_empty().not().then_some({
            let highlighted_name = match state.backend.player.queue_source() {
                QueueSource::Playlist { id: _, name } => Some(name),
                _ => None,
            };

            VirtualList {
                model: playlists.into_iter().enumerate(),
                delegate: Box::new(move |(index, playlist)| {
                    let favorite_item: LibraryItem = playlist.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();

                    PlaylistButton {
                        state,
                        playlist: playlist.clone(),
                        press: main_view::Message::TopView(top_view::Message::Navigate(
                            TopView::Playlist(playlist.clone()),
                        ))
                        .into(),
                        toggle_menu: main_view::Message::ToggleMenu(index).into(),
                        messages: playlist_button::Messages {
                            play: playlist.tracks.is_empty().not().then_some(
                                playback::Message::PlayPlaylist {
                                    playlist: playlist.clone(),
                                    initial_position: index,
                                }
                                .into(),
                            ),
                            shuffle: playlist.tracks.is_empty().not().then_some(
                                playback::Message::ShufflePlaylist {
                                    playlist: playlist.clone(),
                                    initial_position: None,
                                }
                                .into(),
                            ),
                            add_to_queue: playlist.tracks.is_empty().not().then_some(
                                playback::Message::AddPlaylistToQueue(playlist.clone()).into(),
                            ),
                            export: playlist.tracks.is_empty().not().then_some(
                                library::Message::ExportPlaylist(playlist.clone()).into(),
                            ),
                            toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                            rename: dialog::Message::RenamePlaylist {
                                playlist: playlist.clone(),
                                name: playlist.name.clone().into_string(),
                            }
                            .into(),
                            delete: dialog::Message::DeletePlaylist(playlist.clone()).into(),
                        },
                        highlighted: highlighted_name
                            .as_ref()
                            .map(|name| name.as_str() == playlist.name.as_ref())
                            .unwrap_or_default(),
                        is_favorite,
                        menu_opened: state.main_view.button_menu == Some(index),
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state.main_view.visible.as_deref().unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(|i| main_view::Message::ButtonPoppedIn(i).into()),
                on_hide: Box::new(|i| main_view::Message::ButtonPoppedOut(i).into()),
            }
        });

        let tracks = tracks.is_empty().not().then_some({
            // FIX: Won't work that
            let highlighted_index = match state.backend.player.queue_source() {
                QueueSource::Custom { label } if label == ALL_FAVORITE_TRACKS_QUEUE_NAME => Some(
                    state
                        .backend
                        .player
                        .real_track_index(state.backend.player.queue_position()),
                ),
                _ => None,
            };

            VirtualList {
                model: tracks.into_iter().enumerate(),
                delegate: Box::new(move |(index, track)| {
                    let favorite_item: LibraryItem = track.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();
                    TrackButton {
                        state,
                        track: track.clone(),
                        is_favorite,
                        messages: track_button::Messages {
                            play: playback::Message::PlayFavoriteTracksNoShuffle {
                                initial_position: index,
                            }
                            .into(),
                            press: playback::Message::PlayFavoriteTracks {
                                initial_position: index,
                            }
                            .into(),
                            toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                            shuffle: Some(
                                playback::Message::ShuffleFavoriteTracks {
                                    initial_position: Some(index),
                                }
                                .into(),
                            ),
                            add_to_queue: Some(
                                playback::Message::AddTrackToQueue(track.clone()).into(),
                            ),
                            add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![
                                track.clone(),
                            ])
                            .into(),
                            details: None,
                            remove: None,
                            toggle_menu: main_view::Message::ToggleMenu(index + track_offset)
                                .into(),
                        },
                        info: track_button::Info::Artist,
                        status: if highlighted_index
                            .map(|highlighted| highlighted == Some(index))
                            .unwrap_or_default()
                        {
                            track_button::Status::Playing
                        } else {
                            track_button::Status::Idle
                        },
                        vibrant: state.settings.appearance.vibrant_widgets,
                        menu_opened: state.main_view.button_menu == Some(index + track_offset),
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state
                    .main_view
                    .visible
                    .as_deref()
                    .unwrap_or(&[])
                    .get(track_offset..)
                    .unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(move |index| {
                    main_view::Message::ButtonPoppedIn(track_offset + index).into()
                }),
                on_hide: Box::new(move |index| {
                    main_view::Message::ButtonPoppedOut(track_offset + index).into()
                }),
            }
        });

        let albums = albums.is_empty().not().then_some({
            let highlighted_title = match state.backend.player.queue_source() {
                QueueSource::Album { title } => Some(title),
                _ => None,
            };

            VirtualList {
                model: albums.into_iter().enumerate(),
                delegate: Box::new(move |(index, album)| {
                    let highlighted = highlighted_title
                        .as_ref()
                        .map(|t| t == album.title.as_ref())
                        .unwrap_or_default();
                    let favorite_item: LibraryItem = album.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();
                    AlbumButton {
                        state,
                        album: album.clone(),
                        info: vec![
                            album_button::Info::TrackCount,
                            album_button::Info::ArtistCount,
                        ],
                        play: playback::Message::PlayAlbum {
                            album: album.clone(),
                            initial_position: 0,
                        }
                        .into(),
                        press: main_view::Message::TopView(top_view::Message::Navigate(
                            TopView::Album(album.clone()),
                        ))
                        .into(),
                        shuffle: playback::Message::ShuffleAlbum {
                            album: album.clone(),
                            initial_position: None,
                        }
                        .into(),
                        add_to_queue: playback::Message::AddAlbumToQueue(album.clone()).into(),
                        toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                        toggle_menu: main_view::Message::ToggleMenu(index + album_offset).into(),
                        menu_opened: state.main_view.button_menu == Some(index + album_offset),
                        is_favorite,
                        highlighted,
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state
                    .main_view
                    .visible
                    .as_deref()
                    .unwrap_or(&[])
                    .get(album_offset..)
                    .unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(move |index| {
                    main_view::Message::ButtonPoppedIn(album_offset + index).into()
                }),
                on_hide: Box::new(move |index| {
                    main_view::Message::ButtonPoppedOut(album_offset + index).into()
                }),
            }
        });

        let artists = artists.is_empty().not().then_some({
            let highlighted_name = match state.backend.player.queue_source() {
                QueueSource::Artist { name } => Some(name),
                _ => None,
            };

            VirtualList {
                model: artists.into_iter().enumerate(),
                delegate: Box::new(move |(index, artist)| {
                    let highlighted = highlighted_name
                        .as_ref()
                        .map(|name| name == artist.name.as_ref())
                        .unwrap_or_default();
                    let favorite_item: LibraryItem = artist.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();
                    ArtistButton {
                        state,
                        artist: artist.clone(),
                        play: playback::Message::PlayArtist {
                            artist: artist.clone(),
                            initial_position: 0,
                        }
                        .into(),
                        press: main_view::Message::TopView(top_view::Message::Navigate(
                            TopView::Artist(artist.clone()),
                        ))
                        .into(),
                        shuffle: playback::Message::ShuffleArtist {
                            artist: artist.clone(),
                            initial_position: None,
                        }
                        .into(),
                        add_to_queue: playback::Message::AddArtistToQueue(artist.clone()).into(),
                        toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                        toggle_menu: main_view::Message::ToggleMenu(index + artist_offset).into(),
                        is_favorite,
                        highlighted,
                        vibrant: state.settings.appearance.vibrant_widgets,
                        menu_opened: state.main_view.button_menu == Some(index + artist_offset),
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state
                    .main_view
                    .visible
                    .as_deref()
                    .unwrap_or(&[])
                    .get(artist_offset..)
                    .unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(move |index| {
                    main_view::Message::ButtonPoppedIn(artist_offset + index).into()
                }),
                on_hide: Box::new(move |index| {
                    main_view::Message::ButtonPoppedOut(artist_offset + index).into()
                }),
            }
        });

        let genres = genres.is_empty().not().then_some({
            let highlighted_name = match state.backend.player.queue_source() {
                QueueSource::Genre { name } => Some(name),
                _ => None,
            };

            VirtualList {
                model: genres.into_iter().enumerate(),
                delegate: Box::new(move |(index, genre)| {
                    let highlighted = highlighted_name
                        .as_ref()
                        .map(|name| name == genre.name.as_ref())
                        .unwrap_or_default();
                    let favorite_item: LibraryItem = genre.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();
                    GenreButton {
                        state,
                        genre: genre.clone(),
                        play: playback::Message::PlayGenre {
                            genre: genre.clone(),
                            initial_position: 0,
                        }
                        .into(),
                        press: main_view::Message::TopView(top_view::Message::Navigate(
                            TopView::Genre(genre.clone()),
                        ))
                        .into(),
                        shuffle: playback::Message::ShuffleGenre {
                            genre: genre.clone(),
                            initial_position: None,
                        }
                        .into(),
                        add_to_queue: playback::Message::AddGenreToQueue(genre.clone()).into(),
                        toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                        toggle_menu: main_view::Message::ToggleMenu(index + genre_offset).into(),
                        is_favorite,
                        highlighted,
                        menu_opened: state.main_view.button_menu == Some(index + genre_offset),
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state
                    .main_view
                    .visible
                    .as_deref()
                    .unwrap_or(&[])
                    .get(genre_offset..)
                    .unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(move |index| {
                    main_view::Message::ButtonPoppedIn(genre_offset + index).into()
                }),
                on_hide: Box::new(move |index| {
                    main_view::Message::ButtonPoppedOut(genre_offset + index).into()
                }),
            }
        });

        let track_spacer = playlists.is_some();
        let album_spacer = track_spacer || tracks.is_some();
        let artist_spacer = album_spacer || albums.is_some();
        let genre_spacer = artist_spacer || artists.is_some();
        let content = column![
            playlists.map(|c| section("Playlists", &state.theme, c.into(), false)),
            tracks.map(|c| section("Tracks", &state.theme, c.into(), track_spacer)),
            albums.map(|c| section("Albums", &state.theme, c.into(), album_spacer)),
            artists.map(|c| section("Artists", &state.theme, c.into(), artist_spacer)),
            genres.map(|c| section("Genres", &state.theme, c.into(), genre_spacer))
        ]
        .spacing(SPACING_LARGE);

        iced_widget::scrollable(column![content, space().height(*TOOLBAR_OFFSET)])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
            .into()
    } else {
        center(
            IconShape::new(
                NavTab::Favorites.shape(),
                state.theme.surface_container_high(),
                icons::MUSIC_NOTE.into_fragment(),
                state.theme.on_surface_variant(),
            )
            .label(NO_FAVORITES_LABEL, state.theme.on_surface_variant()),
        )
        .into()
    }
}
