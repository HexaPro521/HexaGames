//! The rules of the rolling rock. Its energy is its size: it grows with everything that it breaks, and always wears off.

use crate::rng::Rng;

/// The hill reaches this far to both sides, in metres.
pub const WIDE: f32 = 18.0;
pub const START: f32 = 100.0;
pub const STEP: f32 = 1.0 / 60.0;
/// How far ahead there are things.
pub const AHEAD: f32 = 170.0;
const PULL: f32 = 19.0;

pub struct Kind {
    pub name: &'static str,
    /// Half of its width, and its height.
    pub half: f32,
    pub high: f32,
    pub energy: f32,
    /// The rock has to reach this far from its middle to break it.
    pub need: f32,
    /// What it breaks into: pieces, how many, and how large.
    pub parts: &'static [(Form, usize, f32)],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    Stone,
    Log,
    Leaves,
    Plank,
    Roof,
    Brick,
    Straw,
    Snow,
    Cactus,
}
use Form::*;
const fn kind(name: &'static str, half: f32, high: f32, energy: f32, need: f32, parts: &'static [(Form, usize, f32)]) -> Kind {
    Kind { name, half, high, energy, need, parts }
}
pub const KINDS: [Kind; 15] = [
    kind("bushes", 0.6, 0.9, 9.0, 0.0, &[(Leaves, 4, 0.3)]),
    kind("stones", 0.5, 0.7, 10.0, 0.2, &[(Stone, 4, 0.24)]),
    kind("fences", 1.2, 0.9, 11.0, 0.3, &[(Plank, 5, 0.34)]),
    kind("hay bales", 0.7, 1.2, 13.0, 0.4, &[(Straw, 6, 0.3)]),
    kind("trees", 0.5, 3.6, 17.0, 0.5, &[(Log, 3, 0.36), (Leaves, 4, 0.5)]),
    kind("boulders", 1.0, 1.5, 36.0, 0.95, &[(Stone, 8, 0.42)]),
    kind("huts", 1.6, 2.8, 62.0, 1.25, &[(Plank, 9, 0.5), (Roof, 4, 0.5)]),
    kind("towers", 1.3, 5.0, 100.0, 1.6, &[(Brick, 16, 0.46)]),
    kind("cactuses", 0.6, 2.6, 15.0, 0.45, &[(Cactus, 5, 0.34)]),
    kind("snowmen", 0.6, 1.9, 14.0, 0.4, &[(Snow, 6, 0.32)]),
    kind("palms", 0.5, 4.4, 18.0, 0.55, &[(Log, 4, 0.34), (Leaves, 3, 0.55)]),
    kind("rock spires", 2.0, 7.0, 170.0, 2.1, &[(Stone, 15, 0.85)]),
    kind("pyramids", 4.0, 5.0, 270.0, 2.6, &[(Brick, 20, 0.9)]),
    kind("castles", 4.6, 6.6, 460.0, 3.2, &[(Brick, 24, 0.85), (Plank, 3, 0.8)]),
    kind("dead trees", 0.5, 3.2, 14.0, 0.5, &[(Log, 6, 0.32)]),
];
/// The large things, from the easiest to the hardest.
pub const LARGE: [usize; 6] = [5, 6, 7, 11, 12, 13];

pub struct Biome {
    pub name: &'static str,
    /// The small things in it.
    small: &'static [usize],
}
pub const BIOMES: [Biome; 6] = [
    Biome { name: "Meadow", small: &[0, 1, 2, 3, 4] },
    Biome { name: "Autumn forest", small: &[4, 4, 0, 1, 2, 3] },
    Biome { name: "Desert", small: &[8, 8, 1, 1, 10] },
    Biome { name: "Snow", small: &[4, 9, 4, 1, 2] },
    Biome { name: "Jungle", small: &[10, 4, 0, 10, 1] },
    Biome { name: "Volcano", small: &[14, 1, 14, 1] },
];
/// How long the way through one of them is, and how long the change to the next.
pub const LONG: f32 = 330.0;
const CHANGE: f32 = 45.0;
/// The biome of a place, the one after it, and how much there is of that one already.
pub fn biome(at: f32) -> (usize, usize, f32) {
    let i = (at / LONG).floor().max(0.0);
    let n = i as usize % BIOMES.len();
    (n, (n + 1) % BIOMES.len(), ((at - i * LONG - LONG + CHANGE) / CHANGE).clamp(0.0, 1.0))
}

