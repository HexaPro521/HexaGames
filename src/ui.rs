//! The window: the list of games, the bar above each of them, and what is saved.

use crate::art::{self, Art};
use crate::games::{blocks::BlocksGame, cards::Cards, chess::Chess, four::FourGame, hill::HillGame, mahjong::{self, Mahjong}, mines::Mines, picture::PictureGame, quick::{LampGame, SlideGame, TubeGame}, race::{Ghosts, RaceGame}, rules_tracks::OwnMap, rules_small::Dir, snake::SnakeGame, sudoku::Sudoku, tiles::TileGame, word::{WordGame, today}};
use crate::rng::Rng;
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Key, Layout, Margin, Modifiers, Panel, Pos2, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, vec2};
use hexa_ui::{GAMES, Palette};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Chess,
    Solitaire,
    Sudoku,
    Mines,
    Tiles,
    Snake,
    Hill,
    Race,
    Four,
    Blocks,
    Word,
    Picture,
    Mahjong,
    Tubes,
    Sliding,
    Lamps,
}
pub const ALL: [(Game, &str, &str); 16] = [
    (Game::Hill, "Rolling rock", "Knock things down on the way"),
    (Game::Race, "Drift race", "Drift, crash, jump, make maps"),
    (Game::Chess, "Chess", "Against the computer or a friend"),
    (Game::Four, "Four in a row", "Drop discs, block the other side"),
    (Game::Solitaire, "Solitaire", "The classic with seven columns"),
    (Game::Mahjong, "Mahjong", "Take the pile away in pairs"),
    (Game::Sudoku, "Sudoku", "Three levels, always solvable"),
    (Game::Word, "Guess the word", "A new one every day"),
    (Game::Picture, "Picture puzzle", "Numbers tell what to fill in"),
    (Game::Mines, "Mines", "Find them all without a bang"),
    (Game::Tubes, "Colour tubes", "Pour until each has one colour"),
    (Game::Sliding, "Sliding tiles", "Bring the numbers in order"),
    (Game::Lamps, "Lamps", "Switch them all off"),
    (Game::Tiles, "2048", "Join equal tiles"),
    (Game::Blocks, "Blocks", "Fill whole rows before they pile up"),
    (Game::Snake, "Snake", "Eat, grow, do not bite yourself"),
];

