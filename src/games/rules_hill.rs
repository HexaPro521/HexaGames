//! The rules of the rolling rock: knock things down for energy, which always runs out.

use crate::rng::Rng;

/// The hill reaches this far to both sides, in metres.
pub const WIDE: f32 = 5.0;
pub const FULL: f32 = 100.0;
pub const STEP: f32 = 1.0 / 60.0;
/// How far ahead there are things.
pub const AHEAD: f32 = 110.0;

pub struct Kind {
    pub name: &'static str,
    /// Half of its width, and its height.
    pub half: f32,
    pub high: f32,
    pub energy: f32,
    /// The size of the rock that it takes.
    pub size: usize,
}
const fn kind(name: &'static str, half: f32, high: f32, energy: f32, size: usize) -> Kind {
    Kind { name, half, high, energy, size }
}
pub const KINDS: [Kind; 8] = [
    kind("bush", 0.6, 0.9, 6.0, 0),
    kind("stone", 0.5, 0.7, 7.0, 0),
    kind("fence", 1.2, 0.9, 7.0, 0),
    kind("hay bale", 0.7, 1.1, 8.0, 0),
    kind("tree", 0.5, 3.4, 10.0, 0),
    kind("boulder", 1.0, 1.5, 15.0, 1),
    kind("hut", 1.5, 2.8, 21.0, 2),
    kind("tower", 1.2, 5.0, 28.0, 3),
];
/// So many things have to be knocked down for each size.
pub const GROW: [u32; 3] = [15, 45, 90];

/// The waves of the hill: how high, and how long.
const WAVES: [(f32, f32, f32); 3] = [(4.4, 25.0, 0.0), (1.7, 11.3, 2.0), (3.0, 61.0, 4.0)];
const FALL: f32 = 0.13;
/// How high the ground is at a place on the way. It goes down in the end, but up in between.
pub fn height(at: f32) -> f32 {
    WAVES.iter().map(|(h, l, s)| h * (at / l + s).sin()).sum::<f32>() - at * FALL
}
pub fn slope(at: f32) -> f32 {
    WAVES.iter().map(|(h, l, s)| h / l * (at / l + s).cos()).sum::<f32>() - FALL
}
/// Below zero on top of a hill, where a fast rock takes off.
fn curve(at: f32) -> f32 {
    WAVES.iter().map(|(h, l, s)| -h / l / l * (at / l + s).sin()).sum()
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: usize,
    pub x: f32,
    /// Where it stands, counted from the start.
    pub at: f32,
    /// Knocked down or bumped into.
    pub done: bool,
    pub gone: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Broke { kind: usize, x: f32, points: u32 },
    Bump { x: f32 },
    Grew(usize),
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
    /// Above the ground, and how fast it rises.
    pub up: f32,
    pub rise: f32,
    pub broken: u32,
    pub score: u32,
    /// Hits in quick succession count more.
    pub row: u32,
    pub row_left: f32,
    pub things: Vec<Thing>,
    next: f32,
    pub over: bool,
}

impl Default for Hill {
    fn default() -> Self {
        Hill { dist: 0.0, x: 0.0, side: 0.0, speed: 10.0, energy: FULL, up: 0.0, rise: 0.0, broken: 0, score: 0, row: 0, row_left: 0.0, things: vec![], next: 30.0, over: false }
    }
}

fn part(rng: &mut Rng) -> f32 {
    rng.below(10_000) as f32 / 10_000.0
}

impl Hill {
    pub fn new(rng: &mut Rng) -> Hill {
        let mut h = Hill::default();
        h.plant(rng);
        h
    }
    pub fn size(&self) -> usize {
        GROW.iter().filter(|g| self.broken >= **g).count()
    }
    pub fn radius(&self) -> f32 {
        0.7 + 0.16 * self.size() as f32
    }
    /// Energy lost in a second. It gets harder with the way.
    pub fn drain(&self) -> f32 {
        6.0 + self.dist / 190.0
    }