/// The waves of the hill: how high, and how long.
const WAVES: [(f32, f32, f32); 3] = [(4.4, 25.0, 0.0), (1.7, 11.3, 2.0), (3.0, 61.0, 4.0)];
const FALL: f32 = 0.13;
/// How high the ground is. It goes down in the end, but up in between, and it is not even from side to side.
pub fn height(x: f32, at: f32) -> f32 {
    WAVES.iter().map(|(h, l, s)| h * (at / l + s).sin()).sum::<f32>() - at * FALL + 1.1 * (x / 7.5 + at / 33.0).sin() + 0.6 * (x / 4.3 - at / 19.0 + 1.0).sin()
}
/// How steep it is to the side and ahead.
pub fn slope(x: f32, at: f32) -> (f32, f32) {
    const D: f32 = 0.25;
    ((height(x + D, at) - height(x - D, at)) / (2.0 * D), (height(x, at + D) - height(x, at - D)) / (2.0 * D))
}

/// How much energy it takes to break this.
pub fn takes(kind: usize) -> f32 {
    START * (KINDS[kind].need / 0.7).powf(1.0 / 0.42)
}
pub fn reach(energy: f32) -> f32 {
    (0.7 * (energy.max(0.0) / START).powf(0.42)).max(0.12)
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: usize,
    pub x: f32,
    /// Where it stands, counted from the start.
    pub at: f32,
    /// Bumped into.
    pub done: bool,
    pub gone: bool,
}
/// Something that broke off. It stays on the hill, and can be pushed.
#[derive(Clone, Debug)]
pub struct Piece {
    pub form: Form,
    pub x: f32,
    pub y: f32,
    pub at: f32,
    pub go: [f32; 3],
    pub big: f32,
    /// How far it has turned, and a number of its own.
    pub turn: f32,
    pub own: f32,
}
/// So many pieces are kept. Before that, only those far behind are forgotten.
const PIECES: usize = 260;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Broke { kind: usize, x: f32, points: u32 },
    Bump { x: f32 },
    /// These can be broken from now on.
    Grew(usize),
    Biome(usize),
    Jump,
    /// Back on the ground from high up.
    Land,
}

#[derive(Clone, Debug)]
pub struct Hill {
    pub dist: f32,
    pub x: f32,
    pub side: f32,
    pub speed: f32,
    pub energy: f32,
    /// From the middle of the rock to its edge. It follows the energy.
    pub radius: f32,
    /// The height of its foot, how fast that changes, and how far it is above the ground.
    pub y: f32,
    pub rise: f32,
    pub up: f32,
    pub broken: u32,
    pub score: u32,
    /// Hits in quick succession count more.
    pub row: u32,
    pub row_left: f32,
    pub things: Vec<Thing>,
    pub pieces: Vec<Piece>,
    /// How many of the large things it could ever break.
    pub grown: usize,
    next: f32,
    pub over: bool,
}

impl Default for Hill {
    fn default() -> Self {
        Hill { dist: 0.0, x: 0.0, side: 0.0, speed: 10.0, energy: START, radius: reach(START), y: height(0.0, 0.0), rise: 0.0, up: 0.0, broken: 0, score: 0, row: 0, row_left: 0.0, things: vec![], pieces: vec![], grown: 0, next: 26.0, over: false }
    }
}

fn part(rng: &mut Rng) -> f32 {
    rng.below(10_000) as f32 / 10_000.0
}
fn both(rng: &mut Rng) -> f32 {
    part(rng) * 2.0 - 1.0
}

impl Hill {
    pub fn new(rng: &mut Rng) -> Hill {
        let mut h = Hill::default();
        h.plant(rng);
        h
    }
    /// Somewhere on the way, with this much energy.
    pub fn from(dist: f32, energy: f32, rng: &mut Rng) -> Hill {
        let mut h = Hill { dist, energy, radius: reach(energy), y: height(0.0, dist), next: dist + 8.0, ..Hill::default() };
        h.grown = h.can();
        h.plant(rng);
        h
    }
    /// Energy lost in a second. Much of it goes faster, and so it does with the way.
    pub fn drain(&self) -> f32 {
        (6.0 + self.energy * 0.016) * (1.0 + self.dist / 1400.0)
    }
    /// How many of the large things can be broken.
    fn can(&self) -> usize {
        LARGE.iter().filter(|k| KINDS[**k].need <= reach(self.energy)).count()
    }

