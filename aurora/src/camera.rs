//! The cameras: 320 x 240 frames from the front or back camera.

use crate::{Error, Result, Screen, c_text, format, sys};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Camera {
    /// Facing the player.
    Front = 0,
    Back = 1,
}

pub const WIDTH: i32 = 320;
pub const HEIGHT: i32 = 240;

/// Whether the user lets apps use the camera.
pub fn allowed() -> bool {
    unsafe { sys::cam_allowed() }
}

/// Starts streaming and turns the camera light on. Fails, after the system's
/// "Camera Off" pop-up, if Settings doesn't allow the camera.
pub fn start(which: Camera) -> Result<()> {
    if unsafe { sys::cam_start(which as i32) } { Ok(()) } else { Err(Error("cannot start the camera".into())) }
}

pub fn stop() {
    unsafe { sys::cam_stop() }
}

/// Whether a frame has arrived since `start`.
pub fn ready() -> bool {
    unsafe { sys::cam_ready() }
}

/// Goes up by one with each new frame.
pub fn frame_number() -> u32 {
    unsafe { sys::cam_frame_seq() }
}

/// The newest frame: 320 x 240 pixels, 3 bytes each in B, G, R order, column
/// by column. The camera writes the next frame into it, so copy what you keep.
pub fn frame() -> Option<&'static [u8]> {
    let p = unsafe { sys::cam_frame_bgr() };
    (!p.is_null()).then(|| unsafe { core::slice::from_raw_parts(p, (WIDTH * HEIGHT * 3) as usize) })
}

/// Draws the newest frame on a screen, `x_offset` from the left (40 centres
/// it on the top screen, 0 fills the bottom one).
pub fn draw(screen: Screen, x_offset: i32) -> bool {
    unsafe { sys::cam_draw(screen as i32, x_offset) }
}

/// Saves the newest frame as a .bmp.
pub fn save_bmp(path: &str) -> Result<()> {
    let p = c_text(path);
    if unsafe { sys::cam_save_bmp(p.as_ptr().cast()) } { Ok(()) } else { Err(Error(format!("cannot save {path}"))) }
}

/// The camera light (the notification LED shining white), which `start` turns on.
pub fn set_led(on: bool) {
    unsafe { sys::cam_set_led(on) }
}
