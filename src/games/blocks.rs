use super::rules_blocks::{Blocks, H, Piece, W};
use super::rules_small::Dir;
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, Play, Swipe, direction, fit, status};
use eframe::egui::{Align2, Color32, FontId, Key, Modifiers, Rect, Role, Sense, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct BlocksGame {
    pub game: Blocks,
    #[serde(skip)]
    pub on: bool,
    #[serde(skip)]
    next: f64,
    #[serde(skip)]
    swipe: Swipe,
}

impl BlocksGame {
    pub fn new(rng: &mut crate::rng::Rng) -> BlocksGame {
        BlocksGame { game: Blocks::new(rng), on: false, next: 0.0, swipe: Swipe::default() }
    }
    pub fn going(&self) -> bool {
        !self.game.over && (self.game.score > 0 || self.game.cells.iter().any(|c| *c > 0))
    }
}

impl Play for BlocksGame {
    fn heard(&self) -> Heard {
        let g = &self.game;
        Heard { moves: g.cells.iter().filter(|c| **c > 0).count(), good: g.lines as usize, end: g.over.then_some(LOSE) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if ui.button("New game").clicked() {
            *self = BlocksGame::new(cx.rng);
        }
        if self.on && ui.button("Pause").on_hover_text("P").clicked() {
            self.on = false;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let g = &mut self.game;
        let best = cx.stats.get("blocks");
        let line = match (g.over, self.on) {
            (true, _) => format!("The end, with {} points. Best: {best}", g.score),
            (_, true) => format!("{} points   {} rows   Level {}", g.score, g.lines, g.level()),
            _ if g.score == 0 => "Arrow keys move and turn, Space drops".into(),
            _ => format!("Paused with {} points", g.score),
        };
        let button = if g.over { Some("Play again") } else if !self.on { Some(if g.score == 0 { "Start" } else { "Go on" }) } else { None };
        if status(ui, cx, &line, button) {
            if g.over {
                *g = Blocks::new(cx.rng);
            }
            (self.on, self.next) = (true, cx.now + g.pace());
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::P)) && !g.over {
            self.on ^= true;
            self.next = cx.now + g.pace();
        }
        if self.on && ui.input(|i| !i.focused) {
            self.on = false;
        }

        // The field, and next to it the piece that comes next.
        let (all, c) = fit(ui, W as usize + 5, H as usize, 34.0);
        let r = Rect::from_min_size(all.min, vec2(W as f32, H as f32) * c);
        let resp = ui.interact(all, ui.scope_id().with("blocks"), Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Blocks, {} points", g.score)));
        let dir = direction(ui).or_else(|| self.swipe.read(&resp, true));
        let space = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));
        // A quick wipe down with a finger drops the piece.
        let flick = resp.drag_stopped() && ui.input(|i| i.pointer.velocity().y) > 900.0;
        if self.on {
            match dir {
                Some(Dir::Left) => drop(g.slide(-1)),
                Some(Dir::Right) => drop(g.slide(1)),
                Some(Dir::Up) => drop(g.turn()),
                Some(Dir::Down) => {
                    g.fall(cx.rng);
                    self.next = cx.now + g.pace();
                }
                None => {}
            }
            if resp.clicked() {
                g.turn();
            }
            if space || flick {
                g.drop(cx.rng);
                self.next = cx.now + g.pace();
            }
            // After a hiccup, the piece does not jump.
            self.next = self.next.max(cx.now - 0.1);
            while cx.now >= self.next && !g.over {
                g.fall(cx.rng);
                self.next += g.pace();
            }
            cx.stats.most("blocks", g.score);
            self.on = !g.over;
            ui.ctx().request_repaint_after_secs((self.next - cx.now).max(0.001) as f32);
        } else if (space || dir.is_some() || resp.clicked()) && !g.over {
            (self.on, self.next) = (true, cx.now + g.pace());
        }

        let paint = ui.painter();
        paint.rect_filled(r.expand(4.0), 6.0, cx.p.panel);
        let square = |x: f32, y: f32, c2: Color32| {
            paint.rect_filled(Rect::from_min_size(r.min + vec2(x, y) * c, vec2(c, c)).shrink(c * 0.05), c * 0.16, c2);
        };
        let dim = if g.over { 0.45 } else { 1.0 };
        for y in 0..H {
            for x in 0..W {
                match g.at(x, y) {
                    0 => square(x as f32, y as f32, cx.p.bg.gamma_multiply(0.6)),
                    k => square(x as f32, y as f32, theme::BLOCKS[k as usize - 1].gamma_multiply(dim)),
                }
            }
        }
        let piece = |p: &Piece, alpha: f32| {
            for (x, y) in p.cells().into_iter().filter(|c| c.1 >= 0) {
                square(x as f32, y as f32, theme::BLOCKS[p.kind as usize].gamma_multiply(alpha));
            }
        };
        if !g.over {
            piece(&g.shadow(), 0.28);
            piece(&g.piece, 1.0);
        }
        paint.text(r.min + vec2(W as f32 + 0.8, 0.2) * c, Align2::LEFT_TOP, "Next", FontId::proportional((c * 0.6).clamp(11.0, 15.0)), cx.p.dim);
        for (x, y) in (Piece { kind: g.next, turn: 0, x: 0, y: 0 }).cells() {
            square(W as f32 + 0.8 + x as f32 * 0.98, 1.4 + y as f32, theme::BLOCKS[g.next as usize]);
        }
    }
}
