use super::rules_hill::{AHEAD, Event, FULL, Hill, KINDS, STEP, WIDE};
use super::rules_small::Dir;
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, Play, Swipe, bold, direction, status};
use eframe::egui::{Align2, Color32, FontId, Key, Modifiers, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

/// The eye is this far behind the rock.
const BACK: f32 = 6.0;

/// A piece of something that broke. Places are metres on the hill.
struct Bit {
    x: f32,
    up: f32,
    at: f32,
    go: [f32; 3],
    big: f32,
    age: f32,
    color: Color32,
}
struct Word {
    text: String,
    x: f32,
    age: f32,
    big: bool,
}

#[derive(Default)]
pub struct HillGame {
    pub hill: Option<Hill>,
    pub on: bool,
    last: f64,
    rest: f32,
    swipe: Swipe,
    jump: bool,
    bits: Vec<Bit>,
    words: Vec<Word>,
    shake: f32,
}

impl HillGame {
    pub fn pause(&mut self) {
        self.on = false;
    }
    fn fresh(&mut self) {
        *self = HillGame::default();
    }

    fn happened(&mut self, e: Event, at: f32, cx: &mut Cx) {
        let word = |text: String, x, big| Word { text, x, age: 0.0, big };
        let sound = match e {
            Event::Broke { kind, x, points } => {
                self.words.push(word(format!("+{points}"), x, false));
                let k = &KINDS[kind];
                let n = if cx.moving { 8 + k.energy as usize / 2 } else { 0 };
                for i in 0..n {
                    let mut f = || cx.rng.below(1000) as f32 / 500.0 - 1.0;
                    let colors = theme::hill_bits(kind);
                    self.bits.push(Bit { x: x + f() * k.half, up: (f() + 1.0) * k.high * 0.4, at, go: [f() * 5.0, 3.0 + f() * 2.5, 20.0 + f() * 8.0], big: 0.1 + (f() + 1.0) * 0.1, age: 0.0, color: colors[i % 2] });
                }
                self.shake = self.shake.max(if k.size > 0 { 0.25 } else { 0.08 });
                if matches!(kind, 1 | 5 | 7) { "knock" } else { "crack" }
            }
            Event::Bump { x } => {
                self.words.push(word("Too big!".into(), x, false));
                self.shake = 0.4;
                "thud"
            }
            Event::Grew(n) => {
                self.words.push(word(format!("Bigger! Now you can break a {}", KINDS[4 + n].name), 0.0, true));
                "coin"
            }
            Event::Jump => "click",
        };
        if cx.sound {
            crate::sound::say(sound);
        }
    }

    fn advance(&mut self, ui: &Ui, cx: &mut Cx, steer: f32) {
        // After a hiccup, the rock does not leap ahead.
        let dt = (cx.now - self.last).clamp(0.0, 0.1) as f32;
        self.last = cx.now;
        self.rest += dt;
        while self.rest >= STEP {
            self.rest -= STEP;
            let Some(h) = &mut self.hill else { return };
            let events = h.step(steer, std::mem::take(&mut self.jump), cx.rng);
            let at = h.dist;
            for e in events {
                self.happened(e, at, cx);
            }
        }
        for b in &mut self.bits {
            b.age += dt;
            (b.x, b.up, b.at) = (b.x + b.go[0] * dt, (b.up + b.go[1] * dt).max(0.0), b.at + b.go[2] * dt);
            b.go[1] -= 16.0 * dt;
        }
        self.bits.retain(|b| b.age < 1.2);
        self.words.iter_mut().for_each(|w| w.age += dt);
        self.words.retain(|w| w.age < if w.big { 2.2 } else { 0.9 });
        self.shake = (self.shake - dt).max(0.0);
        ui.ctx().request_repaint();
    }
}

impl Play for HillGame {
    fn heard(&self) -> Heard {
        // The other sounds are made above, because each thing has its own.
        Heard { end: self.hill.as_ref().is_some_and(|h| h.over).then_some(LOSE), ..Heard::default() }
    }
    fn bar(&mut self, ui: &mut Ui, _: &mut Cx) {
        if ui.button("New game").clicked() {
            self.fresh();
        }
        if self.on && ui.button("Pause").on_hover_text("P").clicked() {
            self.on = false;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let h = self.hill.get_or_insert_with(|| Hill::new(cx.rng));
        let (over, score, best) = (h.over, h.score, cx.stats.get("hill"));
        let line = match (over, self.on) {
            (true, _) => format!("Out of energy after {:.0} m, with {score} points. Best: {best}", h.dist),
            (_, true) => format!("{score} points   {:.0} m   Best: {best}", h.dist),
            _ if score == 0 => "An arrow key or a touch starts".into(),
            _ => "Paused. An arrow key or a touch goes on".into(),
        };
        let again = status(ui, cx, &line, over.then_some("Play again"));

        let area = ui.available_rect_before_wrap();
        let wide = area.width().min(area.height() * 1.7);
        let r = Rect::from_center_size(area.center(), vec2(wide, area.height()));
        let resp = ui.interact(r, ui.scope_id().with("hill"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Rolling rock, {score} points")));
        // Pixels for a metre where the rock is.
        let near = (wide / 2.0 / (WIDE + 0.7)).min(r.height() / 6.5);

        let pressed = direction(ui);
        let (space, pause) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Space), i.consume_key(Modifiers::NONE, Key::P)));
        if again || (over && space) {
            self.fresh();
            ui.ctx().request_repaint();
            return;
        }
        let flick = self.swipe.read(&resp, true) == Some(Dir::Up);
        if self.on && (pause || ui.input(|i| !i.focused)) {
            self.on = false;
        } else if !self.on && !over && (pressed.is_some() || space || pause || resp.drag_started()) {
            (self.on, self.last) = (true, cx.now);
        } else if self.on {
            self.jump |= space || flick || pressed == Some(Dir::Up);
        }
        if self.on {
            let (left, right) = ui.input(|i| (i.key_down(Key::ArrowLeft) || i.key_down(Key::A), i.key_down(Key::ArrowRight) || i.key_down(Key::D)));
            let x = self.hill.as_ref().map_or(0.0, |h| h.x);
            let steer = match resp.interact_pointer_pos() {
                // The rock rolls to where the finger is.
                Some(p) if resp.is_pointer_button_down_on() => ((p.x - r.center().x) / near - x) * 1.5,
                _ => right as i32 as f32 - left as i32 as f32,
            };
            self.advance(ui, cx, steer);
            if let Some(h) = &self.hill {
                cx.stats.most("hill", h.score);
                self.on = !h.over;
            }
        }
        let Some(h) = &self.hill else { return };
        let mut view = r;
        if cx.moving && self.on && self.shake > 0.0 {
            let t = cx.now as f32 * 70.0;
            view = r.translate(vec2(t.sin(), (t * 1.3).cos()) * self.shake * near * 0.35);
        }
        self.draw(&ui.painter().with_clip_rect(r.intersect(ui.clip_rect())), r, view, near, h, cx);
    }
}

impl HillGame {
    fn draw(&self, paint: &Painter, r: Rect, v: Rect, near: f32, h: &Hill, cx: &Cx) {
        let horizon = v.top() + v.height() * 0.27;
        let ground = v.top() + v.height() * 0.86;
        let scale = |z: f32| near * BACK / z;
        // `z`: metres from the eye.
        let put = |x: f32, up: f32, z: f32| pos2(v.center().x + x * scale(z), horizon + (ground - horizon) * BACK / z - up * scale(z));

        paint.rect_filled(r, 0.0, theme::HILL_SKY);
        paint.circle_filled(pos2(r.right() - r.width() * 0.2, r.top() + r.height() * 0.15), r.height() * 0.05, theme::HILL_SUN);
        let w = r.width();
        for (x, high, half) in [(0.12, 0.16, 0.2), (0.42, 0.1, 0.24), (0.78, 0.19, 0.27), (1.0, 0.11, 0.2)] {
            let (x, half) = (r.left() + w * x - h.x * 3.0, w * half);
            let top = pos2(x, horizon - r.height() * high);
            paint.add(Shape::convex_polygon(vec![top, pos2(x + half, horizon + 9.0), pos2(x - half, horizon + 9.0)], theme::HILL_FAR, Stroke::NONE));
        }
        paint.rect_filled(Rect::from_min_max(pos2(r.left(), horizon), r.max), 0.0, theme::HILL_SIDE);
        let side = WIDE + 0.5;
        paint.add(Shape::convex_polygon(vec![put(-side, 0.0, 2000.0), put(side, 0.0, 2000.0), put(side, 0.0, 60.0), put(-side, 0.0, 60.0)], theme::HILL_GRASS_2, Stroke::NONE));
        // Stripes that come nearer show how fast it goes.
        let (long, first) = (6.0, (h.dist / 6.0).floor() as i32);
        for i in (first - 1..first + (AHEAD / long) as i32).rev() {
            let (a, b) = ((i as f32 * long - h.dist + BACK).max(1.5), (i + 1) as f32 * long - h.dist + BACK);
            if b <= 1.5 {
                continue;
            }
            let c = if i.rem_euclid(2) == 0 { theme::HILL_GRASS } else { theme::HILL_GRASS_2 };
            paint.add(Shape::convex_polygon(vec![put(-side, 0.0, b), put(side, 0.0, b), put(side, 0.0, a), put(-side, 0.0, a)], c, Stroke::NONE));
        }

        // Trees beside the way, each always at the same place.
        for i in ((h.dist / 7.0) as i32..((h.dist + AHEAD) / 7.0) as i32).rev() {
            let z = i as f32 * 7.0 + 3.0 - h.dist + BACK;
            let off = (i as f32 * 12.9).sin() * 2.0;
            if z > 2.5 {
                for x in [-WIDE - 4.0 + off, WIDE + 4.0 + off * 0.7] {
                    thing(paint, if i % 3 == 0 { 0 } else { 4 }, put(x, 0.0, z), scale(z) * 1.25, ((AHEAD - z) / 20.0).clamp(0.0, 1.0));
                }
            }
        }

        let size = h.size();
        let mut rocked = false;
        for t in h.things.iter().rev() {
            let z = t.at - h.dist + BACK;
            if !rocked && z < BACK {
                rocked = true;
                rock(paint, h, put(h.x, 0.0, BACK), near);
            }
            if t.gone || z < 1.5 {
                continue;
            }
            let seen = ((AHEAD - z) / 20.0).clamp(0.0, 1.0);
            let (at, s) = (put(t.x, 0.0, z), scale(z));
            thing(paint, t.kind, at, s, seen);
            let k = &KINDS[t.kind];
            if k.size > size && !t.done && z < 60.0 {
                // A warning that stays readable from far away.
                let b = (s * 0.45).clamp(7.0, 22.0);
                let c = at - vec2(0.0, k.high * s + b * 1.3);
                paint.circle_filled(c, b, theme::HILL_WARN);
                paint.text(c, Align2::CENTER_CENTER, "!", bold(b * 1.4), Color32::WHITE);
            }
        }
        if !rocked {
            rock(paint, h, put(h.x, 0.0, BACK), near);
        }
        for b in &self.bits {
            let z = b.at - h.dist + BACK;
            if z > 1.5 {
                let (c, q) = (put(b.x, b.up, z), b.big * scale(z));
                let (sin, cos) = (b.age * 9.0 + b.big * 50.0).sin_cos();
                let p = [vec2(1.0, 0.0), vec2(0.0, 0.8), vec2(-1.0, 0.0), vec2(0.0, -0.8)].map(|d: Vec2| c + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos) * q);
                paint.add(Shape::convex_polygon(p.to_vec(), b.color.gamma_multiply((1.2 - b.age).min(1.0)), Stroke::NONE));
            }
        }
        for w in &self.words {
            let fade = (if w.big { 2.2 } else { 0.9 } - w.age).mul_add(3.0, 0.0).clamp(0.0, 1.0);
            let (at, font) = if w.big {
                (pos2(r.center().x, r.top() + r.height() * 0.3), bold((r.width() / 21.0).clamp(14.0, 24.0)))
            } else {
                (put(w.x.clamp(-WIDE + 1.0, WIDE - 1.0), 2.6 + w.age * 1.5, BACK), bold(20.0))
            };
            text(paint, at, &w.text, font, fade);
        }

        // Energy.
        let bar = Rect::from_min_size(r.min + vec2(12.0, 12.0), vec2((r.width() - 24.0).min(340.0), 18.0));
        let part = h.energy / FULL;
        paint.rect_filled(bar, 9.0, Color32::from_black_alpha(150));
        if part > 0.0 {
            let c = theme::HILL_WARN.lerp_to_gamma(theme::HILL_ENERGY, (part * 2.0).min(1.0));
            paint.rect_filled(Rect::from_min_size(bar.min, vec2((bar.width() * part).max(18.0), 18.0)), 9.0, c);
        }
        if part < 0.25 && !h.over && (cx.now * 4.0) as i64 % 2 == 0 {
            paint.rect_stroke(bar, 9.0, Stroke::new(2.0, Color32::WHITE), StrokeKind::Outside);
        }
        text(paint, bar.center(), "Energy", FontId::proportional(13.0), 1.0);
        if h.row >= 5 {
            text(paint, pos2(bar.left() + 42.0, bar.bottom() + 16.0), &format!("Points x{}", (1 + h.row / 5).min(5)), bold(16.0), 1.0);
        }
        if h.dist == 0.0 {
            let font = bold((r.width() / 20.0).clamp(14.0, 22.0));
            for (i, t) in ["Knock things down for energy.", "Jump or go around what has a red sign.", "Jump: Space, or flick up"].iter().enumerate() {
                text(paint, pos2(r.center().x, r.top() + r.height() * 0.42 + i as f32 * font.size * 1.5), t, font.clone(), 1.0);
            }
        }
        if h.over {
            paint.rect_filled(r, 0.0, Color32::from_black_alpha(90));
        }
    }
}

