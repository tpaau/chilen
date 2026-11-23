use std::{
    fs::{File, read_to_string},
    io::{ErrorKind, Write},
    path::PathBuf,
    sync::LazyLock,
    time::Duration,
};

use chilen_backend::music_lib::indexer::covers::{self, CoverResolution};
use dirs::home_dir;
use iced_m3::theme::Mode;
use log::{debug, error, warn};
use serde::{Deserialize, Serialize};

use crate::gui::{Chilen, dialog::Dialog, themes::THEMES};

pub const REWIND_THRESHOLD_DEFAULT_VALUE: Duration = Duration::from_secs(8);

fn audio_dir() -> PathBuf {
    match dirs::audio_dir() {
        Some(dir) => dir,
        None => match home_dir() {
            Some(mut dir) => {
                dir.push("Music");
                dir
            }
            None => {
                error!("Could not get the path to the music directory");
                PathBuf::default()
            }
        },
    }
}

static SETTINGS_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut data_dir = crate::DATA_DIR
        .clone()
        .read()
        .unwrap()
        .as_ref()
        .unwrap()
        .clone();
    data_dir.push("settings.json");
    data_dir
});

#[derive(Serialize, Deserialize)]
struct StoredAppearanceSettings {
    theme_name: String,
    theme_dark_mode: bool,
    theme_auto_mode: bool,
    vibrant_widgets: bool,
}

