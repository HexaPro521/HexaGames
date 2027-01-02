//! The rules of the race: up to 129 cars, drifting that charges a boost, ramps to jump from and things to knock over.

use super::hill_art::hash;
use super::rules_tracks::{LEVELS, Level, Lift};

pub const STEP: f32 = 1.0 / 60.0;
pub const BOTS: usize = 128;
pub const LAPS: u32 = 20;
/// Beside the road there is this much room before the rail.
pub const ROOM: f32 = 7.0;
/// Seconds of counting before the start.
pub const COUNT: f32 = 3.0;
const TOP: f32 = 40.0;
/// So long a drift has to be for a small and a large boost.
pub const CHARGE: [f32; 2] = [0.5, 1.3];
const FALL: f32 = 18.0;

/// What the player has chosen for a race.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    /// 0 to 3.
    pub hard: usize,
    pub laps: u32,
    pub bots: usize,
    pub drift: bool,
    /// Cones, barrels and boulders on the road.
    pub things: bool,
    /// Strips on the road that give a boost.
    pub pads: bool,
    /// Hard hits throw the cars over.
    pub crash: bool,
    /// Who crashes is out of the race.
    pub once: bool,
    /// Crashed cars spin and slide, and take others with them, but do not turn over.
    pub slide: bool,
    pub rain: bool,
    /// The other way round.
    pub back: bool,
    /// Which of `MAKES`, and its colour.
    pub car: usize,
    pub paint: usize,
}
impl Default for Setup {
    fn default() -> Setup {
        Setup { hard: 1, laps: 3, bots: 5, drift: true, things: false, pads: true, crash: true, once: false, slide: false, rain: false, back: false, car: 0, paint: 0 }
    }
}
/// What a kind of car does better or worse than the first one.
pub struct Make {
    pub name: &'static str,
    pub about: &'static str,
    top: f32,
    push: f32,
    grip: f32,
    /// How fast a drift charges its boost.
    charge: f32,
    /// How fast it goes beside the road.
    off: f32,
}
pub const MAKES: [Make; 4] = [
    Make { name: "All-rounder", about: "Good at everything", top: 1.0, push: 1.0, grip: 1.0, charge: 1.0, off: 16.0 },
    Make { name: "Sprinter", about: "The fastest, but slow to start and it slides", top: 1.06, push: 0.88, grip: 0.92, charge: 1.0, off: 14.0 },
    Make { name: "Drifter", about: "Its drifts earn a boost sooner", top: 0.98, push: 1.05, grip: 0.98, charge: 1.45, off: 16.0 },
    Make { name: "Rally car", about: "Holds the road well, and grass hardly slows it", top: 0.97, push: 1.1, grip: 1.12, charge: 0.95, off: 29.0 },
];
/// What the first places of a race are worth in a cup.
pub const POINTS: [u32; 12] = [15, 12, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];

/// A ramp on the road: where it begins, and how far to the right its middle is.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub s: f32,
    pub side: f32,
    /// From 0 to 4, and for boosters one of `BOOSTERS`.
    pub size: usize,
    pub kind: usize,
}
/// How long and high a ramp is, and half of its width, for each size.
pub const RAMPS: [[f32; 3]; 5] = [[6.0, 1.0, 2.7], [9.0, 1.9, 2.7], [12.0, 2.9, 3.1], [16.0, 4.2, 3.5], [21.0, 6.0, 4.0]];
impl Ramp {
    pub fn form(&self) -> [f32; 3] {
        RAMPS[self.size]
    }
}
/// How much stronger or weaker than others a booster is, for each speed.
const SPEEDS: [f32; 5] = [-0.45, 0.0, 0.5, 1.0, 1.6];
/// What a gate adds to the speed at once, and how fast a pad throws a car up.
const GATES: [f32; 5] = [4.0, 7.0, 11.0, 16.0, 22.0];
const JUMPS: [f32; 5] = [7.0, 9.0, 11.5, 14.0, 17.0];
/// A gate also counts for who flies through it, up to here.
pub const GATE: f32 = 7.0;
/// How long a boost strip is, and half of its width.
pub const PAD: [f32; 2] = [6.0, 1.9];
/// How high the ramps are at a place, and the ramp there.
fn floor(ramps: &[Ramp], all: f32, s: f32, side: f32) -> (f32, Option<Ramp>) {
    ramps.iter().map(|r| (r, (s - r.s).rem_euclid(all))).find(|(r, on)| *on < r.form()[0] && (side - r.side).abs() < r.form()[2]).map_or((0.0, None), |(r, on)| (on / r.form()[0] * r.form()[1], Some(*r)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Cone,
    Barrel,
    Tyres,
    Crate,
    /// Too heavy to move.
    Boulder,
}
/// Something that lies on the road.
#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub at: At,
    /// Where it was put, along the road and to its right. Once it was hit, this no longer counts.
    s: f32,
    side: f32,
    pub hit: bool,
    pub up: f32,
    go: At,
    rise: f32,
    /// Where it points to, and how far it has tipped over.
    pub turn: f32,
    pub tip: f32,
}

type At = [f32; 2];
fn minus(a: At, b: At) -> At {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: At, b: At) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: At) -> f32 {
    dot(a, a).sqrt()
}
/// To the right of a direction.
pub fn right(d: At) -> At {
    [d[1], -d[0]]
}
fn wrap(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (a + PI).rem_euclid(TAU) - PI
}