fn text(paint: &Painter, at: Pos2, t: &str, font: FontId, fade: f32) {
    paint.text(at + vec2(1.0, 1.5), Align2::CENTER_CENTER, t, font.clone(), Color32::BLACK.gamma_multiply(0.7 * fade));
    paint.text(at, Align2::CENTER_CENTER, t, font, Color32::WHITE.gamma_multiply(fade));
}

fn rock(paint: &Painter, h: &Hill, foot: Pos2, s: f32) {
    let r = h.radius() * s;
    let flat = r * (1.0 - h.up * 0.25).max(0.4);
    paint.add(Shape::ellipse_filled(foot, vec2(flat * 1.1, flat * 0.32), Color32::from_black_alpha(90)));
    let c = foot - vec2(0.0, r * 0.9 + h.up * s);
    let roll = h.dist / h.radius();
    // A little uneven, and turning with the way sideways.
    let edge = (0..18).map(|i| {
        let a = i as f32 * std::f32::consts::TAU / 18.0;
        c + Vec2::angled(a) * r * (0.96 + 0.05 * (i as f32 * 2.4 + (roll * 0.5).sin()).sin())
    });
    paint.add(Shape::convex_polygon(edge.collect(), theme::HILL_ROCK, Stroke::new(1.5, theme::HILL_ROCK_DARK)));
    paint.circle_filled(c + vec2(-0.22, -0.28) * r, r * 0.55, theme::HILL_ROCK_LIGHT.gamma_multiply(0.35));
    // Dents on the side that is seen. They come over the top from behind and go down in front of it.
    for i in 0..9 {
        let (side, turn) = ((i as f32 * 1.9).sin() * 0.75, i as f32 * 2.1 - roll);
        let around = (1.0f32 - side * side).sqrt();
        let (y, front) = (turn.sin() * around, turn.cos() * around);
        if front > 0.1 {
            let d = r * (0.1 + 0.05 * (i % 3) as f32);
            paint.add(Shape::ellipse_filled(c + vec2(side, y) * r * 0.88, vec2(d, d * front.max(0.35)), theme::HILL_ROCK_DARK.gamma_multiply(front.min(1.0))));
        }
    }
}