/// Best results and numbers of games, by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats(BTreeMap<String, u32>);
impl Stats {
    pub fn get(&self, k: &str) -> u32 {
        self.0.get(k).copied().unwrap_or(0)
    }
    pub fn add(&mut self, k: &str) {
        *self.0.entry(k.into()).or_default() += 1;
    }
    pub fn set(&mut self, k: &str, v: u32) {
        self.0.insert(k.into(), v);
    }
    pub fn most(&mut self, k: &str, v: u32) {
        let e = self.0.entry(k.into()).or_default();
        *e = (*e).max(v);
    }
    /// Forgets all whose name begins with the first and ends with the second.
    pub fn forget(&mut self, from: &str, to: &str) {
        self.0.retain(|k, _| !(k.starts_with(from) && k.ends_with(to)));
    }
    /// The puzzle of a day is solved. Returns how many days in a row there are by now.
    pub fn day(&mut self, name: &str, day: i32) -> u32 {
        let k = |s: &str| format!("{name}-{s}");
        let last = self.get(&k("day")) as i32;
        // One of an earlier day, or solved once more, changes nothing.
        if day > last {
            let row = if last == day - 1 { self.get(&k("row")) + 1 } else { 1 };
            self.set(&k("row"), row);
            self.set(&k("day"), day as u32);
            self.most(&k("row-best"), row);
        }
        self.get(&k("row"))
    }
    /// The words for the puzzle of the day in a menu.
    pub fn day_words(&self, name: &str, day: i32) -> String {
        let last = self.get(&format!("{name}-day")) as i32;
        let row = self.get(&format!("{name}-row"));
        match row {
            _ if last == day => "Puzzle of the day (solved)".into(),
            n if n > 0 && last == day - 1 => format!("Puzzle of the day ({n} in a row)"),
            _ => "Puzzle of the day".into(),
        }
    }
    /// For times: true if it is the best so far.
    pub fn least(&mut self, k: &str, v: u32) -> bool {
        let old = self.get(k);
        let best = old == 0 || v < old;
        if best {
            self.0.insert(k.into(), v.max(1));
        }
        best
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// None follows the system.
    pub dark: Option<bool>,
    pub motion: Option<bool>,
    pub sound: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { dark: Some(true), motion: None, sound: true }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub settings: Settings,
    pub stats: Stats,
    pub chess: Option<Chess>,
    pub cards: Option<Cards>,
    pub sudoku: Option<Sudoku>,
    pub mines: Option<Mines>,
    pub tiles: Option<TileGame>,
    pub four: Option<FourGame>,
    pub blocks: Option<BlocksGame>,
    pub word: Option<WordGame>,
    pub picture: Option<PictureGame>,
    pub mahjong: Option<Mahjong>,
    pub tubes: Option<TubeGame>,
    pub sliding: Option<SlideGame>,
    pub lamps: Option<LampGame>,
    pub race_maps: Vec<OwnMap>,
    pub race_ghosts: Ghosts,
}

/// What a game gets from the window.
pub struct Cx<'a> {
    pub p: Palette,
    pub art: &'a Art,
    pub rng: &'a mut Rng,
    pub stats: &'a mut Stats,
    /// The tracks that the player made for the race.
    pub maps: &'a mut Vec<OwnMap>,
    /// The best run on each track.
    pub ghosts: &'a mut Ghosts,
    pub moving: bool,
    pub sound: bool,
    pub now: f64,
}
/// What there is to hear in a game: a sound is made when one of these changes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    /// Anything that was done.
    pub moves: usize,
    /// Something good that grows, such as points.
    pub good: usize,
    /// The sound of how it ended.
    pub end: Option<&'static str>,
}
impl Heard {
    pub fn change(&self, new: &Heard) -> Option<&'static str> {
        match new.end {
            Some(e) if self.end.is_none() => Some(e),
            _ if new.good > self.good => Some("pop"),
            _ if new.moves != self.moves => Some("click"),
            _ => None,
        }
    }
}
pub const WIN: &str = "win";
pub const LOSE: &str = "lose";
/// Nobody won.
pub const DRAW: &str = "wrong";

pub trait Play {
    fn heard(&self) -> Heard;
    /// Buttons in the bar, from the right.
    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx);
    fn board(&mut self, ui: &mut Ui, cx: &mut Cx);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(hexa_ui::BOLD.into()))
}
pub fn time(secs: f64) -> String {
    let s = secs as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
/// Counts the seconds while a game is on the screen.
pub fn tick(ui: &Ui, secs: &mut f64, last: &mut Option<f64>, on: bool, now: f64) {
    if on {
        if let Some(l) = *last {
            *secs += (now - l).clamp(0.0, 1.1);
        }
        ui.ctx().request_repaint_after_secs(1.0 - secs.fract() as f32 + 0.01);
    }
    *last = on.then_some(now);
}
/// A board with square cells in the middle of the free space.
pub fn fit(ui: &mut Ui, cols: usize, rows: usize, most: f32) -> (Rect, f32) {
    let area = ui.available_rect_before_wrap();
    let c = (area.width() / cols as f32).min(area.height() / rows as f32).min(most).max(8.0).floor();
    let r = Rect::from_center_size(area.center(), vec2(c * cols as f32, c * rows as f32));
    (Rect::from_min_size(r.min.round(), r.size()), c)
}
/// The line above the board. True if the button in it was clicked.
pub fn status(ui: &mut Ui, cx: &Cx, text: &str, button: Option<&str>) -> bool {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let text = egui::WidgetText::from(RichText::new(text).size(15.0).color(cx.p.text));
    let room = row.width() - if button.is_some() { 124.0 } else { 0.0 };
    let g = text.into_galley(ui, Some(egui::TextWrapMode::Truncate), room, egui::TextStyle::Body);
    let w = g.size().x + if button.is_some() { 124.0 } else { 0.0 };
    let r = Rect::from_center_size(row.center(), vec2(w + 1.0, 30.0));
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.label(g);
            button.is_some_and(|b| hexa_ui::primary_sized(ui, &GAMES, b, vec2(110.0, 28.0)).clicked())
        })
        .inner
    })
    .inner
}
pub fn new_game_menu(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.menu_button("New game", |ui| {
        ui.set_min_width(170.0);
        add(ui)
    });
}
/// Arrow keys or WASD.
pub fn direction(ui: &Ui) -> Option<Dir> {
    let d = ui.input_mut(|i| {
        [(Key::ArrowLeft, Key::A, Dir::Left), (Key::ArrowRight, Key::D, Dir::Right), (Key::ArrowUp, Key::W, Dir::Up), (Key::ArrowDown, Key::S, Dir::Down)]
            .into_iter()
            .find(|k| i.consume_key(Modifiers::NONE, k.0) || i.consume_key(Modifiers::NONE, k.1))
            .map(|k| k.2)
    });
    if d.is_some() {
        // Otherwise the arrows would also walk through the buttons.
        ui.memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
    }
    d
}
/// Turns wipes with a finger or the mouse into directions. `again`: several in one go.
#[derive(Default)]
pub struct Swipe(Option<Pos2>);
impl Swipe {
    pub fn read(&mut self, r: &Response, again: bool) -> Option<Dir> {
        let at = r.interact_pointer_pos()?;
        if r.drag_started() {
            self.0 = Some(at);
        }
        let d = at - self.0?;
        if d.x.abs().max(d.y.abs()) < 24.0 {
            return None;
        }
        self.0 = again.then_some(at);
        Some(match (d.x.abs() > d.y.abs(), d.x > 0.0, d.y > 0.0) {
            (true, true, _) => Dir::Right,
            (true, false, _) => Dir::Left,
            (_, _, true) => Dir::Down,
            _ => Dir::Up,
        })
    }
}
pub fn undo_key(ui: &Ui) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z))
}