    fn plant(&mut self, rng: &mut Rng) {
        while self.next < self.dist + AHEAD {
            let (a, b, t) = biome(self.next);
            let here = &BIOMES[if part(rng) < t { b } else { a }];
            let hard = self.next > 90.0 && rng.below(100) < 24;
            let (kind, many) = if hard {
                // What is a little too big for now, or what fits. The largest that fits is the most fun.
                let can = self.can();
                (LARGE[if rng.below(3) == 0 { can } else { can.saturating_sub(rng.below(3)) }.min(LARGE.len() - 1)], 1)
            } else {
                (here.small[rng.below(here.small.len())], if rng.below(5) == 0 { 3 + rng.below(3) } else { 1 })
            };
            let half = KINDS[kind].half;
            let room = WIDE - half;
            let (mut x, lean) = (both(rng) * room, both(rng) * 2.0);
            for n in 0..many {
                for _ in 0..5 {
                    let free = self.things.iter().rev().take(14).all(|t| (t.x - x).abs() > half + KINDS[t.kind].half + 0.4 || (t.at - self.next).abs() > half + KINDS[t.kind].half + 0.4);
                    if free {
                        self.things.push(Thing { kind, x: x.clamp(-room, room), at: self.next, done: false, gone: false });
                        break;
                    }
                    if n > 0 {
                        break;
                    }
                    x = both(rng) * room;
                }
                x += lean;
                self.next += if many > 1 { 2.6 } else { 0.0 };
            }
            self.next += 0.5 + part(rng) * 1.4;
        }
    }

    fn split(&mut self, i: usize, rng: &mut Rng) {
        let t = &self.things[i];
        let (k, x, at) = (&KINDS[t.kind], t.x, t.at);
        for (form, many, big) in k.parts {
            for n in 0..*many {
                let (px, pz) = (x + both(rng) * k.half * 0.8, at + both(rng) * k.half * 0.6);
                let up = (n as f32 + part(rng)) / *many as f32 * k.high * 0.8;
                let big = big * (0.7 + part(rng) * 0.6);
                // Away from the rock, and the upper ones the farthest.
                let go = [self.side * 0.3 + (px - self.x) * 1.6 + both(rng) * 2.0, 2.0 + part(rng) * 3.5, self.speed * (0.55 + part(rng) * 0.6)];
                self.pieces.push(Piece { form: *form, x: px, y: height(px, pz) + up, at: pz, go, big, turn: part(rng) * 6.0, own: part(rng) });
            }
        }
    }

