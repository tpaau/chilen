mod about;
mod library;
mod look_and_feel;
mod playback;

use std::sync::LazyLock;

use iced::{Alignment, Border, Element, Length, Pixels, Task, color, padding};
use iced_core::text::{IntoFragment, LineHeight::Absolute};
use iced_m3::{
    style::{Elevation, shadow},
    theme::{Accent, ColorScheme},
    widget::{
        Action, button,
        card::{self, Card, Interaction},
        fab::{self},
        hybrid_icon::Icon,
        navrail::{self, CONTAINER_EXPANDED_MIN_WIDTH, Item},
        shapes::polymorpher::{
            RoundedPolygon,
            shapes::{
                clover4, clover8, cookie4, cookie6, cookie7, cookie9, cookie12, sunny, very_sunny,
            },
        },
        spacer,
    },
};
use iced_widget::{center, column, container, opaque, row, scrollable, space, stack, text};

use crate::gui::{
    Chilen, GOTH_CORNER_ROUNDING, ROUNDING_LARGE, ROUNDING_REGULAR, SPACING_REGULAR, SPACING_SMALL,
    SPACING_SMALLER,
    dialog::Dialog,
    event_loop,
    font::{self, bold_text},
    icons::{self, INFO, LIBRARY_MUSIC, PALETTE, PLAY_ARROW, icon_filled},
};

const MAX_WIDTH: f32 = 1000.0;
pub(super) const TITLE_CONTENT_SPACE: f32 = SPACING_REGULAR;
pub(super) const CARD_SPACING: f32 = iced_m3::widget::card::MAX_CARD_BETWEEN_PADDING;
pub(super) const ITEM_SPACING: f32 = 2.0 * CARD_SPACING;
pub(super) static CLOSE_BUTTON_SIZE: LazyLock<button::Size> = LazyLock::new(button::Size::medium);

pub static AVAILABLE_SHAPES: LazyLock<[RoundedPolygon; 9]> = LazyLock::new(|| {
    [
        cookie12(),
        cookie4(),
        cookie6(),
        cookie7(),
        cookie9(),
        sunny(),
        very_sunny(),
        clover4(),
        clover8(),
    ]
});

#[repr(usize)]
#[derive(Debug, Default, Clone, Copy)]
pub enum Screen {
    #[default]
    LookAndFeel,
    Library,
    Playback,
    About,
}

impl Screen {
    fn label<'a>(&self) -> text::Fragment<'a> {
        match self {
            Screen::LookAndFeel => "Look and feel",
            Screen::Library => "Library",
            Screen::Playback => "Playback",
            Screen::About => "About",
        }
        .into_fragment()
    }

    fn icon(&self) -> char {
        match self {
            Screen::LookAndFeel => *PALETTE,
            Screen::Library => *LIBRARY_MUSIC,
            Screen::Playback => *PLAY_ARROW,
            Screen::About => *INFO,
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    fn view<'a>(&self, state: &'a Chilen) -> Element<'a, event_loop::Message> {
        match self {
            Screen::LookAndFeel => look_and_feel::view(state),
            Screen::Library => library::view(state),
            Screen::Playback => playback::view(state),
            Screen::About => about::view(state),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Close,
    SwitchScreen(Screen),
    LookAndFeel(look_and_feel::Message),
    Playback(playback::Message),
    Library(library::Message),
    Reset,
    Apply,
}

impl From<look_and_feel::Message> for event_loop::Message {
    fn from(message: look_and_feel::Message) -> Self {
        Self::Settings(Message::LookAndFeel(message))
    }
}

impl From<playback::Message> for event_loop::Message {
    fn from(message: playback::Message) -> Self {
        Self::Settings(Message::Playback(message))
    }
}

impl From<library::Message> for event_loop::Message {
    fn from(message: library::Message) -> Self {
        Self::Settings(Message::Library(message))
    }
}

pub struct State {
    pub screen: Option<Screen>,
    pub(super) playback: playback::State,
    /// When the user-triggered library reindex started.
    pub(super) reindex_started: Option<std::time::Instant>,
    /// How long the last user-triggered reindex took.
    pub(super) last_reindex: Option<std::time::Duration>,
    random_shape: RoundedPolygon,
    random_accent: Accent,
}

impl Default for State {
    fn default() -> Self {
        let accents = [Accent::Primary, Accent::Secondary, Accent::Tertiary];
        let shapes = &AVAILABLE_SHAPES;
        let random_shape = shapes[rand::random_range(0..=(shapes.len() - 1))].clone();
        let random_accent = accents[rand::random_range(0..=(accents.len() - 1))];

        Self {
            screen: None,
            random_shape,
            random_accent,
            playback: playback::State::default(),
            reindex_started: None,
            last_reindex: None,
        }
    }
}

pub(super) fn title<'a>(
    title: impl IntoFragment<'a>,
    theme: &(impl ColorScheme + ?Sized),
) -> Element<'a, event_loop::Message> {
    bold_text(title)
        .size(32.0)
        .line_height(Absolute(Pixels(32.0)))
        .color(theme.on_surface())
        .into()
}

