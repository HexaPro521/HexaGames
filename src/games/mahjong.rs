use super::rules_mahjong::{PILES, Table, class, name, places};
use crate::theme;
use crate::ui::{Cx, Heard, Play, WIN, bold, new_game_menu, status, tick, time, undo_key};
use eframe::egui::{Align2, Button, Color32, CornerRadius, CursorIcon, Painter, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use serde::{Deserialize, Serialize};

const BEST: [&str; 3] = ["mahjong-turtle", "mahjong-tower", "mahjong-small"];

#[derive(Serialize, Deserialize)]
pub struct Mahjong {
    pub table: Table,
    secs: f64,
    counted: bool,
    /// With hints or shuffling the time does not count.
    helped: bool,
    #[serde(skip)]
    pub pick: Option<usize>,
    #[serde(skip)]
    hint: Option<(usize, usize)>,
    #[serde(skip)]
    last: Option<f64>,
    #[serde(skip)]
    record: bool,
}

impl Mahjong {
    pub fn new(rng: &mut crate::rng::Rng, pile: usize) -> Mahjong {
        Mahjong { table: Table::new(pile, rng), secs: 0.0, counted: false, helped: false, pick: None, hint: None, last: None, record: false }
    }
    pub fn going(&self) -> bool {
        !self.table.taken.is_empty() && !self.table.won()
    }
    fn click(&mut self, i: usize) {
        self.hint = None;
        self.pick = match self.pick {
            Some(p) if p == i => None,
            Some(p) if self.table.take(p, i) => None,
            _ => Some(i),
        };
    }
}

impl Play for Mahjong {
    fn heard(&self) -> Heard {
        let left = self.table.left();
        Heard { moves: left * 1000 + self.pick.map_or(0, |p| p + 1), good: 144 - left.min(144), end: self.table.won().then_some(WIN) }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut new = None;
        new_game_menu(ui, |ui| {
            for (i, n) in PILES.iter().enumerate() {
                let best = cx.stats.get(BEST[i]);
                let t = if best > 0 { format!("{n} (best {})", time(best as f64)) } else { n.to_string() };
                if ui.button(t).on_hover_text(["The classic, for wide screens", "Tall, for phones", "Half as many tiles"][i]).clicked() {
                    new = Some(i);
                }
            }
        });
        if let Some(i) = new {
            *self = Mahjong::new(cx.rng, i);
        }
        let on = !self.table.won();
        if ui.add_enabled(on, Button::new("Hint")).on_hover_text("Shows two that go together. The time does not count then.").clicked() {
            let p = self.table.pairs();
            // Another one each time.
            let k = self.hint.and_then(|h| p.iter().position(|q| *q == h)).map_or(0, |k| k + 1);
            self.hint = (!p.is_empty()).then(|| p[k % p.len()]);
            (self.pick, self.helped) = (None, true);
        }
        if (ui.add_enabled(on && !self.table.taken.is_empty(), Button::new("Undo")).clicked() || on && undo_key(ui)) && self.table.undo() {
            (self.pick, self.hint) = (None, None);
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (won, going) = (self.table.won(), self.going());
        tick(ui, &mut self.secs, &mut self.last, going, cx.now);
        if won && !self.counted {
            self.counted = true;
            cx.stats.add("mahjong-won");
            self.record = !self.helped && cx.stats.least(BEST[self.table.pile], self.secs as u32);
        }
        let pairs = self.table.pairs().len();
        let (line, button) = if won {
            (format!("All gone in {}!{}", time(self.secs), if self.record { " Your best time" } else { "" }), Some("Play again"))
        } else if pairs == 0 {
            ("No pair is open".into(), Some("Shuffle"))
        } else {
            (format!("{} tiles left   {pairs} open {}   {}", self.table.left(), if pairs == 1 { "pair" } else { "pairs" }, time(self.secs)), None)
        };
        if status(ui, cx, &line, button) {
            if won {
                *self = Mahjong::new(cx.rng, self.table.pile);
            } else if self.table.shuffle(cx.rng) {
                (self.helped, self.pick, self.hint) = (true, None, None);
            } else {
                // Two on top of each other: taking back is the only way on.
                self.table.undo();
            }
        }

        let at = places(self.table.pile);
        let area = ui.available_rect_before_wrap();
        let most = |f: fn(&(i32, i32, i32)) -> i32| at.iter().map(f).max().unwrap() as f32;
        // A tile is four high and three wide, and its edge shows as a part of its width.
        let (cols, rows, deep) = (most(|p| p.0) / 2.0 + 1.0, most(|p| p.1) / 2.0 + 1.0, most(|p| p.2) + 1.0);
        const EDGE: f32 = 0.12;
        let w = (area.width() / (cols + deep * EDGE)).min(area.height() / ((rows * 4.0 + deep * EDGE * 3.0) / 3.0)).min(66.0).max(8.0);
        let (h, e) = (w * 4.0 / 3.0, w * EDGE);
        let whole = vec2(cols * w + e * deep, rows * h + e * deep);
        let zero = area.center() - whole / 2.0 + vec2(e, e) * (deep - 1.0);
        let open = self.table.open();
        let mut order: Vec<usize> = (0..at.len()).filter(|i| self.table.there[*i]).collect();
        order.sort_by_key(|i| (at[*i].2, at[*i].1 + at[*i].0, at[*i].0));
        let mut clicked = None;
        for i in order {
            let (x, y, z) = at[i];
            let r = Rect::from_min_size(zero + vec2(x as f32 * w / 2.0 - z as f32 * e, y as f32 * h / 2.0 - z as f32 * e), vec2(w, h));
            let can = open.contains(&i);
            let mut over = false;
            if can {
                let resp = ui.interact(r, ui.scope_id().with(("tile", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                resp.widget_info(|| WidgetInfo::selected(Role::Button, true, self.pick == Some(i), format!("{}, tile {}", name(self.table.faces[i]), i + 1)));
                over = resp.hovered() || resp.has_focus();
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
            let mark = if self.pick == Some(i) {
                Some(cx.p.accent)
            } else if self.hint.is_some_and(|(a, b)| a == i || b == i) {
                Some(theme::SNAKE_FOOD)
            } else {
                None
            };
            tile(ui.painter(), r, e, self.table.faces[i], can, over, mark);
        }
        if let Some(i) = clicked {
            self.click(i);
        }
    }
}

pub fn tile(p: &Painter, r: Rect, e: f32, face: u8, open: bool, over: bool, mark: Option<Color32>) {
    let round = CornerRadius::same((r.width() * 0.1) as u8);
    let shade = |c: Color32| if open { c } else { c.lerp_to_gamma(theme::MAHJONG_SHADE, 0.38) };
    p.rect_filled(r.translate(vec2(e, e)), round, shade(theme::MAHJONG_EDGE));
    p.rect_filled(r.translate(vec2(e, e) * 0.5), round, shade(theme::CARD_EDGE));
    let fill = mark.map_or(theme::CARD, |m| theme::CARD.lerp_to_gamma(m, 0.4));
    p.rect(r, round, if over && mark.is_none() { theme::CARD.lerp_to_gamma(theme::SNAKE_HEAD, 0.25) } else { shade(fill) }, Stroke::new(if mark.is_some() { 2.0 } else { 1.0 }, mark.unwrap_or(shade(theme::CARD_EDGE))), StrokeKind::Inside);
    sign(p, r.shrink(r.width() * 0.13), face, &shade);
}

fn sign(p: &Painter, r: Rect, face: u8, shade: &impl Fn(Color32) -> Color32) {
    let (red, green, blue, ink) = (shade(theme::SUIT_RED), shade(theme::WORD_RIGHT), shade(theme::MAHJONG_BLUE), shade(theme::SUIT_BLACK));
    let w = r.width();
    let at = |x: f32, y: f32| pos2(r.left() + x * w, r.top() + y * r.height());
    let write = |t: &str, y: f32, k: f32, c: Color32| {
        p.text(at(0.5, y), Align2::CENTER_CENTER, t, bold(w * k), c);
    };
    // Where one to nine things lie.
    let spots = |n: u8| -> Vec<(f32, f32)> {
        let row = |y: f32, k: usize| (0..k).map(move |i| ((i as f32 + 0.5) / k as f32, y)).collect::<Vec<_>>();
        match n {
            1 => row(0.5, 1),
            2 => [row(0.25, 1), row(0.75, 1)].concat(),
            3 => vec![(0.2, 0.17), (0.5, 0.5), (0.8, 0.83)],
            4 => [row(0.25, 2), row(0.75, 2)].concat(),
            5 => [row(0.17, 2), row(0.5, 1), row(0.83, 2)].concat(),
            6 => [row(0.17, 2), row(0.5, 2), row(0.83, 2)].concat(),
            7 => [row(0.17, 3), row(0.5, 1), row(0.83, 3)].concat(),
            8 => [row(0.17, 3), row(0.5, 2), row(0.83, 3)].concat(),
            _ => [row(0.17, 3), row(0.5, 3), row(0.83, 3)].concat(),
        }
    };
    match face {
        0..=8 => {
            let n = face + 1;
            let size = w * match n { 1 => 0.4, 2 => 0.25, 3..=6 => 0.19, _ => 0.145 };
            for (i, (x, y)) in spots(n).into_iter().enumerate() {
                let c = if n == 1 || i % 3 == 1 { red } else if i % 2 == 0 { blue } else { green };
                p.circle_filled(at(x, y), size, c);
                p.circle_filled(at(x, y), size * 0.4, shade(theme::CARD));
            }
        }
        9..=17 => {
            let n = face - 8;
            let (a, b) = if n == 1 { (0.1, 0.44) } else { (0.065, if n < 5 { 0.2 } else { 0.135 }) };
            for (i, (x, y)) in spots(n).into_iter().enumerate() {
                let c = if n % 2 == 1 && i == n as usize / 2 { red } else { green };
                let stick = Rect::from_center_size(at(x, y), vec2(a * 2.0 * w, b * 2.0 * r.height()));
                p.rect_filled(stick, a * w * 0.8, c);
                p.hline(stick.x_range(), stick.center().y, Stroke::new((w * 0.05).max(1.0), shade(theme::CARD)));
            }
        }
        18..=26 => {
            write(&(face - 17).to_string(), 0.38, 0.95, ink);
            p.rect_filled(Rect::from_center_size(at(0.5, 0.9), vec2(w * 0.7, r.height() * 0.1)), w * 0.05, red);
        }
        27..=30 => write(["E", "S", "W", "N"][face as usize - 27], 0.5, 1.0, blue),
        31..=33 => {
            let (c, m) = ([red, green, blue][face as usize - 31], r.center());
            let d = |k: f32| vec![m - vec2(0.0, r.height() * k), m + vec2(w * k, 0.0), m + vec2(0.0, r.height() * k), m - vec2(w * k, 0.0)];
            if face == 33 {
                p.rect_stroke(r.shrink(w * 0.06), w * 0.06, Stroke::new(w * 0.1, c), StrokeKind::Inside);
            } else {
                p.add(eframe::egui::Shape::convex_polygon(d(0.48), c, Stroke::NONE));
                p.add(eframe::egui::Shape::convex_polygon(d(0.2), shade(theme::CARD), Stroke::NONE));
            }
        }
        _ => {
            // Petals for flowers, rays for seasons, and their number.
            let flower = class(face) == 34;
            let (m, n) = (at(0.5, 0.36), if flower { 5 } else { 8 });
            for k in 0..n {
                let v = vec2(0.0, -w * 0.27);
                let (s, c) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                let v = vec2(v.x * c - v.y * s, v.x * s + v.y * c);
                if flower {
                    p.circle_filled(m + v, w * 0.17, shade(theme::SNAKE_FOOD));
                } else {
                    p.line_segment([m + v * 0.8, m + v * 1.5], Stroke::new(w * 0.08, shade(theme::MAHJONG_SUN)));
                }
            }
            p.circle_filled(m, w * if flower { 0.13 } else { 0.19 }, shade(theme::MAHJONG_SUN));
            write(&(if flower { face - 33 } else { face - 37 }).to_string(), 0.86, 0.4, ink);
        }
    }
}
