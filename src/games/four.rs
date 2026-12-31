use super::rules_four::{Four, H, W};
use crate::theme;
use crate::ui::{Cx, Heard, DRAW, LOSE, WIN, Play, fit, new_game_menu, status, undo_key};
use eframe::egui::{Button, CursorIcon, Key, Modifiers, Pos2, Role, Sense, Stroke, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

const LEVELS: [&str; 3] = ["Easy", "Medium", "Hard"];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FourGame {
    pub game: Four,
    /// None: two people.
    pub level: Option<usize>,
    /// The side that the computer plays.
    pub computer: usize,
    counted: bool,
    /// When the last disc was dropped.
    #[serde(skip)]
    at: f64,
    /// The column that the arrow keys have chosen.
    #[serde(skip)]
    key: Option<usize>,
}

impl FourGame {
    pub fn new(level: Option<usize>, computer: usize) -> FourGame {
        FourGame { level, computer, ..Default::default() }
    }
    pub fn ready(mut self) -> Option<FourGame> {
        self.game = self.game.whole()?;
        (self.computer < 2 && self.level.is_none_or(|l| l < 3)).then_some(self)
    }
    pub fn going(&self) -> bool {
        !self.game.moves.is_empty() && !self.game.over()
    }
    fn waits(&self) -> bool {
        self.level.is_some() && self.game.turn() == self.computer && !self.game.over()
    }
    fn drop(&mut self, col: usize, cx: &mut Cx) {
        if self.game.play(col) {
            self.at = cx.now;
            if self.game.winner().is_some_and(|w| w != self.computer) && self.level.is_some() && !self.counted {
                cx.stats.add("four-won");
                self.counted = true;
            }
        }
    }
    /// The next game with the other side beginning.
    fn again(&mut self) {
        *self = FourGame::new(self.level, 1 - self.computer);
    }
}

impl Play for FourGame {
    fn heard(&self) -> Heard {
        let g = &self.game;
        let end = match g.winner() {
            Some(w) if self.level.is_some() && w == self.computer => Some(LOSE),
            Some(_) => Some(WIN),
            None => g.over().then_some(DRAW),
        };
        Heard { moves: g.moves.len(), good: 0, end }
    }
    fn bar(&mut self, ui: &mut Ui, _: &mut Cx) {
        new_game_menu(ui, |ui| {
            for (i, l) in LEVELS.iter().enumerate() {
                if ui.button(format!("Computer: {l}")).clicked() {
                    *self = FourGame::new(Some(i), 1);
                }
            }
            if ui.button("Two players").clicked() {
                *self = FourGame::new(None, 1);
            }
        });
        // Against the computer, its answer goes back too.
        let n = if self.level.is_none() || self.game.turn() == self.computer { 1 } else { 2 };
        let can = self.game.moves.len() >= n;
        if ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || (can && undo_key(ui)) {
            (0..n).for_each(|_| self.game.undo());
            self.at = 0.0;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        const NAMES: [&str; 2] = ["Cyan", "Magenta"];
        let g = &self.game;
        let t = match (g.winner(), self.level) {
            (Some(w), Some(_)) if w == self.computer => "The computer has four in a row".into(),
            (Some(_), Some(_)) => "Four in a row. You win!".into(),
            (Some(w), None) => format!("Four in a row. {} wins!", NAMES[w]),
            (None, _) if g.over() => "The board is full. Nobody wins.".into(),
            (None, Some(_)) if self.waits() => "The computer thinks…".into(),
            (None, Some(l)) => format!("Your turn. You are {}. Level: {}", NAMES[1 - self.computer].to_lowercase(), LEVELS[l]),
            (None, None) => format!("{} moves", NAMES[g.turn()]),
        };
        if status(ui, cx, &t, g.over().then_some("Play again")) {
            self.again();
        }
        let since = cx.now - self.at;
        if self.waits() {
            // Not before the last disc has landed.
            if since > 0.55 || !cx.moving {
                let c = self.game.think(self.level.unwrap(), cx.rng);
                self.drop(c, cx);
            } else {
                ui.ctx().request_repaint();
            }
        }
        // One row above the board shows the disc that will fall.
        let (all, c) = fit(ui, W, H + 1, 92.0);
        let mut r = all;
        r.min.y += c;
        let mine = !self.game.over() && !self.waits();
        let mut show = None;
        let mut play = None;
        for col in 0..W {
            let area = eframe::egui::Rect::from_min_size(all.min + vec2(col as f32 * c, 0.0), vec2(c, all.height()));
            let resp = ui.interact(area, ui.scope_id().with(("four", col)), Sense::click());
            let free = mine && self.game.height(col) < H;
            let discs: String = (0..self.game.height(col)).map(|r| ["c", "m"][self.game.at(col, r).unwrap()]).collect();
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, free, format!("Column {} {discs}", col + 1)));
            if free && resp.hovered() {
                show = Some(col);
                // A mouse that only lies there leaves the keyboard alone.
                if ui.input(|i| i.pointer.is_moving()) {
                    self.key = None;
                }
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if free && resp.clicked() {
                play = Some(col);
            }
        }
        if mine {
            let hit = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
            let by = hit(Key::ArrowRight) as i32 - hit(Key::ArrowLeft) as i32;
            if by != 0 {
                self.key = Some((self.key.map_or(3, |k| k as i32 + by)).rem_euclid(W as i32) as usize);
                ui.memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
            }
            if let Some(k) = self.key {
                show = Some(k);
                if hit(Key::ArrowDown) || hit(Key::Enter) || hit(Key::Space) {
                    play = Some(k);
                }
            }
        }
        if let Some(p) = play {
            self.drop(p, cx);
        }

        let paint = ui.painter();
        let side = [theme::SNAKE_HEAD, theme::SNAKE_FOOD];
        let mid = |col: usize, row: f32| Pos2::new(r.left() + (col as f32 + 0.5) * c, r.bottom() - (row + 0.5) * c);
        if let Some(col) = show.filter(|_| play.is_none()) {
            paint.circle_filled(mid(col, H as f32), c * 0.39, side[self.game.turn()].gamma_multiply(0.7));
        }
        paint.rect_filled(r.expand(c * 0.06), c * 0.14, cx.p.raised);
        let last = self.game.moves.last().map(|m| *m as usize);
        let row = self.game.row();
        for col in 0..W {
            for h in 0..H {
                paint.circle_filled(mid(col, h as f32), c * 0.41, cx.p.bg);
                let Some(s) = self.game.at(col, h) else { continue };
                let mut y = h as f32;
                if cx.moving && last == Some(col) && h + 1 == self.game.height(col) {
                    // Falls like a real one, seen from close by.
                    let t = (cx.now - self.at) as f32;
                    y = (H as f32 - 28.0 * t * t).max(y);
                    if y > h as f32 {
                        ui.ctx().request_repaint();
                    }
                }
                paint.circle(mid(col, y), c * 0.39, side[s], Stroke::new(c * 0.05, side[s].lerp_to_gamma(eframe::egui::Color32::BLACK, 0.25)));
                if row.contains(&(col, h)) {
                    paint.circle_stroke(mid(col, y), c * 0.2, Stroke::new(c * 0.07, cx.p.bg));
                }
            }
        }
    }
}
