use super::hill::text;
use super::hill_view::{LOOKS, V};
use super::race_make::Maker;
use super::race_view::{Bit, CHOICE, Puff, Skid, View, height, paint_of};
use super::rules_race::{BOTS, COUNT, Car, Drive, Event, Kind, LAPS, MAKES, POINTS, Race, STEP, Setup, Track, right};
use super::rules_tracks::{BIOMES, CUPS, LEVELS, Level, OwnMap};
use crate::hands::{self, Hands, Pads};
use crate::theme;
use crate::ui::{Cx, Heard, Play, bold, direction, status};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Painter, Pos2, Rect, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TouchId, TouchPhase, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::collections::BTreeMap;

pub const HARD: [&str; 5] = ["Easy", "Medium", "Hard", "Extreme", "Insane"];

/// Hundredths of a second as minutes and seconds.
pub fn clock(t: u32) -> String {
    format!("{}:{:02}.{:02}", t / 6000, t / 100 % 60, t % 100)
}
pub fn place(n: usize) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

/// Runs, as places in decimetres, where the car points to in thousandths, and how high it is in centimetres.
pub type Ghosts = BTreeMap<String, Vec<[i16; 4]>>;
/// So many steps lie between two of these, and so many of them are kept at most.
const EVERY: usize = 12;
pub const TAPE: usize = 2500;

/// The car of a run at a time.
fn ghost(run: &[[i16; 4]], time: f32) -> Option<Car> {
    let t = time.max(0.0) / (STEP * EVERY as f32);
    let (i, k) = (t as usize, t.fract());
    let (a, b) = (run.get(i)?.map(|v| v as f32), run.get(i + 1)?.map(|v| v as f32));
    let on = |j: usize| a[j] + (b[j] - a[j]) * k;
    let turn = (b[2] - a[2] + 9424.8).rem_euclid(6283.2) - 3141.6;
    let mut c = Car::default();
    (c.at, c.yaw, c.up, c.wheel) = ([on(0) / 10.0, on(1) / 10.0], (a[2] + turn * k) / 1000.0, on(3) / 100.0, time * 60.0);
    Some(c)
}

/// What a bot is called. Each of the 128 has another name.
pub fn called(i: usize) -> String {
    const FIRST: [&str; 16] = ["Red", "Swift", "Silver", "Wild", "Lucky", "Iron", "Golden", "Silent", "Dusty", "Brave", "Electric", "Frosty", "Crazy", "Blue", "Mighty", "Sunny"];
    const LAST: [&str; 8] = ["Fox", "Hawk", "Tiger", "Comet", "Badger", "Cobra", "Moose", "Falcon"];
    if i == 0 {
        return "You".into();
    }
    format!("{} {}", FIRST[(i - 1) % 16], LAST[((i - 1) / 16 + i - 1) % 8])
}

/// Four races in a row.
#[derive(Clone)]
pub struct Cup {
    pub which: usize,
    /// How many of its races are over.
    pub stage: usize,
    /// For each car.
    pub points: Vec<u32>,
}
impl Cup {
    fn order(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.points.len()).collect();
        all.sort_by_key(|i| std::cmp::Reverse(self.points[*i]));
        all
    }
}

#[derive(Default)]
pub struct RaceGame {
    pub race: Option<Race>,
    pub on: bool,
    last: f64,
    rest: f32,
    /// Where the eye looks to. It follows the car a little later.
    yaw: f32,
    shake: f32,
    skids: Vec<Skid>,
    /// Where the back wheels left the road last, while they slide.
    sliding: Option<[[f32; 2]; 2]>,
    puffs: Vec<Puff>,
    bits: Vec<Bit>,
    word: Option<(String, f32)>,
    screech: f32,
    /// Fingers on the screen. Once there was one, the gas is always on.
    fingers: BTreeMap<u64, Pos2>,
    touch: bool,
    /// When the last race ended.
    ended: f64,
    /// How the keys and buttons turn the wheel, little by little.
    wheel: f32,
    /// How much wider the view is, while a boost lasts.
    wide: f32,
    view: Option<View>,
    /// The tracks as lines, for choosing one.
    maps: Vec<Line>,
    /// The same for own maps, and whether they can be driven.
    own: Vec<(OwnMap, Line, bool)>,
    /// The map that is being made.
    pub maker: Option<Maker>,
    /// The list begins at its top again, where the own tracks are.
    top: bool,
    pub cup: Option<Cup>,
    /// This run so far.
    tape: Vec<[i16; 4]>,
    ticks: usize,
}

/// Under which name something about a track is kept. Races of another length than three laps, the other way round
/// or in the rain have their own times.
fn key(level: usize, set: &Setup, what: &str) -> String {
    let laps = if set.laps == 3 || what == "lap" { String::new() } else { format!("-{}", set.laps) };
    format!("race-{level}{laps}{}{}-{what}", if set.back { "-back" } else { "" }, if set.rain { "-rain" } else { "" })
}
/// Own tracks have numbers far away from the others.
pub fn number(m: &OwnMap) -> usize {
    1000 + m.id as usize
}
/// How long a road is, in words.
pub fn length(m: f32) -> String {
    if m < 1000.0 { format!("{m:.0} m") } else { format!("{:.1} km", m / 1000.0) }
}
/// A track as a line, and how long it is.
type Line = (Vec<Vec2>, f32);
/// The middle line of a track, one high and wide at most, with its middle at zero.
fn map(t: &Track) -> Line {
    let all: Vec<Vec2> = t.at.iter().step_by(4).map(|p| vec2(p[0], -p[1])).collect();
    let b = Rect::from_points(&all.iter().map(|p| p.to_pos2()).collect::<Vec<_>>());
    (all.iter().map(|p| (*p - b.center().to_vec2()) / b.width().max(b.height())).collect(), t.long())
}

