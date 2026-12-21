use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use log::{error, info, warn};
use muda::{MenuEvent, MenuId};
use tray_icon::TrayIcon;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::audio::AudioEngine;
use crate::state::{App, MenuAction};
use crate::tray;

enum UserEvent {
    Menu(MenuEvent),
    Reset,
    Quit,
}

struct Running {
    _tray_icon: TrayIcon,
    app: App,
    actions: HashMap<MenuId, MenuAction>,
}

struct Desktop {
    running: Option<Running>,
}

impl Desktop {
    fn start(&mut self) -> Result<()> {
        let (tray_icon, menu) = tray::build()?;
        info!("Initialize audio output");
        let audio = AudioEngine::new()?;
        self.running = Some(Running {
            _tray_icon: tray_icon,
            app: App::new(audio, menu.check_items),
            actions: menu.actions,
        });
        info!("All set! pid={}", std::process::id());
        Ok(())
    }

    fn handle_menu(&mut self, event: MenuEvent) -> bool {
        let Some(running) = self.running.as_mut() else {
            return false;
        };
        match running.actions.get(&event.id) {
            Some(action) => running.app.handle(action),
            None => false,
        }
    }

    fn reset(&mut self) {
        if let Some(running) = self.running.as_mut() {
            warn!("Hang up. Resetting...");
            running.app.reset();
        }
    }

    fn quit(&mut self) {
        if let Some(running) = self.running.as_mut() {
            warn!("Quitting...");
            running.app.quit();
        }
    }
}

impl ApplicationHandler<UserEvent> for Desktop {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        if self.running.is_none() {
            if let Err(error) = self.start() {
                error!("Failed to start: {error:#}");
                std::process::exit(1);
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Menu(menu_event) => {
                if self.handle_menu(menu_event) {
                    event_loop.exit();
                }
            }
            UserEvent::Reset => self.reset(),
            UserEvent::Quit => {
                self.quit();
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}

#[cfg(unix)]
fn install_signal_handlers(proxy: EventLoopProxy<UserEvent>) {
    use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGTERM};
    use signal_hook::iterator::Signals;

    let Ok(mut signals) = Signals::new([SIGHUP, SIGINT, SIGTERM]) else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("rnoizy-signals".into())
        .spawn(move || {
            for signal in signals.forever() {
                let event = if signal == SIGHUP {
                    UserEvent::Reset
                } else {
                    UserEvent::Quit
                };
                if proxy.send_event(event).is_err() {
                    break;
                }
            }
        });
}

#[cfg(windows)]
fn install_signal_handlers(proxy: EventLoopProxy<UserEvent>) {
    let _ = ctrlc::set_handler(move || {
        let _ = proxy.send_event(UserEvent::Quit);
    });
}

pub fn run() -> Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();

    let menu_proxy = proxy.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = menu_proxy.send_event(UserEvent::Menu(event));
    })));
    install_signal_handlers(proxy);

    let mut desktop = Desktop { running: None };
    event_loop.run_app(&mut desktop)?;
    Ok(())
}
