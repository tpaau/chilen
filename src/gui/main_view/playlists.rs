use std::ops::Not;

use chilen_backend::{music_lib::LibraryItem, playback::QueueSource};
use chilen_widget::virtual_list::VirtualList;
use iced::{Element, Length, padding, widget::column};
use iced_core::text::IntoFragment;
use iced_m3::{
    theme::{Accent, ColorScheme},
    widget::{Action, fab_menu, hybrid_icon::Icon, shapes},
};
use iced_widget::{bottom_right, center, space, stack};

use crate::gui::{
    Chilen, SPACING_SMALL, dialog,
    event_loop::{Message, library, playback},
    icons,
    main_view::{
        self, TOOLBAR_OFFSET,
        top_view::{self, TopView},
    },
    widget::{
        icon_shape::IconShape,
        list::{
            BUTTON_HEIGHT, BUTTON_SPACING,
            playlist_button::{self, PlaylistButton},
        },
    },
};

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    let fab = {
        bottom_right(fab_menu(
            fab_menu::Style::new(&state.theme, Accent::default()),
            vec![
                iced_m3::widget::fab_menu::Item {
                    on_press: Action::Direct(dialog::Message::ImportPlaylist.into()),
                    label: "Import playlist".into(),
                    icon: Icon::Text {
                        text: icons::UPLOAD_FILE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                },
                iced_m3::widget::fab_menu::Item {
                    on_press: Action::Direct(dialog::Message::CreatePlaylist.into()),
                    label: "New playlist".into(),
                    icon: Icon::Text {
                        text: icons::PLAYLIST_ADD.into_fragment(),
                        font: Some(icons::filled()),
                    },
                },
            ],
            None,
        ))
        .padding(padding::bottom(SPACING_SMALL))
    };

    if let Ok(playlists) = state.backend.library.playlists()
        && !playlists.is_empty()
    {
        let highlighted_name = match state.backend.player.queue_source() {
            QueueSource::Playlist { id: _, name } => Some(name),
            _ => None,
        };

        let content =
            VirtualList {
                model: playlists.into_iter().enumerate(),
                delegate: Box::new(move |(index, playlist)| {
                    let favorite_item: LibraryItem = playlist.clone().into();
                    let is_favorite = state
                        .backend
                        .library
                        .is_favorite(&favorite_item)
                        .unwrap_or_default();

                    PlaylistButton {
                        state,
                        playlist: playlist.clone(),
                        press: main_view::Message::TopView(top_view::Message::Navigate(
                            TopView::Playlist(playlist.clone()),
                        ))
                        .into(),
                        toggle_menu: main_view::Message::ToggleMenu(index).into(),
                        messages: playlist_button::Messages {
                            play: playlist.tracks.is_empty().not().then_some(
                                playback::Message::PlayPlaylist {
                                    playlist: playlist.clone(),
                                    initial_position: 0,
                                }
                                .into(),
                            ),
                            shuffle: playlist.tracks.is_empty().not().then_some(
                                playback::Message::ShufflePlaylist {
                                    playlist: playlist.clone(),
                                    initial_position: None,
                                }
                                .into(),
                            ),
                            add_to_queue: playlist.tracks.is_empty().not().then_some(
                                playback::Message::AddPlaylistToQueue(playlist.clone()).into(),
                            ),
                            export: playlist.tracks.is_empty().not().then_some(
                                library::Message::ExportPlaylist(playlist.clone()).into(),
                            ),
                            toggle_favorite: library::Message::ToggleFavorite(favorite_item).into(),
                            rename: dialog::Message::RenamePlaylist {
                                playlist: playlist.clone(),
                                name: playlist.name.clone().into_string(),
                            }
                            .into(),
                            delete: dialog::Message::DeletePlaylist(playlist.clone()).into(),
                        },
                        highlighted: highlighted_name
                            .as_ref()
                            .map(|name| name.as_str() == playlist.name.as_ref())
                            .unwrap_or_default(),
                        is_favorite,
                        menu_opened: state.main_view.button_menu == Some(index),
                    }
                    .into()
                }),
                delegate_height: BUTTON_HEIGHT,
                visibilities: state.main_view.visible.as_deref().unwrap_or(&[]),
                list: Box::new(|content| column(content).spacing(BUTTON_SPACING).into()),
                on_show: Box::new(|i| main_view::Message::ButtonPoppedIn(i).into()),
                on_hide: Box::new(|i| main_view::Message::ButtonPoppedOut(i).into()),
            };

        stack![
            iced_widget::scrollable(column![content, space().height(*TOOLBAR_OFFSET)])
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_, status| iced_m3::style::scrollable(status, &state.theme)),
            fab
        ]
        .into()
    } else {
        stack![
            center(
                IconShape::new(
                    shapes::polymorpher::shapes::sunny(),
                    state.theme.surface_container_high(),
                    icons::MUSIC_NOTE.into_fragment(),
                    state.theme.on_surface_variant(),
                )
                .label(
                    "Your playlists will show up here",
                    state.theme.on_surface_variant(),
                ),
            ),
            fab
        ]
        .into()
    }
}
