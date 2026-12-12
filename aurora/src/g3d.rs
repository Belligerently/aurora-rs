//! 3D on the top screen, drawn by the PICA200 GPU: meshes, glTF models,
//! animation, textures, light, stereoscopic 3D, and collision.
//!
//! ```ignore
//! let cube = Mesh::cube(1.0, Color::rgb(80, 200, 160))?;
//! let cam = Camera::looking_at(vec3(0.0, 1.5, 4.0), Vec3::ZERO);
//! let mut spin = 0.0;
//! while app_loop() {
//!     spin += delta();
//!     let mut frame = g3d::begin(&cam)?;
//!     frame.draw(&cube, &Mat4::rotate_y(spin));
//!     frame.text(Font::Small, 8.0, 8.0, Color::WHITE, "HUD"); // 2D on top
//!     frame.end()?;
//! }
//! ```
//!
//! Needs the GPU, which an app has when started from the Home Menu, Files or
//! the Terminal. Units are the app's own; +Y is up and the camera looks along
//! its -Z, as in OpenGL and glTF.

use crate::g2d::Canvas;
use crate::math::{Mat4, Vec3};
use crate::{Color, Error, Image, Result, String, Vec, c_text, format, from_c, sys};
use alloc::rc::Rc;
use core::ffi::c_int;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};
use core::ptr::null;

pub(crate) fn error(otherwise: &str) -> Error {
    Error::from_c(unsafe { sys::g3d_error() }, otherwise)
}

fn made<T>(p: *mut T, what: impl FnOnce() -> String) -> Result<*mut T> {
    if p.is_null() { Err(error(&what())) } else { Ok(p) }
}

/// Starts the GPU side; `begin` does this the first time. Fails when the app
/// wasn't started from the Home Menu, Files or the Terminal.
pub fn init() -> Result<()> {
    if unsafe { sys::g3d_init() } { Ok(()) } else { Err(error("no GPU")) }
}

// ---- Camera ----

/// Where the eye is and what it looks at.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    /// Which way is up; zero means +Y.
    pub up: Vec3,
    /// Vertical field of view in degrees; 0 means 55.
    pub fov: f32,
    /// 0 means 0.1.
    pub near_clip: f32,
    /// 0 means 100.
    pub far_clip: f32,
    /// With the 3D slider up: the distance that sits on the screen's surface
    /// (nearer pops out). 0 means the distance to `target`.
    pub focus: f32,
}

impl Camera {
    pub fn looking_at(position: Vec3, target: Vec3) -> Camera {
        Camera { position, target, ..Default::default() }
    }
}

// ---- Textures ----

struct TexPtr(*mut sys::G3dTexture);

impl Drop for TexPtr {
    fn drop(&mut self) {
        unsafe { sys::g3d_texture_free(self.0) }
    }
}

/// An image on the GPU, for 2D and 3D. Cloning shares it; it is freed when the
/// last clone, and every mesh and sheet using it, are gone.
#[derive(Clone)]
pub struct Texture(Rc<TexPtr>);

impl Texture {
    fn wrap(p: *mut sys::G3dTexture, what: impl FnOnce() -> String) -> Result<Texture> {
        Ok(Texture::own(made(p, what)?))
    }
    pub(crate) fn own(p: *mut sys::G3dTexture) -> Texture {
        Texture(Rc::new(TexPtr(p)))
    }
    pub(crate) fn raw(&self) -> *mut sys::G3dTexture {
        self.0.0
    }
    /// A PNG, JPEG or BMP file, or a .g3t, for 3D: stretched to a power of
    /// two from 8 to 1024 and smoothed. (`g2d::texture` keeps pixels exact.)
    pub fn load(path: &str) -> Result<Texture> {
        let p = c_text(path);
        Texture::wrap(unsafe { sys::g3d_texture_load(p.as_ptr().cast()) }, || format!("cannot load {path}"))
    }
    /// From an image in memory; the pixels are copied.
    pub fn from_image(img: &Image) -> Result<Texture> {
        Texture::wrap(unsafe { sys::g3d_texture_from_image(img.raw()) }, || "cannot make a texture".into())
    }
    /// A texture to draw into with `begin_target` or `g2d::begin_target`:
    /// sides powers of two from 8 to 512, at most 65,536 pixels.
    pub fn target(width: i32, height: i32) -> Result<Texture> {
        Texture::wrap(unsafe { sys::g3d_target_new(width, height) }, || format!("cannot make a {width} x {height} target"))
    }
    /// Smoothed when magnified, or sharp pixels.
    pub fn set_smooth(&self, smooth: bool) {
        unsafe { sys::g3d_texture_smooth(self.raw(), smooth) }
    }
    /// Repeats past 0..1, or stretches the edge pixels.
    pub fn set_repeat(&self, repeat: bool) {
        unsafe { sys::g3d_texture_repeat(self.raw(), repeat) }
    }
    /// The size of the image it was made from.
    pub fn width(&self) -> i32 {
        unsafe { sys::g3d_texture_width(self.raw()) }
    }
    pub fn height(&self) -> i32 {
        unsafe { sys::g3d_texture_height(self.raw()) }
    }
}

