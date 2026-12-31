use super::rules_quick::{Lamps, Sliding, Tubes};
use super::rules_small::Dir;
use crate::rng::Rng;
use crate::theme;
use crate::ui::{Cx, Heard, Play, Swipe, WIN, bold, direction, fit, new_game_menu, status, undo_key};
use eframe::egui::{Align2, Button, Color32, CornerRadius, Id, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use serde::{Deserialize, Serialize};

/// The old states of a puzzle.
#[derive(Clone)]
struct Before<T>(Vec<T>);
impl<T> Default for Before<T> {
    fn default() -> Self {
        Before(vec![])
    }
}
impl<T: Clone> Before<T> {
    fn keep(&mut self, t: &T) {
        self.0.push(t.clone());
        if self.0.len() > 300 {
            self.0.remove(0);
        }
    }
    fn button(&mut self, ui: &mut Ui, now: &mut T) {
        let can = !self.0.is_empty();
        if (ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || can && undo_key(ui)) && let Some(t) = self.0.pop() {
            *now = t;
        }
    }
}
fn field(ui: &Ui, r: Rect, name: String) -> Response {
    let f = ui.interact(r, Id::unique(&name), Sense::click());
    f.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    f
}
fn many(n: u32) -> String {
    if n == 1 { "1 move".into() } else { format!("{n} moves") }
}
/// The line above a puzzle, with the fewest moves so far.
fn line(cx: &Cx, key: &str, moves: u32, done: bool, start: &str) -> String {
    match (done, moves, cx.stats.get(key)) {
        (true, n, b) if b == n => format!("Solved in {}, your best", many(n)),
        (true, n, b) => format!("Solved in {}. Best: {b}", many(n)),
        (_, 0, _) => start.into(),
        (_, n, 0) => many(n),
        (_, n, b) => format!("{}   Best: {b}", many(n)),
    }
}

#[derive(Serialize, Deserialize)]
pub struct LampGame {
    pub lamps: Lamps,
    #[serde(skip)]
    before: Before<Lamps>,
    #[serde(skip)]
    hint: Option<usize>,
    /// With a hint, it does not count as a best result.
    #[serde(default)]
    helped: bool,
}
impl LampGame {
    pub fn new(rng: &mut Rng, n: usize) -> LampGame {
        LampGame { lamps: Lamps::new(rng, n), before: Before::default(), hint: None, helped: false }
    }
    pub fn going(&self) -> bool {
        self.lamps.moves > 0 && !self.lamps.done()
    }
}
impl Play for LampGame {
    fn heard(&self) -> Heard {
        Heard { moves: self.lamps.moves as usize, good: 0, end: self.lamps.done().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        new_game_menu(ui, |ui| {
            for (n, t) in [(4, "Small, 4 by 4"), (5, "Medium, 5 by 5"), (7, "Large, 7 by 7")] {
                if ui.button(t).clicked() {
                    *self = LampGame::new(cx.rng, n);
                }
            }
        });
        if !self.lamps.done() {
            self.before.button(ui, &mut self.lamps);
            if ui.button("Hint").clicked() {
                (self.hint, self.helped) = (self.lamps.hint(), true);
            }
        }
    }
    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (n, done) = (self.lamps.n, self.lamps.done());
        let key = format!("lamps-{n}");
        if status(ui, cx, &line(cx, &key, self.lamps.moves, done, "Lamps switch their neighbours. All off!"), done.then_some("Play again")) {
            *self = LampGame::new(cx.rng, n);
            return;
        }
        let (r, c) = fit(ui, n, n, 110.0);
        for i in 0..n * n {
            let cell = Rect::from_min_size(r.min + vec2((i % n) as f32, (i / n) as f32) * c, vec2(c, c)).shrink(c * 0.05);
            let on = self.lamps.on[i];
            let f = field(ui, cell, format!("Lamp {}{}", i + 1, if on { ", on" } else { "" }));
            let fill = if on { cx.p.accent } else { cx.p.raised };
            let paint = ui.painter();
            paint.rect_filled(cell, c * 0.16, fill);
            if on {
                paint.circle_filled(cell.center(), c * 0.2, Color32::from_white_alpha(110));
            }
            if self.hint == Some(i) || f.hovered() || f.has_focus() {
                paint.rect_stroke(cell, c * 0.16, Stroke::new(if self.hint == Some(i) { 4.0 } else { 1.5 }, cx.p.text), StrokeKind::Inside);
            }
            if f.clicked() && !done {
                self.before.keep(&self.lamps);
                self.lamps.press(i);
                self.hint = None;
                if self.lamps.done() {
                    cx.stats.add("lamps-won");
                    if !self.helped {
                        cx.stats.least(&key, self.lamps.moves);
                    }
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct SlideGame {
    pub tiles: Sliding,
    #[serde(skip)]
    before: Before<Sliding>,
    #[serde(skip)]
    swipe: Swipe,
    /// Where the tiles were, and since when they move.
    #[serde(skip)]
    from: Option<(Vec<u8>, f64)>,
}
impl SlideGame {
    pub fn new(rng: &mut Rng, n: usize) -> SlideGame {
        SlideGame { tiles: Sliding::new(rng, n), before: Before::default(), swipe: Swipe::default(), from: None }
    }
    pub fn going(&self) -> bool {
        self.tiles.moves > 0 && !self.tiles.done()
    }
    fn push(&mut self, i: usize, cx: &mut Cx) {
        let old = self.tiles.clone();
        if self.tiles.done() || !self.tiles.push(i) {
            return;
        }
        self.from = Some((old.cells.clone(), cx.now));
        self.before.keep(&old);
        if self.tiles.done() {
            cx.stats.add("sliding-won");
            cx.stats.least(&format!("sliding-{}", self.tiles.n), self.tiles.moves);
        }
    }
}
impl Play for SlideGame {
    fn heard(&self) -> Heard {
        Heard { moves: self.tiles.moves as usize, good: 0, end: self.tiles.done().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        new_game_menu(ui, |ui| {
            for (n, t) in [(3, "Small, 8 tiles"), (4, "Medium, 15 tiles"), (5, "Large, 24 tiles")] {
                if ui.button(t).clicked() {
                    *self = SlideGame::new(cx.rng, n);
                }
            }
        });
        if !self.tiles.done() {
            self.before.button(ui, &mut self.tiles);
        }
    }
    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (n, done) = (self.tiles.n, self.tiles.done());
        if status(ui, cx, &line(cx, &format!("sliding-{n}"), self.tiles.moves, done, "In order, with the hole at the end"), done.then_some("Play again")) {
            *self = SlideGame::new(cx.rng, n);
            return;
        }
        let (r, c) = fit(ui, n, n, 130.0);
        let all = ui.interact(r, ui.scope_id().with("sliding"), Sense::drag());
        let way = direction(ui).or_else(|| self.swipe.read(&all, false));
        if let Some(d) = way {
            // The tile on the other side of the hole moves that way.
            let h = self.tiles.hole();
            let i = match d {
                Dir::Left if h % n + 1 < n => Some(h + 1),
                Dir::Right if h % n > 0 => Some(h - 1),
                Dir::Up => Some(h + n).filter(|i| *i < n * n),
                Dir::Down => h.checked_sub(n),
                _ => None,
            };
            if let Some(i) = i {
                self.push(i, cx);
            }
        }
        let place = |i: usize| r.min + vec2((i % n) as f32, (i / n) as f32) * c;
        ui.painter().rect_filled(r.expand(c * 0.05), c * 0.1, cx.p.panel);
        let t = self.from.as_ref().filter(|_| cx.moving).map_or(1.0, |f| ((cx.now - f.1) as f32 / 0.1).clamp(0.0, 1.0));
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        let mut hit = None;
        for (i, v) in self.tiles.cells.iter().enumerate().filter(|x| *x.1 > 0) {
            let old = self.from.as_ref().and_then(|f| f.0.iter().position(|o| o == v)).unwrap_or(i);
            let cell = Rect::from_min_size(place(old).lerp(place(i), t), vec2(c, c)).shrink(c * 0.04);
            let f = field(ui, Rect::from_min_size(place(i), vec2(c, c)), format!("Tile {v}"));
            // From cyan to magenta, row by row, so that the picture helps too.
            let (fill, ink) = theme::tile(2 << ((*v as usize - 1) * 9 / (n * n - 2)));
            ui.painter().rect_filled(cell, c * 0.1, fill);
            if f.has_focus() {
                ui.painter().rect_stroke(cell, c * 0.1, Stroke::new(2.0, cx.p.text), StrokeKind::Inside);
            }
            ui.painter().text(cell.center(), Align2::CENTER_CENTER, v, bold(c * 0.4), ink);
            if f.clicked() {
                hit = Some(i);
            }
        }
        if let Some(i) = hit {
            self.push(i, cx);
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct TubeGame {
    pub water: Tubes,
    /// The deal, to begin it again.
    start: Tubes,
    #[serde(skip)]
    before: Before<Tubes>,
    #[serde(skip)]
    pick: Option<usize>,
    #[serde(skip)]
    hint: Option<(usize, usize)>,
    /// A hint was asked for, but there is no way from here.
    #[serde(skip)]
    lost: bool,
}
impl TubeGame {
    pub fn new(rng: &mut Rng, colours: usize) -> TubeGame {
        let water = Tubes::new(rng, colours);
        TubeGame { start: water.clone(), water, before: Before::default(), pick: None, hint: None, lost: false }
    }
    pub fn whole(&self) -> bool {
        self.water.whole() && self.start.whole() && self.start.tubes.len() == self.water.tubes.len()
    }
    pub fn going(&self) -> bool {
        self.water.moves > 0 && !self.water.done()
    }
}
const COLOURS: [u32; 12] = [0xE5484D, 0x3E8BFF, 0xF5C451, 0x3FAE5A, 0xC06BF0, 0xF58A3C, 0x67E8F9, 0xF7A1C4, 0x8C5A3C, 0xB4DE5A, 0x2F5FA8, 0xD9D9DE];
impl Play for TubeGame {
    fn heard(&self) -> Heard {
        Heard { moves: self.water.moves as usize, good: self.water.tubes.iter().filter(|t| Tubes::ready(t)).count(), end: self.water.done().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        new_game_menu(ui, |ui| {
            for (n, t) in [(5, "Easy, 5 colours"), (8, "Medium, 8 colours"), (12, "Hard, 12 colours")] {
                if ui.button(t).clicked() {
                    *self = TubeGame::new(cx.rng, n);
                }
            }
            if self.water.moves > 0 && ui.button("This one again").clicked() {
                (self.water, self.pick, self.hint, self.lost) = (self.start.clone(), None, None, false);
                self.before = Before::default();
            }
        });
        if !self.water.done() {
            let n = self.water.moves;
            self.before.button(ui, &mut self.water);
            if n != self.water.moves {
                (self.pick, self.hint, self.lost) = (None, None, false);
            }
            if ui.button("Hint").clicked() {
                self.hint = self.water.way(40_000).and_then(|w| w.first().copied());
                (self.pick, self.lost) = (None, self.hint.is_none());
            }
        }
    }
    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (all, done) = (self.water.tubes.len(), self.water.done());
        let colours = all - 2;
        let words = if self.lost || self.water.stuck() {
            "No way on from here. Undo a few moves.".into()
        } else if self.hint.is_some() {
            "Pour the first marked tube into the second".into()
        } else {
            line(cx, &format!("tubes-{colours}"), self.water.moves, done, "Pour until every tube has one colour")
        };
        if status(ui, cx, &words, done.then_some("Play again")) {
            *self = TubeGame::new(cx.rng, colours);
            return;
        }
        // As many in a row as makes them largest.
        let area = ui.available_rect_before_wrap();
        let (rows, u) = (1..=3).map(|r| (r, (area.width() / (all.div_ceil(r) as f32 * 1.5)).min(area.height() / (r as f32 * 5.4)).min(52.0))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((1, 20.0));
        let per = all.div_ceil(rows);
        let mut hit = None;
        for i in 0..all {
            let (x, y) = (i % per, i / per);
            let here = if y + 1 == rows { all - per * (rows - 1) } else { per };
            let left = area.center().x - here as f32 * u * 0.75;
            let top = area.center().y - rows as f32 * u * 2.7;
            let place = Rect::from_min_size(pos2(left + x as f32 * u * 1.5, top + y as f32 * u * 5.4), vec2(u * 1.5, u * 5.4));
            let t = &self.water.tubes[i];
            let f = field(ui, place, format!("Tube {}", i + 1));
            let up = if self.pick == Some(i) { u * 0.35 } else { 0.0 };
            let glass = Rect::from_min_size(place.min + vec2(u * 0.25, u * 0.75 - up), vec2(u, u * 4.3));
            let round = (u * 0.42) as u8;
            let edge = CornerRadius { nw: 3, ne: 3, sw: round, se: round };
            let paint = ui.painter();
            paint.rect_filled(glass, edge, cx.p.raised);
            for (k, v) in t.iter().enumerate() {
                let bottom = glass.bottom() - k as f32 * u;
                let c = COLOURS[*v as usize % COLOURS.len()];
                let water = Rect::from_min_max(pos2(glass.left() + 2.0, bottom - u - 0.5), pos2(glass.right() - 2.0, bottom - if k == 0 { 2.0 } else { 0.0 }));
                paint.rect_filled(water, if k == 0 { CornerRadius { nw: 0, ne: 0, sw: round, se: round } } else { CornerRadius::ZERO }, Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8));
                // Also a letter, for those who cannot tell all colours apart.
                paint.text(water.center(), Align2::CENTER_CENTER, (b'A' + v) as char, bold(u * 0.36), Color32::from_black_alpha(120));
            }
            let marked = self.pick == Some(i) || self.hint.is_some_and(|h| h.0 == i || h.1 == i);
            let line = if marked { Stroke::new(3.0, cx.p.accent) } else if f.hovered() || f.has_focus() { Stroke::new(2.0, cx.p.text) } else { Stroke::new(1.5, cx.p.dim) };
            paint.rect_stroke(glass, edge, line, StrokeKind::Outside);
            if let Some(h) = self.hint.filter(|h| h.0 == i || h.1 == i) {
                let at: Pos2 = glass.center_top() - vec2(0.0, u * 0.35);
                paint.text(at, Align2::CENTER_CENTER, if h.0 == i { "1" } else { "2" }, bold(u * 0.45), cx.p.text);
            }
            if f.clicked() {
                hit = Some(i);
            }
        }
        let Some(i) = hit.filter(|_| !done) else { return };
        match self.pick {
            Some(a) if a != i => {
                let old = self.water.clone();
                if self.water.pour(a, i) {
                    self.before.keep(&old);
                    (self.pick, self.hint, self.lost) = (None, None, false);
                    if self.water.done() {
                        cx.stats.add("tubes-won");
                        cx.stats.least(&format!("tubes-{colours}"), self.water.moves);
                    }
                } else {
                    self.pick = (!self.water.tubes[i].is_empty()).then_some(i);
                }
            }
            Some(_) => self.pick = None,
            None => self.pick = (!self.water.tubes[i].is_empty()).then_some(i),
        }
    }
}