    fn plant(&mut self, rng: &mut Rng) {
        while self.next < self.dist + AHEAD {
            let size = self.size();
            let hard = self.next > 150.0 && rng.below(100) < 30;
            let (kind, many) = if hard {
                // What is a little too big for now, or what just fits.
                (5 + rng.below((size + 1).min(3)), 1)
            } else {
                (rng.below(5), if rng.below(4) == 0 { 3 } else { 1 })
            };
            let room = WIDE - KINDS[kind].half;
            let mut x = (part(rng) * 2.0 - 1.0) * room;
            let lean = (part(rng) * 2.0 - 1.0) * 1.3;
            for _ in 0..many {
                self.things.push(Thing { kind, x: x.clamp(-room, room), at: self.next, done: false, gone: false });
                x += lean;
                self.next += 5.0;
            }
            self.next += 3.0 + part(rng) * 4.0;
        }
    }

    /// One sixtieth of a second. `steer` goes from -1 to 1.
    pub fn step(&mut self, steer: f32, jump: bool, rng: &mut Rng) -> Vec<Event> {
        let mut said = vec![];
        if self.over {
            return said;
        }
        // Faster downhill, slower uphill. In the air nothing changes.
        if self.up < 0.05 {
            let want = 14.0 + (self.dist / 130.0).min(13.0) - slope(self.dist) * 19.0;
            self.speed += (want.max(7.0) - self.speed).clamp(-9.0 * STEP, 9.0 * STEP);
        }
        self.dist += self.speed * STEP;
        let want = steer.clamp(-1.0, 1.0) * 9.5;
        self.side += (want - self.side).clamp(-60.0 * STEP, 60.0 * STEP);
        let (r, edge) = (self.radius(), WIDE - self.radius() * 0.5);
        self.x += self.side * STEP;
        if self.x.abs() > edge {
            (self.x, self.side) = (self.x.clamp(-edge, edge), 0.0);
        }
        if jump && self.up == 0.0 {
            self.rise = 7.5;
            said.push(Event::Jump);
        }
        // The ground falls away behind a hilltop. Both are counted from the ground.
        self.rise -= (19.0 + curve(self.dist) * self.speed * self.speed) * STEP;
        self.up += self.rise * STEP;
        if self.up <= 0.0 {
            if self.rise < -6.0 {
                said.push(Event::Land);
            }
            (self.up, self.rise) = (0.0, 0.0);
        }
        self.row_left -= STEP;
        if self.row_left <= 0.0 {
            self.row = 0;
        }

        let size = self.size();
        for t in &mut self.things {
            let k = &KINDS[t.kind];
            let near = self.dist + r * 0.7 >= t.at && self.dist - r * 0.7 <= t.at;
            if t.done || !near || (self.x - t.x).abs() > r * 0.9 + k.half || self.up > k.high * 0.6 {
                continue;
            }
            t.done = true;
            if k.size > size {
                self.energy -= 20.0;
                self.speed *= 0.4;
                self.side = if self.x < t.x { -6.0 } else { 6.0 };
                (self.row, self.row_left) = (0, 0.0);
                said.push(Event::Bump { x: t.x });
            } else {
                t.gone = true;
                self.energy = (self.energy + k.energy).min(FULL);
                self.broken += 1;
                self.row += 1;
                self.row_left = 1.6;
                let points = k.energy as u32 * (1 + self.row / 5).min(5);
                self.score += points;
                said.push(Event::Broke { kind: t.kind, x: t.x, points });
            }
        }
        if self.size() > size {
            self.energy = (self.energy + 25.0).min(FULL);
            said.push(Event::Grew(self.size()));
        }
        self.things.retain(|t| t.at > self.dist - 8.0);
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

    /// Rolls until the end, for five minutes at most. Returns the seconds and what is left.
    fn roll(seed: u64, play: impl Fn(&Hill) -> (f32, bool)) -> (f32, Hill) {
        let mut r = Rng::new(seed);
        let mut h = Hill::new(&mut r);
        let mut n = 0;
        while !h.over && n < 60 * 300 {
            let (s, j) = play(&h);
            h.step(s, j, &mut r);
            n += 1;
            assert!(h.x.abs() <= WIDE && h.energy <= FULL && h.things.len() < 60);
        }
        (n as f32 * STEP, h)
    }
    /// Goes for the next thing that fits, and around the others.
    fn good(h: &Hill) -> (f32, bool) {
        let fits = |t: &&Thing| KINDS[t.kind].size <= h.size();
        let wall = h.things.iter().find(|t| !t.done && !fits(t) && t.at > h.dist && t.at < h.dist + 14.0);
        if let Some(w) = wall {
            let clear = KINDS[w.kind].half + h.radius() + 0.4;
            if (h.x - w.x).abs() < clear {
                return (if w.x > 0.0 { -1.0 } else { 1.0 }, KINDS[w.kind].high < 2.0 && w.at - h.dist < 6.0);
            }
        }
        let next = h.things.iter().find(|t| !t.done && fits(t) && t.at > h.dist + 3.0);
        (next.map_or(0.0, |t| (t.x - h.x) * 2.0), false)
    }

    #[test]
    fn steering_pays_and_every_game_ends() {
        let mean = |f: &dyn Fn(&Hill) -> (f32, bool)| {
            let all: Vec<_> = (0..20).map(|s| roll(s, f)).collect();
            (all.iter().map(|a| a.0).sum::<f32>() / 20.0, all.iter().map(|a| a.1.score).sum::<u32>() / 20, all.iter().map(|a| a.1.size()).sum::<usize>() as f32 / 20.0, all.iter().filter(|a| a.1.over).count())
        };
        let (idle, play) = (mean(&|_| (0.0, false)), mean(&good));
        println!("idle {idle:?} good {play:?}");
        assert!((12.0..40.0).contains(&idle.0) && idle.3 == 20, "{idle:?}");
        assert!(play.0 > idle.0 * 2.5 && play.2 >= 2.0 && play.3 == 20, "{play:?}");
    }
    #[test]
    fn the_hill_goes_up_and_down() {
        let all: Vec<f32> = (0..3000).map(|i| slope(i as f32)).collect();
        let up = all.iter().filter(|s| **s > 0.02).count();
        assert!((500..1500).contains(&up) && all.iter().all(|s| s.abs() < 0.6), "{up}");
        assert!(height(3000.0) < height(0.0) - 300.0);
        for d in [3.0, 40.0, 222.0] {
            assert!(((height(d + 0.05) - height(d - 0.05)) / 0.1 - slope(d)).abs() < 0.01);
            assert!(((slope(d + 0.05) - slope(d - 0.05)) / 0.1 - curve(d)).abs() < 0.01);
        }
        // A rock slows down on the way up.
        let (mut r, mut h) = (Rng::new(3), Hill { next: 1e9, ..Hill::default() });
        let (mut fast, mut slow) = (0f32, 99f32);
        for _ in 0..1200 {
            h.step(0.0, false, &mut r);
            h.energy = FULL;
            if h.dist > 60.0 {
                (fast, slow) = (fast.max(h.speed), slow.min(h.speed));
            }
        }
        assert!(fast > slow + 5.0, "{slow} to {fast}");
    }
    #[test]
    fn small_rocks_bounce_and_jumps_clear() {
        let run = |kind, broken, up: f32| {
            let mut r = Rng::new(1);
            let mut h = Hill { broken, energy: 50.0, up, rise: if up > 0.0 { 2.0 } else { 0.0 }, things: vec![Thing { kind, x: 0.0, at: 0.5, done: false, gone: false }], next: 1e9, ..Hill::default() };
            let e: Vec<Event> = (0..12).flat_map(|_| h.step(0.0, false, &mut r)).collect();
            (e, h)
        };
        let (e, h) = run(4, 0, 0.0);
        assert!(matches!(e[..], [Event::Broke { kind: 4, points: 10, .. }]) && h.energy > 50.0);
        let (e, h) = run(5, 0, 0.0);
        assert!(matches!(e[..], [Event::Bump { .. }]) && h.energy < 32.0 && h.speed < 8.0);
        assert!(run(5, 0, 1.3).0.is_empty(), "a boulder can be jumped over");
        assert!(matches!(run(6, 0, 1.3).0[..], [Event::Bump { .. }]), "a hut cannot");
        let (e, h) = run(5, 44, 0.0);
        assert!(matches!(e[..], [Event::Broke { .. }, Event::Grew(2)]) && h.size() == 2);
    }
}
