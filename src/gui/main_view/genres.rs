use chilen_backend::{music_lib::LibraryItem, playback::QueueSourceKey};
use chilen_widget::virtual_list::VirtualList;
use iced::{Element, Length};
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
        list::{BUTTON_HEIGHT, BUTTON_SPACING, genre_button::GenreButton},
    },
};

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    if let Ok(genres) = state.backend.library.genres()
        && !genres.is_empty()
    {
        let highlighted_name = match state.backend.player.queue_source() {
            QueueSourceKey::Genre { name } => Some(name),
            _ => None,
        };

        let content = VirtualList {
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
                    toggle_menu: main_view::Message::ToggleMenu(index).into(),
                    is_favorite,
                    highlighted,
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
                shapes::polymorpher::shapes::sunny(),
                state.theme.surface_container_high(),
                icons::GENRES.into_fragment(),
                state.theme.on_surface_variant(),
            )
            .label(
                "Your genres will show up here",
                state.theme.on_surface_variant(),
            ),
        )
        .into()
    }
}
