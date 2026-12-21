mod audio;
mod branding;
mod catalog;
mod platform;
mod state;
mod tray;

use std::io::{self, Write};
use std::process::ExitCode;

use anyhow::Result;
use log::{debug, error};

use crate::branding::{APP_DESCRIPTION, APP_NAME, APP_VERSION};

const BANNER: &str = r#"
 ___  _ _         __VERSION__
| x \| \ |___<*>.___ _ _
|   /|   / x \ | / /| | |
|_\_\|_\_\___/_|/___'_. |
                    <___'
"#;

fn init_logging() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug"))
        .format_timestamp_secs()
        .init();
}

fn print_banner() {
    let banner = BANNER.replace("__VERSION__", &format!("{APP_NAME} v{APP_VERSION}"));
    eprint!("{banner}");
}

fn print_list() {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for category in catalog::CATEGORIES {
        let _ = writeln!(out, "{}", category.name);
        for slug in category.sounds {
            if let Some(sound) = catalog::sound_by_slug(slug) {
                let _ = writeln!(out, "  {} ({})", sound.title, sound.slug);
            }
        }
    }
}

fn print_help() {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let _ = writeln!(out, "{APP_NAME} {APP_VERSION}");
    let _ = writeln!(out, "{APP_DESCRIPTION}");
    let _ = writeln!(out);
    let _ = writeln!(out, "Usage: {APP_NAME} [OPTION]");
    let _ = writeln!(out);
    let _ = writeln!(out, "Run without options to start the system tray application.");
    let _ = writeln!(out);
    let _ = writeln!(out, "Options:");
    let _ = writeln!(out, "  --list         List all background sounds and exit");
    let _ = writeln!(out, "  -h, --help     Show this help and exit");
    let _ = writeln!(out, "  -V, --version  Show version and exit");
}

fn handle_cli(args: &[String]) -> bool {
    let stdout = io::stdout();
    match args.first().map(String::as_str) {
        Some("--list") => {
            print_list();
            true
        }
        Some("-h" | "--help") => {
            print_help();
            true
        }
        Some("-V" | "--version") => {
            let _ = writeln!(stdout.lock(), "{APP_NAME} {APP_VERSION}");
            true
        }
        _ => false,
    }
}

fn run() -> Result<()> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        platform::desktop::run()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        platform::linux::run()
    }
}

fn main() -> ExitCode {
    init_logging();
    print_banner();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if handle_cli(&args) {
        return ExitCode::SUCCESS;
    }

    debug!("Initialize runner");
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
