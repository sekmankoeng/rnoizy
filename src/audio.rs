use std::collections::HashMap;
use std::io::Cursor;

use anyhow::{Context, Result};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

use crate::catalog::Sound;

pub struct AudioEngine {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    playing: HashMap<&'static str, Sink>,
}

impl AudioEngine {
    pub fn new() -> Result<Self> {
        let (_stream, handle) =
            OutputStream::try_default().context("failed to open audio output device")?;
        Ok(Self {
            _stream,
            handle,
            playing: HashMap::new(),
        })
    }

    pub fn play(&mut self, sound: &'static Sound) -> Result<()> {
        self.stop(sound.slug);

        let source = Decoder::new_vorbis(Cursor::new(sound.data))
            .with_context(|| format!("failed to decode {}", sound.slug))?;
        let sink = Sink::try_new(&self.handle).context("failed to create audio sink")?;
        sink.append(source.repeat_infinite());
        sink.play();
        self.playing.insert(sound.slug, sink);
        Ok(())
    }

    pub fn stop(&mut self, slug: &str) {
        if let Some(sink) = self.playing.remove(slug) {
            sink.stop();
        }
    }

    pub fn stop_all(&mut self) {
        for (_, sink) in self.playing.drain() {
            sink.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::SOUNDS;

    #[test]
    fn every_embedded_sound_decodes() {
        for sound in SOUNDS {
            let mut decoder = Decoder::new_vorbis(Cursor::new(sound.data))
                .unwrap_or_else(|error| panic!("{} failed to decode: {error}", sound.slug));
            assert!(
                decoder.next().is_some(),
                "{} decoded no samples",
                sound.slug
            );
        }
    }
}
