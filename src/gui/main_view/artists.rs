use chilen_backend::{music_lib::LibraryItem, playback::QueueSourceKey};
use chilen_widget::virtual_list::VirtualList;
use iced::Element;
use iced_core::text::IntoFragment;
use iced_m3::{theme::ColorScheme, widget::shapes};
use iced_widget::{center, column, space};

use crate::gui::{
    Chilen,
    event_loop::{Message, library, playback},
    icons,
    main_view::{
        self, TOOLBAR_OFFSET,
        top_view::{self, TopView},
    },
    widget::{
        icon_shape::IconShape,
        list::{BUTTON_HEIGHT, BUTTON_SPACING, artist_button::ArtistButton},
    },
};

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    if let Ok(artists) = state.backend.library.artists()
        && !artists.is_empty()
    {
        let highlighted_artist_name = match state.backend.player.queue_source() {
            QueueSourceKey::Artist { name } => Some(name),
            _ => None,
        };

        let content = VirtualList {
            model: artists.into_iter().enumerate(),
            delegate: Box::new(move |(index, artist)| {
                let highlighted = highlighted_artist_name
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
                        initial_position: index,
                    }
                    .into(),
                    press: main_view::Message::TopView(top_view::Message::Navigate(
                        TopView::Artist(artist.clone()),
                    ))
                    .into(),
                    shuffle: playback::Message::ShuffleArtist {
                        artist: artist.clone(),
                        initial_position: Some(index),
                    }
                    .into(),
                    add_to_queue: playback::Message::AddArtistToQueue(artist.clone()).into(),
                    toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                    toggle_menu: main_view::Message::ToggleMenu(index).into(),
                    is_favorite,
                    highlighted,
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
            .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
            .into()
    } else {
        center(
            IconShape::new(
                shapes::polymorpher::shapes::sunny(),
                state.theme.surface_container_high(),
                icons::ARTIST.into_fragment(),
                state.theme.on_surface_variant(),
            )
            .label(
                "Your artists will show up here",
                state.theme.on_surface_variant(),
            ),
        )
        .into()
    }
}
