mod argparse;
mod gui;
pub mod settings;
use std::{
    path::PathBuf,
    process::exit,
    sync::{Arc, LazyLock, RwLock, mpsc::Receiver},
    thread,
    time::Duration,
};

use chilen_backend::music_lib::{
    self, ValueSeparators,
    indexer::{self, covers},
};

use icu::locale::locale;
use log::{debug, error, info, warn};
use sys_locale::get_locale;

use crate::{
    argparse::parse_args,
    gui::{THUMBNAIL_SIZE, event_loop::Event},
    settings::Settings,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const COMMIT: &str = env!("APP_GIT_COMMIT");

const APP_NAME: &str = "Chilen";
#[cfg(feature = "mpris")]
const APP_ID: &str = "dev.tpaau.Chilen";

static DATA_DIR: LazyLock<Arc<RwLock<Option<PathBuf>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(None)));
static CACHE_DIR: LazyLock<Arc<RwLock<Option<PathBuf>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(None)));

fn handle_events(receiver: Receiver<chilen_backend::Event>) {
    while !gui::event_sender_initialized() {
        thread::sleep(Duration::from_millis(10));
    }
    loop {
        let event = match receiver.recv() {
            Ok(event) => event,
            Err(e) => {
                error!("Backend disconnected: {e}");
                return;
            }
        };
        gui::send_event(Event::Backend(event));
    }
}

fn data_dir() -> PathBuf {
    match dirs::data_dir() {
        Some(mut dir) => {
            dir.push(APP_NAME.to_lowercase());
            dir
        }
        None => {
            error!("Could not get the path to the data directory");
            exit(1);
        }
    }
}

fn cache_dir() -> PathBuf {
    match dirs::cache_dir() {
        Some(mut dir) => {
            dir.push(APP_NAME.to_lowercase());
            dir
        }
        None => {
            error!("Could not get the path to the cache directory");
            exit(1);
        }
    }
}

fn main() {
    let args = parse_args();

    #[cfg(feature = "dev-opts")]
    let data_dir = match args.data_dir_override {
        Some(dir) => dir,
        None => data_dir(),
    };
    #[cfg(not(feature = "dev-opts"))]
    let data_dir = data_dir();
    *DATA_DIR.write().unwrap() = Some(data_dir.clone());

    #[cfg(feature = "dev-opts")]
    let cache_dir = match args.cache_dir_override {
        Some(dir) => dir,
        None => cache_dir(),
    };
    #[cfg(not(feature = "dev-opts"))]
    let cache_dir = cache_dir();
    *CACHE_DIR.write().unwrap() = Some(cache_dir.clone());

    let settings = Settings::load().unwrap_or_default();
    #[cfg(feature = "dev-opts")]
    let music_dir = match args.music_dir_override {
        Some(dir) => dir,
        None => settings.library.library_source.clone(),
    };
    #[cfg(not(feature = "dev-opts"))]
    let music_dir = settings.library.library_source.clone();

    let locale = match get_locale() {
        Some(l) => {
            debug!("Using locale \"{l}\" (system default)");
            l
        }
        None => {
            let l = String::from("en-US");
            warn!("Using fallback locale \"{l}\"");
            l
        }
    };

    let config = chilen_backend::Config {
        identity: APP_NAME.to_string(),
        #[cfg(feature = "mpris")]
        identifier: APP_ID.to_string(),
        data_dir,
        music_dir,
        cache_dir,
        locale: match locale.parse() {
            Ok(l) => l,
            Err(e) => {
                error!("Couldn't parse the locale string: {e}");
                locale!("en-US")
            }
        },
        playback: chilen_backend::playback::Config {
            rewind_threshold: settings
                .playback
                .rewind_threshold_enabled
                .then_some(settings.playback.rewind_threshold),
        },
        library: music_lib::Config {
            value_separators: ValueSeparators::new(settings.library.value_separators.get_values()),
            indexer: indexer::Config {
                indexing_intensity: args.indexing_intensity.into(),
                cache_mode: indexer::CacheMode::UseCache,
                covers: covers::Config {
                    thumbnail_resolution: THUMBNAIL_SIZE as u32,
                    resolution: settings.library.cover_resolution,
                    format: settings.library.cover_format,
                    filter: covers::CoverFilter::Triangle,
                },
            },
        },
    };

    let receiver = match chilen_backend::init(config) {
        Ok(receiver) => receiver,
        Err(e) => panic!("Could not initialize the backend: {e}"),
    };

    thread::spawn(|| handle_events(receiver));

    match gui::start(settings) {
        Ok(_) => {
            info!("Main window closed, shutting down");
            if let Err(e) = chilen_backend::shutdown() {
                error!("Backend failed to exit gracefully: {e}");
                exit(1);
            }
        }
        Err(e) => {
            error!("GUI stopped unexpectedly: {e}");
            exit(1);
        }
    }
}