// ---- Meshes ----

/// A corner of a triangle.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vertex {
    pub position: Vec3,
    /// (0, 0) is the texture's top left, (1, 1) its bottom right.
    pub u: f32,
    pub v: f32,
    /// Multiplied with the texture.
    pub color: Color,
    /// The way the surface faces, for lighting. A mesh whose normals are all
    /// zero is drawn unlit.
    pub normal: Vec3,
}

impl Vertex {
    pub fn new(position: Vec3, color: Color) -> Vertex {
        Vertex { position, u: 0.0, v: 0.0, color, normal: Vec3::ZERO }
    }
    pub fn uv(self, u: f32, v: f32) -> Vertex {
        Vertex { u, v, ..self }
    }
    pub fn normal(self, normal: Vec3) -> Vertex {
        Vertex { normal, ..self }
    }
}

/// How a mesh mixes with what is behind it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Blend {
    #[default]
    Opaque = 0,
    /// Solid, leaving out texels with alpha under 128: leaves, fences.
    Cutout,
    /// See-through by alpha; drawn after the solid meshes, far to near.
    Alpha,
    /// Added on top: glows, fire, sparks.
    Add,
}

/// Restyling shared by meshes and the parts of models.
macro_rules! mesh_style {
    () => {
        pub fn set_blend(&mut self, blend: Blend) {
            unsafe { sys::g3d_mesh_blend(self.ptr, blend as c_int) }
        }
        /// 0 (invisible) ..= 255; `Alpha` and `Add` meshes only.
        pub fn set_alpha(&mut self, alpha: u8) {
            unsafe { sys::g3d_mesh_alpha(self.ptr, alpha as c_int) }
        }
        /// Skips triangles facing away: half the work for closed shapes.
        pub fn set_cull(&mut self, cull: bool) {
            unsafe { sys::g3d_mesh_cull(self.ptr, cull) }
        }
        /// Lit by `light`, or drawn in its colours as they are.
        pub fn set_lighting(&mut self, lit: bool) {
            unsafe { sys::g3d_mesh_lighting(self.ptr, lit) }
        }
        pub fn triangles(&self) -> usize {
            unsafe { sys::g3d_mesh_triangles(self.ptr) as usize }
        }
    };
}

/// Triangles on the GPU. Freed when dropped.
pub struct Mesh {
    ptr: *mut sys::G3dMesh,
    texture: Option<Texture>,
}