impl RaceGame {
    pub fn pause(&mut self) {
        self.on = false;
        self.fingers.clear();
    }
    pub fn going(&self) -> bool {
        self.race.as_ref().is_some_and(|r| r.time > 0.0 && !r.over())
    }
    pub fn start(&mut self, level: usize, map: Level, setup: Setup) {
        let r = Race::new(level, map, setup);
        if let Some(v) = &mut self.view {
            v.leave();
        }
        // The pictures take a moment to make, so they stay.
        *self = RaceGame {
            yaw: r.cars[0].yaw,
            race: Some(r),
            on: true,
            last: f64::MAX,
            touch: self.touch,
            view: self.view.take(),
            maps: std::mem::take(&mut self.maps),
            own: std::mem::take(&mut self.own),
            maker: self.maker.take(),
            cup: self.cup.take(),
            ..RaceGame::default()
        };
    }

    /// The next race of the cup, or its first one again.
    fn go_on(&mut self, set: Setup) {
        let Some(cup) = &mut self.cup else { return };
        if cup.stage >= 4 || cup.points.len() != set.bots + 1 {
            (cup.stage, cup.points) = (0, vec![0; set.bots + 1]);
        }
        let level = cup.which * 4 + cup.stage;
        self.start(level, LEVELS[level].clone(), set);
    }

    fn happened(&mut self, e: Event, cx: &mut Cx) {
        let word = |t: String| Some((t, 0.0));
        let sound = match e {
            Event::Count(n) => {
                self.word = word(n.to_string());
                "click"
            }
            Event::Go => {
                self.word = word("Go!".into());
                "coin"
            }
            Event::Drift => "skid",
            Event::Charged(_) => "pop",
            Event::Boost(n) => {
                self.word = word(if n > 1 { "Large boost!" } else { "Boost!" }.into());
                "boost"
            }
            Event::Hit => {
                self.shake = 0.3;
                "knock"
            }
            Event::Jump => "jump",
            Event::Pad => "boost",
            Event::Crash => {
                self.shake = 0.6;
                self.word = word("Crash!".into());
                "crash"
            }
            Event::Takedown(_) => {
                self.shake = 0.35;
                self.word = word("Takedown!".into());
                "crash"
            }
            Event::Land(t) => {
                self.shake = 0.22;
                if t > 0.75 {
                    self.word = word(format!("{t:.1} s in the air!"));
                }
                "thud"
            }
            Event::Knock(k) => {
                self.shake = if k == Kind::Cone { 0.0 } else { 0.18 };
                if k == Kind::Cone { "click" } else { "knock" }
            }
            Event::Lap(n) => {
                self.word = word(if self.race.as_ref().is_some_and(|r| r.setup.laps == n) { "Last lap!".into() } else { format!("Lap {n}") });
                "coin"
            }
            Event::Finish(p) | Event::Out(p) => {
                let out = matches!(e, Event::Out(_));
                self.ended = cx.now;
                self.word = None;
                if let Some(r) = &self.race {
                    let least = |k: String, v: u32, cx: &mut Cx| {
                        let old = cx.stats.get(&k);
                        if old == 0 || v < old {
                            cx.stats.set(&k, v);
                        }
                    };
                    let set = r.setup;
                    let (time, old) = (key(r.level, &set, "time"), cx.stats.get(&key(r.level, &set, "time")));
                    let mine = (r.time * 100.0) as u32;
                    // Only who came to the end has a time.
                    let through = r.cars[0].end.is_some();
                    if through && (old == 0 || mine < old) && set.laps <= 5 && (2..=TAPE).contains(&self.tape.len()) {
                        if cx.ghosts.len() >= 40 && !cx.ghosts.contains_key(&time) {
                            cx.ghosts.pop_first();
                        }
                        cx.ghosts.insert(time.clone(), std::mem::take(&mut self.tape));
                    }
                    if through {
                        least(time, mine, cx);
                        least(key(r.level, &set, "lap"), (r.best.unwrap_or(r.time) * 100.0) as u32, cx);
                    }
                    if set.bots > 0 {
                        least(key(r.level, &set, "place"), p as u32, cx);
                    }
                    if let Some(cup) = &mut self.cup {
                        for (i, n) in r.order().into_iter().zip(POINTS) {
                            cup.points[i] += n;
                        }
                        cup.stage += 1;
                        if cup.stage == 4 {
                            let place = 1 + cup.points[1..].iter().filter(|n| **n > cup.points[0]).count() as u32;
                            least(format!("race-cup-{}", cup.which), place, cx);
                        }
                    }
                    cx.stats.most("race-drift", r.points as u32);
                    if p == 1 && r.setup.bots > 0 {
                        cx.stats.add("race-won");
                    }
                }
                if p <= 3 && !out { "win" } else { "lose" }
            }
        };
        if cx.sound {
            crate::sound::say(sound);
        }
    }

