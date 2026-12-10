use std::{ops::Not, sync::Arc};

use chilen_backend::{
    music_lib::{LibraryItem, Playlist},
    playback::QueueSource,
};
use iced::{Alignment, Element, Length};
use iced_m3::{theme::ColorScheme, widget::spacer};
use iced_widget::{column, container, responsive, row, space, text};

use crate::gui::{
    Chilen, ROUNDING_LARGE, SPACING_REGULAR, SPACING_SMALLER, dialog,
    event_loop::{Message, library, playback},
    font,
    formatter::format_long_duration,
    icons,
    main_view::{
        self, TOOLBAR_OFFSET,
        top_view::{self, MAX_COVER_SIZE, MIN_COVER_SIZE, horizontal_buttons, title},
    },
    widget::{
        cover_image::CoverImage,
        list::{
            BUTTON_SPACING, playlist_button,
            track_button::{self, TrackButton},
        },
        text_spacer::text_spacer,
    },
};

pub(super) fn view<'a>(state: &'a Chilen, playlist: Arc<Playlist>) -> Element<'a, Message> {
    let playlist_cloned = playlist.clone();
    let display = responsive(move |size| {
        let has_tracks = !playlist_cloned.tracks.is_empty();
        let track_count_text = if !has_tracks {
            "No tracks".to_string()
        } else if playlist_cloned.tracks.len() == 1 {
            "1 track".to_string()
        } else {
            format!("{} tracks", playlist_cloned.tracks.len())
        };
        let cover_size = (size.width.min(size.height) / 3.0).clamp(MIN_COVER_SIZE, MAX_COVER_SIZE);

        let cover = CoverImage {
            image_path: state
                .backend
                .covers
                .fetch(&playlist_cloned)
                .map(|c| c.cover),
            icon: *icons::LIBRARY_MUSIC,
            icon_size: cover_size / 4.0,
            icon_color: state.theme.on_surface_variant(),
            container_color: state.theme.surface_container(),
            radius: ROUNDING_LARGE.into(),
            opacity: 1.0,
            width: cover_size.into(),
            height: cover_size.into(),
        };

        let item_data = column![
            text("Playlist")
                .size(font::SIZE_REGULAR)
                .color(state.theme.on_surface_variant()),
            title(&state.theme, playlist_cloned.name.as_ref().to_string()),
            row![
                text(track_count_text)
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
                has_tracks.then_some(text_spacer(
                    state.theme.on_surface_variant(),
                    font::SIZE_LARGE
                )),
                has_tracks.then_some(
                    text(format_long_duration(playlist_cloned.duration))
                        .size(font::SIZE_LARGE)
                        .color(state.theme.on_surface())
                )
            ]
            .align_y(Alignment::Center)
            .spacing(SPACING_SMALLER)
            .wrap(),
        ]
        .align_x(Alignment::Start);

        row![cover, item_data]
            .align_y(Alignment::Center)
            .spacing(SPACING_REGULAR)
            .wrap()
            .into()
    })
    .height(Length::Shrink)
    .width(Length::Shrink);

    let buttons = {
        let playlist = playlist.clone();
        let favorite_item = playlist.clone().into();
        let is_favorite = state
            .backend
            .library
            .is_favorite(&favorite_item)
            .unwrap_or_default();

        let play_no_shuffle = playlist.tracks.is_empty().not().then_some(
            playback::Message::PlayPlaylistNoShuffle {
                playlist: playlist.clone(),
                initial_position: 0,
            }
            .into(),
        );
        let shuffle = playlist.tracks.is_empty().not().then_some(
            playback::Message::ShufflePlaylist {
                playlist: playlist.clone(),
                initial_position: None,
            }
            .into(),
        );

        horizontal_buttons(state, play_no_shuffle.clone(), shuffle.clone(), move || {
            playlist_button::menu(
                state,
                is_favorite,
                playlist_button::Messages {
                    play: play_no_shuffle.clone(),
                    shuffle: shuffle.clone(),
                    add_to_queue: playlist
                        .tracks
                        .is_empty()
                        .not()
                        .then_some(playback::Message::AddPlaylistToQueue(playlist.clone()).into()),
                    export: playlist
                        .tracks
                        .is_empty()
                        .not()
                        .then_some(library::Message::ExportPlaylist(playlist.clone()).into()),
                    toggle_favorite: library::Message::ToggleFavorite(favorite_item.clone()).into(),
                    rename: dialog::Message::RenamePlaylist {
                        playlist: playlist.clone(),
                        name: playlist.name.clone().into_string(),
                    }
                    .into(),
                    delete: dialog::Message::DeletePlaylist(playlist.clone()).into(),
                },
            )
            .into()
        })
    };

    let highlighted_index = match state.backend.player.queue_source() {
        QueueSource::Playlist { id: _, name } if name == playlist.name.as_ref() => {
            state.backend.player.real_queue_index()
        }
        _ => None,
    };
    let playlist_cloned = playlist.clone();
    let track_buttons: Vec<_> = playlist
        .tracks
        .iter()
        .enumerate()
        .map(move |(index, track)| {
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
                    play: playback::Message::PlayPlaylistNoShuffle {
                        playlist: playlist_cloned.clone(),
                        initial_position: index,
                    }
                    .into(),
                    press: playback::Message::PlayPlaylist {
                        playlist: playlist_cloned.clone(),
                        initial_position: index,
                    }
                    .into(),
                    toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                    shuffle: Some(
                        playback::Message::ShufflePlaylist {
                            playlist: playlist_cloned.clone(),
                            initial_position: Some(index),
                        }
                        .into(),
                    ),
                    add_to_queue: Some(playback::Message::AddTrackToQueue(track.clone()).into()),
                    add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![track.clone()])
                        .into(),
                    details: None,
                    remove: Some(
                        library::Message::RemoveTrackFromPlaylist {
                            playlist: playlist_cloned.clone(),
                            index,
                        }
                        .into(),
                    ),
                    toggle_menu: main_view::Message::TopView(top_view::Message::ToggleMenu(index))
                        .into(),
                },
                info: track_button::Info::Artist,
                status: if highlighted_index
                    .map(|highlighted| highlighted == index)
                    .unwrap_or_default()
                {
                    track_button::Status::Playing
                } else {
                    track_button::Status::Idle
                },
                vibrant: state.settings.appearance.vibrant_widgets,
                menu_opened: state.main_view.button_menu == Some(index),
            }
            .into()
        })
        .collect();

    let tracks_section: Element<'_, Message> = if track_buttons.is_empty() {
        container(
            text("No tracks yet!")
                .size(font::SIZE_LARGE)
                .color(state.theme.on_surface_variant()),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .into()
    } else {
        column![
            column(track_buttons).spacing(BUTTON_SPACING),
            space().height(*TOOLBAR_OFFSET)
        ]
        .into()
    };

    column![
        display,
        buttons,
        spacer(state.theme.outline_variant()),
        tracks_section
    ]
    .width(Length::Fill)
    .spacing(SPACING_REGULAR)
    .into()
}