impl Mesh {
    fn wrap(p: *mut sys::G3dMesh) -> Result<Mesh> {
        Ok(Mesh { ptr: made(p, || "cannot make the mesh".into())?, texture: None })
    }
    /// From triangles: `indices` lists three vertices a triangle, or is None
    /// for vertices that are already three a triangle; counterclockwise seen
    /// from the front. Up to 65,535 vertices.
    pub fn new(vertices: &[Vertex], indices: Option<&[u16]>) -> Result<Mesh> {
        let (ip, ni) = indices.map_or((null(), 0), |i| (i.as_ptr(), i.len() as c_int));
        Mesh::wrap(unsafe { sys::g3d_mesh_new(vertices.as_ptr(), vertices.len() as c_int, ip, ni) })
    }
    pub fn cube(size: f32, color: Color) -> Result<Mesh> {
        Mesh::wrap(unsafe { sys::g3d_mesh_cube(size, color.0) })
    }
    pub fn cuboid(width: f32, height: f32, depth: f32, color: Color) -> Result<Mesh> {
        Mesh::wrap(unsafe { sys::g3d_mesh_box(width, height, depth, color.0) })
    }
    /// Flat on the ground, facing up; the texture repeats `repeat` times.
    pub fn plane(width: f32, depth: f32, color: Color, repeat: f32) -> Result<Mesh> {
        Mesh::wrap(unsafe { sys::g3d_mesh_plane(width, depth, color.0, repeat) })
    }
    /// `segments` around, 8..=64 (0 means 24).
    pub fn sphere(radius: f32, segments: i32, color: Color) -> Result<Mesh> {
        Mesh::wrap(unsafe { sys::g3d_mesh_sphere(radius, segments, color.0) })
    }
    /// Rewrites vertices from `first` on. Not during a frame.
    pub fn update(&mut self, first: usize, vertices: &[Vertex]) -> Result<()> {
        if unsafe { sys::g3d_mesh_update(self.ptr, vertices.as_ptr(), first as c_int, vertices.len() as c_int) } {
            Ok(())
        } else {
            Err(error("cannot update the mesh"))
        }
    }
    /// The mesh keeps the texture for as long as it uses it.
    pub fn set_texture(&mut self, texture: Option<&Texture>) {
        unsafe { sys::g3d_mesh_texture(self.ptr, texture.map_or(null(), |t| t.raw())) }
        self.texture = texture.cloned();
    }
    mesh_style!();
}

impl Drop for Mesh {
    fn drop(&mut self) {
        unsafe { sys::g3d_mesh_free(self.ptr) }
    }
}

// ---- Light ----

/// The light from the next frame on: a direction towards it (as towards the
/// sun) and how bright the side facing away is, 0..=1.
pub fn light(towards_light: Vec3, ambient: f32) {
    unsafe { sys::g3d_light(towards_light, ambient) }
}

/// Coloured light and ambient.
pub fn light_color(light: Color, ambient: Color) {
    unsafe { sys::g3d_light_color(light.0, ambient.0) }
}

/// `color` lit for a surface facing `normal`, worked out on the CPU.
pub fn shade(color: Color, normal: Vec3) -> Color {
    Color(unsafe { sys::g3d_shade(color.0, normal) })
}

/// A debugging aid: 0 off, 1..=4 show steps of the GPU's lighting.
pub fn debug_view(view: i32) {
    unsafe { sys::g3d_debug_view(view) }
}

/// What is behind everything: a gradient, top to bottom.
pub fn background(top: Color, bottom: Color) {
    unsafe { sys::g3d_background(top.0, bottom.0) }
}

// ---- Models ----

/// A glTF 2.0 model (.glb, or .gltf with its files beside it) or a .g3d made
/// by the SDK's `g3dconv.py`, which loads much faster. Freed when dropped.
pub struct Model {
    ptr: *mut sys::G3dModel,
    textures: Vec<Option<Texture>>,
}

