# Changelog

## 0.0.1

The first release.

- `aurora`: `app_loop`, `Screen` drawing (shapes, gradients, text in five
  fonts, images), `Image` (PNG, JPEG, BMP), buttons, touch, Circle Pad and
  C-stick, `print!`/`println!`, and `aurora::Error`.
- `aurora::fs`: files and folders on the SD card and in romfs.
- `aurora::sound` and `aurora::music`: WAV sounds and streamed `.qoa` music.
- `aurora::net`: Wi-Fi, DNS, ping, HTTP and HTTPS, downloads, streams, TCP
  and UDP.
- `aurora::system`: date and time, battery, model, user settings, power.
- `aurora::g3d`: meshes, glTF and .g3d models, animation, textures, light,
  stereoscopic 3D and collision.
- `aurora::g2d`: GPU sprites, sheets, tilemaps, layers and a camera;
  `texture_from_pixels` for textures made in code.
- `aurora::math`, `aurora::camera`, `aurora::console`, and the raw C API in
  `aurora::sys`.
- `tools/aurora-rs.py`: `new` and `build`, with icons and romfs.
- Examples: `hello`, `tour` and `gpu`.

Tested on an Old 3DS running AuroraOS Beta 9.
