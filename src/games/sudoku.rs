use super::rules_sudoku::*;
use crate::rng::Rng;
use crate::ui::{Cx, Heard, WIN, Play, bold, fit, new_game_menu, status, tick, time, undo_key};
use eframe::egui::{Align2, Button, FontId, Key, Modifiers, Rect, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

const LEVELS: [(&str, usize, &str); 3] = [("Easy", 40, "sudoku-easy"), ("Medium", 32, "sudoku-medium"), ("Hard", 25, "sudoku-hard")];

#[derive(Serialize, Deserialize)]
pub struct Sudoku {
    pub given: Vec<u8>,
    pub now: Vec<u8>,
    /// A bit for each small number.
    notes: Vec<u16>,
    level: usize,
    secs: f64,
    /// A hint was used, so the time does not count.
    helped: bool,
    counted: bool,
    #[serde(skip)]
    pub answer: Vec<u8>,
    #[serde(skip)]
    before: Vec<(Vec<u8>, Vec<u16>)>,
    #[serde(skip)]
    pub sel: Option<usize>,
    #[serde(skip)]
    pencil: bool,
    /// Set in the puzzle of a day.
    #[serde(default)]
    pub day: Option<i32>,
    #[serde(skip)]
    row: u32,
    #[serde(skip)]
    last: Option<f64>,
    #[serde(skip)]
    record: bool,
}

impl Sudoku {
    pub fn new(rng: &mut Rng, level: usize) -> Sudoku {
        let g = make(rng, LEVELS[level].1).to_vec();
        Sudoku { now: g.clone(), given: g, notes: vec![0; 81], level, secs: 0.0, helped: false, counted: false, answer: vec![], before: vec![], sel: None, pencil: false, day: None, row: 0, last: None, record: false }.ready().unwrap()
    }
    /// The one of a day, the same for everybody.
    pub fn of_day(day: i32) -> Sudoku {
        Sudoku { day: Some(day), ..Sudoku::new(&mut Rng::new(day as u64 ^ 0x5D0), 1) }
    }
    /// Checks a saved game and solves it.
    pub fn ready(mut self) -> Option<Sudoku> {
        let g: Grid = self.given.clone().try_into().ok()?;
        let fits = self.now.len() == 81 && self.notes.len() == 81 && self.level < 3 && g.iter().chain(&self.now).all(|d| *d < 10) && (0..81).all(|i| g[i] == 0 || g[i] == self.now[i]);
        self.answer = solved(&g).filter(|_| fits)?.to_vec();
        Some(self)
    }
    pub fn won(&self) -> bool {
        self.now == self.answer
    }
    pub fn going(&self) -> bool {
        self.now != self.given && !self.won()
    }
    fn keep(&mut self) {
        self.before.push((self.now.clone(), self.notes.clone()));
    }
    pub fn enter(&mut self, d: u8) {
        let Some(i) = self.sel.filter(|&i| self.given[i] == 0 && !self.won()) else { return };
        self.keep();
        if d == 0 {
            (self.now[i], self.notes[i]) = (0, 0);
        } else if self.pencil {
            self.now[i] = 0;
            self.notes[i] ^= 1 << d;
        } else {
            self.now[i] = if self.now[i] == d { 0 } else { d };
            self.notes[i] = 0;
            // The small numbers around it have done their work.
            (0..81).filter(|&j| sees(i, j)).for_each(|j| self.notes[j] &= !(1 << d));
        }
    }
    fn hint(&mut self) {
        let wrong = |i: usize| self.now[i] != self.answer[i];
        if let Some(i) = self.sel.filter(|i| wrong(*i)).or_else(|| (0..81).find(|i| wrong(*i))) {
            self.keep();
            (self.now[i], self.notes[i], self.sel, self.helped) = (self.answer[i], 0, Some(i), true);
        }
    }
}

impl Play for Sudoku {
    fn heard(&self) -> Heard {
        let notes: usize = self.notes.iter().map(|n| n.count_ones() as usize).sum();
        let now: usize = self.now.iter().enumerate().map(|(i, d)| (i + 1) * *d as usize).sum();
        Heard { moves: now * 1000 + notes, good: 0, end: self.won().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut new = None;
        let day = super::word::today();
        new_game_menu(ui, |ui| {
            if ui.button(cx.stats.day_words("sudoku", day)).on_hover_text("The same for everybody").clicked() {
                new = Some(None);
            }
            for (i, (n, _, k)) in LEVELS.iter().enumerate() {
                let best = cx.stats.get(k);
                let t = if best > 0 { format!("{n} (best {})", time(best as f64)) } else { n.to_string() };
                if ui.button(t).clicked() {
                    new = Some(Some(i));
                }
            }
        });
        if let Some(l) = new {
            *self = l.map_or_else(|| Sudoku::of_day(day), |l| Sudoku::new(cx.rng, l));
        }
        let can = !self.before.is_empty() && !self.won();
        if ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || (can && undo_key(ui)) {
            (self.now, self.notes) = self.before.pop().unwrap();
        }
        if ui.add_enabled(!self.won(), Button::new("Hint")).on_hover_text("Fills one cell. The time does not count then.").clicked() {
            self.hint();
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let won = self.won();
        tick(ui, &mut self.secs, &mut self.last, !won, cx.now);
        if won && !self.counted {
            self.counted = true;
            cx.stats.add("sudoku-won");
            if let Some(d) = self.day {
                self.row = cx.stats.day("sudoku", d);
            }
            self.record = !self.helped && cx.stats.least(LEVELS[self.level].2, self.secs as u32);
        }
        let line = match won {
            true => format!("Solved in {}!{}", time(self.secs), if self.row > 1 { format!(" {} days in a row", self.row) } else if self.record { " Your best time".into() } else { String::new() }),
            _ => format!("{}   {}", if self.day.is_some() { "Puzzle of the day" } else { LEVELS[self.level].0 }, time(self.secs)),
        };
        if status(ui, cx, &line, won.then_some("Play again")) {
            *self = Sudoku::new(cx.rng, self.level);
        }

        ui.input_mut(|i| {
            for (n, k) in [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9].into_iter().enumerate() {
                if i.consume_key(Modifiers::NONE, k) {
                    self.enter(n as u8);
                }
            }
            if i.consume_key(Modifiers::NONE, Key::Delete) || i.consume_key(Modifiers::NONE, Key::Backspace) {
                self.enter(0);
            }
            if i.consume_key(Modifiers::NONE, Key::N) {
                self.pencil ^= true;
            }
        });
        if let Some(d) = crate::ui::direction(ui) {
            use super::rules_small::Dir::*;
            let s = self.sel.unwrap_or(40);
            let (x, y) = (s % 9, s / 9);
            self.sel = Some(match d {
                Left => y * 9 + (x + 8) % 9,
                Right => y * 9 + (x + 1) % 9,
                Up => (y + 8) % 9 * 9 + x,
                Down => (y + 1) % 9 * 9 + x,
            });
        }

        let area = ui.available_rect_before_wrap();
        let pad = 92.0;
        let field = area.with_max_y(area.bottom() - pad);
        let (r, c) = ui.scope_builder(UiBuilder::new().max_rect(field), |ui| fit(ui, 9, 9, 64.0)).inner;
        let p = &cx.p;
        ui.painter().rect_filled(r, 0.0, p.panel);
        for i in 0..81 {
            let q = Rect::from_min_size(r.min + vec2((i % 9) as f32, (i / 9) as f32) * c, vec2(c, c));
            let resp = ui.interact(q, ui.scope_id().with(("cell", i)), Sense::click());
            let d = self.now[i];
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Row {} column {}: {}", i / 9 + 1, i % 9 + 1, if d == 0 { "empty".into() } else { d.to_string() })));
            if resp.clicked() {
                self.sel = Some(i);
            }
            let paint = ui.painter();
            let clash = d > 0 && (0..81).any(|j| sees(i, j) && self.now[j] == d);
            if let Some(s) = self.sel {
                if s == i {
                    paint.rect_filled(q, 0.0, p.active);
                } else if d > 0 && self.now[s] == d {
                    paint.rect_filled(q, 0.0, p.select);
                } else if sees(s, i) {
                    paint.rect_filled(q, 0.0, p.raised.gamma_multiply(0.55));
                }
            }
            let given = self.given[i] > 0;
            let ink = if clash { p.error } else if given { p.text } else { p.accent };
            if d > 0 {
                paint.text(q.center(), Align2::CENTER_CENTER, d, if given { bold(c * 0.52) } else { FontId::proportional(c * 0.52) }, ink);
            } else {
                for n in (1..=9u32).filter(|n| self.notes[i] >> n & 1 == 1) {
                    let at = q.min + vec2(((n - 1) % 3) as f32 * 0.29 + 0.21, ((n - 1) / 3) as f32 * 0.29 + 0.21) * c;
                    paint.text(at, Align2::CENTER_CENTER, n, FontId::proportional(c * 0.23), p.dim);
                }
            }
        }
        for k in 0..=9 {
            let s = if k % 3 == 0 { Stroke::new(2.0, p.dim) } else { Stroke::new(1.0, p.line) };
            let v = k as f32 * c;
            ui.painter().vline(r.left() + v, r.y_range(), s);
            ui.painter().hline(r.x_range(), r.top() + v, s);
        }

        // The numbers, for the mouse and for fingers.
        let w = ((area.width().min(520.0) + 6.0) / 9.0 - 6.0).max(16.0);
        let row = Rect::from_center_size(area.center_bottom() - vec2(0.0, pad / 2.0 - 5.0), vec2(9.0 * w + 48.0, pad - 14.0));
        ui.scope_builder(UiBuilder::new().max_rect(row), |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().button_padding.x = 0.0;
                for d in 1..=9u8 {
                    let left = self.now.iter().filter(|n| **n == d).count() < 9;
                    let t = eframe::egui::RichText::new(d.to_string()).size(18.0);
                    if ui.add_enabled(left, Button::new(t).min_size(vec2(w, 38.0))).clicked() {
                        self.enter(d);
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.add(Button::new("Small numbers").selected(self.pencil)).on_hover_text("N: note what is possible in a cell").clicked() {
                    self.pencil ^= true;
                }
                if ui.button("Clear cell").on_hover_text("Delete").clicked() {
                    self.enter(0);
                }
            });
        });
    }
}