pub struct Games {
    pub save: Save,
    pub page: Option<Game>,
    pub snake: SnakeGame,
    pub hill: HillGame,
    pub race: RaceGame,
    pub rng: Rng,
    art: Art,
    write: Option<Box<dyn Fn(&str)>>,
    stored: String,
    check_at: f64,
    theme: Option<Option<bool>>,
    narrow: bool,
    /// The last sound, for tests.
    pub said: Option<&'static str>,
}

impl Games {
    /// `saved` is the text of the last time, `write` keeps a new one.
    pub fn new(ctx: &egui::Context, saved: Option<&str>, write: Option<Box<dyn Fn(&str)>>, rng: Rng) -> Games {
        ctx.set_fonts(hexa_ui::fonts());
        hexa_ui::install(ctx, &GAMES);
        let mut save: Save = saved.and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        // Only complete games are taken up again.
        save.chess = save.chess.map(Chess::ready);
        save.cards = save.cards.filter(|c| c.table.whole());
        save.sudoku = save.sudoku.and_then(Sudoku::ready);
        save.mines = save.mines.filter(|m| m.field.whole());
        save.tiles = save.tiles.filter(|t| t.tiles.whole());
        save.four = save.four.and_then(FourGame::ready);
        save.blocks = save.blocks.filter(|b| b.game.whole());
        save.word = save.word.and_then(WordGame::ready);
        save.picture = save.picture.filter(|p| p.board.whole());
        save.mahjong = save.mahjong.filter(|m| m.table.whole());
        save.tubes = save.tubes.filter(TubeGame::whole);
        save.sliding = save.sliding.filter(|s| s.tiles.whole());
        save.lamps = save.lamps.filter(|l| l.lamps.whole());
        save.race_maps.retain(OwnMap::whole);
        save.race_ghosts.retain(|_, g| (2..=super::games::race::TAPE).contains(&g.len()));
        Games { save, page: None, snake: SnakeGame::default(), hill: HillGame::default(), race: RaceGame::default(), rng, art: Art::new(ctx), write, stored: String::new(), check_at: 0.0, theme: None, narrow: false, said: None }
    }
    pub fn open(&mut self, g: Game) {
        let (s, r) = (&mut self.save, &mut self.rng);
        match g {
            Game::Chess => {
                s.chess.get_or_insert_with(Chess::default);
            }
            Game::Solitaire => {
                s.cards.get_or_insert_with(|| Cards::new(r, 1));
            }
            Game::Sudoku => {
                s.sudoku.get_or_insert_with(|| Sudoku::new(r, 0));
            }
            Game::Mines => {
                s.mines.get_or_insert_with(|| Mines::new(0));
            }
            Game::Tiles => {
                s.tiles.get_or_insert_with(|| TileGame::new(r));
            }
            Game::Four => {
                s.four.get_or_insert_with(|| FourGame::new(Some(1), 1));
            }
            Game::Blocks => s.blocks.get_or_insert_with(|| BlocksGame::new(r)).on = false,
            Game::Word => s.word.get_or_insert_with(|| WordGame::new(today())).wake(today()),
            Game::Picture => {
                s.picture.get_or_insert_with(|| PictureGame::new(r, 5));
            }
            Game::Mahjong => {
                // The tall pile where there is little room.
                let pile = if self.narrow { 1 } else { 0 };
                s.mahjong.get_or_insert_with(|| Mahjong::new(r, pile));
            }
            Game::Tubes => {
                s.tubes.get_or_insert_with(|| TubeGame::new(r, 5));
            }
            Game::Sliding => {
                s.sliding.get_or_insert_with(|| SlideGame::new(r, 4));
            }
            Game::Lamps => {
                s.lamps.get_or_insert_with(|| LampGame::new(r, 5));
            }
            Game::Snake => self.snake.pause(),
            Game::Hill => self.hill.pause(),
            Game::Race => self.race.pause(),
        }
        self.page = Some(g);
    }
    pub fn animated(&self) -> bool {
        self.save.settings.motion.unwrap_or(!crate::motion::reduced())
    }
    pub fn store(&mut self) {
        let Some(w) = &self.write else { return };
        let t = serde_json::to_string(&self.save).unwrap_or_default();
        if t != self.stored && !t.is_empty() {
            w(&t);
            self.stored = t;
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let moving = self.animated();
        if (ctx.global_style().animation_time > 0.0) != moving {
            hexa_ui::motion(&ctx, moving);
        }
        if self.theme != Some(self.save.settings.dark) {
            self.theme = Some(self.save.settings.dark);
            ctx.set_theme(match self.save.settings.dark {
                None => egui::ThemePreference::System,
                Some(true) => egui::ThemePreference::Dark,
                Some(false) => egui::ThemePreference::Light,
            });
        }
        self.narrow = ui.available_width() < 600.0;
        let touch = ctx.input(|i| i.any_touches());
        if touch {
            hexa_ui::touch(&ctx, true);
        }
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if !cfg!(target_arch = "wasm32") && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
        }
        if !egui::Popup::is_any_open(&ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.page = None;
        }

        let p = Palette::new(&GAMES, ctx.global_style().visuals.dark_mode);
        if !full {
            hexa_ui::strip(ui, &GAMES);
        }
        let mut home = false;
        let page = self.page;
        {
            let Save { settings, stats, chess, cards, sudoku, mines, tiles, four, blocks, word, picture, mahjong, tubes, sliding, lamps, race_maps, race_ghosts } = &mut self.save;
            let mut cx = Cx { p, art: &self.art, rng: &mut self.rng, stats, maps: race_maps, ghosts: race_ghosts, moving, sound: settings.sound, now };
            crate::hands::want(page == Some(Game::Race) && cx.stats.get("race-tilt") == 1);
            let mut game: Option<&mut dyn Play> = match page {
                None => None,
                Some(Game::Chess) => chess.as_mut().map(|g| g as _),
                Some(Game::Solitaire) => cards.as_mut().map(|g| g as _),
                Some(Game::Sudoku) => sudoku.as_mut().map(|g| g as _),
                Some(Game::Mines) => mines.as_mut().map(|g| g as _),
                Some(Game::Tiles) => tiles.as_mut().map(|g| g as _),
                Some(Game::Four) => four.as_mut().map(|g| g as _),
                Some(Game::Blocks) => blocks.as_mut().map(|g| g as _),
                Some(Game::Word) => word.as_mut().map(|g| g as _),
                Some(Game::Picture) => picture.as_mut().map(|g| g as _),
                Some(Game::Mahjong) => mahjong.as_mut().map(|g| g as _),
                Some(Game::Tubes) => tubes.as_mut().map(|g| g as _),
                Some(Game::Sliding) => sliding.as_mut().map(|g| g as _),
                Some(Game::Lamps) => lamps.as_mut().map(|g| g as _),
                Some(Game::Snake) => Some(&mut self.snake as _),
                Some(Game::Hill) => Some(&mut self.hill as _),
                Some(Game::Race) => Some(&mut self.race as _),
            };
            let before = game.as_ref().map(|g| g.heard());
            Panel::top("top").frame(Frame::new().inner_margin(Margin::symmetric(16, 10)).fill(p.panel)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if game.is_some() {
                        home = ui.button("All games").on_hover_text("Esc. The game waits for you.").clicked();
                    }
                    if game.is_none() || ui.available_width() > 420.0 {
                        ui.add_space(4.0);
                        ui.heading(ALL.iter().find(|g| Some(g.0) == page).map_or("HexaGames", |g| g.1));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match &mut game {
                        Some(g) => g.bar(ui, &mut cx),
                        None => {
                            ui.menu_button("Menu", |ui| menu(ui, settings, moving));
                        }
                    });
                });
            });
            if let Some(g) = game {
                egui::CentralPanel::default().frame(Frame::new().inner_margin(Margin::symmetric(16, 8)).fill(p.bg)).show(ui, |ui| g.board(ui, &mut cx));
                if settings.sound && let Some(s) = before.and_then(|b| b.change(&g.heard())) {
                    self.said = Some(s);
                    crate::sound::say(s);
                }
            }
        }
        if home {
            self.page = None;
        }
        if page.is_none() {
            egui::CentralPanel::default().frame(Frame::new().inner_margin(Margin::symmetric(20, 16)).fill(p.bg)).show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.list(ui, &p));
            });
        }
        if now > self.check_at {
            self.store();
            self.check_at = now + 1.0;
        } else {
            // Whatever changed in this picture is saved soon, even if nothing else happens.
            ctx.request_repaint_after_secs((self.check_at - now) as f32 + 0.05);
        }
    }

    /// What is worth knowing about a game, below its name.
    fn note(&self, g: Game) -> (String, bool) {
        let (s, n) = (&self.save, &self.save.stats);
        let best = |k: &str| {
            let v = n.get(k);
            if v == 0 { String::new() } else { format!("Best: {v}") }
        };
        let wins = |k: &str| match n.get(k) {
            0 => String::new(),
            1 => "Won once".into(),
            v => format!("Won {v} times"),
        };
        let (going, t) = match g {
            Game::Chess => (s.chess.as_ref().is_some_and(Chess::going), wins("chess-won")),
            Game::Solitaire => (s.cards.as_ref().is_some_and(Cards::going), wins("solitaire-won")),
            Game::Sudoku => (s.sudoku.as_ref().is_some_and(Sudoku::going), wins("sudoku-won")),
            Game::Mines => (s.mines.as_ref().is_some_and(Mines::going), wins("mines-won")),
            Game::Tiles => (s.tiles.as_ref().is_some_and(TileGame::going), best("2048")),
            Game::Four => (s.four.as_ref().is_some_and(FourGame::going), wins("four-won")),
            Game::Blocks => (s.blocks.as_ref().is_some_and(BlocksGame::going), best("blocks")),
            Game::Word => (s.word.as_ref().is_some_and(|w| w.going() && (w.is_free || w.day == today())), wins("word-won")),
            Game::Picture => (s.picture.as_ref().is_some_and(PictureGame::going), wins("picture-won")),
            Game::Mahjong => (s.mahjong.as_ref().is_some_and(Mahjong::going), wins("mahjong-won")),
            Game::Tubes => (s.tubes.as_ref().is_some_and(TubeGame::going), wins("tubes-won")),
            Game::Sliding => (s.sliding.as_ref().is_some_and(SlideGame::going), wins("sliding-won")),
            Game::Lamps => (s.lamps.as_ref().is_some_and(LampGame::going), wins("lamps-won")),
            Game::Snake => (false, best("snake")),
            Game::Hill => (self.hill.hill.as_ref().is_some_and(|h| h.dist > 0.0 && !h.over), best("hill")),
            Game::Race => (self.race.going(), wins("race-won")),
        };
        if going { ("Continue".into(), true) } else { (t, false) }
    }
    fn list(&mut self, ui: &mut Ui, p: &Palette) {
        let gap = 12.0;
        let columns = ((ui.available_width() + gap) / (230.0 + gap)).floor().clamp(1.0, 3.0);
        let size = vec2((ui.available_width() + gap) / columns - gap - 0.01, 176.0);
        for row in ALL.chunks(columns as usize) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (g, name, what) in row {
                    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, *name));
                    let on = ui.ctx().animate_bool(resp.id, resp.hovered() || resp.has_focus());
                    let paint = ui.painter();
                    let fill = if resp.is_pointer_button_down_on() { p.active } else { p.panel.lerp_to_gamma(p.raised, on * 0.8) };
                    paint.rect(r, CornerRadius::same(10), fill, Stroke::new(1.0, if resp.has_focus() { p.accent } else { p.line }), StrokeKind::Inside);
                    let icon = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 56.0), vec2(72.0, 72.0) * (1.0 + 0.06 * on));
                    picture(paint, &self.art, *g, icon, p);
                    let mid = |y: f32| Pos2::new(r.center().x, r.top() + y);
                    paint.text(mid(111.0), Align2::CENTER_CENTER, name, bold(16.0), p.text);
                    paint.text(mid(131.0), Align2::CENTER_CENTER, what, FontId::proportional(12.5), p.dim);
                    let (t, going) = self.note(*g);
                    paint.text(mid(153.0), Align2::CENTER_CENTER, t, FontId::proportional(12.0), if going { p.accent } else { p.dim });
                    if on > 0.0 {
                        hexa_ui::gradient(paint, Rect::from_center_size(Pos2::new(r.center().x, r.bottom() - 2.5), vec2(r.width() * 0.5 * on, 3.0)), &GAMES);
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.open(*g);
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
    }
}

