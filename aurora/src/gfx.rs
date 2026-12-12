//! Drawing on the two screens, and images.

use crate::{Error, Result, c_text, sys};
use core::ffi::c_int;

/// A 0xRRGGBB colour. Image pixels also carry alpha in the top byte.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Color(pub u32);

impl Color {
    pub const BLACK: Color = Color(0x000000);
    pub const WHITE: Color = Color(0xFFFFFF);
    pub const GRAY: Color = Color(0xA0A0A0);
    pub const DARK_GRAY: Color = Color(0x505050);
    pub const RED: Color = Color(0xFF0000);
    pub const GREEN: Color = Color(0x00FF00);
    pub const BLUE: Color = Color(0x0000FF);
    pub const CYAN: Color = Color(0x00FFFF);
    pub const MAGENTA: Color = Color(0xFF00FF);
    pub const YELLOW: Color = Color(0xFFFF00);
    pub const ORANGE: Color = Color(0xFFA000);
    /// The OS's default accent. `system::accent()` is the one the user chose.
    pub const AURORA: Color = Color(0x64E8C8);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color((r as u32) << 16 | (g as u32) << 8 | b as u32)
    }
    /// With alpha, for image pixels: 0 clear, 255 solid.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        Color(Self::rgb(r, g, b).0 | (a as u32) << 24)
    }
    pub const fn r(self) -> u8 {
        (self.0 >> 16) as u8
    }
    pub const fn g(self) -> u8 {
        (self.0 >> 8) as u8
    }
    pub const fn b(self) -> u8 {
        self.0 as u8
    }
    pub const fn a(self) -> u8 {
        (self.0 >> 24) as u8
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Font {
    /// The built-in 8x8 font, always there.
    Mono = 0,
    /// About 11 px high.
    Small,
    /// About 14 px.
    Regular,
    /// About 14 px, bold.
    Bold,
    /// About 20 px, bold.
    Title,
}

impl Font {
    /// The distance between lines.
    pub fn line_height(self) -> i32 {
        unsafe { sys::gfx_line_height(self as c_int) }
    }
    /// The width of the widest line of `text`.
    pub fn width(self, text: &str) -> i32 {
        let t = c_text(text);
        unsafe { sys::gfx_text_width(self as c_int, t.as_ptr().cast()) }
    }
    /// Whether the fonts other than `Mono` loaded; without them they fall back to `Mono`.
    pub fn loaded() -> bool {
        unsafe { sys::gfx_fonts_loaded() }
    }
}

/// The width of the widest line of `text`.
pub fn text_width(font: Font, text: &str) -> i32 {
    font.width(text)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// 400 x 240.
    Top = 0,
    /// 320 x 240, the touchscreen.
    Bottom = 1,
}

/// Drawing goes to an off-screen copy of each screen; `app_loop()` shows it.
impl Screen {
    pub const HEIGHT: i32 = 240;

    pub const fn width(self) -> i32 {
        match self {
            Screen::Top => 400,
            Screen::Bottom => 320,
        }
    }
    pub const fn height(self) -> i32 {
        Self::HEIGHT
    }
    fn n(self) -> c_int {
        self as c_int
    }

    pub fn clear(self, color: Color) {
        unsafe { sys::gfx_clear(self.n(), color.0) }
    }
    pub fn pixel(self, x: i32, y: i32, color: Color) {
        unsafe { sys::gfx_pixel(self.n(), x, y, color.0) }
    }
    pub fn get_pixel(self, x: i32, y: i32) -> Color {
        Color(unsafe { sys::gfx_get_pixel(self.n(), x, y) })
    }
    pub fn rect(self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        unsafe { sys::gfx_rect(self.n(), x, y, w, h, color.0) }
    }
    /// A see-through rectangle: `alpha` 0 is invisible, 255 solid.
    pub fn rect_blend(self, x: i32, y: i32, w: i32, h: i32, color: Color, alpha: u8) {
        unsafe { sys::gfx_rect_blend(self.n(), x, y, w, h, color.0, alpha as c_int) }
    }
    /// A rectangle's outline, `thickness` pixels wide.
    pub fn rect_outline(self, x: i32, y: i32, w: i32, h: i32, thickness: i32, color: Color) {
        unsafe { sys::gfx_rect_outline(self.n(), x, y, w, h, thickness, color.0) }
    }
    pub fn round_rect(self, x: i32, y: i32, w: i32, h: i32, radius: i32, color: Color) {
        unsafe { sys::gfx_round_rect(self.n(), x, y, w, h, radius, color.0) }
    }
    /// A rectangle shading from `top` to `bottom`.
    pub fn gradient(self, x: i32, y: i32, w: i32, h: i32, top: Color, bottom: Color) {
        unsafe { sys::gfx_gradient(self.n(), x, y, w, h, top.0, bottom.0) }
    }
    pub fn line(self, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
        unsafe { sys::gfx_line(self.n(), x0, y0, x1, y1, color.0) }
    }
    pub fn circle(self, cx: i32, cy: i32, r: i32, color: Color) {
        unsafe { sys::gfx_circle(self.n(), cx, cy, r, color.0) }
    }
    pub fn circle_outline(self, cx: i32, cy: i32, r: i32, color: Color) {
        unsafe { sys::gfx_circle_outline(self.n(), cx, cy, r, color.0) }
    }
    pub fn triangle(self, a: (i32, i32), b: (i32, i32), c: (i32, i32), color: Color) {
        unsafe { sys::gfx_triangle(self.n(), a.0, a.1, b.0, b.1, c.0, c.1, color.0) }
    }
    /// Draws `text` with its top left at (x, y). Returns the height drawn.
    pub fn print(self, x: i32, y: i32, font: Font, color: Color, text: &str) -> i32 {
        let t = c_text(text);
        unsafe { sys::gfx_print(self.n(), x, y, font as c_int, color.0, c"%s".as_ptr(), t.as_ptr()) }
    }
    /// The 8x8 font with every pixel `scale` x `scale`.
    pub fn print_scaled(self, x: i32, y: i32, scale: i32, color: Color, text: &str) -> i32 {
        let t = c_text(text);
        unsafe { sys::gfx_text_scaled(self.n(), x, y, scale, color.0, c"%s".as_ptr(), t.as_ptr()) }
    }
    pub fn image(self, img: &Image, x: i32, y: i32) {
        unsafe { sys::gfx_image(self.n(), img.0, x, y) }
    }
    /// The part of `img` at `(sx, sy, w, h)`, drawn at (x, y): for sprite sheets.
    pub fn image_part(self, img: &Image, (sx, sy, w, h): (i32, i32, i32, i32), x: i32, y: i32) {
        unsafe { sys::gfx_image_part(self.n(), img.0, sx, sy, w, h, x, y) }
    }
    pub fn image_scaled(self, img: &Image, x: i32, y: i32, w: i32, h: i32) {
        unsafe { sys::gfx_image_scaled(self.n(), img.0, x, y, w, h) }
    }
    /// The screen's off-screen pixels: 3 bytes a pixel in B, G, R order, by
    /// column and turned, so (x, y) is at `(x * 240 + 239 - y) * 3`. Call
    /// [`Screen::mark`] after writing to it.
    pub fn framebuffer(self) -> *mut u8 {
        unsafe { sys::gfx_framebuffer(self.n()) }
    }
    /// Says the screen was drawn to through its framebuffer.
    pub fn mark(self) {
        unsafe { sys::gfx_mark(self.n()) }
    }
}

/// Shows what was drawn, without waiting for the next frame.
pub fn present() {
    unsafe { sys::gfx_present() }
}

/// A picture: PNG, JPEG or BMP from a file or memory, or a blank one to draw into.
pub struct Image(*mut sys::GfxImage);

impl Image {
    pub(crate) fn raw(&self) -> *const sys::GfxImage {
        self.0
    }
    fn made(p: *mut sys::GfxImage) -> Result<Image> {
        if p.is_null() { Err(Error::from_c(unsafe { sys::gfx_image_error() }, "could not load the image")) } else { Ok(Image(p)) }
    }
    /// Loads a file, such as "romfs:/hero.png" or "sdmc:/Pictures/a.jpg".
    pub fn load(path: &str) -> Result<Image> {
        let p = c_text(path);
        Self::made(unsafe { sys::gfx_image_load(p.as_ptr().cast()) })
    }
    pub fn from_bytes(data: &[u8]) -> Result<Image> {
        Self::made(unsafe { sys::gfx_image_load_memory(data.as_ptr().cast(), data.len()) })
    }
    /// A clear `w` x `h` image.
    pub fn new(w: i32, h: i32) -> Result<Image> {
        Self::made(unsafe { sys::gfx_image_new(w, h) })
    }
    pub fn width(&self) -> i32 {
        unsafe { (*self.0).w }
    }
    pub fn height(&self) -> i32 {
        unsafe { (*self.0).h }
    }
    /// The pixels, row by row, as `Color`s with alpha.
    pub fn pixels(&self) -> &[Color] {
        unsafe { core::slice::from_raw_parts((*self.0).pixels.cast(), (self.width() * self.height()) as usize) }
    }
    pub fn pixels_mut(&mut self) -> &mut [Color] {
        unsafe { core::slice::from_raw_parts_mut((*self.0).pixels.cast(), (self.width() * self.height()) as usize) }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe { sys::gfx_image_free(self.0) }
    }
}

impl core::fmt::Debug for Image {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "Image({}x{})", self.width(), self.height())
    }
}
