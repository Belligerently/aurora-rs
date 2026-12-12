#!/usr/bin/env python3
"""Make and build AuroraOS apps in Rust.

    python3 tools/aurora-rs.py new MyGame
    python3 tools/aurora-rs.py build MyGame --aurora ~/AuroraOS

`build` builds the crate's staticlib with cargo, links it with the AuroraOS
SDK's C runtime the way sdk/aurcc.py links a C app, and writes an AURC .bin
for SD:/Aurora/Apps/C.
"""
import argparse, json, os, struct, subprocess, sys
from pathlib import Path

TARGET = "armv5te-unknown-linux-gnueabi"
REPO = "https://github.com/Belligerently/aurora-rs"
TAG = "v0.0.5"   # the release new apps depend on

CARGO_TOML = """\
[package]
name = "{crate}"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["staticlib"]

[dependencies]
aurora = {{ git = "{repo}", tag = "{tag}" }}

[profile.dev]
panic = "abort"
opt-level = "s"

[profile.release]
panic = "abort"
lto = true
codegen-units = 1
"""

CARGO_CONFIG = """\
# AuroraOS apps run on the 3DS's ARM9 (ARM946E-S, ARMv5TE).
[build]
target = "{target}"

[target.{target}]
rustflags = ["-C", "target-cpu=arm946e-s", "-C", "relocation-model=static"]
"""

LIB_RS = """\
#![no_std]

use aurora::*;

aurora::main!(main);

fn main() {{
    while app_loop() {{
        if keys_down().contains(Keys::START) {{
            break;
        }}
        Screen::Top.clear(Color::BLACK);
        Screen::Top.print(10, 10, Font::Title, Color::WHITE, "{name}");
        Screen::Top.print(10, 40, Font::Regular, Color::WHITE, "Press START to quit.");
    }}
}}
"""


def cmd_new(a) -> int:
    root = a.path
    if root.exists():
        sys.exit(f"{root} already exists")
    name = root.name
    crate = "".join(c if c.isalnum() else "-" for c in name).strip("-").lower() or "app"
    (root / "src").mkdir(parents=True)
    (root / ".cargo").mkdir()
    (root / "Cargo.toml").write_text(CARGO_TOML.format(crate=crate, repo=REPO, tag=TAG))
    (root / ".cargo" / "config.toml").write_text(CARGO_CONFIG.format(target=TARGET))
    (root / "src" / "lib.rs").write_text(LIB_RS.format(name=name))
    (root / ".gitignore").write_text("/target\n*.bin\n")
    print(f"Made {root}. Build it with:\n  python3 {sys.argv[0]} build {root} --aurora PATH-TO-AuroraOS")
    return 0


def cmd_build(a) -> int:
    if not a.aurora:
        sys.exit("say where AuroraOS is: --aurora PATH or AURORA=PATH")
    sys.path.insert(0, str(a.aurora.resolve() / "sdk"))
    import aurcc, romfs

    crate = a.crate.resolve()
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version=1", "--no-deps"], cwd=crate,
                                     check=True, capture_output=True, text=True).stdout)
    pkg = next(p for p in meta["packages"] if Path(p["manifest_path"]).parent == crate)
    profile = "debug" if a.debug else "release"
    subprocess.run(["cargo", "build", "-p", pkg["name"], *([] if a.debug else ["--release"])], cwd=crate, check=True)
    lib = Path(meta["target_directory"]) / TARGET / profile / f"lib{pkg['name'].replace('-', '_')}.a"

    output = a.output or Path(crate.name + ".bin")
    name = aurcc.safe_name(output.stem)
    try:
        runtime = aurcc.runtime_objects(aurcc.DEFAULT_BUILD_DIR, False, a.verbose)
        work = aurcc.DEFAULT_BUILD_DIR / "apps" / ("rs_" + name)
        work.mkdir(parents=True, exist_ok=True)
        icon = a.icon or next(iter(sorted(crate.glob("*.icon")) or sorted(crate.glob("icon.png"))), None)
        head_s, head_o = work / "app_header.s", work / "app_header.o"
        head_s.write_text(aurcc.header_asm(aurcc.load_icon(icon), name), encoding="ascii")
        aurcc.compile_all([(head_s, head_o, aurcc.ARCH)], a.verbose)

        elf, payload = work / (name + ".elf"), work / (name + ".payload")
        aurcc.run([aurcc.find_tool(aurcc.CC), *aurcc.ARCH, "-T", aurcc.LINKER_SCRIPT, "-nostartfiles", "-nostdlib",
                   "-Wl,--gc-sections", "-Wl,--build-id=none", "-Wl,--no-warn-rwx-segments", "-Wl,--no-warn-execstack",
                   "-Wl,--no-enum-size-warning", f"-Wl,-Map,{work / (name + '.map')}", head_o, *runtime,
                   "-Wl,--start-group", lib, "-lc", "-lm", "-lgcc", "-Wl,--end-group", "-o", elf], a.verbose)
        aurcc.run([aurcc.find_tool(aurcc.OBJCOPY), "-O", "binary", elf, payload], a.verbose)
        pack = romfs.make_from_folder(crate / "romfs") if (crate / "romfs").is_dir() else None
    except (aurcc.BuildError, romfs.RomfsError) as e:
        sys.exit(f"error: {e}")

    data = payload.read_bytes()
    header = struct.pack(aurcc.HEADER_FMT, b"AURC", 36, len(data), aurcc.LOAD_ADDR, aurcc.LOAD_ADDR, 0, 0, 0, 0)
    image = romfs.attach(header + data, pack)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_bytes(image)
    print(f"Built {output} ({len(image):,} bytes)")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Make and build AuroraOS apps in Rust.")
    sub = ap.add_subparsers(dest="cmd", required=True)
    n = sub.add_parser("new", help="start an app")
    n.add_argument("path", type=Path)
    n.set_defaults(run=cmd_new)
    b = sub.add_parser("build", help="build an app into a .bin")
    b.add_argument("crate", type=Path)
    b.add_argument("--aurora", type=Path, default=os.environ.get("AURORA"), help="the AuroraOS checkout")
    b.add_argument("-o", dest="output", type=Path, help="the .bin to write (default: <folder>.bin)")
    b.add_argument("--icon", type=Path, help="a .icon or 32x32 .png (default: one in the crate's folder)")
    b.add_argument("--debug", action="store_true", help="build without optimisation")
    b.add_argument("-v", dest="verbose", action="store_true")
    b.set_defaults(run=cmd_build)
    a = ap.parse_args()
    return a.run(a)


if __name__ == "__main__":
    sys.exit(main())