    fn advance(&mut self, ui: &Ui, cx: &mut Cx, d: &Drive) {
        // After a hiccup, the cars do not leap ahead.
        let dt = if self.last == f64::MAX { 0.0 } else { (cx.now - self.last).clamp(0.0, 0.1) as f32 };
        self.last = cx.now;
        self.rest += dt;
        while self.rest >= STEP {
            self.rest -= STEP;
            let Some(r) = &mut self.race else { return };
            let events = r.step(d);
            let (c, l) = (r.cars[0].clone(), &r.map);
            if r.time >= 0.0 && !r.over() {
                if self.ticks % EVERY == 0 && self.tape.len() <= TAPE {
                    self.tape.push([c.at[0] * 10.0, c.at[1] * 10.0, c.yaw * 1000.0, c.up * 100.0].map(|v| v as i16));
                }
                self.ticks += 1;
            }
            // Smoke and lines from the back wheels.
            let (f, q) = (c.front(), right(c.front()));
            let wheels = [-0.84f32, 0.84].map(|s| [c.at[0] - f[0] * 1.34 + q[0] * s, c.at[1] - f[1] * 1.34 + q[1] * s]);
            let road = c.side.abs() < l.half + 0.8 && c.up < 0.1;
            let slides = c.drift != 0.0 || c.slides();
            match self.sliding {
                Some(old) if slides && road => {
                    if (old[0][0] - wheels[0][0]).hypot(old[0][1] - wheels[0][1]) > 0.9 {
                        (0..2).for_each(|i| self.skids.push(Skid { from: old[i], to: wheels[i] }));
                        self.sliding = Some(wheels);
                    }
                }
                _ => self.sliding = (slides && road).then_some(wheels),
            }
            if self.skids.len() > 500 {
                self.skids.drain(..100);
            }
            if cx.moving && c.up < 0.1 && (slides || !road && c.speed() > 6.0) && cx.rng.below(3) == 0 {
                let w = wheels[cx.rng.below(2)];
                let mut n = || cx.rng.below(1000) as f32 / 1000.0;
                // The smoke tells how much boost the drift has earned.
                let own = if !road { [0.0; 3] } else { [[0.86, 0.87, 0.9], [0.45, 0.72, 1.0], [1.0, 0.62, 0.2]][c.earned()] };
                self.puffs.push(Puff { at: V(w[0], height(l, w[0], w[1]) + 0.25, w[1]), age: n() * 0.2, big: 0.9 + n() * 0.7, own });
            }
            // Sparks where cars meet.
            for b in &r.bumps {
                let me = c.at;
                if (b.at[0] - me[0]).hypot(b.at[1] - me[1]) > 90.0 || self.bits.len() > 170 {
                    continue;
                }
                let mut n = || cx.rng.below(1000) as f32 / 1000.0;
                let at = V(b.at[0], height(l, b.at[0], b.at[1]) + b.up + 0.6, b.at[1]);
                for _ in 0..if cx.moving { (b.power * 0.5).min(9.0) as usize } else { 0 } {
                    let go = V(b.go[0] * 0.6 + (n() - 0.5) * 12.0, 1.0 + n() * 5.0, b.go[1] * 0.6 + (n() - 0.5) * 12.0);
                    self.bits.push(Bit { at, go, age: n() * 0.25, size: 0.14 + n() * 0.14, own: [1.5, 0.95 + n() * 0.4, 0.35] });
                }
            }
            for w in r.cars.iter().filter(|w| !w.gone() && (w.wreck > 0.0 || w.dents.iter().sum::<f32>() > 1.7) && (w.at[0] - c.at[0]).hypot(w.at[1] - c.at[1]) < 70.0) {
                if cx.moving && self.puffs.len() < 90 && cx.rng.below(if w.wreck > 0.0 { 5 } else { 14 }) == 0 {
                    let f = w.front();
                    let mut n = || cx.rng.below(1000) as f32 / 1000.0;
                    let at = [w.at[0] + f[0] * 1.5, w.at[1] + f[1] * 1.5];
                    self.puffs.push(Puff { at: V(at[0], height(l, at[0], at[1]) + w.up + 0.8, at[1]), age: n() * 0.2, big: 1.1 + n(), own: [0.16; 3] });
                }
            }
            self.screech -= STEP;
            if slides && road && self.screech <= 0.0 {
                self.screech = 0.24;
                if cx.sound {
                    crate::sound::say("skid");
                }
            }
            // The eye looks between where the car points and where it goes.
            let want = if c.wreck > 0.0 || c.spin.abs() > 1.2 {
                // While the car turns over and around, the eye keeps to where it flies.
                if c.go[0].hypot(c.go[1]) > 4.0 { c.go[0].atan2(c.go[1]) } else { self.yaw }
            } else {
                c.yaw - c.slip() * 0.55
            };
            let off = (want - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            self.yaw += off * (1.0 - (-6.5 * STEP).exp());
            for e in events {
                self.happened(e, cx);
            }
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.at.1 += dt * 0.9;
        }
        self.puffs.retain(|p| p.age < 0.9);
        if let Some(r) = &self.race {
            self.bits.iter_mut().for_each(|b| b.step(&r.map, dt));
        }
        self.bits.retain(|b| b.age < Bit::LASTS);
        if let Some(w) = &mut self.word {
            w.1 += dt;
        }
        self.word.take_if(|w| w.1 > 1.1);
        self.shake = (self.shake - dt).max(0.0);
        ui.ctx().request_repaint();
    }

    fn choose(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.maps.is_empty() {
            self.maps = LEVELS.iter().map(|l| map(&Track::new(l))).collect();
        }
        if self.own.len() != cx.maps.len() || self.own.iter().zip(cx.maps.iter()).any(|(a, b)| a.0 != *b) {
            self.own = cx.maps.iter().map(|m| {
                let t = Track::new(&m.level());
                (m.clone(), map(&t), m.trouble(&t).1.is_none())
            }).collect();
        }
        let set = setup(cx);
        let (mut go, mut make, mut cup) = (None, None, None);
        let mut list = ScrollArea::vertical().auto_shrink(false);
        if std::mem::take(&mut self.top) {
            list = list.vertical_scroll_offset(0.0);
        }
        list.show(ui, |ui| {
            ui.add_space(8.0);
            let gap = 12.0;
            let room = ui.available_width();
            settings(ui, cx, set);
            ui.add_space(12.0);
            cup = cups(ui, cx, room, gap);
            let columns = if (300.0..434.0).contains(&room) { 2 } else { (((room + gap) / (210.0 + gap)) as usize).clamp(1, 5) };
            let size = vec2((room + gap) / columns as f32 - gap - 0.01, 172.0);
            let heads = [(!self.own.is_empty(), self.own.len()), (true, LEVELS.len())];
            for (own, (shown, many)) in heads.into_iter().enumerate().map(|(i, h)| (i == 0, h)) {
                if !shown {
                    continue;
                }
                ui.label(egui::RichText::new(if own { "Your tracks" } else { "All tracks" }).font(bold(15.0)).color(cx.p.text));
                ui.add_space(4.0);
                for row in (0..many).collect::<Vec<_>>().chunks(columns) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &i in row {
                            let (id, l, line) = if own { (number(&self.own[i].0), self.own[i].0.level(), &self.own[i].1) } else { (i, LEVELS[i].clone(), &self.maps[i]) };
                            let fine = !own || self.own[i].2;
                            let (r, clicked) = card(ui, cx, size, &l, line, id, &set, if own { format!("Your track: {}", l.name) } else { format!("Track {}: {}", i + 1, l.name) }, fine);
                            if own {
                                let b = Rect::from_min_size(r.right_top() + vec2(-58.0, 6.0), vec2(52.0, 26.0));
                                if ui.put(b, egui::Button::new("Edit")).on_hover_text("Change this track").clicked() || clicked && !fine {
                                    make = Some(i);
                                    continue;
                                }
                            }
                            if clicked {
                                go = Some((id, l));
                            }
                        }
                    });
                    ui.add_space(gap);
                }
            }
        });
        if let Some(which) = cup {
            self.cup = Some(Cup { which, stage: 0, points: vec![] });
            self.go_on(set);
        } else if let Some(i) = make {
            self.maker = Some(Maker::new(cx.maps[i].id));
        } else if let Some((id, l)) = go {
            self.start(id, l, set);
        }
    }
}
/// The cups to choose from.
fn cups(ui: &mut Ui, cx: &Cx, room: f32, gap: f32) -> Option<usize> {
    let mut out = None;
    ui.label(egui::RichText::new("Cups: four races in a row").font(bold(15.0)).color(cx.p.text));
    ui.add_space(4.0);
    let columns = if room < 560.0 { 2 } else { 3 };
    let size = vec2((room + gap) / columns as f32 - gap - 0.01, 62.0);
    for row in [0, 1, 2, 3, 4, 5].chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &i in row {
                let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, CUPS[i]));
                let p = &cx.p;
                let fill = if resp.is_pointer_button_down_on() { p.active } else if resp.hovered() { p.raised } else { p.panel };
                ui.painter().rect(r, 10.0, fill, Stroke::new(1.0, if resp.has_focus() { p.accent } else { p.line }), StrokeKind::Inside);
                let best = match cx.stats.get(&format!("race-cup-{i}")) {
                    0 => "Not driven yet".into(),
                    n => format!("Best: {}", place(n as usize)),
                };
                ui.painter().text(r.center() - vec2(0.0, 10.0), Align2::CENTER_CENTER, CUPS[i], bold(15.0), p.text);
                ui.painter().text(r.center() + vec2(0.0, 11.0), Align2::CENTER_CENTER, best, FontId::proportional(12.0), p.dim);
                let names: Vec<_> = LEVELS[i * 4..i * 4 + 4].iter().map(|l| l.name.as_ref()).collect();
                if resp.on_hover_text(names.join(", ")).clicked() {
                    out = Some(i);
                }
            }
        });
        ui.add_space(gap);
    }
    out
}
/// One track to choose. Returns where it is, and whether it was clicked.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, cx: &Cx, size: Vec2, l: &Level, (line, long): &Line, id: usize, set: &Setup, name: String, fine: bool) -> (Rect, bool) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
    let on = ui.ctx().animate_bool(resp.id, resp.hovered() || resp.has_focus());
    let (p, paint) = (&cx.p, ui.painter().with_clip_rect(r.intersect(ui.clip_rect())));
    let fill = if resp.is_pointer_button_down_on() { p.active } else { p.panel.lerp_to_gamma(p.raised, on * 0.8) };
    paint.rect(r, CornerRadius::same(10), fill, Stroke::new(1.0, if resp.has_focus() { p.accent } else { p.line }), StrokeKind::Inside);
    let mid = pos2(r.center().x, r.top() + 56.0);
    let line: Vec<Pos2> = line.iter().map(|v| mid + *v * 84.0).collect();
    // The ground of its biome under the road.
    paint.add(Shape::closed_line(line.clone(), Stroke::new(if *long > 3000.0 { 6.0 } else { 8.0 }, ground(l.biome).gamma_multiply(0.55))));
    paint.add(Shape::closed_line(line.clone(), Stroke::new(if *long > 3000.0 { 2.2 } else { 3.0 }, if fine { p.text } else { p.error })));
    paint.circle_filled(line[0], 4.5, p.accent);
    let font = bold(if l.name.chars().count() > 18 { 12.0 } else { 15.0 });
    paint.text(pos2(r.center().x, r.top() + 120.0), Align2::CENTER_CENTER, &l.name, font, p.text);
    paint.text(pos2(r.center().x, r.top() + 138.0), Align2::CENTER_CENTER, format!("{}, {}", BIOMES[l.biome], length(*long)), FontId::proportional(12.0), p.dim);
    let get = |what: &str| cx.stats.get(&key(id, set, what));
    let best = match (get("time"), get("place")) {
        _ if !fine => "Not ready yet".into(),
        (0, _) => "Not driven yet".into(),
        (t, 0) => clock(t),
        (t, n) => format!("{}, {}", place(n as usize), clock(t)),
    };
    paint.text(pos2(r.center().x, r.top() + 155.0), Align2::CENTER_CENTER, best, FontId::proportional(12.0), p.dim);
    (r, resp.clicked())
}
/// How this player drives on a phone.
pub fn hands(cx: &Cx) -> Hands {
    Hands { tilt: cx.stats.get("race-tilt") == 1, gas: cx.stats.get("race-gas") == 1 }
}
/// What was chosen for the next race. Numbers are kept one higher, because 0 means that nothing was chosen.
pub fn setup(cx: &Cx) -> Setup {
    let first = Setup::default();
    let get = |k: &str, or: u32| cx.stats.get(k).checked_sub(1).unwrap_or(or);
    Setup {
        hard: get("race-hard", first.hard as u32).min(4) as usize,
        laps: get("race-laps", first.laps).clamp(1, LAPS),
        bots: get("race-bots", first.bots as u32).min(BOTS as u32) as usize,
        drift: get("race-drifting", 1) == 1,
        things: get("race-things", 0) == 1,
        pads: get("race-pads", 1) == 1,
        crash: get("race-crash", 1) == 1,
        once: get("race-once", 0) == 1,
        slide: get("race-slide", 0) == 1,
        rain: get("race-rain", 0) == 1,
        back: get("race-back", 0) == 1,
        car: (get("race-car", 0) as usize).min(MAKES.len() - 1),
        paint: (get("race-paint", 0) as usize).min(CHOICE.len() - 1),
    }
}
fn settings(ui: &mut Ui, cx: &mut Cx, old: Setup) {
    let mut s = old;
    egui::Frame::new().fill(cx.p.panel).stroke(Stroke::new(1.0, cx.p.line)).corner_radius(10).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        let small = ui.available_width() < 560.0;
        ui.horizontal(|ui| {
            // All five fit on one line of a phone.
            if small {
                ui.spacing_mut().item_spacing.x = 4.0;
            }
            ui.label(if small { "Bots" } else { "Bots are" });
            for (i, name) in HARD.iter().enumerate() {
                ui.selectable_value(&mut s.hard, i, *name).on_hover_text("How fast the bots drive");
            }
        });
        ui.spacing_mut().slider_width = if small { ui.available_width() - 130.0 } else { 190.0 };
        let (laps, bots) = (egui::Slider::new(&mut s.laps, 1..=LAPS).text("Laps"), egui::Slider::new(&mut s.bots, 0..=BOTS).text("Bots"));
        // On a phone one below the other.
        if small {
            ui.add(laps);
            ui.add(bots);
        } else {
            ui.horizontal(|ui| {
                ui.add(laps);
                ui.add(bots);
            });
        }
        let first = |ui: &mut Ui, s: &mut Setup| {
            ui.checkbox(&mut s.drift, "Drift").on_hover_text("Slide through curves for a boost");
            ui.checkbox(&mut s.things, "Obstacles").on_hover_text("Cones, barrels, crates, tyres and boulders on the road");
            ui.checkbox(&mut s.pads, "Boosts").on_hover_text("Blue strips on the road that give a boost");
        };
        let mut ghosts = cx.stats.get("race-noghost") == 0;
        let second = |ui: &mut Ui, s: &mut Setup, ghosts: &mut bool| {
            ui.checkbox(&mut s.rain, "Rain").on_hover_text("The road is slippery. In the snow biome it snows");
            ui.checkbox(&mut s.back, "Backwards").on_hover_text("Drive the tracks the other way round");
            ui.checkbox(ghosts, "Ghost").on_hover_text("Your best run on this track drives along");
        };
        let third = |ui: &mut Ui, s: &mut Setup| ui.checkbox(&mut s.crash, "Crashes").on_hover_text("Hard hits throw cars over, and leave dents");
        let fourth = |ui: &mut Ui, s: &mut Setup| {
            ui.add_enabled(s.crash, egui::Checkbox::new(&mut s.once, "One crash and out")).on_hover_text("Who crashes is out of the race. The last one on the road wins");
            ui.add_enabled(s.crash, egui::Checkbox::new(&mut s.slide, "Slide, no flips")).on_hover_text("Crashed cars spin and slide, and take every car they hit with them");
        };
        if small {
            ui.horizontal(|ui| first(ui, &mut s));
            ui.horizontal(|ui| second(ui, &mut s, &mut ghosts));
            third(ui, &mut s);
            ui.horizontal(|ui| fourth(ui, &mut s));
        } else {
            ui.horizontal(|ui| {
                first(ui, &mut s);
                third(ui, &mut s);
                second(ui, &mut s, &mut ghosts);
            });
            ui.horizontal(|ui| fourth(ui, &mut s));
        }
        cx.stats.set("race-noghost", !ghosts as u32);
        if hands::offered(small || ui.input(|i| i.has_touch_screen())) {
            let mut h = hands(cx);
            ui.horizontal(|ui| {
                ui.label("Steer with");
                ui.selectable_value(&mut h.tilt, false, "Arrows");
                ui.selectable_value(&mut h.tilt, true, "Turning the phone");
            });
            ui.checkbox(&mut h.gas, "Gas button").on_hover_text("Otherwise the gas is always on");
            cx.stats.set("race-tilt", h.tilt as u32);
            cx.stats.set("race-gas", h.gas as u32);
        }
        let car = |ui: &mut Ui, s: &mut Setup| {
            ui.label("Your car");
            egui::ComboBox::from_id_salt("car").selected_text(MAKES[s.car].name).width(120.0).show_ui(ui, |ui| {
                for (i, m) in MAKES.iter().enumerate() {
                    ui.selectable_value(&mut s.car, i, m.name).on_hover_text(m.about);
                }
            });
        };
        let paints = |ui: &mut Ui, s: &mut Setup| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (i, c) in CHOICE.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, s.paint == i, format!("Colour {}", i + 1)));
                let edge = if s.paint == i { Stroke::new(2.5, cx.p.text) } else { Stroke::new(1.0, cx.p.line) };
                ui.painter().circle(r.center(), if s.paint == i { 12.0 } else { 10.0 }, super::hill_view::color(*c, 1.0), edge);
                if resp.clicked() {
                    s.paint = i;
                }
            }
        };
        if small {
            ui.horizontal(|ui| car(ui, &mut s));
            ui.label(egui::RichText::new(MAKES[s.car].about).size(12.0).color(cx.p.dim));
            ui.horizontal(|ui| paints(ui, &mut s));
        } else {
            ui.horizontal(|ui| {
                car(ui, &mut s);
                ui.label(egui::RichText::new(MAKES[s.car].about).size(12.0).color(cx.p.dim));
                paints(ui, &mut s);
            });
        }
    });
    if s != old {
        for (k, v) in [("race-hard", s.hard as u32), ("race-laps", s.laps), ("race-bots", s.bots as u32), ("race-drifting", s.drift as u32), ("race-things", s.things as u32), ("race-pads", s.pads as u32), ("race-crash", s.crash as u32), ("race-once", s.once as u32), ("race-slide", s.slide as u32), ("race-rain", s.rain as u32), ("race-back", s.back as u32), ("race-car", s.car as u32), ("race-paint", s.paint as u32)] {
            cx.stats.set(k, v + 1);
        }
    }
}
pub fn ground(biome: usize) -> Color32 {
    let c = LOOKS[biome].own[1];
    if biome == 5 { theme::RACE_LAVA } else { super::hill_view::color(c.map(|v| (v * if biome == 8 { 2.2 } else { 1.0 }).min(1.0)), 1.0) }
}

