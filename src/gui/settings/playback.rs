use std::time::Duration;

use iced::{Element, Length, Pixels, Task};
use iced_m3::{
    theme::ColorScheme,
    widget::{Action, card::Interaction, slider, switch},
};
use iced_widget::{column, container, opaque, space, stack};

use crate::gui::{
    Chilen, event_loop,
    settings::{
        self, Screen, TITLE_CONTENT_SPACE, card_column, described_control, labeled_control, title,
    },
};

#[derive(Default)]
pub struct State {
    rewind_threshold_slider_position: Option<u64>,
}

const REWIND_THRESHOLD_SLIDER_STEP_COUNT: u64 = 1000;

#[derive(Debug, Clone)]
pub enum Message {
    ToggleShowLyricsErrors,
    ToggleRewindThreshold,
    RewindThresholdSliderMoved(u64),
    RewindThresholdSliderReleased,
}

fn get_rewind_duration(value: u64) -> Duration {
    Duration::from_secs(value / (REWIND_THRESHOLD_SLIDER_STEP_COUNT / 10) + 4)
}

fn get_rewind_value(duration: Duration) -> u64 {
    (duration.as_secs() - 4) * (REWIND_THRESHOLD_SLIDER_STEP_COUNT / 10)
}

fn playback_message(message: Message) -> event_loop::Message {
    event_loop::Message::Settings(settings::Message::Playback(message))
}

impl State {
    /// The slider position currently shown: the in-flight value while dragging,
    /// otherwise the position corresponding to the stored threshold.
    fn rewind_slider_position(&self, stored: Duration) -> u64 {
        self.rewind_threshold_slider_position
            .unwrap_or_else(|| get_rewind_value(stored))
    }
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let content = card_column(
        vec![
            lyrics_errors_card(state),
            rewind_threshold_card(state),
            rewind_threshold_slider_card(state),
        ],
        &state.theme,
    );

    column![title(Screen::Playback.label(), &state.theme), content]
        .spacing(TITLE_CONTENT_SPACE)
        .into()
}

fn lyrics_errors_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    (
        Interaction::Press(Action::Direct(playback_message(
            Message::ToggleShowLyricsErrors,
        ))),
        labeled_control(
            "Show lyrics errors",
            "Whether Chilen should show an error toast when the lyrics of the current song fail to parse.",
            &state.theme,
            switch(&state.theme, state.settings.playback.show_lyrics_errors)
                .on_toggle(playback_message(Message::ToggleShowLyricsErrors)),
            true,
        ),
    )
}

fn rewind_threshold_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    (
        Interaction::Press(Action::Direct(playback_message(
            Message::ToggleRewindThreshold,
        ))),
        labeled_control(
            "Rewind threshold",
            "When enabled, skipping backwards rewinds the current track to its start if it has been playing for longer than the threshold below, instead of going to the previous track.",
            &state.theme,
            switch(
                &state.theme,
                state.settings.playback.rewind_threshold_enabled,
            )
            .on_toggle(playback_message(Message::ToggleRewindThreshold)),
            true,
        ),
    )
}

fn rewind_threshold_slider_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let enabled = state.settings.playback.rewind_threshold_enabled;

    let interaction = if enabled {
        Interaction::NonInteractive
    } else {
        Interaction::Disabled
    };

    let stored = state.settings.playback.rewind_threshold;
    let position = state.settings_state.playback.rewind_slider_position(stored);

    let style = if enabled {
        slider::Style::new(&state.theme)
    } else {
        let on_surface = state.theme.on_surface();

        slider::Style {
            active_track: on_surface.scale_alpha(0.38),
            inactive_track: on_surface.scale_alpha(0.12),
            handle_color: on_surface.scale_alpha(0.38),
            stop_indicator: on_surface.scale_alpha(0.38),
        }
    };

    let slider = slider(
        0.0..=(REWIND_THRESHOLD_SLIDER_STEP_COUNT as f32),
        position as f32,
        |v| playback_message(Message::RewindThresholdSliderMoved(v as u64)),
        style,
    )
    .on_release(playback_message(Message::RewindThresholdSliderReleased));

    // TODO: This is a workaround, slider currently doesn't have a disabled state
    let control: Element<'a, event_loop::Message> = if enabled {
        slider.into()
    } else {
        let cover = opaque(
            container(space())
                .width(Length::Fill)
                .height(Pixels(slider::Size::default().handle_height)),
        );

        stack![slider, cover].into()
    };

    (
        interaction,
        described_control(
            format!(
                "Skipping backwards goes to the previous track during the first {}s of a track; after that, it rewinds the current track to its start.",
                get_rewind_duration(position).as_secs()
            ),
            &state.theme,
            control,
            enabled,
        ),
    )
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::ToggleShowLyricsErrors => {
            state.settings.playback.show_lyrics_errors =
                !state.settings.playback.show_lyrics_errors;
            Task::done(event_loop::Message::Settings(settings::Message::Apply))
        }
        Message::ToggleRewindThreshold => {
            state.settings.playback.rewind_threshold_enabled =
                !state.settings.playback.rewind_threshold_enabled;
            Task::done(event_loop::Message::Settings(settings::Message::Apply))
        }
        Message::RewindThresholdSliderMoved(value) => {
            state
                .settings_state
                .playback
                .rewind_threshold_slider_position = Some(value);
            Task::none()
        }
        Message::RewindThresholdSliderReleased => {
            if let Some(duration) = state
                .settings_state
                .playback
                .rewind_threshold_slider_position
            {
                state.settings.playback.rewind_threshold = get_rewind_duration(duration);
                state
                    .settings_state
                    .playback
                    .rewind_threshold_slider_position = None;
            }
            Task::done(event_loop::Message::Settings(settings::Message::Apply))
        }
    }
}