fn menu(ui: &mut Ui, s: &mut Settings, moving: bool) {
    let mut on = moving;
    if ui.checkbox(&mut on, "Animations").changed() {
        s.motion = Some(on);
    }
    ui.checkbox(&mut s.sound, "Sounds");
    ui.menu_button("Theme", |ui| {
        for (name, v) in [("Dark", Some(true)), ("Light", Some(false)), ("Like the system", None)] {
            ui.radio_value(&mut s.dark, v, name);
        }
    });
    ui.separator();
    ui.label(RichText::new(format!("HexaGames {}", env!("CARGO_PKG_VERSION"))).weak().small());
}

/// The picture of a game in the list.
fn picture(paint: &egui::Painter, a: &Art, g: Game, r: Rect, p: &Palette) {
    let c = p.accent;
    let u = r.width() / 12.0;
    let cell = |x: f32, y: f32, w: f32, h: f32, c: Color32| {
        paint.rect_filled(Rect::from_min_size(r.min + vec2(x, y) * u, vec2(w, h) * u), u * 0.5, c);
    };
    match g {
        Game::Chess => a.plain(paint, 1, r.expand(u), c),
        Game::Solitaire => a.sign(paint, art::SPADE, r.shrink(u * 0.5), c),
        Game::Mines => a.sign(paint, art::MINE, r, c),
        Game::Sudoku => {
            for i in 0..9 {
                let (x, y) = ((i % 3) as f32, (i / 3) as f32);
                cell(1.0 + x * 3.5, 1.0 + y * 3.5, 3.0, 3.0, if i % 4 == 0 { c } else { c.gamma_multiply(0.35) });
            }
        }
        Game::Tiles => {
            for (i, f) in [0.35, 0.6, 0.6, 1.0].into_iter().enumerate() {
                cell(1.0 + (i % 2) as f32 * 5.25, 1.0 + (i / 2) as f32 * 5.25, 4.75, 4.75, c.gamma_multiply(f));
            }
        }
        Game::Tubes => {
            for (x, high) in [(1.0, 7.0), (4.5, 3.0), (8.0, 5.0)] {
                cell(x, 1.0, 2.6, 10.0, c.gamma_multiply(0.3));
                cell(x, 11.0 - high, 2.6, high, c);
            }
        }
        Game::Sliding => {
            for i in 0..8 {
                cell(1.0 + (i % 3) as f32 * 3.4, 1.0 + (i / 3) as f32 * 3.4, 3.0, 3.0, c.gamma_multiply(0.35 + i as f32 * 0.09));
            }
        }
        Game::Lamps => {
            for i in 0..9 {
                cell(1.0 + (i % 3) as f32 * 3.4, 1.0 + (i / 3) as f32 * 3.4, 3.0, 3.0, c.gamma_multiply(if [1, 3, 4, 5, 7].contains(&i) { 1.0 } else { 0.3 }));
            }
        }
        Game::Four => {
            for i in 0..9 {
                let (x, y) = ((i % 3) as f32, (i / 3) as f32);
                paint.circle_filled(r.min + vec2(2.5 + x * 3.5, 2.5 + y * 3.5) * u, u * 1.5, if [2, 4, 6].contains(&i) { c } else { c.gamma_multiply(0.35) });
            }
        }
        Game::Blocks => {
            for (x, y, f) in [(4.25, 1.0, 1.0), (4.25, 4.25, 1.0), (7.5, 4.25, 1.0), (1.0, 7.5, 0.35), (4.25, 7.5, 0.35), (7.5, 7.5, 0.35)] {
                cell(x, y, 3.0, 3.0, c.gamma_multiply(f));
            }
        }
        Game::Word => {
            for i in 0..9 {
                let (x, y) = ((i % 3) as f32, (i / 3) as f32);
                let f = if y == 2.0 || i == 3 { 1.0 } else if i == 1 || i == 5 { 0.6 } else { 0.3 };
                cell(1.0 + x * 3.5, 1.0 + y * 3.5, 3.0, 3.0, c.gamma_multiply(f));
            }
        }
        Game::Mahjong => {
            for (x, y, face) in [(0.6, 1.0, 4), (6.0, 1.0, 34), (3.6, 4.4, 31)] {
                mahjong::tile(paint, Rect::from_min_size(r.min + vec2(x, y) * u, vec2(4.8, 6.4) * u), u * 0.6, face, true, false, None);
            }
        }
        Game::Picture => {
            // A heart of squares.
            for (y, row) in [0b01010, 0b11111, 0b11111, 0b01110, 0b00100].into_iter().enumerate() {
                for x in 0..5 {
                    let on = row >> x & 1 == 1;
                    cell(1.0 + x as f32 * 2.05, 1.0 + y as f32 * 2.05, 1.8, 1.8, if on { c } else { c.gamma_multiply(0.25) });
                }
            }
        }
        Game::Hill => {
            paint.add(egui::Shape::convex_polygon([(0.5, 5.5), (11.5, 11.0), (0.5, 11.0)].map(|(x, y)| r.min + vec2(x, y) * u).to_vec(), c.gamma_multiply(0.35), Stroke::NONE));
            paint.circle_filled(r.min + vec2(5.6, 4.9) * u, u * 2.7, c);
            for (x, y, d) in [(4.7, 4.2, 0.6), (6.6, 5.4, 0.75), (5.2, 6.3, 0.4)] {
                paint.circle_filled(r.min + vec2(x, y) * u, u * d, p.panel.gamma_multiply(0.45));
            }
        }
        Game::Race => {
            // A car from the side, and its lines.
            let at = |x: f32, y: f32| r.min + vec2(x, y) * u;
            paint.add(egui::Shape::convex_polygon([(3.6, 5.2), (5.0, 3.0), (8.0, 3.0), (9.4, 5.2)].map(|(x, y)| at(x, y)).to_vec(), c.gamma_multiply(0.45), Stroke::NONE));
            paint.rect_filled(Rect::from_min_max(at(2.2, 5.0), at(11.6, 7.6)), u * 0.8, c);
            for x in [4.4, 9.4] {
                paint.circle(at(x, 7.7), u * 1.25, p.text, Stroke::new(u * 0.45, p.panel));
            }
            for (x, y) in [(0.2, 5.2), (0.8, 6.4), (0.0, 7.6)] {
                paint.line_segment([at(x, y), at(x + 1.3, y)], Stroke::new(u * 0.4, c.gamma_multiply(0.5)));
            }
        }
        Game::Snake => {
            for (x, y, w, h) in [(1.0, 2.0, 7.0, 2.0), (6.0, 2.0, 2.0, 5.0), (1.0, 5.0, 7.0, 2.0), (1.0, 5.0, 2.0, 5.0), (1.0, 8.0, 7.0, 2.0)] {
                cell(x, y, w, h, c);
            }
            paint.circle_filled(r.min + vec2(10.2, 9.0) * u, u, c.gamma_multiply(0.6));
        }
    }
}

impl eframe::App for Games {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}
impl Drop for Games {
    fn drop(&mut self) {
        self.store();
    }
}