/// Rain or snow before the picture. With more speed it comes from ahead.
fn weather(paint: &Painter, r: Rect, snow: bool, time: f32, speed: f32) {
    use super::hill_art::hash;
    paint.rect_filled(r, 0.0, if snow { Color32::from_rgba_unmultiplied(190, 205, 220, 26) } else { Color32::from_rgba_unmultiplied(20, 30, 45, 70) });
    let mid = pos2(r.center().x, r.top() + r.height() * 0.4);
    let fast = (speed / 40.0).clamp(0.0, 1.2);
    for i in 0..(r.area() / 3400.0).clamp(60.0, 260.0) as i32 {
        let h = |k: i32| hash(i, k, 901);
        let (near, t) = (0.4 + h(2) * 0.6, time * if snow { 0.22 } else { 1.5 } * (0.7 + h(3) * 0.6) + h(1));
        let drift = if snow { (time * 1.3 + h(4) * 6.0).sin() * 0.02 } else { 0.0 };
        let x = (hash(i, t.floor() as i32, 902) + drift).rem_euclid(1.0);
        let at = pos2(r.left() + x * r.width(), r.top() + t.fract() * r.height());
        let out = (at - mid) / r.width() * fast;
        if snow {
            paint.circle_filled(at + out * 40.0 * t.fract(), 1.0 + near * 1.8, Color32::from_white_alpha((90.0 + near * 110.0) as u8));
        } else {
            let way = vec2(out.x * 60.0, 20.0 + near * 22.0);
            paint.line_segment([at, at + way], Stroke::new(0.6 + near * 0.7, Color32::from_rgba_unmultiplied(200, 215, 235, (50.0 + near * 60.0) as u8)));
        }
    }
}

