//! 2D drawn by the GPU, on either screen or a texture: sprites, sheets,
//! animation, tilemaps, shapes and text, thousands a frame.
//!
//! ```ignore
//! let hero = g2d::texture("romfs:/hero.png")?;
//! let sheet = Sheet::new(&hero, 16, 16);
//! let walk = Anim { first: 0, count: 4, fps: 8.0, looping: true };
//! let mut t = 0.0;
//! while app_loop() {
//!     t += delta();
//!     let mut f = g2d::begin(Screen::Top)?;
//!     f.image_part(&hero, sheet.frame(walk.frame(t)), 100.0, 120.0);
//!     f.text(Font::Bold, 8.0, 8.0, Color::WHITE, "Score 10");
//!     f.end()?;
//! }
//! ```
//!
//! Everything is a textured quad, sent to the GPU in runs that share a
//! texture: keep sprites on few textures (sheets, atlases). Coordinates are
//! pixels from the top left unless a camera is set; angles are radians,
//! clockwise. A frame starts from the background colour and replaces the
//! screen's picture; `Screen` drawing after `end` goes on top. Needs the GPU,
//! as 3D does.

use crate::g3d::{Blend, Texture, error};
use crate::{Color, Font, Image, Result, Screen, c_text, format, sys};
use core::ffi::c_int;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

/// A PNG, JPEG, BMP or .g3t file, at most 1024 x 1024, kept pixel-exact and
/// drawn sharp, as 2D wants (`set_smooth` to smooth it).
pub fn texture(path: &str) -> Result<Texture> {
    let p = c_text(path);
    let t = unsafe { sys::g2d_texture_load(p.as_ptr().cast()) };
    texture_from(t, || format!("cannot load {path}"))
}

/// The same from an image in memory.
pub fn texture_from_image(img: &Image) -> Result<Texture> {
    texture_from(unsafe { sys::g2d_texture_from_image(img.raw()) }, || "cannot make a texture".into())
}

/// A texture straight from pixels, without the smaller copies (mipmaps) the
/// others carry, so it takes only `w * h * 4` bytes: for atlases built while
/// running. `w` and `h` are powers of two from 8 to 1024; `pixels` is `w * h`
/// long, across then down. Drawn smoothed; `set_smooth(false)` for sharp.
pub fn texture_from_pixels(pixels: &[Color], w: i32, h: i32) -> Result<Texture> {
    if !pow2(w) || !pow2(h) || pixels.len() != (w * h) as usize {
        return Err(error("texture_from_pixels needs powers of two from 8 to 1024, and w * h pixels"));
    }
    let (w, h) = (w as usize, h as usize);
    let mut tiled = crate::vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            // The GPU's order: 8 x 8 tiles, Z-order inside.
            let mo = (x & 1) | ((y & 1) << 1) | ((x & 2) << 1) | ((y & 2) << 2) | ((x & 4) << 2) | ((y & 4) << 3);
            let t = (((y >> 3) * (w >> 3) + (x >> 3)) * 64 + mo) * 4;
            let c = pixels[y * w + x].0;
            tiled[t..t + 4].copy_from_slice(&[(c >> 24) as u8, c as u8, (c >> 8) as u8, (c >> 16) as u8]);
        }
    }
    let t = unsafe { sys::g3d_texture_from_tiled(tiled.as_ptr(), tiled.len() as u32, w as u32, h as u32, w as u32, h as u32, 0) };
    texture_from(t, || "cannot make a texture".into())
}

/// Many small pictures packed into one texture, so they draw in one run and
/// take one texture's memory instead of a power-of-two texture each.
///
/// ```ignore
/// let mut atlas = Atlas::new(512, 512)?;
/// let hero = atlas.add_image(&Image::load("romfs:/hero.png")?).expect("atlas full");
/// let coin = atlas.add_image(&Image::load("romfs:/coin.png")?).expect("atlas full");
/// let tex = atlas.build()?;
/// // f.image_part(&tex, hero, x, y);
/// ```
///
/// Pictures go in rows, tallest first works best. Each gets a 1-pixel border
/// copied from its edge, so smoothing never pulls in a neighbour.
pub struct Atlas {
    w: i32,
    h: i32,
    pixels: crate::Vec<Color>,
    x: i32,
    y: i32,
    row_h: i32,
}

