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
}
