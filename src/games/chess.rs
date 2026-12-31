use super::rules_chess::*;
use crate::rng::Rng;
use crate::theme;
use crate::ui::{Cx, Heard, DRAW, LOSE, WIN, Play, bold, fit, new_game_menu, status, undo_key};
use eframe::egui::{Align2, Button, Id, Modal, Pos2, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, channel};

/// Who plays against whom.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    #[default]
    White,
    Black,
    Both,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Chess {
    pub moves: Vec<Move>,
    pub side: Side,
    pub level: Level,
    /// The result is already in the statistics.
    counted: bool,
    #[serde(skip)]
    pub all: Vec<Board>,
    #[serde(skip)]
    text: Vec<String>,
    #[serde(skip)]
    pick: Option<u8>,
    #[serde(skip)]
    promote: Option<(u8, u8)>,
    #[serde(skip)]
    moved_at: f64,
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(skip)]
    thinking: Option<Receiver<Option<Move>>>,
    /// Pictures shown since the computer's turn began.
    #[cfg(target_arch = "wasm32")]
    #[serde(skip)]
    waited: u32,
}

fn name(p: i8) -> &'static str {
    ["", "pawn", "knight", "bishop", "rook", "queen", "king"][p.unsigned_abs() as usize]
}

impl Chess {
    /// Works out the positions of a saved game.
    pub fn ready(mut self) -> Chess {
        self.all = replay(&self.moves);
        self.moves.truncate(self.all.len() - 1);
        self.text = self.moves.iter().zip(&self.all).map(|(m, b)| b.write(*m)).collect();
        self
    }
    fn fresh(side: Side, level: Level) -> Chess {
        Chess { side, level, ..Default::default() }.ready()
    }
    pub fn going(&self) -> bool {
        !self.moves.is_empty() && end(&self.all).is_none()
    }
    fn now(&self) -> Board {
        self.all[self.all.len() - 1]
    }
    fn human(&self) -> bool {
        match self.side {
            Side::Both => true,
            s => (s == Side::White) == self.now().white,
        }
    }
    fn play(&mut self, m: Move, now: f64) {
        let b = self.now();
        self.text.push(b.write(m));
        self.moves.push(m);
        self.all.push(b.play(m));
        (self.pick, self.promote, self.moved_at) = (None, None, now);
    }
    /// A move of the player, if it is one.
    fn attempt(&mut self, from: u8, to: u8, now: f64) -> bool {
        let fits: Vec<Move> = self.now().moves().into_iter().filter(|m| m.from == from && m.to == to).collect();
        match fits[..] {
            [] => return false,
            [m] => self.play(m, now),
            _ => self.promote = Some((from, to)),
        }
        true
    }
    fn undo(&mut self) {
        self.stop();
        // Against the computer, its answer goes too.
        loop {
            if self.moves.pop().is_none() {
                break;
            }
            self.all.pop();
            self.text.pop();
            if self.human() {
                break;
            }
        }
        (self.pick, self.promote) = (None, None);
    }
    fn stop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.thinking = None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.waited = 0;
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn computer(&mut self, ui: &Ui, cx: &mut Cx) {
        let Some(r) = &self.thinking else {
            let (tx, rx) = channel();
            let (all, level, seed, ctx) = (self.all.clone(), self.level, cx.rng.next(), ui.ctx().clone());
            std::thread::spawn(move || {
                let _ = tx.send(think(&all, level, &mut Rng::new(seed)));
                ctx.request_repaint();
            });
            self.thinking = Some(rx);
            return;
        };
        // The own move is seen first.
        if cx.now - self.moved_at < 0.35 {
            return ui.ctx().request_repaint_after_secs(0.05);
        }
        if let Ok(m) = r.try_recv() {
            self.thinking = None;
            if let Some(m) = m {
                self.play(m, cx.now);
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    fn computer(&mut self, ui: &Ui, cx: &mut Cx) {
        self.waited += 1;
        ui.ctx().request_repaint();
        if self.waited > 2 && cx.now - self.moved_at > 0.3 {
            self.waited = 0;
            if let Some(m) = think(&self.all, self.level, &mut Rng::new(cx.rng.next())) {
                self.play(m, cx.now);
            }
        }
    }
    fn result(&self) -> Option<String> {
        Some(match end(&self.all)? {
            End::Mate { white } => match self.side {
                Side::Both => format!("Checkmate. {} wins", if white { "White" } else { "Black" }),
                s if (s == Side::White) == white => "Checkmate. You win!".into(),
                _ => "Checkmate. The computer wins".into(),
            },
            End::Stalemate => "Draw: no move is left".into(),
            End::Repeated => "Draw: the same position three times".into(),
            End::FiftyMoves => "Draw: fifty moves without progress".into(),
            End::TooFew => "Draw: too few pieces to win".into(),
        })
    }
}

impl Play for Chess {
    fn heard(&self) -> Heard {
        if self.all.is_empty() {
            return Heard::default();
        }
        let end = end(&self.all).map(|e| match e {
            End::Mate { white } if self.side == Side::Both || (self.side == Side::White) == white => WIN,
            End::Mate { .. } => LOSE,
            _ => DRAW,
        });
        // Taken pieces.
        Heard { moves: self.moves.len(), good: 64 - self.now().sq.iter().filter(|p| **p != 0).count(), end }
    }
    fn bar(&mut self, ui: &mut Ui, _: &mut Cx) {
        let mut new = None;
        new_game_menu(ui, |ui| {
            ui.label("Computer");
            for (n, l) in [("Easy", Level::Easy), ("Medium", Level::Medium), ("Hard", Level::Hard)] {
                ui.radio_value(&mut self.level, l, n);
            }
            ui.separator();
            for (n, s) in [("Play white", Side::White), ("Play black", Side::Black), ("Two players", Side::Both)] {
                if ui.button(n).clicked() {
                    new = Some(s);
                }
            }
        });
        if let Some(s) = new {
            *self = Chess::fresh(s, self.level);
        }
        let can = self.moves.len() > (self.side == Side::Black) as usize;
        if ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || (can && undo_key(ui)) {
            self.undo();
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.all.is_empty() {
            self.all.push(Board::default());
        }
        let over = self.result();
        if over.is_some() && !self.counted {
            self.counted = true;
            if self.side != Side::Both {
                cx.stats.add(match end(&self.all) {
                    Some(End::Mate { white }) if white == (self.side == Side::White) => "chess-won",
                    Some(End::Mate { .. }) => "chess-lost",
                    _ => "chess-drawn",
                });
            }
        }
        if over.is_none() && !self.human() {
            self.computer(ui, cx);
        }
        let b = self.now();
        let human = over.is_none() && self.human();
        let line = over.clone().unwrap_or_else(|| {
            let check = if b.check() { "Check. " } else { "" };
            let turn = match (self.side, human) {
                (Side::Both, _) => if b.white { "White to move" } else { "Black to move" },
                (_, true) => "Your move",
                _ => "The computer is thinking…",
            };
            format!("{check}{turn}")
        });
        if status(ui, cx, &line, over.as_ref().map(|_| "Play again")) {
            *self = Chess::fresh(self.side, self.level);
            return;
        }

        let area = ui.available_rect_before_wrap();
        let log = area.width() > 700.0;
        let field = if log { area.with_max_x(area.right() - 190.0) } else { area };
        let (r, c) = ui.scope_builder(UiBuilder::new().max_rect(field), |ui| fit(ui, 8, 8, 110.0)).inner;
        let flip = self.side == Side::Black;
        let place = |s: u8| {
            let (x, y) = ((s % 8) as f32, (s / 8) as f32);
            let (x, y) = if flip { (7.0 - x, y) } else { (x, 7.0 - y) };
            Rect::from_min_size(r.min + vec2(x, y) * c, vec2(c, c))
        };
        let goals: Vec<u8> = match self.pick {
            Some(f) if human => b.moves().iter().filter(|m| m.from == f).map(|m| m.to).collect(),
            _ => vec![],
        };
        let mine = |s: u8| human && b.sq[s as usize] != 0 && (b.sq[s as usize] > 0) == b.white;
        let mut act = None;
        let mut held = None;
        for s in 0..64u8 {
            let q = place(s);
            let resp = ui.interact(q, ui.scope_id().with(("square", s)), Sense::click_and_drag());
            let p = b.sq[s as usize];
            resp.widget_info(|| {
                let who = if p == 0 { String::new() } else { format!(" {} {}", if p > 0 { "white" } else { "black" }, name(p)) };
                WidgetInfo::labeled(Role::Button, human, format!("{}{}{who}", (b'a' + s % 8) as char, s / 8 + 1))
            });
            if resp.drag_started() && mine(s) {
                self.pick = Some(s);
            }
            if resp.dragged() && self.pick == Some(s) {
                held = resp.interact_pointer_pos().map(|at| (s, at));
            }
            if resp.drag_stopped()
                && self.pick == Some(s)
                && let Some(to) = resp.interact_pointer_pos().and_then(|at| (0..64).find(|t| place(*t).contains(at)))
            {
                act = Some((s, to));
            }
            if resp.clicked() {
                match self.pick {
                    Some(f) if goals.contains(&s) => act = Some((f, s)),
                    Some(f) if f == s => self.pick = None,
                    _ => self.pick = mine(s).then_some(s),
                }
            }
            let paint = ui.painter();
            let light = (s % 8 + s / 8) % 2 == 1;
            paint.rect_filled(q, 0.0, if light { theme::SQUARE_LIGHT } else { theme::SQUARE_DARK });
            if self.moves.last().is_some_and(|m| m.from == s || m.to == s) {
                paint.rect_filled(q, 0.0, theme::SQUARE_LAST);
            }
            if self.pick == Some(s) {
                paint.rect_filled(q, 0.0, theme::SQUARE_PICK);
            }
            if b.check() && s == b.king(b.white) {
                paint.rect_filled(q, 0.0, theme::SQUARE_CHECK);
            }
            if resp.has_focus() {
                paint.rect_stroke(q, 0.0, Stroke::new(3.0, cx.p.accent), StrokeKind::Inside);
            }
            // Names of files and ranks on the edge squares.
            let ink = if light { theme::SQUARE_DARK } else { theme::SQUARE_LIGHT };
            let (first_file, first_rank) = if flip { (7, 7) } else { (0, 0) };
            if s % 8 == first_file {
                paint.text(q.min + vec2(3.0, 2.0), Align2::LEFT_TOP, s / 8 + 1, bold(c * 0.16), ink);
            }
            if s / 8 == first_rank {
                paint.text(q.max - vec2(3.0, 1.0), Align2::RIGHT_BOTTOM, (b'a' + s % 8) as char, bold(c * 0.16), ink);
            }
        }
        let paint = ui.painter();
        let t = if cx.moving { ((cx.now - self.moved_at) / 0.16).min(1.0) as f32 } else { 1.0 };
        let last = self.moves.last().filter(|_| t < 1.0).copied();
        if last.is_some() {
            ui.ctx().request_repaint();
        }
        for s in (0..64u8).filter(|s| b.sq[*s as usize] != 0 && held.map(|h| h.0) != Some(*s) && last.is_none_or(|m| m.to != *s)) {
            cx.art.piece(paint, b.sq[s as usize], place(s));
        }
        for s in &goals {
            if b.sq[*s as usize] == 0 {
                paint.circle_filled(place(*s).center(), c * 0.15, theme::HINT);
            } else {
                paint.circle_stroke(place(*s).center(), c * 0.44, Stroke::new(c * 0.07, theme::HINT));
            }
        }
        if let Some(m) = last {
            let at: Pos2 = place(m.from).center().lerp(place(m.to).center(), 1.0 - (1.0 - t) * (1.0 - t));
            cx.art.piece(paint, b.sq[m.to as usize], Rect::from_center_size(at, vec2(c, c)));
        }
        if let Some((s, at)) = held {
            cx.art.piece(paint, b.sq[s as usize], Rect::from_center_size(at, vec2(c, c) * 1.12));
        }
        if let Some((f, t)) = act {
            let dragged = held.is_none() && !goals.contains(&t);
            // A piece that was only dropped again stays chosen.
            if !self.attempt(f, t, cx.now - if dragged { 1.0 } else { 0.0 }) && f != t {
                self.pick = None;
            }
        }

        if log {
            let r = Rect::from_min_max(Pos2::new(r.right().max(area.right() - 190.0) + 14.0, r.top()), Pos2::new(area.right(), r.bottom()));
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
                ui.label(eframe::egui::RichText::new("Moves").font(bold(14.0)));
                ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
                    for (i, two) in self.text.chunks(2).enumerate() {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(150.0, 18.0), Sense::hover());
                            let font = eframe::egui::FontId::proportional(13.5);
                            ui.painter().text(r.left_center(), Align2::LEFT_CENTER, format!("{}.", i + 1), font.clone(), cx.p.dim);
                            for (j, t) in two.iter().enumerate() {
                                ui.painter().text(r.left_center() + vec2(32.0 + 62.0 * j as f32, 0.0), Align2::LEFT_CENTER, t, font.clone(), cx.p.text);
                            }
                        });
                    }
                });
            });
        }
        if let Some((from, to)) = self.promote {
            let m = Modal::new(Id::unique("promote")).show(ui.ctx(), |ui| {
                ui.label("The pawn becomes a");
                ui.horizontal(|ui| [Q, R, B, N].into_iter().filter(|k| ui.button(name(*k)).clicked()).last()).inner
            });
            if let Some(promo) = m.inner {
                self.play(Move { from, to, promo }, cx.now);
            } else if m.should_close() {
                (self.promote, self.pick) = (None, None);
            }
        }
    }
}
