use std::sync::Arc;

use chilen_backend::music_lib::{Album, LibraryItem, is_favorite};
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
        self,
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

        let artist_chips = state.library.as_ref().map(|lib| {
            let mut artist_chips: Vec<Element<'_, Message>> =
                Vec::with_capacity(2 * album_cloned.artists.len() - 1);
            for (i, artist) in album_cloned.artists.iter().enumerate() {
                if let Some(artist) = lib.find_artist(artist) {
                    artist_chips.push(
                        artist_chip(&state.theme, artist.clone())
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
            artist_chips
        });

        let cover = CoverImage {
            image_path: album_cloned.cover.cover().ok(),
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
            artist_chips.map(|c| row(c)
                .align_y(Alignment::Center)
                .spacing(SPACING_SMALLER)
                .wrap())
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
    let is_favorite = is_favorite(&favorite_item).unwrap_or_default();
    let play = Message::Playback(playback::Message::PlayAlbumNoShuffle {
        album: album.clone(),
        initial_position: 0,
    });
    let shuffle = Message::Playback(playback::Message::ShuffleAlbum {
        album: album.clone(),
        initial_position: None,
    });
    let add_to_queue = Message::Playback(playback::Message::AddAlbumToQueue(album.clone()));
    let toggle_favorite = Message::Library(library::Message::ToggleFavorite(favorite_item));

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

    let highlighted_index = state.player_state.as_ref().and_then(|p| {
        if let chilen_backend::playback::QueueSource::Album { title: t } = &p.queue_source
            && t == album.title.as_ref()
        {
            p.real_track_index(p.position)
        } else {
            None
        }
    });

    let track_buttons = album.tracks.iter().enumerate().map(|(index, track)| {
        let favorite_item: LibraryItem = track.clone().into();
        let is_favorite =
            chilen_backend::music_lib::is_favorite(&favorite_item).unwrap_or_default();
        TrackButton {
            state,
            track: track.clone(),
            is_favorite,
            messages: track_button::Messages {
                play: Message::Playback(playback::Message::PlayAlbumNoShuffle {
                    album: album.clone(),
                    initial_position: index,
                }),
                press: Message::Playback(playback::Message::PlayAlbum {
                    album: album.clone(),
                    initial_position: index,
                }),
                toggle_favorite: Message::Library(library::Message::ToggleFavorite(favorite_item)),
                shuffle: Some(Message::Playback(playback::Message::ShuffleAlbum {
                    album: album.clone(),
                    initial_position: Some(index),
                })),
                add_to_queue: Some(Message::Playback(playback::Message::AddTrackToQueue(
                    track.clone(),
                ))),
                add_to_playlist: Message::Dialog(dialog::Message::AddTracksToPlaylist(vec![
                    track.clone(),
                ])),
                details: None,
                remove: None,
                toggle_menu: Message::MainView(main_view::Message::TopView(
                    top_view::Message::ToggleMenu(index),
                )),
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
        column(track_buttons).spacing(BUTTON_SPACING)
    ]
    .width(Length::Fill)
    .spacing(SPACING_REGULAR)
    .into()
}
