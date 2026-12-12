mod bottom_panel;
mod playback_control;

use std::time::Duration;

use iced::{Element, Padding, Task};
use iced_m3::theme::ColorScheme;
use iced_widget::{column, container};
use log::warn;
use serde::{Deserialize, Serialize};

use crate::gui::{Chilen, SPACING_REGULAR, event_loop, main_view::VIEW_INNER_PADDING};

#[derive(Debug, Clone)]
pub enum Message {
    Next,
    Previous,
    TogglePlaying,
    ToggleShuffle,
    ToggleLooping,
    SeekSliderMoved(f32),
    SeekSliderReleased,
    SetPlayerPosition(Duration),
    OpenLyrics,
    OpenQueue,
    PlayTrack(usize),
    TrackButtonPoppedIn(usize),
    TrackButtonPoppedOut(usize),
    RemoveFromQueue(usize),
    ToggleMenu(usize),
    ToggleMainMenu,
}

// TODO: Save the last opened tab
#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Lyrics,
    #[default]
    Queue,
}

/// A seek the user has committed to (drag or release) that the backend has not applied yet.
///
/// `set_position` only means "accepted" (async contract), so the UI shows `ratio` instead of
/// the backend position until [`confirm_seek`] sees it land; clearing on release would snap
/// the slider back for a frame before `PlayerStateChanged` arrives. `queue_index` detects the
/// queue moving on (skip/end) while a seek is pending.
#[derive(Debug, Clone, Copy)]
struct PendingSeek {
    ratio: f32,
    queue_index: Option<usize>,
}

#[derive(Default)]
pub struct State {
    seek: Option<PendingSeek>,
    pub main_menu_opened: bool,
    pub visible_tracks: Vec<bool>,
    pub button_menu: Option<usize>,
}

impl State {
    /// The slider ratio to display: a drag or not-yet-confirmed seek, if any.
    pub fn seek_ratio(&self) -> Option<f32> {
        self.seek.map(|seek| seek.ratio)
    }
}

pub fn view<'a>(state: &'a Chilen, width: f32) -> Element<'a, event_loop::Message> {
    // TODO: The queue should be put in a navigation bar with the track artwork for compact displays.
    container(
        column![playback_control::view(state), bottom_panel::view(state)].spacing(SPACING_REGULAR),
    )
    .style(|_| container::Style::default().background(state.theme.surface_container()))
    .width(width)
    .padding(Padding::from(VIEW_INNER_PADDING))
    .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::ToggleShuffle => {
            let _ = state.backend.player.toggle_shuffle_state();
        }
        Message::Previous => {
            let _ = state.backend.player.skip_previous();
        }
        Message::TogglePlaying => {
            let _ = state.backend.player.toggle_playing();
        }
        Message::Next => {
            let _ = state.backend.player.skip_next();
        }
        Message::ToggleLooping => {
            state.backend.player.cycle_loop_state();
        }
        Message::SeekSliderMoved(value) => {
            state.playback_view.seek = Some(PendingSeek {
                ratio: value,
                queue_index: state.backend.player.queue_position(),
            });
        }
        Message::SeekSliderReleased => {
            if let Some(seek) = state.playback_view.seek {
                let ratio = seek.ratio.clamp(0.0, 1.0);
                state.playback_view.seek = Some(PendingSeek {
                    ratio,
                    queue_index: seek.queue_index,
                });
                let track_duration = state
                    .backend
                    .player
                    .current_track()
                    .map(|t| t.duration)
                    .unwrap_or_default();
                let position = Duration::from_secs_f32(track_duration.as_secs_f32() * ratio);
                let _ = state.backend.player.set_position(position);
            }
        }
        Message::OpenLyrics => {
            state.persistent.playback_tab = Tab::Lyrics;
            state.save_persistent();
        }
        Message::OpenQueue => {
            state.persistent.playback_tab = Tab::Queue;
            state.save_persistent();
        }
        Message::SetPlayerPosition(position) => {
            let _ = state.backend.player.set_position(position);
            // Same optimistic override as `SeekSliderReleased`: hold the clicked position
            // until the backend reports it.
            let ratio = state
                .backend
                .player
                .current_track()
                .map(|t| t.duration.as_secs_f32())
                .filter(|secs| *secs != 0.0)
                .map(|secs| (position.as_secs_f32() / secs).clamp(0.0, 1.0));
            state.playback_view.seek = ratio.map(|ratio| PendingSeek {
                ratio,
                queue_index: state.backend.player.queue_position(),
            });
        }
        Message::PlayTrack(index) => {
            let _ = state.backend.player.play(Some(index));
        }
        Message::TrackButtonPoppedIn(index) => {
            let visible = &mut state.playback_view.visible_tracks;
            if index >= visible.len() {
                // The row fired before the queue-sized resize (startup) or after a
                // shrink: grow so the flag lands. Entries past the queue length are
                // never read, and the next resize truncates them.
                visible.resize(index + 1, false);
            }
            visible[index] = true;
        }
        Message::TrackButtonPoppedOut(index) => {
            if index < state.playback_view.visible_tracks.len() {
                state.playback_view.visible_tracks[index] = false;
            } else {
                warn!(
                    "Track index {index} exceeds the range of the virtual list: {}",
                    state.playback_view.visible_tracks.len()
                );
            }
        }
        Message::RemoveFromQueue(index) => {
            let _ = state.backend.player.remove_from_queue(vec![index]);
        }
        Message::ToggleMenu(index) => {
            if state.playback_view.button_menu == Some(index) {
                state.playback_view.button_menu = None;
            } else {
                state.playback_view.button_menu = Some(index);
            }
        }
        Message::ToggleMainMenu => {
            state.playback_view.main_menu_opened = !state.playback_view.main_menu_opened
        }
    }
    Task::none()
}

/// Slider-ratio tolerance for treating the backend position as having caught up with a
/// pending seek (float noise on `Duration * ratio`, but below one slider tick's worth of
/// visible jump).
const SEEK_CONFIRM_EPSILON: f32 = 0.002;

/// Drops the pending seek override once the backend position lands on it.
///
/// Called on every [`chilen_backend::Event::PlayerStateChanged`]: an event can also be an
/// unrelated position tick queued before the seek was applied, so the override is only
/// released when the position actually matches, or the queue moved on (skip/end), or there
/// is no track left to confirm against. Match uses distance, not `>=`, so a backward seek
/// is not "confirmed" by the stale position in front of it.
pub fn confirm_seek(state: &mut Chilen) {
    let Some(seek) = state.playback_view.seek else {
        return;
    };

    let confirmed = match state.backend.player.current_track() {
        Some(track) if track.duration.as_secs_f32() != 0.0 => {
            state.backend.player.queue_position() == seek.queue_index
                && (state.backend.player.position().as_secs_f32() / track.duration.as_secs_f32()
                    - seek.ratio)
                    .abs()
                    <= SEEK_CONFIRM_EPSILON
        }
        // Nothing to confirm against: no current track, or a zero-length one.
        _ => true,
    };

    if confirmed {
        state.playback_view.seek = None;
    }
}
