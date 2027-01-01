//! The rules of the race: ten tracks, six cars, and drifting that charges a boost.

pub const STEP: f32 = 1.0 / 60.0;
pub const CARS: usize = 6;
pub const LAPS: u32 = 3;
/// Beside the road there is this much room before the rail.
pub const ROOM: f32 = 7.0;
/// Seconds of counting before the start.
pub const COUNT: f32 = 3.0;
const TOP: f32 = 40.0;
/// So long a drift has to be for a small and a large boost.
pub const CHARGE: [f32; 2] = [0.7, 1.6];

pub struct Level {
    pub name: &'static str,
    /// Its biome, as in the game with the rolling rock.
    pub biome: usize,
    /// Half of the width of the road.
    pub half: f32,
    /// How high its hills are, and how well the tyres hold.
    pub hills: f32,
    pub grip: f32,
    /// In tens of metres, round and round. The start is at the first one, towards the second.
    way: &'static [(f32, f32)],
}
pub const LEVELS: [Level; 10] = [
    Level { name: "Green ring", biome: 0, half: 7.5, hills: 5.0, grip: 1.0, way: &[(0.0, 0.0), (0.0, 12.0), (4.0, 20.0), (12.0, 22.0), (19.0, 17.0), (18.0, 9.0), (22.0, 2.0), (17.0, -6.0), (7.0, -9.0), (1.0, -7.0)] },
    Level { name: "Golden woods", biome: 1, half: 7.0, hills: 8.0, grip: 1.0, way: &[(0.0, 0.0), (0.0, 10.0), (-5.0, 17.0), (-1.0, 25.0), (9.0, 24.0), (12.0, 16.0), (19.0, 14.0), (24.0, 6.0), (20.0, -4.0), (11.0, -5.0), (3.0, -8.0)] },
    Level { name: "Dune run", biome: 2, half: 8.0, hills: 11.0, grip: 0.9, way: &[(0.0, 0.0), (0.0, 14.0), (7.0, 22.0), (18.0, 20.0), (21.0, 11.0), (30.0, 9.0), (36.0, 1.0), (31.0, -9.0), (20.0, -8.0), (12.0, -13.0), (3.0, -10.0)] },
    Level { name: "Frozen bay", biome: 3, half: 8.0, hills: 5.0, grip: 0.62, way: &[(0.0, 0.0), (0.0, 11.0), (6.0, 17.0), (13.0, 13.0), (20.0, 17.0), (28.0, 13.0), (27.0, 3.0), (18.0, 1.0), (17.0, -8.0), (8.0, -12.0), (1.0, -8.0)] },
    Level { name: "Palm coast", biome: 4, half: 7.0, hills: 7.0, grip: 1.0, way: &[(0.0, 0.0), (0.0, 9.0), (-6.0, 15.0), (-4.0, 24.0), (5.0, 26.0), (9.0, 18.0), (16.0, 18.0), (20.0, 26.0), (29.0, 24.0), (30.0, 14.0), (22.0, 9.0), (24.0, 0.0), (16.0, -7.0), (5.0, -8.0)] },
    Level { name: "Lava fields", biome: 5, half: 7.0, hills: 9.0, grip: 0.95, way: &[(0.0, 0.0), (0.0, 13.0), (8.0, 15.0), (10.0, 24.0), (19.0, 27.0), (26.0, 20.0), (20.0, 12.0), (25.0, 4.0), (21.0, -6.0), (12.0, -2.0), (6.0, -9.0)] },
    Level { name: "Hairpin hill", biome: 0, half: 7.0, hills: 12.0, grip: 1.0, way: &[(0.0, 0.0), (0.0, 16.0), (5.0, 22.0), (10.0, 16.0), (10.0, 5.0), (15.0, -1.0), (20.0, 5.0), (20.0, 16.0), (25.0, 22.0), (30.0, 16.0), (30.0, -2.0), (24.0, -11.0), (10.0, -11.0), (2.0, -8.0)] },
    Level { name: "Canyon", biome: 2, half: 6.5, hills: 14.0, grip: 0.95, way: &[(0.0, 0.0), (0.0, 12.0), (-8.0, 16.0), (-10.0, 25.0), (-2.0, 30.0), (8.0, 27.0), (12.0, 19.0), (21.0, 22.0), (29.0, 17.0), (26.0, 8.0), (16.0, 7.0), (14.0, -2.0), (21.0, -9.0), (14.0, -16.0), (4.0, -11.0)] },
    Level { name: "Snow pass", biome: 3, half: 7.0, hills: 15.0, grip: 0.68, way: &[(0.0, 0.0), (0.0, 15.0), (7.0, 21.0), (5.0, 31.0), (14.0, 35.0), (21.0, 28.0), (16.0, 19.0), (24.0, 13.0), (33.0, 17.0), (38.0, 8.0), (30.0, 1.0), (20.0, 3.0), (13.0, -4.0), (6.0, -10.0)] },
    Level { name: "Grand tour", biome: 1, half: 7.0, hills: 12.0, grip: 1.0, way: &[(0.0, 0.0), (0.0, 18.0), (-8.0, 24.0), (-6.0, 34.0), (5.0, 36.0), (10.0, 28.0), (19.0, 29.0), (24.0, 37.0), (34.0, 35.0), (35.0, 25.0), (26.0, 19.0), (30.0, 10.0), (40.0, 7.0), (40.0, -4.0), (30.0, -9.0), (20.0, -4.0), (12.0, -12.0), (3.0, -11.0)] },
];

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
    /// From one point to the next.
    pub gap: f32,
}
impl Track {
    pub fn new(l: &Level) -> Track {
        let p: Vec<At> = l.way.iter().map(|(x, z)| [x * 10.0, z * 10.0]).collect();
        let n = p.len();
        let mut fine = vec![];
        for i in 0..n {
            let [a, b, c, d] = [p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]];
            for k in 0..60 {
                let t = k as f32 / 60.0;
                fine.push([0, 1].map(|j| 0.5 * (2.0 * b[j] + (c[j] - a[j]) * t + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)));
            }
        }
        let m = fine.len();
        let all: f32 = (0..m).map(|i| len(minus(fine[(i + 1) % m], fine[i]))).sum();
        let count = (all / 2.0).round() as usize;
        let gap = all / count as f32;
        let (mut at, mut gone) = (vec![], 0.0);
        for i in 0..m {
            let (a, b) = (fine[i], fine[(i + 1) % m]);
            let l = len(minus(b, a));
            while at.len() < count && at.len() as f32 * gap < gone + l {
                let t = (at.len() as f32 * gap - gone) / l;
                at.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
            gone += l;
        }
        let n = at.len();
        // Sharp corners become rounder, so that the rail inside them has room.
        for _ in 0..90 {
            at = (0..n).map(|i| [0, 1].map(|j| (at[(i + n - 1) % n][j] + 2.0 * at[i][j] + at[(i + 1) % n][j]) / 4.0)).collect();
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
        Track { at, dir, bend, gap }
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
    /// The point of the road next to it, how far it has come, and how far it is to the right.
    pub next: usize,
    pub done: f32,
    pub side: f32,
    /// How far its wheels have turned.
    pub wheel: f32,
    pub end: Option<f32>,
}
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
    /// 0, or which boost the drift has earned so far.
    pub fn earned(&self) -> usize {
        CHARGE.iter().filter(|c| self.held >= **c).count()
    }

    /// Returns whether it hit the rail. `best`: how fast this one can be, 1 for a good driver.
    fn step(&mut self, d: &Drive, l: &Level, t: &Track, best: f32) -> bool {
        let off = self.side.abs() > l.half + 0.6;
        let (f, r) = (self.front(), right(self.front()));
        let (mut ahead, mut across) = (dot(self.go, f), dot(self.go, r));
        let slip = self.slip();
        self.steer += (d.steer.clamp(-1.0, 1.0) - self.steer).clamp(-7.0 * STEP, 7.0 * STEP);

        if d.drift && self.drift == 0.0 && d.steer.abs() > 0.3 && ahead > 12.0 {
            self.drift = d.steer.signum();
            self.held = 0.0;
        } else if self.drift != 0.0 && (!d.drift || ahead < 8.0) {
            self.boost = self.boost.max([0.0, 0.8, 1.7][self.earned()]);
            self.drift = 0.0;
            self.held = 0.0;
        }
        let turn = if self.drift != 0.0 {
            // Steering opens and closes the curve, but it always goes on.
            self.held += STEP * if off { 0.0 } else { 1.0 };
            self.drift * (1.0 + 0.72 * self.steer * self.drift)
        } else {
            let hold = 0.55 + 0.45 * l.grip;
            self.steer * 1.85 * (ahead / 9.0).clamp(-1.0, 1.0) * (1.0 - 0.3 * (ahead / TOP).clamp(0.0, 1.0)) * hold
        };
        self.yaw = wrap(self.yaw + turn * STEP);

        self.boost = (self.boost - STEP).max(0.0);
        let push = if self.boost > 0.0 { 1.0 } else { 0.0 };
        let top = if off { 16.0 } else { TOP * best * if self.drift != 0.0 { 0.9 } else { 1.0 } } + push * 11.0;
        if d.gas {
            ahead += (15.0 + push * 22.0) * (1.0 - ahead / top).clamp(-1.0, 1.0) * STEP;
        } else {
            ahead -= ahead * 0.35 * STEP;
        }
        if d.brake {
            ahead = if ahead > 0.5 { (ahead - 26.0 * STEP).max(0.0) } else { (ahead - 9.0 * STEP).max(-7.0) };
        }
        if off && ahead > 16.0 {
            ahead -= (ahead - 16.0) * 1.6 * STEP;
        }
        if self.drift != 0.0 {
            // The car points into the curve, and slides along a wider one. Steering decides how far.
            let speed = (ahead * ahead + across * across).sqrt();
            let want = self.drift * (0.52 + 0.2 * self.steer * self.drift);
            let slip = slip + (want - slip) * (3.6 * STEP);
            let way = self.yaw - slip;
            self.go = [way.sin() * speed, way.cos() * speed];
        } else {
            // What slides to the side is soon held by the tyres again.
            let hold = 8.5 * l.grip * if off { 0.7 } else { 1.0 };
            let less = across * (1.0 - (-hold * STEP).exp());
            across -= less;
            if d.gas {
                ahead += less.abs() * 0.55;
            }
            let (f, r) = (self.front(), right(self.front()));
            self.go = [f[0] * ahead + r[0] * across, f[1] * ahead + r[1] * across];
        }
        self.at = [self.at[0] + self.go[0] * STEP, self.at[1] + self.go[1] * STEP];
        self.wheel += ahead * STEP / 0.34;
        self.follow(t, l)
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
        if side.abs() <= wall {
            return false;
        }
        let r = right(t.dir[i]);
        let back = side.signum() * wall - side;
        self.at = [self.at[0] + r[0] * back, self.at[1] + r[1] * back];
        self.side = side.signum() * wall;
        let out = dot(self.go, r) * side.signum();
        if out > 0.0 {
            let k = -out * 1.25 * side.signum();
            // A hard hit costs speed. Scraping along costs little, or the car would stick to the rail.
            let left = 1.0 - (out * 0.02).min(0.25);
            self.go = [(self.go[0] + r[0] * k) * left, (self.go[1] + r[1] * k) * left];
            // The rail turns it back along the road, and a little towards it.
            self.yaw = wrap(self.yaw + wrap(t.dir[i][0].atan2(t.dir[i][1]) - side.signum() * 0.1 - self.yaw) * 0.12);
        }
        out > 5.0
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
    Lap(u32),
    Finish(usize),
}

#[derive(Clone, Debug)]
pub struct Race {
    pub level: usize,
    pub track: Track,
    /// The first one is the player's.
    pub cars: Vec<Car>,
    /// 0 to 2.
    pub hard: usize,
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

impl Race {
    pub fn new(level: usize, hard: usize) -> Race {
        let level = level % LEVELS.len();
        let track = Track::new(&LEVELS[level]);
        let cars = (0..CARS)
            .map(|i| {
                // The player starts last.
                let row = if i == 0 { CARS - 1 } else { i - 1 };
                let (s, side) = (-7.0 - row as f32 * 6.5, if row % 2 == 0 { -2.6 } else { 2.6 });
                let (p, d) = track.spot(s);
                let r = right(d);
                let at = [p[0] + r[0] * side, p[1] + r[1] * side];
                let next = (s.rem_euclid(track.long()) / track.gap) as usize % track.at.len();
                Car { at, yaw: d[0].atan2(d[1]), next, done: s, side, ..Car::default() }
            })
            .collect();
        Race { level, track, cars, hard: hard.min(2), time: -COUNT, points: 0.0, lap: 1, began: 0.0, best: None, place: None }
    }
    pub fn over(&self) -> bool {
        self.place.is_some()
    }
    /// The place of a car, from 1.
    pub fn rank(&self, i: usize) -> usize {
        let key = |c: &Car| c.end.map_or(c.done, |t| 1e6 - t);
        1 + self.cars.iter().enumerate().filter(|(k, c)| *k != i && key(c) > key(&self.cars[i])).count()
    }

    /// What a robot does with a car.
    pub fn robot(&self, i: usize) -> Drive {
        let (c, t, l) = (&self.cars[i], &self.track, &LEVELS[self.level]);
        let v = c.speed();
        // Each has its own lane, and cuts the curves a little.
        let soon = (c.next + 12) % t.at.len();
        let lane = ((i as f32 * 1.7).sin() * 0.45 + (t.bend[soon] * 26.0).clamp(-0.4, 0.4)) * l.half;
        let (p, d) = t.spot(c.done + 7.0 + v.max(0.0) * 0.42);
        let r = right(d);
        let to = minus([p[0] + r[0] * lane, p[1] + r[1] * lane], c.at);
        let off = wrap(to[0].atan2(to[1]) - c.yaw);
        // As fast as the curves ahead allow.
        let hold = 0.55 + 0.45 * l.grip;
        let most = (0..34)
            .map(|k| {
                let b = t.bend[(c.next + k) % t.at.len()].abs().max(0.001);
                let there = 1.12 * hold / b;
                (there * there + 2.0 * 17.0 * (k as f32 * t.gap - 4.0).max(0.0)).sqrt()
            })
            .fold(f32::MAX, f32::min);
        Drive { gas: v < most, brake: v > most + 3.0, steer: (off * 2.6).clamp(-1.0, 1.0), drift: false }
    }

    pub fn step(&mut self, d: &Drive) -> Vec<Event> {
        let mut said = vec![];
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
        let l = &LEVELS[self.level];
        let lead = self.cars[0].done;
        for i in 0..self.cars.len() {
            let mine = i == 0 && self.place.is_none();
            let d = if mine { *d } else { self.robot(i) };
            // Robots wait a little for who is behind, and try harder when they are behind themselves.
            let gap = ((lead - self.cars[i].done) / 120.0).clamp(-1.0, 1.0);
            let best = if i == 0 { 1.0 } else { [0.74, 0.86, 0.96][self.hard] * (1.03 - i as f32 * 0.018) + gap * 0.05 };
            let c = &mut self.cars[i];
            let (drift, earned) = (c.drift, c.earned());
            let hit = c.step(&d, l, &self.track, best);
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
                let d = minus(q.at, p.at);
                let far = len(d).max(0.01);
                if far < 2.5 {
                    let n = [d[0] / far, d[1] / far];
                    let gap = (2.5 - far) / 2.0;
                    for j in 0..2 {
                        p.at[j] -= n[j] * gap;
                        q.at[j] += n[j] * gap;
                    }
                    let to = dot(minus(p.go, q.go), n);
                    if to > 0.0 {
                        for j in 0..2 {
                            p.go[j] -= n[j] * to * 0.6;
                            q.go[j] += n[j] * to * 0.6;
                        }
                        if k == 0 && to > 2.0 {
                            said.push(Event::Hit);
                        }
                    }
                }
            }
        }
        let all = self.track.long();
        for i in 0..self.cars.len() {
            if self.cars[i].end.is_none() && self.cars[i].done >= all * LAPS as f32 {
                self.cars[i].end = Some(self.time);
                if i == 0 {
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
            if lap <= LAPS {
                said.push(Event::Lap(lap));
            }
        }
        said
    }
}

#[cfg(test)]
mod tests {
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
            assert!((700.0..2600.0).contains(&t.long()), "{}", l.name);
            assert!(1.0 / sharp > l.half + ROOM - 0.5 && close > (l.half + ROOM) * 2.0 + 2.0, "{}", l.name);
        }
    }
    #[test]
    fn robots_finish_everywhere() {
        for (i, l) in LEVELS.iter().enumerate() {
            let mut times = vec![];
            for hard in 0..3 {
                let mut r = Race::new(i, hard);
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
    fn a_drift_slides_and_gives_a_boost() {
        let mut r = Race::new(0, 0);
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
        for _ in 0..50 {
            said.extend(r.step(&Drive { steer: 1.0, drift: true, ..gas }));
            most = most.max(r.cars[0].slip());
        }
        println!("slip {most}, speed {} after {v}, turned {}", r.cars[0].speed(), wrap(r.cars[0].yaw - yaw));
        assert!(said.contains(&Event::Drift) && said.contains(&Event::Charged(1)));
        assert!((0.3..1.2).contains(&most) && len(r.cars[0].go) > v * 0.75 && r.points > 5.0);
        let v = len(r.cars[0].go);
        assert!(r.step(&gas).contains(&Event::Boost(1)) && r.cars[0].boost > 0.5);
        (0..9).for_each(|_| drop(r.step(&Drive { steer: -1.0, ..gas })));
        assert!(r.cars[0].speed() > v, "{} after {v}", r.cars[0].speed());
    }
    #[test]
    fn nobody_sticks_to_the_rail() {
        // Gas alone, without steering: slow, but it never stands still for long.
        for level in 0..LEVELS.len() {
            let mut r = Race::new(level, 1);
            let gas = Drive { gas: true, ..Drive::default() };
            let (mut slow, mut most, mut hits) = (0.0f32, 0.0f32, 0);
            while r.time < 25.0 {
                hits += r.step(&gas).iter().filter(|e| **e == Event::Hit).count();
                slow = if r.time > 3.0 && r.cars[0].speed() < 6.0 { slow + STEP } else { 0.0 };
                most = most.max(slow);
            }
            println!("{}: {most:.1} s almost standing, {hits} hits, {:.0} m", LEVELS[level].name, r.cars[0].done);
            assert!(most < 1.5 && r.cars[0].done > 200.0, "{} {most} {}", LEVELS[level].name, r.cars[0].done);
        }
    }
    #[test]
    fn grass_is_slow_and_the_start_counts() {
        let mut r = Race::new(0, 1);
        let gas = Drive { gas: true, ..Drive::default() };
        let said: Vec<_> = (0..185).flat_map(|_| r.step(&gas)).collect();
        assert_eq!(said[..4], [Event::Count(3), Event::Count(2), Event::Count(1), Event::Go]);
        assert!(r.cars[0].speed() > 0.5 && r.rank(0) == CARS);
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
}
