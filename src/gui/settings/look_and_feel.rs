use chilen_widget::theme_preview::ThemePreview;
use iced::{Element, Length, Task};
use iced_m3::{
    theme::{
        ColorScheme,
        Mode::{self},
    },
    widget::{Action, card::Interaction, switch},
};
use iced_widget::{
    column, mouse_area, row,
    scrollable::{Direction, Scrollbar},
    space, text,
};

use crate::gui::{
    self, Chilen, SPACING_REGULAR, event_loop,
    font::{self, bold_text},
    settings::{
        self, CLOSE_BUTTON_SIZE, Screen, TITLE_CONTENT_SPACE, card_column, labeled_control, title,
    },
    themes::THEMES,
    widget::theme_mode_preview::ThemeModePreview,
};

#[derive(Debug, Clone)]
pub enum Message {
    SetTheme(usize),
    SetDarkMode(Mode),
    ToggleAutoTheme,
    ToggleVibrantWidgets,
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let themes = THEMES.iter().enumerate().map(|(i, t)| {
        let selected = state.settings.appearance.theme_name == t.name;
        let preview = match state.theme.mode {
            iced_m3::theme::Mode::Dark => {
                ThemePreview::new(t.dark.primary, t.dark.primary_container, t.dark.surface)
                    .selected(selected)
            }
            iced_m3::theme::Mode::Light => {
                ThemePreview::new(t.light.primary, t.light.primary_container, t.light.surface)
                    .selected(selected)
            }
        };

        mouse_area(preview)
            .on_release(event_loop::Message::Settings(
                gui::settings::Message::LookAndFeel(Message::SetTheme(i)),
            ))
            .interaction(iced::mouse::Interaction::Pointer)
            .into()
    });

    let modes = row![
        ThemeModePreview {
            theme: &state.theme.dark,
            label: "Dark",
            selected: state.settings.appearance.theme_mode == Mode::Dark,
            on_press: (!state.settings.appearance.theme_auto_mode).then_some(
                iced_m3::widget::Action::Direct(event_loop::Message::Settings(
                    gui::settings::Message::LookAndFeel(Message::SetDarkMode(Mode::Dark))
                ))
            )
        },
        ThemeModePreview {
            theme: &state.theme.light,
            label: "Light",
            selected: state.settings.appearance.theme_mode == Mode::Light,
            on_press: (!state.settings.appearance.theme_auto_mode).then_some(
                iced_m3::widget::Action::Direct(event_loop::Message::Settings(
                    gui::settings::Message::LookAndFeel(Message::SetDarkMode(Mode::Light))
                ))
            )
        },
    ]
    .spacing(gui::settings::CARD_SPACING);

    let toggle_message = event_loop::Message::Settings(gui::settings::Message::LookAndFeel(
        Message::ToggleAutoTheme,
    ));

    let auto_switch = (
        Interaction::Press(Action::Direct(toggle_message.clone())),
        labeled_control(
            "Automatic theme",
            "Follow your system's light or dark mode preference.",
            &state.theme,
            switch(&state.theme, state.settings.appearance.theme_auto_mode)
                .on_toggle(toggle_message),
            true,
        ),
    );

    let toggle_message = event_loop::Message::Settings(gui::settings::Message::LookAndFeel(
        Message::ToggleVibrantWidgets,
    ));
    let vibrant_widgets_switch = (
        Interaction::Press(Action::Direct(toggle_message.clone())),
        labeled_control(
            "Vibrant widgets",
            "Give the widgets a new fresh look!",
            &state.theme,
            switch(&state.theme, state.settings.appearance.vibrant_widgets)
                .on_toggle(toggle_message),
            true,
        ),
    );

    let switches = card_column(vec![auto_switch, vibrant_widgets_switch], &state.theme);

    let themes = iced_m3::widget::card(
        gui::settings::card_style(&state.theme),
        column![
            column![
                bold_text("Palette")
                    .size(font::SIZE_LARGER)
                    .color(state.theme.on_surface()),
                text("Make Chilen yours!")
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface_variant()),
            ],
            iced_widget::scrollable(row(themes).spacing(SPACING_REGULAR))
                .direction(Direction::Horizontal(Scrollbar::default()))
                .style(|_, status| iced_m3::style::scrollable(status, &state.theme)),
        ]
        .spacing(SPACING_REGULAR),
    )
    .width(Length::Fill);

    let content = column![
        title(Screen::LookAndFeel.label(), &state.theme),
        column![
            themes,
            modes,
            column![space().height(gui::settings::ITEM_SPACING / 2.0), switches]
                .spacing(gui::settings::ITEM_SPACING)
        ]
        .spacing(gui::settings::CARD_SPACING)
    ]
    .spacing(TITLE_CONTENT_SPACE);

    iced_widget::scrollable(column![content, space().height(CLOSE_BUTTON_SIZE.height)])
        .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
        .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::SetTheme(i) => {
            let theme = &THEMES[i];
            state.settings.appearance.theme_name = theme.name.to_string();
            state.theme = theme.clone().into_theme(state.theme.mode);
        }
        Message::SetDarkMode(mode) => {
            state.settings.appearance.theme_mode = mode;
            state.theme.mode = mode;
        }
        Message::ToggleAutoTheme => {
            state.settings.appearance.theme_auto_mode = !state.settings.appearance.theme_auto_mode;
            if state.settings.appearance.theme_auto_mode {
                state.theme.mode = state.host_theme_preference;
            } else {
                state.theme.mode = state.settings.appearance.theme_mode;
            }
        }
        Message::ToggleVibrantWidgets => {
            state.settings.appearance.vibrant_widgets = !state.settings.appearance.vibrant_widgets;
        }
    }
    Task::done(event_loop::Message::Settings(settings::Message::Apply))
}
