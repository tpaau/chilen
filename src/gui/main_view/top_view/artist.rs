use std::sync::Arc;

use chilen_backend::{
    music_lib::{Artist, LibraryItem},
    playback::QueueSource,
};
use iced::{Alignment, Element, Length};
use iced_m3::{theme::ColorScheme, widget::spacer};
use iced_widget::{column, responsive, row, space, text};

use crate::gui::{
    Chilen, SPACING_REGULAR, SPACING_SMALLER, dialog,
    event_loop::{Message, library, playback},
    font::{self, bold_text},
    icons,
    main_view::{
        self, TOOLBAR_OFFSET,
        top_view::{self, MAX_COVER_SIZE, MIN_COVER_SIZE, horizontal_buttons, title},
    },
    widget::{
        cover_image::CoverImage,
        list::{
            BUTTON_SPACING,
            album_button::{self, AlbumButton},
            artist_button,
            track_button::{self, TrackButton},
        },
        text_spacer::text_spacer,
    },
};

pub(super) fn view<'a>(state: &'a Chilen, artist: Arc<Artist>) -> Element<'a, Message> {
    let artist_cloned = artist.clone();
    let display = responsive(move |size| {
        let cover_size = (size.width.min(size.height) / 3.0).clamp(MIN_COVER_SIZE, MAX_COVER_SIZE);

        let track_count_text = if artist_cloned.tracks.len() == 1 {
            "1 track".to_string()
        } else {
            format!("{} tracks", artist_cloned.tracks.len())
        };
        let album_count_text = if artist_cloned.albums.len() == 1 {
            "1 album".to_string()
        } else {
            format!("{} albums", artist_cloned.albums.len())
        };

        let cover = CoverImage {
            image_path: state.backend.covers.fetch(&artist_cloned).map(|c| c.cover),
            icon: *icons::ARTIST,
            icon_size: cover_size / 4.0,
            icon_color: state.theme.on_surface_variant(),
            container_color: state.theme.surface_container(),
            radius: f32::MAX.into(),
            opacity: 1.0,
            width: cover_size.into(),
            height: cover_size.into(),
        };

        let item_data = column![
            text("Artist")
                .size(font::SIZE_REGULAR)
                .color(state.theme.on_surface_variant()),
            title(&state.theme, artist_cloned.name.to_string()),
            row![
                text(album_count_text)
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
                text_spacer(state.theme.on_surface_variant(), font::SIZE_LARGE),
                text(track_count_text)
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
            ]
            .align_y(Alignment::Center)
            .spacing(SPACING_SMALLER)
            .wrap(),
        ];

        row![cover, item_data]
            .align_y(Alignment::Center)
            .spacing(SPACING_REGULAR)
            .wrap()
            .into()
    })
    .height(Length::Shrink)
    .width(Length::Shrink);

    let buttons = {
        let artist = artist.clone();
        let play_no_shuffle: Message = playback::Message::PlayArtistNoShuffle {
            artist: artist.clone(),
            initial_position: 0,
        }
        .into();
        let shuffle: Message = playback::Message::ShuffleArtist {
            artist: artist.clone(),
            initial_position: None,
        }
        .into();

        horizontal_buttons(
            state,
            Some(play_no_shuffle.clone()),
            Some(shuffle.clone()),
            move || {
                let favorite_item = artist.clone().into();
                let is_favorite = state
                    .backend
                    .library
                    .is_favorite(&favorite_item)
                    .unwrap_or_default();

                artist_button::menu(
                    state,
                    play_no_shuffle.clone(),
                    shuffle.clone(),
                    playback::Message::AddArtistToQueue(artist.clone()).into(),
                    library::Message::ToggleFavorite(favorite_item).into(),
                    is_favorite,
                )
                .into()
            },
        )
    };

    let highlighted_album_title = match state.backend.player.queue_source() {
        QueueSource::Album { title } => Some(title),
        _ => None,
    };
    let album_buttons: Vec<_> = artist
        .albums
        .iter()
        .enumerate()
        .map(|(index, album)| {
            let favorite_item: LibraryItem = album.clone().into();
            let is_favorite = state
                .backend
                .library
                .is_favorite(&favorite_item)
                .unwrap_or_default();
            AlbumButton {
                state,
                album: album.clone(),
                info: vec![album_button::Info::Date],
                play: playback::Message::PlayAlbumNoShuffle {
                    album: album.clone(),
                    initial_position: 0,
                }
                .into(),
                press: main_view::Message::TopView(top_view::Message::Navigate(
                    super::TopView::Album(album.clone()),
                ))
                .into(),
                shuffle: playback::Message::ShuffleAlbum {
                    album: album.clone(),
                    initial_position: None,
                }
                .into(),
                add_to_queue: playback::Message::AddAlbumToQueue(album.clone()).into(),
                toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                toggle_menu: main_view::Message::TopView(top_view::Message::ToggleMenu(index))
                    .into(),
                menu_opened: state.main_view.button_menu == Some(index),
                is_favorite,
                highlighted: highlighted_album_title
                    .as_ref()
                    .map(|t| t == album.title.as_ref())
                    .unwrap_or_default(),
            }
            .into()
        })
        .collect();

    let highlighted_index = match state.backend.player.queue_source() {
        QueueSource::Artist { name } if name == artist.name.as_ref() => state
            .backend
            .player
            .real_track_index(state.backend.player.queue_position()),
        _ => None,
    };
    let track_buttons = artist.tracks.iter().enumerate().map(|(index, track)| {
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
                play: playback::Message::PlayArtistNoShuffle {
                    artist: artist.clone(),
                    initial_position: index,
                }
                .into(),
                press: playback::Message::PlayArtist {
                    artist: artist.clone(),
                    initial_position: index,
                }
                .into(),
                toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                shuffle: Some(
                    playback::Message::ShuffleArtist {
                        artist: artist.clone(),
                        initial_position: Some(index),
                    }
                    .into(),
                ),
                add_to_queue: Some(playback::Message::AddTrackToQueue(track.clone()).into()),
                add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![track.clone()]).into(),
                details: None,
                remove: None,
                toggle_menu: main_view::Message::TopView(top_view::Message::ToggleMenu(
                    index + artist.albums.len(),
                ))
                .into(),
            },
            info: track_button::Info::Album,
            status: if highlighted_index
                .map(|highlighted| highlighted == index)
                .unwrap_or_default()
            {
                track_button::Status::Playing
            } else {
                track_button::Status::Idle
            },
            vibrant: state.settings.appearance.vibrant_widgets,
            menu_opened: state.main_view.button_menu == Some(index + artist.albums.len()),
        }
        .into()
    });

    let has_albums = !album_buttons.is_empty();
    let albums_section = has_albums.then_some(
        column![
            spacer(state.theme.outline_variant()),
            bold_text("Albums")
                .color(state.theme.on_surface())
                .size(font::SIZE_LARGE),
            column(album_buttons).spacing(BUTTON_SPACING),
        ]
        .spacing(SPACING_REGULAR),
    );

    column![
        display,
        buttons,
        albums_section,
        spacer(state.theme.outline_variant()),
        {
            if has_albums {
                Some(
                    bold_text("Tracks")
                        .color(state.theme.on_surface())
                        .size(font::SIZE_LARGE),
                )
            } else {
                None
            }
        },
        column![
            column(track_buttons).spacing(BUTTON_SPACING),
            space().height(*TOOLBAR_OFFSET)
        ]
    ]
    .width(Length::Fill)
    .spacing(SPACING_REGULAR)
    .into()
}