impl Model {
    fn wrap(p: *mut sys::G3dModel, what: impl FnOnce() -> String) -> Result<Model> {
        let ptr = made(p, what)?;
        let n = unsafe { sys::g3d_model_mesh_count(ptr) } as usize;
        Ok(Model { ptr, textures: (0..n).map(|_| None).collect() })
    }
    pub fn load(path: &str) -> Result<Model> {
        let p = c_text(path);
        Model::wrap(unsafe { sys::g3d_model_load(p.as_ptr().cast()) }, || format!("cannot load {path}"))
    }
    /// A .glb or .g3d already in memory, such as one in `include_bytes!`.
    pub fn from_bytes(data: &[u8]) -> Result<Model> {
        Model::wrap(unsafe { sys::g3d_model_load_memory(data.as_ptr().cast(), data.len()) }, || "cannot load the model".into())
    }
    /// Its parts: one mesh per material.
    pub fn part_count(&self) -> usize {
        self.textures.len()
    }
    pub fn part(&mut self, i: usize) -> Option<Part<'_>> {
        let keep = self.textures.get_mut(i)?;
        let ptr = unsafe { sys::g3d_model_mesh(self.ptr, i as c_int) };
        (!ptr.is_null()).then_some(Part { ptr, keep })
    }
    /// The box around every vertex, in the model's own space.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::ZERO, Vec3::ZERO);
        unsafe { sys::g3d_model_bounds(self.ptr, &mut lo, &mut hi) };
        (lo, hi)
    }
    pub fn triangles(&self) -> usize {
        unsafe { sys::g3d_model_triangles(self.ptr) as usize }
    }
    /// The model's nodes (objects, empties, bones).
    pub fn node_count(&self) -> usize {
        unsafe { sys::g3d_model_node_count(self.ptr) as usize }
    }
    pub fn node_name(&self, node: usize) -> String {
        from_c(unsafe { sys::g3d_model_node_name(self.ptr, node as c_int) })
    }
    /// A node by name, case ignored: empties named "Spawn" or "Coin.003"
    /// place things in a level made in Blender.
    pub fn find_node(&self, name: &str) -> Option<usize> {
        let n = c_text(name);
        usize::try_from(unsafe { sys::g3d_model_node_find(self.ptr, n.as_ptr().cast()) }).ok()
    }
    /// Where a node sits in the model at rest.
    pub fn node_matrix(&self, node: usize) -> Mat4 {
        unsafe { sys::g3d_model_node_matrix(self.ptr, node as c_int) }
    }
    /// Animation clips.
    pub fn clip_count(&self) -> usize {
        unsafe { sys::g3d_model_clip_count(self.ptr) as usize }
    }
    pub fn clip_name(&self, clip: usize) -> String {
        from_c(unsafe { sys::g3d_model_clip_name(self.ptr, clip as c_int) })
    }
    /// In seconds.
    pub fn clip_length(&self, clip: usize) -> f32 {
        unsafe { sys::g3d_model_clip_length(self.ptr, clip as c_int) }
    }
    /// The clip named `name`, or else the first whose name contains it
    /// ("walk" finds "Armature|Walk"); case ignored.
    pub fn find_clip(&self, name: &str) -> Option<usize> {
        let n = c_text(name);
        usize::try_from(unsafe { sys::g3d_model_clip_find(self.ptr, n.as_ptr().cast()) }).ok()
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { sys::g3d_model_free(self.ptr) }
    }
}

/// One part of a model, to restyle.
pub struct Part<'m> {
    ptr: *mut sys::G3dMesh,
    keep: &'m mut Option<Texture>,
}

impl Part<'_> {
    pub fn set_texture(&mut self, texture: Option<&Texture>) {
        unsafe { sys::g3d_mesh_texture(self.ptr, texture.map_or(null(), |t| t.raw())) }
        *self.keep = texture.cloned();
    }
    mesh_style!();
}

/// One posed copy of a model, playing its clips. Many can share a model.
pub struct Animator<'m> {
    ptr: *mut sys::G3dAnimator,
    _model: PhantomData<&'m Model>,
}

impl<'m> Animator<'m> {
    /// Starts at rest.
    pub fn new(model: &'m Model) -> Result<Animator<'m>> {
        Ok(Animator { ptr: made(unsafe { sys::g3d_animator_new(model.ptr) }, || "cannot make the animator".into())?, _model: PhantomData })
    }
    /// Plays `clip` from its start, fading from what played over
    /// `fade_seconds`. None goes back to the rest pose. Playing what's
    /// already playing changes nothing.
    pub fn play(&mut self, clip: Option<usize>, looping: bool, fade_seconds: f32) {
        unsafe { sys::g3d_animator_play(self.ptr, clip.map_or(-1, |c| c as c_int), looping, fade_seconds) }
    }
    /// 1 as made, 2 twice as fast, 0 paused.
    pub fn set_speed(&mut self, speed: f32) {
        unsafe { sys::g3d_animator_speed(self.ptr, speed) }
    }
    /// Moves time on (by `delta()`) and poses the model.
    pub fn update(&mut self, seconds: f32) {
        unsafe { sys::g3d_animator_update(self.ptr, seconds) }
    }
    pub fn clip(&self) -> Option<usize> {
        usize::try_from(unsafe { sys::g3d_animator_clip(self.ptr) }).ok()
    }
    pub fn time(&self) -> f32 {
        unsafe { sys::g3d_animator_time(self.ptr) }
    }
    /// A clip that doesn't loop has reached its end.
    pub fn done(&self) -> bool {
        unsafe { sys::g3d_animator_done(self.ptr) }
    }
    /// Where a node is now: to hold a sword in a hand, draw it with
    /// `transform * animator.node_matrix(hand)`.
    pub fn node_matrix(&self, node: usize) -> Mat4 {
        unsafe { sys::g3d_animator_node_matrix(self.ptr, node as c_int) }
    }
}

impl Drop for Animator<'_> {
    fn drop(&mut self) {
        unsafe { sys::g3d_animator_free(self.ptr) }
    }
}