/// The middle of the road, a point about every two metres.
#[derive(Clone, Debug)]
pub struct Track {
    pub at: Vec<At>,
    pub dir: Vec<At>,
    /// How sharp it turns there: to the right above zero.
    pub bend: Vec<f32>,
    /// How high it is.
    pub up: Vec<f32>,
    /// From one point to the next.
    pub gap: f32,
}
impl Track {
    pub fn new(l: &Level) -> Track {
        let p: Vec<At> = l.way.iter().map(|(x, z)| [x * 10.0, z * 10.0]).collect();
        let n = p.len();
        let (mut fine, mut high) = (vec![], vec![]);
        let lift = |i: usize| l.ups.get(i % n).copied().unwrap_or(0.0);
        for i in 0..n {
            let [a, b, c, d] = [p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]];
            for k in 0..60 {
                let t = k as f32 / 60.0;
                high.push(lift(i) + (lift(i + 1) - lift(i)) * t * t * (3.0 - 2.0 * t));
                fine.push([0, 1].map(|j| 0.5 * (2.0 * b[j] + (c[j] - a[j]) * t + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)));
            }
        }
        let m = fine.len();
        let all: f32 = (0..m).map(|i| len(minus(fine[(i + 1) % m], fine[i]))).sum();
        let count = (all / 2.0).round() as usize;
        let gap = all / count as f32;
        let (mut at, mut up, mut gone) = (vec![], vec![], 0.0);
        for i in 0..m {
            let (a, b) = (fine[i], fine[(i + 1) % m]);
            let l = len(minus(b, a));
            while at.len() < count && at.len() as f32 * gap < gone + l {
                let t = (at.len() as f32 * gap - gone) / l;
                at.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                up.push(high[i] + (high[(i + 1) % m] - high[i]) * t);
            }
            gone += l;
        }
        let n = at.len();
        // Sharp corners become rounder, so that the rail inside them has room.
        for _ in 0..90 {
            at = (0..n).map(|i| [0, 1].map(|j| (at[(i + n - 1) % n][j] + 2.0 * at[i][j] + at[(i + 1) % n][j]) / 4.0)).collect();
            up = (0..n).map(|i| (up[(i + n - 1) % n] + 2.0 * up[i] + up[(i + 1) % n]) / 4.0).collect();
        }
        let gap = (0..n).map(|i| len(minus(at[(i + 1) % n], at[i]))).sum::<f32>() / n as f32;
        let dir: Vec<At> = (0..n)
            .map(|i| {
                let d = minus(at[(i + 1) % n], at[(i + n - 1) % n]);
                let l = len(d);
                [d[0] / l, d[1] / l]
            })
            .collect();
        let angle = |d: At| d[0].atan2(d[1]);
        let bend = (0..n).map(|i| wrap(angle(dir[(i + 3) % n]) - angle(dir[(i + n - 3) % n])) / (6.0 * gap)).collect();
        Track { at, dir, bend, up, gap }
    }
    /// How much it goes up there, for each metre ahead.
    pub fn slope(&self, i: usize) -> f32 {
        let n = self.at.len();
        (self.up[(i + 1) % n] - self.up[(i + n - 1) % n]) / (2.0 * self.gap)
    }
    pub fn long(&self) -> f32 {
        self.at.len() as f32 * self.gap
    }
    /// The place on the road at a distance from the start, and its direction.
    pub fn spot(&self, s: f32) -> (At, At) {
        let t = s.rem_euclid(self.long()) / self.gap;
        let (i, k, n) = (t as usize % self.at.len(), t.fract(), self.at.len());
        let (a, b) = (self.at[i], self.at[(i + 1) % n]);
        ([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k], self.dir[i])
    }
    /// Ramps where the road stays straight for the flight, on one side and then the other.
    pub fn ramps(&self, l: &Level) -> Vec<Ramp> {
        let (n, all) = (self.at.len(), self.long());
        let side = |i: usize| [-0.45, 0.45, 0.0][i % 3] * l.half;
        if let Some(own) = &l.ramps {
            return own
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let size = r.size.min(4) as usize;
                    // Not wider than the road, and a gate is in its middle.
                    let room = (l.half - RAMPS[size][2]).max(0.0);
                    Ramp { s: r.at * all, side: if r.kind == 1 { 0.0 } else { side(i).clamp(-room, room) }, size, kind: r.kind as usize }
                })
                .collect();
        }
        // How much the road turns from before the ramp until after the landing.
        let turns = |i: usize| (0..38).map(|k| self.bend[(i + n + k - 6) % n].abs()).fold(0.0, f32::max);
        let mut best: Vec<(f32, usize)> = ((30.0 / self.gap) as usize..n - (60.0 / self.gap) as usize).map(|i| (turns(i), i)).collect();
        best.sort_by(|a, b| a.0.total_cmp(&b.0));
        let most = ((all / 600.0) as usize).max(4);
        let mut out: Vec<usize> = vec![];
        for (b, i) in best {
            if out.len() < most && (b < 1.0 / 95.0 || out.is_empty()) && out.iter().all(|o| o.abs_diff(i) as f32 * self.gap > 170.0) {
                out.push(i);
            }
        }
        out.sort();
        out.iter().enumerate().map(|(k, i)| Ramp { s: *i as f32 * self.gap, side: side(k), size: 1, kind: 0 }).collect()
    }
    /// Boost strips, away from the ramps: where the road is straight, on the other side than the ramp before.
    pub fn pads(&self, l: &Level, ramps: &[Ramp]) -> Vec<Ramp> {
        let (n, all) = (self.at.len(), self.long());
        let side = |i: usize| [0.4, -0.4][i % 2] * l.half;
        if let Some(own) = &l.pads {
            return own
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let size = r.size.min(4) as usize;
                    // Not wider than the road, and a gate is in its middle.
                    let room = (l.half - PAD[1]).max(0.0);
                    Ramp { s: r.at * all, side: if r.kind == 1 { 0.0 } else { side(i).clamp(-room, room) }, size, kind: r.kind as usize }
                })
                .collect();
        }
        let free = |i: usize| ramps.iter().all(|r| !(0.0..130.0).contains(&(i as f32 * self.gap - r.s + 35.0).rem_euclid(all)));
        let turns = |i: usize| (0..24).map(|k| self.bend[(i + k) % n].abs()).fold(0.0, f32::max);
        let mut best: Vec<(f32, usize)> = ((60.0 / self.gap) as usize..n - (30.0 / self.gap) as usize).filter(|i| free(*i)).map(|i| (turns(i), i)).collect();
        best.sort_by(|a, b| a.0.total_cmp(&b.0));
        let most = ((all / 600.0) as usize).max(4);
        let mut out: Vec<usize> = vec![];
        for (_, i) in best {
            if out.len() < most && out.iter().all(|o| o.abs_diff(i) as f32 * self.gap > 140.0) {
                out.push(i);
            }
        }
        out.sort();
        out.iter().enumerate().map(|(k, i)| Ramp { s: *i as f32 * self.gap, side: side(k), size: 1, kind: 0 }).collect()
    }
    /// The nearest point of the road close to `hint`, how far along it is, and how far to its right.
    pub fn near(&self, p: At, hint: usize) -> (usize, f32, f32) {
        let n = self.at.len();
        let far = |i: usize| len(minus(p, self.at[i]));
        let i = (0..25).map(|k| (hint + n + k - 12) % n).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(hint);
        let d = minus(p, self.at[i]);
        (i, i as f32 * self.gap + dot(d, self.dir[i]), dot(d, right(self.dir[i])))
    }
    /// How far it is to the road from anywhere.
    pub fn away(&self, p: At) -> f32 {
        self.at.iter().map(|a| dot(minus(p, *a), minus(p, *a))).fold(f32::MAX, f32::min).sqrt()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    pub gas: bool,
    pub brake: bool,
    /// From -1 to 1, to the right.
    pub steer: f32,
    /// The car slides while it is steered.
    pub drift: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Car {
    pub at: At,
    pub go: At,
    /// Where it points to.
    pub yaw: f32,
    pub steer: f32,
    /// To which side it drifts, or 0, and for how long.
    pub drift: f32,
    pub held: f32,
    /// Seconds of boost that are left.
    pub boost: f32,
    /// How much stronger than others this boost is.
    kick: f32,
    /// The point of the road next to it, how far it has come, and how far it is to the right.
    pub next: usize,
    pub done: f32,
    pub side: f32,
    /// How far its wheels have turned.
    pub wheel: f32,
    pub end: Option<f32>,
    /// How high it is over the ground, how fast it rises, and for how long it has been in the air.
    pub up: f32,
    rise: f32,
    pub air: Option<f32>,
    /// Which of `MAKES` it is.
    pub make: usize,
    /// How much faster than at first it can go by now. It grows on the straight, and falls in curves.
    pub pace: f32,
    /// How fast a hit makes it turn.
    pub spin: f32,
    /// How far it has rolled over, how fast, and whether over its nose and not its side.
    pub tumble: f32,
    roll: f32,
    pub over: bool,
    /// Seconds until it drives again after a crash, and until it can crash again.
    pub wreck: f32,
    safe: f32,
    /// When it crashes, it slides and does not turn over.
    pub flat: bool,
    /// Who threw it over, or began the chain of cars that hit it.
    pub by: Option<usize>,
    /// When it crashed out of the race.
    pub out: Option<f32>,
    /// How fast it turns, and how much it still slides after a drift.
    rate: f32,
    loose: f32,
    /// How hard it met the rail in this step.
    struck: f32,
    /// Dents before, behind, left and right, up to 1.
    pub dents: [f32; 4],
}
/// A hit, for the sparks and pieces: how fast, and whether the car crashed.
#[derive(Clone, Copy, Debug)]
pub struct Bump {
    pub car: usize,
    pub at: At,
    pub go: At,
    pub up: f32,
    pub power: f32,
    pub wreck: bool,
}
/// So much faster it can go after each second, up to the last number, and so much slower after each second in a curve.
const PACE: [f32; 3] = [1.3, 5.0, 32.0];
/// How much faster a boost makes a car, and how hard it pushes.
const KICK: [f32; 2] = [24.0, 52.0];
impl Car {
    pub fn front(&self) -> At {
        [self.yaw.sin(), self.yaw.cos()]
    }
    pub fn speed(&self) -> f32 {
        dot(self.go, self.front())
    }
    /// The angle between where it points and where it goes.
    pub fn slip(&self) -> f32 {
        if len(self.go) < 3.0 { 0.0 } else { wrap(self.yaw - self.go[0].atan2(self.go[1])) }
    }
    /// How fast it goes up.
    pub fn climbs(&self) -> f32 {
        self.rise
    }
    /// It slides after a crash.
    pub fn slides(&self) -> bool {
        self.flat && self.wreck > 0.0
    }
    /// It is out, and no longer on the road.
    pub fn gone(&self) -> bool {
        self.out.is_some() && self.wreck <= 0.0
    }
    /// The first one has the most.
    fn worth(&self) -> f32 {
        match (self.end, self.out) {
            (Some(t), _) => 1e6 - t,
            (_, Some(t)) => t - 1e6,
            _ => self.done,
        }
    }
    /// 0, or which boost the drift has earned so far.
    pub fn earned(&self) -> usize {
        CHARGE.iter().filter(|c| self.held >= **c).count()
    }

    /// Something hits it from the direction `n` with a speed.
    fn struck_from(&mut self, n: At, power: f32) {
        let (f, r) = (dot(n, self.front()), dot(n, right(self.front())));
        // Off its middle, a hit turns it.
        self.spin = (self.spin - 0.55 * f * r * (power - 2.0).max(0.0)).clamp(-7.0, 7.0);
        let side = if f.abs() > r.abs() { if f > 0.0 { 0 } else { 1 } } else if r < 0.0 { 2 } else { 3 };
        self.dents[side] = (self.dents[side] + (power - 3.0).max(0.0) * 0.045).min(1.0);
    }
    /// Thrown into the air, turning over and over.
    fn crash(&mut self, n: At, power: f32) -> bool {
        if self.wreck > 0.0 || self.safe > 0.0 {
            return false;
        }
        let (f, r) = (dot(n, self.front()), dot(n, right(self.front())));
        self.by = None;
        (self.drift, self.held, self.boost, self.pace) = (0.0, 0.0, 0.0, self.pace * 0.4);
        if self.flat {
            let way = if self.spin.abs() > 0.3 { self.spin.signum() } else if r.abs() > 0.05 { -r.signum() } else { self.side.signum() };
            self.spin = way * (4.5 + power.min(26.0) * 0.15);
            (self.roll, self.wreck) = (0.0, 1.7);
            return true;
        }
        self.over = f.abs() > 0.8;
        // Away from what it hit: over its side, or over its nose when it was from behind or ahead.
        let way = if self.over { 1.0 } else { -r.signum() };
        self.roll = way * (4.5 + power.min(26.0) * 0.22);
        self.rise = 4.4 + power.min(26.0) * 0.16;
        self.air = Some(0.0);
        self.wreck = 1.1;
        true
    }

    /// Returns whether it hit the rail. `best`: how fast this one can be, 1 for a good driver.
    fn step(&mut self, d: &Drive, l: &Level, t: &Track, ramps: &[Ramp], best: f32) -> bool {
        if let Some(air) = &mut self.air {
            *air += STEP;
            if self.wreck > 0.0 {
                self.tumble += self.roll * STEP;
            } else {
                self.steer += (d.steer.clamp(-1.0, 1.0) - self.steer).clamp(-7.0 * STEP, 7.0 * STEP);
            }
            // It steers in the air as well, and flies to where it turns.
            let turn = if self.wreck > 0.0 {
                0.0
            } else if self.drift != 0.0 {
                self.drift * (0.78 + 0.72 * self.steer * self.drift)
            } else {
                self.steer * 1.45 * (len(self.go) / 9.0).min(1.0)
            };
            self.rate += (turn - self.rate) * (1.0 - (-20.0 * STEP).exp());
            if self.wreck <= 0.0 {
                let (s, c) = (self.rate * STEP).sin_cos();
                self.go = [self.go[0] * c + self.go[1] * s, self.go[1] * c - self.go[0] * s];
                self.spin *= (-3.0 * STEP).exp();
            }
            self.yaw = wrap(self.yaw + (self.rate + self.spin) * STEP);
            self.at = [self.at[0] + self.go[0] * STEP, self.at[1] + self.go[1] * STEP];
            let hit = self.follow(t, l);
            self.rise -= FALL * STEP;
            self.up += self.rise * STEP;
            let low = floor(ramps, t.long(), self.done, self.side).0;
            if self.up <= low {
                self.up = low;
                if self.wreck > 0.0 && self.rise < -3.0 {
                    // It bounces, and rolls on.
                    self.rise *= -0.38;
                    self.roll *= 0.75;
                    self.go = self.go.map(|g| g * 0.82);
                } else {
                    (self.rise, self.air) = (0.0, None);
                }
            }
            return hit;
        }
        self.safe = (self.safe - STEP).max(0.0);
        if self.wreck > 0.0 {
            // It slides on, comes back onto its wheels, and turns to the road again.
            use std::f32::consts::TAU;
            self.wreck -= STEP;
            self.go = self.go.map(|g| g * (1.0 - if self.flat { 0.6 } else { 1.5 } * STEP));
            self.tumble += ((self.tumble / TAU).round() * TAU - self.tumble) * 0.11;
            self.spin *= 1.0 - if self.flat && self.wreck > 0.6 { 0.9 } else if self.flat { 9.0 } else { 4.0 } * STEP;
            self.yaw = wrap(self.yaw + self.spin * STEP);
            if self.wreck < 0.6 {
                let road = t.dir[self.next];
                self.yaw = wrap(self.yaw + wrap(road[0].atan2(road[1]) - self.yaw) * 0.12);
            }
            if self.wreck <= 0.0 {
                (self.wreck, self.tumble, self.spin, self.safe) = (0.0, 0.0, 0.0, 2.0);
                let f = self.front();
                // Who was fast is not quite standing now.
                let v = (len(self.go) * if self.flat { 0.6 } else { 1.0 }).max(7.0);
                self.go = [f[0] * v, f[1] * v];
            }
            self.at = [self.at[0] + self.go[0] * STEP, self.at[1] + self.go[1] * STEP];
            let hit = self.follow(t, l);
            self.up = floor(ramps, t.long(), self.done, self.side).0;
            return hit;
        }
        let off = self.side.abs() > l.half + 0.6;
        let m = &MAKES[self.make];
        let grip = l.grip * m.grip;
        let (f, r) = (self.front(), right(self.front()));
        let (mut ahead, mut across) = (dot(self.go, f), dot(self.go, r));
        let slip = self.slip();
        self.steer += (d.steer.clamp(-1.0, 1.0) - self.steer).clamp(-7.0 * STEP, 7.0 * STEP);

        self.loose = (self.loose - STEP * 2.5).max(0.0);
        if d.drift && self.drift == 0.0 && d.steer.abs() > 0.3 && ahead > 12.0 {
            self.drift = d.steer.signum();
            self.held = 0.0;
        } else if self.drift != 0.0 && (!d.drift || ahead < 8.0) {
            self.kicked([0.0, 0.8, 1.7][self.earned()], 0.0);
            self.drift = 0.0;
            self.held = 0.0;
            self.loose = 1.0;
        }
        let turn = if self.drift != 0.0 {
            // Steering opens and closes the curve.
            self.held += STEP * if off { 0.0 } else { m.charge };
            self.drift * (0.78 + 0.72 * self.steer * self.drift)
        } else {
            let hold = 0.55 + 0.45 * grip;
            self.steer * 1.85 * (ahead / 9.0).clamp(-1.0, 1.0) * (1.0 - 0.3 * (ahead / TOP).clamp(0.0, 1.0)) * hold
        };
        // From one curve into the next without a jerk.
        self.rate += (turn - self.rate) * (1.0 - (-20.0 * STEP).exp());
        self.yaw = wrap(self.yaw + (self.rate + self.spin) * STEP);
        let loose = 1.0 / (1.0 + self.spin.abs() * 0.9);
        self.spin *= (-3.0 * STEP).exp();

        // Each second a little faster, but not in curves, on grass or with the brake. Sliding costs less.
        let turning = ((self.steer.abs() - 0.15) / 0.85).max(0.0) * if self.drift != 0.0 { 0.5 } else { 1.0 };
        let more = if off || d.brake { -12.0 } else if turning > 0.0 { -PACE[1] * turning } else if d.gas { PACE[0] } else { -2.0 };
        self.pace = (self.pace + more * STEP).clamp(0.0, PACE[2]);
        ahead -= ahead.max(0.0) * 0.1 * turning * STEP;
        self.boost = (self.boost - STEP).max(0.0);
        if self.boost <= 0.0 {
            self.kick = 0.0;
        }
        let push = if self.boost > 0.0 { 1.0 + self.kick } else { 0.0 };
        let top = if off { m.off } else { (TOP * m.top + self.pace) * best * if self.drift != 0.0 { 0.9 } else { 1.0 } } + push * KICK[0];
        if d.gas {
            ahead += (15.0 * m.push + push * KICK[1]) * (1.0 - ahead / top).clamp(-1.0, 1.0) * STEP;
        } else {
            ahead -= ahead * 0.35 * STEP;
        }
        // Down the hill it goes by itself.
        if d.gas || ahead.abs() > 1.0 {
            ahead -= 9.8 * t.slope(self.next) * dot(f, t.dir[self.next]) * STEP;
        }
        if d.brake {
            ahead = if ahead > 0.5 { (ahead - 26.0 * STEP).max(0.0) } else { (ahead - 9.0 * STEP).max(-7.0) };
        }
        if off && ahead > m.off {
            ahead -= (ahead - m.off) * 1.6 * STEP;
        }
        if self.drift != 0.0 {
            // The car points into the curve, and slides along a wider one. Steering decides how far.
            let speed = (ahead * ahead + across * across).sqrt();
            let want = self.drift * (0.36 + 0.26 * self.steer * self.drift);
            let slip = slip + (want - slip) * (2.8 * STEP);
            let way = self.yaw - slip;
            self.go = [way.sin() * speed, way.cos() * speed];
        } else {
            // What slides to the side is soon held by the tyres again.
            let hold = 8.5 * grip * loose * (1.0 - 0.6 * self.loose) * if off { 0.7 } else { 1.0 };
            let less = across * (1.0 - (-hold * STEP).exp());
            across -= less;
            if d.gas && self.spin.abs() < 0.8 {
                ahead += less.abs() * 0.55;
            }
            let (f, r) = (self.front(), right(self.front()));
            self.go = [f[0] * ahead + r[0] * across, f[1] * ahead + r[1] * across];
        }
        self.at = [self.at[0] + self.go[0] * STEP, self.at[1] + self.go[1] * STEP];
        self.wheel += ahead * STEP / 0.34;
        let mut hit = self.follow(t, l);
        let (low, ramp) = floor(ramps, t.long(), self.done, self.side);
        if let Some(r) = ramp.filter(|r| low > self.up + 0.6 && (self.side - r.side).abs() > r.form()[2] - 1.0) {
            // Against the side of a ramp, which is a wall.
            let to = (self.side - r.side).signum();
            let (q, back) = (right(t.dir[self.next]), r.side + to * r.form()[2] - self.side);
            let into = -dot(self.go, q) * to;
            for j in 0..2 {
                self.at[j] += q[j] * back;
                self.go[j] += q[j] * to * into.max(0.0) * 1.2;
            }
            self.side += back;
            hit |= into > 4.0;
        } else if low < self.up - 0.02 && self.rise >= 0.0 {
            // The ground is gone. What it had in speed upwards, it keeps.
            self.air = Some(0.0);
        } else {
            self.rise = ((low - self.up) / STEP).clamp(0.0, if ramp.is_some_and(|r| r.size > 1) { 14.0 } else { 9.5 });
            self.up = low;
        }
        hit
    }
    /// A boost for some seconds. A weaker one does not end a stronger one.
    fn kicked(&mut self, long: f32, kick: f32) {
        self.kick = if self.boost > 0.0 { self.kick.max(kick) } else { kick };
        self.boost = self.boost.max(long);
    }
    /// Finds its place on the road again, and keeps it inside the rails.
    fn follow(&mut self, t: &Track, l: &Level) -> bool {
        let (i, s, side) = t.near(self.at, self.next);
        let all = t.long();
        let moved = (s - self.done.rem_euclid(all) + all * 1.5).rem_euclid(all) - all * 0.5;
        self.next = i;
        self.done += moved;
        self.side = side;
        let wall = l.half + ROOM - 1.0;
        self.struck = 0.0;
        if side.abs() <= wall {
            return false;
        }
        let r = right(t.dir[i]);
        let back = side.signum() * wall - side;
        self.at = [self.at[0] + r[0] * back, self.at[1] + r[1] * back];
        self.side = side.signum() * wall;
        let out = dot(self.go, r) * side.signum();
        if out > 0.0 {
            self.struck = out;
            let k = -out * 1.05 * side.signum();
            // The car slides along it, and loses only a little speed.
            let left = 1.0 - (out * 0.006).min(0.1);
            self.go = [(self.go[0] + r[0] * k) * left, (self.go[1] + r[1] * k) * left];
            // The rail turns it back along the road, and a little towards it.
            self.yaw = wrap(self.yaw + wrap(t.dir[i][0].atan2(t.dir[i][1]) - side.signum() * 0.1 - self.yaw) * 0.2);
        }
        out > 12.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Count(u32),
    Go,
    Drift,
    /// The drift is long enough for this boost by now.
    Charged(usize),
    Boost(usize),
    Hit,
    /// Off a ramp, and back on the road after so many seconds.
    Jump,
    Land(f32),
    /// Over a boost strip.
    Pad,
    /// The player's car turned over, or threw over another one.
    Crash,
    Takedown(usize),
    /// Crashed out of the race, in this place.
    Out(usize),
    /// Something on the road was knocked over.
    Knock(Kind),
    Lap(u32),
    Finish(usize),
}

#[derive(Clone, Debug)]
pub struct Race {
    /// The number of the track: one of `LEVELS`, or an own one.
    pub level: usize,
    pub map: Level,
    /// The same before rain and turning round.
    pub plain: Level,
    pub track: Track,
    pub ramps: Vec<Ramp>,
    pub pads: Vec<Ramp>,
    /// The hits of the last step.
    pub bumps: Vec<Bump>,
    pub things: Vec<Thing>,
    /// The first one is the player's.
    pub cars: Vec<Car>,
    pub setup: Setup,
    /// Seconds since the start. Before it, below zero.
    pub time: f32,
    pub points: f32,
    pub lap: u32,
    /// When the lap began, and the fastest one.
    began: f32,
    pub best: Option<f32>,
    /// Robots that take the wheel once the player is through.
    pub place: Option<usize>,
}

/// Things on the road: always the same ones on a track, always with room to pass. None where the cars start or jump.
fn things(t: &Track, l: &Level, ramps: &[Ramp], pads: &[Ramp], start: f32) -> Vec<Thing> {
    let (all, mut out, mut s, mut k) = (t.long(), vec![], 50.0, 0);
    let seed = (all * 10.0) as i32;
    while s < all - start {
        k += 1;
        let roll = |j: i32| hash(seed + k, j, 77);
        let clear = ramps.iter().all(|r| !(0.0..120.0).contains(&(s - r.s + 30.0).rem_euclid(all))) && pads.iter().all(|r| !(0.0..40.0).contains(&(s - r.s + 20.0).rem_euclid(all)));
        if clear {
            let side = (roll(1) * 2.0 - 1.0) * (l.half - 1.8);
            let (kind, many, gap) = match (roll(2) * 6.0) as i32 {
                0 => (Kind::Boulder, 1, 0.0),
                1 | 2 => (Kind::Cone, 3, 1.5),
                3 => (Kind::Barrel, 2, 1.3),
                4 => (Kind::Crate, 2, 1.7),
                _ => (Kind::Tyres, 2, 1.5),
            };
            for i in 0..many {
                // From one rim towards the middle.
                let side = side - side.signum() * i as f32 * gap;
                let (p, d) = t.spot(s);
                let r = right(d);
                out.push(Thing { kind, at: [p[0] + r[0] * side, p[1] + r[1] * side], s, side, hit: false, up: 0.0, go: [0.0; 2], rise: 0.0, turn: roll(3 + i) * 6.0, tip: 0.0 });
            }
        }
        s += 32.0 + roll(9) * 26.0;
    }
    out
}

impl Race {
    pub fn new(level: usize, map: Level, setup: Setup) -> Race {
        let plain = map.clone();
        let mut map = if setup.back { map.back() } else { map };
        if setup.rain {
            map.grip = (map.grip * 0.8).max(0.52);
        }
        let track = Track::new(&map);
        let setup = Setup { car: setup.car.min(MAKES.len() - 1), hard: setup.hard.min(4), once: setup.once && setup.crash, slide: setup.slide && setup.crash, laps: setup.laps.clamp(1, LAPS), bots: setup.bots.min(BOTS), ..setup };
        let count = setup.bots + 1;
        // Two side by side, or three when there are many.
        let wide = if count > 12 { 3 } else { 2 };
        let all = track.long();
        map.lift = Lift::new(&track);
        let ramps = track.ramps(&map);
        let pads = if setup.pads { track.pads(&map, &ramps) } else { vec![] };
        // On a short track they stand closer, so that they do not reach around it.
        let apart = if wide == 2 { 6.5f32 } else { 2.4 }.min(all * 0.45 / count as f32);
        let cars = (0..count)
            .map(|i| {
                // The player starts last.
                let n = if i == 0 { count - 1 } else { i - 1 };
                let s = -7.0 - n as f32 * apart;
                let side = if wide == 2 { [-2.6, 2.6][n % 2] } else { [-1.0, 0.0, 1.0][n % 3] * (map.half - 2.2).min(4.6) };
                let (p, d) = track.spot(s);
                let r = right(d);
                let at = [p[0] + r[0] * side, p[1] + r[1] * side];
                let next = (s.rem_euclid(all) / track.gap) as usize % track.at.len();
                Car { at, yaw: d[0].atan2(d[1]), next, done: s, side, up: floor(&ramps, all, s, side).0, make: if i == 0 { setup.car } else { 0 }, flat: setup.slide, ..Car::default() }
            })
            .collect();
        let things = if setup.things { things(&track, &map, &ramps, &pads, 20.0 + count as f32 * apart) } else { vec![] };
        Race { level, map, plain, track, ramps, pads, bumps: vec![], things, cars, setup, time: -COUNT, points: 0.0, lap: 1, began: 0.0, best: None, place: None }
    }
    /// One of the tracks that come with the game, as the race is at first.
    pub fn quick(level: usize, hard: usize) -> Race {
        Race::new(level, LEVELS[level].clone(), Setup { hard, ..Setup::default() })
    }
    pub fn over(&self) -> bool {
        self.place.is_some()
    }
    /// The place of a car, from 1.
    pub fn rank(&self, i: usize) -> usize {
        1 + self.cars.iter().enumerate().filter(|(k, c)| *k != i && c.worth() > self.cars[i].worth()).count()
    }

    /// All cars from the first to the last.
    pub fn order(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.cars.len()).collect();
        all.sort_by(|a, b| self.cars[*b].worth().total_cmp(&self.cars[*a].worth()));
        all
    }

    /// How good a robot is, from 0 to 4.
    fn grade(&self, i: usize) -> usize {
        if i == 0 { 2 } else { self.setup.hard }
    }
    /// What a robot does with a car.
    pub fn robot(&self, i: usize) -> Drive {
        let (c, t, l) = (&self.cars[i], &self.track, &self.map);
        let v = c.speed();
        // Each has its own lane, and cuts the curves a little.
        let soon = (c.next + 12) % t.at.len();
        let mut lane = ((i as f32 * 1.7).sin() * 0.45 + (t.bend[soon] * 26.0).clamp(-0.4, 0.4)) * l.half;
        let all = t.long();
        let ahead = |s: f32| (s - c.done + 21.0).rem_euclid(all) - 21.0;
        // Onto a ramp or well past it, but not against its side.
        if let Some(r) = self.ramps.iter().find(|r| (-r.form()[0]..50.0).contains(&ahead(r.s))) {
            let past = r.form()[2] + 1.5;
            if i % 2 == 0 || (lane - r.side).abs() < r.form()[2] * 0.7 {
                lane = r.side;
            } else if (lane - r.side).abs() < past {
                lane = r.side + (lane - r.side).signum() * past;
            }
        }
        for x in self.things.iter().filter(|x| !x.hit && (1.0..42.0).contains(&ahead(x.s))) {
            let room = if x.kind == Kind::Boulder { 3.4 } else { 2.4 };
            if (x.side - lane).abs() < room {
                // Past it where there is more road.
                lane = x.side - if x.side.abs() < 0.8 { (lane - x.side).signum() * -room } else { x.side.signum() * room };
            }
        }
        let (p, d) = t.spot(c.done + 7.0 + v.max(0.0) * 0.42);
        let r = right(d);
        let to = minus([p[0] + r[0] * lane, p[1] + r[1] * lane], c.at);
        let off = wrap(to[0].atan2(to[1]) - c.yaw);
        // As fast as the curves ahead allow.
        let late = [1.12, 1.12, 1.12, 1.2, 1.27][self.grade(i)];
        let hold = 0.55 + 0.45 * l.grip;
        let most = (0..34)
            .map(|k| {
                let b = t.bend[(c.next + k) % t.at.len()].abs().max(0.001);
                let there = late * hold / b;
                (there * there + 2.0 * 17.0 * (k as f32 * t.gap - 4.0).max(0.0)).sqrt()
            })
            .fold(f32::MAX, f32::min);
        Drive { gas: v < most, brake: v > most + 3.0, steer: (off * 2.6).clamp(-1.0, 1.0), drift: false }
    }

    /// Cars against the things on the road, and how those fly and roll.
    fn knock(&mut self, said: &mut Vec<Event>) {
        let crash = self.setup.crash;
        for x in &mut self.things {
            let heavy = x.kind == Kind::Boulder;
            let reach = if heavy { 2.2 } else { 1.45 };
            for (i, c) in self.cars.iter_mut().enumerate() {
                let d = minus(x.at, c.at);
                // Who was thrown over flies and slides past.
                if c.gone() || heavy && c.wreck > 0.0 && !c.flat || d[0].abs() > reach || d[1].abs() > reach || c.up > x.up + 1.1 || x.up > c.up + 1.3 {
                    continue;
                }
                let far = len(d).max(0.01);
                let n = [d[0] / far, d[1] / far];
                let to = dot(minus(c.go, x.go), n);
                if far > reach || to <= 0.5 {
                    continue;
                }
                if heavy {
                    let go = c.go;
                    for j in 0..2 {
                        c.at[j] -= n[j] * (reach - far);
                        c.go[j] -= n[j] * to * 1.35;
                    }
                    let mut wreck = false;
                    if crash && c.wreck <= 0.0 {
                        c.struck_from(n, to);
                        if to > 15.0 && c.crash(n, to) {
                            // Over the boulder, and on.
                            if !c.flat {
                                c.go = go.map(|g| g * 0.45);
                                c.up = c.up.max(0.9);
                            }
                            wreck = true;
                            if i == 0 {
                                said.push(Event::Crash);
                            }
                        }
                    }
                    if to > 4.0 {
                        self.bumps.push(Bump { car: i, at: c.at, go, up: c.up, power: to, wreck });
                    }
                } else {
                    let keep = match x.kind {
                        Kind::Cone => 0.985,
                        Kind::Barrel => 0.93,
                        Kind::Crate => 0.9,
                        _ => 0.87,
                    };
                    x.go = [0, 1].map(|j| c.go[j] * 0.85 + n[j] * to * 0.3);
                    (x.rise, x.hit) = (1.5 + to * 0.14, true);
                    c.go = c.go.map(|v| v * keep);
                }
                if i == 0 && to > 2.0 {
                    said.push(if heavy { Event::Hit } else { Event::Knock(x.kind) });
                }
            }
            let v = len(x.go);
            if v > 0.1 || x.up > 0.0 {
                x.at = [x.at[0] + x.go[0] * STEP, x.at[1] + x.go[1] * STEP];
                x.rise -= FALL * STEP;
                x.up += x.rise * STEP;
                x.turn += v * 0.09 * STEP;
                if x.up > 0.05 {
                    x.tip += (2.0 + v * 0.35) * STEP;
                }
                if x.up <= 0.0 {
                    x.up = 0.0;
                    x.rise = if x.rise < -2.5 { -x.rise * 0.4 } else { 0.0 };
                    let slow = (1.0 - 2.2 * STEP).powi(if x.rise == 0.0 { 2 } else { 1 });
                    x.go = x.go.map(|g| g * slow);
                    if x.rise == 0.0 {
                        // It comes to rest on its side or upright.
                        let flat = (x.tip / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2;
                        x.tip += (flat - x.tip) * 0.2;
                    }
                }
            } else {
                x.go = [0.0; 2];
            }
        }
    }

    pub fn step(&mut self, d: &Drive) -> Vec<Event> {
        let mut said = vec![];
        self.bumps.clear();
        let old = self.time;
        self.time += STEP;
        if self.time < 0.0 {
            if old <= -COUNT || old.floor() != self.time.floor() {
                said.push(Event::Count(-self.time.floor() as u32));
            }
            return said;
        }
        if old < 0.0 {
            said.push(Event::Go);
        }
        let l = &self.map;
        let lead = self.cars[0].done;
        for i in 0..self.cars.len() {
            if self.cars[i].gone() {
                continue;
            }
            let mine = i == 0 && self.place.is_none();
            let mut d = if mine { *d } else { self.robot(i) };
            d.drift &= self.setup.drift;
            // Robots wait a little for who is behind, and try harder when they are behind themselves.
            let gap = ((lead - self.cars[i].done) / 120.0).clamp(-1.0, 1.0);
            // The best ones wait for nobody.
            let gap = if self.setup.hard >= 3 { gap.max(0.0) } else { gap };
            let best = if i == 0 { 1.0 } else { [0.74, 0.86, 0.96, 1.06, 1.17][self.setup.hard] * (1.012 - if self.setup.hard == 4 { 0.04 } else { 0.072 } * (i - 1) as f32 / (self.cars.len() - 2).max(1) as f32) + gap * 0.05 };
            let c = &mut self.cars[i];
            let (drift, earned, air, was) = (c.drift, c.earned(), c.air, c.done);
            let hit = c.step(&d, l, &self.track, &self.ramps, best);
            // A long jump ends with a little boost.
            let landed = air.filter(|a| c.air.is_none() && *a > 0.3);
            let landed = landed.filter(|_| c.wreck <= 0.0);
            if landed.is_some() {
                c.kicked(0.6, 0.0);
            }
            let c = &mut self.cars[i];
            let all = self.track.long();
            let pad = self.pads.iter().find(|p| {
                let on = (c.done - p.s).rem_euclid(all);
                match p.kind {
                    // Through it in this step.
                    1 => c.up < GATE && c.done > was && on < c.done - was,
                    _ => c.air.is_none() && (c.side - p.side).abs() < PAD[1] + 0.5 && on < PAD[0],
                }
            });
            if let Some(p) = pad.filter(|_| c.wreck <= 0.0) {
                if mine && (c.boost < 0.85 || p.kind > 0) {
                    said.push(Event::Pad);
                }
                match p.kind {
                    1 => {
                        let v = len(c.go).max(1.0);
                        c.go = c.go.map(|g| g * (v + GATES[p.size]) / v);
                        c.kicked(1.4, SPEEDS[p.size]);
                    }
                    2 => {
                        (c.air, c.rise) = (Some(0.0), JUMPS[p.size]);
                        // It still pushes after the landing.
                        c.kicked(2.0 * JUMPS[p.size] / FALL + 0.5, 0.0);
                    }
                    _ => c.kicked(1.0, SPEEDS[p.size]),
                }
            }
            let rail = c.struck;
            if rail > 4.0 {
                let r = right(self.track.dir[c.next]);
                let n = [r[0] * c.side.signum(), r[1] * c.side.signum()];
                // Sparks, but nobody crashes there.
                self.bumps.push(Bump { car: i, at: [c.at[0] + n[0], c.at[1] + n[1]], go: c.go, up: c.up, power: rail, wreck: false });
            }
            if mine {
                let c = &self.cars[0];
                if c.drift != 0.0 {
                    self.points += c.speed().max(0.0) * c.slip().abs().min(1.0) * STEP * 4.0;
                }
                match (drift != 0.0, c.drift != 0.0) {
                    (false, true) => said.push(Event::Drift),
                    (true, true) if c.earned() > earned => said.push(Event::Charged(c.earned())),
                    (true, false) if earned > 0 => said.push(Event::Boost(earned)),
                    _ => {}
                }
                if air.is_none() && c.air.is_some() && c.rise > 2.0 {
                    said.push(Event::Jump);
                }
                said.extend(landed.map(Event::Land));
                if hit {
                    said.push(Event::Hit);
                }
            }
        }
        // Cars push each other away.
        for i in 1..self.cars.len() {
            let (a, b) = self.cars.split_at_mut(i);
            for (k, p) in a.iter_mut().enumerate() {
                let q = &mut b[0];
                if p.gone() || q.gone() {
                    continue;
                }
                let d = minus(q.at, p.at);
                if d[0].abs() > 2.5 || (p.up - q.up).abs() > 1.3 {
                    continue;
                }
                let far = len(d).max(0.01);
                let n = [d[0] / far, d[1] / far];
                if far < 2.5 {
                    let back = [-n[0], -n[1]];
                    let hit = if let Some(to) = caught(q, p, k, n) { Some((k, &*p, to)) } else { caught(p, q, i, back).map(|to| (i, &*q, to)) };
                    if let Some((car, c, power)) = hit {
                        self.bumps.push(Bump { car, at: c.at, go: c.go, up: c.up, power, wreck: true });
                        if self.place.is_none() {
                            said.extend((car == 0).then_some(Event::Crash));
                            said.extend((c.by == Some(0)).then_some(Event::Takedown(car)));
                        }
                    }
                }
                let mut firm = false;
                if k == 0 && far < 2.5 && q.wreck <= 0.0 && q.safe <= 0.0 {
                    // Into the side of another one: who is faster shoves it away, and throws it over with a boost.
                    let beside = dot(n, right(p.front())).abs() > 0.6;
                    let more = p.speed() - q.speed();
                    let to = dot(minus(p.go, q.go), n);
                    let side = beside && to > 0.4 && p.wreck <= 0.0 && (p.boost > 0.0 || more > 2.0);
                    if side {
                        firm = true;
                        let over = self.setup.crash && (p.boost > 0.0 || more > 10.0);
                        let power = if over { 13.0 } else { 6.0 + more.clamp(0.0, 10.0) * 0.5 };
                        let go = (power - dot(minus(q.go, p.go), n)).max(0.0);
                        (0..2).for_each(|j| q.go[j] += n[j] * go);
                        let at = [(p.at[0] + q.at[0]) / 2.0, (p.at[1] + q.at[1]) / 2.0];
                        let back = [-n[0], -n[1]];
                        let mut wreck = false;
                        if self.setup.crash {
                            q.struck_from(back, power);
                            wreck = over && q.crash(back, power);
                            if wreck {
                                q.by = Some(k);
                            }
                            if !wreck {
                                q.spin += 2.4 * dot(n, right(q.front())).signum();
                            }
                        }
                        q.safe = q.safe.max(0.5);
                        self.bumps.push(Bump { car: i, at, go: q.go, up: q.up, power, wreck });
                        if self.place.is_none() {
                            said.push(if wreck { Event::Takedown(i) } else { Event::Hit });
                        }
                    }
                }
                if far < 2.5 {
                    let gap = (2.5 - far) / 2.0;
                    // Who knocks another one out is not pushed by it, neither then nor while that one still rolls.
                    let (a, b) = if firm || q.wreck > 0.0 && p.wreck <= 0.0 { (0.0, 2.0) } else if p.wreck > 0.0 && q.wreck <= 0.0 { (2.0, 0.0) } else { (1.0, 1.0) };
                    for j in 0..2 {
                        p.at[j] -= n[j] * gap * a;
                        q.at[j] += n[j] * gap * b;
                    }
                    let was = [(p.go, p.spin), (q.go, q.spin)];
                    let to = dot(minus(p.go, q.go), n);
                    if to > 0.0 {
                        for j in 0..2 {
                            p.go[j] -= n[j] * to * 0.6 * a;
                            q.go[j] += n[j] * to * 0.6 * b;
                        }
                        if k == 0 && to > 2.0 {
                            said.push(Event::Hit);
                        }
                        if to > 3.0 {
                            let back = [-n[0], -n[1]];
                            // The faster one towards the other did it. With a boost, less is enough.
                            let first = dot(p.go, n) + dot(q.go, n) > 0.0;
                            let (mut pw, mut qw) = (false, false);
                            if self.setup.crash {
                                let ram = if first { p.boost } else { q.boost } > 0.0;
                                // The player throws others over more easily than they do.
                                let need = |player: bool| match (player, k == 0 && first) {
                                    (true, _) => 15.0,
                                    (_, true) => if ram { 4.5 } else { 9.0 },
                                    _ => if ram { 7.5 } else { 13.0 },
                                };
                                if p.wreck <= 0.0 {
                                    p.struck_from(n, to);
                                }
                                if q.wreck <= 0.0 {
                                    q.struck_from(back, to);
                                }
                                // Who rams is only thrown over by a very hard hit.
                                qw = to > if first { need(false) } else { 22.0 } && q.crash(back, to);
                                pw = to > if first { if k == 0 { 30.0 } else { 22.0 } } else { need(k == 0) } && p.crash(n, to);
                                if qw {
                                    q.by = first.then_some(k);
                                }
                                if pw {
                                    p.by = (!first).then_some(i);
                                }
                                if qw && !pw {
                                    (p.go, p.spin) = was[0];
                                    (0..2).for_each(|j| q.go[j] += n[j] * to * 0.6 * (2.0 - b));
                                } else if pw && !qw {
                                    (q.go, q.spin) = was[1];
                                    (0..2).for_each(|j| p.go[j] -= n[j] * to * 0.6 * (2.0 - a));
                                }
                                if k == 0 && self.place.is_none() {
                                    if pw {
                                        said.push(Event::Crash);
                                    } else if qw && first {
                                        said.push(Event::Takedown(i));
                                    }
                                }
                            }
                            let at = [(p.at[0] + q.at[0]) / 2.0, (p.at[1] + q.at[1]) / 2.0];
                            self.bumps.push(Bump { car: k, at, go: p.go, up: p.up, power: to, wreck: pw });
                            if qw {
                                self.bumps.push(Bump { car: i, at, go: q.go, up: q.up, power: to, wreck: true });
                            }
                        }
                    }
                }
            }
        }
        self.knock(&mut said);
        if self.setup.once {
            for c in self.cars.iter_mut().filter(|c| c.end.is_none()) {
                if c.out.is_none() && c.wreck > 0.0 {
                    c.out = Some(self.time);
                }
                if c.gone() {
                    (c.go, c.spin) = ([0.0; 2], 0.0);
                }
            }
            if self.place.is_none() && self.cars[0].gone() {
                let p = self.rank(0);
                self.place = Some(p);
                said.push(Event::Out(p));
            } else if self.place.is_none() && self.cars.len() > 1 && self.cars[0].out.is_none() && self.cars[1..].iter().all(Car::gone) {
                // The last one on the road.
                self.place = Some(1);
                said.push(Event::Finish(1));
            }
        }
        let all = self.track.long();
        for i in 0..self.cars.len() {
            if self.cars[i].end.is_none() && self.cars[i].out.is_none() && self.cars[i].done >= all * self.setup.laps as f32 {
                self.cars[i].end = Some(self.time);
                if i == 0 && self.place.is_none() {
                    let p = self.rank(0);
                    self.place = Some(p);
                    said.push(Event::Finish(p));
                }
            }
        }
        let lap = (self.cars[0].done / all).floor().max(0.0) as u32 + 1;
        if lap > self.lap {
            let t = self.time - self.began;
            self.best = Some(self.best.map_or(t, |b: f32| b.min(t)));
            (self.lap, self.began) = (lap, self.time);
            if lap <= self.setup.laps {
                said.push(Event::Lap(lap));
            }
        }
        said
    }
}

/// A sliding car takes another one with it, but not the one that began it. `n`: from the other one towards it.
fn caught(from: &Car, c: &mut Car, i: usize, n: At) -> Option<f32> {
    let to = dot(minus(c.go, from.go), n);
    if !from.slides() || c.wreck > 0.0 || c.safe > 0.0 || from.by == Some(i) || to < 2.0 {
        return None;
    }
    let to = to.max(6.0);
    c.struck_from(n, to);
    c.crash(n, to).then(|| {
        c.by = from.by;
        to
    })
}

#[cfg(test)]
mod tests {
    use super::super::rules_tracks::{BIOMES, EDGE, OwnMap, Put, SIZES};
    use super::*;

    #[test]
    fn tracks_are_sound() {
        for l in &LEVELS {
            let t = Track::new(l);
            let n = t.at.len();
            let sharp = t.bend.iter().fold(0f32, |a, b| a.max(b.abs()));
            let mut close = f32::MAX;
            for i in 0..n {
                for k in 0..n {
                    let way = (i as i32 - k as i32).rem_euclid(n as i32).min((k as i32 - i as i32).rem_euclid(n as i32));
                    if way > 28 {
                        close = close.min(len(minus(t.at[i], t.at[k])));
                    }
                }
            }
            println!("{:13} {:5.0} m, tightest {:4.1} m, parts {:4.1} m apart", l.name, t.long(), 1.0 / sharp, close);
            assert!((700.0..7500.0).contains(&t.long()), "{}", l.name);
            assert!(1.0 / sharp > l.half + ROOM - 0.5 && close > (l.half + ROOM) * 2.0 + 2.0, "{}", l.name);
        }
    }
    #[test]
    fn robots_finish_everywhere() {
        for (i, l) in LEVELS.iter().enumerate() {
            let mut times = vec![];
            for hard in 0..3 {
                // Three laps, or one on the long tracks.
                let laps = if i < 16 { 3 } else { 1 };
                let mut r = Race::new(i, l.clone(), Setup { hard, laps, ..Setup::default() });
                let mut hits = 0;
                // The player's car is driven like the others here, but as fast as it can.
                while !r.over() && r.time < 400.0 {
                    let d = r.robot(0);
                    hits += r.step(&d).iter().filter(|e| **e == Event::Hit).count();
                }
                assert!(r.over(), "{} {hard}: {:?}", l.name, r.cars[0]);
                times.push((r.time as u32, r.place.unwrap(), hits));
                let t = r.time;
                while r.cars.iter().any(|c| c.end.is_none()) && r.time < t + 150.0 {
                    r.step(&Drive::default());
                }
                assert!(r.cars.iter().all(|c| c.end.is_some()), "{} {hard}", l.name);
            }
            println!("{:13} seconds, place, hits: {times:?}", l.name);
        }
    }
    #[test]
    fn ramps_are_for_jumping() {
        let mut flights = vec![];
        for i in 0..LEVELS.len() {
            let mut r = Race::new(i, LEVELS[i].clone(), Setup { bots: 0, ..Setup::default() });
            assert!(!r.ramps.is_empty(), "{i}");
            for ramp in r.ramps.clone() {
                let (p, d) = r.track.spot(ramp.s - 25.0);
                let q = right(d);
                let side = ramp.side;
                let c = Car { at: [p[0] + q[0] * side, p[1] + q[1] * side], go: [d[0] * 34.0, d[1] * 34.0], yaw: d[0].atan2(d[1]), done: ramp.s - 25.0, side, next: ((ramp.s - 25.0) / r.track.gap) as usize, ..Car::default() };
                (r.cars[0], r.time) = (c, 1.0);
                let (mut said, mut high) = (vec![], 0f32);
                for _ in 0..170 {
                    // Straight over the ramp, then on by itself.
                    let to = r.robot(0);
                    said.extend(r.step(&to));
                    high = high.max(r.cars[0].up);
                }
                let air = said.iter().find_map(|e| if let Event::Land(t) = e { Some(*t) } else { None });
                assert!(said.contains(&Event::Jump) && air.is_some_and(|a| a > 0.4) && high > 2.2, "{i} {ramp:?} {said:?} {high}");
                assert!(r.cars[0].air.is_none() && r.cars[0].up == 0.0 && r.cars[0].speed() > 20.0, "{i} {ramp:?} {:?}", r.cars[0]);
                flights.push((air.unwrap() * 10.0).round() / 10.0);
            }
        }
        println!("{} ramps, seconds in the air: {flights:?}", flights.len());
    }
    #[test]
    fn many_robots_and_things() {
        for (i, bots, laps) in [(0, 128, 2), (7, 128, 1), (12, 30, 1), (3, 5, 1), (9, 12, 1), (23, 128, 1)] {
            let mut r = Race::new(i, LEVELS[i].clone(), Setup { bots, laps, things: true, hard: 2, ..Setup::default() });
            assert!(r.cars.len() == bots + 1 && r.things.len() > 10);
            let t = std::time::Instant::now();
            let (mut n, mut knocks, mut wrecks) = (0, 0, 0);
            while !r.over() && r.time < 400.0 {
                let d = r.robot(0);
                knocks += r.step(&d).iter().filter(|e| matches!(e, Event::Knock(_))).count();
                wrecks += r.bumps.iter().filter(|b| b.wreck).count();
                n += 1;
            }
            let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
            assert!(r.over(), "{i}: {:?}", r.cars[0]);
            while r.cars.iter().any(|c| c.end.is_none()) && r.time < 600.0 {
                r.step(&Drive::default());
            }
            let left = r.cars.iter().filter(|c| c.end.is_none()).count();
            let dents = r.cars.iter().filter(|c| c.dents.iter().sum::<f32>() > 0.3).count();
            println!("{dents} with dents, {wrecks} crashes in {}: {bots} robots, {} of {} things hit, {knocks} by the first, place {:?}, {left} never came, {ms:.3} ms for a step", r.map.name, r.things.iter().filter(|x| x.hit).count(), r.things.len(), r.place);
            assert!(left == 0);
        }
    }
    #[test]
    fn back_in_the_rain_with_every_car() {
        for (i, l) in LEVELS.iter().enumerate() {
            let mut times = vec![];
            for (car, back, rain) in [(0, false, false), (1, false, false), (2, false, false), (3, false, false), (i % 4, true, true)] {
                let mut r = Race::new(i, l.clone(), Setup { car, back, rain, laps: 1, ..Setup::default() });
                let (mut pads, t) = (0, r.pads.len());
                while !r.over() && r.time < 300.0 {
                    let d = r.robot(0);
                    pads += r.step(&d).iter().filter(|e| **e == Event::Pad).count();
                }
                assert!(r.over() && (2..13).contains(&t) && r.plain.grip == l.grip, "{} {car} {back} {t}", l.name);
                assert!(r.order()[r.place.unwrap() - 1] == 0);
                times.push(((r.time * 10.0).round() / 10.0, pads));
            }
            println!("{:13} seconds and strips of each car, then back in the rain: {times:?}", l.name);
        }
        // Turned round twice it is the same again.
        let l = LEVELS[3].back().back();
        assert!(l.way == LEVELS[3].way);
    }
    /// Two cars on a straight, the first one a little behind the other, with these speeds.
    fn two(v: f32, w: f32, aside: f32) -> Race {
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 1, pads: false, ..Setup::default() });
        r.ramps.clear();
        let (d, q) = (r.track.spot(30.0).1, right(r.track.spot(30.0).1));
        for (i, (s, v, a)) in [(30.0, v, 0.0), (33.5, w, aside)].into_iter().enumerate() {
            let p = r.track.spot(s).0;
            r.cars[i] = Car { at: [p[0] + q[0] * a, p[1] + q[1] * a], go: [d[0] * v, d[1] * v], yaw: d[0].atan2(d[1]), done: s, side: a, next: (s / r.track.gap) as usize, ..Car::default() };
        }
        r.time = 1.0;
        r
    }
    #[test]
    fn hits_turn_and_throw_cars() {
        let gas = Drive { gas: true, ..Drive::default() };
        // A push from behind, a little to the side: both turn, nobody flies.
        let mut r = two(32.0, 24.0, 1.1);
        let mut most = [0f32; 2];
        for _ in 0..45 {
            r.step(&gas);
            (0..2).for_each(|i| most[i] = most[i].max(r.cars[i].spin.abs()));
        }
        println!("turned by {most:?}, dents {:?} {:?}", r.cars[0].dents, r.cars[1].dents);
        assert!(most[1] > 0.5 && r.cars.iter().all(|c| c.wreck == 0.0) && r.cars[0].dents[0] > 0.0 && r.cars[1].dents[1] > 0.0);
        // The same with a boost throws the other one over, and fills the tank.
        let mut r = two(42.0, 30.0, 0.4);
        r.cars[0].boost = 2.0;
        let (mut said, mut high, mut turned, mut down, mut pieces) = (vec![], 0f32, 0f32, 0.0, 0);
        for k in 0..360 {
            let now = r.step(&gas);
            // Later, nobody steers.
            if k < 60 {
                said.extend(now);
                pieces += r.bumps.iter().filter(|b| b.wreck).count();
            }
            let c = &r.cars[1];
            (high, turned) = (high.max(c.up), turned.max(c.tumble.abs()));
            if c.wreck > 0.0 {
                down += STEP;
            }
        }
        println!("{said:?} {pieces} thrown {high} m high, turned over by {turned}, {down} s");
        assert!(said.contains(&Event::Takedown(1)) && !said.contains(&Event::Crash) && pieces == 1);
        assert!((0.8..4.0).contains(&high) && turned > 4.0 && (1.0..3.5).contains(&down));
        let c = &r.cars[1];
        let (road, v) = (r.track.dir[c.next], c.speed());
        assert!(c.wreck == 0.0 && c.tumble == 0.0 && c.up == 0.0 && dot(c.front(), road) > 0.5 && v > 5.0, "{c:?}");
        // Without crashes the same hit only pushes.
        let mut r = two(42.0, 30.0, 0.4);
        r.setup.crash = false;
        r.cars[0].boost = 2.0;
        (0..120).for_each(|_| assert!(!r.step(&gas).iter().any(|e| matches!(e, Event::Takedown(_)))));
        assert!(r.cars.iter().all(|c| c.tumble == 0.0 && c.dents == [0.0; 4]));
    }
    /// The second car right beside the first one, and the first steering into it.
    fn beside(v: f32, w: f32, boost: f32, crash: bool) -> (Race, Vec<Event>, f32) {
        let mut r = two(v, w, 0.0);
        r.setup.crash = crash;
        let d = r.track.spot(30.0).1;
        let q = right(d);
        r.cars[1].at = [r.cars[0].at[0] + q[0] * 2.9 + d[0] * 0.5, r.cars[0].at[1] + q[1] * 2.9 + d[1] * 0.5];
        (r.cars[1].done, r.cars[1].side, r.cars[1].next) = (30.5, 2.9, r.cars[0].next);
        r.cars[0].boost = boost;
        let (mut said, mut away) = (vec![], 0f32);
        for k in 0..50 {
            said.extend(r.step(&Drive { gas: true, steer: if k > 18 { 0.0 } else { 1.0 }, ..Drive::default() }));
            away = away.max(dot(r.cars[1].go, q));
        }
        (r, said, away)
    }
    #[test]
    fn the_faster_one_shoves_others_aside() {
        let down = Event::Takedown(1);
        let (_, said, slow) = beside(30.0, 31.0, 0.0, true);
        assert!(!said.contains(&down));
        let (r, said, fast) = beside(34.0, 31.0, 0.0, true);
        assert!(!said.contains(&down) && r.cars[1].dents.iter().sum::<f32>() > 0.0, "{said:?}");
        let (r, said, boost) = beside(34.0, 31.0, 1.5, true);
        assert!(said.contains(&down) && r.cars[0].wreck == 0.0 && r.cars[1].wreck > 0.0, "{said:?}");
        let (r, _, gentle) = beside(34.0, 31.0, 1.5, false);
        println!("to the side: slower {slow}, faster {fast}, with a boost {boost}, without crashes {gentle}");
        assert!(fast > slow + 2.0 && boost > slow + 2.0 && gentle > 4.0 && r.cars[1].wreck == 0.0);
    }
    #[test]
    fn boulders_throw_over_and_the_rail_does_not() {
        let mut r = two(40.0, 0.0, 0.0);
        r.cars.truncate(1);
        // Almost straight into the rail.
        r.cars[0].yaw += 0.9;
        let f = r.cars[0].front();
        r.cars[0].go = [f[0] * 38.0, f[1] * 38.0];
        let said: Vec<_> = (0..60).flat_map(|_| r.step(&Drive { gas: true, ..Drive::default() })).collect();
        assert!(!said.contains(&Event::Crash) && r.cars[0].tumble == 0.0 && r.cars[0].speed() > 12.0, "{said:?} {:?}", r.cars[0]);
        let mut r = two(36.0, 0.0, 0.0);
        r.cars.truncate(1);
        let (p, _) = r.track.spot(50.0);
        r.things.push(Thing { kind: Kind::Boulder, at: p, s: 50.0, side: 0.0, hit: false, up: 0.0, go: [0.0; 2], rise: 0.0, turn: 0.0, tip: 0.0 });
        let mut over = false;
        let said: Vec<_> = (0..240).flat_map(|_| {
            over |= r.cars[0].over;
            r.step(&Drive { gas: true, ..Drive::default() })
        }).collect();
        assert!(said.contains(&Event::Crash) && over && r.cars[0].done > 52.0, "{said:?} {:?}", r.cars[0]);
    }
    #[test]
    fn a_knockout_does_not_push_who_did_it() {
        let gas = Drive { gas: true, ..Drive::default() };
        // From behind and a little beside it, compared with an empty road.
        let mut r = two(44.0, 30.0, 0.8);
        r.cars[0].boost = 2.0;
        let mut alone = r.clone();
        alone.cars.truncate(1);
        let (mut down, mut off, mut slower) = (false, 0f32, 0f32);
        for _ in 0..90 {
            down |= r.step(&gas).contains(&Event::Takedown(1));
            alone.step(&gas);
            let (a, b) = (&r.cars[0], &alone.cars[0]);
            off = off.max(len(minus(a.at, b.at))).max(wrap(a.yaw - b.yaw).abs());
            slower = slower.max(b.speed() - a.speed());
        }
        println!("knocked out: {down}, pushed by {off} m, slower by {slower}");
        assert!(down && off < 0.6 && slower < 0.6);
        // From the side.
        let (r, said, _) = beside(34.0, 31.0, 1.5, true);
        assert!(said.contains(&Event::Takedown(1)) && r.cars[0].spin.abs() < 0.01);
    }
    #[test]
    fn it_steers_in_the_air() {
        let mut ways = vec![];
        for steer in [-1.0, 0.0, 1.0] {
            let mut r = two(40.0, 0.0, 0.0);
            r.cars.truncate(1);
            let c = &mut r.cars[0];
            (c.air, c.up, c.rise) = (Some(0.0), 1.9, 7.0);
            // Without rails in reach.
            let (yaw, q) = (c.yaw, right(c.front()));
            let from = c.at;
            r.map.half = 60.0;
            let mut n = 0;
            while r.cars[0].air.is_some() && n < 200 {
                r.step(&Drive { gas: true, steer, ..Drive::default() });
                n += 1;
            }
            let c = &r.cars[0];
            ways.push((wrap(c.yaw - yaw), dot(minus(c.at, from), q), c.slip().abs(), len(c.go)));
        }
        println!("turned, to the side, slip and speed after a jump: {ways:?}");
        assert!(ways[2].0 > 0.6 && ways[0].0 < -0.6 && ways[2].1 > 4.0 && ways[0].1 < -4.0 && ways[1].0.abs() < 0.01);
        assert!(ways.iter().all(|w| w.2 < 0.1 && w.3 > 37.0));
    }
    #[test]
    fn it_gets_faster_until_it_turns() {
        let mut r = two(40.0, 0.0, 0.0);
        r.cars.truncate(1);
        let gas = Drive { gas: true, ..Drive::default() };
        let (l, t) = (LEVELS[0].clone(), r.track.clone());
        // An endless straight: always back to the middle of the road.
        let go = |c: &mut Car, d: &Drive, n: usize| {
            for _ in 0..n {
                (c.at, c.air, c.up) = (t.spot(c.done).0, None, 0.0);
                c.step(d, &l, &t, &[], 1.0);
            }
            c.speed()
        };
        let c = &mut r.cars[0];
        let v: Vec<f32> = (0..8).map(|_| go(c, &gas, 60)).collect();
        let fast = c.pace;
        let drift = { let mut c = c.clone(); go(&mut c, &Drive { steer: 1.0, drift: true, ..gas }, 90); c.pace };
        let w = go(c, &Drive { steer: 1.0, ..gas }, 90);
        println!("each second {v:?}, then turning {w}, pace {fast} -> {}, drifting {drift}", c.pace);
        assert!(v.windows(2).skip(1).all(|v| v[1] > v[0] + 0.3) && w < v[7] - 4.0 && c.pace < fast - 4.0 && drift > c.pace + 1.0);
        go(c, &gas, 60 * 60);
        assert!(c.pace == PACE[2]);
    }
    #[test]
    fn a_strip_gives_a_boost() {
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 0, ..Setup::default() });
        let pad = r.pads[0];
        let s = pad.s - 12.0;
        let (p, d) = r.track.spot(s);
        let q = right(d);
        r.cars[0] = Car { at: [p[0] + q[0] * pad.side, p[1] + q[1] * pad.side], go: [d[0] * 30.0, d[1] * 30.0], yaw: d[0].atan2(d[1]), done: s, side: pad.side, next: (s / r.track.gap) as usize, ..Car::default() };
        r.time = 1.0;
        let said: Vec<_> = (0..70).flat_map(|_| r.step(&Drive { gas: true, ..Drive::default() })).collect();
        assert!(said.iter().filter(|e| **e == Event::Pad).count() == 1 && r.cars[0].speed() > 38.0, "{said:?} {}", r.cars[0].speed());
    }
    #[test]
    fn without_drift_and_alone() {
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 0, drift: false, laps: 1, ..Setup::default() });
        let mut said = vec![];
        while !r.over() && r.time < 100.0 {
            let d = Drive { drift: true, ..r.robot(0) };
            said.extend(r.step(&d));
        }
        assert!(r.place == Some(1) && !said.contains(&Event::Drift) && said.contains(&Event::Finish(1)) && r.points == 0.0);
    }
    #[test]
    fn own_maps() {
        let m = OwnMap::default();
        let t = Track::new(&m.level());
        assert!(m.whole() && m.trouble(&t).1.is_none() && t.ramps(&m.level()).is_empty());
        let back: OwnMap = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert!(back == m && serde_json::from_str::<OwnMap>("{}").unwrap().whole());
        // Through itself, too small, and nonsense.
        let eight = OwnMap { way: vec![(-10.0, -10.0), (10.0, 10.0), (10.0, -10.0), (-10.0, 10.0)], ..m.clone() };
        assert!(eight.trouble(&Track::new(&eight.level())).1.is_some_and(|t| t.contains("close")));
        let small = OwnMap { way: vec![(0.0, 0.0), (0.0, 3.0), (3.0, 3.0), (3.0, 0.0)], ..m.clone() };
        assert!(small.trouble(&Track::new(&small.level())).1.is_some());
        assert!(!OwnMap { biome: 99, ..m.clone() }.whole() && !OwnMap { way: vec![(f32::NAN, 0.0); 5], ..m.clone() }.whole() && !OwnMap { way: vec![], ..m.clone() }.whole());
        // Everything that comes with the game would pass, too.
        for l in &LEVELS {
            let m = OwnMap { way: l.way.to_vec(), half: l.half, ..m.clone() };
            assert!(l.biome < BIOMES.len() && m.trouble(&Track::new(l)).1.is_none(), "{}", l.name);
        }
        // A whole race, with a ramp and things, on a short one.
        let m = OwnMap { ramps: vec![0.1.into()], boosts: vec![0.4.into()], biome: 9, ..m };
        let mut r = Race::new(1001, m.level(), Setup { bots: 128, laps: 1, things: true, ..Setup::default() });
        while !r.over() && r.time < 300.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        assert!(r.over() && r.ramps.len() == 1 && r.pads.len() == 1);
    }
    /// A car on a flat and straight part of the first track, and what it does for some steps.
    fn alone(ramps: Vec<Ramp>, pads: Vec<Ramp>, v: f32, steps: usize) -> (f32, f32, Vec<Event>) {
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 0, ..Setup::default() });
        let s = 20.0;
        let (p, d) = r.track.spot(s);
        r.cars[0] = Car { at: p, go: [d[0] * v, d[1] * v], yaw: d[0].atan2(d[1]), done: s, next: (s / r.track.gap) as usize, ..Car::default() };
        (r.ramps, r.pads, r.time) = (ramps, pads, 1.0);
        let (mut fast, mut high, mut said) = (0.0f32, 0.0f32, vec![]);
        for _ in 0..steps {
            said.extend(r.step(&Drive { gas: true, ..Drive::default() }));
            (fast, high) = (fast.max(r.cars[0].speed()), high.max(r.cars[0].up));
        }
        (fast, high, said)
    }
    #[test]
    fn five_sizes_and_speeds() {
        let all = |kind: usize, ramp: bool| -> Vec<(f32, f32)> {
            (0..5)
                .map(|size| {
                    let it = vec![Ramp { s: 30.0, side: 0.0, size, kind }];
                    let (a, b, said) = if ramp { alone(it, vec![], 36.0, 90) } else { alone(vec![], it, 30.0, 70) };
                    assert!(ramp || said.iter().filter(|e| **e == Event::Pad).count() == 1, "{kind} {size} {said:?}");
                    (a, b)
                })
                .collect()
        };
        let (ramps, strips, gates, jumps) = (all(0, true), all(0, false), all(1, false), all(2, false));
        println!("ramps {ramps:?}\nstrips {strips:?}\ngates {gates:?}\njumps {jumps:?}");
        assert!(ramps.windows(2).all(|w| w[1].1 > w[0].1 + 0.4) && jumps.windows(2).all(|w| w[1].1 > w[0].1 + 0.4));
        assert!(strips.windows(2).all(|w| w[1].0 > w[0].0 + 1.0) && gates.windows(2).all(|w| w[1].0 > w[0].0 + 1.0));
        // A gate catches who flies over a ramp, a strip does not.
        let ramp = || vec![Ramp { s: 30.0, side: 0.0, size: 1, kind: 0 }];
        let over = |kind| alone(ramp(), vec![Ramp { s: 48.0, side: 0.0, size: 1, kind }], 36.0, 60).2.contains(&Event::Pad);
        assert!(over(1) && !over(0));
    }
    #[test]
    fn up_and_down() {
        let mut m = OwnMap::default();
        for (i, up) in [(1, 20.0), (2, 30.0), (4, -20.0)] {
            m.set_up(i, up);
        }
        let t = Track::new(&m.level());
        let (low, high) = t.up.iter().fold((0.0f32, 0.0f32), |a, u| (a.0.min(*u), a.1.max(*u)));
        assert!(m.whole() && m.trouble(&t).1.is_none() && high > 25.0 && low < -15.0, "{low} {high} {:?}", m.trouble(&t).1);
        // The land goes along with the road, and is flat again far away.
        let g = Lift::new(&t).unwrap();
        let most = t.at.iter().zip(&t.up).map(|(a, u)| (g.at(a[0], a[1]) - u).abs()).fold(0.0, f32::max);
        println!("from {low} to {high}, land {most} m beside it");
        assert!(most < 1.5 && g.at(5000.0, 0.0) == 0.0 && Lift::new(&Track::new(&OwnMap::default().level())).is_none());
        // Uphill is slower than downhill.
        let after = |up: bool| {
            let mut r = Race::new(1001, m.level(), Setup { bots: 0, pads: false, ..Setup::default() });
            let n = r.track.at.len();
            let sum = |i: usize| (0..20).map(|k| r.track.slope((i + k) % n)).sum::<f32>();
            let i = (0..n).max_by(|a, b| (sum(*a) * if up { 1.0 } else { -1.0 }).total_cmp(&(sum(*b) * if up { 1.0 } else { -1.0 }))).unwrap();
            let (p, d) = (r.track.at[i], r.track.dir[i]);
            r.cars[0] = Car { at: p, go: d.map(|d| d * 25.0), yaw: d[0].atan2(d[1]), done: i as f32 * r.track.gap, next: i, ..Car::default() };
            r.time = 1.0;
            (0..60).for_each(|_| { let d = Drive { gas: true, brake: false, ..r.robot(0) }; r.step(&d); });
            r.cars[0].speed()
        };
        println!("up {} down {}", after(true), after(false));
        assert!(after(true) + 3.0 < after(false));
        // Too steep is said, points come and go with their heights, and the other way round it is the same road.
        let mut wall = m.clone();
        (wall.set_up(0, -40.0), wall.set_up(1, 40.0));
        assert!(wall.trouble(&Track::new(&wall.level())).1.is_some_and(|t| t.contains("steep")));
        m.insert(2, (-7.0, 10.0), 24.6);
        assert!(m.up(2) == 25.0 && m.up(3) == 30.0);
        m.remove(2);
        assert!(m.up(2) == 30.0 && m.way.len() == 7 && !OwnMap { ups: vec![99.0], ..m.clone() }.whole());
        let b = m.level().back();
        assert!(b.ups[6] == 20.0 && b.ups[0] == 0.0);
        // Everybody gets around, also with things and the steepest bits.
        let mut r = Race::new(1001, m.level(), Setup { bots: 40, laps: 1, things: true, ..Setup::default() });
        while !r.over() && r.time < 300.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        assert!(r.over());
    }
    #[test]
    fn as_many_as_you_like() {
        let mut m = OwnMap::default();
        for i in 0..300 {
            OwnMap::put(&mut m.ramps, Put { at: i as f32 / 300.0, size: (i % 5) as u8, kind: 0 }, 0.001);
            OwnMap::put(&mut m.boosts, Put { at: (i as f32 + 0.5) / 300.0, size: (i % 5) as u8, kind: (i % 3) as u8 }, 0.001);
        }
        assert!(m.whole() && m.ramps.len() == 300 && m.boosts.len() == 300);
        let back: OwnMap = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert!(back == m);
        // The same again takes it away, another size changes it.
        OwnMap::put(&mut m.ramps, Put { at: 0.0, size: 0, kind: 0 }, 0.001);
        OwnMap::put(&mut m.boosts, Put { at: 0.5 / 300.0, size: 4, kind: 1 }, 0.001);
        assert!(m.ramps.len() == 299 && m.boosts.len() == 300 && m.boosts[0].size == 4 && m.boosts[0].kind == 1);
        // Maps from before: only places.
        let old: OwnMap = serde_json::from_str(r#"{"ramps":[0.1,0.5],"boosts":[0.25]}"#).unwrap();
        assert!(old.whole() && old.ramps == vec![0.1.into(), 0.5.into()] && old.boosts[0].size == 1 && old.ups.is_empty());
        let mut r = Race::new(1001, m.level(), Setup { bots: 60, laps: 1, ..Setup::default() });
        while !r.over() && r.time < 400.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        println!("with 600 of them: {} s", r.time);
        assert!(r.over());
    }
    #[test]
    fn own_maps_of_every_size() {
        let m = OwnMap { ramps: vec![0.1.into()], boosts: vec![0.4.into()], ..OwnMap::default() };
        let long = Track::new(&m.level()).long();
        let mut big = m.clone();
        big.resize(SIZES[SIZES.len() - 1].1);
        let t = Track::new(&big.level());
        println!("{long} m, then {} m", t.long());
        assert!(big.whole() && big.trouble(&t).1.is_none() && t.long() > long * 3.9 && big.ramps == m.ramps);
        let now = std::time::Instant::now();
        let n = 80;
        let round = OwnMap { way: (0..n).map(|i| { let a = i as f32 / n as f32 * 6.2831; let d = if i % 2 == 0 { 117.0 } else { 90.0 }; (a.sin() * d, a.cos() * d) }).collect(), ..big.clone() };
        let t = Track::new(&round.level());
        println!("{} m, {:?}, {:?}", t.long(), round.trouble(&t).1, now.elapsed());
        assert!(round.whole());
        big.resize(m.size);
        assert!(big.way.iter().zip(&m.way).all(|(a, b)| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 0.01));
        // Maps from before sizes, and points outside.
        let old: OwnMap = serde_json::from_str(r#"{"id":3,"way":[[-27.0,-6.0],[-10.0,6.0],[-3.0,13.0],[7.0,11.0]]}"#).unwrap();
        assert!(old.whole() && old.size == EDGE && !OwnMap { size: 16.0, ..old.clone() }.whole() && !OwnMap { size: 900.0, ..old }.whole());
        let mut r = Race::new(1001, { big.resize(120.0); big.level() }, Setup { bots: 20, laps: 1, things: true, ..Setup::default() });
        while !r.over() && r.time < 300.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        assert!(r.over() && r.ramps.len() == 1);
    }
    #[test]
    fn a_drift_slides_and_gives_a_boost() {
        let mut r = Race::quick(0, 0);
        r.time = 0.0;
        r.cars.truncate(1);
        let gas = Drive { gas: true, ..Drive::default() };
        (0..180).for_each(|_| drop(r.step(&Drive { steer: r.robot(0).steer, ..gas })));
        let (v, yaw) = (r.cars[0].speed(), r.cars[0].yaw);
        assert!(v > 24.0, "{v}");
        // In the open, so that no rail stops it.
        r.cars[0].at = r.track.spot(r.cars[0].done).0;
        let mut said = vec![];
        let mut most = 0f32;
        for _ in 0..85 {
            said.extend(r.step(&Drive { steer: 1.0, drift: true, ..gas }));
            most = most.max(r.cars[0].slip());
            if said.contains(&Event::Charged(1)) {
                break;
            }
        }
        println!("slip {most}, speed {} after {v}, turned {}", r.cars[0].speed(), wrap(r.cars[0].yaw - yaw));
        assert!(said.contains(&Event::Drift) && said.contains(&Event::Charged(1)));
        assert!((0.3..1.2).contains(&most) && len(r.cars[0].go) > v * 0.75 && r.points > 5.0);
        let v = len(r.cars[0].go);
        r.cars[0].at = r.track.spot(r.cars[0].done).0;
        assert!((0..12).any(|_| r.step(&gas).contains(&Event::Boost(1))) && r.cars[0].boost > 0.5);
        (0..9).for_each(|_| drop(r.step(&Drive { steer: -1.0, ..gas })));
        assert!(r.cars[0].speed() > v, "{} after {v}", r.cars[0].speed());
    }
    #[test]
    fn nobody_sticks_to_the_rail() {
        // Gas alone, without steering: slow, but it never stands still for long.
        for (level, crash) in (0..LEVELS.len()).flat_map(|l| [(l, false), (l, true)]) {
            let mut r = Race::new(level, LEVELS[level].clone(), Setup { crash, ..Setup::default() });
            let gas = Drive { gas: true, ..Drive::default() };
            let (mut slow, mut most, mut hits) = (0.0f32, 0.0f32, 0);
            while r.time < 25.0 {
                hits += r.step(&gas).iter().filter(|e| **e == Event::Hit).count();
                slow = if r.time > 3.0 && r.cars[0].speed() < 6.0 { slow + STEP } else { 0.0 };
                most = most.max(slow);
            }
            println!("{}: {most:.1} s almost standing, {hits} hits, {:.0} m", LEVELS[level].name, r.cars[0].done);
            assert!(most < if crash { 3.0 } else { 1.5 } && r.cars[0].done > 200.0, "{} {most} {}", LEVELS[level].name, r.cars[0].done);
        }
    }
    #[test]
    fn grass_is_slow_and_the_start_counts() {
        let mut r = Race::quick(0, 1);
        let gas = Drive { gas: true, ..Drive::default() };
        let said: Vec<_> = (0..185).flat_map(|_| r.step(&gas)).collect();
        assert_eq!(said[..4], [Event::Count(3), Event::Count(2), Event::Count(1), Event::Go]);
        assert!(r.cars[0].speed() > 0.5 && r.rank(0) == 6);
        r.cars[0].side = 12.0;
        r.cars.truncate(1);
        let (p, d) = r.track.spot(40.0);
        let q = right(d);
        (r.cars[0].at, r.cars[0].next, r.cars[0].done) = ([p[0] + q[0] * 11.0, p[1] + q[1] * 11.0], (40.0 / r.track.gap) as usize, 40.0);
        for _ in 0..300 {
            let (_, d) = r.track.spot(r.cars[0].done);
            r.cars[0].yaw = d[0].atan2(d[1]);
            r.step(&gas);
        }
        assert!(r.cars[0].speed() < 20.0, "{}", r.cars[0].speed());
    }

    /// How much faster the best robots come round than the hard ones, on every kind of track.
    #[test]
    fn the_best_robots_are_the_fastest() {
        for level in [0, 3, 6, 9, 12, 15, 18, 23] {
            let t: Vec<f32> = [1, 2, 3, 4].map(|hard| {
                let mut r = Race::new(level, LEVELS[level].clone(), Setup { hard, bots: 3, laps: 1, ..Setup::default() });
                // The player stays at the start, far away.
                while r.cars[1].end.is_none() && r.time < 400.0 {
                    r.step(&Drive::default());
                    r.cars[0].done = r.cars[1].done.min(r.track.long() - 50.0);
                }
                r.time
            }).to_vec();
            println!("{level}: normal {:.1}, hard {:.1}, extreme {:.1}, insane {:.1} s", t[0], t[1], t[2], t[3]);
            assert!(t[3] < t[2] * 0.97 && t[2] < t[1] * 0.97 && t[1] < t[0], "{level} {t:?}");
        }
    }
    /// A row of cars: the first one that is hit slides into the next, and so on. Nobody turns over, and who began it drives on.
    #[test]
    fn slides_spread() {
        let gas = Drive { gas: true, ..Drive::default() };
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 4, pads: false, slide: true, ..Setup::default() });
        r.time = 1.0;
        for i in 0..5 {
            let s = 20.0 + [0.0, 6.0, 11.0, 16.0, 21.0][i];
            let (p, d) = r.track.spot(s);
            let v = if i == 0 { 38.0 } else { 14.0 };
            r.cars[i] = Car { at: p, go: d.map(|d| d * v), yaw: d[0].atan2(d[1]), done: s, next: (s / r.track.gap) as usize, flat: true, boost: if i == 0 { 1.0 } else { 0.0 }, ..Car::default() };
        }
        let (mut down, mut spun, mut mine) = (0, 0f32, false);
        for _ in 0..240 {
            down += r.step(&gas).iter().filter(|e| matches!(e, Event::Takedown(_))).count();
            mine |= r.cars[0].wreck > 0.0;
            spun = r.cars.iter().map(|c| c.spin.abs()).fold(spun, f32::max);
            assert!(r.cars.iter().all(|c| c.tumble == 0.0 && c.up < 2.0));
        }
        println!("{down} slid, turning by {spun}, {mine}, {:?}", r.cars.iter().map(|c| (c.done as i32, c.dents.iter().sum::<f32>(), c.safe)).collect::<Vec<_>>());
        assert!(down >= 2 && !mine && spun > 3.0);
        assert!(r.cars.iter().all(|c| c.wreck == 0.0 || c.slides()));
        // They drive on afterwards.
        (0..300).for_each(|_| drop(r.step(&gas)));
        assert!(r.cars[1..].iter().any(|c| c.speed() > 15.0));
    }
    /// One crash and out: cars leave the road one after the other, and everybody has a place of their own.
    #[test]
    fn one_crash_and_out() {
        for slide in [false, true] {
            let (mut fewer, mut outs) = (0, 0);
            for level in [0, 7, 11] {
                let mut r = Race::new(level, LEVELS[level].clone(), Setup { bots: 40, hard: 3, things: true, once: true, slide, laps: 1, ..Setup::default() });
                while !r.over() && r.time < 200.0 {
                    let d = r.robot(0);
                    for e in r.step(&d) {
                        if let Event::Out(p) = e {
                            outs += 1;
                            assert!(p == r.rank(0) && r.cars[0].end.is_none() && p > r.cars.iter().filter(|c| c.out.is_none()).count());
                        }
                    }
                }
                fewer += r.cars.iter().filter(|c| c.gone()).count();
                assert!(r.over() && r.cars.iter().all(|c| c.out.is_none() || c.end.is_none()));
            }
            println!("slide {slide}: {fewer} out in three races, the player {outs} times");
            assert!(fewer > 3);
        }
        // The player is out, or alone on the road.
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 2, once: true, ..Setup::default() });
        r.time = 1.0;
        let mut a = r.clone();
        a.cars[0].crash([1.0, 0.0], 20.0);
        let said: Vec<_> = (0..300).flat_map(|_| a.step(&Drive::default())).collect();
        assert!(said.contains(&Event::Out(3)) && a.place == Some(3) && a.cars[0].end.is_none(), "{said:?}");
        (1..3).for_each(|i| assert!(r.cars[i].crash([1.0, 0.0], 20.0)));
        let said: Vec<_> = (0..300).flat_map(|_| r.step(&Drive::default())).collect();
        assert!(said.contains(&Event::Finish(1)) && r.cars[0].end.is_none(), "{said:?}");
        // Without crashes, neither counts.
        let r = Race::new(0, LEVELS[0].clone(), Setup { crash: false, once: true, slide: true, ..Setup::default() });
        assert!(!r.setup.once && !r.setup.slide);
    }
}
