use std::{
    env::home_dir,
    fs::{File, read_to_string},
    io::{ErrorKind, Write},
    path::PathBuf,
    process::exit,
    sync::LazyLock,
};

use iced_m3::theme::Mode;
use log::{debug, error, warn};
use serde::{Deserialize, Serialize};

use crate::gui::{Chilen, dialog::Dialog, themes::THEMES};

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
struct StoredSettings {
    theme_name: String,
    theme_dark_mode: bool,
    theme_auto_mode: bool,
    vibrant_widgets: bool,
    value_separator: String,
    show_lyrics_errors: bool,
    #[serde(default)]
    music_dir: Option<PathBuf>,
}

impl From<Settings> for StoredSettings {
    fn from(value: Settings) -> Self {
        Self {
            theme_name: value.theme_name,
            theme_dark_mode: value.theme_mode == Mode::Dark,
            theme_auto_mode: value.theme_auto_mode,
            vibrant_widgets: value.vibrant_widgets,
            value_separator: value.value_separator,
            show_lyrics_errors: value.show_lyrics_errors,
            music_dir: value.music_dir,
        }
    }
}

// TODO: Appearance: Lyrics highlight mode
// TODO: Appearance: Playback control song info alignment
#[derive(Debug, Clone)]
pub struct Settings {
    pub theme_name: String,
    pub theme_mode: Mode,
    pub theme_auto_mode: bool,
    pub vibrant_widgets: bool,
    pub value_separator: String,
    /// Whether Chilen should display errors when it detects lyrics are synchronized but malformed.
    pub show_lyrics_errors: bool,
    pub music_dir: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme_name: THEMES[0].name.to_string(),
            theme_mode: Mode::default(),
            theme_auto_mode: true,
            vibrant_widgets: false,
            value_separator: ", ".to_string(),
            show_lyrics_errors: true,
            music_dir: None,
        }
    }
}

impl From<StoredSettings> for Settings {
    // TODO: Fix the theme name if it's invalid
    fn from(value: StoredSettings) -> Self {
        let theme_mode = match value.theme_dark_mode {
            true => Mode::Dark,
            false => Mode::Light,
        };

        Self {
            theme_name: value.theme_name,
            theme_mode,
            theme_auto_mode: value.theme_auto_mode,
            vibrant_widgets: value.vibrant_widgets,
            value_separator: value.value_separator,
            show_lyrics_errors: value.show_lyrics_errors,
            music_dir: value.music_dir,
        }
    }
}

impl Settings {
    pub fn default_music_dir() -> PathBuf {
        dirs::audio_dir().unwrap_or_else(|| match home_dir() {
            Some(mut dir) => {
                dir.push("Music");
                dir
            }
            None => {
                error!("Could not get the path to the music directory");
                exit(1);
            }
        })
    }

    pub fn resolved_music_dir(&self) -> PathBuf {
        self.music_dir
            .clone()
            .unwrap_or_else(Self::default_music_dir)
    }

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
