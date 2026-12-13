use std::path::PathBuf;

use chilen_backend::music_lib::covers::{self, CoverResolution};
use dirs::home_dir;
use iced::{Alignment, Element, Length, Task};
use iced_core::text::IntoFragment;
use iced_m3::{
    theme::{Accent, ColorScheme},
    widget::{
        Action, button, button_group, card::Interaction, connected_button_group, hybrid_icon::Icon,
    },
};
use iced_widget::{column, text};
use log::{error, info, trace};

use crate::gui::{
    Chilen, SPACING_REGULAR, SPACING_SMALLER, dialog,
    event_loop::{self, library},
    font::{self, bold_text},
    formatter::format_long_duration,
    icons::{self},
    settings::{
        self, Entry, Screen, TITLE_CONTENT_SPACE, card_column, centered_control,
        label_with_description, labeled_control, table, title,
    },
};

#[derive(Debug, Clone)]
pub enum Message {
    SetCoverResolution(CoverResolution),
    SetCoverFormat(covers::ImageFormat),
    PickSourceDirectory,
    SetSourceDirectory(Option<rfd::FileHandle>),
}

const ACTION_BUTTON_WIDTH: f32 = 216.0;

fn cover_quality_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let buttons = [
        ("Low", CoverResolution::Low),
        ("Balanced", CoverResolution::Balanced),
        ("High", CoverResolution::High),
        ("Lossless", CoverResolution::Lossless),
    ]
    .into_iter()
    .map(|(text, resolution)| button_group::connected::Button {
        content: button::Content::Label(text.into()),
        on_press: Some(Message::SetCoverResolution(resolution).into()),
        selected: state.settings.library.cover_resolution == resolution,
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
        on_press: Some(Message::SetCoverFormat(format).into()),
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
            .on_press(Message::PickSourceDirectory.into()),
            true,
        ),
    )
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
                    .backend
                    .library
                    .track_count()
                    .map(|c| c.to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::ALBUM,
                "Albums loaded",
                state
                    .backend
                    .library
                    .album_count()
                    .map(|c| c.to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::ARTIST,
                "Artists loaded",
                state
                    .backend
                    .library
                    .artist_count()
                    .map(|c| c.to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::GENRES,
                "Genres loaded",
                state
                    .backend
                    .library
                    .genre_count()
                    .map(|c| c.to_string())
                    .unwrap_or("Unavailable".to_string()),
            ),
            Entry::new(
                *icons::SCHEDULE,
                "Total duration",
                state
                    .backend
                    .library
                    .total_duration()
                    .map(format_long_duration)
                    .unwrap_or("Unavailable".to_string()),
            ),
        ],
        &state.theme,
    );

    (Interaction::NonInteractive, library_stats)
}

fn value_separators<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    (
        Interaction::Press(Action::Direct(
            dialog::Message::ShowValueSeparatorsEditor.into(),
        )),
        label_with_description(
            "Multi-value separators",
            "Configure characters that denote multiple tag values",
            &state.theme,
            true,
        ),
    )
}

fn reload_section<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let label = if state.settings_state.reindex_started.is_some() {
        "Reloading\u{2026}"
    } else {
        "Reload library"
    };

    let reload_button = button(
        button::Style::filled(&state.theme, Accent::Secondary),
        button::Content::Full {
            icon: Icon::Text {
                text: icons::RESTART_ALT.into_fragment(),
                font: Some(icons::filled()),
            },
            label: label.into(),
        },
    )
    .size(button::Size::medium().width(Length::Fixed(ACTION_BUTTON_WIDTH)))
    .on_press(library::Message::Reload.into());

    let caption = match state.settings_state.last_reindex {
        Some(taken) if taken.as_millis() < 100 => format!("(took {}ms)", taken.as_millis()),
        Some(taken) => format!("(took {:.1}s)", taken.as_secs_f64()),
        None => "(not measured yet)".to_string(),
    };
    let control = column![
        reload_button,
        text(caption)
            .size(font::SIZE_SMALL)
            .color(state.theme.on_surface_variant())
    ]
    .spacing(SPACING_SMALLER)
    .align_x(Alignment::Center);

    (
        Interaction::NonInteractive,
        labeled_control(
            "Reload library",
            "Reload the music library to find new tracks",
            &state.theme,
            control,
            true,
        ),
    )
}

fn purge_cover_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    (
        Interaction::NonInteractive,
        centered_control(
            "Purge cover cache",
            "Delete every cached cover image. Covers are re-extracted on demand the next time they are displayed.",
            &state.theme,
            button(
                button::Style::filled(&state.theme, Accent::Secondary),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::DELETE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Purge".into(),
                },
            )
            .size(button::Size::medium().width(Length::Fixed(ACTION_BUTTON_WIDTH)))
            .on_press(library::Message::PurgeCoverCache.into()),
            true,
        ),
    )
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let main_section = card_column(
        vec![
            source_picker(state),
            library_info(state),
            value_separators(state),
            reload_section(state),
        ],
        &state.theme,
    );

    let cover_section = column![
        bold_text("Covers")
            .size(font::SIZE_LARGER)
            .color(state.theme.on_surface()),
        card_column(
            vec![
                cover_quality_card(state),
                cover_format_card(state),
                purge_cover_card(state),
            ],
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
        Message::SetCoverResolution(resolution) => {
            if state.settings.library.cover_resolution != resolution {
                state.settings.library.cover_resolution = resolution;
            }
            state.backend.covers.config.set_cover_resolution(resolution);
            return Task::batch(vec![
                Task::done(library::Message::PurgeCoverCache.into()),
                Task::done(settings::Message::Apply.into()),
            ]);
        }
        Message::SetCoverFormat(format) => {
            if state.settings.library.cover_format != format {
                state.settings.library.cover_format = format;
            }
            state.backend.covers.config.set_format(format);
            return Task::batch(vec![
                Task::done(library::Message::PurgeCoverCache.into()),
                Task::done(settings::Message::Apply.into()),
            ]);
        }
        Message::PickSourceDirectory => {
            return Task::perform(
                rfd::AsyncFileDialog::new()
                    .set_directory(home_dir().unwrap_or(PathBuf::from(".")))
                    .pick_folder(),
                |handle| Message::SetSourceDirectory(handle).into(),
            );
        }
        Message::SetSourceDirectory(file_handle) => match file_handle {
            Some(handle) => {
                trace!("Settings the library source directory to {handle:?}");

                let path = handle.path().to_path_buf();

                if !path.is_dir() {
                    let msg = format!("The picked library source {path:?} is not a directory");
                    error!("{msg}");
                    return Task::done(dialog::Message::ShowError(msg).into());
                }

                if let Err(error) = std::fs::read_dir(&path) {
                    let msg =
                        format!("The picked library source {path:?} is not readable: {error}");
                    error!("{msg}");
                    return Task::done(dialog::Message::ShowError(msg).into());
                }

                state.settings.library.library_source = path;
            }
            None => info!("Didn't get the handle, guessing the user cancelled the action"),
        },
    }
    Task::done(settings::Message::Apply.into())
}
