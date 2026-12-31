use super::rules_picture::{CROSS, FULL, Picture};
use crate::ui::{Cx, Heard, WIN, Play, bold, new_game_menu, status, tick, time, undo_key};
use eframe::egui::{Align2, Button, Event, Key, Modifiers, PointerButton, Pos2, Rect, Role, Sense, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

const SIZES: [(&str, usize, &str); 3] = [("Small", 5, "picture-5"), ("Medium", 10, "picture-10"), ("Large", 15, "picture-15")];

#[derive(Serialize, Deserialize)]
pub struct PictureGame {
    pub board: Picture,
    secs: f64,
    counted: bool,
    /// Squares were filled in by the game.
    helped: bool,
    #[serde(skip)]
    crossing: bool,
    /// Set in the puzzle of a day.
    #[serde(default)]
    pub day: Option<i32>,
    #[serde(skip)]
    row: u32,
    #[serde(skip)]
    last: Option<f64>,
    #[serde(skip)]
    record: bool,
    /// What is being drawn, and the marks before each stroke.
    #[serde(skip)]
    stroke: Option<u8>,
    #[serde(skip)]
    old: Vec<Vec<u8>>,
}

impl PictureGame {
    pub fn new(rng: &mut crate::rng::Rng, n: usize) -> PictureGame {
        PictureGame { board: Picture::new(n, rng), secs: 0.0, counted: false, helped: false, crossing: false, day: None, row: 0, last: None, record: false, stroke: None, old: vec![] }
    }
    /// The one of a day, the same for everybody.
    pub fn of_day(day: i32) -> PictureGame {
        PictureGame { day: Some(day), ..PictureGame::new(&mut crate::rng::Rng::new(day as u64 ^ 0x91C), 10) }
    }
    pub fn going(&self) -> bool {
        self.board.marks.iter().any(|m| *m != 0) && !self.board.won()
    }
    fn undo(&mut self) {
        if let Some(m) = self.old.pop() {
            self.board.marks = m;
        }
    }
    /// Sets one square right: a wrong one first, else one that can be known by now.
    fn help(&mut self) {
        let b = &mut self.board;
        let right = |b: &Picture, i: usize| if b.answer[i] { FULL } else { CROSS };
        let wrong = (0..b.marks.len()).find(|&i| b.marks[i] != 0 && b.marks[i] != right(b, i));
        let Some(i) = wrong.or_else(|| (0..b.marks.len()).find(|&i| b.marks[i] == 0 && b.answer[i])) else { return };
        self.old.push(b.marks.clone());
        b.marks[i] = right(b, i);
        self.helped = true;
    }
}

impl Play for PictureGame {
    fn heard(&self) -> Heard {
        let b = &self.board;
        Heard { moves: b.marks.iter().map(|m| *m as usize).sum(), good: 0, end: b.won().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut new = None;
        let day = super::word::today();
        new_game_menu(ui, |ui| {
            if ui.button(cx.stats.day_words("picture", day)).on_hover_text("The same for everybody").clicked() {
                new = Some(None);
            }
            for (name, n, k) in SIZES {
                let best = cx.stats.get(k);
                let t = if best > 0 { format!("{name} (best {})", time(best as f64)) } else { name.to_string() };
                if ui.button(t).on_hover_text(format!("{n} × {n}")).clicked() {
                    new = Some(Some(n));
                }
            }
        });
        if let Some(n) = new {
            *self = n.map_or_else(|| PictureGame::of_day(day), |n| PictureGame::new(cx.rng, n));
        }
        let on = !self.board.won();
        if ui.add_enabled(on, Button::new("Hint")).on_hover_text("Sets one square right. The time does not count then.").clicked() {
            self.help();
        }
        if ui.add_enabled(on && !self.old.is_empty(), Button::new("Undo")).clicked() || on && undo_key(ui) {
            self.undo();
        }
        let b = ui.add(Button::new("Crosses").selected(self.crossing)).on_hover_text("X: marks squares that stay empty. The right button always does.");
        if b.clicked() || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::X)) {
            self.crossing ^= true;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let won = self.board.won();
        let going = self.going();
        tick(ui, &mut self.secs, &mut self.last, going, cx.now);
        let n = self.board.n;
        if won && !self.counted {
            self.counted = true;
            cx.stats.add("picture-won");
            if let Some(d) = self.day {
                self.row = cx.stats.day("picture", d);
            }
            if let Some(s) = SIZES.iter().find(|s| s.1 == n && !self.helped) {
                self.record = cx.stats.least(s.2, self.secs as u32);
            }
        }
        let line = if won {
            format!("Done in {}!{}", time(self.secs), if self.row > 1 { format!(" {} days in a row", self.row) } else if self.record { " Your best time".into() } else { String::new() })
        } else if !going && self.day.is_some() {
            "Puzzle of the day: the numbers are the runs of filled squares".into()
        } else if !going {
            "The numbers are the runs of filled squares".into()
        } else {
            time(self.secs)
        };
        if status(ui, cx, &line, won.then_some("Next one")) {
            *self = PictureGame::new(cx.rng, n);
            return;
        }
        let clues: Vec<Vec<usize>> = (0..n * 2).map(|i| self.board.clues(i)).collect();
        // Beside the squares there is room for the longest list of numbers.
        let most = |r: std::ops::Range<usize>| clues[r].iter().map(Vec::len).max().unwrap_or(1).max(2) as f32 * 0.62 + 0.3;
        let (left, top) = (most(0..n), most(n..n * 2));
        let area = ui.available_rect_before_wrap();
        let c = (area.width() / (n as f32 + left)).min(area.height() / (n as f32 + top)).min(54.0).floor().max(8.0);
        let all = Rect::from_center_size(area.center(), vec2(n as f32 + left, n as f32 + top) * c);
        let from = (all.min + vec2(left, top) * c).round();
        let board = Rect::from_min_size(from, vec2(c, c) * n as f32);
        let cell = |p: Pos2| board.contains(p).then(|| ((p.x - from.x) / c) as usize + ((p.y - from.y) / c) as usize * n).filter(|i| *i < n * n);

        // A stroke fills all the squares it passes, or clears them if it began on one of its own.
        let events = if won { vec![] } else { ui.input(|i| i.events.clone()) };
        let mine = |p: Pos2| ui.ctx().layer_id_at(p) == Some(ui.layer_id());
        for e in events {
            match e {
                Event::PointerButton { pos, button, pressed: true, .. } if mine(pos) => {
                    let Some(i) = cell(pos) else { continue };
                    let want = if self.crossing || button == PointerButton::Secondary { CROSS } else { FULL };
                    let v = if self.board.marks[i] == want { 0 } else { want };
                    self.old.push(self.board.marks.clone());
                    self.stroke = Some(v);
                    self.board.marks[i] = v;
                }
                Event::PointerButton { pressed: false, .. } | Event::PointerGone => self.stroke = None,
                Event::PointerMoved(pos) => {
                    if let (Some(v), Some(i)) = (self.stroke, cell(pos)) {
                        // It goes over open squares, and wipes only what it began to wipe.
                        let now = self.board.marks[i];
                        let began = self.old.last().map_or(0, |o| o[i]);
                        if v == 0 || (now == 0 && began == 0) {
                            self.board.marks[i] = v;
                        }
                    }
                }
                _ => {}
            }
        }

        let p = &cx.p;
        let at = ui.input(|i| i.pointer.hover_pos()).and_then(cell);
        for i in 0..n * 2 {
            let done = self.board.done(i);
            let col = i >= n;
            let k = i % n;
            let here = !won && at.is_some_and(|a| if col { a % n == k } else { a / n == k });
            let strip = if col { Rect::from_min_max(Pos2::new(from.x + k as f32 * c, all.top()), Pos2::new(from.x + (k + 1) as f32 * c, from.y)) } else { Rect::from_min_max(Pos2::new(all.left(), from.y + k as f32 * c), Pos2::new(from.x, from.y + (k + 1) as f32 * c)) };
            if here {
                ui.painter().rect_filled(strip.shrink(1.0), c * 0.12, p.raised);
            }
            let color = if done { p.dim.gamma_multiply(0.6) } else { p.text };
            for (j, v) in clues[i].iter().rev().enumerate() {
                let off = (j as f32 * 0.62 + 0.42) * c;
                let q = if col { Pos2::new(strip.center().x, from.y - off) } else { Pos2::new(from.x - off, strip.center().y) };
                ui.painter().text(q, Align2::CENTER_CENTER, v, bold((c * 0.44).max(9.0)), color);
            }
        }
        for i in 0..n * n {
            let q = Rect::from_min_size(from + vec2((i % n) as f32, (i / n) as f32) * c, vec2(c, c));
            let resp = ui.interact(q, ui.scope_id().with(("square", i)), Sense::hover());
            let m = self.board.marks[i];
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, !won, format!("Row {} column {}: {}", i / n + 1, i % n + 1, ["open", "filled", "crossed"][m.min(2) as usize])));
            let paint = ui.painter();
            let full = m == FULL;
            // The finished picture loses its lines.
            let r = if won && full { q } else { q.shrink(if c > 20.0 { 1.0 } else { 0.5 }) };
            let fill = if full { p.accent } else if won { p.bg } else if at == Some(i) { p.active } else { p.raised };
            paint.rect_filled(r, if won { 0.0 } else { c * 0.1 }, fill);
            if m == CROSS && !won {
                let d = vec2(c, c) * 0.2;
                let s = eframe::egui::Stroke::new((c * 0.06).max(1.0), p.dim);
                paint.line_segment([q.center() - d, q.center() + d], s);
                paint.line_segment([q.center() + vec2(-d.x, d.y), q.center() + vec2(d.x, -d.y)], s);
            }
        }
        if !won {
            for k in (5..n).step_by(5) {
                let o = k as f32 * c;
                let s = eframe::egui::Stroke::new(1.5, p.dim);
                ui.painter().line_segment([from + vec2(o, 0.0), from + vec2(o, board.height())], s);
                ui.painter().line_segment([from + vec2(0.0, o), from + vec2(board.width(), o)], s);
            }
        }
    }
}
