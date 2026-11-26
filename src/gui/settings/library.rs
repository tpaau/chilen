use std::path::PathBuf;

use iced::{Alignment, Element, Length, Task};
use iced_m3::{
    theme::{Accent, ColorScheme},
    widget::{button, card},
};
use iced_widget::{column, row, space, text};

use crate::{
    gui::{
        self, Chilen, LoadingState, SPACING_REGULAR,
        dialog::Dialog,
        event_loop,
        font::{self, bold_text},
        settings::{CLOSE_BUTTON_SIZE, Screen, TITLE_CONTENT_SPACE, title},
    },
    settings,
};

#[derive(Debug, Clone)]
pub enum Message {
    OpenMusicDirDialog,
    MusicDirSelected(Option<PathBuf>),
    ResetMusicDir,
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let is_custom = state.settings.music_dir.is_some();
    let current_path = state.settings.resolved_music_dir();

    let choose_button = button(
        button::Style::tonal(&state.theme, Accent::Primary),
        button::Content::Label("Choose folder".into()),
    )
    .on_press(event_loop::Message::Settings(
        gui::settings::Message::Library(Message::OpenMusicDirDialog),
    ));

    let mut actions = row![choose_button].spacing(SPACING_REGULAR);
    if is_custom {
        let reset_button = button(
            button::Style::outlined(&state.theme),
            button::Content::Label("Reset".into()),
        )
        .on_press(event_loop::Message::Settings(
            gui::settings::Message::Library(Message::ResetMusicDir),
        ));
        actions = actions.push(reset_button);
    }

    let music_dir_card = card(
        gui::settings::card_style(&state.theme),
        row![
            column![
                bold_text("Music directory")
                    .size(font::SIZE_LARGER)
                    .color(state.theme.on_surface()),
                text("Folder scanned for your audio library.")
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface_variant()),
                text(current_path.display().to_string())
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface()),
            ]
            .spacing(4)
            .width(Length::Fill),
            actions,
        ]
        .spacing(SPACING_REGULAR)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill);

    let content = column![title(Screen::Library.label(), &state.theme), music_dir_card]
        .spacing(TITLE_CONTENT_SPACE);

    iced_widget::scrollable(column![content, space().height(CLOSE_BUTTON_SIZE.height)])
        .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
        .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::OpenMusicDirDialog => Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .set_title("Select music directory")
                    .pick_folder()
                    .await
                    .map(|handle| handle.path().to_path_buf())
            },
            |path| {
                event_loop::Message::Settings(gui::settings::Message::Library(
                    Message::MusicDirSelected(path),
                ))
            },
        ),
        Message::MusicDirSelected(Some(path)) => {
            apply_music_dir(state, Some(path));
            Task::none()
        }
        Message::MusicDirSelected(None) => Task::none(),
        Message::ResetMusicDir => {
            apply_music_dir(state, None);
            Task::none()
        }
    }
}

fn apply_music_dir(state: &mut Chilen, new_dir: Option<PathBuf>) {
    let target_dir = new_dir
        .clone()
        .unwrap_or_else(settings::Settings::default_music_dir);
    match chilen_backend::set_music_dir(target_dir) {
        Ok(()) => {
            state.settings.music_dir = new_dir;
            settings::save(state);
            state.loading_state = LoadingState::Loading;
        }
        Err(e) => {
            state.dialog = Dialog::Error(format!("Failed to set music directory: {e}"));
        }
    }
}
