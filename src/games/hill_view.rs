//! The hill of the rolling rock in three dimensions. Everything goes into one list of triangles, from far to near,
//! so that it needs nothing special from the graphics card and looks the same everywhere.

use super::hill_art::{self as art, HAZE, Place, fbm, hash, noise, smooth};
use super::rules_hill::{Form, Hill, KINDS, Piece, WIDE, biome, height};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, Vec2, epaint::Vertex, pos2, vec2};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl V {
    pub fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    pub fn cross(self, o: V) -> V {
        V(self.1 * o.2 - self.2 * o.1, self.2 * o.0 - self.0 * o.2, self.0 * o.1 - self.1 * o.0)
    }
    pub fn unit(self) -> V {
        self * (1.0 / self.dot(self).sqrt().max(1e-9))
    }
}

/// Towards the sun, which stands behind at the left.
pub const SUN: V = V(-0.55, 0.63, -0.55);
pub type Rgb = [f32; 3];
pub fn light(n: V) -> Rgb {
    let (s, sky) = (n.dot(SUN).max(0.0), 0.62 + 0.38 * n.1);
    [0.30 * sky + 0.98 * s, 0.35 * sky + 0.90 * s, 0.44 * sky + 0.74 * s]
}
pub fn tint(a: Rgb, b: Rgb) -> Rgb {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
pub fn color(c: Rgb, a: f32) -> Color32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u8;
    Color32::from_rgba_premultiplied(b(c[0]), b(c[1]), b(c[2]), (a * 255.0 + 0.5) as u8)
}
/// How much of the haze lies before something.
pub fn haze(far: f32) -> f32 {
    1.0 - (-(far - 15.0).max(0.0) / 190.0).exp()
}

