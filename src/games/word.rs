use super::rules_word::{Hit, TRIES, any, compare, of_day, words};
use crate::rng::Rng;
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, WIN, Play, Stats, bold, status};
use eframe::egui::{Align2, Color32, Event, FontId, Key, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use serde::{Deserialize, Serialize};

const KEYS: [&str; 3] = ["qwertyuiop", "asdfghjkl", ">zxcvbnm<"];

/// The day here, counted from long ago.
pub fn today() -> i32 {
    use chrono::Datelike;
    chrono::Local::now().date_naive().num_days_from_ce()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Round {
    pub word: String,
    pub tried: Vec<String>,
}
impl Round {
    fn new(word: &str) -> Round {
        Round { word: word.into(), tried: vec![] }
    }
    pub fn won(&self) -> bool {
        self.tried.last() == Some(&self.word)
    }
    pub fn over(&self) -> bool {
        self.won() || self.tried.len() >= TRIES
    }
    fn whole(&self) -> bool {
        let fit = |w: &String| w.len() == 5 && w.bytes().all(|b| b.is_ascii_lowercase());
        self.tried.len() <= TRIES && self.tried.iter().all(fit) && words().contains(&self.word.as_str())
    }
}

#[derive(Serialize, Deserialize)]
pub struct WordGame {
    pub day: i32,
    pub daily: Round,
    /// A word that has nothing to do with the day.
    pub free: Option<Round>,
    pub is_free: bool,
    #[serde(skip)]
    pub typed: String,
}

impl WordGame {
    pub fn new(day: i32) -> WordGame {
        WordGame { day, daily: Round::new(of_day(day)), free: None, is_free: false, typed: String::new() }
    }
    pub fn ready(self) -> Option<WordGame> {
        (self.daily.whole() && self.free.as_ref().is_none_or(Round::whole)).then_some(self)
    }
    /// Takes the word of a new day. One that was begun yesterday is over.
    pub fn wake(&mut self, day: i32) {
        if day != self.day {
            (self.day, self.daily) = (day, Round::new(of_day(day)));
            if !self.is_free {
                self.typed.clear();
            }
        }
    }
    pub fn round(&self) -> &Round {
        self.free.as_ref().filter(|_| self.is_free).unwrap_or(&self.daily)
    }
    pub fn going(&self) -> bool {
        let r = self.round();
        !r.tried.is_empty() && !r.over()
    }
    fn another(&mut self, rng: &mut Rng) {
        (self.free, self.is_free) = (Some(Round::new(any(rng))), true);
        self.typed.clear();
    }
    pub fn press(&mut self, c: char, stats: &mut Stats) {
        if self.round().over() {
            return;
        }
        match c {
            '<' => drop(self.typed.pop()),
            '>' if self.typed.len() == 5 => {
                let t = std::mem::take(&mut self.typed);
                let r = if self.is_free { self.free.as_mut().unwrap_or(&mut self.daily) } else { &mut self.daily };
                r.tried.push(t);
                let (over, won) = (r.over(), r.won());
                if won {
                    stats.add("word-won");
                }
                if over && !self.is_free {
                    // Days in a row with the word of the day found.
                    let row = if !won { 0 } else if stats.get("word-day") as i32 == self.day - 1 { stats.get("word-row") + 1 } else { 1 };
                    stats.set("word-row", row);
                    stats.set("word-day", self.day as u32);
                    stats.most("word-row-best", row);
                }
            }
            c if c.is_ascii_lowercase() && self.typed.len() < 5 => self.typed.push(c),
            _ => {}
        }
    }
}

impl Play for WordGame {
    fn heard(&self) -> Heard {
        let r = self.round();
        let end = if r.won() { Some(WIN) } else { r.over().then_some(LOSE) };
        Heard { moves: self.typed.len(), good: r.tried.len(), end }
    }
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if ui.button("Another word").on_hover_text("As many as you like").clicked() {
            self.another(cx.rng);
        }
        if self.is_free && ui.button("Word of the day").clicked() {
            self.is_free = false;
            self.typed.clear();
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        self.wake(today());
        let r = self.round().clone();
        let row = cx.stats.get("word-row");
        let line = match (r.over(), r.won()) {
            (true, true) if !self.is_free && row > 1 => format!("Found! {row} days in a row"),
            (true, true) => format!("Found with {} of {TRIES} tries!", r.tried.len()),
            (true, false) => format!("The word was {}", r.word.to_uppercase()),
            _ if self.is_free => "Guess the word: five letters, six tries".into(),
            _ => "The word of the day: five letters, six tries".into(),
        };
        if status(ui, cx, &line, r.over().then_some("Another")) {
            self.another(cx.rng);
            return;
        }
        // Enter would also press the button that was clicked last.
        ui.memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
        let keys: Vec<char> = ui.input(|i| {
            i.events.iter().filter_map(|e| match e {
                Event::Key { key: Key::Enter, pressed: true, .. } => Some('>'),
                Event::Key { key: Key::Backspace, pressed: true, .. } => Some('<'),
                Event::Key { key, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.alt && key.name().len() == 1 => key.name().chars().next().map(|c| c.to_ascii_lowercase()),
                _ => None,
            }).collect()
        });
        for c in keys {
            self.press(c, cx.stats);
        }

        let p = &cx.p;
        let r = self.round().clone();
        let area = ui.available_rect_before_wrap();
        let w = area.width().min(520.0);
        let (kw, kh) = (w / 10.0, (area.height() * 0.095).clamp(34.0, 52.0));
        let c = ((area.height() - 3.0 * kh - 20.0) / TRIES as f32).min(w / 5.0).clamp(20.0, 68.0);
        let paint = ui.painter().clone();
        let color = |h: Hit| match h {
            Hit::Right => theme::WORD_RIGHT,
            Hit::Elsewhere => theme::WORD_ELSEWHERE,
            Hit::Not => p.raised,
        };
        let top = area.center_top() + vec2(-2.5 * c, ((area.height() - 3.0 * kh - 20.0 - 6.0 * c) / 2.0).max(0.0));
        let mut best = std::collections::BTreeMap::new();
        for y in 0..TRIES {
            let done = r.tried.get(y).map(|t| (t.as_str(), compare(t, &r.word)));
            let text = done.map_or(if y == r.tried.len() { self.typed.as_str() } else { "" }, |d| d.0);
            for x in 0..5 {
                let q = Rect::from_min_size(top + vec2(x as f32, y as f32) * c, vec2(c, c)).shrink(c * 0.045);
                let ch = text.as_bytes().get(x).map(|b| *b as char);
                match done {
                    Some((_, h)) => {
                        paint.rect_filled(q, c * 0.1, color(h[x]));
                        let e = best.entry(ch.unwrap_or(' ')).or_insert(Hit::Not);
                        *e = (*e).max(h[x]);
                        // Colours are not the only sign: a line below for right letters, a dot for those elsewhere.
                        if h[x] == Hit::Right {
                            paint.hline(q.x_range().shrink(c * 0.26), q.bottom() - c * 0.1, Stroke::new(2.0, Color32::WHITE));
                        } else if h[x] == Hit::Elsewhere {
                            paint.circle_filled(q.center_bottom() - vec2(0.0, c * 0.1), 2.0, Color32::WHITE);
                        }
                    }
                    None => drop(paint.rect(q, c * 0.1, p.panel, Stroke::new(1.5, if ch.is_some() { p.dim } else { p.line }), StrokeKind::Inside)),
                }
                if let Some(ch) = ch {
                    let ink = if done.is_some_and(|d| d.1[x] > Hit::Not) { Color32::WHITE } else { p.text };
                    paint.text(q.center() - vec2(0.0, c * 0.02), Align2::CENTER_CENTER, ch.to_ascii_uppercase(), bold(c * 0.5), ink);
                }
            }
            let said = match done {
                Some((t, h)) => format!("Try {}: {}", y + 1, t.chars().zip(h).map(|(c, h)| format!("{c} {}", ["wrong", "elsewhere", "right"][h as usize])).collect::<Vec<_>>().join(", ")),
                None => format!("Try {}: {text}", y + 1),
            };
            let whole = Rect::from_min_size(top + vec2(0.0, y as f32 * c), vec2(5.0 * c, c));
            ui.interact(whole, ui.scope_id().with(("try", y)), Sense::hover()).widget_info(|| WidgetInfo::labeled(Role::Label, true, said.clone()));
        }

        let first = area.bottom() - 3.0 * kh - 6.0;
        for (y, keys) in KEYS.iter().enumerate() {
            let units = keys.chars().map(|k| if k.is_ascii_lowercase() { 1.0 } else { 1.5 }).sum::<f32>();
            let mut x = area.center().x - units * kw / 2.0;
            for k in keys.chars() {
                let wide = if k.is_ascii_lowercase() { kw } else { 1.5 * kw };
                let q = Rect::from_min_size(eframe::egui::pos2(x, first + y as f32 * kh), vec2(wide, kh)).shrink(2.5);
                x += wide;
                let resp = ui.interact(q.expand(2.5), ui.scope_id().with(("key", k)), Sense::click());
                let name = match k { '>' => "Enter".to_string(), '<' => "Delete".into(), k => k.to_ascii_uppercase().to_string() };
                resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name.clone()));
                let hit = best.get(&k).copied();
                let fill = match hit {
                    Some(Hit::Not) => p.panel,
                    Some(h) => color(h),
                    None if resp.hovered() => p.hover,
                    None => p.raised,
                };
                paint.rect_filled(q, 5.0, fill);
                let ink = match hit { Some(Hit::Not) => p.dim, Some(_) => Color32::WHITE, None => p.text };
                paint.text(q.center(), Align2::CENTER_CENTER, name, FontId::proportional(if k.is_ascii_lowercase() { 16.0 } else { 12.5 }), ink);
                if resp.clicked() {
                    self.press(k, cx.stats);
                }
            }
        }
    }
}