impl From<AppearanceSettings> for StoredAppearanceSettings {
    fn from(value: AppearanceSettings) -> Self {
        Self {
            theme_name: value.theme_name,
            theme_dark_mode: value.theme_mode == Mode::Dark,
            theme_auto_mode: value.theme_auto_mode,
            vibrant_widgets: value.vibrant_widgets,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredLibrarySettings {
    library_source: PathBuf,
    value_separators: ValueSeparators,
    cover_resolution: CoverResolution,
    cover_format: covers::ImageFormat,
}

impl From<LibrarySettings> for StoredLibrarySettings {
    fn from(value: LibrarySettings) -> Self {
        Self {
            library_source: value.library_source,
            value_separators: value.value_separators,
            cover_resolution: value.cover_resolution,
            cover_format: value.cover_format,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredPlaybackSettings {
    show_lyrics_errors: bool,
    rewind_threshold_enabled: bool,
    rewind_threshold: Duration,
}

impl From<PlaybackSettings> for StoredPlaybackSettings {
    fn from(value: PlaybackSettings) -> Self {
        Self {
            show_lyrics_errors: value.show_lyrics_errors,
            rewind_threshold_enabled: value.rewind_threshold_enabled,
            rewind_threshold: value.rewind_threshold,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredSettings {
    value_separator: String,
    appearance: StoredAppearanceSettings,
    library: StoredLibrarySettings,
    playback: StoredPlaybackSettings,
}

impl From<Settings> for StoredSettings {
    fn from(value: Settings) -> Self {
        Self {
            value_separator: value.value_separator,
            appearance: value.appearance.into(),
            library: value.library.into(),
            playback: value.playback.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppearanceSettings {
    pub theme_name: String,
    pub theme_mode: Mode,
    pub theme_auto_mode: bool,
    pub vibrant_widgets: bool,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme_name: THEMES[0].name.to_string(),
            theme_mode: Mode::default(),
            theme_auto_mode: true,
            vibrant_widgets: false,
        }
    }
}

impl From<StoredAppearanceSettings> for AppearanceSettings {
    fn from(value: StoredAppearanceSettings) -> Self {
        let theme_mode = match value.theme_dark_mode {
            true => Mode::Dark,
            false => Mode::Light,
        };

        Self {
            theme_name: value.theme_name,
            theme_mode,
            theme_auto_mode: value.theme_auto_mode,
            vibrant_widgets: value.vibrant_widgets,
        }
    }
}

/// Value separators used for splitting metadata of library items.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ValueSeparators {
    pub comma: bool,
    pub semicolon: bool,
    pub slash: bool,
    pub plus: bool,
    pub ampersand: bool,
}

impl Default for ValueSeparators {
    fn default() -> Self {
        Self {
            comma: true,
            semicolon: true,
            slash: true,
            plus: false,
            ampersand: false,
        }
    }
}

impl ValueSeparators {
    pub fn get_values(&self) -> Vec<String> {
        [
            (self.comma, ","),
            (self.semicolon, ";"),
            (self.slash, "/"),
            (self.plus, "+"),
            (self.ampersand, "&"),
        ]
        .into_iter()
        .filter_map(|(enabled, value)| enabled.then_some(value.to_string()))
        .collect()
    }
}

#[derive(Debug, Clone)]
pub struct LibrarySettings {
    /// The path to the music library directory.
    ///
    /// This will be changed to a dedicated `LibrarySource` struct in subsequent versions of Chilen.
    pub library_source: PathBuf,
    pub value_separators: ValueSeparators,
    pub cover_resolution: CoverResolution,
    pub cover_format: covers::ImageFormat,
}

impl Default for LibrarySettings {
    fn default() -> Self {
        Self {
            library_source: audio_dir(),
            value_separators: ValueSeparators::default(),
            cover_resolution: CoverResolution::default(),
            cover_format: covers::ImageFormat::default(),
        }
    }
}

impl From<StoredLibrarySettings> for LibrarySettings {
    fn from(value: StoredLibrarySettings) -> Self {
        Self {
            library_source: value.library_source,
            value_separators: value.value_separators,
            cover_resolution: value.cover_resolution,
            cover_format: value.cover_format,
        }
    }
}

// TODO: Appearance: Lyrics highlight mode
// TODO: Appearance: Playback control song info alignment
#[derive(Debug, Clone)]
pub struct PlaybackSettings {
    /// Whether Chilen should display errors when it detects lyrics are synchronized but malformed.
    pub show_lyrics_errors: bool,
    /// Whether skipping to the previous track after the rewind threshold has been passed should
    /// play that track from the start.
    ///
    /// This is a bool flag instead of an `Option` so that setting this doesn't reset the configured
    /// threshold.
    pub rewind_threshold_enabled: bool,
    /// Minimum allowed player position where skipping to the previous track doesn't rewind the
    /// player position to the start of the track.
    pub rewind_threshold: Duration,
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            show_lyrics_errors: true,
            rewind_threshold_enabled: true,
            rewind_threshold: REWIND_THRESHOLD_DEFAULT_VALUE,
        }
    }
}

impl From<StoredPlaybackSettings> for PlaybackSettings {
    fn from(value: StoredPlaybackSettings) -> Self {
        Self {
            show_lyrics_errors: value.show_lyrics_errors,
            rewind_threshold_enabled: value.rewind_threshold_enabled,
            rewind_threshold: value.rewind_threshold,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    /// String used to separate items in a list, different from value separators in library
    /// settings.
    pub value_separator: String,
    pub appearance: AppearanceSettings,
    pub library: LibrarySettings,
    pub playback: PlaybackSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            value_separator: ", ".to_string(),
            appearance: AppearanceSettings::default(),
            library: LibrarySettings::default(),
            playback: PlaybackSettings::default(),
        }
    }
}

impl From<StoredSettings> for Settings {
    // TODO: Fix the theme name if it's invalid
    fn from(value: StoredSettings) -> Self {
        Self {
            value_separator: value.value_separator,
            appearance: value.appearance.into(),
            library: value.library.into(),
            playback: value.playback.into(),
        }
    }
}

impl Settings {
    fn save(self) -> Result<(), String> {
        let settings: StoredSettings = self.into();
        let data = match serde_json::to_string_pretty(&settings) {
            Ok(data) => data,
            Err(e) => return Err(e.to_string()),
        };

        let mut handle = match File::create(SETTINGS_FILE.clone()) {
            Ok(handle) => handle,
            Err(e) => return Err(e.to_string()),
        };

        if let Err(e) = handle.write_all(data.as_bytes()) {
            return Err(e.to_string());
        }

        Ok(())
    }

    pub fn load() -> Result<Self, String> {
        let data = match read_to_string(SETTINGS_FILE.clone()) {
            Ok(data) => data,
            Err(e) => {
                if e.kind() == ErrorKind::NotFound {
                    let msg = "Failed to load settings because the settings file was not found. This is normal if settings haven't been modified yet.".to_string();
                    warn!("{}", msg.clone());
                    return Err(msg);
                } else {
                    let msg = format!("Failed to load settings: {e}");
                    error!("{}", msg.clone());
                    return Err(msg);
                }
            }
        };

        let stored_settings: StoredSettings = match serde_json::from_str(&data) {
            Ok(settings) => settings,
            Err(e) => {
                let msg = format!("Failed to deserialize settings: {e}");
                error!("{}", msg.clone());
                return Err(msg);
            }
        };

        debug!("Settings loaded");

        Ok(stored_settings.into())
    }
}

pub fn save(state: &mut Chilen) {
    debug!("Saving settings to disk");
    if let Err(e) = state.settings.clone().save() {
        let msg = format!("Failed to save settings to disk: {e}");
        error!("{}", msg.clone());
        state.dialog = Dialog::Error(msg)
    }
}
