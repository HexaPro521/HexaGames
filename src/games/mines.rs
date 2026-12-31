use super::rules_small::Field;
use crate::art::{FLAG, MINE};
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, WIN, Play, bold, fit, new_game_menu, status, tick, time};
use eframe::egui::{Align2, Button, Key, Modifiers, Rect, Role, Sense, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

const SIZES: [(&str, usize, usize, usize, &str); 3] = [("Small", 9, 9, 10, "mines-small"), ("Medium", 16, 16, 40, "mines-medium"), ("Large", 30, 16, 99, "mines-large")];

#[derive(Serialize, Deserialize)]
pub struct Mines {
    pub field: Field,
    size: usize,
    secs: f64,
    counted: bool,
    #[serde(skip)]
    flagging: bool,
    #[serde(skip)]
    last: Option<f64>,
    #[serde(skip)]
    record: bool,
}

impl Mines {
    pub fn new(size: usize) -> Mines {
        let (_, w, h, m, _) = SIZES[size];
        Mines { field: Field::new(w, h, m), size, secs: 0.0, counted: false, flagging: false, last: None, record: false }
    }
    pub fn going(&self) -> bool {
        self.field.started() && !self.field.over()
    }
}

impl Play for Mines {
    fn heard(&self) -> Heard {
        let f = &self.field;
        let end = if f.won() { Some(WIN) } else { f.over().then_some(LOSE) };
        Heard { moves: f.cells.iter().map(|c| c.open as usize + c.flag as usize).sum(), good: 0, end }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut new = None;
        new_game_menu(ui, |ui| {
            for (i, (n, w, h, m, k)) in SIZES.iter().enumerate() {
                let best = cx.stats.get(k);
                let t = if best > 0 { format!("{n} (best {})", time(best as f64)) } else { n.to_string() };
                if ui.button(t).on_hover_text(format!("{w} × {h} with {m} mines")).clicked() {
                    new = Some(i);
                }
            }
        });
        if let Some(s) = new {
            *self = Mines::new(s);
        }
        let flags = ui.add(Button::new("Flags").selected(self.flagging)).on_hover_text("F: clicks set flags. The right button always does.");
        if flags.clicked() || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F)) {
            self.flagging ^= true;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        self.size = self.size.min(2);
        let going = self.going();
        tick(ui, &mut self.secs, &mut self.last, going, cx.now);
        let (over, won) = (self.field.over(), self.field.won());
        if won && !self.counted {
            self.counted = true;
            cx.stats.add("mines-won");
            self.record = cx.stats.least(SIZES[self.size].4, self.secs as u32);
        }
        let line = if won {
            format!("All found in {}!{}", time(self.secs), if self.record { " Your best time" } else { "" })
        } else if over {
            "Bang! That was a mine".into()
        } else {
            format!("{} mines left   {}", self.field.mines as i32 - self.field.flags() as i32, time(self.secs))
        };
        if status(ui, cx, &line, over.then_some("Play again")) {
            *self = Mines::new(self.size);
        }
        let f = &self.field;
        // Tall windows turn the wide field.
        let area = ui.available_size();
        let turn = f.w > f.h && area.y > area.x;
        let (r, c) = if turn { fit(ui, f.h, f.w, 48.0) } else { fit(ui, f.w, f.h, 48.0) };
        let mut act = None;
        for i in 0..f.cells.len() {
            let (x, y) = if turn { (i / f.w, i % f.w) } else { (i % f.w, i / f.w) };
            let q = Rect::from_min_size(r.min + vec2(x as f32, y as f32) * c, vec2(c, c));
            let resp = ui.interact(q, ui.scope_id().with(("cell", i)), Sense::click());
            let cell = f.cells[i];
            let n = f.count(i);
            resp.widget_info(|| {
                let t = if cell.flag { "flag".into() } else if !cell.open { "closed".into() } else if cell.mine { "mine".into() } else { n.to_string() };
                WidgetInfo::labeled(Role::Button, !over, format!("Row {} column {}: {t}", i / f.w + 1, i % f.w + 1))
            });
            if resp.clicked() {
                act = Some((i, self.flagging && !cell.open));
            } else if resp.secondary_clicked() {
                act = Some((i, true));
            }
            let (paint, p) = (ui.painter(), &cx.p);
            let show = cell.open || (over && cell.mine && !cell.flag);
            let fill = match (show, resp.hovered() && !over) {
                _ if f.hit == Some(i) => p.error.gamma_multiply(0.6),
                (true, _) => p.panel,
                (_, true) => p.active,
                _ => p.raised,
            };
            paint.rect_filled(q.shrink(if c > 20.0 { 1.0 } else { 0.5 }), c * 0.12, fill);
            if cell.flag {
                cx.art.sign(paint, FLAG, q.shrink(c * 0.12), if over && !cell.mine { p.dim } else { p.accent });
                if over && !cell.mine {
                    paint.line_segment([q.min + vec2(c, c) * 0.2, q.max - vec2(c, c) * 0.2], (c * 0.08, p.error));
                }
            } else if show && cell.mine {
                cx.art.sign(paint, MINE, q.shrink(c * 0.12), p.text);
            } else if show && n > 0 {
                paint.text(q.center(), Align2::CENTER_CENTER, n, bold(c * 0.56), theme::count(n, p.dark));
            }
        }
        match act {
            Some((i, true)) => self.field.flag(i),
            Some((i, false)) => self.field.open(i, cx.rng),
            None => {}
        }
    }
}
