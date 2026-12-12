use chilen_backend::music_lib::LibraryItem;
use chilen_widget::virtual_list::VirtualList;
use iced::Element;
use iced_core::text::IntoFragment;
use iced_m3::{theme::ColorScheme, widget::shapes};
use iced_widget::{center, column, container, space, stack};

use crate::gui::{
    Chilen, SPACING_SMALL, dialog,
    event_loop::{Message, library},
    icons, playback_view,
    widget::{
        icon_shape::IconShape,
        list::{
            BUTTON_HEIGHT,
            track_button::{self, TrackButton},
        },
    },
};

pub(super) fn view<'a>(state: &'a Chilen, additional_padding: f32) -> Element<'a, Message> {
    if !state.backend.player.queue_empty() {
        let position = state.backend.player.queue_position();

        let track_buttons: Element<'_, Message> = VirtualList {
            model: state.backend.player.track_ids().into_iter().enumerate(),
            delegate: Box::new(move |(virtual_index, track_id)| {
                let Ok(track) = state.backend.library.find_track_by_id(track_id) else {
                    // The library dropped this id between the queue read and now: keep
                    // the row's height without content.
                    return space().height(BUTTON_HEIGHT).into();
                };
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
                        play: playback_view::Message::PlayTrack(virtual_index).into(),
                        press: playback_view::Message::PlayTrack(virtual_index).into(),
                        toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                        shuffle: None,
                        add_to_queue: None,
                        add_to_playlist: dialog::Message::AddTracksToPlaylist(vec![track.clone()])
                            .into(),
                        details: None,
                        remove: Some(playback_view::Message::RemoveFromQueue(virtual_index).into()),
                        toggle_menu: playback_view::Message::ToggleMenu(virtual_index).into(),
                    },
                    info: track_button::Info::Artist,
                    status: match position {
                        Some(position) if virtual_index < position => track_button::Status::Dimmed,
                        Some(position) if virtual_index == position => {
                            track_button::Status::Playing
                        }
                        _ => track_button::Status::Idle,
                    },
                    vibrant: state.settings.appearance.vibrant_widgets,
                    menu_opened: state.playback_view.button_menu == Some(virtual_index),
                }
                .into()
            }),
            delegate_height: BUTTON_HEIGHT,
            visibilities: &state.playback_view.visible_tracks,
            list: Box::new(|buttons| column(buttons).spacing(SPACING_SMALL).into()),
            on_show: Box::new(|i| playback_view::Message::TrackButtonPoppedIn(i).into()),
            on_hide: Box::new(|i| playback_view::Message::TrackButtonPoppedOut(i).into()),
        }
        .into();

        // FIX: The `stack` works around the state management issue in `scrollable`
        container(stack![iced_widget::scrollable(track_buttons).style(
            |_, status| iced_m3::style::scrollable(status, &state.theme)
        )])
        .padding(additional_padding)
        .into()
    } else {
        center(
            IconShape::new(
                shapes::polymorpher::shapes::cookie4(),
                state.theme.surface_container_high(),
                icons::QUEUE_MUSIC.into_fragment(),
                state.theme.on_surface_variant(),
            )
            .label("The queue is empty", state.theme.on_surface_variant()),
        )
        .into()
    }
}