    /// The pieces fall, slide, lie still, and are pushed by the rock and by each other.
    fn push(&mut self) {
        let (r, mid) = (self.radius, [self.x, self.y + self.radius, self.dist]);
        let rock = [self.side, self.rise, self.speed];
        for p in &mut self.pieces {
            p.go[1] -= PULL * STEP;
            p.x += p.go[0] * STEP;
            p.y += p.go[1] * STEP;
            p.at += p.go[2] * STEP;
            let wall = WIDE + 1.0 - p.big;
            if p.x.abs() > wall {
                p.x = p.x.clamp(-wall, wall);
                p.go[0] *= -0.4;
            }
            let d = [p.x - mid[0], p.y + p.big * 0.7 - mid[1], p.at - mid[2]];
            let (far, near) = ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01), r + p.big * 0.7);
            if far < near {
                let n = d.map(|v| v / far);
                let gap = near - far;
                (p.x, p.y, p.at) = (p.x + n[0] * gap, p.y + n[1] * gap, p.at + n[2] * gap);
                let to = (0..3).map(|i| (rock[i] - p.go[i]) * n[i]).sum::<f32>();
                if to > 0.0 {
                    (0..3).for_each(|i| p.go[i] += n[i] * to * 1.25);
                    // It is kicked up a little, not into the ground.
                    p.go[1] = p.go[1].max(to * 0.16);
                }
            }
            let floor = height(p.x, p.at);
            if p.y <= floor {
                p.y = floor;
                let (sx, sz) = slope(p.x, p.at);
                let ground = p.go[0] * sx + p.go[2] * sz;
                let fall = p.go[1] - ground;
                p.go[1] = ground + if fall < -2.5 { -fall * 0.32 } else { 0.0 };
                p.go[0] -= sx * PULL * 0.8 * STEP;
                p.go[2] -= sz * PULL * 0.8 * STEP;
                let v = (p.go[0].powi(2) + p.go[2].powi(2)).sqrt();
                // Round ones roll on for longer.
                let rub = if matches!(p.form, Form::Stone | Form::Snow) { 6.5 } else { 10.0 } * STEP;
                let k = if v <= rub { 0.0 } else { 1.0 - rub / v };
                p.go[0] *= k;
                p.go[2] *= k;
            }
            let v = (p.go[0].powi(2) + p.go[2].powi(2)).sqrt();
            p.turn += v / p.big.max(0.1) * STEP * 0.8;
            if v < 1.0 && p.y <= floor {
                // It comes to lie flat.
                let flat = (p.turn / std::f32::consts::PI).round() * std::f32::consts::PI;
                p.turn += (flat - p.turn) * 0.12;
            }
        }
        for i in 1..self.pieces.len() {
            let (a, b) = self.pieces.split_at_mut(i);
            let q = &mut b[0];
            for p in a {
                let (dx, dz, near) = (q.x - p.x, q.at - p.at, (p.big + q.big) * 0.72);
                if dx.abs() < near && dz.abs() < near && (q.y - p.y).abs() < near {
                    let far = (dx * dx + dz * dz).sqrt().max(0.02);
                    if far < near {
                        // Slowly apart, so that a heap comes to rest.
                        let k = (near - far) * 0.12 / far;
                        (p.x, p.at, q.x, q.at) = (p.x - dx * k, p.at - dz * k, q.x + dx * k, q.at + dz * k);
                    }
                }
            }
        }
        let behind = self.dist - 14.0 - self.radius * 5.0;
        self.pieces.retain(|p| p.at > behind);
        if self.pieces.len() > PIECES {
            self.pieces.sort_by(|a, b| b.at.total_cmp(&a.at));
            self.pieces.truncate(PIECES);
        }
    }

    /// One sixtieth of a second. `steer` goes from -1 to 1.
    pub fn step(&mut self, steer: f32, jump: bool, rng: &mut Rng) -> Vec<Event> {
        let mut said = vec![];
        if self.over {
            return said;
        }
        let want = reach(self.energy);
        self.radius += (want - self.radius) * (STEP * 5.0);
        let (r, old) = (self.radius, self.dist);
        let (sx, sz) = slope(self.x, self.dist);
        // Faster downhill, slower uphill. In the air nothing changes.
        let low = self.up < 0.08;
        if low {
            let want = 15.0 + (self.dist / 160.0).min(13.0) + r - sz * 19.0;
            self.speed += (want.max(7.0) - self.speed).clamp(-9.0 * STEP, 9.0 * STEP);
        }
        self.dist += self.speed * STEP;
        let want = steer.clamp(-1.0, 1.0) * (13.0 + r * 1.5) - if low { sx * 7.0 } else { 0.0 };
        self.side += (want - self.side).clamp(-70.0 * STEP, 70.0 * STEP);
        self.x += self.side * STEP;
        let edge = (WIDE - r * 0.5).max(1.0);
        if self.x.abs() > edge {
            (self.x, self.side) = (self.x.clamp(-edge, edge), 0.0);
        }

        // What is still too large stands in the way.
        let mut lost = false;
        for t in self.things.iter_mut().filter(|t| !t.gone) {
            let k = &KINDS[t.kind];
            let (deep, gap) = (k.half * 0.8 + r * 0.7, k.half + r * 0.85);
            if k.need <= reach(self.energy) || (self.dist - t.at).abs() > deep || (self.x - t.x).abs() > gap || self.up > k.high * 0.6 {
                continue;
            }
            let out = if self.x < t.x || (self.x == t.x && t.x > 0.0) { -1.0 } else { 1.0 };
            if old <= t.at - deep + 0.05 {
                // In front of it: it cannot go on, and slips to the side.
                self.dist = t.at - deep;
                self.speed = self.speed.min(4.0);
                self.side = out * 9.0;
            } else {
                self.x = (t.x + out * gap).clamp(-edge, edge);
            }
            if !t.done {
                t.done = true;
                lost = true;
                (self.row, self.row_left) = (0, 0.0);
                said.push(Event::Bump { x: t.x });
            }
        }
        if lost {
            self.energy -= 10.0 + self.energy * 0.14;
        }

        if jump && low {
            self.rise += 7.6 * (r / 0.7).powf(0.4);
            said.push(Event::Jump);
        }
        let before = self.y - self.up;
        self.rise -= PULL * STEP;
        self.y += self.rise * STEP;
        let floor = height(self.x, self.dist);
        if self.y <= floor {
            let along = (floor - before) / STEP;
            if self.rise - along < -6.0 {
                said.push(Event::Land);
            }
            // It follows the ground, and takes off where that falls away too fast.
            (self.y, self.rise) = (floor, along.clamp(-20.0, 20.0));
        }
        self.up = self.y - floor;
        self.row_left -= STEP;
        if self.row_left <= 0.0 {
            self.row = 0;
        }

        for i in 0..self.things.len() {
            let t = &self.things[i];
            let (kind, x) = (t.kind, t.x);
            let k = &KINDS[kind];
            if t.gone || k.need > reach(self.energy) || (self.dist - t.at).abs() > r * 0.7 + k.half * 0.5 || (self.x - x).abs() > r * 0.9 + k.half || self.up > k.high * 0.6 {
                continue;
            }
            self.things[i].gone = true;
            self.split(i, rng);
            self.energy += k.energy;
            self.broken += 1;
            self.row += 1;
            self.row_left = 1.6;
            let points = k.energy as u32 * (1 + self.row / 5).min(5);
            self.score += points;
            // Large things take away some of the speed.
            self.speed *= 1.0 - (k.half / r * 0.05).min(0.2);
            said.push(Event::Broke { kind, x, points });
        }
        while self.grown < self.can() {
            self.grown += 1;
            said.push(Event::Grew(LARGE[self.grown - 1]));
        }
        let place = |d: f32| ((d + CHANGE * 0.5) / LONG) as usize;
        if place(self.dist) > place(old) {
            said.push(Event::Biome(place(self.dist) % BIOMES.len()));
        }
        self.push();
        self.things.retain(|t| t.at > self.dist - 14.0 - r * 5.0);
        self.plant(rng);
        self.energy -= self.drain() * STEP;
        if self.energy <= 0.0 {
            (self.energy, self.over) = (0.0, true);
        }
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rolls until the end, for eight minutes at most. Returns the seconds, the most energy and what is left.
    fn roll(seed: u64, play: impl Fn(&Hill) -> (f32, bool)) -> (f32, f32, Hill) {
        let mut r = Rng::new(seed);
        let mut h = Hill::new(&mut r);
        let (mut n, mut most) = (0, 0f32);
        while !h.over && n < 60 * 480 {
            let (s, j) = play(&h);
            h.step(s, j, &mut r);
            n += 1;
            most = most.max(h.energy);
            assert!(h.x.abs() <= WIDE && h.y.is_finite() && h.up >= -0.01 && h.things.len() < 260 && h.pieces.len() <= PIECES);
        }
        (n as f32 * STEP, most, h)
    }
    /// Goes for what is worth the most nearby, and around what is too large.
    fn good(h: &Hill) -> (f32, bool) {
        let fits = |t: &Thing| KINDS[t.kind].need <= reach(h.energy);
        let wall = h.things.iter().find(|t| !t.gone && !fits(t) && t.at > h.dist && t.at < h.dist + 16.0 && (t.x - h.x).abs() < KINDS[t.kind].half + h.radius + 0.5);
        if let Some(w) = wall {
            let away = if w.x > 10.0 { -1.0 } else if w.x < -10.0 { 1.0 } else if h.x < w.x { -1.0 } else { 1.0 };
            return (away, false);
        }
        let worth = |t: &&Thing| {
            let (d, x) = (t.at - h.dist, (t.x - h.x).abs());
            if t.gone || !fits(t) || d < 2.0 || d > 45.0 || x > d * 0.6 { 0.0 } else { KINDS[t.kind].energy / (6.0 + d) }
        };
        let next = h.things.iter().max_by(|a, b| worth(a).total_cmp(&worth(b))).filter(|t| worth(t) > 0.0);
        (next.map_or(0.0, |t| (t.x - h.x) * 0.8), false)
    }

    #[test]
    fn steering_pays_and_every_game_ends() {
        let mean = |f: fn(&Hill) -> (f32, bool)| {
            let all: Vec<_> = (0..12).map(|s| roll(s, f)).collect();
            let n = all.len() as f32;
            (all.iter().map(|a| a.0).sum::<f32>() / n, all.iter().map(|a| a.1).sum::<f32>() / n, all.iter().map(|a| a.1).fold(0.0, f32::max), all.iter().map(|a| a.2.dist).sum::<f32>() / n, all.iter().filter(|a| a.2.over).count())
        };
        let (idle, play) = (mean(|_| (0.0, false)), mean(good));
        println!("seconds, most energy, best, metres, ended: idle {idle:?} good {play:?}");
        assert!((10.0..50.0).contains(&idle.0) && idle.4 == 12, "{idle:?}");
        assert!(play.0 > idle.0 * 3.0 && play.1 > 1500.0 && play.4 == 12, "{play:?}");
    }
    fn meet(kind: usize, energy: f32, up: f32, steps: usize) -> (Vec<Event>, Hill) {
        let mut r = Rng::new(1);
        let mut h = Hill { energy, radius: reach(energy), up, y: height(0.0, 0.0) + up, grown: 6, things: vec![Thing { kind, x: 0.3, at: 6.0, done: false, gone: false }], next: 1e9, ..Hill::default() };
        (( 0..steps).flat_map(|_| h.step(0.0, false, &mut r)).collect(), h)
    }
    #[test]
    fn energy_is_size_and_has_no_limit() {
        let (e, h) = meet(4, 100.0, 0.0, 40);
        assert!(matches!(e[..], [Event::Broke { kind: 4, points: 17, .. }]) && h.energy > 100.0 && h.radius > reach(100.0));
        let (_, h) = meet(13, 50_000.0, 0.0, 30);
        assert!(h.energy > 48_000.0 && h.broken == 1 && h.radius > 5.0);
        // A hut stops a small rock, which then slips around it.
        let (e, h) = meet(6, 100.0, 0.0, 40);
        assert!(matches!(e[..], [Event::Bump { .. }]) && h.energy < 80.0 && !h.things[0].gone && h.dist < 6.0);
        let (e, h) = meet(6, 100.0, 0.0, 130);
        assert!(h.dist > 8.0 && e.len() == 1, "{} {e:?}", h.dist);
        // A boulder can be jumped over.
        assert!(!meet(5, 100.0, 9.0, 50).0.iter().any(|e| matches!(e, Event::Bump { .. })));
    }
    #[test]
    fn pieces_stay_and_can_be_pushed() {
        let (_, mut h) = meet(7, 2000.0, 0.0, 30);
        let all = KINDS[7].parts.iter().map(|p| p.1).sum::<usize>();
        assert_eq!(h.pieces.len(), all);
        // Without the rock they come to rest on the ground, and none is lost.
        (h.x, h.dist, h.speed, h.y) = (0.0, 0.0, 0.0, 500.0);
        for _ in 0..900 {
            h.push();
        }
        assert_eq!(h.pieces.len(), all);
        for p in &h.pieces {
            assert!((p.y - height(p.x, p.at)).abs() < 0.05 && p.go.iter().all(|v| v.abs() < 1.5), "{p:?}");
        }
        // The rock comes back and pushes one ahead.
        let p = h.pieces[0].clone();
        (h.x, h.dist, h.speed, h.radius) = (p.x, p.at - 2.5, 12.0, 1.5);
        h.pieces.truncate(1);
        for _ in 0..30 {
            h.dist += 12.0 * STEP;
            h.y = height(h.x, h.dist);
            h.push();
        }
        assert!(h.pieces[0].at > p.at + 2.5, "{} to {}", p.at, h.pieces[0].at);
    }
    #[test]
    fn the_hill_goes_up_and_down() {
        let all: Vec<f32> = (0..3000).map(|i| slope(0.0, i as f32).1).collect();
        let up = all.iter().filter(|s| **s > 0.02).count();
        assert!((500..1500).contains(&up) && all.iter().all(|s| s.abs() < 0.7), "{up}");
        assert!(height(0.0, 3000.0) < height(0.0, 0.0) - 300.0);
        assert_eq!((biome(0.0), biome(LONG * 1.5), biome(LONG * 6.0)), ((0, 1, 0.0), (1, 2, 0.0), (0, 1, 0.0)));
        assert!(biome(LONG - 1.0).2 > 0.9);
    }
}
