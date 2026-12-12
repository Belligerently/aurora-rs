//! Short sound effects: PCM WAV files held in memory, played on seven voices
//! (plus one looping music voice). For songs, use `music`, which streams.

use crate::{Error, Result, c_text, format, sys};

/// A loaded sound. Copy it freely: it is a handle into the runtime's pool,
/// valid until [`unload_all`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sound(i32);

impl Sound {
    /// Loads a PCM .wav file, such as "romfs:/jump.wav".
    pub fn load(path: &str) -> Result<Sound> {
        let p = c_text(path);
        match unsafe { sys::snd_load(p.as_ptr().cast()) } {
            n if n >= 0 => Ok(Sound(n)),
            _ => Err(Error(format!("cannot load {path}: it is missing, not PCM, too big, or sound is off"))),
        }
    }
    /// Plays once, on a free effect voice.
    pub fn play(self) {
        unsafe { sys::snd_play(self.0) }
    }
    /// Plays once at `volume` 0..100.
    pub fn play_volume(self, volume: u8) {
        unsafe { sys::snd_play_volume(self.0, volume.min(100) as i32) }
    }
    /// Loops on the music voice, replacing what was there.
    pub fn loop_as_music(self, volume: u8) {
        unsafe { sys::snd_music_volume(self.0, volume.min(100) as i32) }
    }
}

/// Stops the looping music voice.
pub fn stop_music() {
    unsafe { sys::snd_stop_music() }
}

/// Silences the effect voices; the music keeps playing.
pub fn stop_effects() {
    unsafe { sys::snd_stop_sounds() }
}

/// Stops everything and frees every `Sound`; old ones must not be played after.
pub fn unload_all() {
    unsafe { sys::snd_unload_all() }
}

/// Whether sound works here.
pub fn available() -> bool {
    unsafe { sys::snd_available() }
}
