use super::hill::text;
use super::hill_view::{LOOKS, V};
use super::race_make::Maker;
use super::race_view::{Puff, Skid, View, height, paint as car_paint};
use super::rules_race::{BOTS, COUNT, Drive, Event, Kind, LAPS, Race, STEP, Setup, Track, right};
use super::rules_tracks::{BIOMES, LEVELS, Level, OwnMap};
use crate::theme;
use crate::ui::{Cx, Heard, Play, bold, direction, status};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Painter, Pos2, Rect, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TouchId, TouchPhase, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::collections::BTreeMap;

pub const HARD: [&str; 3] = ["Easy", "Medium", "Hard"];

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
    word: Option<(String, f32)>,
    screech: f32,
    /// Fingers on the screen. Once there was one, the gas is always on.
    fingers: BTreeMap<u64, Pos2>,
    touch: bool,
    view: Option<View>,
    /// The tracks as lines, for choosing one.
    maps: Vec<Vec<Vec2>>,
    own: Vec<(OwnMap, Vec<Vec2>)>,
    /// The map that is being made.
    pub maker: Option<Maker>,
    /// The list begins at its top again, where the own tracks are.
    top: bool,
}

/// Under which name something about a track is kept. Races of another length than three laps have their own times.
fn key(level: usize, laps: u32, what: &str) -> String {
    if laps == 3 || what == "lap" { format!("race-{level}-{what}") } else { format!("race-{level}-{laps}-{what}") }
}
/// Own tracks have numbers far away from the others.
pub fn number(m: &OwnMap) -> usize {
    1000 + m.id as usize
}
/// The middle line of a track, one high and wide at most, with its middle at zero.
fn map(t: &Track) -> Vec<Vec2> {
    let all: Vec<Vec2> = t.at.iter().step_by(4).map(|p| vec2(p[0], -p[1])).collect();
    let b = Rect::from_points(&all.iter().map(|p| p.to_pos2()).collect::<Vec<_>>());
    all.iter().map(|p| (*p - b.center().to_vec2()) / b.width().max(b.height())).collect()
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
            ..RaceGame::default()
        };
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
            Event::Finish(p) => {
                self.word = None;
                if let Some(r) = &self.race {
                    let least = |k: String, v: u32, cx: &mut Cx| {
                        let old = cx.stats.get(&k);
                        if old == 0 || v < old {
                            cx.stats.set(&k, v);
                        }
                    };
                    let laps = r.setup.laps;
                    least(key(r.level, laps, "time"), (r.time * 100.0) as u32, cx);
                    least(key(r.level, laps, "lap"), (r.best.unwrap_or(r.time) * 100.0) as u32, cx);
                    if r.setup.bots > 0 {
                        least(key(r.level, laps, "place"), p as u32, cx);
                    }
                    cx.stats.most("race-drift", r.points as u32);
                    if p == 1 && r.setup.bots > 0 {
                        cx.stats.add("race-won");
                    }
                }
                if p <= 3 { "win" } else { "lose" }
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
            // Smoke and lines from the back wheels.
            let (f, q) = (c.front(), right(c.front()));
            let wheels = [-0.84f32, 0.84].map(|s| [c.at[0] - f[0] * 1.34 + q[0] * s, c.at[1] - f[1] * 1.34 + q[1] * s]);
            let road = c.side.abs() < l.half + 0.8 && c.up < 0.1;
            let slides = c.drift != 0.0;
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
            self.screech -= STEP;
            if slides && road && self.screech <= 0.0 {
                self.screech = 0.24;
                if cx.sound {
                    crate::sound::say("skid");
                }
            }
            // The eye looks between where the car points and where it goes.
            let want = c.yaw - c.slip() * 0.55;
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
            self.own = cx.maps.iter().map(|m| (m.clone(), map(&Track::new(&m.level())))).collect();
        }
        let set = setup(cx);
        let (mut go, mut make) = (None, None);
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
            let columns = if (300.0..434.0).contains(&room) { 2 } else { (((room + gap) / (210.0 + gap)) as usize).clamp(1, 5) };
            let size = vec2((room + gap) / columns as f32 - gap - 0.01, 172.0);
            let heads = [(!self.own.is_empty(), self.own.len()), (true, LEVELS.len())];
            for (own, (shown, many)) in heads.into_iter().enumerate().map(|(i, h)| (i == 0, h)) {
                if !shown {
                    continue;
                }
                if heads[0].0 {
                    ui.label(egui::RichText::new(if own { "Your tracks" } else { "All tracks" }).font(bold(15.0)).color(cx.p.text));
                    ui.add_space(4.0);
                }
                for row in (0..many).collect::<Vec<_>>().chunks(columns) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &i in row {
                            let (id, l, line) = if own { (number(&self.own[i].0), self.own[i].0.level(), &self.own[i].1) } else { (i, LEVELS[i].clone(), &self.maps[i]) };
                            let fine = !own || self.own[i].0.trouble(&Track::new(&l)).1.is_none();
                            let (r, clicked) = card(ui, cx, size, &l, line, id, set.laps, if own { format!("Your track: {}", l.name) } else { format!("Track {}: {}", i + 1, l.name) }, fine);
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
        if let Some(i) = make {
            self.maker = Some(Maker::new(cx.maps[i].id));
        } else if let Some((id, l)) = go {
            self.start(id, l, set);
        }
    }
}
/// One track to choose. Returns where it is, and whether it was clicked.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut Ui, cx: &Cx, size: Vec2, l: &Level, line: &[Vec2], id: usize, laps: u32, name: String, fine: bool) -> (Rect, bool) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
    let on = ui.ctx().animate_bool(resp.id, resp.hovered() || resp.has_focus());
    let (p, paint) = (&cx.p, ui.painter().with_clip_rect(r.intersect(ui.clip_rect())));
    let fill = if resp.is_pointer_button_down_on() { p.active } else { p.panel.lerp_to_gamma(p.raised, on * 0.8) };
    paint.rect(r, CornerRadius::same(10), fill, Stroke::new(1.0, if resp.has_focus() { p.accent } else { p.line }), StrokeKind::Inside);
    let mid = pos2(r.center().x, r.top() + 56.0);
    let line: Vec<Pos2> = line.iter().map(|v| mid + *v * 84.0).collect();
    // The ground of its biome under the road.
    paint.add(Shape::closed_line(line.clone(), Stroke::new(8.0, ground(l.biome).gamma_multiply(0.55))));
    paint.add(Shape::closed_line(line.clone(), Stroke::new(3.0, if fine { p.text } else { p.error })));
    paint.circle_filled(line[0], 4.5, p.accent);
    let font = bold(if l.name.chars().count() > 18 { 12.0 } else { 15.0 });
    paint.text(pos2(r.center().x, r.top() + 120.0), Align2::CENTER_CENTER, &l.name, font, p.text);
    paint.text(pos2(r.center().x, r.top() + 138.0), Align2::CENTER_CENTER, BIOMES[l.biome], FontId::proportional(12.0), p.dim);
    let get = |what: &str| cx.stats.get(&key(id, laps, what));
    let best = match (get("time"), get("place")) {
        _ if !fine => "Not ready yet".into(),
        (0, _) => "Not driven yet".into(),
        (t, 0) => clock(t),
        (t, n) => format!("{}, {}", place(n as usize), clock(t)),
    };
    paint.text(pos2(r.center().x, r.top() + 155.0), Align2::CENTER_CENTER, best, FontId::proportional(12.0), p.dim);
    (r, resp.clicked())
}
/// What was chosen for the next race. Numbers are kept one higher, because 0 means that nothing was chosen.
pub fn setup(cx: &Cx) -> Setup {
    let first = Setup::default();
    let get = |k: &str, or: u32| cx.stats.get(k).checked_sub(1).unwrap_or(or);
    Setup {
        hard: get("race-hard", first.hard as u32).min(2) as usize,
        laps: get("race-laps", first.laps).clamp(1, LAPS),
        bots: get("race-bots", first.bots as u32).min(BOTS as u32) as usize,
        drift: get("race-drifting", 1) == 1,
        things: get("race-things", 0) == 1,
    }
}
fn settings(ui: &mut Ui, cx: &mut Cx, old: Setup) {
    let mut s = old;
    egui::Frame::new().fill(cx.p.panel).stroke(Stroke::new(1.0, cx.p.line)).corner_radius(10).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        let small = ui.available_width() < 560.0;
        ui.horizontal(|ui| {
            ui.label("Bots are");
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
        ui.horizontal(|ui| {
            ui.checkbox(&mut s.drift, "Drift").on_hover_text("Slide through curves for a boost");
            ui.checkbox(&mut s.things, "Obstacles").on_hover_text("Cones, barrels, crates, tyres and boulders on the road");
        });
    });
    if s != old {
        for (k, v) in [("race-hard", s.hard as u32), ("race-laps", s.laps), ("race-bots", s.bots as u32), ("race-drifting", s.drift as u32), ("race-things", s.things as u32)] {
            cx.stats.set(k, v + 1);
        }
    }
}
pub fn ground(biome: usize) -> Color32 {
    let c = LOOKS[biome].own[1];
    if biome == 5 { theme::RACE_LAVA } else { super::hill_view::color(c.map(|v| (v * if biome == 8 { 2.2 } else { 1.0 }).min(1.0)), 1.0) }
}

