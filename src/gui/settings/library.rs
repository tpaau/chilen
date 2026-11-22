use std::path::PathBuf;

use chilen_backend::music_lib::indexer::covers;
use dirs::home_dir;
use iced::{Alignment, Element, Length, Task, padding};
use iced_core::text::IntoFragment;
use iced_m3::{
    theme::{Accent, ColorScheme},
    widget::{
        button, button_group, card::Interaction, connected_button_group, hybrid_icon::Icon, spacer,
    },
};
use iced_widget::{column, container, row, space, text};
use log::{error, info, trace};

use crate::gui::{
    Chilen, SPACING_REGULAR, SPACING_SMALL, dialog, event_loop,
    font::{self, bold_text},
    formatter::format_long_duration,
    icons::{self, icon_filled},
    settings::{self, Screen, TITLE_CONTENT_SPACE, card_column, labeled_control, title},
};

#[derive(Debug, Clone)]
pub enum Message {
    SetCoverQuality(covers::Quality),
    SetCoverFormat(covers::ImageFormat),
    PickSourceDirectory,
    SetSourceDirectory(Option<rfd::FileHandle>),
}

fn library_message(message: Message) -> event_loop::Message {
    event_loop::Message::Settings(settings::Message::Library(message))
}

fn cover_quality_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let buttons = [
        ("Low", covers::Quality::Low),
        ("Default", covers::Quality::Default),
        ("High", covers::Quality::High),
        ("Lossless", covers::Quality::Lossless),
    ]
    .into_iter()
    .map(|(text, quality)| button_group::connected::Button {
        content: button::Content::Label(text.into()),
        on_press: Some(library_message(Message::SetCoverQuality(quality))),
        selected: state.settings.library.cover_quality == quality,
    })
    .collect();

    let buttons = connected_button_group(
        button::Style::filled(&state.theme, Accent::Primary),
        buttons,
    );

    (
        Interaction::NonInteractive,
        labeled_control(
            "Cover resolution",
            "The resolution of cached cover images. Lower resolutions take up less space and time to load.",
            &state.theme,
            buttons,
            true,
        ),
    )
}

fn cover_format_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let buttons = [
        ("PNG", covers::ImageFormat::Png),
        ("WEBP", covers::ImageFormat::WebP),
    ]
    .into_iter()
    .map(|(text, format)| button_group::connected::Button {
        content: button::Content::Label(text.into()),
        on_press: Some(library_message(Message::SetCoverFormat(format))),
        selected: state.settings.library.cover_format == format,
    })
    .collect();

    let buttons = connected_button_group(
        button::Style::filled(&state.theme, Accent::Primary),
        buttons,
    );

    (
        Interaction::NonInteractive,
        labeled_control(
            "Cover format",
            "The format used for cached covers. PNG images preserve all the details, while the WEBP format is more lightweight at the cost of reduced quality.",
            &state.theme,
            buttons,
            true,
        ),
    )
}

fn source_picker<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    (
        Interaction::NonInteractive,
        labeled_control(
            "Library source",
            "Pick which folder Chilen should scan when looking for your music.",
            &state.theme,
            button(
                button::Style::filled(&state.theme, Accent::Primary),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::FOLDER.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Pick Folder".into(),
                },
            )
            .size({
                let mut size = button::Size::medium();
                size.corner_radius.shape_morph = false;
                size
            })
            .on_press(library_message(Message::PickSourceDirectory)),
            true,
        ),
    )
}

#[derive(Clone)]
struct Entry<'a> {
    icon: text::Fragment<'a>,
    label: text::Fragment<'a>,
    value: text::Fragment<'a>,
}

impl<'a> Entry<'a> {
    pub fn new(
        icon: impl IntoFragment<'a>,
        label: impl IntoFragment<'a>,
        value: impl IntoFragment<'a>,
    ) -> Self {
        Self {
            icon: icon.into_fragment(),
            label: label.into_fragment(),
            value: value.into_fragment(),
        }
    }
}

fn entry<'a>(
    entry: Entry<'a>,
    theme: &(impl ColorScheme + ?Sized),
) -> Element<'a, event_loop::Message> {
    container(
        row![
            icon_filled(entry.icon, icons::SIZE_REGULAR).color(theme.on_surface_variant()),
            text(entry.label)
                .color(theme.on_surface_variant())
                .size(font::SIZE_REGULAR),
            space().width(Length::Fill),
            text(entry.value)
                .size(font::SIZE_REGULAR)
                .color(theme.on_surface_variant())
        ]
        .spacing(SPACING_SMALL)
        .align_y(Alignment::Center),
    )
    .padding(padding::vertical(SPACING_SMALL))
    .into()
}