/// The way winds a little. Places are counted from its middle.
pub fn bend(at: f32) -> f32 {
    9.0 * (at / 73.0).sin() + 4.0 * (at / 31.0 + 1.0).sin() - 4.0 * 1f32.sin()
}
/// The ground also beside the way, where it rises and gets bumpy.
fn ground(x: f32, at: f32) -> f32 {
    let out = (x.abs() - WIDE - 1.2).max(0.0);
    if out == 0.0 {
        return height(x, at);
    }
    let bumps = fbm(x / 19.0 + 40.0, at / 19.0, 0, 3, 11) - 0.35;
    height(x, at) + bumps * (out / 7.0).min(1.0) * (4.0 + out * 0.16) + out * 0.05
}
/// What a biome looks like: its ground, what is worn into that, its grass, its dust, and the colour of its light.
pub struct Looks {
    pub base: [Place; 2],
    /// Two colours that take turns.
    pub own: [Rgb; 2],
    pub path: f32,
    pub dirt: Rgb,
    pub tufts: f32,
    pub grass: Rgb,
    pub dust: Rgb,
    pub sky: Rgb,
    /// How bright all that stands there is.
    pub shade: Rgb,
}
const GREEN: [Place; 2] = [art::GRASS, art::GRASS_FAR];
/// The rolling rock comes through the first six, the race has them all.
pub const LOOKS: [Looks; 12] = [
    Looks { base: GREEN, own: [[0.44, 0.52, 0.19], [0.70, 0.62, 0.29]], path: 1.0, dirt: [0.74, 0.6, 0.44], tufts: 1.0, grass: [0.77, 0.84, 0.51], dust: [0.8, 0.72, 0.6], sky: [1.0, 1.0, 1.0], shade: PLAIN },
    Looks { base: GREEN, own: [[0.66, 0.42, 0.16], [0.80, 0.60, 0.24]], path: 0.8, dirt: [0.62, 0.45, 0.32], tufts: 0.6, grass: [1.0, 0.76, 0.4], dust: [0.74, 0.6, 0.46], sky: [1.0, 0.92, 0.82], shade: PLAIN },
    Looks { base: art::SAND, own: [[0.93, 0.74, 0.48], [1.0, 0.84, 0.60]], path: 0.0, dirt: [0.0; 3], tufts: 0.06, grass: [1.0, 0.86, 0.5], dust: [0.94, 0.8, 0.58], sky: [1.0, 0.90, 0.74], shade: PLAIN },
    Looks { base: art::SNOW, own: [[1.22, 1.27, 1.34], [1.34, 1.36, 1.38]], path: 0.25, dirt: [0.66, 0.62, 0.6], tufts: 0.07, grass: [0.85, 0.85, 0.75], dust: [0.95, 0.97, 1.0], sky: [0.93, 0.96, 1.0], shade: PLAIN },
    Looks { base: GREEN, own: [[0.24, 0.44, 0.13], [0.38, 0.54, 0.18]], path: 0.8, dirt: [0.56, 0.38, 0.25], tufts: 1.5, grass: [0.5, 0.82, 0.36], dust: [0.62, 0.5, 0.38], sky: [0.88, 1.0, 0.90], shade: PLAIN },
    Looks { base: art::ASH, own: [[1.0, 0.94, 0.9], [1.15, 1.08, 1.05]], path: 0.0, dirt: [0.0; 3], tufts: 0.0, grass: [0.0; 3], dust: [0.4, 0.36, 0.35], sky: [0.70, 0.46, 0.40], shade: PLAIN },
    // Cherry blossom, savanna, night, red planet, swamp and beach.
    Looks { base: GREEN, own: [[0.50, 0.62, 0.27], [0.80, 0.68, 0.52]], path: 0.35, dirt: [0.86, 0.62, 0.62], tufts: 0.0, grass: [0.0; 3], dust: [0.92, 0.78, 0.8], sky: [1.08, 0.95, 1.02], shade: PLAIN },
    Looks { base: GREEN, own: [[0.84, 0.66, 0.28], [1.0, 0.80, 0.42]], path: 1.0, dirt: [0.84, 0.5, 0.3], tufts: 0.0, grass: [0.0; 3], dust: [0.86, 0.66, 0.44], sky: [1.1, 0.94, 0.72], shade: [1.05, 1.0, 0.9] },
    Looks { base: GREEN, own: [[0.10, 0.15, 0.16], [0.14, 0.18, 0.18]], path: 0.6, dirt: [0.15, 0.15, 0.19], tufts: 0.0, grass: [0.0; 3], dust: [0.28, 0.3, 0.38], sky: [0.15, 0.19, 0.34], shade: [0.3, 0.36, 0.52] },
    Looks { base: art::SAND, own: [[0.84, 0.36, 0.20], [1.0, 0.48, 0.28]], path: 0.0, dirt: [0.0; 3], tufts: 0.0, grass: [0.0; 3], dust: [0.86, 0.46, 0.3], sky: [1.0, 0.66, 0.5], shade: [1.0, 0.86, 0.78] },
    Looks { base: GREEN, own: [[0.24, 0.31, 0.15], [0.34, 0.34, 0.19]], path: 1.0, dirt: [0.27, 0.25, 0.19], tufts: 0.0, grass: [0.0; 3], dust: [0.42, 0.42, 0.34], sky: [0.62, 0.72, 0.62], shade: [0.74, 0.82, 0.72] },
    Looks { base: art::SAND, own: [[1.0, 0.82, 0.62], [1.1, 0.92, 0.72]], path: 0.0, dirt: [0.0; 3], tufts: 0.0, grass: [0.0; 3], dust: [0.96, 0.84, 0.68], sky: [1.2, 0.8, 0.64], shade: [1.08, 0.94, 0.82] },
];
pub fn between(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn mixed(at: f32, f: fn(&Looks) -> Rgb) -> Rgb {
    let (a, b, t) = biome(at);
    between(f(&LOOKS[a]), f(&LOOKS[b]), t)
}
/// Which biome something belongs to that grows there.
fn home(at: f32, own: f32) -> usize {
    let (a, b, t) = biome(at);
    if own < t { b } else { a }
}

fn place(x: f32, up: f32, at: f32) -> V {
    V(x + bend(at), ground(x, at) + up, at)
}

pub struct Eye {
    pub at: V,
    right: V,
    up: V,
    pub front: V,
    pub zoom: f32,
    mid: Pos2,
    /// How far it is behind the rock.
    back: f32,
}
impl Eye {
    pub fn new(h: &Hill, r: Rect, shake: Vec2) -> Eye {
        // The eye follows the large waves only, so that the small ones are seen.
        let mean = |from: f32, to: f32| (0..=8).map(|i| height(h.x, h.dist + from + (to - from) * i as f32 / 8.0)).sum::<f32>() / 9.0;
        // A large rock is seen from farther away.
        let r0 = h.radius;
        let far = 5.0 + r0 * 3.7;
        let back = h.dist - far;
        let y = mean(-far - 1.5, 4.0).max(height(h.x, back)).max(height(h.x, h.dist) - 1.0) + 2.4 + r0 * 1.8;
        let at = V(bend(back) + h.x * 0.95, y, back);
        let mut to = V(bend(h.dist + 11.0) + h.x * 0.9, mean(6.0, 30.0) + 1.7 + r0 * 1.2, h.dist + 11.0);
        let zoom = (r.width() * 1.3).min(r.height() * 0.95);
        let rock = V(bend(h.dist) + h.x, height(h.x, h.dist) + r0 * 0.4, h.dist) - at;
        let (mut front, mut right);
        loop {
            front = (to - at).unit();
            right = V(front.2, 0.0, -front.0).unit();
            // Right behind a hilltop it looks farther down, so that the rock stays in the picture.
            if -rock.dot(front.cross(right)) / rock.dot(front) * zoom < r.height() * 0.3 || to.1 < at.1 - 30.0 {
                break;
            }
            to.1 -= 0.25;
        }
        Eye { at, right, up: front.cross(right), front, zoom, mid: r.center() - vec2(0.0, r.height() * 0.02) + shake, back: far }
    }
    /// From one place to another.
    pub fn to(at: V, to: V, zoom: f32, mid: Pos2) -> Eye {
        let front = (to - at).unit();
        let right = V(front.2, 0.0, -front.0).unit();
        Eye { at, right, up: front.cross(right), front, zoom, mid, back: 1.0 }
    }
    /// The sky behind everything. `turn`: how many pixels of its picture a radian takes.
    pub fn sky(&self, paint: &Painter, r: Rect, picture: &TextureHandle, air: Rgb, turn: f32) {
        // It turns with the eye.
        let (yaw, tilt) = (self.front.0.atan2(self.front.2), self.front.1.asin());
        let uv = |p: Pos2| {
            let d = (p - self.mid) / self.zoom;
            pos2(((d.x.atan() + yaw) * turn + art::SKY[0] as f32 / 2.0) / art::SKY[0] as f32, ((d.y.atan() - tilt) * turn + art::SKY_LINE).clamp(1.0, art::SKY[1] as f32 - 2.0) / art::SKY[1] as f32)
        };
        let mut sky = Mesh::with_texture(picture.id());
        let (nx, ny) = (12, 10);
        for j in 0..=ny {
            for i in 0..=nx {
                let pos = r.min + r.size() * vec2(i as f32 / nx as f32, j as f32 / ny as f32);
                sky.vertices.push(Vertex { pos, uv: uv(pos), color: color(air, 1.0) });
            }
        }
        for j in 0..ny {
            for i in 0..nx {
                let a = j * (nx + 1) + i;
                sky.indices.extend([a, a + 1, a + nx + 2, a, a + nx + 2, a + nx + 1]);
            }
        }
        paint.add(Shape::mesh(sky));
    }
    pub fn far(&self, p: V) -> f32 {
        (p - self.at).dot(self.front)
    }
    /// Where a point is on the screen, and the pixels for a metre there.
    pub fn see(&self, p: V) -> Option<(Pos2, f32)> {
        let d = p - self.at;
        let z = d.dot(self.front);
        (z > 0.35).then(|| {
            let s = self.zoom / z;
            (self.mid + vec2(d.dot(self.right), -d.dot(self.up)) * s, s)
        })
    }
    /// The same for a place on the hill.
    pub fn spot(&self, x: f32, up: f32, at: f32) -> Option<(Pos2, f32)> {
        self.see(place(x, up, at))
    }
}

/// One uneven ball: its corners, which way each looks, and its triangles.
pub struct Ball {
    at: Vec<V>,
    out: Vec<V>,
    faces: Vec<[usize; 3]>,
}
fn bumpy(p: V, seed: u32) -> f32 {
    let n = |k: f32, s: u32| (noise(p.0 * k + 9.0, p.1 * k + p.2 * k * 0.7 + 5.0, 0, s) + noise(p.2 * k + 3.0, p.1 * k - p.0 * k * 0.6 + 8.0, 0, s + 1)) * 0.5;
    1.0 + (n(1.3, seed) - 0.5) * 0.62 + (n(3.1, seed + 2) - 0.5) * 0.24 + (n(7.0, seed + 4) - 0.5) * 0.09
}
impl Ball {
    pub fn new(fine: u32, seed: u32) -> Ball {
        let g = 1.618_034;
        let mut at: Vec<V> = [(-1.0, g, 0.0), (1.0, g, 0.0), (-1.0, -g, 0.0), (1.0, -g, 0.0), (0.0, -1.0, g), (0.0, 1.0, g), (0.0, -1.0, -g), (0.0, 1.0, -g), (g, 0.0, -1.0), (g, 0.0, 1.0), (-g, 0.0, -1.0), (-g, 0.0, 1.0)]
            .map(|(x, y, z)| V(x, y, z).unit())
            .to_vec();
        let mut faces: Vec<[usize; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
        for _ in 0..fine {
            let mut known = std::collections::HashMap::new();
            let mut next = vec![];
            for [a, b, c] in faces {
                let mut mid = |i: usize, j: usize| {
                    *known.entry((i.min(j), i.max(j))).or_insert_with(|| {
                        at.push((at[i] + at[j]).unit());
                        at.len() - 1
                    })
                };
                let (x, y, z) = (mid(a, b), mid(b, c), mid(c, a));
                next.extend([[a, x, z], [b, y, x], [c, z, y], [x, y, z]]);
            }
            faces = next;
        }
        at.iter_mut().for_each(|p| *p = *p * bumpy(*p, seed));
        let mut out = vec![V::default(); at.len()];
        for f in &faces {
            let n = (at[f[1]] - at[f[0]]).cross(at[f[2]] - at[f[0]]);
            f.iter().for_each(|i| out[*i] = out[*i] + n);
        }
        // Seen from outside, each has to look away from the middle.
        for (n, p) in out.iter_mut().zip(&at) {
            *n = if n.dot(*p) < 0.0 { *n * -1.0 } else { *n }.unit();
        }
        Ball { at, out, faces }
    }
}

/// Which way a thing is turned: where its three sides point.
#[derive(Clone, Copy)]
pub struct Turn(pub [V; 3]);
impl Turn {
    pub fn yaw(a: f32) -> Turn {
        let (s, c) = a.sin_cos();
        Turn([V(c, 0.0, -s), V(0.0, 1.0, 0.0), V(s, 0.0, c)])
    }
    pub fn of(&self, p: V) -> V {
        self.0[0] * p.0 + self.0[1] * p.1 + self.0[2] * p.2
    }
}

/// A flat side of something built: its corners in a row, and its picture.
#[derive(Clone)]
pub struct Side {
    pub at: [V; 4],
    look: Place,
    /// How often the picture is repeated, at most once in each direction.
    part: [f32; 2],
    pub own: Rgb,
}
pub fn side(at: [V; 4], look: Place, part: [f32; 2], own: Rgb) -> Side {
    Side { at, look, part, own }
}
pub const PLAIN: Rgb = [1.0; 3];
pub fn block(out: &mut Vec<Side>, a: V, b: V, look: Place, scale: f32, own: Rgb) {
    let p = |x: bool, y: bool, z: bool| V(if x { b.0 } else { a.0 }, if y { b.1 } else { a.1 }, if z { b.2 } else { a.2 });
    // Long walls take the picture several times.
    let n = ((b.0 - a.0).max(b.2 - a.2) * scale).ceil().max(1.0);
    if n > 1.0 {
        let (long, step) = ((b.0 - a.0) >= (b.2 - a.2), V((b.0 - a.0) / n, 0.0, (b.2 - a.2) / n));
        for i in 0..n as i32 {
            let i = i as f32;
            let (from, to) = if long { (V(a.0 + step.0 * i, a.1, a.2), V(a.0 + step.0 * (i + 1.0), b.1, b.2)) } else { (V(a.0, a.1, a.2 + step.2 * i), V(b.0, b.1, a.2 + step.2 * (i + 1.0))) };
            block(out, from, to, look, scale, own);
        }
        return;
    }
    let (w, h, d) = ((b.0 - a.0) * scale, (b.1 - a.1) * scale, (b.2 - a.2) * scale);
    let (t, f) = (true, false);
    out.push(side([p(f, t, f), p(t, t, f), p(t, f, f), p(f, f, f)], look, [w, h], own));
    out.push(side([p(t, t, t), p(f, t, t), p(f, f, t), p(t, f, t)], look, [w, h], own));
    out.push(side([p(f, t, t), p(f, t, f), p(f, f, f), p(f, f, t)], look, [d, h], own));
    out.push(side([p(t, t, f), p(t, t, t), p(t, f, t), p(t, f, f)], look, [d, h], own));
    out.push(side([p(f, t, t), p(t, t, t), p(t, t, f), p(f, t, f)], look, [w, d], own));
    out.push(side([p(f, f, f), p(t, f, f), p(t, f, t), p(f, f, t)], look, [w, d], own));
}

/// A round piece, `l` to both sides and as thick as `t`.
fn log(out: &mut Vec<Side>, l: f32, t: f32, look: Place, own: Rgb) {
    let p = |i: usize, x: f32| {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        V(x, a.cos() * t, a.sin() * t)
    };
    for i in 0..8 {
        out.push(side([p(i + 1, -l), p(i + 1, l), p(i, l), p(i, -l)], [look[0], look[1] + look[3] * i as f32 / 8.0, look[2], look[3]], [0.9, 0.125], own));
    }
    for (x, d) in [(-l, [0usize, 2, 4, 6]), (l, [6, 4, 2, 0])] {
        out.push(side(d.map(|i| p(i, x)), art::WHITE, [1.0, 1.0], if look == CACTUS { [0.62, 0.74, 0.42] } else { [0.72, 0.56, 0.38] }));
    }
}
/// The skin of a cactus.
const CACTUS: Place = [art::CACTUS[0][0] + 80.0, art::CACTUS[0][1] + 70.0, 40.0, 60.0];

/// A cloud of dust.
pub struct Bit {
    pub x: f32,
    pub up: f32,
    pub at: f32,
    pub go: [f32; 3],
    pub big: f32,
    pub age: f32,
}

enum Item<'a> {
    Thing(usize, f32, f32),
    Wild(f32, f32, f32),
    Tuft(f32, f32, f32),
    Bit(&'a Bit),
    Piece(&'a Piece),
    Rock,
}

pub struct Draw<'a> {
    pub eye: &'a Eye,
    pub mesh: Mesh,
    pub dist: f32,
}
pub fn inside(p: Place, u: f32, v: f32) -> Pos2 {
    pos2((p[0] + p[2] * u) / art::SIZE[0] as f32, (p[1] + p[3] * v) / art::SIZE[1] as f32)
}
impl Draw<'_> {
    pub fn quad(&mut self, at: [Pos2; 4], uv: [Pos2; 4], c: [Color32; 4]) {
        let n = self.mesh.vertices.len() as u32;
        self.mesh.vertices.extend((0..4).map(|i| Vertex { pos: at[i], uv: uv[i], color: c[i] }));
        self.mesh.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    /// A picture that always faces the eye. `lean` turns it around its foot.
    pub fn sprite(&mut self, foot: V, wide: f32, high: f32, look: Place, lean: f32, c: Color32) {
        let Some((p, s)) = self.eye.see(foot) else { return };
        let (w, h) = (wide * s / 2.0, high * s);
        if h < 0.7 || p.x + w + h < self.mesh_left() || p.x - w - h > self.mesh_right() {
            return;
        }
        let (sin, cos) = lean.sin_cos();
        let q = [(-w, -h), (w, -h), (w, 0.0), (-w, 0.0)].map(|(x, y)| p + vec2(x * cos - y * sin, x * sin + y * cos));
        // Half a pixel less, so that no neighbour shows.
        let (a, b) = (0.5 / look[2], 0.5 / look[3]);
        self.quad(q, [inside(look, a, b), inside(look, 1.0 - a, b), inside(look, 1.0 - a, 1.0 - b), inside(look, a, 1.0 - b)], [c; 4]);
    }
    fn mesh_left(&self) -> f32 {
        self.eye.mid.x * 2.0 - self.mesh_right()
    }
    fn mesh_right(&self) -> f32 {
        self.eye.mid.x + self.eye.zoom * 1.1
    }
    /// A soft shadow on the ground, pointing away from the sun.
    fn shadow(&mut self, x: f32, at: f32, wide: f32, high: f32, dark: f32) {
        let (long, n) = (high * 0.85 + wide, 4);
        let (dx, dz) = (0.707, 0.707);
        let row = |t: f32| {
            let (cx, cz) = (x + dx * (long * t - wide * 0.55), at + dz * (long * t - wide * 0.55));
            [(-dz * wide / 2.0, dx * wide / 2.0), (dz * wide / 2.0, -dx * wide / 2.0)].map(|(a, b)| self.eye.spot(cx + a, 0.04, cz + b).map(|p| p.0))
        };
        let rows: Vec<_> = (0..=n).map(|i| row(i as f32 / n as f32)).collect();
        for i in 0..n {
            if let ([Some(a), Some(b)], [Some(c), Some(d)]) = (rows[i], rows[i + 1]) {
                let (v, w) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                self.quad([a, b, d, c], [inside(art::BLOB, 0.0, v), inside(art::BLOB, 1.0, v), inside(art::BLOB, 1.0, w), inside(art::BLOB, 0.0, w)], [color([0.0; 3], dark); 4]);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn ball(&mut self, b: &Ball, mid: V, size: V, turn: Turn, look: Place, own: Rgb, a: f32) {
        let eye = self.eye;
        let spots: Vec<_> = b.at.iter().map(|p| eye.see(mid + turn.of(V(p.0 * size.0, p.1 * size.1, p.2 * size.2))).map(|p| p.0)).collect();
        for f in &b.faces {
            let [Some(p), Some(q), Some(r)] = f.map(|i| spots[i]) else { continue };
            let (d, e) = (q - p, r - p);
            // Only the front.
            if (d.x * e.y - d.y * e.x) * if flipped(b, f) { -1.0 } else { 1.0 } <= 0.0 {
                continue;
            }
            let n = b.out[f[0]] + b.out[f[1]] + b.out[f[2]];
            // On the large rock, the pictures from the three sides run into each other.
            if b.faces.len() > 3000 {
                for axis in 0..3 {
                    let part = f.map(|i| {
                        let n = b.out[i];
                        let w = [n.0, n.1, n.2].map(|v| v.abs().powi(4));
                        w[axis] / w[..=axis].iter().sum::<f32>().max(1e-6)
                    });
                    if axis > 0 && part.iter().all(|a| *a < 0.02) {
                        continue;
                    }
                    let first = self.mesh.vertices.len() as u32;
                    for ((i, pos), part) in f.iter().zip([p, q, r]).zip(part) {
                        let o = b.at[*i];
                        let (u, w) = [(o.1, o.2), (o.0, o.2), (o.0, o.1)][axis];
                        let shade = 0.66 + 0.34 * smooth(-0.9, 0.35, turn.of(o).1);
                        let c = tint(own, light(turn.of(b.out[*i]))).map(|k| k * shade);
                        self.mesh.vertices.push(Vertex { pos, uv: inside(look, (u * 0.38 + 0.5).clamp(0.0, 1.0), (w * 0.38 + 0.5).clamp(0.0, 1.0)), color: color(c, if axis == 0 { a } else { a * part }) });
                    }
                    self.mesh.indices.extend([first, first + 1, first + 2]);
                }
                continue;
            }
            let first = self.mesh.vertices.len() as u32;
            for (i, pos) in f.iter().zip([p, q, r]) {
                let (o, v) = (b.at[*i], b.out[*i]);
                // The picture is laid on from the side that the triangle looks to.
                let (u, w) = if n.0.abs() > n.1.abs() && n.0.abs() > n.2.abs() { (o.1, o.2) } else if n.1.abs() > n.2.abs() { (o.0, o.2) } else { (o.0, o.1) };
                let world = turn.of(v);
                // Darker below, where the ground is close.
                let shade = 0.66 + 0.34 * smooth(-0.9, 0.35, turn.of(o).1);
                let c = tint(own, light(world)).map(|k| k * shade);
                self.mesh.vertices.push(Vertex { pos, uv: inside(look, (u * 0.38 + 0.5).clamp(0.0, 1.0), (w * 0.38 + 0.5).clamp(0.0, 1.0)), color: color(c, a) });
            }
            self.mesh.indices.extend([first, first + 1, first + 2]);
        }
    }
    /// `stands`: it is darker at its foot.
    pub fn built(&mut self, sides: &[Side], foot: V, turn: Turn, stands: bool, a: f32) {
        let mut all: Vec<_> = sides
            .iter()
            .filter_map(|s| {
                let w = s.at.map(|p| foot + turn.of(p));
                let n = (w[1] - w[0]).cross(w[3] - w[0]).unit();
                let mid = (w[0] + w[1] + w[2] + w[3]) * 0.25;
                (n.dot(self.eye.at - mid) > 0.0).then(|| (self.eye.far(mid), s, w, n))
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, s, w, n) in all {
            let [Some(p), Some(q), Some(r), Some(t)] = w.map(|p| self.eye.see(p).map(|p| p.0)) else { continue };
            let c = tint(s.own, light(n));
            let low = w.iter().map(|p| p.1).fold(f32::MAX, f32::min);
            // Darker near the ground.
            let c4 = w.map(|p| color(c.map(|k| k * if stands && low - foot.1 < 0.3 && p.1 - foot.1 < 0.3 { 0.62 } else { 1.0 }), a));
            let (u, v) = (s.part[0].min(1.0), s.part[1].min(1.0));
            self.quad([p, q, r, t], [inside(s.look, 0.0, 0.0), inside(s.look, u, 0.0), inside(s.look, u, v), inside(s.look, 0.0, v)], c4);
        }
    }
}
/// Whether the corners of a triangle run the other way round.
fn flipped(b: &Ball, f: &[usize; 3]) -> bool {
    (b.at[f[1]] - b.at[f[0]]).cross(b.at[f[2]] - b.at[f[0]]).dot(b.at[f[0]]) < 0.0
}

/// A plant that grows in a biome: its picture, how wide it is for its height, and that. `k` and `own` are its own numbers.
pub fn wild(here: usize, k: f32, high: f32, own: f32) -> ([Place; 2], f32, f32) {
    match here {
        2 => (art::CACTUS, 0.667, high * 0.5),
        3 => (art::SNOW_PINE, 0.5, high),
        5 => (art::DEAD, 0.6, high * 0.8),
        6 if k < 0.72 => (art::CHERRY, 0.8, high * 0.95),
        7 if k < 0.62 => (art::ACACIA, 1.333, high * 0.85),
        7 => (art::BUSH[1], 1.3, 1.0 + own),
        9 => (art::DEAD, 0.6, high * 0.5),
        10 if k < 0.5 => (art::DEAD, 0.6, high),
        10 if k < 0.85 => (art::LEAFY, 0.8, high * 1.1),
        11 => (art::PALM, 0.625, high * 1.1),
        1 if k < 0.75 => (art::AUTUMN, 0.8, high * 0.9),
        4 if k < 0.55 => (art::PALM, 0.625, high * 1.05),
        4 if k < 0.85 => (art::LEAFY, 0.8, high),
        _ if k < 0.42 => (art::PINE[0], 0.5, high),
        _ if k < 0.74 => (art::PINE[1], 0.5, high),
        _ if k < 0.88 => (art::LEAFY, 0.8, high * 0.85),
        _ => (art::BUSH[(k > 0.94) as usize], 1.3, 1.0 + own),
    }
}
/// The picture of a plant for so many pixels of height.
pub fn sized(look: [Place; 2], high: f32) -> Place {
    if high < look[0][3] * 0.36 { look[1] } else { look[0] }
}
/// Darker at the rim, as in a photo.
pub fn rim(paint: &Painter, r: Rect) {
    let mut rim = Mesh::default();
    let (c, edge) = (Color32::TRANSPARENT, Color32::from_black_alpha(60));
    for (a, b, c0, c1) in [(r.left_top(), r.right_top() + vec2(0.0, r.height() * 0.16), edge, c), (r.left_bottom() - vec2(0.0, r.height() * 0.2), r.right_bottom(), c, edge)] {
        let n = rim.vertices.len() as u32;
        for (x, y, c) in [(a.x, a.y, c0), (b.x, a.y, c0), (b.x, b.y, c1), (a.x, b.y, c1)] {
            rim.colored_vertex(pos2(x, y), c);
        }
        rim.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    paint.add(Shape::mesh(rim));
}

pub struct View {
    pictures: [TextureHandle; 2],
    rock: Ball,
    stones: [Ball; 3],
    /// Simple ones, for the many pieces.
    small: [Ball; 2],
    hut: Vec<Side>,
    tower: Vec<Side>,
    fence: Vec<Side>,
    hay: Vec<Side>,
    pyramid: Vec<Side>,
    castle: Vec<Side>,
}

/// How far the ground is drawn.
const SIGHT: f32 = 175.0;
/// How much of the ground is worn off: in patches where the rocks roll.
fn worn(x: f32, at: f32) -> f32 {
    let n = noise(x / 5.5, at / 12.0, 0, 410) * 0.7 + noise(x / 1.6, at / 2.6, 0, 411) * 0.3;
    smooth(WIDE + 1.0, WIDE - 2.0, x.abs() + (n - 0.5) * 3.2) * smooth(0.4, 0.66, n) * 0.95
}
/// Ground beside the way, from its middle. Each piece lies inside one tile of six metres.
const ACROSS: [f32; 17] = [0.0, 1.5, 3.0, 4.5, 6.0, 7.5, 9.0, 12.0, 15.0, 18.0, 21.0, 24.0, 30.0, 42.0, 60.0, 84.0, 120.0];

impl View {
    pub fn new(ctx: &eframe::egui::Context) -> View {
        let (mut hut, mut tower, mut fence, mut hay) = (vec![], vec![], vec![], vec![]);
        block(&mut hut, V(-1.25, -0.4, -1.0), V(1.25, 1.55, 1.0), art::WOOD, 0.4, [1.15, 1.1, 1.0]);
        let (e, t) = (1.5, 2.8);
        hut.push(side([V(-1.25, 1.55, -1.0), V(0.0, t - 0.15, -1.0), V(0.0, t - 0.15, -1.0), V(1.25, 1.55, -1.0)], art::WOOD, [1.0, 0.5], [1.05, 1.0, 0.92]));
        hut.push(side([V(0.0, t, 1.3), V(0.0, t, -1.3), V(-e, 1.35, -1.3), V(-e, 1.35, 1.3)], art::ROOF, [1.0, 0.8], PLAIN));
        hut.push(side([V(0.0, t, -1.3), V(0.0, t, 1.3), V(e, 1.35, 1.3), V(e, 1.35, -1.3)], art::ROOF, [1.0, 0.8], PLAIN));
        for (x0, x1, y0, y1, c) in [(-0.95, -0.25, 0.0, 1.2, [0.42, 0.34, 0.28]), (0.25, 0.9, 0.62, 1.18, [1.3, 1.25, 1.15]), (0.31, 0.84, 0.68, 1.12, [0.16, 0.2, 0.26])] {
            let z = if c[0] < 0.2 { -1.04 } else { -1.02 };
            hut.push(side([V(x0, y1, z), V(x1, y1, z), V(x1, y0, z), V(x0, y0, z)], art::WOOD, [0.24, 0.5], c));
        }
        let n = 14;
        let ring = |i: usize, r: f32, y: f32| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            V(a.sin() * r, y, -a.cos() * r)
        };
        for i in 0..n {
            for (r0, r1, y0, y1) in [(1.2, 1.08, -0.4, 2.0), (1.08, 0.98, 2.0, 4.0), (0.98, 1.2, 4.0, 4.3), (1.2, 1.2, 4.3, 4.6)] {
                let u = (i % 4) as f32;
                let mut s = side([ring(i, r1, y1), ring(i + 1, r1, y1), ring(i + 1, r0, y0), ring(i, r0, y0)], art::BRICK, [0.25, (y1 - y0) * 0.5], [1.06, 1.02, 0.96]);
                s.look = [art::BRICK[0] + u * 64.0, art::BRICK[1], 64.0 * 4.0, 256.0];
                s.part[0] = 0.25;
                tower.push(s);
            }
            if i % 2 == 0 {
                let (a, b, c, d) = (ring(i, 1.2, 4.6), ring(i + 1, 1.2, 4.6), ring(i + 1, 0.95, 4.6), ring(i, 0.95, 4.6));
                let up = V(0.0, 0.45, 0.0);
                for q in [[a + up, b + up, b, a], [c + up, d + up, d, c], [b + up, c + up, c, b], [d + up, a + up, a, d], [d + up, c + up, b + up, a + up]] {
                    tower.push(side(q, art::BRICK, [0.25, 0.2], [1.06, 1.02, 0.96]));
                }
            }
        }
        for (y, w) in [(1.2, 0.16), (2.9, 0.13)] {
            tower.push(side([V(-w, y + 0.6, -1.17), V(w, y + 0.6, -1.17), V(w, y, -1.2), V(-w, y, -1.2)], art::WHITE, [1.0, 1.0], [0.1, 0.1, 0.12]));
        }
        for y in [0.3, 0.64] {
            block(&mut fence, V(-1.25, y, -0.03), V(1.25, y + 0.14, 0.04), art::WOOD, 0.4, [1.1, 1.05, 1.0]);
        }
        for x in [-1.1f32, 0.0, 1.1] {
            block(&mut fence, V(x - 0.08, -0.3, -0.12), V(x + 0.08, 0.95, 0.04), art::WOOD, 0.5, [0.95, 0.92, 0.88]);
        }
        let m = 18;
        for i in 0..m {
            let p = |i: usize, z: f32| {
                let a = i as f32 / m as f32 * std::f32::consts::TAU;
                V(a.sin() * 0.62, 0.56 + a.cos() * 0.62, z)
            };
            hay.push(side([p(i, 0.55), p(i + 1, 0.55), p(i + 1, -0.55), p(i, -0.55)], [art::STRAW[0], art::STRAW[1] + (i % 9) as f32 * 26.0, 256.0, 256.0], [0.5, 0.1], [1.05, 1.0, 0.95]));
        }
        hay.push(side([V(-0.66, 1.22, -0.55), V(0.66, 1.22, -0.55), V(0.66, -0.1, -0.55), V(-0.66, -0.1, -0.55)], art::HAY_END, [1.0, 1.0], [1.1, 1.05, 1.0]));
        let (mut pyramid, mut castle) = (vec![], vec![]);
        for i in 0..6 {
            let (w, y) = (4.0 - i as f32 * 0.66, i as f32 * 0.84);
            block(&mut pyramid, V(-w, if i == 0 { -1.2 } else { y }, -w), V(w, y + 0.84, w), art::BRICK, 0.3, [1.2, 1.0, 0.7]);
        }
        let stone = [1.02, 1.0, 0.98];
        block(&mut castle, V(-3.9, -1.2, -3.0), V(3.9, 3.0, 3.0), art::BRICK, 0.33, stone);
        block(&mut castle, V(-1.7, 3.0, -1.4), V(1.7, 5.4, 1.6), art::BRICK, 0.33, stone);
        for i in 0..7 {
            let x = -3.3 + i as f32 * 1.1;
            block(&mut castle, V(x - 0.3, 3.0, -3.0), V(x + 0.3, 3.5, -2.6), art::BRICK, 0.33, stone);
        }
        for (x, z) in [(-3.9, 2.8), (3.9, 2.8), (-3.9, -2.8), (3.9, -2.8)] {
            block(&mut castle, V(x - 0.95, -1.2, z - 0.95), V(x + 0.95, 4.9, z + 0.95), art::BRICK, 0.33, stone);
            let (top, e, y) = (V(x, 6.9, z), 1.15, 4.9);
            let c = [V(x - e, y, z - e), V(x + e, y, z - e), V(x + e, y, z + e), V(x - e, y, z + e)];
            for i in 0..4 {
                castle.push(side([top, top, c[(i + 1) % 4], c[i]], art::ROOF, [0.6, 0.9], PLAIN));
            }
        }
        castle.push(side([V(-0.9, 2.1, -3.03), V(0.9, 2.1, -3.03), V(0.9, -0.3, -3.03), V(-0.9, -0.3, -3.03)], art::WOOD, [0.7, 0.9], [0.6, 0.52, 0.46]));
        View { pictures: art::load(ctx), rock: Ball::new(4, 21), stones: [Ball::new(3, 31), Ball::new(3, 47), Ball::new(3, 58)], small: [Ball::new(1, 61), Ball::new(1, 75)], hut, tower, fence, hay, pyramid, castle }
    }

    pub fn show(&self, paint: &Painter, r: Rect, eye: &Eye, h: &Hill, bits: &[Bit], left: f32) {
        let air = mixed(h.dist, |l| l.sky);
        let fogs = tint(HAZE, air);
        eye.sky(paint, r, &self.pictures[1], air, art::SKY_TURN);

        // All that stands on the hill, the farthest first.
        let mut items: Vec<(f32, Item)> = vec![(h.dist - h.radius * 0.5, Item::Rock)];
        items.extend(h.things.iter().filter(|t| !t.gone).map(|t| (t.at - (KINDS[t.kind].half * 0.9 - 1.0).max(0.0), Item::Thing(t.kind, t.x, t.at))));
        items.extend(h.pieces.iter().filter(|p| p.at < h.dist + SIGHT - 8.0).map(|p| (p.at - 0.8, Item::Piece(p))));
        // A little later than their place, so that no ground covers them.
        items.extend(bits.iter().map(|b| (b.at - 1.5, Item::Bit(b))));
        for i in ((h.dist - eye.back * 0.5) / 4.0) as i32..((h.dist + SIGHT - 8.0) / 4.0) as i32 {
            for k in 0..6 {
                let (a, b) = (hash(i, k, 300), hash(i, k, 301));
                let out = WIDE + 2.6 + a.powf(1.6) * 50.0;
                if hash(i, k, 302) < 0.62 {
                    let at = i as f32 * 4.0 + b * 4.0;
                    items.push((at, Item::Wild(if k % 2 == 0 { out } else { -out }, at, hash(i, k, 303))));
                }
            }
        }
        for i in ((h.dist - eye.back * 0.65) * 2.0) as i32..((h.dist + 42.0) * 2.0) as i32 {
            for k in 0..14 {
                let (a, b) = (hash(i, k, 310), hash(i, k, 311));
                let (x, at) = ((a * 2.0 - 1.0) * WIDE * 1.35, (i as f32 + b) * 0.5);
                let many = LOOKS[home(at, a)].tufts;
                // More of it where the grass is not worn off.
                if hash(i, k, 313) > many * (0.65 - 0.5 * worn(x, at)) {
                    continue;
                }
                items.push((at, Item::Tuft(x, at, hash(i, k, 312))));
            }
        }
        items.sort_by(|a, b| b.0.total_cmp(&a.0));

        // Rows of ground, always at the same places, and closer together near the eye.
        let fine = if eye.back < 11.0 { 0.5 } else { 1.0 };
        let start = (h.dist - eye.back + 1.2).floor();
        let edge = |d: f32| ((h.dist + d) / 6.0).ceil() * 6.0;
        let (one, two) = (edge(16.0), edge(60.0));
        let mut rows = vec![];
        let mut d = start;
        while d < h.dist + SIGHT {
            rows.push(d);
            d += if d < one { fine } else if d < two { 2.0 } else { 6.0 };
        }
        let mut xs: Vec<f32> = ACROSS.iter().skip(1).rev().map(|x| -x).collect();
        xs.extend(ACROSS);
        struct Node {
            at: Option<Pos2>,
            /// How dry and how worn the ground is, its light, and how far it belongs to the next biome.
            dry: f32,
            path: f32,
            light: Rgb,
            next: f32,
            fog: f32,
        }
        let grid: Vec<Vec<Node>> = rows
            .iter()
            .map(|&d| {
                let far = d - eye.at.2;
                let fog = haze(far);
                let t = biome(d).2;
                xs.iter()
                    .map(|&x| {
                        let p = place(x, 0.0, d);
                        let n = V(ground(x - 0.7, d) - ground(x + 0.7, d), 1.4, ground(x, d - 0.7) - ground(x, d + 0.7)).unit();
                        let next = if t > 0.0 && t < 1.0 { smooth(0.1, 0.9, t + (fbm(x / 9.0, d / 9.0, 0, 3, 420) - 0.5) * 1.1 * (1.0 - (t * 2.0 - 1.0).abs())) } else { t };
                        Node { at: eye.see(p).map(|p| p.0), dry: fbm(x / 11.0, d / 11.0, 0, 3, 400), path: worn(x, d), light: light(n), next, fog }
                    })
                    .collect()
            })
            .collect();

        let mut draw = Draw { eye, mesh: Mesh::with_texture(self.pictures[0].id()), dist: h.dist };
        let mut next = items.into_iter().peekable();
        for j in (0..rows.len() - 1).rev() {
            let (a, b) = (rows[j], rows[j + 1]);
            let plain = b > two;
            let near = b <= one;
            for i in 0..xs.len() - 1 {
                let n = [&grid[j + 1][i], &grid[j + 1][i + 1], &grid[j][i + 1], &grid[j][i]];
                let [Some(p), Some(q), Some(s), Some(t)] = n.map(|n| n.at) else { continue };
                if (p.x < r.left() && q.x < r.left() && s.x < r.left() && t.x < r.left()) || (p.x > r.right() && q.x > r.right() && s.x > r.right() && t.x > r.right()) || (p.y > r.bottom() && q.y > r.bottom() && s.y > r.bottom() && t.y > r.bottom()) {
                    continue;
                }
                let base = if plain { 1.0 } else { art::MEAN };
                // `a`: how solid this layer is at each corner.
                let paints = |own: [Rgb; 2], a: fn(&Node) -> f32, k: f32| n.map(|n| {
                    let c = tint(between(own[0], own[1], n.dry), n.light);
                    color([0, 1, 2].map(|k| (c[k] * if plain { art::MEAN } else { 1.0 }) * (1.0 - n.fog) + fogs[k] * n.fog / base), (a(n) * k).min(1.0))
                });
                // Far and wide pieces take the whole tile, whatever their size.
                let along = |d: f32| (d - (a / 6.0).floor() * 6.0) / 6.0;
                let left = (xs[i] / 6.0).floor() * 6.0;
                let wide = (xs[i + 1] - left).max(6.0);
                let uv = |place: Place| {
                    let (u, v, w, x) = ((xs[i] - left) / wide, (xs[i + 1] - left) / wide, 1.0 - along(b).min(1.0), 1.0 - along(a));
                    [inside(place, u, w), inside(place, v, w), inside(place, v, x), inside(place, u, x)]
                };
                let white = [inside(art::WHITE, 0.5, 0.5); 4];
                let pick = |l: [Place; 2]| if plain { white } else { uv(l[!near as usize]) };
                let (here, then, _) = biome(a);
                let l = &LOOKS[here];
                // Cooled lava is much darker than the other grounds.
                let dark = |l: &Looks| if plain && l.base == art::ASH { l.own.map(|c| c.map(|v| v * 0.42)) } else { l.own };
                draw.quad([p, q, s, t], pick(l.base), paints(dark(l), |_| 1.0, 1.0));
                let dirt = [art::DIRT, art::DIRT_FAR];
                if l.path > 0.0 && n.iter().any(|n| n.path > 0.01) {
                    draw.quad([p, q, s, t], pick(dirt), paints([l.dirt; 2], |n| n.path, l.path));
                }
                if n.iter().any(|n| n.next > 0.0) {
                    let l = &LOOKS[then];
                    draw.quad([p, q, s, t], pick(l.base), paints(dark(l), |n| n.next, 1.0));
                    if l.path > 0.0 {
                        draw.quad([p, q, s, t], pick(dirt), paints([l.dirt; 2], |n| n.path * n.next, l.path));
                    }
                }
            }
            while next.peek().is_some_and(|i| i.0 - 1.0 >= a || j == 0) {
                if let Some((_, item)) = next.next() {
                    self.item(&mut draw, item, h, left);
                }
            }
        }
        paint.add(Shape::mesh(draw.mesh));
        rim(paint, r);
    }

    fn item(&self, draw: &mut Draw, item: Item, h: &Hill, left: f32) {
        let back = draw.eye.back;
        // Far things come out of the haze, and what was passed does not hide the rock.
        let mist = |at: f32| (1.0 - haze(at - draw.dist + back) * 0.85).min(((draw.dist + SIGHT - at) / 30.0).clamp(0.0, 1.0));
        let solid = |at: f32| mist(at).min(((at - draw.dist + back * 0.52) / (back * 0.34)).clamp(0.0, 1.0));
        match item {
            Item::Thing(kind, x, at) => {
                let (k, a) = (&KINDS[kind], solid(at));
                let foot = place(x, 0.0, at);
                let own = hash(at as i32, 1, 320);
                let grey = if home(at, own) == 5 { [0.5, 0.46, 0.45] } else if home(at, own) == 2 { [1.0, 0.82, 0.6] } else { [0.95, 0.92, 0.88] };
                match kind {
                    0 | 4 | 8 | 10 | 14 => {
                        draw.shadow(x, at, k.half * 1.9, k.high, 0.5 * a);
                        self.plant(draw, kind, x, at, a);
                    }
                    1 | 5 | 11 => {
                        let w = k.half;
                        draw.shadow(x, at, w * 2.5, k.high, 0.6 * a);
                        let size = V(w * 1.05, k.high * 0.62, w * 0.95);
                        draw.ball(&self.stones[(own * 2.99) as usize], foot + V(0.0, k.high * 0.38, 0.0), size, Turn::yaw(own * 6.0), art::STONE, grey, a);
                    }
                    9 => {
                        draw.shadow(x, at, 1.2, 1.5, 0.45 * a);
                        let ball = |draw: &mut Draw, x: f32, y: f32, z: f32, r: f32, look, own| draw.ball(&self.small[0], foot + V(x, y, z), V(r, r, r), Turn::yaw(0.0), look, own, a);
                        for (y, r) in [(0.42, 0.56), (1.1, 0.42), (1.62, 0.3)] {
                            ball(draw, 0.0, y, 0.0, r, art::SNOW[0], [1.3, 1.33, 1.38]);
                        }
                        for (x, y, r, c) in [(-0.1, 1.72, 0.045, [0.05; 3]), (0.1, 1.72, 0.045, [0.05; 3]), (0.0, 1.62, 0.07, [1.0, 0.45, 0.1]), (0.0, 1.2, 0.05, [0.05; 3]), (0.0, 1.0, 0.05, [0.05; 3])] {
                            ball(draw, x, y, if y > 1.5 { -0.3 } else { -0.42 }, r, art::WHITE, c);
                        }
                    }
                    _ => {
                        let (sides, turn) = match kind {
                            2 => (&self.fence, (own - 0.5) * 0.5),
                            3 => (&self.hay, (own - 0.5) * 1.0),
                            6 => (&self.hut, (own - 0.5) * 0.9),
                            12 => (&self.pyramid, (own - 0.5) * 0.8),
                            13 => (&self.castle, (own - 0.5) * 0.3),
                            _ => (&self.tower, 0.0),
                        };
                        draw.shadow(x, at, k.half * 2.1, k.high * 0.8, 0.5 * a);
                        draw.built(sides, foot, Turn::yaw(turn), true, a);
                    }
                }
            }
            Item::Wild(x, at, own) => {
                let a = solid(at);
                let high = 4.5 + own * 5.0;
                let k = (own * 977.0).fract();
                let here = home(at, (own * 311.0).fract());
                let stone = match here {
                    2 => 0.45,
                    5 => 0.5,
                    _ => 0.06,
                };
                if k < stone {
                    draw.shadow(x, at, 1.6, 0.8, 0.5 * a);
                    let c = if here == 2 { [1.0, 0.8, 0.56] } else if here == 5 { [0.44, 0.4, 0.39] } else { [0.9, 0.88, 0.85] };
                    let s = 0.6 + own * if stone > 0.1 { 2.2 } else { 0.4 };
                    return draw.ball(&self.small[(own * 99.0) as usize % 2], place(x, 0.25 * s, at), V(s, s * 0.75, s * 0.9), Turn::yaw(own * 9.0), art::STONE, c, a);
                }
                let (look, wide, high) = wild(here, k, high, own);
                if at - draw.dist < 70.0 {
                    draw.shadow(x, at, high * wide * 0.8, high * 0.8, 0.45 * a);
                }
                let k = 0.82 + own * 0.3;
                draw.sprite(place(x, -0.08, at), high * wide, high, self.near(draw, look, high, at), 0.0, color([k, k, k * 0.95], a));
            }
            Item::Tuft(x, at, own) => {
                let near = ((draw.dist + 42.0 - at) / 16.0).clamp(0.0, 1.0);
                let size = 0.3 + own * 0.42;
                let c = mixed(at, |l| l.grass).map(|v| v * (0.82 + own * 0.3));
                draw.sprite(place(x, -0.03, at), size * 1.25, size, art::TUFTS[(own * 399.0) as usize % 4], 0.0, color(c, near));
            }
            Item::Bit(b) => {
                let fade = ((1.3 - b.age) * 2.5).clamp(0.0, 1.0);
                let size = b.big * (1.0 + b.age * 2.6);
                draw.sprite(place(b.x, (b.up - size * 0.3).max(0.02), b.at), size, size, art::PUFF, b.big * 9.0, color(mixed(b.at, |l| l.dust), 0.25 * fade));
            }
            Item::Piece(p) => {
                // Only what is right before the eye goes away.
                let a = mist(p.at).min(((p.at - draw.eye.at.2 - 1.2) / 1.5).clamp(0.0, 1.0));
                let foot = V(p.x + bend(p.at), p.y, p.at);
                let here = home(p.at, p.own);
                if p.at - draw.dist < 50.0 {
                    draw.shadow(p.x, p.at, p.big * 1.9, p.big * 0.6, 0.4 * a / (1.0 + (p.y - height(p.x, p.at)).max(0.0)));
                }
                // Turned around its height, then rolled on.
                let (s, c) = (p.own * 3.0 - 1.5).sin_cos();
                let (sin, cos) = p.turn.sin_cos();
                let around = |v: V| V(v.0 * c + v.2 * s, v.1, -v.0 * s + v.2 * c);
                let turn = Turn([around(V(1.0, 0.0, 0.0)), around(V(0.0, cos, sin)), around(V(0.0, -sin, cos))]);
                let (look, own, long, thick, deep) = match p.form {
                    Form::Stone | Form::Snow => {
                        let (look, own) = if p.form == Form::Snow { (art::SNOW[0], [1.3, 1.33, 1.38]) } else if here == 5 { (art::STONE, [0.5, 0.46, 0.45]) } else { (art::STONE, [0.95, 0.9, 0.84]) };
                        let r = p.big;
                        return draw.ball(&self.small[(p.own * 2.0) as usize % 2], foot + V(0.0, r * 0.7, 0.0), V(r, r * 0.85, r * 0.9), turn, look, own, a);
                    }
                    Form::Leaves => {
                        let (size, c) = (p.big * 2.4, if here == 1 { [1.0, 0.62, 0.3] } else { [0.95, 0.95, 0.85] });
                        return draw.sprite(foot - V(0.0, 0.05, 0.0), size * 1.3, size, art::BUSH[(p.own > 0.5) as usize][1], p.turn.sin() * 0.5, color(c, a));
                    }
                    Form::Log => (art::WOOD, if here == 5 { [0.4, 0.36, 0.34] } else { [0.95, 0.9, 0.85] }, 1.5, 0.3, 0.3),
                    Form::Plank => (art::WOOD, [1.1, 1.05, 1.0], 0.28, 0.08, 1.3),
                    Form::Roof => (art::ROOF, PLAIN, 0.8, 0.07, 0.9),
                    Form::Brick => (art::BRICK, if here == 2 { [1.2, 1.0, 0.7] } else { [1.05, 1.02, 0.97] }, 0.9, 0.5, 0.6),
                    Form::Straw => (art::STRAW, PLAIN, 0.8, 0.45, 0.6),
                    Form::Cactus => (CACTUS, [1.1, 1.1, 1.0], 0.9, 0.4, 0.4),
                };
                let (l, t, d) = (long * p.big, thick * p.big, deep * p.big);
                let mut sides = vec![];
                let round = matches!(p.form, Form::Log | Form::Cactus);
                if round {
                    log(&mut sides, l, t, look, own);
                } else {
                    block(&mut sides, V(-l, -t, -d), V(l, t, d), look, 0.4, own);
                }
                // Its lowest edge touches the ground.
                draw.built(&sides, foot + V(0.0, if round { t } else { t * cos.abs() + d * sin.abs() }, 0.0), turn, false, a);
            }
            Item::Rock => {
                let r = h.radius;
                // The shadow moves away from a rock in the air, and gets weaker.
                let off = h.up * 0.6;
                draw.shadow(h.x + off, h.dist + off, r * 2.3, r * 1.3, 0.72 / (1.0 + h.up * 0.5));
                let (sin, cos) = (h.dist / r).sin_cos();
                let (ls, lc) = (-left / r * 0.8).sin_cos();
                // Forward around the axis across the way, then a little sideways.
                let lean = |p: V| V(p.0 * lc - p.1 * ls, p.0 * ls + p.1 * lc, p.2);
                let turn = Turn([lean(V(1.0, 0.0, 0.0)), lean(V(0.0, cos, sin)), lean(V(0.0, -sin, cos))]);
                draw.ball(&self.rock, place(h.x, h.up + r * 0.93, h.dist), V(r, r, r), turn, art::STONE, [1.02, 0.96, 0.88], 1.0);
            }
        }
    }
    /// The large picture, or the small one for far away.
    fn near(&self, draw: &Draw, look: [Place; 2], high: f32, at: f32) -> Place {
        sized(look, draw.eye.zoom / (at - draw.eye.at.2).max(0.5) * high)
    }
    fn plant(&self, draw: &mut Draw, kind: usize, x: f32, at: f32, a: f32) {
        let own = hash(at as i32, 2, 321);
        let high = KINDS[kind].high * (1.0 + own * 0.15);
        let here = home(at, own);
        let (look, wide) = match (kind, here) {
            (0, _) => (art::BUSH[(own < 0.6) as usize], 1.37),
            (8, _) => (art::CACTUS, 0.667),
            (10, _) => (art::PALM, 0.625),
            (14, _) => (art::DEAD, 0.6),
            (_, 1) => (art::AUTUMN, 0.8),
            (_, 3) => (art::SNOW_PINE, 0.56),
            (_, 4) => (art::LEAFY, 0.8),
            _ if own < 0.6 => (art::PINE[(own < 0.3) as usize], 0.56),
            _ => (art::LEAFY, 0.8),
        };
        let high = if kind == 0 { high * 1.2 } else { high };
        let c = if kind == 0 && here == 1 { [1.0, 0.66, 0.36] } else { [1.0, 1.0, 0.96] };
        draw.sprite(place(x, -0.05, at), high * wide, high, self.near(draw, look, high, at), 0.0, color(c, a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use eframe::egui::{Context, LayerId, RawInput};
    use std::time::Instant;

    #[test]
    fn a_picture_is_not_too_much_work() {
        let (ctx, mut r) = (Context::default(), Rng::new(5));
        let t = Instant::now();
        let view = View::new(&ctx);
        println!("made in {:?}", t.elapsed());
        let mut h = Hill::new(&mut r);
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 700.0));
        let (mut most, t) = (0, Instant::now());
        for i in 0..60 {
            (0..20).for_each(|_| drop(h.step((i as f32).sin(), false, &mut r)));
            // Small ones, large ones, and much that is broken.
            h.energy = if i < 30 { 100.0 } else { 6000.0 };
            h.over = false;
            let mut out = ctx.run_ui(RawInput::default(), |_| {
                let paint = Painter::new(ctx.clone(), LayerId::background(), area);
                view.show(&paint, area, &Eye::new(&h, area, Vec2::ZERO), &h, &[], 0.0);
            });
            out.textures_delta.clear();
            let n = out.shapes.iter().map(|s| if let Shape::Mesh(m) = &s.shape { assert!(m.is_valid()); m.indices.len() / 3 } else { 0 }).sum::<usize>();
            assert!(n > 2000);
            most = most.max(n);
        }
        println!("{most} triangles, {:?} for each picture", t.elapsed() / 60);
        assert!(most < 60_000, "{most}");
    }
}
