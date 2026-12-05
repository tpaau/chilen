use std::time::Duration;

use chilen_backend::music_lib::{
    Lyrics::{self},
    LyricsAccess, SyncedLyrics,
};
use iced::{Alignment, Element, Length, padding};
use iced_core::text::{IntoFragment, LineHeight};
use iced_m3::{style::Elevation, theme::ColorScheme, widget::shapes};
use iced_widget::{center, column, container, mouse_area, row, scrollable, text};

use crate::gui::{
    ROUNDING_REGULAR, SPACING_REGULAR, SPACING_SMALL,
    font::{self, bold_text},
    icons::{self, icon_outlined},
    widget::icon_shape::IconShape,
};

pub const FONT_SIZE: f32 = font::SIZE_LARGER;

// TODO: In case of synced lyrics, the scrollable should follow the currently playing line
fn synced_lyrics<'a, Message: 'a + Clone>(
    theme: &'a impl ColorScheme,
    lyrics: SyncedLyrics,
    player_position: Duration,
    on_segment_pressed: &'a impl Fn(Duration) -> Message,
) -> Element<'a, Message> {
    let current_line = lyrics.active_tag(player_position);
    let enhanced_lrc = lyrics.is_enhanced_lrc();
    let lines: Vec<Element<'_, Message>> = lyrics
        .lines
        .clone()
        .into_iter()
        .map(|l| {
            let current_segment = l.active_tag(player_position);
            let segments: Vec<Element<'_, Message>> = l
                .segments
                .clone()
                .into_iter()
                .map(|s| {
                    let active = s.is_active(player_position);
                    let current = current_line
                        .map(|current| *current == l)
                        .unwrap_or_default()
                        && current_segment
                            .map(|current| *current == s)
                            .unwrap_or_default();
                    // TODO: Maybe it should be user-configurable how lyrics are highlighted here?
                    let color = if current && enhanced_lrc {
                        theme.primary()
                    } else if active {
                        theme.on_surface()
                    } else {
                        theme.on_surface_variant().scale_alpha(0.6)
                    };
                    mouse_area(bold_text(s.content).size(FONT_SIZE).color(color))
                        .interaction(iced::mouse::Interaction::Pointer)
                        .on_press(on_segment_pressed(s.timestamp))
                        .into()
                })
                .collect();

            row(segments).wrap().into()
        })
        .collect();

    column(lines)
        .width(Length::Fill)
        .spacing(SPACING_REGULAR)
        .into()
}

pub fn view<'a, Message: 'a + Clone>(
    theme: &'a impl ColorScheme,
    lyrics: Option<chilen_backend::music_lib::Lyrics>,
    player_position: Duration,
    on_segment_pressed: &'a impl Fn(Duration) -> Message,
    lyrics_padding: f32,
    show_errors: bool,
) -> Element<'a, Message> {
    if let Some(lyrics) = lyrics {
        match lyrics {
            Lyrics::Synced(lyrics) => container(
                scrollable(synced_lyrics(
                    theme,
                    *lyrics,
                    player_position,
                    on_segment_pressed,
                ))
                .style(|_, status| iced_m3::style::scrollable(status, theme)),
            )
            .padding(lyrics_padding)
            .into(),
            Lyrics::Unsynced { reason, lyrics } => {
                let lyrics = bold_text(lyrics)
                    .line_height(LineHeight::Absolute(iced::Pixels(
                        FONT_SIZE + SPACING_REGULAR,
                    )))
                    .color(theme.on_surface())
                    .size(FONT_SIZE);

                let scroll = container(
                    scrollable(lyrics)
                        .style(|_, status| iced_m3::style::scrollable(status, theme))
                        .height(Length::Fill)
                        .width(Length::Fill),
                )
                .padding(padding::horizontal(lyrics_padding))
                .into();

                if show_errors && let chilen_backend::music_lib::LyricsError::Timestamp(e) = reason
                {
                    let message = format!(
                        "These lyrics appear to be synchronized, but the timestamp order is incorrect. {e}. Showing lyrics without synchronization."
                    );
                    let rounding = ROUNDING_REGULAR;
                    let dialog = container(
                        container(
                            row![
                                icon_outlined(*icons::ERROR, icons::SIZE_LARGER)
                                    .color(theme.on_error()),
                                text(message).size(font::SIZE_SMALL).color(theme.on_error()),
                            ]
                            .align_y(Alignment::Center)
                            .spacing(rounding),
                        )
                        .padding(SPACING_SMALL)
                        .width(Length::Fill)
                        .style(move |_| {
                            iced_widget::container::Style::default()
                                .background(theme.error())
                                .border(iced::Border::default().rounded(rounding))
                                .shadow(iced_m3::style::shadow(theme.shadow(), Elevation::Level2))
                        }),
                    );
                    column![scroll, dialog].spacing(SPACING_SMALL).into()
                } else {
                    scroll
                }
            }
        }
    } else {
        center(
            IconShape::new(
                shapes::polymorpher::shapes::cookie4(),
                theme.surface_container_high(),
                icons::LYRICS.into_fragment(),
                theme.on_surface_variant(),
            )
            .label("This is an instrumental", theme.on_surface_variant()),
        )
        .into()
    }
}