// ---- Frames ----

/// A 3D frame. Meshes, models and textures drawn in it must outlive it. 2D
/// drawn in it (see [`Canvas`]) goes on top: a HUD. `end` draws it; dropping
/// it unended draws it too.
pub struct Frame<'a> {
    canvas: Canvas<'a>,
}

/// Starts a frame on the top screen seen through `cam`.
pub fn begin<'a>(cam: &Camera) -> Result<Frame<'a>> {
    init()?;
    unsafe { sys::g3d_begin(cam) };
    Ok(Frame { canvas: Canvas::new() })
}

/// Starts a frame drawn into `target` (`Texture::target`), never in stereo:
/// a mirror, a security camera, a map.
pub fn begin_target<'a>(target: &Texture, cam: &Camera) -> Result<Frame<'a>> {
    init()?;
    unsafe { sys::g3d_begin_target(target.raw(), cam) };
    Ok(Frame { canvas: Canvas::new() })
}

impl<'a> Frame<'a> {
    /// `transform` places the mesh in the world.
    pub fn draw(&mut self, mesh: &'a Mesh, transform: &Mat4) {
        unsafe { sys::g3d_draw(mesh.ptr, transform) }
    }
    /// Multiplied by `color` and `alpha` for this draw only: a flash, a fade.
    pub fn draw_tinted(&mut self, mesh: &'a Mesh, transform: &Mat4, color: Color, alpha: u8) {
        unsafe { sys::g3d_draw_tinted(mesh.ptr, transform, color.0, alpha as c_int) }
    }
    pub fn draw_model(&mut self, model: &'a Model, transform: &Mat4) {
        unsafe { sys::g3d_draw_model(model.ptr, transform) }
    }
    pub fn draw_animator(&mut self, animator: &'a Animator<'_>, transform: &Mat4) {
        unsafe { sys::g3d_draw_animator(animator.ptr, transform) }
    }
    /// Draws the frame for the next `app_loop()` to show.
    pub fn end(self) -> Result<()> {
        core::mem::forget(self);
        if unsafe { sys::g3d_end() } { Ok(()) } else { Err(error("the GPU could not draw the frame")) }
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
        unsafe { sys::g3d_end() };
    }
}

/// Where a point in the world lands on the top screen, in pixels, through the
/// last frame's camera; None when it is behind the camera.
pub fn project(world: Vec3) -> Option<(f32, f32)> {
    let (mut x, mut y) = (0.0, 0.0);
    unsafe { sys::g3d_project(world, &mut x, &mut y) }.then_some((x, y))
}

/// The last frame: draw calls, triangles, and the GPU's microseconds.
pub fn stats() -> (u32, u32, u32) {
    let (mut d, mut t, mut us) = (0, 0, 0);
    unsafe { sys::g3d_stats(&mut d, &mut t, &mut us) };
    (d as u32, t as u32, us as u32)
}

/// Of the last frame's draws, how many were skipped as out of view.
pub fn culled() -> u32 {
    unsafe { sys::g3d_culled() as u32 }
}

// ---- Stereoscopic 3D ----