pub(super) fn label_with_description<'a>(
    label: impl IntoFragment<'a>,
    description: impl IntoFragment<'a>,
    theme: &'a (impl ColorScheme + ?Sized),
    enabled: bool,
) -> Element<'a, event_loop::Message>
where
    Message: 'a,
{
    let opacity = if enabled { 1.0 } else { 0.7 };
    column![
        text(label)
            .size(font::SIZE_LARGE)
            .color(theme.on_surface().scale_alpha(opacity)),
        text(description)
            .size(font::SIZE_REGULAR)
            .color(theme.on_surface_variant().scale_alpha(opacity))
    ]
    .width(Length::Fill)
    .spacing(SPACING_SMALLER)
    .into()
}

fn labeled_control_aligned<'a>(
    label: impl IntoFragment<'a>,
    description: impl IntoFragment<'a>,
    theme: &'a (impl ColorScheme + ?Sized),
    widget: impl Into<Element<'a, event_loop::Message>>,
    enabled: bool,
    align: Alignment,
) -> Element<'a, event_loop::Message>
where
    Message: 'a + Clone,
{
    let content = label_with_description(label, description, theme, enabled);
    row(vec![content, widget.into()])
        .spacing(SPACING_REGULAR)
        .align_y(align)
        .into()
}

pub(super) fn labeled_control<'a>(
    label: impl IntoFragment<'a>,
    description: impl IntoFragment<'a>,
    theme: &'a (impl ColorScheme + ?Sized),
    widget: impl Into<Element<'a, event_loop::Message>>,
    enabled: bool,
) -> Element<'a, event_loop::Message>
where
    Message: 'a + Clone,
{
    labeled_control_aligned(label, description, theme, widget, enabled, Alignment::Start)
}

/// Like [`labeled_control`], but the control is vertically centered against the label
/// column instead of top-aligned.
pub(super) fn centered_control<'a>(
    label: impl IntoFragment<'a>,
    description: impl IntoFragment<'a>,
    theme: &'a (impl ColorScheme + ?Sized),
    widget: impl Into<Element<'a, event_loop::Message>>,
    enabled: bool,
) -> Element<'a, event_loop::Message>
where
    Message: 'a + Clone,
{
    labeled_control_aligned(label, description, theme, widget, enabled, Alignment::Center)
}

pub(super) fn described_control<'a, Message>(
    description: impl IntoFragment<'a>,
    theme: &'a (impl ColorScheme + ?Sized),
    widget: impl Into<Element<'a, Message>>,
    enabled: bool,
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    let opacity = if enabled { 1.0 } else { 0.7 };

    column![
        text(description)
            .size(font::SIZE_REGULAR)
            .color(theme.on_surface_variant().scale_alpha(opacity)),
        widget.into(),
    ]
    .spacing(SPACING_REGULAR)
    .into()
}

pub(super) fn card_style(theme: &(impl ColorScheme + ?Sized)) -> card::Style {
    card::Style {
        border: Border::default().rounded(ROUNDING_LARGE),
        ..card::Style::elevated(theme)
    }
}

fn card_column<'a, Message>(
    content: Vec<(Interaction<'a, Message>, impl Into<Element<'a, Message>>)>,
    theme: &(impl ColorScheme + ?Sized),
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    let mut base_style = card::Style::elevated(theme);
    let radius_large = 24.0;
    base_style.border.radius = 4.0.into();

    let len = content.len();
    let cards: Vec<_> = content
        .into_iter()
        .enumerate()
        .map(|(index, (interaction, widget))| {
            let mut style = base_style;
            if index == 0 {
                style.border.radius.top_left = radius_large;
                style.border.radius.top_right = radius_large;
            }
            if index == len - 1 {
                style.border.radius.bottom_left = radius_large;
                style.border.radius.bottom_right = radius_large;
            }

            Card::new(style, widget)
                .interaction(interaction)
                .width(Length::Fill)
                .into()
        })
        .collect();

    column(cards).spacing(2.0).into()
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