impl Atlas {
    /// An empty atlas; `w` and `h` are powers of two from 8 to 1024. It takes
    /// `w * h * 4` bytes now and the same again while `build` runs.
    pub fn new(w: i32, h: i32) -> Result<Atlas> {
        if !pow2(w) || !pow2(h) {
            return Err(error("an atlas needs powers of two from 8 to 1024"));
        }
        let mut pixels = crate::Vec::new();
        if pixels.try_reserve_exact((w * h) as usize).is_err() {
            return Err(error(&format!("no memory for a {w} x {h} atlas")));
        }
        pixels.resize((w * h) as usize, Color(0));
        Ok(Atlas { w, h, pixels, x: 0, y: 0, row_h: 0 })
    }

    /// Adds a picture of `w * h` pixels, across then down, and returns where
    /// it is; None when it doesn't fit.
    pub fn add(&mut self, pixels: &[Color], w: i32, h: i32) -> Option<Rect> {
        if w <= 0 || h <= 0 || pixels.len() != (w * h) as usize {
            return None;
        }
        let (bw, bh) = (w + 2, h + 2);
        if self.x + bw > self.w {
            self.x = 0;
            self.y += self.row_h;
            self.row_h = 0;
        }
        if bw > self.w || self.y + bh > self.h {
            return None;
        }
        let (ox, oy) = (self.x + 1, self.y + 1);
        for by in -1..=h {
            let sy = by.clamp(0, h - 1);
            for bx in -1..=w {
                let sx = bx.clamp(0, w - 1);
                self.pixels[((oy + by) * self.w + ox + bx) as usize] = pixels[(sy * w + sx) as usize];
            }
        }
        self.x += bw;
        self.row_h = self.row_h.max(bh);
        Some(rect(ox, oy, w, h))
    }

    /// Adds an image; None when it doesn't fit.
    pub fn add_image(&mut self, img: &Image) -> Option<Rect> {
        self.add(img.pixels(), img.width(), img.height())
    }

    /// How much of the atlas is taken, from 0 to 1, counting whole rows.
    pub fn used(&self) -> f32 {
        (self.y + self.row_h) as f32 / self.h as f32
    }

    /// Makes the texture and frees the atlas's own pixels.
    pub fn build(self) -> Result<Texture> {
        texture_from_pixels(&self.pixels, self.w, self.h)
    }
}

fn pow2(n: i32) -> bool {
    (8..=1024).contains(&n) && n & (n - 1) == 0
}

fn texture_from(t: *mut sys::G3dTexture, what: impl FnOnce() -> crate::String) -> Result<Texture> {
    if t.is_null() { Err(error(&what())) } else { Ok(Texture::own(t)) }
}

/// The colour each 2D frame starts from; black by default.
pub fn background(color: Color) {
    unsafe { sys::g2d_background(color.0) }
}

/// A part of a texture, in its pixels.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

/// A view of a world bigger than the screen: the world point (x, y) shows at
/// (screen_x, screen_y), magnified by `zoom` and turned by `angle` about it.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub screen_x: f32,
    pub screen_y: f32,
    /// 0 means 1.
    pub zoom: f32,
    pub angle: f32,
}

