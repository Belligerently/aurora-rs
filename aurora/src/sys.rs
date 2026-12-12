//! The raw C API: `aurora_app.h` and the parts of the C library the safe
//! modules use. Everything here is `unsafe`; prefer the safe modules.
#![allow(non_camel_case_types, missing_docs)]

use core::ffi::{c_char, c_int, c_long, c_void};

/// `Screen` and `GfxFont` are 1-byte enums in devkitARM's C; as arguments they
/// travel in a register like any small integer.
pub type Screen = c_int;
pub type GfxFont = c_int;

#[repr(C)]
pub struct GfxImage {
    pub w: c_int,
    pub h: c_int,
    pub pixels: *mut u32,
}

pub const FS_NAME_MAX: usize = 256;

#[repr(C)]
pub struct FsEntry {
    pub name: [u8; FS_NAME_MAX],
    pub size: u32,
    pub is_dir: bool,
}

pub enum FsDir {}

#[repr(C)]
#[derive(Default)]
pub struct SysTime {
    pub year: c_int,
    pub month: c_int,
    pub day: c_int,
    pub hour: c_int,
    pub minute: c_int,
    pub second: c_int,
    pub weekday: c_int,
}

#[repr(C)]
pub struct HttpResponse {
    pub status: c_int,
    pub body: *mut c_char,
    pub length: usize,
    pub headers: *mut c_char,
}

pub const HTTP_STREAM_FAILED: c_int = -1;
pub const HTTP_STREAM_IDLE: c_int = 0;
pub const HTTP_STREAM_WAITING: c_int = 1;
pub const HTTP_STREAM_BODY: c_int = 2;
pub const HTTP_STREAM_DONE: c_int = 3;

pub enum FILE {}

#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: u32,
    pub sin_zero: [u8; 8],
}

#[repr(C)]
pub struct timeval {
    pub tv_sec: i64,
    pub tv_usec: c_long,
}

pub const AF_INET: c_int = 2;
pub const SOCK_STREAM: c_int = 1;
pub const SOCK_DGRAM: c_int = 2;
pub const SOL_SOCKET: c_int = 1;
pub const SO_RCVTIMEO: c_int = 20;
pub const SO_SNDTIMEO: c_int = 21;
pub const SHUT_RDWR: c_int = 2;
pub const MSG_DONTWAIT: c_int = 0x40;
pub const SO_LINGER: c_int = 13;

#[repr(C)]
pub struct linger {
    pub l_onoff: c_int,
    pub l_linger: c_int,
}
pub const EAGAIN: c_int = 11;
pub const ECONNABORTED: c_int = 113;
pub const F_GETFL: c_int = 3;
pub const F_SETFL: c_int = 4;
pub const O_NONBLOCK: c_int = 0x4000;
pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;

