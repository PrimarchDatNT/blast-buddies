//! Bosses as solid models, made in Blender (art-direction/blender) and drawn on the
//! graphics card: every point of one is held by the bones its body (`bosses`) moves, takes
//! the light, and the picture that comes of it goes on the board like any other.
//!
//! Where there is no WebGL, or the model has not come, `draw` says so and the body is
//! drawn from flat parts (`solid`) instead.
//!
//! The file (kit.py writes it, packed with gzip, the page unpacks it): "BBM1", how many
//! vertices, how many groups, up to which index each group goes, the vertices, the indices.

use std::cell::RefCell;

use bb_sim::Boss;
use js_sys::{Object, Reflect};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram, WebGlUniformLocation, WebGlVertexArrayObject};

use crate::rig::{V3, add, dot, len, mul, sub};
use crate::solid::{Rgb, flat};

/// The most bones a model has, as in body.vert.
pub const BONES: usize = 36;
/// Bytes of a vertex.
const STRIDE: usize = 28;

/// Where a bone takes what it holds: each row is a coordinate, from forward, sideways, up
/// and one.
pub type Bone = [[f64; 4]; 3];
/// A bone that holds nothing.
pub const NONE: Bone = [[0.0; 4]; 3];

/// A bone as it lies: its place and the ways of its three axes.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: V3,
    pub axes: [V3; 3],
}

impl Frame {
    /// From where the bone was modelled, its axes square and one long, to `self`.
    pub fn from(&self, was: &Frame) -> Bone {
        let turn = |v: V3| (0..3).fold([0.0; 3], |sum, i| add(sum, mul(self.axes[i], dot(v, was.axes[i]))));
        let [x, y, z] = [turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0])];
        let to = sub(self.at, turn(was.at));
        [0, 1, 2].map(|k| [x[k], y[k], z[k], to[k]])
    }
}

/// Where bone `b` takes `p`.
pub fn put(b: &Bone, p: V3) -> V3 {
    [0, 1, 2].map(|k| b[k][0] * p[0] + b[k][1] * p[1] + b[k][2] * p[2] + b[k][3])
}

/// How a boss is lit.
#[derive(Clone, Copy)]
pub struct Light {
    /// In its veins: at the hands, over the shoulders and at the end of the tail; and what
    /// they turn to in rage.
    pub veins: [Rgb; 3],
    pub fury: Rgb,
    /// What the floor throws back at it.
    pub floor: Rgb,
    /// How brightly (0..1) its veins glow, how angry it is, how far its lids are open.
    pub glow: f64,
    pub rage: f64,
    pub lids: f64,
    /// How wide the ink line round it is, in its own lengths.
    pub line: f64,
    /// In seconds.
    pub time: f64,
}

pub struct Mesh {
    verts: Vec<u8>,
    index: Vec<u8>,
    /// Up to which index each group of triangles goes.
    ends: Vec<i32>,
    /// What each bone holds: the middle of it, and how far it reaches from there.
    holds: Vec<(V3, f64)>,
}

impl Mesh {
    pub fn read(file: &[u8]) -> Option<Mesh> {
        let rest = file.strip_prefix(b"BBM1")?;
        let number = |k: usize| Some(u32::from_le_bytes(rest.get(k * 4..k * 4 + 4)?.try_into().ok()?) as usize);
        let (n, groups) = (number(0)?, number(1)?);
        if n > 1 << 16 || groups > 16 {
            return None;
        }
        let ends: Vec<i32> = (0..groups).map(|g| number(2 + g).map(|e| e as i32)).collect::<Option<_>>()?;
        let (verts, index) = rest.get(8 + 4 * groups..)?.split_at_checked(n * STRIDE)?;
        let whole = ends.is_sorted() && index.len() == *ends.last()? as usize * 2;
        let known = index.as_chunks().0.iter().all(|i| (u16::from_le_bytes(*i) as usize) < n);
        if !whole || !known {
            return None;
        }
        let mut mesh = Mesh { verts: verts.into(), index: index.into(), ends, holds: Vec::new() };
        for bone in 0..BONES {
            let held: Vec<V3> = (0..n).map(|k| mesh.vertex(k)).filter(|v| v.1.iter().any(|h| *h == (bone, h.1) && h.1 > 0.0)).map(|v| v.0).collect();
            let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
            for p in &held {
                for k in 0..3 {
                    (low[k], high[k]) = (low[k].min(p[k]), high[k].max(p[k]));
                }
            }
            let mid = if held.is_empty() { [0.0; 3] } else { mul(add(low, high), 0.5) };
            mesh.holds.push((mid, held.iter().map(|p| len(sub(*p, mid))).fold(0.0, f64::max)));
        }
        Some(mesh)
    }

