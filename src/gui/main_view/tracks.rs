use chilen_backend::{music_lib::LibraryItem, playback::QueueSource};
use chilen_widget::virtual_list::VirtualList;
use iced::{Element, Length};
use iced_core::text::IntoFragment;
use iced_m3::theme::ColorScheme;
use iced_widget::{center, column, space};

use crate::gui::{
    Chilen, dialog,
    event_loop::{Message, library, playback},
    icons,
    main_view::{self, NavTab, TOOLBAR_OFFSET},
    widget::{
        icon_shape::IconShape,
        list::{
            BUTTON_HEIGHT, BUTTON_SPACING,
            track_button::{self, TrackButton},
        },
    },
};

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    if let Ok(tracks) = state.backend.library.tracks()
        && !tracks.is_empty()
    {
        let highlighted_index = match state.backend.player.queue_source() {
            QueueSource::Library => state.backend.player.real_queue_index(),
            _ => None,
        };

        let content = VirtualList {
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
                        play: playback::Message::PlayAllTracksNoShuffle {
                            initial_position: index,
                        }
                        .into(),
                        press: playback::Message::PlayAllTracks {
                            initial_position: index,
                        }
                        .into(),
                        toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                        shuffle: Some(
                            playback::Message::ShuffleAllTracks {
                                initial_position: Some(index),
                            }
                            .into(),
                        ),
                        add_to_queue: Some(
                            playback::Message::AddTrackToQueue(track.clone()).into(),
                        ),
                        add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![track.clone()])
                            .into(),
                        details: None,
                        remove: None,
                        toggle_menu: main_view::Message::ToggleMenu(index).into(),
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
            }),
            delegate_height: BUTTON_HEIGHT,
            visibilities: state.main_view.visible.as_deref().unwrap_or(&[]),
            list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
            on_show: Box::new(|i| main_view::Message::ButtonPoppedIn(i).into()),
            on_hide: Box::new(|i| main_view::Message::ButtonPoppedOut(i).into()),
        };

        iced_widget::scrollable(column![content, space().height(*TOOLBAR_OFFSET)])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
            .into()
    } else {
        center(
            IconShape::new(
                NavTab::Tracks.shape(),
                state.theme.surface_container_high(),
                icons::MUSIC_NOTE.into_fragment(),
                state.theme.on_surface_variant(),
            )
            .label(
                "Your tracks will show up here",
                state.theme.on_surface_variant(),
            ),
        )
        .into()
    }
}