fn table<'a>(
    title: impl IntoFragment<'a>,
    entries: Vec<Entry<'a>>,
    theme: &(impl ColorScheme + ?Sized),
) -> Element<'a, event_loop::Message> {
    let mut collected_entries: Vec<Element<'a, event_loop::Message>> =
        Vec::with_capacity(entries.len() * 2 - 1);
    let len = entries.len();
    for (i, e) in entries.into_iter().enumerate() {
        collected_entries.push(entry(e, theme));
        if i < len - 1 {
            collected_entries.push(
                container(spacer(theme.outline_variant()))
                    .padding(padding::horizontal(SPACING_SMALL / 2.0))
                    .into(),
            );
        }
    }

    column![
        bold_text(title)
            .color(theme.on_surface())
            .size(font::SIZE_LARGER),
        column(collected_entries),
    ]
    .align_x(Alignment::Center)
    .spacing(SPACING_SMALL)
    .into()
}

fn library_info<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let library_stats = table(
        "Statistics",
        vec![
            Entry::new(
                *icons::FOLDER,
                "Source folder",
                state.settings.library.library_source.to_string_lossy(),
            ),
            Entry::new(
                *icons::MUSIC_NOTE,
                "Tracks loaded",
                state
                    .library
                    .as_ref()
                    .map(|l| l.tracks.len().to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::ALBUM,
                "Albums loaded",
                state
                    .library
                    .as_ref()
                    .map(|l| l.albums.len().to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::ARTIST,
                "Artists loaded",
                state
                    .library
                    .as_ref()
                    .map(|l| l.artists.len().to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::GENRES,
                "Genres loaded",
                state
                    .library
                    .as_ref()
                    .map(|l| l.genres.len().to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::SCHEDULE,
                "Total duration",
                state
                    .library
                    .as_ref()
                    .map(|l| format_long_duration(l.total_duration))
                    .unwrap_or("Unavailable".to_string()),
            ),
        ],
        &state.theme,
    );

    (Interaction::NonInteractive, library_stats)
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let main_section = card_column(
        vec![source_picker(state), library_info(state)],
        &state.theme,
    );

    let cover_section = column![
        bold_text("Covers")
            .size(font::SIZE_LARGER)
            .color(state.theme.on_surface()),
        card_column(
            vec![cover_quality_card(state), cover_format_card(state)],
            &state.theme
        )
    ]
    .spacing(SPACING_REGULAR);

    column![
        title(Screen::Library.label(), &state.theme),
        column![main_section, cover_section].spacing(28.0)
    ]
    .spacing(TITLE_CONTENT_SPACE)
    .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::SetCoverQuality(quality) => {
            if state.settings.library.cover_quality != quality {
                state.settings.library.cover_quality = quality;
                return Task::done(event_loop::Message::Settings(settings::Message::Apply));
            }
        }
        Message::SetCoverFormat(format) => {
            if state.settings.library.cover_format != format {
                state.settings.library.cover_format = format;
                return Task::done(event_loop::Message::Settings(settings::Message::Apply));
            }
        }
        Message::PickSourceDirectory => {
            return Task::perform(
                rfd::AsyncFileDialog::new()
                    .set_directory(home_dir().unwrap_or(PathBuf::from(".")))
                    .pick_folder(),
                |handle| library_message(Message::SetSourceDirectory(handle)),
            );
        }
        Message::SetSourceDirectory(file_handle) => match file_handle {
            Some(handle) => {
                trace!("Settings the library source directory to {handle:?}");

                let path = handle.path().to_path_buf();

                if !path.is_dir() {
                    let msg = format!("The picked library source {path:?} is not a directory");
                    error!("{msg}");
                    return Task::done(event_loop::Message::Dialog(dialog::Message::ShowError(
                        msg,
                    )));
                }

                if let Err(error) = std::fs::read_dir(&path) {
                    let msg =
                        format!("The picked library source {path:?} is not readable: {error}");
                    error!("{msg}");
                    return Task::done(event_loop::Message::Dialog(dialog::Message::ShowError(
                        msg,
                    )));
                }

                state.settings.library.library_source = path;
                return Task::done(event_loop::Message::Settings(settings::Message::Apply));
            }
            None => info!("Didn't get the handle, guessing the user cancelled the action"),
        },
    }
    Task::none()
}