pub(super) fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::Open => state.settings_state.screen = Some(Screen::default()),
        Message::Close => state.settings_state.screen = None,
        Message::SwitchScreen(screen) => state.settings_state.screen = Some(screen),
        Message::LookAndFeel(message) => {
            return look_and_feel::update(state, message);
        }
        Message::Playback(message) => return playback::update(state, message),
        Message::Library(message) => return library::update(state, message),
        Message::Reset => state.dialog = Dialog::ResetSettings,
        Message::Apply => {
            crate::settings::save(state);
        }
    }
    Task::none()
}

pub(super) fn view<'a>(state: &'a Chilen) -> Option<Element<'a, event_loop::Message>> {
    state.settings_state.screen.map(|screen| {
        let rounding = ROUNDING_REGULAR;

        let close_button = button(
            button::Style {
                elevation: button::ElevationStates {
                    shadow_color: state.theme.shadow(),
                    idle: Elevation::Level3,
                    disabled: Elevation::Level0,
                    hover: Elevation::Level3,
                    press: Elevation::Level3,
                },
                ..button::Style::filled(&state.theme, Accent::Primary)
            },
            button::Content::Label("Close".into()),
        )
        .size(*CLOSE_BUTTON_SIZE)
        .on_press(Message::Close.into());

        let items = [
            Screen::LookAndFeel,
            Screen::Library,
            Screen::Playback,
            Screen::About,
        ]
        .into_iter()
        .map(|screen| Item {
            icon_active: Icon::Text {
                text: screen.icon().into_fragment(),
                font: Some(icons::filled()),
            },
            icon_inactive: Icon::Text {
                text: screen.icon().into_fragment(),
                font: Some(icons::outlined()),
            },
            badge: None,
            label: screen.label(),
            on_press: Message::SwitchScreen(screen).into(),
        })
        .collect();

        let active_index = screen.index();
        let navrail = iced_m3::widget::navrail(navrail::Style::new(&state.theme), items)
            .mode(navrail::Mode::Expanded {
                width: Pixels(CONTAINER_EXPANDED_MIN_WIDTH),
            })
            .fab(navrail::Fab {
                icon: Icon::Text {
                    text: icons::RESET_SETTINGS.into_fragment(),
                    font: Some(icons::filled()),
                },
                label: "Reset settings".into(),
                style: fab::Style::fab_tonal(&state.theme, Accent::Tertiary),
                on_press: Action::Direct(Message::Reset.into()),
            })
            .container_vertical_padding(iced_m3::widget::navrail::ITEM_OFFSET)
            .active(active_index);

        let content_padding = SPACING_REGULAR;
        let content = row![
            container(navrail).style(move |_| container::Style::default()
                .background(state.theme.surface_container())
                .border(Border::default().rounded(rounding))),
            container(
                stack![
                    scrollable(column![screen.view(state), space().height(56)])
                        .style(|_, status| iced_m3::style::scrollable(status, &state.theme)),
                    container(close_button)
                        .padding(iced_m3::widget::fab::EDGE_SPACING - content_padding)
                        .align_right(Length::Fill)
                        .align_bottom(Length::Fill)
                ]
                .width(Length::Fill)
                .height(Length::Fill)
            )
            .style(move |_| {
                container::Style::default()
                    .background(state.theme.surface())
                    .border(Border::default().rounded(GOTH_CORNER_ROUNDING))
            })
            .padding(content_padding)
        ];

        opaque(
            container(
                center(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .max_width(MAX_WIDTH)
                    .style(move |_| {
                        container::Style::default()
                            .background(state.theme.surface_container())
                            .border(Border::default().rounded(rounding))
                            .shadow(shadow(state.theme.shadow(), Elevation::Level3))
                    }),
            )
            .align_x(Alignment::Center)
            .style(|_| container::Style::default().background(color!(0x000000).scale_alpha(0.3)))
            .padding(64),
        )
    })
}
