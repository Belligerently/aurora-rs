//! Songs: .qoa files (made with the SDK's `sdk/qoaconv.py`) streamed from the
//! SD card or romfs, one at a time. `app_loop()` keeps them playing.

use crate::{Error, Result, c_text, sys};

/// Plays a song from the top, looping, replacing the one playing.
pub fn play(path: &str) -> Result<()> {
    let p = c_text(path);
    if unsafe { sys::music_play(p.as_ptr().cast()) } { Ok(()) } else { Err(error()) }
}

/// Plays a song once, then stops.
pub fn play_once(path: &str) -> Result<()> {
    let p = c_text(path);
    if unsafe { sys::music_play_once(p.as_ptr().cast()) } { Ok(()) } else { Err(error()) }
}

fn error() -> Error {
    Error::from_c(unsafe { sys::music_error() }, "cannot play the song")
}

pub fn stop() {
    unsafe { sys::music_stop() }
}
pub fn pause() {
    unsafe { sys::music_pause() }
}
pub fn resume() {
    unsafe { sys::music_resume() }
}
pub fn is_paused() -> bool {
    unsafe { sys::music_paused() }
}
/// True while a song plays or is paused.
pub fn is_playing() -> bool {
    unsafe { sys::music_playing() }
}
/// 0..100; 62 at first.
pub fn set_volume(volume: u8) {
    unsafe { sys::music_volume(volume.min(100) as i32) }
}
pub fn volume() -> u8 {
    unsafe { sys::music_get_volume() as u8 }
}
/// To `volume` over `seconds`.
pub fn fade(volume: u8, seconds: f32) {
    unsafe { sys::music_fade(volume.min(100) as i32, seconds) }
}
/// Fades out over `seconds`, then stops.
pub fn fade_out(seconds: f32) {
    unsafe { sys::music_fade_out(seconds) }
}
/// Seconds into the song.
pub fn position() -> f32 {
    unsafe { sys::music_position() }
}
/// The song's length in seconds.
pub fn length() -> f32 {
    unsafe { sys::music_length() }
}
pub fn seek(seconds: f32) {
    unsafe { sys::music_seek(seconds) }
}
/// Loops from `start` to `end` seconds (0: the end) instead of what the file says.
pub fn set_loop(start: f32, end: f32) {
    unsafe { sys::music_loop(start, end) }
}
/// Keeps the song going during long work that doesn't call `app_loop()`.
pub fn update() {
    unsafe { sys::music_update() }
}
/// Whether music works here (it needs the app started from the Home Menu).
pub fn available() -> bool {
    unsafe { sys::music_available() }
}
