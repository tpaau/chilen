mod argparse;
mod gui;
pub mod settings;
use std::{
    num::NonZero,
    path::PathBuf,
    process::exit,
    sync::{Arc, LazyLock, RwLock},
    thread::{self, available_parallelism},
    time::Duration,
};

#[cfg(feature = "mpris")]
use chilen_backend::playback::mpris;
use chilen_backend::{
    Backend,
    music_lib::{self, ValueSeparators, covers, indexer},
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

fn handle_event(event: chilen_backend::Event) {
    while !gui::event_sender_initialized() {
        thread::sleep(Duration::from_millis(10));
    }
    gui::send_event(Event::Backend(event));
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
    // Keep the whole process on one glibc arena so freed pages can be returned; must run before any thread spawns.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 1)
    };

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
        data_dir,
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
            #[cfg(feature = "mpris")]
            mpris: mpris::Config {
                identity: APP_NAME.to_string(),
                identifier: APP_ID.to_string(),
                restart_cooldown: Duration::from_secs(5),
                can_quit: true,
                can_raise: true,
                can_toggle_fullscreen: true,
            },
        },
        library: music_lib::Config {
            music_dir,
            value_separators: ValueSeparators::new(settings.library.value_separators.get_values()),
            indexer: indexer::Config {
                indexing_intensity: args.indexing_intensity.into(),
            },
        },
        covers: covers::Config {
            thumbnail_resolution: NonZero::new(THUMBNAIL_SIZE).unwrap(),
            cover_resolution: settings.library.cover_resolution,
            format: settings.library.cover_format,
            filter: covers::CoverFilter::Triangle,
            max_extraction_threads: available_parallelism().unwrap_or(NonZero::new(1).unwrap()),
        },
    };

    let backend = match Backend::run(config, handle_event) {
        Ok(backend) => Arc::new(backend),
        Err(e) => {
            error!("Could not initialize the backend: {e}");
            exit(1);
        }
    };

    match gui::start(settings, backend.clone()) {
        Ok(_) => {
            info!("Main window closed, shutting down");
            match Arc::try_unwrap(backend) {
                Ok(backend) => {
                    if let Err(e) = backend.shutdown() {
                        error!("Backend failed to exit gracefully: {e}");
                        exit(1);
                    }
                }
                Err(_) => error!("GUI still holds a backend reference; skipping the final flush"),
            }
        }
        Err(e) => {
            error!("GUI stopped unexpectedly: {e}");
            exit(1);
        }
    }
}