impl Play for RaceGame {
    fn heard(&self) -> Heard {
        // All sounds are made above, at the moment when something happens.
        Heard::default()
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(m) = &mut self.maker
            && self.race.is_none()
        {
            if let Some(go) = m.bar(ui, cx) {
                // Back to the list, or onto the new track.
                let map = cx.maps.iter().find(|o| o.id == m.id).cloned();
                if let (true, Some(o)) = (go, map) {
                    self.start(number(&o), o.level(), setup(cx));
                } else {
                    self.maker = None;
                    self.top = true;
                }
            }
        } else if let Some(r) = &self.race {
            let (level, set, over) = (r.level, r.setup, r.over());
            let back = if self.maker.is_some() { ("Edit", "Back to the map") } else { ("Tracks", "Choose another track") };
            if ui.button(back.0).on_hover_text(back.1).clicked() {
                self.race = None;
                self.cup = None;
                self.on = false;
                return;
            }
            if over {
                if self.cup.is_none() && level < LEVELS.len() && ui.button("Next track").clicked() {
                    let next = (level + 1) % LEVELS.len();
                    self.start(next, LEVELS[next].clone(), set);
                }
            } else if self.on && ui.button("Pause").on_hover_text("P").clicked() {
                self.pause();
            }
        } else if ui.button("New map").on_hover_text("Make your own track").clicked() {
            let id = cx.maps.iter().map(|m| m.id).max().unwrap_or(0).max(cx.stats.get("race-made")) + 1;
            // Numbers are not used again, or a new track would get the times of a deleted one.
            cx.stats.set("race-made", id);
            cx.maps.push(OwnMap { id, name: format!("My track {id}"), ..OwnMap::default() });
            self.maker = Some(Maker::new(id));
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let Some(race) = &self.race else {
            return match &mut self.maker {
                Some(m) => m.board(ui, cx),
                None => self.choose(ui, cx),
            };
        };
        let (level, set, over, name) = (race.level, race.setup, race.over(), race.map.name.to_string());
        if race.time <= -COUNT + 0.1 && ui.input(|i| i.has_touch_screen()) {
            // On a phone it drives off without waiting for a finger.
            self.touch = true;
        }
        let line = match (race.place, self.on) {
            (Some(p), _) if race.cars[0].end.is_none() => if race.cars[0].out.is_some() { format!("Crashed out, {} of {}", place(p), race.cars.len()) } else { "The last one on the road".into() },
            (Some(p), _) => format!("{} in {}, best lap {}", if set.bots > 0 { place(p) } else { "Finished".into() }, clock((race.cars[0].end.unwrap_or(0.0) * 100.0) as u32), clock((race.best.unwrap_or(0.0) * 100.0) as u32)),
            (_, true) => match &self.cup {
                Some(c) => format!("{}, race {} of 4: {name}", CUPS[c.which], c.stage + 1),
                None => name.clone(),
            },
            _ => "Paused. A key or a touch goes on".into(),
        };
        let again = status(ui, cx, &line, over.then_some(match &self.cup {
            Some(c) if c.stage < 4 => "Next race",
            Some(_) => "Cup again",
            None => "Race again",
        }));

        let area = ui.available_rect_before_wrap();
        let wide = area.width().min(area.height() * 1.9);
        let r = Rect::from_center_size(area.center(), vec2(wide, area.height()));
        let resp = ui.interact(r, ui.scope_id().with("race"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Race on {name}")));

        let pressed = direction(ui);
        let (space, pause) = ui.input_mut(|i| {
            // Who still holds it for a drift at the finish does not start again at once.
            let fresh = i.events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::Space, pressed: true, repeat: false, .. }));
            (i.consume_key(Modifiers::NONE, Key::Space) && fresh, i.consume_key(Modifiers::NONE, Key::P))
        });
        if again || (over && space && cx.now - self.ended > 1.0) {
            let map = race.plain.clone();
            if self.cup.is_some() {
                self.go_on(set);
            } else {
                self.start(level, map, set);
            }
            ui.ctx().request_repaint();
            return;
        }
        ui.input(|i| {
            for e in &i.events {
                if let egui::Event::Touch { id: TouchId(id), phase, pos, .. } = e {
                    self.touch = true;
                    match phase {
                        TouchPhase::Start | TouchPhase::Move => drop(self.fingers.insert(*id, *pos)),
                        TouchPhase::End | TouchPhase::Cancel => drop(self.fingers.remove(id)),
                    }
                }
            }
        });
        // The mouse works like one finger.
        let mouse = u64::MAX;
        self.fingers.remove(&mouse);
        if self.fingers.is_empty() && resp.is_pointer_button_down_on()
            && let Some(p) = resp.interact_pointer_pos()
        {
            self.fingers.insert(mouse, p);
            self.touch = true;
        }
        if self.on && !over && (pause || ui.input(|i| !i.focused)) {
            self.pause();
        } else if !self.on && !over && (pressed.is_some() || space || pause || resp.drag_started()) {
            (self.on, self.last) = (true, cx.now);
        }
        let ways = hands(cx);
        // Without an answer from the sensor, the arrows are there.
        let lean = if ways.tilt { hands::lean() } else { None };
        let pads = Pads::new(r, Hands { tilt: lean.is_some(), ..ways }, set.drift, false);
        let held = pads.held(&self.fingers);
        if self.on {
            let d = ui.input(|i| {
                let k = |a: Key, b: Key| i.key_down(a) || i.key_down(b);
                let steer = (k(Key::ArrowRight, Key::D) || held[1]) as i32 - (k(Key::ArrowLeft, Key::A) || held[0]) as i32;
                let brake = k(Key::ArrowDown, Key::S) || held[3];
                // One thumb cannot hold both the gas and the drift.
                let gas = k(Key::ArrowUp, Key::W) || self.touch && (!ways.gas || held[4] || held[2]);
                let steer = if let Some(l) = lean.filter(|_| steer == 0) { hands::wheel(l) } else { steer as f32 };
                Drive { gas: gas && !brake, brake, steer, drift: set.drift && (i.key_down(Key::Space) || held[2]) }
            });
            let dt = ui.input(|i| i.stable_dt).min(0.05);
            // Back to the middle it goes faster than away from it.
            let fast = if d.steer * self.wheel > 0.0 { 9.0 } else { 14.0 };
            self.wheel += (d.steer - self.wheel) * (1.0 - (-fast * dt).exp());
            let d = Drive { steer: self.wheel, ..d };
            if ui.input(|i| i.key_down(Key::ArrowUp) || i.key_down(Key::W)) {
                // Whoever takes the keys drives with them alone.
                self.touch = false;
            }
            self.advance(ui, cx, &d);
        }
        let Some(race) = &self.race else { return };
        let mut shake = Vec2::ZERO;
        if cx.moving && self.on && self.shake > 0.0 {
            let t = cx.now as f32 * 70.0;
            shake = vec2(t.sin(), (t * 1.3).cos()) * self.shake * r.height() * 0.03;
        }
        let view = self.view.get_or_insert_with(|| View::new(ui.ctx()));
        // With a boost everything rushes past.
        let want = if cx.moving && race.cars[0].boost > 0.0 { 1.0 } else { 0.0 };
        self.wide += (want - self.wide) * 0.1;
        let mut eye = View::eye(race, r, self.yaw, shake);
        eye.zoom *= 1.0 - 0.2 * self.wide;
        let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        let run = cx.ghosts.get(&key(level, &set, "time")).filter(|_| cx.stats.get("race-noghost") == 0 && !over);
        let ghost = run.and_then(|g| ghost(g, race.time));
        view.show(&paint, r, &eye, race, ghost.as_ref(), &self.skids, &self.puffs, &self.bits);
        if set.rain {
            weather(&paint, r, race.map.biome == 3, if cx.moving { race.time + COUNT + 1.0 } else { 1.0 }, race.cars[0].speed());
        }
        self.signs(&paint, r, race, cx);
        if !race.over() && (self.touch || r.width() < 520.0) {
            pads.draw(&paint, held, cx.p.accent, bold);
        }
    }
}

