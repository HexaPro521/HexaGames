use super::hill::text;
use super::hill_view::{LOOKS, V};
use super::race_view::{PAINTS, Puff, Skid, View, height};
use super::rules_race::{COUNT, Drive, Event, LAPS, LEVELS, Race, STEP, Track, right};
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
    format!("{n}{}", ["st", "nd", "rd", "th"][(n - 1).min(3)])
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
}

fn key(level: usize, what: &str) -> String {
    format!("race-{level}-{what}")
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
    pub fn start(&mut self, level: usize, hard: usize) {
        let r = Race::new(level, hard);
        // The pictures take a moment to make, so they stay.
        *self = RaceGame { yaw: r.cars[0].yaw, race: Some(r), on: true, last: f64::MAX, touch: self.touch, view: self.view.take(), maps: std::mem::take(&mut self.maps), ..RaceGame::default() };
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
            Event::Lap(n) => {
                self.word = word(if n == LAPS { "Last lap!".into() } else { format!("Lap {n}") });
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
                    least(key(r.level, "time"), (r.time * 100.0) as u32, cx);
                    least(key(r.level, "lap"), (r.best.unwrap_or(r.time) * 100.0) as u32, cx);
                    least(key(r.level, "place"), p as u32, cx);
                    cx.stats.most("race-drift", r.points as u32);
                    if p == 1 {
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
            let (c, l) = (r.cars[0].clone(), &LEVELS[r.level]);
            // Smoke and lines from the back wheels.
            let (f, q) = (c.front(), right(c.front()));
            let wheels = [-0.84f32, 0.84].map(|s| [c.at[0] - f[0] * 1.34 + q[0] * s, c.at[1] - f[1] * 1.34 + q[1] * s]);
            let road = c.side.abs() < l.half + 0.8;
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
            if cx.moving && (slides || !road && c.speed() > 6.0) && cx.rng.below(3) == 0 {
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
        status(ui, cx, "Choose any track. Three laps against five cars.", None);
        let mut go = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let gap = 12.0;
            let columns = ((ui.available_width() + gap) / (210.0 + gap)).floor().clamp(1.0, 5.0);
            let columns = if ui.available_width() < 434.0 && ui.available_width() > 300.0 { 2.0 } else { columns };
            let size = vec2((ui.available_width() + gap) / columns - gap - 0.01, 172.0);
            for (row, levels) in LEVELS.chunks(columns as usize).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (i, l) in levels.iter().enumerate() {
                        let i = row * columns as usize + i;
                        let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Track {}: {}", i + 1, l.name)));
                        let on = ui.ctx().animate_bool(resp.id, resp.hovered() || resp.has_focus());
                        let (p, paint) = (&cx.p, ui.painter());
                        let fill = if resp.is_pointer_button_down_on() { p.active } else { p.panel.lerp_to_gamma(p.raised, on * 0.8) };
                        paint.rect(r, CornerRadius::same(10), fill, Stroke::new(1.0, if resp.has_focus() { p.accent } else { p.line }), StrokeKind::Inside);
                        let mid = pos2(r.center().x, r.top() + 58.0);
                        let line: Vec<Pos2> = self.maps[i].iter().map(|v| mid + *v * 88.0).collect();
                        let start = line[0];
                        // The ground of its biome under the road.
                        paint.add(Shape::closed_line(line.clone(), Stroke::new(8.0, ground(l.biome).gamma_multiply(0.55))));
                        paint.add(Shape::closed_line(line, Stroke::new(3.0, p.text)));
                        paint.circle_filled(start, 4.5, p.accent);
                        paint.text(pos2(r.center().x, r.top() + 126.0), Align2::CENTER_CENTER, l.name, bold(15.0), p.text);
                        let t = cx.stats.get(&key(i, "time"));
                        let best = if t == 0 { "Not driven yet".into() } else { format!("{}, {}", place(cx.stats.get(&key(i, "place")).max(1) as usize), clock(t)) };
                        paint.text(pos2(r.center().x, r.top() + 148.0), Align2::CENTER_CENTER, best, FontId::proportional(12.5), p.dim);
                        if resp.clicked() {
                            go = Some(i);
                        }
                    }
                });
                ui.add_space(gap);
            }
        });
        if let Some(i) = go {
            self.start(i, hard(cx));
        }
    }
}
fn hard(cx: &Cx) -> usize {
    // Kept as 1 to 3, because 0 means that nothing was chosen.
    (cx.stats.get("race-hard").clamp(0, 3) as usize).checked_sub(1).unwrap_or(1)
}
fn ground(biome: usize) -> Color32 {
    let c = LOOKS[biome].own[1];
    if biome == 5 { theme::RACE_LAVA } else { super::hill_view::color(c.map(|v| v.min(1.0)), 1.0) }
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
        if let Some(r) = &self.race {
            let (level, over) = (r.level, r.over());
            if ui.button("Tracks").on_hover_text("Choose another track").clicked() {
                self.race = None;
                self.on = false;
                return;
            }
            if over {
                if ui.button("Next track").clicked() {
                    self.start((level + 1) % LEVELS.len(), hard(cx));
                }
            } else if self.on && ui.button("Pause").on_hover_text("P").clicked() {
                self.pause();
            }
        } else {
            let now = hard(cx);
            // From the right, so the last one comes first.
            for (i, name) in HARD.iter().enumerate().rev() {
                if ui.selectable_label(now == i, *name).on_hover_text("How fast the others drive").clicked() {
                    cx.stats.set("race-hard", i as u32 + 1);
                }
            }
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let Some(race) = &self.race else { return self.choose(ui, cx) };
        let (level, hard_now, over) = (race.level, race.hard, race.over());
        let line = match (race.place, self.on) {
            (Some(p), _) => format!("{} in {}, best lap {}", place(p), clock((race.cars[0].end.unwrap_or(0.0) * 100.0) as u32), clock((race.best.unwrap_or(0.0) * 100.0) as u32)),
            (_, true) => LEVELS[level].name.into(),
            _ => "Paused. A key or a touch goes on".into(),
        };
        let again = status(ui, cx, &line, over.then_some("Race again"));

        let area = ui.available_rect_before_wrap();
        let wide = area.width().min(area.height() * 1.9);
        let r = Rect::from_center_size(area.center(), vec2(wide, area.height()));
        let resp = ui.interact(r, ui.scope_id().with("race"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Race on {}", LEVELS[level].name)));

        let pressed = direction(ui);
        let (space, pause) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Space), i.consume_key(Modifiers::NONE, Key::P)));
        if again || (over && space) {
            self.start(level, hard_now);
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
                Drive { gas: (self.touch || k(Key::ArrowUp, Key::W)) && !brake, brake, steer: steer as f32, drift: i.key_down(Key::Space) || held[2] }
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
            for (i, (at, b)) in pads.0.iter().enumerate() {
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
        left(24.0, &format!("{} of {}", place(race.rank(0)), race.cars.len()), 26.0);
        left(50.0, &format!("Lap {}/{LAPS}", race.lap.min(LAPS)), 16.0);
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
            let own = super::hill_view::color(PAINTS[i % 6], 1.0);
            paint.circle(spot(pos2(q.at[0], -q.at[1])), if i == 0 { 5.0 } else { 3.5 }, own, Stroke::new(1.0, Color32::WHITE));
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
            let lines = if self.touch || small { ["The gas is always on.", "Hold Drift in a curve, then let go for a boost."] } else { ["Up: gas. Left and right: steer. Down: brake.", "Hold Space in a curve to drift, then let go for a boost."] };
            let font = bold((r.width() / 27.0).clamp(12.0, 19.0));
            for (i, t) in lines.iter().enumerate() {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.2 + i as f32 * font.size * 1.5), t, font.clone(), 1.0);
            }
        }
        if let Some(p) = race.place {
            paint.rect_filled(r, 0.0, Color32::from_black_alpha(80));
            text(paint, pos2(r.center().x, r.top() + r.height() * 0.3), &format!("{} place", place(p)), bold((r.width() / 10.0).clamp(32.0, 60.0)), 1.0);
            let record = cx.stats.get(&key(race.level, "time")) == (c.end.unwrap_or(0.0) * 100.0) as u32;
            if record {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.3 + 48.0), "Your best time on this track", bold(17.0), 1.0);
            }
        }
    }
}
