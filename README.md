# aurora-rs

Write apps for [AuroraOS](https://github.com/TeamAuroraOS/AuroraOS) in Rust.

```rust
#![no_std]

use aurora::*;

aurora::main!(main);

fn main() {
    while app_loop() {
        if keys_down().contains(Keys::START) {
            break;
        }
        Screen::Top.clear(Color::BLACK);
        Screen::Top.print(10, 10, Font::Title, Color::WHITE, "Hello from Rust!");
        Screen::Top.print(10, 220, Font::Small, Color::WHITE, &format!("{} fps", fps()));
    }
}
```

Your Rust code is linked with the AuroraOS SDK's C runtime, the same one
`sdk/aurcc.py` uses for C apps, so everything the OS gives C apps is there
underneath, and the result is an ordinary `AURC` app for `SD:/Aurora/Apps/C`.
It builds on **stable Rust**: no nightly, and no changes to AuroraOS.

Apps are `#![no_std]` with `alloc`, so `Vec`, `String`, `Box`, `format!` and
the rest of `core` and `alloc` work, and memory comes from the runtime's 16 MB
heap. A panic shows its message and where it happened, then waits for A.

**Status: early.** It runs on a real Old 3DS (AuroraOS Beta 9), but the
`aurora` crate covers only the basics so far: the frame loop, buttons, both
screens, colours, fonts, text, rectangles, the frame rate, time and the
console. The rest of `aurora_app.h` (touch, the circle pad, GPU 2D and 3D,
sound, files, sockets, romfs, the camera) is next.

## Setting up

You need:

- Rust 1.89 or newer, with the ARMv5TE target:
  `rustup target add armv5te-unknown-linux-gnueabi`
- devkitARM (`arm-none-eabi-gcc` on `PATH`) and Python 3.9 or newer, as for
  the AuroraOS C SDK
- a checkout of [AuroraOS](https://github.com/TeamAuroraOS/AuroraOS), for the
  SDK runtime

## Making an app

```sh
python3 tools/aurora-rs.py new MyGame
python3 tools/aurora-rs.py build MyGame --aurora ~/AuroraOS    # MyGame.bin
```

Copy the `.bin` to `SD:/Aurora/Apps/C/` and open it from the Home Menu. An
icon (`*.icon` or a 32x32 `icon.png`) and a `romfs/` folder in the app's folder
are picked up as with `aurcc.py`. `--aurora` can also come from `AURORA`.

`examples/hello` bounces a square, shows the buttons you hold, and panics on
SELECT so you can see what that looks like:

```sh
python3 tools/aurora-rs.py build examples/hello --aurora ~/AuroraOS -o RustHello.bin
```

## How it works

The 3DS runs apps on its ARM9, an ARM946E-S (ARMv5TE). Rust has no target for
AuroraOS, but its prebuilt `armv5te-unknown-linux-gnueabi` library is plain
ARMv5TE code, and an app that uses only `core` and `alloc` never touches
anything Linux-specific. `.cargo/config.toml` builds for that target with
`target-cpu=arm946e-s` and static relocation; `tools/aurora-rs.py` builds the
crate as a static library, then uses `aurcc.py`'s own code to link it with the
runtime, the linker script and the app header.

The `aurora` crate supplies what a `no_std` program needs from the platform:
an allocator over `malloc`, the panic handler, and the C `main` (through
`aurora::main!`). Apps abort on panic, so it also defines the three unwinding
routines that Rust's prebuilt library names, which keeps GCC's unwinder out.

Known gaps:

- `Arc` and other atomics call Linux's helpers and don't work yet. The ARM9
  runs apps on one core with interrupts off, so plain versions will do.
- Rust's Linux build uses 4-byte enums and devkitARM sizes them to fit. That
  doesn't matter for calls, where they travel as `int`s, but bindings for C
  structs with enums in them must use the C sizes.

## License

GPL-3.0, the same as AuroraOS, whose SDK runtime every app links (see
`LICENSE`).
