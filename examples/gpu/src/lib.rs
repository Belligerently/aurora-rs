//! The GPU: a 3D world on the top screen, sprites on the bottom one.
//!
//! Top: walk the ball with the Circle Pad, jump with A, turn the camera with
//! L and R. Bottom: touch to set off sparks; Y adds balls, X clears them.
//! START quits.
#![no_std]

extern crate alloc;

use aurora::g2d::{self, Anim, Sheet, Sprite, Tile, Tilemap};
use aurora::g3d::{self, Blend, Body, Camera, Mesh, Texture, Vertex, World};
use aurora::math::{self, Mat4, cos, sin, vec3};
use aurora::*;

aurora::main!(main);

fn main() {
    if let Err(e) = run() {
        Screen::Top.clear(Color::BLACK);
        Screen::Top.print(10, 10, Font::Bold, Color::WHITE, "The GPU demo stopped:");
        Screen::Top.print(10, 34, Font::Regular, Color::rgb(255, 160, 160), &e.0);
        Screen::Top.print(10, 60, Font::Small, Color::GRAY, "Start it from the Home Menu. Press START.");
        wait_for(Keys::START);
    }
}

/// An image drawn by a function of each pixel.
fn picture(w: i32, h: i32, f: impl Fn(i32, i32) -> Color) -> Result<Image> {
    let mut img = Image::new(w, h)?;
    for (i, p) in img.pixels_mut().iter_mut().enumerate() {
        *p = f(i as i32 % w, i as i32 / w);
    }
    Ok(img)
}

/// A soft round dot, white so tints colour it.
fn dot(x: i32, y: i32, cx: i32, cy: i32, r: i32) -> Color {
    let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
    if d2 > r * r { Color::rgba(0, 0, 0, 0) } else { Color::rgba(255, 255, 255, (255 - d2 * 200 / (r * r).max(1)) as u8) }
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    tint: Color,
}

fn pyramid(color: Color) -> Result<Mesh> {
    let (a, b, c) = (vec3(-0.5, 0.0, 0.5), vec3(0.5, 0.0, 0.5), vec3(0.0, 1.0, 0.0));
    let mut v = Vec::new();
    for side in 0..4 {
        let turn = Mat4::rotate_y(side as f32 * math::PI / 2.0);
        let (a, b, c) = (turn.apply(a), turn.apply(b), turn.apply(c));
        let n = (b - a).cross(c - a);
        v.extend([a, b, c].map(|p| Vertex::new(p, color).normal(n)));
    }
    let mut m = Mesh::new(&v, None)?;
    m.set_cull(true);
    Ok(m)
}