/// One of the things on the hill, standing at `at`, with `s` pixels for a metre.
fn thing(paint: &Painter, kind: usize, at: Pos2, s: f32, seen: f32) {
    let c = |c: Color32| c.gamma_multiply(seen);
    let [one, two] = theme::hill_bits(kind).map(c);
    let p = |x: f32, up: f32| at + vec2(x, -up) * s;
    let block = |x: f32, up: f32, w: f32, high: f32, color: Color32| {
        paint.rect_filled(Rect::from_min_max(p(x - w / 2.0, up + high), p(x + w / 2.0, up)), s * 0.05, color);
    };
    let shape = |points: &[(f32, f32)], color: Color32| {
        paint.add(Shape::convex_polygon(points.iter().map(|q| p(q.0, q.1)).collect(), color, Stroke::NONE));
    };
    let k = &KINDS[kind];
    paint.add(Shape::ellipse_filled(at, vec2(k.half * 1.1, 0.22) * s, c(Color32::from_black_alpha(70))));
    match kind {
        0 => {
            for (x, y, r, color) in [(-0.35, 0.32, 0.34, two), (0.35, 0.34, 0.36, two), (0.0, 0.5, 0.42, one)] {
                paint.circle_filled(p(x, y), r * s, color);
            }
        }
        1 | 5 => {
            let (w, t) = (k.half, k.high);
            shape(&[(-w, 0.0), (-w * 0.9, t * 0.55), (-w * 0.35, t), (w * 0.4, t * 0.92), (w * 0.95, t * 0.5), (w, 0.0)], two);
            shape(&[(-w * 0.9, t * 0.55), (-w * 0.35, t), (w * 0.4, t * 0.92), (w * 0.05, t * 0.5)], one);
        }
        2 => {
            for y in [0.25, 0.6] {
                block(0.0, y, 2.4, 0.14, two);
            }
            for x in [-1.05, -0.35, 0.35, 1.05] {
                block(x, 0.0, 0.17, 0.9, one);
            }
        }
        3 => {
            let m = p(0.0, 0.58);
            for (r, color) in [(0.6, one), (0.42, two), (0.3, one), (0.13, two)] {
                paint.circle_filled(m, r * s, color);
            }
        }
        4 => {
            block(0.0, 0.0, 0.28, 1.0, two);
            for (y, w) in [(0.7, 0.95), (1.5, 0.78), (2.25, 0.58)] {
                shape(&[(-w, y), (0.0, y + 1.25), (w, y)], one);
                shape(&[(0.0, y), (0.0, y + 1.25), (w, y)], c(Color32::from_black_alpha(40)));
            }
        }
        6 => {
            block(0.0, 0.0, 2.6, 1.6, one);
            shape(&[(-1.6, 1.5), (-0.9, 2.8), (0.9, 2.8), (1.6, 1.5)], two);
            block(0.0, 0.0, 0.6, 1.1, two);
            block(0.85, 0.65, 0.45, 0.45, c(theme::HILL_SUN));
        }
        _ => {
            shape(&[(-1.1, 0.0), (-0.85, 4.0), (0.85, 4.0), (1.1, 0.0)], one);
            for (x, y) in [(-0.3, 0.9), (0.35, 1.6), (-0.3, 2.3)] {
                block(x, y, 0.5, 0.22, two);
            }
            for x in [-0.85, 0.0, 0.85] {
                block(x, 3.9, 0.55, 1.0, one);
            }
            block(0.0, 2.9, 0.4, 0.7, c(theme::HILL_SUN));
        }
    }
}