    /// Where vertex `k` was modelled, and the bones that hold it, each by how much.
    fn vertex(&self, k: usize) -> (V3, [(usize, f64); 4]) {
        let v = &self.verts[k * STRIDE..(k + 1) * STRIDE];
        let at = [0, 2, 4].map(|o| f64::from(i16::from_le_bytes([v[o], v[o + 1]])) * 1e-4);
        (at, [0, 1, 2, 3].map(|i| (v[20 + i] as usize, f64::from(v[24 + i]) / 255.0)))
    }

    /// The part of the picture it can show in, as (left, top, right, bottom).
    fn shows(&self, bones: &[Bone; BONES]) -> [f64; 4] {
        let mut out = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for (b, &(mid, r)) in bones.iter().zip(&self.holds).filter(|(b, h)| h.1 > 0.0 && **b != NONE) {
            let (x, y) = flat(put(b, mid));
            let long = (0..3).map(|k| len([b[0][k], b[1][k], b[2][k]])).fold(0.0, f64::max);
            let r = r * long;
            out = [out[0].min(x - r), out[1].min(y - r), out[2].max(x + r), out[3].max(y + r)];
        }
        out
    }
}

/// A model on the graphics card.
struct Loaded {
    boss: Boss,
    points: WebGlVertexArrayObject,
    ends: Vec<i32>,
}

struct Stage {
    canvas: HtmlCanvasElement,
    gl: Gl,
    program: WebGlProgram,
    loaded: Vec<Loaded>,
}

thread_local! {
    static MODELS: RefCell<Vec<(Boss, Mesh)>> = const { RefCell::new(Vec::new()) };
    /// None before it is first asked for; Some(None) where there can be none.
    static STAGE: RefCell<Option<Option<Stage>>> = const { RefCell::new(None) };
}

/// Takes the model of `boss` from its file, and has the card get ready for it, which is not
/// to cost a frame of the round. False if it is none.
pub fn set(boss: Boss, file: &[u8]) -> bool {
    let Some(mesh) = Mesh::read(file) else { return false };
    STAGE.with_borrow_mut(|stage| {
        if let Some(s) = stage.get_or_insert_with(Stage::new) {
            s.loaded.retain(|l| l.boss != boss);
            if s.load(boss, &mesh).is_some() {
                // its bones all nowhere: nothing shows
                s.gl.draw_elements_with_i32(Gl::TRIANGLES, 3, Gl::UNSIGNED_SHORT, 0);
            }
        }
    });
    MODELS.with_borrow_mut(|all| {
        all.retain(|m| m.0 != boss);
        all.push((boss, mesh));
    });
    true
}

/// Draws `boss` with its bones as they lie, round the origin of `c`, one of its lengths one
/// long: of the groups of its model the `show`n ones, each so white. False if it cannot.
pub fn draw(c: &CanvasRenderingContext2d, boss: Boss, bones: &[Bone; BONES], light: &Light, show: &[(usize, f64)]) -> bool {
    MODELS.with_borrow(|all| {
        let Some((_, mesh)) = all.iter().find(|m| m.0 == boss) else { return false };
        STAGE.with_borrow_mut(|stage| {
            // a card that was taken away comes back with nothing on it
            if matches!(stage, Some(Some(s)) if s.gl.is_context_lost()) {
                *stage = None;
            }
            let Some(s) = stage.get_or_insert_with(Stage::new) else { return false };
            s.draw(c, boss, mesh, bones, light, show).is_some()
        })
    })
}