/// An image drawn with every option. `Sprite::at(x, y)` is the whole image,
/// its origin at its top left, scale 1, unturned, untinted, opaque.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sprite {
    /// None: the whole image.
    pub src: Option<Rect>,
    pub x: f32,
    pub y: f32,
    /// The point of `src` placed at (x, y), turned about and scaled from.
    pub origin: (f32, f32),
    /// Negative mirrors.
    pub scale: (f32, f32),
    pub angle: f32,
    /// Multiplied with the image; white leaves it as it is.
    pub tint: Color,
    pub alpha: u8,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Sprite {
    pub fn at(x: f32, y: f32) -> Sprite {
        Sprite { src: None, x, y, origin: (0.0, 0.0), scale: (1.0, 1.0), angle: 0.0, tint: Color::WHITE, alpha: 255, flip_x: false, flip_y: false }
    }
    pub fn src(self, src: Rect) -> Sprite {
        Sprite { src: Some(src), ..self }
    }
    pub fn origin(self, x: f32, y: f32) -> Sprite {
        Sprite { origin: (x, y), ..self }
    }
    pub fn scale(self, x: f32, y: f32) -> Sprite {
        Sprite { scale: (x, y), ..self }
    }
    pub fn angle(self, radians: f32) -> Sprite {
        Sprite { angle: radians, ..self }
    }
    pub fn tint(self, tint: Color) -> Sprite {
        Sprite { tint, ..self }
    }
    pub fn alpha(self, alpha: u8) -> Sprite {
        Sprite { alpha, ..self }
    }
    pub fn flip(self, x: bool, y: bool) -> Sprite {
        Sprite { flip_x: x, flip_y: y, ..self }
    }
}

/// A texture cut into equal frames, numbered across then down from 0. Keeps
/// the texture.
#[derive(Clone)]
pub struct Sheet {
    raw: sys::G2dSheet,
    texture: Texture,
}

impl Sheet {
    /// As many `frame_w` x `frame_h` frames as fit, no margins.
    pub fn new(texture: &Texture, frame_w: i32, frame_h: i32) -> Sheet {
        Sheet { raw: unsafe { sys::g2d_sheet(texture.raw(), frame_w, frame_h) }, texture: texture.clone() }
    }
    /// Frame `n`'s part of the texture (frames past the end repeat).
    pub fn frame(&self, n: usize) -> Rect {
        unsafe { sys::g2d_sheet_frame(&self.raw, n as c_int) }
    }
    pub fn len(&self) -> usize {
        self.raw.count as usize
    }
    pub fn is_empty(&self) -> bool {
        self.raw.count == 0
    }
    pub fn texture(&self) -> &Texture {
        &self.texture
    }
}

/// Frames `first .. first + count` at `fps`, once or over and over.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Anim {
    pub first: i32,
    pub count: i32,
    pub fps: f32,
    pub looping: bool,
}

impl Anim {
    /// The frame to show `seconds` after the animation started.
    pub fn frame(&self, seconds: f32) -> usize {
        unsafe { sys::g2d_anim_frame(self, seconds) as usize }
    }
    /// A non-looping animation has shown its last frame for its time.
    pub fn done(&self, seconds: f32) -> bool {
        unsafe { sys::g2d_anim_done(self, seconds) }
    }
}

/// A tile: a sheet frame, maybe mirrored. `Tile::NONE` is empty.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tile(pub u16);

impl Tile {
    pub const NONE: Tile = Tile(0);
    pub const fn frame(n: u16) -> Tile {
        Tile(n + 1)
    }
    pub const fn flip_x(self) -> Tile {
        Tile(self.0 | sys::G2D_TILE_FLIP_X)
    }
    pub const fn flip_y(self) -> Tile {
        Tile(self.0 | sys::G2D_TILE_FLIP_Y)
    }
    /// The sheet frame, None when empty.
    pub const fn sheet_frame(self) -> Option<u16> {
        match self.0 & 0x3FFF {
            0 => None,
            n => Some(n - 1),
        }
    }
}

/// A grid of tiles from a sheet, any size: only those on screen are drawn.
pub struct Tilemap {
    ptr: *mut sys::G2dTilemap,
    _sheet: Sheet,
    w: i32,
    h: i32,
}

