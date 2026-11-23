use iced::{Alignment, Element, Task};
use iced_m3::{theme::ColorScheme, widget::switch};
use iced_widget::{column, row};

use crate::{
    gui::{
        Chilen, SPACING_LARGE, SPACING_REGULAR, SPACING_SMALL,
        dialog::{self, Dialog},
        event_loop,
        font::{self, text},
    },
    settings::ValueSeparators,
};

#[derive(Debug, Clone)]
pub enum ToggleSeparator {
    Comma,
    Semicolon,
    Slash,
    Plus,
    Ampersand,
}

impl From<ToggleSeparator> for event_loop::Message {
    fn from(value: ToggleSeparator) -> Self {
        Self::Dialog(dialog::Message::ValueSeparatorsEditor(value))
    }
}

// TODO: Toggles should be used here instead of switches
pub fn view<'a>(
    state: &'a Chilen,
    value_separators: &'a ValueSeparators,
) -> Element<'a, event_loop::Message> {
    let switch = |label: &'a str,
                  toggled: bool,
                  message: ToggleSeparator|
     -> Element<'a, event_loop::Message> {
        row![
            switch(&state.theme, toggled).on_toggle(message.into()),
            iced_widget::text(label)
                .size(font::SIZE_REGULAR)
                .color(state.theme.on_surface())
        ]
        .spacing(SPACING_SMALL)
        .align_y(Alignment::Center)
        .into()
    };

    let warning = "Warning: Using this settings may result in some tags being incorrectly interpreted as having multiple values. You can resolve this by prefixing unwanted separator characters with a backslash (\\).";
    column![
        column(vec![
            switch("Comma (,)", value_separators.comma, ToggleSeparator::Comma),
            switch(
                "Semicolon (;)",
                value_separators.semicolon,
                ToggleSeparator::Semicolon,
            ),
            switch("Slash (/)", value_separators.slash, ToggleSeparator::Slash),
            switch("Plus (+)", value_separators.plus, ToggleSeparator::Plus),
            switch(
                "Ampersand (&)",
                value_separators.ampersand,
                ToggleSeparator::Ampersand,
            ),
        ])
        .spacing(SPACING_REGULAR),
        text(warning)
            .color(state.theme.on_surface_variant())
            .size(font::SIZE_SMALL)
    ]
    .spacing(SPACING_LARGE)
    .into()
}

pub fn update(state: &mut Chilen, message: ToggleSeparator) -> Task<event_loop::Message> {
    let state = match &mut state.dialog {
        Dialog::ValueSeparatorsEditor(state) => state,
        _ => return Task::none(),
    };

    match message {
        ToggleSeparator::Comma => state.comma = !state.comma,
        ToggleSeparator::Semicolon => state.semicolon = !state.semicolon,
        ToggleSeparator::Slash => state.slash = !state.slash,
        ToggleSeparator::Plus => state.plus = !state.plus,
        ToggleSeparator::Ampersand => state.ampersand = !state.ampersand,
    }
    Task::none()
}