unsafe extern "C" {
    // The app
    pub fn app_loop() -> bool;
    pub fn app_quit();
    pub fn app_fps() -> c_int;
    pub fn app_delta() -> f32;
    pub fn app_steps(step: f32, max_steps: c_int) -> c_int;
    pub fn app_from_home() -> bool;
    pub fn app_path() -> *const c_char;
    pub fn app_dir() -> *const c_char;

    // Drawing
    pub fn gfx_width(s: Screen) -> c_int;
    pub fn gfx_clear(s: Screen, color: u32);
    pub fn gfx_pixel(s: Screen, x: c_int, y: c_int, color: u32);
    pub fn gfx_get_pixel(s: Screen, x: c_int, y: c_int) -> u32;
    pub fn gfx_rect(s: Screen, x: c_int, y: c_int, w: c_int, h: c_int, color: u32);
    pub fn gfx_rect_blend(s: Screen, x: c_int, y: c_int, w: c_int, h: c_int, color: u32, alpha: c_int);
    pub fn gfx_rect_outline(s: Screen, x: c_int, y: c_int, w: c_int, h: c_int, t: c_int, color: u32);
    pub fn gfx_round_rect(s: Screen, x: c_int, y: c_int, w: c_int, h: c_int, r: c_int, color: u32);
    pub fn gfx_gradient(s: Screen, x: c_int, y: c_int, w: c_int, h: c_int, top: u32, bottom: u32);
    pub fn gfx_line(s: Screen, x0: c_int, y0: c_int, x1: c_int, y1: c_int, color: u32);
    pub fn gfx_circle(s: Screen, cx: c_int, cy: c_int, r: c_int, color: u32);
    pub fn gfx_circle_outline(s: Screen, cx: c_int, cy: c_int, r: c_int, color: u32);
    pub fn gfx_triangle(s: Screen, x0: c_int, y0: c_int, x1: c_int, y1: c_int, x2: c_int, y2: c_int, color: u32);
    pub fn gfx_text_scaled(s: Screen, x: c_int, y: c_int, scale: c_int, color: u32, fmt: *const c_char, ...) -> c_int;
    pub fn gfx_print(s: Screen, x: c_int, y: c_int, font: GfxFont, color: u32, fmt: *const c_char, ...) -> c_int;
    pub fn gfx_text_width(font: GfxFont, text: *const c_char) -> c_int;
    pub fn gfx_line_height(font: GfxFont) -> c_int;
    pub fn gfx_fonts_loaded() -> bool;
    pub fn gfx_image_load(path: *const c_char) -> *mut GfxImage;
    pub fn gfx_image_load_memory(data: *const c_void, len: usize) -> *mut GfxImage;
    pub fn gfx_image_new(w: c_int, h: c_int) -> *mut GfxImage;
    pub fn gfx_image_free(img: *mut GfxImage);
    pub fn gfx_image_error() -> *const c_char;
    pub fn gfx_image(s: Screen, img: *const GfxImage, x: c_int, y: c_int);
    pub fn gfx_image_part(s: Screen, img: *const GfxImage, sx: c_int, sy: c_int, sw: c_int, sh: c_int, x: c_int, y: c_int);
    pub fn gfx_image_scaled(s: Screen, img: *const GfxImage, x: c_int, y: c_int, w: c_int, h: c_int);
    pub fn gfx_present();
    pub fn gfx_framebuffer(s: Screen) -> *mut u8;
    pub fn gfx_mark(s: Screen);

    // The console
    pub fn con_init(s: Screen);
    pub fn con_clear();
    pub fn con_color(fg: u32, bg: u32);
    pub fn con_move(col: c_int, row: c_int);
    pub fn con_cols() -> c_int;
    pub fn con_rows() -> c_int;

    // Input
    pub fn hid_scan();
    pub fn hid_keys_down() -> u32;
    pub fn hid_keys_held() -> u32;
    pub fn hid_keys_up() -> u32;
    pub fn hid_touch_held() -> bool;
    pub fn hid_touch_down() -> bool;
    pub fn hid_touch_up() -> bool;
    pub fn hid_touch_x() -> c_int;
    pub fn hid_touch_y() -> c_int;
    pub fn hid_touch_in(x: c_int, y: c_int, w: c_int, h: c_int) -> bool;
    pub fn hid_cpad(x: *mut c_int, y: *mut c_int);
    pub fn hid_cstick(x: *mut c_int, y: *mut c_int);
    pub fn hid_cstick_present() -> bool;
    pub fn hid_wait(keys: u32) -> u32;

    // Sound effects
    pub fn snd_load(path: *const c_char) -> c_int;
    pub fn snd_play(sound: c_int);
    pub fn snd_play_volume(sound: c_int, volume: c_int);
    pub fn snd_music(sound: c_int);
    pub fn snd_music_volume(sound: c_int, volume: c_int);
    pub fn snd_stop_music();
    pub fn snd_stop_sounds();
    pub fn snd_unload_all();
    pub fn snd_available() -> bool;

    // Streamed music
    pub fn music_play(path: *const c_char) -> bool;
    pub fn music_play_once(path: *const c_char) -> bool;
    pub fn music_stop();
    pub fn music_pause();
    pub fn music_resume();
    pub fn music_paused() -> bool;
    pub fn music_playing() -> bool;
    pub fn music_volume(volume: c_int);
    pub fn music_get_volume() -> c_int;
    pub fn music_fade(volume: c_int, seconds: f32);
    pub fn music_fade_out(seconds: f32);
    pub fn music_position() -> f32;
    pub fn music_length() -> f32;
    pub fn music_seek(seconds: f32);
    pub fn music_loop(start: f32, end: f32);
    pub fn music_update();
    pub fn music_error() -> *const c_char;
    pub fn music_available() -> bool;

    // Files
    pub fn fs_dir_open(path: *const c_char) -> *mut FsDir;
    pub fn fs_dir_read(dir: *mut FsDir, entry: *mut FsEntry) -> bool;
    pub fn fs_dir_close(dir: *mut FsDir);
    pub fn fs_read_file(path: *const c_char, size: *mut usize) -> *mut c_void;
    pub fn fs_write_file(path: *const c_char, data: *const c_void, size: usize) -> bool;
    pub fn fs_exists(path: *const c_char) -> bool;
    pub fn fs_is_dir(path: *const c_char) -> bool;
    pub fn fs_mkdir(path: *const c_char) -> bool;
    pub fn fs_available() -> bool;

    // The system
    pub fn sys_millis() -> u32;
    pub fn sys_micros() -> u64;
    pub fn sys_sleep(ms: u32);
    pub fn sys_time(t: *mut SysTime) -> bool;
    pub fn sys_battery() -> c_int;
    pub fn sys_battery_tenths() -> c_int;
    pub fn sys_charging() -> bool;
    pub fn sys_battery_temperature() -> c_int;
    pub fn sys_battery_millivolts() -> c_int;
    pub fn sys_is_new3ds() -> bool;
    pub fn sys_user_name() -> *const c_char;
    pub fn sys_language() -> c_int;
    pub fn sys_accent() -> u32;
    pub fn sys_power_off() -> !;
    pub fn sys_reboot() -> !;

    // The network
    pub fn net_available() -> bool;
    pub fn net_connect() -> bool;
    pub fn net_on_wait(f: Option<extern "C" fn(u32)>);
    pub fn net_connected() -> bool;
    pub fn net_error() -> *const c_char;
    pub fn net_address() -> *const c_char;
    pub fn net_resolve(host: *const c_char, ip: *mut c_char) -> bool;
    pub fn net_ping(host: *const c_char) -> c_int;
    pub fn http_get(url: *const c_char) -> *mut HttpResponse;
    pub fn http_post(url: *const c_char, content_type: *const c_char, data: *const c_void, length: usize) -> *mut HttpResponse;
    pub fn http_request(method: *const c_char, url: *const c_char, headers: *const c_char, data: *const c_void, length: usize) -> *mut HttpResponse;
    pub fn http_header(r: *const HttpResponse, name: *const c_char, value: *mut c_char, max: usize) -> bool;
    pub fn http_free(r: *mut HttpResponse);
    pub fn http_download(url: *const c_char, path: *const c_char, progress: Option<extern "C" fn(usize, usize)>) -> bool;
    pub fn http_stream_get(url: *const c_char, headers: *const c_char) -> bool;
    pub fn http_stream_poll() -> c_int;
    pub fn http_stream_read(buf: *mut c_void, max: usize) -> usize;
    pub fn http_stream_status() -> c_int;
    pub fn http_stream_length() -> usize;
    pub fn http_stream_close();

    // The camera
    pub fn cam_allowed() -> bool;
    pub fn cam_start(which: c_int) -> bool;
    pub fn cam_stop();
    pub fn cam_ready() -> bool;
    pub fn cam_frame_seq() -> u32;
    pub fn cam_frame_bgr() -> *const u8;
    pub fn cam_draw(screen: Screen, x_off: c_int) -> bool;
    pub fn cam_save_bmp(path: *const c_char) -> bool;
    pub fn cam_set_led(on: bool);

    // The C library
    pub fn printf(fmt: *const c_char, ...) -> c_int;
    pub fn fflush(f: *mut FILE) -> c_int;
    pub fn exit(code: c_int) -> !;
    pub fn malloc(n: usize) -> *mut c_void;
    pub fn memalign(align: usize, n: usize) -> *mut c_void;
    pub fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
    pub fn free(p: *mut c_void);
    pub fn mallinfo() -> MallInfo;
    pub fn setvbuf(f: *mut FILE, buf: *mut c_char, mode: c_int, size: usize) -> c_int;
    pub fn __errno() -> *mut c_int;
    pub fn strerror(e: c_int) -> *const c_char;
    pub fn fopen(path: *const c_char, mode: *const c_char) -> *mut FILE;
    pub fn fread(buf: *mut c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fwrite(buf: *const c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fseek(f: *mut FILE, offset: c_long, whence: c_int) -> c_int;
    pub fn ftell(f: *mut FILE) -> c_long;
    pub fn ferror(f: *mut FILE) -> c_int;
    pub fn fclose(f: *mut FILE) -> c_int;
    pub fn remove(path: *const c_char) -> c_int;
    pub fn rename(from: *const c_char, to: *const c_char) -> c_int;
    pub fn rmdir(path: *const c_char) -> c_int;

    // Sockets
    pub fn socket(domain: c_int, kind: c_int, protocol: c_int) -> c_int;
    pub fn connect(fd: c_int, addr: *const sockaddr_in, len: u32) -> c_int;
    pub fn bind(fd: c_int, addr: *const sockaddr_in, len: u32) -> c_int;
    pub fn listen(fd: c_int, backlog: c_int) -> c_int;
    pub fn accept(fd: c_int, addr: *mut sockaddr_in, len: *mut u32) -> c_int;
    pub fn send(fd: c_int, buf: *const c_void, n: usize, flags: c_int) -> isize;
    pub fn recv(fd: c_int, buf: *mut c_void, n: usize, flags: c_int) -> isize;
    pub fn sendto(fd: c_int, buf: *const c_void, n: usize, flags: c_int, addr: *const sockaddr_in, len: u32) -> isize;
    pub fn recvfrom(fd: c_int, buf: *mut c_void, n: usize, flags: c_int, addr: *mut sockaddr_in, len: *mut u32) -> isize;
    pub fn setsockopt(fd: c_int, level: c_int, name: c_int, value: *const c_void, len: u32) -> c_int;
    pub fn shutdown(fd: c_int, how: c_int) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
}

// ---- aurora_3d.h and aurora_2d.h ----
//
// Plain data shared with the safe modules is defined there (`math::Vec3`,
// `math::Mat4`, `g3d::Camera`, `g3d::Vertex`, `g3d::Body`, `g2d::Rect`,
// `g2d::Camera`, `g2d::Anim`); every one is `#[repr(C)]` and checked against
// devkitARM's sizes.

pub use crate::g2d::{Anim as G2dAnim, Camera as G2dCamera, Rect as G2dRect};
pub use crate::g3d::{Body as G3dBody, Camera as G3dCamera, Vertex as G3dVertex};
pub use crate::math::{Mat4, Vec3};

pub enum G3dMesh {}
pub enum G3dTexture {}
pub enum G3dModel {}
pub enum G3dAnimator {}
pub enum G3dWorld {}
pub enum G2dTilemap {}

/// `G3dBlend`: a 1-byte enum in C, an `int` as an argument.
pub type G3dBlend = c_int;
pub const G3D_OPAQUE: G3dBlend = 0;
pub const G3D_CUTOUT: G3dBlend = 1;
pub const G3D_ALPHA: G3dBlend = 2;
pub const G3D_ADD: G3dBlend = 3;

pub const G2D_FLIP_X: c_int = 1;
pub const G2D_FLIP_Y: c_int = 2;
pub const G2D_TILE_FLIP_X: u16 = 0x8000;
pub const G2D_TILE_FLIP_Y: u16 = 0x4000;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct G3dHit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct G2dSprite {
    pub texture: *const G3dTexture,
    pub src: G2dRect,
    pub x: f32,
    pub y: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub angle: f32,
    pub color: u32,
    pub alpha: c_int,
    pub flip: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct G2dSheet {
    pub texture: *const G3dTexture,
    pub frame_w: c_int,
    pub frame_h: c_int,
    pub columns: c_int,
    pub count: c_int,
    pub margin: c_int,
    pub spacing: c_int,
}

const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<G3dVertex>() == 36 && offset_of!(G3dVertex, color) == 20);
    assert!(size_of::<G3dCamera>() == 52 && offset_of!(G3dCamera, focus) == 48);
    assert!(size_of::<G3dBody>() == 44 && offset_of!(G3dBody, on_ground) == 40);
    assert!(size_of::<G3dHit>() == 28 && size_of::<Mat4>() == 64 && size_of::<Vec3>() == 12);
    assert!(size_of::<G2dSprite>() == 60 && offset_of!(G2dSprite, color) == 48);
    assert!(size_of::<G2dSheet>() == 28 && size_of::<G2dAnim>() == 16 && offset_of!(G2dAnim, looping) == 12);
    assert!(size_of::<G2dCamera>() == 24 && size_of::<G2dRect>() == 16);
};

unsafe extern "C" {
    // Maths
    pub fn vec3_length(a: Vec3) -> f32;
    pub fn vec3_normalize(a: Vec3) -> Vec3;
    pub fn mat4_identity() -> Mat4;
    pub fn mat4_mul(a: Mat4, b: Mat4) -> Mat4;
    pub fn mat4_translate(x: f32, y: f32, z: f32) -> Mat4;
    pub fn mat4_scale(x: f32, y: f32, z: f32) -> Mat4;
    pub fn mat4_rotate_x(r: f32) -> Mat4;
    pub fn mat4_rotate_y(r: f32) -> Mat4;
    pub fn mat4_rotate_z(r: f32) -> Mat4;
    pub fn mat4_rotate(axis: Vec3, r: f32) -> Mat4;
    pub fn mat4_transform(position: Vec3, rotation: Vec3, scale: Vec3) -> Mat4;
    pub fn mat4_inverse(m: Mat4) -> Mat4;
    pub fn mat4_apply(m: Mat4, p: Vec3) -> Vec3;
    pub fn mat4_apply_dir(m: Mat4, d: Vec3) -> Vec3;
    pub fn sinf(x: f32) -> f32;
    pub fn cosf(x: f32) -> f32;
    pub fn tanf(x: f32) -> f32;
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn sqrtf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
    pub fn floorf(x: f32) -> f32;
    pub fn ceilf(x: f32) -> f32;
    pub fn fmodf(x: f32, y: f32) -> f32;

    // Meshes
    pub fn g3d_mesh_new(v: *const G3dVertex, nv: c_int, idx: *const u16, ni: c_int) -> *mut G3dMesh;
    pub fn g3d_mesh_update(m: *mut G3dMesh, v: *const G3dVertex, first: c_int, count: c_int) -> bool;
    pub fn g3d_mesh_free(m: *mut G3dMesh);
    pub fn g3d_mesh_texture(m: *mut G3dMesh, t: *const G3dTexture);
    pub fn g3d_mesh_blend(m: *mut G3dMesh, b: G3dBlend);
    pub fn g3d_mesh_alpha(m: *mut G3dMesh, alpha: c_int);
    pub fn g3d_mesh_triangles(m: *const G3dMesh) -> c_int;
    pub fn g3d_mesh_cull(m: *mut G3dMesh, cull: bool);
    pub fn g3d_mesh_lighting(m: *mut G3dMesh, lit: bool);
    pub fn g3d_mesh_cube(size: f32, color: u32) -> *mut G3dMesh;
    pub fn g3d_mesh_box(w: f32, h: f32, d: f32, color: u32) -> *mut G3dMesh;
    pub fn g3d_mesh_plane(w: f32, d: f32, color: u32, repeat: f32) -> *mut G3dMesh;
    pub fn g3d_mesh_sphere(radius: f32, segments: c_int, color: u32) -> *mut G3dMesh;

    // Light
    pub fn g3d_light(towards: Vec3, ambient: f32);
    pub fn g3d_light_color(light: u32, ambient: u32);
    pub fn g3d_debug_view(view: c_int);
    pub fn g3d_shade(color: u32, normal: Vec3) -> u32;

    // Textures
    pub fn g3d_texture_load(path: *const c_char) -> *mut G3dTexture;
    pub fn g3d_texture_from_image(img: *const GfxImage) -> *mut G3dTexture;
    pub fn g3d_texture_free(t: *mut G3dTexture);
    pub fn g3d_texture_smooth(t: *mut G3dTexture, smooth: bool);
    pub fn g3d_texture_from_tiled(data: *const u8, bytes: u32, w: u32, h: u32, img_w: u32, img_h: u32, levels: u32) -> *mut G3dTexture;
    pub fn g3d_texture_repeat(t: *mut G3dTexture, repeat: bool);
    pub fn g3d_texture_width(t: *const G3dTexture) -> c_int;
    pub fn g3d_texture_height(t: *const G3dTexture) -> c_int;
    pub fn g3d_target_new(w: c_int, h: c_int) -> *mut G3dTexture;

    // Models
    pub fn g3d_model_load(path: *const c_char) -> *mut G3dModel;
    pub fn g3d_model_load_memory(data: *const c_void, size: usize) -> *mut G3dModel;
    pub fn g3d_model_free(m: *mut G3dModel);
    pub fn g3d_model_mesh_count(m: *const G3dModel) -> c_int;
    pub fn g3d_model_mesh(m: *const G3dModel, i: c_int) -> *mut G3dMesh;
    pub fn g3d_model_bounds(m: *const G3dModel, min: *mut Vec3, max: *mut Vec3);
    pub fn g3d_model_triangles(m: *const G3dModel) -> c_int;
    pub fn g3d_model_node_count(m: *const G3dModel) -> c_int;
    pub fn g3d_model_node_name(m: *const G3dModel, node: c_int) -> *const c_char;
    pub fn g3d_model_node_find(m: *const G3dModel, name: *const c_char) -> c_int;
    pub fn g3d_model_node_matrix(m: *const G3dModel, node: c_int) -> Mat4;

    // Animation
    pub fn g3d_model_clip_count(m: *const G3dModel) -> c_int;
    pub fn g3d_model_clip_name(m: *const G3dModel, clip: c_int) -> *const c_char;
    pub fn g3d_model_clip_length(m: *const G3dModel, clip: c_int) -> f32;
    pub fn g3d_model_clip_find(m: *const G3dModel, name: *const c_char) -> c_int;
    pub fn g3d_animator_new(m: *const G3dModel) -> *mut G3dAnimator;
    pub fn g3d_animator_free(a: *mut G3dAnimator);
    pub fn g3d_animator_play(a: *mut G3dAnimator, clip: c_int, looping: bool, fade: f32);
    pub fn g3d_animator_speed(a: *mut G3dAnimator, speed: f32);
    pub fn g3d_animator_update(a: *mut G3dAnimator, seconds: f32);
    pub fn g3d_animator_clip(a: *const G3dAnimator) -> c_int;
    pub fn g3d_animator_time(a: *const G3dAnimator) -> f32;
    pub fn g3d_animator_done(a: *const G3dAnimator) -> bool;
    pub fn g3d_animator_node_matrix(a: *const G3dAnimator, node: c_int) -> Mat4;
    pub fn g3d_draw_animator(a: *const G3dAnimator, transform: *const Mat4);

    // Frames
    pub fn g3d_init() -> bool;
    pub fn g3d_error() -> *const c_char;
    pub fn g3d_background(top: u32, bottom: u32);
    pub fn g3d_begin(cam: *const G3dCamera);
    pub fn g3d_begin_target(target: *mut G3dTexture, cam: *const G3dCamera);
    pub fn g3d_draw(m: *const G3dMesh, transform: *const Mat4);
    pub fn g3d_draw_tinted(m: *const G3dMesh, transform: *const Mat4, color: u32, alpha: c_int);
    pub fn g3d_draw_model(m: *const G3dModel, transform: *const Mat4);
    pub fn g3d_sprite(t: *const G3dTexture, x: f32, y: f32, w: f32, h: f32);
    pub fn g3d_sprite_part(t: *const G3dTexture, sx: c_int, sy: c_int, sw: c_int, sh: c_int, x: f32, y: f32, w: f32, h: f32, alpha: c_int);
    pub fn g3d_end() -> bool;
    pub fn g3d_project(world: Vec3, x: *mut f32, y: *mut f32) -> bool;
    pub fn g3d_stereo(strength: f32);
    pub fn g3d_stereo_on() -> bool;
    pub fn g3d_eye_count() -> c_int;
    pub fn g3d_select_eye(eye: c_int);
    pub fn g3d_stats(draws: *mut c_int, triangles: *mut c_int, gpu_us: *mut c_int);
    pub fn g3d_culled() -> c_int;

    // Collision
    pub fn g3d_world_new() -> *mut G3dWorld;
    pub fn g3d_world_free(w: *mut G3dWorld);
    pub fn g3d_world_add_mesh(w: *mut G3dWorld, m: *const G3dMesh, transform: *const Mat4) -> bool;
    pub fn g3d_world_add_model(w: *mut G3dWorld, m: *const G3dModel, transform: *const Mat4) -> bool;
    pub fn g3d_world_add_box(w: *mut G3dWorld, min: Vec3, max: Vec3) -> bool;
    pub fn g3d_world_triangles(w: *const G3dWorld) -> c_int;
    pub fn g3d_world_ray(w: *mut G3dWorld, from: Vec3, to: Vec3, hit: *mut G3dHit) -> bool;
    pub fn g3d_world_ground(w: *mut G3dWorld, at: Vec3, up: f32, down: f32, height: *mut f32) -> bool;
    pub fn g3d_world_push_sphere(w: *mut G3dWorld, centre: *mut Vec3, radius: f32) -> bool;
    pub fn g3d_body_move(b: *mut G3dBody, w: *mut G3dWorld, walk: Vec3, accel: f32, seconds: f32);

    // 2D
    pub fn g2d_begin(s: Screen) -> bool;
    pub fn g2d_begin_target(target: *mut G3dTexture) -> bool;
    pub fn g2d_background(color: u32);
    pub fn g2d_end() -> bool;
    pub fn g2d_texture_load(path: *const c_char) -> *mut G3dTexture;
    pub fn g2d_texture_from_image(img: *const GfxImage) -> *mut G3dTexture;
    pub fn g2d_layer(layer: c_int);
    pub fn g2d_blend(mode: G3dBlend);
    pub fn g2d_camera(cam: *const G2dCamera);
    pub fn g2d_to_screen(x: f32, y: f32, sx: *mut f32, sy: *mut f32);
    pub fn g2d_to_world(sx: f32, sy: f32, x: *mut f32, y: *mut f32);
    pub fn g2d_image(t: *const G3dTexture, x: f32, y: f32);
    pub fn g2d_image_part(t: *const G3dTexture, src: G2dRect, x: f32, y: f32);
    pub fn g2d_image_scaled(t: *const G3dTexture, src: G2dRect, x: f32, y: f32, w: f32, h: f32);
    pub fn g2d_sprite(t: *const G3dTexture) -> G2dSprite;
    pub fn g2d_draw(s: *const G2dSprite);
    pub fn g2d_rect(x: f32, y: f32, w: f32, h: f32, color: u32, alpha: c_int);
    pub fn g2d_rect_gradient(x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32, alpha: c_int);
    pub fn g2d_rect_outline(x: f32, y: f32, w: f32, h: f32, width: f32, color: u32, alpha: c_int);
    pub fn g2d_line(x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: u32, alpha: c_int);
    pub fn g2d_print(font: GfxFont, x: f32, y: f32, color: u32, fmt: *const c_char, ...) -> f32;
    pub fn g2d_text(font: GfxFont, x: f32, y: f32, scale: f32, color: u32, alpha: c_int, text: *const c_char) -> f32;
    pub fn g2d_sheet(t: *const G3dTexture, frame_w: c_int, frame_h: c_int) -> G2dSheet;
    pub fn g2d_sheet_frame(s: *const G2dSheet, frame: c_int) -> G2dRect;
    pub fn g2d_anim_frame(a: *const G2dAnim, seconds: f32) -> c_int;
    pub fn g2d_anim_done(a: *const G2dAnim, seconds: f32) -> bool;
    pub fn g2d_tilemap_new(tiles: *const G2dSheet, w: c_int, h: c_int) -> *mut G2dTilemap;
    pub fn g2d_tilemap_free(m: *mut G2dTilemap);
    pub fn g2d_tilemap_set(m: *mut G2dTilemap, x: c_int, y: c_int, tile: c_int);
    pub fn g2d_tilemap_get(m: *const G2dTilemap, x: c_int, y: c_int) -> c_int;
    pub fn g2d_tilemap_fill(m: *mut G2dTilemap, tiles: *const u16);
    pub fn g2d_tilemap_draw(m: *const G2dTilemap, x: f32, y: f32);
    pub fn g2d_stats(quads: *mut c_int, batches: *mut c_int);
}

/// newlib's account of the heap (`mallinfo`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct MallInfo {
    /// Bytes taken from the system so far.
    pub arena: usize,
    pub ordblks: usize,
    pub smblks: usize,
    pub hblks: usize,
    pub hblkhd: usize,
    pub usmblks: usize,
    pub fsmblks: usize,
    /// Bytes in use.
    pub uordblks: usize,
    /// Bytes free inside `arena`.
    pub fordblks: usize,
    pub keepcost: usize,
}

/// `setvbuf` mode: no buffer, each write goes straight to the file.
pub const _IONBF: c_int = 2;