impl Stage {
    fn new() -> Option<Stage> {
        let canvas: HtmlCanvasElement = web_sys::window()?.document()?.create_element("canvas").ok()?.dyn_into().ok()?;
        // large enough for a boss on most screens: to grow costs a frame
        canvas.set_width(1024);
        canvas.set_height(1024);
        let how = Object::new();
        // without a card the page would work it out by itself, far too slow: flat parts then
        for name in ["antialias", "alpha", "depth", "premultipliedAlpha", "failIfMajorPerformanceCaveat"] {
            Reflect::set(&how, &name.into(), &true.into()).ok()?;
        }
        let gl: Gl = canvas.get_context_with_context_options("webgl2", &how).ok()??.dyn_into().ok()?;
        // some browsers give one all the same: what draws it says so by name
        if gl.get_extension("WEBGL_debug_renderer_info").is_ok_and(|e| e.is_some()) {
            const UNMASKED_RENDERER: u32 = 0x9246;
            let by = gl.get_parameter(UNMASKED_RENDERER).ok().and_then(|v| v.as_string()).unwrap_or_default();
            if ["SwiftShader", "llvmpipe", "softpipe", "Software", "Basic Render"].iter().any(|soft| by.contains(soft)) {
                return None;
            }
        }
        let program = gl.create_program()?;
        for (kind, text) in [(Gl::VERTEX_SHADER, include_str!("mesh/body.vert")), (Gl::FRAGMENT_SHADER, include_str!("mesh/body.frag"))] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(&shader, text);
            gl.compile_shader(&shader);
            gl.attach_shader(&program, &shader);
        }
        gl.link_program(&program);
        if !gl.get_program_parameter(&program, Gl::LINK_STATUS).is_truthy() {
            return None;
        }
        gl.use_program(Some(&program));
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::SCISSOR_TEST);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        Some(Stage { canvas, gl, program, loaded: Vec::new() })
    }

    fn at(&self, name: &str) -> Option<WebGlUniformLocation> {
        self.gl.get_uniform_location(&self.program, name)
    }

    /// The model on the card, put there the first time.
    fn load(&mut self, boss: Boss, mesh: &Mesh) -> Option<usize> {
        if let Some(k) = self.loaded.iter().position(|l| l.boss == boss) {
            return Some(k);
        }
        let gl = &self.gl;
        let points = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(&points));
        for (kind, bytes) in [(Gl::ARRAY_BUFFER, &mesh.verts), (Gl::ELEMENT_ARRAY_BUFFER, &mesh.index)] {
            gl.bind_buffer(kind, Some(&gl.create_buffer()?));
            gl.buffer_data_with_u8_array(kind, bytes, Gl::STATIC_DRAW);
        }
        // as in body.vert
        let fields = [(3, Gl::SHORT, false, 0), (2, Gl::UNSIGNED_BYTE, true, 6), (3, Gl::BYTE, true, 8), (1, Gl::UNSIGNED_BYTE, false, 11),
            (4, Gl::UNSIGNED_BYTE, true, 12), (4, Gl::UNSIGNED_BYTE, true, 16), (4, Gl::UNSIGNED_BYTE, false, 20), (4, Gl::UNSIGNED_BYTE, true, 24)];
        for (i, (n, kind, part, from)) in fields.into_iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_with_i32(i as u32, n, kind, part, STRIDE as i32, from);
        }
        self.loaded.push(Loaded { boss, points, ends: mesh.ends.clone() });
        Some(self.loaded.len() - 1)
    }

    fn draw(&mut self, c: &CanvasRenderingContext2d, boss: Boss, mesh: &Mesh, bones: &[Bone; BONES], light: &Light, show: &[(usize, f64)]) -> Option<()> {
        let which = self.load(boss, mesh)?;
        // pixel for pixel as it will lie on `c`, and no more of it than that shows
        let to = c.get_transform().ok()?;
        let (k, x0, y0) = (to.a(), to.e(), to.f());
        let on = c.canvas()?;
        let [l, t, r, b] = mesh.shows(bones);
        let (l, t) = ((x0 + l * k).floor().max(0.0) - 2.0, (y0 + t * k).floor().max(0.0) - 2.0);
        let (r, b) = ((x0 + r * k).ceil().min(f64::from(on.width())) + 2.0, (y0 + b * k).ceil().min(f64::from(on.height())) + 2.0);
        let (w, h) = (r - l, b - t);
        if w < 5.0 || h < 5.0 {
            return Some(());
        }
        if w > f64::from(self.canvas.width()) || h > f64::from(self.canvas.height()) {
            let grown = |now: u32, want: f64| now.max((want as u32).div_ceil(256) * 256);
            let (w, h) = (grown(self.canvas.width(), w), grown(self.canvas.height(), h));
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        let (gl, high) = (&self.gl, f64::from(self.canvas.height()));
        gl.viewport(0, (high - h) as i32, w as i32, h as i32);
        gl.scissor(0, (high - h) as i32, w as i32, h as i32);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.bind_vertex_array(Some(&self.loaded[which].points));

        let mut rows = [0.0f32; BONES * 12];
        for (to, from) in rows.iter_mut().zip(bones.iter().flatten().flatten()) {
            *to = *from as f32;
        }
        gl.uniform4fv_with_f32_array(self.at("bones[0]").as_ref(), &rows);
        gl.uniform4f(self.at("frame").as_ref(), (2.0 * k / w) as f32, (-2.0 * k / h) as f32, (2.0 * (x0 - l) / w - 1.0) as f32, (1.0 - 2.0 * (y0 - t) / h) as f32);
        let rgb = |c: Rgb| [c.0, c.1, c.2].map(|v| (v / 255.0) as f32);
        gl.uniform3fv_with_f32_array(self.at("lights[0]").as_ref(), light.veins.map(rgb).as_flattened());
        gl.uniform3fv_with_f32_array(self.at("rage_light").as_ref(), &rgb(light.fury));
        gl.uniform3fv_with_f32_array(self.at("floor_light").as_ref(), &rgb(light.floor));
        gl.uniform1f(self.at("time").as_ref(), light.time as f32);

        // the line round it is all of it a little larger and inside out, behind it
        gl.enable(Gl::CULL_FACE);
        for (side, ink) in [(Gl::FRONT, light.line.max(1.1 / k)), (Gl::BACK, 0.0)] {
            gl.cull_face(side);
            gl.uniform1f(self.at("ink").as_ref(), ink as f32);
            for &(group, white) in show {
                let ends = &self.loaded[which].ends;
                let from = if group == 0 { 0 } else { ends[group - 1] };
                gl.uniform4f(self.at("mood").as_ref(), light.glow as f32, light.rage as f32, white as f32, light.lids as f32);
                gl.draw_elements_with_i32(Gl::TRIANGLES, ends[group] - from, Gl::UNSIGNED_SHORT, from * 2);
            }
        }

        c.save();
        let _ = c.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        let done = c.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(&self.canvas, 0.0, 0.0, w, h, l, t, w, h);
        c.restore();
        done.ok()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// The model of the boss in `name`, as the page unpacks it.
    pub fn model(name: &str) -> Mesh {
        use std::io::Read;
        let path = format!("{}/../../web/assets/bosses/{name}.mesh", env!("CARGO_MANIFEST_DIR"));
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(&path).unwrap()).read_to_end(&mut file).unwrap();
        Mesh::read(&file).unwrap()
    }

    impl Mesh {
        pub fn len(&self) -> usize {
            self.verts.len() / STRIDE
        }

        /// Where vertex `k` is with its bones as they lie.
        pub fn moved(&self, k: usize, bones: &[Bone; BONES]) -> V3 {
            let (at, held) = self.vertex(k);
            held.iter().fold([0.0; 3], |sum, &(b, by)| add(sum, mul(put(&bones[b], at), by)))
        }

        pub fn modelled(&self, k: usize) -> V3 {
            self.vertex(k).0
        }

        /// If nothing but `bones` holds vertex `k`.
        pub fn held(&self, k: usize, bones: std::ops::Range<usize>) -> bool {
            self.vertex(k).1.iter().all(|h| h.1 == 0.0 || bones.contains(&h.0))
        }

        /// The corners of the triangles of group `g`.
        pub fn faces(&self, g: usize) -> impl Iterator<Item = [usize; 3]> + '_ {
            let from = if g == 0 { 0 } else { self.ends[g - 1] as usize };
            let of = |i: usize| u16::from_le_bytes([self.index[i * 2], self.index[i * 2 + 1]]) as usize;
            (from..self.ends[g] as usize).step_by(3).map(move |i| [of(i), of(i + 1), of(i + 2)])
        }
    }

    /// Every vertex is held, wholly, by bones there are; and a file cut short is none.
    #[test]
    fn a_model_is_held_by_its_bones() {
        let m = model("sandfin");
        for k in 0..m.len() {
            let (_, held) = m.vertex(k);
            assert!(held.iter().all(|h| h.0 < BONES) && (held.iter().map(|h| h.1).sum::<f64>() - 1.0).abs() < 1e-9, "vertex {k}: {held:?}");
        }
        assert!(Mesh::read(b"BBM1").is_none() && Mesh::read(b"<!doctype html>").is_none());
        let mut short = [b"BBM1".as_slice(), &1u32.to_le_bytes(), &1u32.to_le_bytes(), &3u32.to_le_bytes(), &[0; STRIDE], &[0; 6]].concat();
        assert!(Mesh::read(&short).is_some());
        short.pop();
        assert!(Mesh::read(&short).is_none(), "cut short");
        short.extend([9, 9]);
        assert!(Mesh::read(&short[..short.len() - 1]).is_none(), "points to a vertex there is not");
    }
}
