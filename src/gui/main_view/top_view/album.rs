use std::sync::Arc;

use chilen_backend::{
    music_lib::{Album, LibraryItem},
    playback::QueueSource,
};
use iced::{Alignment, Element, Length};
use iced_m3::{theme::ColorScheme, widget::spacer};
use iced_widget::{column, responsive, row, space, text};

use crate::gui::{
    Chilen, ROUNDING_LARGE, SPACING_REGULAR, SPACING_SMALL, SPACING_SMALLER, dialog,
    event_loop::{Message, library, playback},
    font,
    formatter::format_long_duration,
    icons,
    main_view::{
        self, TOOLBAR_OFFSET,
        top_view::{self, MAX_COVER_SIZE, MIN_COVER_SIZE, TopView, horizontal_buttons, title},
    },
    widget::{
        artist_chip::artist_chip,
        cover_image::CoverImage,
        list::{
            BUTTON_SPACING, album_button,
            track_button::{self, TrackButton},
        },
        text_spacer::text_spacer,
    },
};

pub(super) fn view<'a>(state: &'a Chilen, album: Arc<Album>) -> Element<'a, Message> {
    let album_cloned = album.clone();
    let display = responsive(move |size| {
        let track_count_text = if album_cloned.tracks.len() == 1 {
            "1 track".to_string()
        } else {
            format!("{} tracks", album_cloned.tracks.len())
        };
        let cover_size = (size.width.min(size.height) / 3.0).clamp(MIN_COVER_SIZE, MAX_COVER_SIZE);

        let mut artist_chips: Vec<Element<'_, Message>> =
            Vec::with_capacity(2 * album_cloned.artists.len() - 1);
        for (i, artist) in album_cloned.artists.iter().enumerate() {
            if let Ok(artist) = state.backend.library.find_artist(artist)
                && let artist = artist
            {
                artist_chips.push(
                    artist_chip(state, artist.clone())
                        .on_press(Message::MainView(main_view::Message::TopView(
                            top_view::Message::Navigate(TopView::Artist(artist.clone())),
                        )))
                        .into(),
                );
                if let Some(len) = album_cloned.artists.len().checked_sub(1)
                    && i < len
                {
                    artist_chips.push(text_spacer(
                        state.theme.on_surface_variant(),
                        font::SIZE_LARGE,
                    ));
                }
            }
        }

        let cover = CoverImage {
            image_path: state.backend.covers.fetch(&album_cloned).map(|c| c.cover),
            icon: *icons::ALBUM,
            icon_size: cover_size / 4.0,
            icon_color: state.theme.on_surface_variant(),
            container_color: state.theme.surface_container(),
            radius: ROUNDING_LARGE.into(),
            opacity: 1.0,
            width: cover_size.into(),
            height: cover_size.into(),
        };

        let item_data = column![
            row![
                text(if album_cloned.tracks.len() == 1 {
                    "Single"
                } else {
                    "Album"
                })
                .size(font::SIZE_REGULAR)
                .color(state.theme.on_surface_variant()),
                album_cloned
                    .date
                    .map(|_| text_spacer(state.theme.on_surface_variant(), font::SIZE_REGULAR)),
                album_cloned.date.map(|date| text(date.year)
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface_variant()))
            ]
            .spacing(SPACING_SMALLER)
            .align_y(Alignment::Center)
            .wrap(),
            title(&state.theme, album_cloned.title.as_ref().to_owned()),
            row![
                text(track_count_text)
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
                text_spacer(state.theme.on_surface_variant(), font::SIZE_LARGE),
                text(format_long_duration(album_cloned.duration))
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
            ]
            .align_y(Alignment::Center)
            .spacing(SPACING_SMALLER)
            .wrap(),
            space().height(Length::Fixed(SPACING_SMALL)),
            row(artist_chips)
                .align_y(Alignment::Center)
                .spacing(SPACING_SMALLER)
                .wrap()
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

    let favorite_item: LibraryItem = album.clone().into();
    let is_favorite = state
        .backend
        .library
        .is_favorite(&favorite_item)
        .unwrap_or_default();
    let play: Message = playback::Message::PlayAlbumNoShuffle {
        album: album.clone(),
        initial_position: 0,
    }
    .into();
    let shuffle: Message = playback::Message::ShuffleAlbum {
        album: album.clone(),
        initial_position: None,
    }
    .into();
    let add_to_queue: Message = playback::Message::AddAlbumToQueue(album.clone()).into();
    let toggle_favorite: Message = library::Message::ToggleFavorite(favorite_item).into();

    let buttons = horizontal_buttons(
        state,
        Some(play.clone()),
        Some(shuffle.clone()),
        move || {
            album_button::menu(
                state,
                is_favorite,
                play.clone(),
                shuffle.clone(),
                add_to_queue.clone(),
                toggle_favorite.clone(),
            )
            .into()
        },
    );

    let highlighted_index = match state.backend.player.queue_source() {
        QueueSource::Album { title } if title == album.title.as_ref() => Some(
            state
                .backend
                .player
                .real_track_index(state.backend.player.queue_position()),
        ),
        _ => None,
    }
    .flatten();

    let track_buttons = album.tracks.iter().enumerate().map(|(index, track)| {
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
                play: playback::Message::PlayAlbumNoShuffle {
                    album: album.clone(),
                    initial_position: index,
                }
                .into(),
                press: playback::Message::PlayAlbum {
                    album: album.clone(),
                    initial_position: index,
                }
                .into(),
                toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                shuffle: Some(
                    playback::Message::ShuffleAlbum {
                        album: album.clone(),
                        initial_position: Some(index),
                    }
                    .into(),
                ),
                add_to_queue: Some(playback::Message::AddTrackToQueue(track.clone()).into()),
                add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![track.clone()]).into(),
                details: None,
                remove: None,
                toggle_menu: main_view::Message::TopView(top_view::Message::ToggleMenu(index))
                    .into(),
            },
            info: track_button::Info::Length,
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
    });

    column![
        display,
        buttons,
        spacer(state.theme.outline_variant()),
        column![
            column(track_buttons).spacing(BUTTON_SPACING),
            space().height(*TOOLBAR_OFFSET)
        ]
    ]
    .width(Length::Fill)
    .spacing(SPACING_REGULAR)
    .into()
}
