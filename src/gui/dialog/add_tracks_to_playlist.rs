use std::sync::Arc;

use chilen_backend::music_lib::{Playlist, Track};
use iced::{Alignment, Element, Length};
use iced_m3::{
    theme::ColorScheme,
    widget::{card, spacer},
};
use iced_widget::{column, container, row, scrollable, text};

use crate::{
    THUMBNAIL_SIZE,
    gui::{
        Chilen, ROUNDING_LARGE, SPACING_SMALL, dialog,
        event_loop::{Message, library},
        font::{self, bold_text},
        icons,
        widget::{
            cover_image::CoverImage,
            list::{BUTTON_PADDING, BUTTON_SPACING, card_style},
        },
    },
};

fn playlist_choice<'a>(
    state: &'a Chilen,
    tracks: Vec<Arc<Track>>,
    playlist: Arc<Playlist>,
) -> Element<'a, Message> {
    card(
        card_style(&state.theme),
        row![
            CoverImage {
                image_path: state.backend.covers.fetch(&playlist).map(|c| c.thumbnail),
                icon: *icons::LIBRARY_MUSIC,
                icon_size: icons::SIZE_LARGE,
                icon_color: state.theme.on_surface_variant(),
                container_color: state.theme.surface_container(),
                radius: ROUNDING_LARGE.into(),
                opacity: 1.0,
                width: THUMBNAIL_SIZE.into(),
                height: THUMBNAIL_SIZE.into()
            },
            bold_text(playlist.clone().name.clone().into_string())
                .color(state.theme.on_surface())
                .wrapping(text::Wrapping::None)
                .size(font::SIZE_LARGE)
        ]
        .align_y(Alignment::Center)
        .spacing(BUTTON_SPACING),
    )
    .padding(BUTTON_PADDING)
    .width(Length::Fill)
    .interaction(card::Interaction::Press(iced_m3::widget::Action::Direct(
        library::Message::AddTracksToPlaylist {
            tracks,
            playlist: playlist.clone(),
        }
        .into(),
    )))
    .into()
}

pub(super) fn view<'a>(state: &'a Chilen, tracks: Vec<Arc<Track>>) -> Element<'a, Message> {
    let choices: Element<'_, Message> = match state.backend.library.playlists() {
        Ok(playlists) => column(
            playlists
                .into_iter()
                .map(|p| playlist_choice(state, tracks.clone(), p)),
        )
        .into(),
        Err(e) => text(format!("no library: {e}")).into(),
    };
    let content = column![
        spacer(state.theme.outline_variant()),
        container(
            scrollable(choices).style(|_, status| iced_m3::style::scrollable(status, &state.theme)),
        )
        .max_height(400.0)
    ]
    .spacing(SPACING_SMALL);

    let buttons = vec![iced_m3::widget::dialog::Button {
        on_press: Some(dialog::Message::Close.into()),
        label: "Cancel".to_string(),
        style: iced_m3::widget::button::Style::outlined(&state.theme),
    }];
    iced_m3::widget::dialog(
        iced_m3::widget::dialog::Style::new(&state.theme),
        content,
        buttons,
    )
    .title_font(font::bold())
    .title("Add to playlist")
    .icon_font(icons::filled())
    .icon(*icons::PLAYLIST_ADD)
    .into()
}