impl Tilemap {
    /// `w` x `h` tiles, all empty.
    pub fn new(sheet: &Sheet, w: i32, h: i32) -> Result<Tilemap> {
        let ptr = unsafe { sys::g2d_tilemap_new(&sheet.raw, w, h) };
        if ptr.is_null() {
            return Err(error("cannot make the tilemap"));
        }
        Ok(Tilemap { ptr, _sheet: sheet.clone(), w, h })
    }
    pub fn width(&self) -> i32 {
        self.w
    }
    pub fn height(&self) -> i32 {
        self.h
    }
    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        unsafe { sys::g2d_tilemap_set(self.ptr, x, y, tile.0 as c_int) }
    }
    /// `Tile::NONE` outside the map.
    pub fn get(&self, x: i32, y: i32) -> Tile {
        Tile(unsafe { sys::g2d_tilemap_get(self.ptr, x, y) } as u16)
    }
    /// Every tile, a row at a time from the top.
    pub fn fill(&mut self, tiles: &[Tile]) {
        assert!(tiles.len() >= (self.w * self.h) as usize, "Tilemap::fill needs {} tiles", self.w * self.h);
        unsafe { sys::g2d_tilemap_fill(self.ptr, tiles.as_ptr().cast()) }
    }
}

impl Drop for Tilemap {
    fn drop(&mut self) {
        unsafe { sys::g2d_tilemap_free(self.ptr) }
    }
}

/// GPU 2D drawing, in a 2D [`Frame`] or on top of a 3D one (`g3d::Frame`
/// derefs to this). Textures and tilemaps drawn must outlive the frame.
pub struct Canvas<'a>(PhantomData<&'a ()>);

// The shapes take what the C calls do, in the same order.
#[allow(clippy::too_many_arguments)]
impl<'a> Canvas<'a> {
    pub(crate) fn new() -> Canvas<'a> {
        Canvas(PhantomData)
    }
    /// What follows is drawn above lower layers; each frame starts at 0.
    pub fn layer(&mut self, layer: i32) {
        unsafe { sys::g2d_layer(layer) }
    }
    /// `Blend::Alpha` (each frame's start) or `Blend::Add` for glows.
    pub fn blend(&mut self, mode: Blend) {
        unsafe { sys::g2d_blend(mode as c_int) }
    }
    /// What follows is drawn through `cam`; None for none (draw a HUD after).
    pub fn camera(&mut self, cam: Option<&Camera>) {
        unsafe { sys::g2d_camera(cam.map_or(core::ptr::null(), |c| c)) }
    }
    /// World to screen through the camera set now.
    pub fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        let (mut sx, mut sy) = (0.0, 0.0);
        unsafe { sys::g2d_to_screen(x, y, &mut sx, &mut sy) };
        (sx, sy)
    }
    /// Screen to world, as for a touch.
    pub fn to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let (mut x, mut y) = (0.0, 0.0);
        unsafe { sys::g2d_to_world(sx, sy, &mut x, &mut y) };
        (x, y)
    }
    /// The whole image, its top left at (x, y).
    pub fn image(&mut self, t: &'a Texture, x: f32, y: f32) {
        unsafe { sys::g2d_image(t.raw(), x, y) }
    }
    pub fn image_part(&mut self, t: &'a Texture, src: Rect, x: f32, y: f32) {
        unsafe { sys::g2d_image_part(t.raw(), src, x, y) }
    }
    /// `src` stretched to `w` x `h`.
    pub fn image_scaled(&mut self, t: &'a Texture, src: Rect, x: f32, y: f32, w: f32, h: f32) {
        unsafe { sys::g2d_image_scaled(t.raw(), src, x, y, w, h) }
    }
    pub fn sprite(&mut self, t: &'a Texture, s: &Sprite) {
        let mut raw = unsafe { sys::g2d_sprite(t.raw()) };
        if let Some(src) = s.src {
            raw.src = src;
        }
        (raw.x, raw.y) = (s.x, s.y);
        (raw.origin_x, raw.origin_y) = s.origin;
        (raw.scale_x, raw.scale_y) = s.scale;
        raw.angle = s.angle;
        raw.color = s.tint.0 & 0xFF_FFFF;
        raw.alpha = s.alpha as c_int;
        raw.flip = if s.flip_x { sys::G2D_FLIP_X } else { 0 } | if s.flip_y { sys::G2D_FLIP_Y } else { 0 };
        unsafe { sys::g2d_draw(&raw) }
    }
    /// Frame `n` of a sheet with its top left at (x, y).
    pub fn sheet_frame(&mut self, sheet: &'a Sheet, n: usize, x: f32, y: f32) {
        unsafe { sys::g2d_image_part(sheet.texture.raw(), sheet.frame(n), x, y) }
    }
    /// The map with its top left at (x, y), through the camera.
    pub fn tilemap(&mut self, map: &'a Tilemap, x: f32, y: f32) {
        unsafe { sys::g2d_tilemap_draw(map.ptr, x, y) }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color, alpha: u8) {
        unsafe { sys::g2d_rect(x, y, w, h, color.0, alpha as c_int) }
    }
    pub fn rect_gradient(&mut self, x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color, alpha: u8) {
        unsafe { sys::g2d_rect_gradient(x, y, w, h, top.0, bottom.0, alpha as c_int) }
    }
    /// An outline `width` pixels thick, inside the rectangle.
    pub fn rect_outline(&mut self, x: f32, y: f32, w: f32, h: f32, width: f32, color: Color, alpha: u8) {
        unsafe { sys::g2d_rect_outline(x, y, w, h, width, color.0, alpha as c_int) }
    }
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: Color, alpha: u8) {
        unsafe { sys::g2d_line(from.0, from.1, to.0, to.1, width, color.0, alpha as c_int) }
    }
    /// Text with its top left at (x, y), "\n" starting a line; returns the
    /// widest line's width.
    pub fn text(&mut self, font: Font, x: f32, y: f32, color: Color, text: &str) -> f32 {
        self.text_scaled(font, x, y, 1.0, color, 255, text)
    }
    /// Magnified by `scale` (`Font::Mono` at 2 or 3 stays crisp), with alpha.
    pub fn text_scaled(&mut self, font: Font, x: f32, y: f32, scale: f32, color: Color, alpha: u8, text: &str) -> f32 {
        let t = c_text(text);
        unsafe { sys::g2d_text(font as c_int, x, y, scale, color.0, alpha as c_int, t.as_ptr().cast()) }
    }
}