/// How deep the 3D is with the slider at the top: 1 (default) is
/// comfortable, 0 turns it off for the app.
pub fn set_stereo(strength: f32) {
    unsafe { sys::g3d_stereo(strength) }
}
/// Whether the last frame drew a picture for each eye.
pub fn stereo_on() -> bool {
    unsafe { sys::g3d_stereo_on() }
}
/// 2 while the 3D is on, else 1.
pub fn eye_count() -> i32 {
    unsafe { sys::g3d_eye_count() }
}
/// Where `Screen::Top` drawing goes after a frame: eye 0 (left, and the only
/// one in 2D) or 1. To draw a HUD with `Screen`, draw it once for each eye.
pub fn select_eye(eye: i32) {
    unsafe { sys::g3d_select_eye(eye) }
}

// ---- Collision ----

/// A world of triangles to collide with. Triangles are copied in.
pub struct World(*mut sys::G3dWorld);

/// Where a ray hit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hit {
    /// 0..=1 along the ray.
    pub t: f32,
    pub point: Vec3,
    /// Of the triangle hit, facing back along the ray.
    pub normal: Vec3,
}

impl World {
    pub fn new() -> Result<World> {
        Ok(World(made(unsafe { sys::g3d_world_new() }, || "out of memory".into())?))
    }
    fn added(ok: bool) -> Result<()> {
        if ok { Ok(()) } else { Err(Error("out of memory".into())) }
    }
    pub fn add_mesh(&mut self, mesh: &Mesh, transform: &Mat4) -> Result<()> {
        World::added(unsafe { sys::g3d_world_add_mesh(self.0, mesh.ptr, transform) })
    }
    /// A model's animated parts go in their rest pose.
    pub fn add_model(&mut self, model: &Model, transform: &Mat4) -> Result<()> {
        World::added(unsafe { sys::g3d_world_add_model(self.0, model.ptr, transform) })
    }
    pub fn add_box(&mut self, min: Vec3, max: Vec3) -> Result<()> {
        World::added(unsafe { sys::g3d_world_add_box(self.0, min, max) })
    }
    pub fn triangles(&self) -> usize {
        unsafe { sys::g3d_world_triangles(self.0) as usize }
    }
    /// The first triangle on the line from `from` to `to`.
    pub fn ray(&self, from: Vec3, to: Vec3) -> Option<Hit> {
        let mut h = sys::G3dHit::default();
        unsafe { sys::g3d_world_ray(self.0, from, to, &mut h) }.then_some(Hit { t: h.t, point: h.point, normal: h.normal })
    }
    /// The height of the highest floor under `at`, at most `up` above and
    /// `down` below it.
    pub fn ground(&self, at: Vec3, up: f32, down: f32) -> Option<f32> {
        let mut y = 0.0;
        unsafe { sys::g3d_world_ground(self.0, at, up, down, &mut y) }.then_some(y)
    }
    /// Moves a sphere out of every triangle it overlaps; true if it touched.
    pub fn push_sphere(&self, centre: &mut Vec3, radius: f32) -> bool {
        unsafe { sys::g3d_world_push_sphere(self.0, centre, radius) }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        unsafe { sys::g3d_world_free(self.0) }
    }
}

/// A character: an upright capsule that walks, steps up ledges, slides along
/// walls, falls and lands. Zeros mean the defaults noted.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Body {
    /// The feet.
    pub position: Vec3,
    /// Units a second; set `velocity.y` to jump.
    pub velocity: Vec3,
    /// 0 means 0.3.
    pub radius: f32,
    /// 0 means 1.8.
    pub height: f32,
    /// The highest ledge walked up; 0 means 0.3.
    pub step: f32,
    /// 0 means 16 units a second a second.
    pub gravity: f32,
    pub on_ground: bool,
}

impl Body {
    pub fn at(position: Vec3) -> Body {
        Body { position, ..Default::default() }
    }
    /// Moves the body for `seconds`: towards the velocity `walk` (its y is
    /// ignored) at `accel` (about 10; 0 means at once), then with gravity.
    pub fn walk(&mut self, world: &World, walk: Vec3, accel: f32, seconds: f32) {
        unsafe { sys::g3d_body_move(self, world.0, walk, accel, seconds) }
    }
}

