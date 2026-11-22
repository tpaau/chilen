use std::sync::LazyLock;

use iced::{Alignment, Border, Element, Length, Pixels};
use iced_core::{
    image::Handle,
    text::{IntoFragment, LineHeight},
};
use iced_m3::{
    theme::ColorScheme,
    widget::{
        badge, button,
        button_group::{self, standard::GroupItem},
        card,
        hybrid_icon::Icon,
        standard_button_group,
    },
};
use iced_widget::{column, container, image, row, space, text};

use crate::{
    COMMIT, VERSION,
    gui::{
        Chilen, ROUNDING_LARGE, SPACING_LARGE, SPACING_REGULAR, SPACING_SMALL, SPACING_SMALLER,
        event_loop::Message,
        font::{self, bold_text},
        icons::{self},
        settings::{CLOSE_BUTTON_SIZE, Entry, table},
        widget::icon_shape::IconShape,
    },
};

const PFP_IMAGE: &[u8] = include_bytes!("../../../resources/images/pfp.png");
static PFP_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_bytes(PFP_IMAGE));
const BIO_TEXT: &str = "Hi, I'm tpaau - the dev behind Chilen!";
const REPOSITORY_URL: &str = "https://github.com/tpaau/chilen";
const WEBSITE_URL: &str = "https://tpaau.github.io/chilen/";
const CONTACT_URL: &str = "https://tpaau.dev/#contact";
static DEBUG_ENTRIES: LazyLock<Vec<Entry<'static>>> = LazyLock::new(|| {
    vec![
        Entry::new(*icons::COMMIT, "Commit hash", COMMIT),
        Entry::new(*icons::CODE, "Version", VERSION),
    ]
});

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    let accent = state.settings_state.random_accent;

    let logo_stuff = column![
        IconShape::new(
            state.settings_state.random_shape.clone(),
            accent.color(&state.theme),
            icons::SNOWFLAKE.into_fragment(),
            accent.on_color(&state.theme),
        )
        .size(260.0)
        .icon_size(180.0),
        column![
            badge(
                badge::Style {
                    container_color: accent.color_container(&state.theme),
                    label_color: accent.on_color_container(&state.theme),
                    container_border: Border::default().rounded(f32::MAX)
                },
                bold_text("Chilen")
                    .color(state.theme.on_surface())
                    .size(50)
                    .line_height(LineHeight::Absolute(Pixels(50.0)))
            )
            .label(format!("v{VERSION}")),
            text("Fully offline music player for your library").color(state.theme.on_surface())
        ]
        .align_x(Alignment::Center)
        .spacing(SPACING_SMALLER),
    ]
    .align_x(Alignment::Center)
    .spacing(SPACING_REGULAR);

    let buttons = standard_button_group(vec![
        GroupItem::new(
            button(
                button::Style::filled(&state.theme, accent),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::CODE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Source Code".into(),
                },
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(REPOSITORY_URL.to_owned())),
            true,
        ),
        GroupItem::new(
            button(
                button::Style::filled(&state.theme, accent),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::LANGUAGE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Website".into(),
                },
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(WEBSITE_URL.to_owned())),
            true,
        ),
    ])
    .spacing(button_group::standard::SPACING_MEDIUM);

    let profile_card = card(
        card::Style {
            border: Border::default()
                .rounded(ROUNDING_LARGE)
                .color(state.theme.outline_variant())
                .width(1),
            ..card::Style::outlined(&state.theme)
        },
        row![
            image(PFP_HANDLE.clone()).border_radius(f32::MAX),
            column![
                bold_text("tpaau")
                    .color(state.theme.on_surface())
                    .size(24.0),
                text(BIO_TEXT)
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface_variant())
            ]
            .spacing(SPACING_SMALLER)
            .width(Length::Fill),
            button(
                button::Style::outlined(&state.theme),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::MAIL.into_fragment(),
                        font: Some(icons::filled())
                    },
                    label: "Contact".into()
                }
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(CONTACT_URL.to_owned()))
        ]
        .spacing(SPACING_SMALL)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill);

    let debug_info = table("Info", DEBUG_ENTRIES.to_vec(), &state.theme);

    let content = container(
        column![logo_stuff, buttons, profile_card, debug_info]
            .spacing(2.0 * SPACING_LARGE)
            .align_x(Alignment::Center),
    )
    .center_x(Length::Fill);

    iced_widget::scrollable(column![content, space().height(CLOSE_BUTTON_SIZE.height)])
        .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
        .into()
}
