use super::rules_small::{Dir, Slide, Tiles};
use crate::rng::Rng;
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, Play, Swipe, bold, direction, fit, status, undo_key};
use eframe::egui::{Align2, Button, Pos2, Rect, Role, Sense, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct TileGame {
    pub tiles: Tiles,
    #[serde(skip)]
    before: Vec<Tiles>,
    #[serde(skip)]
    slides: Vec<Slide>,
    #[serde(skip)]
    new: Option<usize>,
    #[serde(skip)]
    at: f64,
    #[serde(skip)]
    swipe: Swipe,
}

impl TileGame {
    pub fn new(rng: &mut Rng) -> TileGame {
        TileGame { tiles: Tiles::new(rng), before: vec![], slides: vec![], new: None, at: 0.0, swipe: Swipe::default() }
    }
    pub fn going(&self) -> bool {
        self.tiles.score > 0 && !self.tiles.stuck()
    }
    fn push(&mut self, d: Dir, cx: &mut Cx) {
        let old = self.tiles.clone();
        let s = self.tiles.push(d);
        if s.is_empty() {
            return;
        }
        self.before.push(old);
        if self.before.len() > 100 {
            self.before.remove(0);
        }
        (self.slides, self.new, self.at) = (s, self.tiles.add(cx.rng), cx.now);
        cx.stats.most("2048", self.tiles.score);
    }
}

impl Play for TileGame {
    fn heard(&self) -> Heard {
        let t = &self.tiles;
        Heard { moves: t.cells.iter().enumerate().map(|(i, v)| (i + 1) * *v as usize).sum(), good: t.score as usize, end: t.stuck().then_some(LOSE) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if ui.button("New game").clicked() {
            *self = TileGame::new(cx.rng);
        }
        let can = !self.before.is_empty();
        if ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || (can && undo_key(ui)) {
            self.tiles = self.before.pop().unwrap();
            self.slides.clear();
            self.new = None;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let stuck = self.tiles.stuck();
        let score = format!("{} points   Best: {}", self.tiles.score, cx.stats.get("2048").max(self.tiles.score));
        let line = if stuck {
            format!("No move left. {score}")
        } else if self.tiles.score == 0 {
            "Push the tiles with the arrow keys or by swiping".into()
        } else {
            score
        };
        if status(ui, cx, &line, stuck.then_some("Play again")) {
            *self = TileGame::new(cx.rng);
        }
        let (r, c) = fit(ui, 4, 4, 130.0);
        let resp = ui.interact(r, ui.scope_id().with("tiles"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Tiles: {:?}", self.tiles.cells)));
        if let Some(d) = direction(ui).or_else(|| self.swipe.read(&resp, false)) {
            self.push(d, cx);
        }
        let paint = ui.painter();
        paint.rect_filled(r.expand(c * 0.05), c * 0.1, cx.p.panel);
        let mid = |i: usize| r.min + vec2((i % 4) as f32 + 0.5, (i / 4) as f32 + 0.5) * c;
        for i in 0..16 {
            paint.rect_filled(Rect::from_center_size(mid(i), vec2(c, c) * 0.9), c * 0.08, cx.p.raised);
        }
        let tile = |at: Pos2, v: u32, k: f32| {
            let (fill, ink) = theme::tile(v);
            paint.rect_filled(Rect::from_center_size(at, vec2(c, c) * 0.9 * k), c * 0.08, fill);
            let size = [0.42, 0.42, 0.36, 0.29, 0.24, 0.2][v.to_string().len().min(6) - 1];
            paint.text(at, Align2::CENTER_CENTER, v, bold(c * size * k), ink);
        };
        let t = if cx.moving { (cx.now - self.at) as f32 } else { 9.0 };
        if t < 0.2 {
            ui.ctx().request_repaint();
        }
        if t < 0.09 && !self.slides.is_empty() {
            for s in &self.slides {
                tile(mid(s.from).lerp(mid(s.to), t / 0.09), s.value, 1.0);
            }
            return;
        }
        for i in (0..16).filter(|&i| self.tiles.cells[i] > 0) {
            // New and joined tiles pop up for a moment.
            let k = ((t - 0.09) / 0.1).clamp(0.0, 1.0);
            let joined = self.slides.iter().any(|s| s.to == i && s.value < self.tiles.cells[i]);
            tile(mid(i), self.tiles.cells[i], if self.new == Some(i) { 0.4 + 0.6 * k } else if joined { 1.0 + 0.12 * (k * std::f32::consts::PI).sin() } else { 1.0 });
        }
    }
}