impl RaceGame {
    /// What is written over the picture.
    fn signs(&self, paint: &Painter, r: Rect, race: &Race, cx: &Cx) {
        let c = &race.cars[0];
        let small = r.width() < 520.0;
        let left = |y: f32, t: &str, size: f32| {
            let at = pos2(r.left() + 14.0, r.top() + y);
            paint.text(at + vec2(1.0, 1.5), Align2::LEFT_CENTER, t, bold(size), Color32::from_black_alpha(180));
            paint.text(at, Align2::LEFT_CENTER, t, bold(size), Color32::WHITE);
        };
        left(24.0, &if race.setup.bots > 0 { format!("{} of {}", place(race.rank(0)), race.cars.len()) } else { "Alone".into() }, if small { 20.0 } else { 26.0 });
        left(50.0, &format!("Lap {}/{}", race.lap.min(race.setup.laps), race.setup.laps), 16.0);
        left(71.0, &clock((c.end.unwrap_or(race.time).max(0.0) * 100.0) as u32), 16.0);
        if race.points >= 1.0 {
            left(92.0, &format!("Drift {:.0}", race.points), 16.0);
        }

        // The map, with a dot for each car.
        let b = if small { 84.0 } else { 120.0 };
        let mid = pos2(r.right() - b / 2.0 - 12.0, r.top() + b / 2.0 + 12.0);
        paint.rect_filled(Rect::from_center_size(mid, Vec2::splat(b)), 8.0, Color32::from_black_alpha(95));
        let all: Vec<Pos2> = race.track.at.iter().map(|p| pos2(p[0], -p[1])).collect();
        let box_ = Rect::from_points(&all);
        let k = (b - 18.0) / box_.width().max(box_.height());
        let spot = |p: Pos2| mid + (p - box_.center()) * k;
        paint.add(Shape::closed_line(all.iter().step_by(4).map(|p| spot(*p)).collect(), Stroke::new(3.0, Color32::from_white_alpha(200))));
        for (i, q) in race.cars.iter().enumerate().rev().filter(|(i, q)| *i == 0 || !q.gone()) {
            let own = super::hill_view::color(paint_of(race, i), 1.0);
            let size = if i == 0 { 5.0 } else if race.cars.len() > 20 { 2.4 } else { 3.5 };
            paint.circle(spot(pos2(q.at[0], -q.at[1])), size, own, Stroke::new(if i > 0 && size < 3.0 { 0.0 } else { 1.0 }, Color32::WHITE));
        }

        // Speed, and how much boost the drift has earned.
        let speed = format!("{:.0} km/h", c.speed().abs() * 4.6);
        let touch = self.touch || small;
        // Over the buttons there is no room for it.
        let at = if touch { pos2(r.center().x, r.top() + 24.0) } else { pos2(r.right() - 74.0, r.bottom() - 26.0) };
        text(paint, at, &speed, bold(if small { 16.0 } else { 24.0 }), 1.0);
        if c.drift != 0.0 {
            let bar = Rect::from_center_size(pos2(r.center().x, if touch { r.top() + r.height() * 0.74 } else { r.bottom() - 26.0 }), vec2(150.0, 8.0));
            let part = (c.held / super::rules_race::CHARGE[1]).min(1.0);
            let own = [Color32::WHITE, theme::RACE_SMALL, theme::RACE_LARGE][c.earned()];
            paint.rect_filled(bar, 4.0, Color32::from_black_alpha(130));
            paint.rect_filled(Rect::from_min_size(bar.min, vec2(150.0 * part, 8.0)), 4.0, own);
        }
        if let Some((w, age)) = &self.word {
            text(paint, pos2(r.center().x, r.top() + r.height() * 0.34), w, bold((r.width() / 11.0).clamp(28.0, 54.0)), ((1.1 - age) * 4.0).clamp(0.0, 1.0));
        }
        if race.time < 0.5 && race.time > -COUNT - 1.0 {
            let ways = hands(cx);
            let mut lines = if self.touch || small {
                let first = match (ways.tilt, hands::lean().is_some()) {
                    (true, true) => "Turn the phone like a steering wheel.",
                    (true, false) => "No tilt signal yet. Tap once.",
                    _ if ways.gas => "Hold Gas to drive.",
                    _ => "The gas is always on, and it gets faster.",
                };
                [first, "Hold Drift in a curve, then let go."]
            } else { ["Up: gas. Left and right: steer. Down: brake.", "Hold Space in a curve to drift, then let go for a boost."] };
            if race.setup.once {
                lines[1] = "One crash, and you are out!";
            } else if !race.setup.drift {
                lines[1] = "";
            }
            let font = bold((r.width() / 27.0).clamp(12.0, 19.0));
            for (i, t) in lines.iter().enumerate() {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.2 + i as f32 * font.size * 1.5), t, font.clone(), 1.0);
            }
        }
        if let Some(p) = race.place {
            paint.rect_filled(r, 0.0, Color32::from_black_alpha(80));
            let top = r.top() + r.height() * 0.17;
            let won = match &self.cup {
                Some(c) if c.stage >= 4 => Some(1 + c.points[1..].iter().filter(|n| **n > c.points[0]).count()),
                _ => None,
            };
            let title = match won {
                Some(n) => format!("{}: {}", CUPS[self.cup.as_ref().map_or(0, |c| c.which)], place(n)),
                None if c.out.is_some() => "You are out!".into(),
                None if race.setup.bots > 0 => format!("{} place", place(p)),
                None => "Finished".into(),
            };
            let size = (r.width() / if won.is_some() { 14.0 } else { 10.0 }).clamp(24.0, 52.0);
            text(paint, pos2(r.center().x, top), &title, bold(size), 1.0);
            let top = top + size * 0.5;
            if c.end.is_some() && cx.stats.get(&key(race.level, &race.setup, "time")) == (c.end.unwrap_or(0.0) * 100.0) as u32 {
                text(paint, pos2(r.center().x, top + 20.0), "Your best time on this track", bold(16.0), 1.0);
            }
            // The first ones, and the player in any case.
            if race.setup.bots > 0 {
                let order = self.cup.as_ref().map_or_else(|| race.order(), Cup::order);
                let me = order.iter().position(|i| *i == 0).unwrap_or(0);
                let mut rows: Vec<usize> = (0..order.len().min(8)).collect();
                if me >= 8 {
                    rows[7] = me;
                }
                let (wide, high) = ((r.width() - 24.0).min(360.0), 25.0);
                let board = Rect::from_min_size(pos2(r.center().x - wide / 2.0, top + 40.0), vec2(wide, rows.len() as f32 * high + 12.0));
                paint.rect_filled(board, 10.0, Color32::from_black_alpha(150));
                for (k, n) in rows.into_iter().enumerate() {
                    let (i, y) = (order[n], board.top() + 6.0 + (k as f32 + 0.5) * high);
                    if i == 0 {
                        paint.rect_filled(Rect::from_center_size(pos2(board.center().x, y), vec2(wide - 8.0, high)), 6.0, cx.p.accent.gamma_multiply(0.45));
                    }
                    let font = bold(14.0);
                    paint.text(pos2(board.left() + 14.0, y), Align2::LEFT_CENTER, place(n + 1), font.clone(), Color32::WHITE);
                    paint.circle_filled(pos2(board.left() + 66.0, y), 5.0, super::hill_view::color(paint_of(race, i), 1.0));
                    paint.text(pos2(board.left() + 80.0, y), Align2::LEFT_CENTER, called(i), font.clone(), Color32::WHITE);
                    let last = match (&self.cup, race.cars[i].end) {
                        (Some(c), _) => format!("{} points", c.points[i]),
                        (_, Some(t)) => clock((t * 100.0) as u32),
                        _ if race.cars[i].out.is_some() => "crashed out".into(),
                        _ if i == 0 => "last one left".into(),
                        _ => "still driving".into(),
                    };
                    paint.text(pos2(board.right() - 14.0, y), Align2::RIGHT_CENTER, last, font, Color32::WHITE);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_ghosts() {
        let all: std::collections::BTreeSet<String> = (0..=BOTS).map(called).collect();
        assert!(all.len() == BOTS + 1);
        // Halfway between two places, and the short way round.
        let run = [[0, 0, 3100, 0], [100, 40, -3100, 200]];
        let c = ghost(&run, STEP * EVERY as f32 / 2.0).unwrap();
        assert!((c.at[0] - 5.0).abs() < 0.01 && (c.at[1] - 2.0).abs() < 0.01 && (c.yaw - 3.1416).abs() < 0.01 && (c.up - 1.0).abs() < 0.01);
        assert!(ghost(&run, 1.0).is_none() && ghost(&[], 0.0).is_none());
    }
}
