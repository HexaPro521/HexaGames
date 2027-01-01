use super::hill_view::{Bit, Eye, Look, View};
use super::rules_hill::{Event, FULL, Hill, KINDS, STEP, WIDE};
use super::rules_small::Dir;
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, Play, Swipe, bold, direction, status};
use eframe::egui::{Align2, Color32, FontId, Key, Modifiers, Painter, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2};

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
    /// How far it has rolled to the side.
    side: f32,
    view: Option<View>,
}

impl HillGame {
    pub fn pause(&mut self) {
        self.on = false;
    }
    fn fresh(&mut self) {
        // The pictures take a moment to make, so they stay.
        *self = HillGame { view: self.view.take(), ..HillGame::default() };
    }

    fn happened(&mut self, e: Event, at: f32, cx: &mut Cx) {
        let word = |text: String, x, big| Word { text, x, age: 0.0, big };
        let sound = match e {
            Event::Broke { kind, x, points } => {
                self.words.push(word(format!("+{points}"), x, false));
                let k = &KINDS[kind];
                let mut f = || cx.rng.below(1000) as f32 / 500.0 - 1.0;
                let speed = self.hill.as_ref().map_or(15.0, |h| h.speed);
                let chunks = if cx.moving { 7 + k.energy as usize / 2 } else { 0 };
                for _ in 0..chunks {
                    let go = [f() * 5.0, 4.0 + f() * 3.0, speed * (1.15 + f() * 0.4)];
                    self.bits.push(Bit { x: x + f() * k.half, up: 0.2 + (f() + 1.0) * k.high * 0.35, at: at + 0.8, go, big: (0.1 + (f() + 1.0) * 0.1) * if k.size > 0 { 1.5 } else { 1.0 }, age: 0.0, look: Look::Chunk(kind) });
                }
                for _ in 0..chunks / 2 {
                    self.bits.push(Bit { x: x + f() * k.half, up: 0.3 + f() * 0.3, at: at + 0.5, go: [f() * 2.0, 1.2, speed * (0.7 + f() * 0.2)], big: 0.9 + f() * 0.3 + k.half * 0.4, age: 0.0, look: Look::Dust });
                }
                if matches!(kind, 0 | 4) {
                    let side = if x > self.hill.as_ref().map_or(0.0, |h| h.x) { 1.0 } else { -1.0 };
                    self.bits.push(Bit { x, up: 0.0, at: at + 1.0, go: [side * 2.0, 3.0, speed * 1.05], big: 1.0, age: 0.0, look: Look::Plant(kind, side) });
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
            Event::Land => {
                self.shake = self.shake.max(0.18);
                self.dust(7, cx);
                "knock"
            }
        };
        if cx.sound {
            crate::sound::say(sound);
        }
    }

    fn dust(&mut self, n: usize, cx: &mut Cx) {
        let Some(h) = self.hill.as_ref().filter(|_| cx.moving) else { return };
        for _ in 0..n {
            let mut f = || cx.rng.below(1000) as f32 / 500.0 - 1.0;
            self.bits.push(Bit { x: h.x + f() * h.radius() * 0.8, up: 0.1, at: h.dist - 0.4, go: [f() * 1.2, 0.9 + f() * 0.4, h.speed * 0.45], big: 0.5 + f() * 0.2, age: 0.35, look: Look::Dust });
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
            let x = h.x;
            let events = h.step(steer, std::mem::take(&mut self.jump), cx.rng);
            let (at, rolls) = (h.dist, h.up == 0.0 && h.speed > 12.0);
            self.side += h.x - x;
            if rolls && cx.rng.below(7) == 0 {
                self.dust(1, cx);
            }
            for e in events {
                self.happened(e, at, cx);
            }
        }
        for b in &mut self.bits {
            b.age += dt;
            (b.x, b.up, b.at) = (b.x + b.go[0] * dt, (b.up + b.go[1] * dt).max(0.0), b.at + b.go[2] * dt);
            b.go[1] -= 16.0 * dt;
        }
        self.bits.retain(|b| b.age < 1.3);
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
            // Where the rock is on the screen, and the pixels for a metre there.
            let rock = self.hill.as_ref().and_then(|h| Eye::new(h, r, Vec2::ZERO).spot(h.x, 0.0, h.dist)).unwrap_or((r.center(), 50.0));
            let steer = match resp.interact_pointer_pos() {
                // The rock rolls to where the finger is.
                Some(p) if resp.is_pointer_button_down_on() => (p.x - rock.0.x) / rock.1 * 1.5,
                _ => right as i32 as f32 - left as i32 as f32,
            };
            self.advance(ui, cx, steer);
            if let Some(h) = &self.hill {
                cx.stats.most("hill", h.score);
                self.on = !h.over;
            }
        }
        let Some(h) = &self.hill else { return };
        let mut shake = Vec2::ZERO;
        if cx.moving && self.on && self.shake > 0.0 {
            let t = cx.now as f32 * 70.0;
            shake = vec2(t.sin(), (t * 1.3).cos()) * self.shake * r.height() * 0.03;
        }
        let view = self.view.get_or_insert_with(|| View::new(ui.ctx()));
        let eye = Eye::new(h, r, shake);
        let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        view.show(&paint, r, &eye, h, &self.bits, self.side);
        self.signs(&paint, r, &eye, h, cx);
    }
}

impl HillGame {
    /// What is written over the picture.
    fn signs(&self, paint: &Painter, r: Rect, eye: &Eye, h: &Hill, cx: &Cx) {
        let size = h.size();
        for t in h.things.iter().rev().filter(|t| !t.done && KINDS[t.kind].size > size && t.at > h.dist && t.at < h.dist + 65.0) {
            if let Some((p, s)) = eye.spot(t.x, KINDS[t.kind].high, t.at) {
                // It stays readable from far away.
                let b = (s * 0.3).clamp(7.0, 15.0);
                let c = p - vec2(0.0, b * 1.5);
                paint.circle(c, b, theme::HILL_WARN, Stroke::new(1.5, Color32::WHITE));
                paint.text(c, Align2::CENTER_CENTER, "!", bold(b * 1.5), Color32::WHITE);
            }
        }
        for w in &self.words {
            let fade = ((if w.big { 2.2 } else { 0.9 } - w.age) * 3.0).clamp(0.0, 1.0);
            let (at, font) = if w.big {
                (pos2(r.center().x, r.top() + r.height() * 0.3), bold((r.width() / 21.0).clamp(14.0, 24.0)))
            } else {
                let x = w.x.clamp(-WIDE + 1.0, WIDE - 1.0);
                (eye.spot(x, 2.4 + w.age * 1.5, h.dist).map_or(r.center(), |p| p.0), bold(20.0))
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
