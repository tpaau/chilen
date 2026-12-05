use std::sync::Arc;

use chilen_backend::music_lib::Artist;
use iced::{Alignment, Border, Color, Length, Padding};
use iced_m3::{
    style::{DISABLED_STATE_LAYER_OPACITY, HOVER_STATE_LAYER_OPACITY, PRESSED_STATE_LAYER_OPACITY},
    theme::ColorScheme,
};
use iced_widget::{Button, button, row};

use crate::gui::{
    Chilen, SPACING_SMALLER,
    font::{self, bold_text},
    icons,
    widget::cover_image::CoverImage,
};

pub fn artist_chip<'a, Message: 'a>(state: &'a Chilen, artist: Arc<Artist>) -> Button<'a, Message> {
    let thumbnail_size = Length::Fixed(32.0);
    button(
        row![
            CoverImage {
                image_path: state.backend.covers.fetch(&artist).map(|c| c.thumbnail),
                icon: *icons::ARTIST,
                icon_size: icons::SIZE_SMALLER,
                icon_color: state.theme.on_surface_variant(),
                container_color: state.theme.surface_container(),
                radius: f32::MAX.into(),
                opacity: 1.0,
                width: thumbnail_size,
                height: thumbnail_size,
            },
            bold_text(artist.name.clone().into_string()).size(font::SIZE_REGULAR)
        ]
        .spacing(SPACING_SMALLER)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from(SPACING_SMALLER / 2.0).right(SPACING_SMALLER))
    .style(move |_, status| {
        let state_layer_color = state.theme.on_surface();
        button::Style {
            background: Some(iced::Background::Color(match status {
                button::Status::Active => Color::TRANSPARENT,
                button::Status::Hovered => state_layer_color.scale_alpha(HOVER_STATE_LAYER_OPACITY),
                button::Status::Pressed => {
                    state_layer_color.scale_alpha(PRESSED_STATE_LAYER_OPACITY)
                }
                button::Status::Disabled => {
                    state_layer_color.scale_alpha(DISABLED_STATE_LAYER_OPACITY)
                }
            })),
            text_color: state.theme.on_surface(),
            border: Border::default().rounded(f32::MAX),
            ..Default::default()
        }
    })
}