/// The buttons on the screen: left, right, drift and brake.
struct Pads([(Pos2, f32); 4]);
impl Pads {
    fn new(r: Rect) -> Pads {
        let b = (r.width() * 0.095).clamp(30.0, 48.0);
        let y = r.bottom() - b * 1.45;
        Pads([(pos2(r.left() + b * 1.3, y), b), (pos2(r.left() + b * 3.6, y), b), (pos2(r.right() - b * 1.5, y), b * 1.2), (pos2(r.right() - b * 1.4, y - b * 2.5), b * 0.85)])
    }
    fn held(&self, fingers: &BTreeMap<u64, Pos2>) -> [bool; 4] {
        // A finger beside a button counts too, as far as there is room.
        std::array::from_fn(|i| fingers.values().any(|f| (*f - self.0[i].0).length() < self.0[i].1 * 1.2))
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
                self.on = false;
                return;
            }
            if over {
                if level < LEVELS.len() && ui.button("Next track").clicked() {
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
        let line = match (race.place, self.on) {
            (Some(p), _) => format!("{} in {}, best lap {}", if set.bots > 0 { place(p) } else { "Finished".into() }, clock((race.cars[0].end.unwrap_or(0.0) * 100.0) as u32), clock((race.best.unwrap_or(0.0) * 100.0) as u32)),
            (_, true) => name.clone(),
            _ => "Paused. A key or a touch goes on".into(),
        };
        let again = status(ui, cx, &line, over.then_some("Race again"));

        let area = ui.available_rect_before_wrap();
        let wide = area.width().min(area.height() * 1.9);
        let r = Rect::from_center_size(area.center(), vec2(wide, area.height()));
        let resp = ui.interact(r, ui.scope_id().with("race"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Race on {name}")));

        let pressed = direction(ui);
        let (space, pause) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Space), i.consume_key(Modifiers::NONE, Key::P)));
        if again || (over && space) {
            let map = race.map.clone();
            self.start(level, map, set);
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
        let pads = Pads::new(r);
        let held = pads.held(&self.fingers);
        if self.on {
            let d = ui.input(|i| {
                let k = |a: Key, b: Key| i.key_down(a) || i.key_down(b);
                let steer = (k(Key::ArrowRight, Key::D) || held[1]) as i32 - (k(Key::ArrowLeft, Key::A) || held[0]) as i32;
                let brake = k(Key::ArrowDown, Key::S) || held[3];
                Drive { gas: (self.touch || k(Key::ArrowUp, Key::W)) && !brake, brake, steer: steer as f32, drift: set.drift && (i.key_down(Key::Space) || held[2]) }
            });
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
        let eye = View::eye(race, r, self.yaw, shake);
        let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        view.show(&paint, r, &eye, race, &self.skids, &self.puffs);
        self.signs(&paint, r, race, cx);
        if !race.over() && (self.touch || r.width() < 520.0) {
            for (i, (at, b)) in pads.0.iter().enumerate().filter(|(i, _)| *i != 2 || set.drift) {
                paint.circle(*at, *b, if held[i] { cx.p.accent.gamma_multiply(0.55) } else { Color32::from_black_alpha(90) }, Stroke::new(1.5, Color32::from_white_alpha(120)));
                if i < 2 {
                    let s = if i == 0 { -1.0 } else { 1.0 } * b * 0.4;
                    paint.add(Shape::convex_polygon(vec![*at + vec2(s, 0.0), *at + vec2(-s * 0.7, -b * 0.42), *at + vec2(-s * 0.7, b * 0.42)], Color32::WHITE, Stroke::NONE));
                } else {
                    text(&paint, *at, ["Drift", "Brake"][i - 2], bold(b * 0.42), 1.0);
                }
            }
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
        for (i, q) in race.cars.iter().enumerate().rev() {
            let own = super::hill_view::color(car_paint(i), 1.0);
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
            let mut lines = if self.touch || small { ["The gas is always on.", "Hold Drift in a curve, then let go for a boost."] } else { ["Up: gas. Left and right: steer. Down: brake.", "Hold Space in a curve to drift, then let go for a boost."] };
            if !race.setup.drift {
                lines[1] = "";
            }
            let font = bold((r.width() / 27.0).clamp(12.0, 19.0));
            for (i, t) in lines.iter().enumerate() {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.2 + i as f32 * font.size * 1.5), t, font.clone(), 1.0);
            }
        }
        if let Some(p) = race.place {
            paint.rect_filled(r, 0.0, Color32::from_black_alpha(80));
            text(paint, pos2(r.center().x, r.top() + r.height() * 0.3), &if race.setup.bots > 0 { format!("{} place", place(p)) } else { "Finished".into() }, bold((r.width() / 10.0).clamp(32.0, 60.0)), 1.0);
            let record = cx.stats.get(&key(race.level, race.setup.laps, "time")) == (c.end.unwrap_or(0.0) * 100.0) as u32;
            if record {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.3 + 48.0), "Your best time on this track", bold(17.0), 1.0);
            }
        }
    }
}