fn run() -> Result<()> {
    g3d::init()?;

    // Textures, made here so the app needs no files.
    let grass = Texture::from_image(&picture(64, 64, |x, y| {
        if (x / 32 + y / 32) % 2 == 0 { Color::rgba(98, 160, 84, 255) } else { Color::rgba(84, 140, 72, 255) }
    })?)?;
    grass.set_smooth(false);
    let ball_tex = g2d::texture_from_image(&picture(16, 16, |x, y| dot(x, y, 8, 8, 8))?)?;
    let sparks = Sheet::new(&g2d::texture_from_image(&picture(32, 8, |x, y| dot(x % 8, y, 4, 4, 1 + x / 8))?)?, 8, 8);
    let tiles = Sheet::new(
        &g2d::texture_from_image(&picture(32, 16, |x, y| {
            let base = if x < 16 { (28, 32, 44) } else { (34, 38, 52) };
            let edge = x % 16 == 0 || y == 0;
            let k = if edge { 10 } else { 0 };
            Color::rgba(base.0 + k, base.1 + k, base.2 + k, 255)
        })?)?,
        16,
        16,
    );

    // The 3D world.
    let mut ground = Mesh::plane(24.0, 24.0, Color::WHITE, 6.0)?;
    ground.set_texture(Some(&grass));
    let crate_mesh = Mesh::cube(1.0, Color::rgb(222, 170, 110))?;
    let pyramid = pyramid(Color::rgb(116, 173, 232))?;
    let ball = Mesh::sphere(0.4, 20, Color::rgb(240, 240, 250))?;
    let mut glow = Mesh::sphere(0.25, 12, Color::rgb(255, 170, 60))?;
    glow.set_blend(Blend::Add);
    glow.set_lighting(false);

    // Crates to bump into and climb: three on the ground, one stacked.
    let crates: Vec<Mat4> = [(2.0, 0.5, 0.0), (3.0, 0.5, 0.0), (3.0, 1.5, 0.0), (-3.0, 0.5, -2.0), (0.0, 0.5, -4.0)]
        .iter()
        .map(|&(x, y, z)| Mat4::translate(vec3(x, y, z)))
        .collect();
    let mut world = World::new()?;
    world.add_mesh(&ground, &Mat4::IDENTITY)?;
    for m in &crates {
        world.add_mesh(&crate_mesh, m)?;
    }
    let mut player = Body { radius: 0.4, height: 0.8, ..Body::at(vec3(0.0, 0.0, 3.0)) };
    let mut yaw = 0.0f32;
    g3d::background(Color::rgb(70, 120, 190), Color::rgb(180, 210, 235));

    // The 2D scene.
    let mut map = Tilemap::new(&tiles, 20, 15)?;
    for y in 0..15 {
        for x in 0..20 {
            map.set(x, y, Tile::frame(((x + y) % 2) as u16));
        }
    }
    g2d::background(Color::rgb(16, 18, 24));
    let mut rng = Rng(millis() | 1);
    let mut balls: Vec<Ball> = Vec::new();
    let add_balls = |balls: &mut Vec<Ball>, rng: &mut Rng, n: usize| {
        for _ in 0..n {
            let hue = [Color::rgb(116, 173, 232), Color::rgb(161, 193, 129), Color::rgb(222, 193, 132), Color::rgb(208, 114, 119), Color::rgb(180, 142, 173)];
            balls.push(Ball {
                x: rng.next() * 300.0,
                y: rng.next() * 220.0,
                vx: (rng.next() - 0.5) * 160.0,
                vy: (rng.next() - 0.5) * 160.0,
                tint: hue[(rng.next() * 5.0) as usize % 5],
            });
        }
    };
    add_balls(&mut balls, &mut rng, 100);
    let burst = Anim { first: 0, count: 4, fps: 10.0, looping: false };
    let mut bursts: Vec<(f32, f32, f32)> = Vec::new();
    let mut t = 0.0f32;

    while app_loop() {
        let dt = delta().min(0.1);
        t += dt;
        let down = keys_down();
        if down.contains(Keys::START) {
            break;
        }

        // Walk, relative to the camera.
        let held = keys_held();
        if held.contains(Keys::L) {
            yaw -= 2.0 * dt;
        }
        if held.contains(Keys::R) {
            yaw += 2.0 * dt;
        }
        let (px, py) = circle_pad();
        let (fx, fz) = (-sin(yaw), -cos(yaw));
        let (sx, sz) = (cos(yaw), -sin(yaw));
        let speed = 4.0 / 127.0;
        let walk = vec3((fx * py as f32 + sx * px as f32) * speed, 0.0, (fz * py as f32 + sz * px as f32) * speed);
        if down.contains(Keys::A) && player.on_ground {
            player.velocity.y = 6.0;
        }
        player.walk(&world, walk, 10.0, dt);
        if player.position.y < -10.0 {
            player = Body { radius: 0.4, height: 0.8, ..Body::at(vec3(0.0, 2.0, 3.0)) };
        }

        // 3D frame on the top screen, with a HUD on top.
        let eye = player.position + vec3(sin(yaw) * 5.0, 3.0, cos(yaw) * 5.0);
        let cam = Camera { focus: 5.0, ..Camera::looking_at(eye, player.position + vec3(0.0, 0.5, 0.0)) };
        let mut f = g3d::begin(&cam)?;
        f.draw(&ground, &Mat4::IDENTITY);
        for m in &crates {
            f.draw(&crate_mesh, m);
        }
        let pyr_at = vec3(-2.0, 0.0, 0.0);
        f.draw(&pyramid, &(Mat4::translate(pyr_at) * Mat4::rotate_y(t) * Mat4::scale(vec3(1.5, 1.5, 1.5))));
        f.draw(&ball, &Mat4::translate(player.position + vec3(0.0, 0.4, 0.0)));
        let orbit = vec3(cos(t * 2.0) * 1.2, 1.4 + sin(t * 3.0) * 0.2, sin(t * 2.0) * 1.2) + pyr_at;
        f.draw_tinted(&glow, &Mat4::translate(orbit), Color::WHITE, (180.0 + sin(t * 8.0) * 70.0) as u8);
        if let Some((x, y)) = g3d::project(pyr_at + vec3(0.0, 2.0, 0.0)) {
            let w = text_width(Font::Small, "pyramid") as f32;
            f.rect(x - w / 2.0 - 4.0, y - 16.0, w + 8.0, 16.0, Color::BLACK, 140);
            f.text(Font::Small, x - w / 2.0, y - 14.0, Color::WHITE, "pyramid");
        }
        let (draws, tris, us) = g3d::stats();
        f.rect(0.0, 0.0, 400.0, 22.0, Color::BLACK, 120);
        f.text(Font::Small, 6.0, 5.0, Color::WHITE, &format!("{} fps   {draws} draws   {tris} triangles   GPU {us} us", fps()));
        f.text(Font::Small, 6.0, 222.0, Color::WHITE, "Circle Pad walk   A jump   L R turn");
        f.end()?;

        // 2D frame on the bottom screen.
        if down.contains(Keys::Y) {
            add_balls(&mut balls, &mut rng, 100);
        }
        if down.contains(Keys::X) {
            balls.clear();
        }
        let touch = touch();
        if touch.held && (bursts.last().is_none_or(|b| t - b.2 > 0.05)) {
            bursts.push((touch.x as f32, touch.y as f32, t));
        }
        bursts.retain(|b| !burst.done(t - b.2));
        for b in balls.iter_mut() {
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            if !(0.0..=304.0).contains(&b.x) {
                b.vx = -b.vx;
                b.x = b.x.clamp(0.0, 304.0);
            }
            if !(0.0..=224.0).contains(&b.y) {
                b.vy = -b.vy;
                b.y = b.y.clamp(0.0, 224.0);
            }
        }
        let mut f = g2d::begin(Screen::Bottom)?;
        f.tilemap(&map, 0.0, 0.0);
        for b in &balls {
            f.sprite(&ball_tex, &Sprite::at(b.x, b.y).tint(b.tint));
        }
        f.blend(Blend::Add);
        for &(x, y, start) in &bursts {
            let s = Sprite::at(x, y).src(sparks.frame(burst.frame(t - start))).origin(4.0, 4.0).scale(4.0, 4.0).tint(Color::rgb(255, 190, 90)).angle(start * 7.0);
            f.sprite(sparks.texture(), &s);
        }
        f.blend(Blend::Alpha);
        let (quads, batches) = g2d::stats();
        f.rect(0.0, 0.0, 320.0, 20.0, Color::BLACK, 150);
        f.text(Font::Small, 6.0, 4.0, Color::WHITE, &format!("{} balls   {quads} quads in {batches} draws   Y more  X clear", balls.len()));
        f.end()?;
    }
    Ok(())
}
