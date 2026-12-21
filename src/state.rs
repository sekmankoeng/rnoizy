use std::collections::HashMap;

use log::{debug, error, info, warn};
use muda::CheckMenuItem;

use crate::audio::AudioEngine;
use crate::catalog::Sound;

pub enum MenuAction {
    Sound(&'static Sound),
    Reset,
    Quit,
}

pub struct App {
    audio: AudioEngine,
    check_items: HashMap<&'static str, CheckMenuItem>,
}

impl App {
    pub fn new(audio: AudioEngine, check_items: HashMap<&'static str, CheckMenuItem>) -> Self {
        Self {
            audio,
            check_items,
        }
    }

    pub fn handle(&mut self, action: &MenuAction) -> bool {
        match action {
            MenuAction::Sound(sound) => self.handle_sound(sound),
            MenuAction::Reset => {
                info!("Reset menu item clicked");
                self.reset();
            }
            MenuAction::Quit => {
                warn!("Quit menu item clicked");
                self.quit();
                return true;
            }
        }
        false
    }

    fn handle_sound(&mut self, sound: &'static Sound) {
        let Some(item) = self.check_items.get(sound.slug) else {
            error!("No menu item registered for {}", sound.slug);
            return;
        };

        if item.is_checked() {
            debug!("Play sound: {}", sound.title);
            if let Err(error) = self.audio.play(sound) {
                error!("Failed to play {}: {error:#}", sound.title);
                item.set_checked(false);
            }
        } else {
            debug!("Stop sound: {}", sound.title);
            self.audio.stop(sound.slug);
        }
    }

    pub fn reset(&mut self) {
        debug!("Stopping all played sounds");
        self.audio.stop_all();
        for item in self.check_items.values() {
            if item.is_checked() {
                item.set_checked(false);
            }
        }
    }

    pub fn quit(&mut self) {
        self.reset();
        info!("Bye!");
    }
}
