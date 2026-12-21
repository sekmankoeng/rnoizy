use anyhow::Result;
use log::{info, warn};
use muda::MenuEvent;
use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::audio::AudioEngine;
use crate::state::App;
use crate::tray;

enum SignalAction {
    Reset,
    Quit,
}

pub fn run() -> Result<()> {
    let (_tray_icon, menu) = tray::build()?;
    info!("Initialize audio output");
    let audio = AudioEngine::new()?;
    let mut app = App::new(audio, menu.check_items);

    let (signal_tx, signal_rx) = crossbeam_channel::unbounded();
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM])?;
    std::thread::Builder::new()
        .name("rnoizy-signals".into())
        .spawn(move || {
            for signal in signals.forever() {
                let action = if signal == SIGHUP {
                    SignalAction::Reset
                } else {
                    SignalAction::Quit
                };
                if signal_tx.send((signal, action)).is_err() {
                    break;
                }
            }
        })?;

    info!("All set! pid={}", std::process::id());

    let menu_events = MenuEvent::receiver();
    loop {
        crossbeam_channel::select! {
            recv(menu_events) -> event => {
                let Ok(event) = event else { break };
                if let Some(action) = menu.actions.get(&event.id) {
                    if app.handle(action) {
                        break;
                    }
                }
            }
            recv(signal_rx) -> message => {
                let Ok((signal, action)) = message else { break };
                match action {
                    SignalAction::Reset => {
                        warn!("Hang up. Resetting...");
                        app.reset();
                    }
                    SignalAction::Quit => {
                        warn!("Quitting... signal={signal}");
                        app.quit();
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}