/// A 2D frame. `end` draws it; dropping it unended draws it too.
pub struct Frame<'a> {
    canvas: Canvas<'a>,
}

/// Starts a frame on a screen.
pub fn begin<'a>(screen: Screen) -> Result<Frame<'a>> {
    if unsafe { sys::g2d_begin(screen as c_int) } { Ok(Frame { canvas: Canvas::new() }) } else { Err(error("no GPU")) }
}

/// Starts a frame drawn into `target` (`Texture::target`).
pub fn begin_target<'a>(target: &Texture) -> Result<Frame<'a>> {
    if unsafe { sys::g2d_begin_target(target.raw()) } { Ok(Frame { canvas: Canvas::new() }) } else { Err(error("no GPU")) }
}

impl Frame<'_> {
    pub fn end(self) -> Result<()> {
        core::mem::forget(self);
        if unsafe { sys::g2d_end() } { Ok(()) } else { Err(error("the GPU could not draw the frame")) }
    }
}

impl<'a> Deref for Frame<'a> {
    type Target = Canvas<'a>;
    fn deref(&self) -> &Canvas<'a> {
        &self.canvas
    }
}
impl DerefMut for Frame<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.canvas
    }
}
impl Drop for Frame<'_> {
    fn drop(&mut self) {
        unsafe { sys::g2d_end() };
    }
}

/// The last frame's quads and the GPU draws they took.
pub fn stats() -> (u32, u32) {
    let (mut q, mut b) = (0, 0);
    unsafe { sys::g2d_stats(&mut q, &mut b) };
    (q as u32, b as u32)
}
