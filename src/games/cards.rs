use super::rules_cards::*;
use crate::rng::Rng;
use crate::theme;
use crate::ui::{Cx, Heard, WIN, Play, bold, new_game_menu, status, time, tick, undo_key};
use eframe::egui::{Align2, Button, Color32, Key, Modifiers, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct Cards {
    pub table: Table,
    secs: f64,
    counted: bool,
    #[serde(skip)]
    before: Vec<Table>,
    #[serde(skip)]
    last: Option<f64>,
    /// Where each card is seen right now; it glides to its place.
    #[serde(skip)]
    seen: HashMap<Card, Pos2>,
    #[serde(skip)]
    width: f32,
    /// Cards in the hand: pile, first card, and where it was gripped.
    #[serde(skip)]
    held: Option<(Pile, usize, eframe::egui::Vec2)>,
    #[serde(skip)]
    finishing: Option<f64>,
}

pub fn card_name(c: Card) -> String {
    let r = ["ace", "2", "3", "4", "5", "6", "7", "8", "9", "10", "jack", "queen", "king"][rank(c) as usize];
    format!("{r} of {}", ["spades", "hearts", "diamonds", "clubs"][suit(c)])
}

impl Cards {
    pub fn new(rng: &mut Rng, draw: usize) -> Cards {
        Cards { table: Table::deal(rng, draw), secs: 0.0, counted: false, before: vec![], last: None, seen: HashMap::new(), width: 0.0, held: None, finishing: None }
    }
    pub fn going(&self) -> bool {
        self.table.moves > 0 && !self.table.won()
    }
    /// Keeps the state before a change, if there was one.
    fn change(&mut self, f: impl FnOnce(&mut Table) -> bool) -> bool {
        let old = self.table.clone();
        let done = f(&mut self.table);
        if done {
            self.before.push(old);
        }
        done
    }
}

impl Play for Cards {
    fn heard(&self) -> Heard {
        let t = &self.table;
        Heard { moves: t.moves as usize, good: t.home.iter().map(Vec::len).sum(), end: t.won().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut new = None;
        new_game_menu(ui, |ui| {
            for (n, d) in [("Turn one card", 1), ("Turn three cards", 3)] {
                if ui.button(n).clicked() {
                    new = Some(d);
                }
            }
        });
        if let Some(d) = new {
            *self = Cards::new(cx.rng, d);
        }
        let can = !self.before.is_empty() && !self.table.won() && self.finishing.is_none();
        if ui.add_enabled(can, Button::new("Undo")).on_hover_text("Ctrl+Z").clicked() || (can && undo_key(ui)) {
            let moves = self.table.moves;
            self.table = self.before.pop().unwrap();
            self.table.moves = moves + 1;
            self.held = None;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let won = self.table.won();
        let going = self.going();
        tick(ui, &mut self.secs, &mut self.last, going, cx.now);
        if won && !self.counted {
            self.counted = true;
            cx.stats.add("solitaire-won");
        }
        let easy = self.table.easy() && self.finishing.is_none();
        let line = if won { format!("Solved in {} with {} moves!", time(self.secs), self.table.moves) } else { format!("{}   {} moves", time(self.secs), self.table.moves) };
        if status(ui, cx, &line, if won { Some("Play again") } else { easy.then_some("Finish") }) {
            if won {
                *self = Cards::new(cx.rng, self.table.draw);
            } else {
                self.finishing = Some(cx.now);
            }
        }
        if let Some(at) = self.finishing {
            if cx.now >= at {
                let more = self.change(Table::finish_step);
                self.finishing = more.then_some(cx.now + if cx.moving { 0.09 } else { 0.0 });
            }
            ui.ctx().request_repaint();
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space)) {
            self.change(Table::turn);
        }

        let area = ui.available_rect_before_wrap();
        let w = (area.width() / (7.0 + 6.0 * 0.16)).min(area.height() / 4.6).min(124.0);
        let (h, gap) = (w * 1.4, w * 0.16);
        let size = vec2(w, h);
        let left = area.center().x - (7.0 * w + 6.0 * gap) / 2.0;
        let spot = |col: usize, y: f32| Pos2::new(left + col as f32 * (w + gap), area.top() + y);
        let row2 = h + w * 0.25;
        let (stock, home) = (spot(0, 0.0), |i: usize| spot(3 + i, 0.0));
        let fresh = self.width != w;
        self.width = w;

        // Every card with its place: card, pile, position in the pile, place, face up.
        let t = &self.table;
        let mut all: Vec<(Card, Option<Pile>, usize, Pos2, bool)> = vec![];
        for (i, c) in t.stock.iter().enumerate() {
            all.push((*c, None, i, stock, false));
        }
        let fan = t.draw.min(t.waste.len());
        for (i, c) in t.waste.iter().enumerate() {
            let k = (i + fan).saturating_sub(t.waste.len());
            all.push((*c, Some(Pile::Waste), i, spot(1, 0.0) + vec2(k as f32 * w * 0.26, 0.0), true));
        }
        for i in 0..4 {
            all.extend(t.home[i].iter().enumerate().map(|(k, c)| (*c, Some(Pile::Home(i)), k, home(i), true)));
        }
        let mut ends = [0.0; 7];
        for i in 0..7 {
            let (n, down) = (t.columns[i].len(), t.hidden[i]);
            let (a, b) = (h * 0.11, h * 0.26);
            let want = down as f32 * a + n.saturating_sub(down + 1) as f32 * b;
            // Long columns move together, so that they end inside the window.
            let k = ((area.height() - row2 - h - 4.0) / want.max(1.0)).min(1.0);
            let mut y = row2;
            for (j, c) in t.columns[i].iter().enumerate() {
                all.push((*c, Some(Pile::Column(i)), j, spot(i, y), j >= down));
                ends[i] = y;
                y += if j < down { a } else { b } * k;
            }
        }

        // Empty places.
        let paint = ui.painter().clone();
        let round = w * 0.08;
        let empty = |at: Pos2| paint.rect(Rect::from_min_size(at, size), round, cx.p.panel, Stroke::new(1.0, cx.p.line), StrokeKind::Inside);
        empty(stock);
        for i in 0..4 {
            empty(home(i));
            cx.art.sign(&paint, i, Rect::from_center_size(home(i) + size / 2.0, vec2(w, w) * 0.45), cx.p.line);
        }
        for i in 0..7 {
            empty(spot(i, row2));
        }
        if t.stock.is_empty() && !t.waste.is_empty() {
            paint.circle_stroke(stock + size / 2.0, w * 0.2, Stroke::new(w * 0.05, cx.p.dim));
        }

        let mut act: Option<(Pile, usize, Option<Pile>)> = None;
        let r = ui.interact(Rect::from_min_size(stock, size), ui.scope_id().with("stock"), Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Stock"));
        let turn = r.on_hover_text("Space").clicked();
        for (c, pile, i, at, up) in &all {
            let Some(p) = *pile else { continue };
            if !up || !t.can_take(p, *i) {
                continue;
            }
            let r = ui.interact(Rect::from_min_size(*at, size), ui.scope_id().with(("card", *c)), Sense::click_and_drag());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, card_name(*c)));
            if r.drag_started()
                && let Some(q) = ui.input(|i| i.pointer.press_origin())
            {
                self.held = Some((p, *i, q - *at));
            }
            if r.clicked() {
                act = Some((p, *i, None));
            }
        }
        let pointer = ui.input(|i| i.pointer.latest_pos());
        if let (Some((from, i, grip)), Some(at)) = (self.held, pointer) {
            if !t.can_take(from, i) {
                self.held = None;
            } else if ui.input(|i| i.pointer.primary_down()) {
                let first = at - grip;
                for (c, p, k, place, _) in &mut all {
                    if *p == Some(from) && *k >= i {
                        *place = first + vec2(0.0, (*k - i) as f32 * h * 0.26);
                        self.seen.insert(*c, *place);
                    }
                }
            } else {
                // The pile that the first card covers most.
                let card = Rect::from_min_size(at - grip, size);
                let piles = (0..4).map(|i| (Pile::Home(i), Rect::from_min_size(home(i), size))).chain((0..7).map(|i| (Pile::Column(i), Rect::from_min_max(spot(i, row2), spot(i, ends[i].max(row2)) + size))));
                let over = |r: &Rect| {
                    let x = r.intersect(card);
                    if x.is_positive() { x.area() } else { 0.0 }
                };
                let best = piles.filter(|(p, r)| over(r) > 0.0 && t.can_put(from, i, *p)).max_by(|a, b| over(&a.1).total_cmp(&over(&b.1)));
                self.held = None;
                if let Some((to, _)) = best {
                    act = Some((from, i, Some(to)));
                }
            }
        }

        // Cards that move are drawn last, so that they glide over the others.
        let k = 1.0 - (-ui.input(|i| i.stable_dt).min(0.05) * 20.0).exp();
        let mut above = vec![];
        for (c, p, i, at, up) in &all {
            let now = self.seen.entry(*c).or_insert(stock);
            if fresh || !cx.moving || (*at - *now).length() < 0.5 {
                *now = *at;
            }
            *now += (*at - *now) * k;
            let hand = self.held.is_some_and(|(h, n, _)| *p == Some(h) && *i >= n);
            if hand || *now != *at {
                above.push((*c, *now, *up));
            } else {
                draw(&paint, cx, *c, Rect::from_min_size(*now, size), *up);
            }
        }
        if !above.is_empty() {
            ui.ctx().request_repaint();
        }
        for (c, at, up) in above {
            draw(&paint, cx, c, Rect::from_min_size(at, size), up);
        }

        if self.finishing.is_some() {
            return;
        }
        if turn {
            self.change(Table::turn);
        }
        if let Some((from, i, to)) = act
            && let Some(to) = to.or_else(|| self.table.best(from, i))
        {
            self.change(|t| t.put(from, i, to));
        }
    }
}

fn draw(paint: &eframe::egui::Painter, cx: &Cx, c: Card, r: Rect, up: bool) {
    let w = r.width();
    let edge = Stroke::new(1.0, theme::CARD_EDGE);
    if !up {
        paint.rect(r, w * 0.08, theme::CARD, edge, StrokeKind::Inside);
        paint.rect_filled(r.shrink(w * 0.05), w * 0.05, theme::CARD_BACK);
        cx.art.put(paint, &cx.art.back, Rect::from_center_size(r.center(), vec2(w, w) * 0.5), Color32::from_white_alpha(200));
        return;
    }
    let ink = if red(c) { theme::SUIT_RED } else { theme::SUIT_BLACK };
    paint.rect(r, w * 0.08, theme::CARD, edge, StrokeKind::Inside);
    let t = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"][rank(c) as usize];
    paint.text(r.min + vec2(w * 0.08, w * 0.03), Align2::LEFT_TOP, t, bold(w * 0.21), ink);
    let sign = |at: Pos2, s: f32| cx.art.sign(paint, suit(c), Rect::from_center_size(at, vec2(s, s) * w), ink);
    sign(Pos2::new(r.right() - w * 0.19, r.top() + w * 0.16), 0.2);
    let mid = r.center() + vec2(0.0, w * 0.14);
    if (10..13).contains(&rank(c)) {
        paint.text(mid - vec2(0.0, w * 0.02), Align2::CENTER_CENTER, t, bold(w * 0.66), ink);
    } else {
        sign(mid, 0.6);
    }
}
