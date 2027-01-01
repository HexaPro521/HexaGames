//! Plays the games off-screen. Pictures are left in target/tmp/shots.

use eframe::egui::{Key, Modifiers, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use hexagames::games::{chess::Side, rules_cards, rules_small::Dir};
use hexagames::rng::Rng;
use hexagames::ui::{Game, Games};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

type H = Harness<'static, Games>;

fn start_with(saved: Option<String>, size: (f32, f32)) -> (H, Rc<RefCell<String>>) {
    hexagames::sound::SILENT.store(true, std::sync::atomic::Ordering::Relaxed);
    let out = Rc::new(RefCell::new(String::new()));
    let o = out.clone();
    let mut h = Harness::builder().with_step_dt(0.05).with_size(vec2(size.0, size.1)).wgpu().build_eframe(move |cc| {
        let write = Box::new(move |t: &str| *o.borrow_mut() = t.to_string());
        let mut g = Games::new(&cc.egui_ctx, saved.as_deref(), Some(write), Rng::new(7));
        g.save.settings.motion = Some(false);
        g
    });
    h.run_steps(3);
    (h, out)
}
fn start() -> H {
    start_with(None, (960.0, 760.0)).0
}
fn click(h: &mut H, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(3);
}
fn key(h: &mut H, k: Key) {
    h.key_press(k);
    h.run_steps(2);
}
fn shot(h: &mut H, name: &str) {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shots");
    std::fs::create_dir_all(&d).unwrap();
    h.render().unwrap().save(d.join(format!("{name}.png"))).unwrap();
}

#[test]
fn what_there_is_to_hear() {
    let mut h = start();
    click(&mut h, "Four in a row");
    assert_eq!(h.state().said, None, "opening a game makes no sound");
    let mut g = hexagames::games::four::FourGame::new(None, 1);
    for c in [0, 1, 0, 1, 0] {
        assert!(g.game.play(c));
    }
    h.state_mut().save.four = Some(g);
    h.run_steps(2);
    assert_eq!(h.state().said, None);
    // One disc for the other side, then the fourth in a row.
    h.get_by_label_contains("Column 3").click();
    h.run_steps(3);
    assert_eq!(h.state().said, Some("click"));
    h.get_by_label_contains("Column 1").click();
    h.run_steps(3);
    assert_eq!(h.state().said, Some("win"));
    // Points sound different, and nothing is heard when it is off.
    key(&mut h, Key::Escape);
    h.get_by_label("2048").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "2048");
    let t = h.state_mut().save.tiles.as_mut().unwrap();
    (t.tiles.cells, t.tiles.score) = ([0; 16], 0);
    (t.tiles.cells[0], t.tiles.cells[1]) = (2, 2);
    h.run_steps(1);
    key(&mut h, Key::ArrowLeft);
    assert_eq!(h.state().said, Some("pop"));
    h.state_mut().save.settings.sound = false;
    h.state_mut().said = None;
    key(&mut h, Key::ArrowRight);
    assert_eq!(h.state().said, None);
}

#[test]
fn chess_against_the_computer() {
    let mut h = start();
    shot(&mut h, "list");
    click(&mut h, "Chess");
    click(&mut h, "e2 white pawn");
    shot(&mut h, "chess");
    // Not a move: chooses nothing.
    click(&mut h, "e5");
    assert!(h.state().save.chess.as_ref().unwrap().moves.is_empty());
    click(&mut h, "e2 white pawn");
    click(&mut h, "e4");
    let t = Instant::now();
    while h.state().save.chess.as_ref().unwrap().moves.len() < 2 {
        assert!(t.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
        h.step();
    }
    h.run_steps(3);
    shot(&mut h, "chess-moved");
    click(&mut h, "Undo");
    assert!(h.state().save.chess.as_ref().unwrap().moves.is_empty());
}

#[test]
fn chess_for_two_with_a_new_queen() {
    let mut h = start();
    click(&mut h, "Chess");
    h.state_mut().save.chess.as_mut().unwrap().side = Side::Both;
    let mut all = vec![("a2 white pawn", "a4"), ("b7 black pawn", "b5"), ("a4 white pawn", "b5 black pawn"), ("a7 black pawn", "a6"), ("b5 white pawn", "a6 black pawn")];
    all.extend([("h7 black pawn", "h6"), ("a6 white pawn", "a7"), ("h6 black pawn", "h5"), ("a7 white pawn", "b8 black knight")]);
    for (a, b) in all {
        click(&mut h, a);
        click(&mut h, b);
    }
    shot(&mut h, "chess-promote");
    click(&mut h, "queen");
    let c = h.state().save.chess.as_ref().unwrap();
    assert_eq!((c.moves.len(), c.all.last().unwrap().sq[57]), (9, 5));
}

#[test]
fn solitaire_moves_cards_and_keeps_them() {
    let (mut h, out) = start_with(None, (960.0, 760.0));
    click(&mut h, "Solitaire");
    shot(&mut h, "solitaire");
    click(&mut h, "Stock");
    assert_eq!(h.state().save.cards.as_ref().unwrap().table.waste.len(), 1);
    // Plays whatever fits, by clicking.
    for _ in 0..60 {
        let t = h.state().save.cards.as_ref().unwrap().table.clone();
        let piles = (0..7).map(rules_cards::Pile::Column).chain([rules_cards::Pile::Waste]);
        let hit = piles.filter_map(|p| {
            let from = if let rules_cards::Pile::Column(i) = p { t.hidden[i] } else { t.pile(p).len().checked_sub(1)? };
            t.best(p, from).map(|_| t.pile(p)[from])
        });
        match hit.last() {
            Some(c) => {
                // At the top, because other cards may lie on it.
                let at = h.get_by_label(&hexagames::games::cards::card_name(c)).rect().center_top() + vec2(0.0, 6.0);
                h.drag_at(at);
                h.run_steps(1);
                h.drop_at(at);
                h.run_steps(3);
            }
            None => key(&mut h, Key::Space),
        }
        assert!(h.state().save.cards.as_ref().unwrap().table.whole());
        assert_ne!(h.state().save.cards.as_ref().unwrap().table, t);
    }
    shot(&mut h, "solitaire-later");
    let table = h.state().save.cards.as_ref().unwrap().table.clone();
    click(&mut h, "All games");
    drop(h);
    // The game is still there the next time.
    let saved = out.borrow().clone();
    let (mut h, _) = start_with(Some(saved), (960.0, 760.0));
    h.get_by_label("Solitaire");
    shot(&mut h, "list-later");
    assert_eq!(h.state().save.cards.as_ref().unwrap().table, table);
    // What cannot be read is no reason to fail.
    let (h, _) = start_with(Some("{ broken".into()), (960.0, 760.0));
    assert!(h.state().save.cards.is_none());
}

#[test]
fn solitaire_by_dragging_and_finishing() {
    use rules_cards::*;
    let mut h = start();
    click(&mut h, "Solitaire");
    let mut t = Table { draw: 1, ..Default::default() };
    // All but the kings are home; two of them and a queen lie in columns.
    for s in 0..4u8 {
        t.home[s as usize] = (0..12).map(|r| s * 13 + r).collect();
    }
    t.home[0].pop();
    t.columns = [vec![12], vec![25], vec![38], vec![51], vec![11], vec![], vec![]];
    assert!(t.whole());
    h.state_mut().save.cards.as_mut().unwrap().table = t;
    h.run_steps(3);
    shot(&mut h, "solitaire-end");
    let from = h.get_by_label("queen of spades").rect().center();
    let to = h.get_by_label("king of hearts").rect().center();
    h.drag_at(from);
    h.run_steps(2);
    h.hover_at(from.lerp(to, 0.5));
    h.run_steps(2);
    shot(&mut h, "solitaire-drag");
    h.hover_at(to);
    h.run_steps(2);
    h.drop_at(to);
    h.run_steps(3);
    assert_eq!(h.state().save.cards.as_ref().unwrap().table.columns[1], [25, 11]);
    click(&mut h, "Finish");
    h.run_steps(10);
    assert!(h.state().save.cards.as_ref().unwrap().table.won());
    assert_eq!(h.state().save.stats.get("solitaire-won"), 1);
    h.get_by_label("Play again");
}

#[test]
fn sudoku_with_the_keyboard() {
    let mut h = start();
    click(&mut h, "Sudoku");
    let s = h.state().save.sudoku.as_ref().unwrap();
    let (given, answer) = (s.given.clone(), s.answer.clone());
    click(&mut h, "Row 1 column 1: 7".split(':').next().map(|_| if given[0] == 0 { "Row 1 column 1: empty".to_string() } else { format!("Row 1 column 1: {}", given[0]) }).unwrap().as_str());
    let nums = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
    // A small number, then a wrong one and back.
    let free = (0..81).find(|i| given[*i] == 0).unwrap();
    h.state_mut().save.sudoku.as_mut().unwrap().sel = Some(free);
    for k in [Key::N, Key::Num1, Key::Num5, Key::N] {
        key(&mut h, k);
    }
    h.state_mut().save.sudoku.as_mut().unwrap().sel = Some(free + 1);
    shot(&mut h, "sudoku");
    h.state_mut().save.sudoku.as_mut().unwrap().sel = Some(0);
    for i in 0..81 {
        if given[i] == 0 {
            key(&mut h, nums[answer[i] as usize - 1]);
        }
        key(&mut h, Key::ArrowRight);
        if i % 9 == 8 {
            key(&mut h, Key::ArrowDown);
        }
    }
    assert!(h.state().save.sudoku.as_ref().unwrap().won());
    assert_eq!(h.state().save.stats.get("sudoku-won"), 1);
    assert!(h.state().save.stats.get("sudoku-easy") > 0);
    shot(&mut h, "sudoku-won");
}

#[test]
fn mines_with_flags() {
    let mut h = start();
    click(&mut h, "Mines");
    click(&mut h, "Row 5 column 5: closed");
    let mine = h.state().save.mines.as_ref().unwrap().field.cells.iter().position(|c| c.mine).unwrap();
    let name = |t: &str| format!("Row {} column {}: {t}", mine / 9 + 1, mine % 9 + 1);
    h.get_by_label(&name("closed")).click_secondary();
    h.run_steps(3);
    shot(&mut h, "mines");
    click(&mut h, &name("flag"));
    assert!(h.state().save.mines.as_ref().unwrap().going());
    key(&mut h, Key::F);
    click(&mut h, &name("flag"));
    key(&mut h, Key::F);
    click(&mut h, &name("closed"));
    assert!(h.state().save.mines.as_ref().unwrap().field.hit.is_some());
    shot(&mut h, "mines-lost");
}

#[test]
fn tiles_and_snake() {
    let mut h = start();
    h.get_by_label("2048").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "2048");
    for i in 0..60 {
        key(&mut h, [Key::ArrowLeft, Key::ArrowDown, Key::ArrowRight, Key::S][i % 4]);
    }
    let score = h.state().save.tiles.as_ref().unwrap().tiles.score;
    assert!(score > 50 && h.state().save.stats.get("2048") == score);
    shot(&mut h, "tiles");
    let before = h.state().save.tiles.as_ref().unwrap().tiles.clone();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_ne!(h.state().save.tiles.as_ref().unwrap().tiles, before);
    key(&mut h, Key::Escape);
    assert_eq!(h.state().page, None);
    h.get_by_label("Snake").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Snake");
    h.state_mut().snake.snake.as_mut().unwrap().food = (12, 8);
    h.run_steps(20);
    assert!(!h.state().snake.on);
    key(&mut h, Key::ArrowRight);
    h.run_steps(12);
    key(&mut h, Key::ArrowDown);
    h.run_steps(4);
    let s = h.state().snake.snake.clone().unwrap();
    assert!(h.state().snake.on && s.dir == Dir::Down && s.body[0].0 > 6);
    shot(&mut h, "snake");
    h.run_steps(80);
    assert!(h.state().snake.snake.as_ref().unwrap().over && !h.state().snake.on);
}

#[test]
fn a_rock_rolls_down() {
    for (size, name) in [((960.0, 760.0), "hill"), ((390.0, 844.0), "hill-phone")] {
        let (mut h, _) = start_with(None, size);
        h.state_mut().save.settings.motion = Some(true);
        h.state_mut().open(Game::Hill);
        h.run_steps(5);
        assert!(!h.state().hill.on && h.state().hill.hill.as_ref().unwrap().dist == 0.0);
        let hill = |h: &H| h.state().hill.hill.clone().unwrap();
        // Keys: hold to steer, Space to jump, P to pause.
        h.key_down(Key::ArrowRight);
        h.run_steps(8);
        assert!(h.state().hill.on && hill(&h).x > 1.0);
        h.key_up(Key::ArrowRight);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(hill(&h).up > 0.5);
        h.key_press(Key::P);
        h.run_steps(3);
        let d = hill(&h).dist;
        h.run_steps(5);
        assert!(!h.state().hill.on && hill(&h).dist == d);
        // A finger on the left goes on and steers there.
        let r = h.get_by_label_contains("Rolling rock, ").rect();
        let at = r.left_center() + vec2(r.width() * 0.2, 0.0);
        h.event(eframe::egui::Event::PointerMoved(at));
        h.event(eframe::egui::Event::PointerButton { pos: at, button: eframe::egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.run_steps(14);
        assert!(h.state().hill.on && hill(&h).x < -1.5, "{}", hill(&h).x);
        h.event(eframe::egui::Event::PointerButton { pos: at, button: eframe::egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        // On until things break, then a picture of it.
        let mut n = 0;
        while hill(&h).broken < 4 && n < 300 && !hill(&h).over {
            let (x, next) = (hill(&h).x, hill(&h).things.iter().find(|t| !t.gone && t.kind < 5 && t.at > hill(&h).dist + 4.0 && (t.x - hill(&h).x).abs() < 5.0).map_or(0.0, |t| t.x));
            for (k, on) in [(Key::ArrowLeft, next < x - 0.5), (Key::ArrowRight, next > x + 0.5)] {
                if on { h.key_down(k) } else { h.key_up(k) }
            }
            h.step();
            n += 1;
        }
        assert!(hill(&h).broken >= 4, "{} after {n}", hill(&h).broken);
        shot(&mut h, name);
        // Every biome, with a larger rock each time, and the pieces that it leaves.
        use hexagames::{games::rules_hill::{BIOMES, Hill, LONG}, rng::Rng};
        for (i, b) in BIOMES.iter().enumerate() {
            let energy = [100.0, 300.0, 700.0, 1600.0, 4000.0, 9000.0][i];
            h.state_mut().hill.hill = Some(Hill::from(LONG * i as f32 + 60.0, energy, &mut Rng::new(3)));
            for _ in 0..70 {
                let (x, next) = (hill(&h).x, hill(&h).things.iter().find(|t| !t.gone && t.at > hill(&h).dist + 6.0).map_or(0.0, |t| t.x));
                for (k, on) in [(Key::ArrowLeft, next < x - 0.5), (Key::ArrowRight, next > x + 0.5)] {
                    if on { h.key_down(k) } else { h.key_up(k) }
                }
                h.step();
            }
            assert!(hill(&h).pieces.len() > 3 && hill(&h).broken > 0, "{}", b.name);
            shot(&mut h, &format!("{name}-{i}"));
        }
        h.key_up(Key::ArrowLeft);
        h.key_up(Key::ArrowRight);
        h.state_mut().hill.hill.as_mut().unwrap().energy = 0.5;
        h.run_steps(12);
        assert!(hill(&h).over && h.state().said == Some("lose") && h.state().save.stats.get("hill") > 20);
        click(&mut h, "Play again");
        h.run_steps(2);
        assert!(!hill(&h).over && hill(&h).score == 0);
    }
}

#[test]
fn blocks_fall_and_are_kept() {
    let (mut h, saved) = start_with(None, (960.0, 760.0));
    h.get_by_label("Blocks").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Blocks");
    let x = |h: &H| h.state().save.blocks.as_ref().unwrap().game.piece.x;
    let before = x(&h);
    h.run_steps(40);
    assert!(!h.state().save.blocks.as_ref().unwrap().on);
    click(&mut h, "Start");
    key(&mut h, Key::ArrowLeft);
    assert_eq!(x(&h), before - 1);
    key(&mut h, Key::ArrowUp);
    assert_eq!(h.state().save.blocks.as_ref().unwrap().game.piece.turn, 1);
    key(&mut h, Key::Space);
    for i in 0..4 {
        for _ in 0..i {
            key(&mut h, Key::ArrowRight);
        }
        key(&mut h, Key::Space);
    }
    shot(&mut h, "blocks");
    let g = h.state().save.blocks.as_ref().unwrap().game.clone();
    assert!(g.score > 50 && g.cells.iter().filter(|c| **c > 0).count() == 20);
    // Leaving pauses it, and it is there again after a new start.
    key(&mut h, Key::Escape);
    h.state_mut().store();
    let old = saved.borrow().clone();
    let (mut h, _) = start_with(Some(old), (960.0, 760.0));
    h.get_by_label("Blocks").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Blocks");
    h.run_steps(60);
    let b = h.state().save.blocks.as_ref().unwrap();
    assert!(!b.on && b.game.cells == g.cells);
}

#[test]
fn four_in_a_row() {
    let (mut h, saved) = start_with(None, (1000.0, 720.0));
    click(&mut h, "Four in a row");
    // Without discs, each column has only its number as a name.
    click(&mut h, "Column 4 ");
    h.run_steps(90);
    let moves = h.state().save.four.as_ref().unwrap().game.moves.clone();
    assert_eq!((moves.len(), moves[0]), (2, 3));
    shot(&mut h, "four");
    click(&mut h, "Undo");
    assert!(h.state().save.four.as_ref().unwrap().game.moves.is_empty());
    click(&mut h, "New game");
    click(&mut h, "Two players");
    for c in 0..3 {
        for name in [format!("Column {} ", c + 1), format!("Column {} c", c + 1)] {
            click(&mut h, &name);
        }
    }
    for k in [Key::ArrowRight, Key::ArrowLeft, Key::ArrowRight, Key::ArrowDown] {
        key(&mut h, k);
    }
    h.run_steps(90);
    let g = &h.state().save.four.as_ref().unwrap().game;
    assert_eq!((g.winner(), g.over()), (Some(0), true), "{:?}", g.moves);
    shot(&mut h, "four-won");
    h.state_mut().store();
    let old = saved.borrow().clone();
    let (h, _) = start_with(Some(old), (1000.0, 720.0));
    assert_eq!(h.state().save.four.as_ref().unwrap().game.winner(), Some(0));
}

#[test]
fn small_and_light() {
    let (mut h, _) = start_with(None, (360.0, 640.0));
    h.state_mut().save.settings.dark = Some(false);
    h.run_steps(3);
    shot(&mut h, "small-list");
    for g in [Game::Chess, Game::Solitaire, Game::Sudoku, Game::Mines, Game::Tiles, Game::Snake, Game::Four, Game::Blocks, Game::Word, Game::Picture, Game::Tubes, Game::Sliding, Game::Lamps, Game::Hill, Game::Race] {
        h.state_mut().open(g);
        h.run_steps(3);
        shot(&mut h, &format!("small-{g:?}"));
    }
}

#[test]
fn picture_puzzles_by_strokes() {
    let (mut h, out) = start_with(None, (960.0, 760.0));
    click(&mut h, "Picture puzzle");
    let b = h.state().save.picture.as_ref().unwrap().board.clone();
    let name = |i: usize, t: &str| format!("Row {} column {}: {t}", i / 5 + 1, i % 5 + 1);
    // A click fills, the next one clears, and X makes crosses.
    click(&mut h, &name(0, "open"));
    click(&mut h, &name(0, "filled"));
    key(&mut h, Key::X);
    click(&mut h, &name(0, "open"));
    h.get_by_label(&name(0, "crossed"));
    key(&mut h, Key::X);
    for _ in 0..3 {
        click(&mut h, "Undo");
    }
    assert!(h.state().save.picture.as_ref().unwrap().board.marks.iter().all(|m| *m == 0));
    // One stroke over a whole row, taken back at once.
    let at = |h: &H, i: usize| h.get_by_label(&name(i, "open")).rect().center();
    let (from, to) = (at(&h, 5), at(&h, 9));
    h.drag_at(from);
    h.run_steps(1);
    for k in 1..=8 {
        h.hover_at(from + (to - from) * k as f32 / 8.0);
        h.run_steps(1);
    }
    h.drop_at(to);
    h.run_steps(2);
    assert_eq!(h.state().save.picture.as_ref().unwrap().board.marks[5..10], [1; 5]);
    shot(&mut h, "picture");
    click(&mut h, "Undo");
    for i in (0..25).filter(|i| b.answer[*i]) {
        assert!(!h.state().save.picture.as_ref().unwrap().board.won());
        click(&mut h, &name(i, "open"));
    }
    assert!(h.state().save.picture.as_ref().unwrap().board.won());
    assert_eq!(h.state().save.stats.get("picture-won"), 1);
    shot(&mut h, "picture-won");
    click(&mut h, "New game");
    h.get_by_label("Large").click();
    h.run_steps(4);
    click(&mut h, "Hint");
    h.run_steps(30);
    // It is there again after closing, also on a phone.
    let (mut h, _) = start_with(Some(out.borrow().clone()), (390.0, 760.0));
    h.state_mut().open(Game::Picture);
    h.run_steps(3);
    for t in ["All games", "Crosses", "Undo", "Hint", "New game"] {
        let r = h.get_by_label(t).rect();
        assert!(r.left() >= 0.0 && r.right() <= 390.0, "{t} {r}");
    }
    let b = &h.state().save.picture.as_ref().unwrap().board;
    assert!(b.n == 15 && b.marks.iter().filter(|m| **m != 0).count() == 1);
    shot(&mut h, "picture-phone");
}

#[test]
fn the_word_of_the_day_and_others() {
    let (mut h, out) = start_with(None, (960.0, 760.0));
    click(&mut h, "Guess the word");
    let word = h.state().save.word.as_ref().unwrap().daily.word.clone();
    let write = |h: &mut H, w: &str| {
        for c in w.chars() {
            key(h, Key::from_name(&c.to_ascii_uppercase().to_string()).unwrap());
        }
    };
    // Too short: nothing happens.
    write(&mut h, "sto");
    key(&mut h, Key::Enter);
    assert!(h.state().save.word.as_ref().unwrap().daily.tried.is_empty());
    // The rest with the keys on the screen.
    for k in ["N", "X", "Delete", "E", "Enter"] {
        click(&mut h, k);
    }
    assert_eq!(h.state().save.word.as_ref().unwrap().daily.tried, ["stone"]);
    // Found yesterday, so this is the second day in a row.
    let day = h.state().save.word.as_ref().unwrap().day as u32;
    h.state_mut().save.stats.set("word-day", day - 1);
    h.state_mut().save.stats.set("word-row", 1);
    write(&mut h, "crane");
    key(&mut h, Key::Enter);
    write(&mut h, &word);
    key(&mut h, Key::Enter);
    h.get_by_label("Found! 2 days in a row");
    shot(&mut h, "word");
    write(&mut h, "after");
    key(&mut h, Key::Enter);
    assert_eq!(h.state().save.word.as_ref().unwrap().daily.tried.len(), 3);

    // Another word, lost, does not end the row.
    click(&mut h, "Another");
    let word = h.state().save.word.as_ref().unwrap().free.as_ref().unwrap().word.clone();
    for w in hexagames::games::rules_word::words().into_iter().filter(|w| *w != word).take(6) {
        write(&mut h, w);
        key(&mut h, Key::Enter);
    }
    h.get_by_label(&format!("The word was {}", word.to_uppercase()));
    assert_eq!(h.state().save.stats.get("word-row"), 2);
    click(&mut h, "Word of the day");
    h.get_by_label("Found! 2 days in a row");
    h.state_mut().store();
    let (h, _) = start_with(Some(out.borrow().clone()), (960.0, 760.0));
    assert!(h.state().save.word.as_ref().unwrap().daily.won());
}

#[test]
fn mahjong_by_clicks() {
    use hexagames::games::rules_mahjong::name;
    let (mut h, out) = start_with(None, (1100.0, 760.0));
    click(&mut h, "Mahjong");
    shot(&mut h, "mahjong");
    let label = |h: &H, i: usize| format!("{}, tile {}", name(h.state().save.mahjong.as_ref().unwrap().table.faces[i]), i + 1);
    let left = |h: &H| h.state().save.mahjong.as_ref().unwrap().table.left();
    let (a, b) = h.state().save.mahjong.as_ref().unwrap().table.pairs()[0];
    // Picked, put back, picked again, and the pair is gone.
    for i in [a, a, a] {
        let l = label(&h, i);
        click(&mut h, &l);
    }
    assert_eq!((h.state().save.mahjong.as_ref().unwrap().pick, h.state().said), (Some(a), Some("click")));
    shot(&mut h, "mahjong-pick");
    let l = label(&h, b);
    click(&mut h, &l);
    assert_eq!((left(&h), h.state().said), (142, Some("pop")));
    click(&mut h, "Undo");
    assert_eq!(left(&h), 144);
    click(&mut h, "Hint");
    shot(&mut h, "mahjong-hint");
    // The small pile to its end, with shuffling and going back where it is needed.
    click(&mut h, "New game");
    h.get_by_label("Small").click();
    h.run_steps(4);
    assert_eq!(left(&h), 72);
    for _ in 0..400 {
        if left(&h) == 0 {
            break;
        }
        match h.state().save.mahjong.as_ref().unwrap().table.pairs().first().copied() {
            Some((a, b)) => {
                for i in [a, b] {
                    let l = label(&h, i);
                    click(&mut h, &l);
                }
            }
            None => click(&mut h, "Shuffle"),
        }
    }
    assert_eq!((left(&h), h.state().save.stats.get("mahjong-won"), h.state().said), (0, 1, Some("win")));
    click(&mut h, "Play again");
    assert_eq!(left(&h), 72);
    // On a phone the tall pile comes first, with tiles that a finger can hit.
    let (mut h, _) = start_with(None, (390.0, 844.0));
    h.state_mut().open(Game::Mahjong);
    h.run_steps(3);
    let t = h.state().save.mahjong.as_ref().unwrap().table.clone();
    let l = label(&h, t.open()[0]);
    let r = h.get_by_label(&l).rect();
    assert!(t.pile == 1 && r.width() > 38.0 && r.height() > 50.0, "{r}");
    for t in ["All games", "Undo", "Hint", "New game"] {
        let r = h.get_by_label(t).rect();
        assert!(r.left() >= 0.0 && r.right() <= 390.0, "{t} {r}");
    }
    shot(&mut h, "mahjong-phone");
    let _ = out;
}

#[test]
fn puzzles_of_the_day() {
    use hexagames::games::{picture::PictureGame, sudoku::Sudoku, word::today};
    let day = today();
    assert_eq!(Sudoku::of_day(day).given, Sudoku::of_day(day).given);
    assert_ne!(Sudoku::of_day(day).given, Sudoku::of_day(day + 1).given);
    assert_eq!(PictureGame::of_day(day).board.answer, PictureGame::of_day(day).board.answer);
    assert_ne!(PictureGame::of_day(day).board.answer, PictureGame::of_day(day + 1).board.answer);
    let mut h = start();
    // Yesterday's was solved.
    h.state_mut().save.stats.day("sudoku", day - 1);
    click(&mut h, "Sudoku");
    click(&mut h, "New game");
    click(&mut h, "Puzzle of the day (1 in a row)");
    let s = h.state().save.sudoku.as_ref().unwrap();
    assert_eq!((s.day, &s.given), (Some(day), &Sudoku::of_day(day).given));
    shot(&mut h, "day");
    let s = h.state_mut().save.sudoku.as_mut().unwrap();
    s.now = s.answer.clone();
    h.run_steps(5);
    let stats = &h.state().save.stats;
    assert_eq!((stats.get("sudoku-row"), stats.get("sudoku-row-best"), stats.get("sudoku-day")), (2, 2, day as u32));
    shot(&mut h, "day-won");
    // Once more the same day does not count again, and a gap starts anew.
    let stats = &mut h.state_mut().save.stats;
    assert_eq!(stats.day("sudoku", day), 2);
    assert_eq!(stats.day("sudoku", day - 3), 2);
    assert_eq!(stats.day("sudoku", day + 2), 1);
}

#[test]
fn lamps_tiles_and_tubes() {
    let mut h = start();
    h.get_by_label("Lamps").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Lamps");
    shot(&mut h, "lamps");
    while let Some(i) = h.state().save.lamps.as_ref().unwrap().lamps.hint() {
        let on = h.state().save.lamps.as_ref().unwrap().lamps.on[i];
        click(&mut h, &format!("Lamp {}{}", i + 1, if on { ", on" } else { "" }));
    }
    assert!(h.state().save.stats.get("lamps-won") == 1 && h.state().save.stats.get("lamps-5") > 0);
    key(&mut h, Key::Escape);

    h.get_by_label("Sliding tiles").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Sliding tiles");
    shot(&mut h, "sliding");
    let g = h.state_mut().save.sliding.as_mut().unwrap();
    g.tiles.cells = (1..=12).chain([0, 13, 14, 15]).collect();
    h.run_steps(2);
    key(&mut h, Key::ArrowLeft);
    click(&mut h, "Tile 15");
    assert!(h.state().save.sliding.as_ref().unwrap().tiles.done() && h.state().save.stats.get("sliding-4") == 2);
    key(&mut h, Key::Escape);

    h.get_by_label("Colour tubes").scroll_to_me();
    h.run_steps(20);
    click(&mut h, "Colour tubes");
    shot(&mut h, "tubes");
    let way = h.state().save.tubes.as_ref().unwrap().water.way(20_000).unwrap();
    click(&mut h, "Hint");
    shot(&mut h, "tubes-hint");
    for (a, b) in way {
        click(&mut h, &format!("Tube {}", a + 1));
        click(&mut h, &format!("Tube {}", b + 1));
    }
    assert!(h.state().save.tubes.as_ref().unwrap().water.done() && h.state().save.stats.get("tubes-won") == 1);
    shot(&mut h, "tubes-done");
}

#[test]
fn a_race_with_drifts() {
    use hexagames::games::{rules_race::{Event, Race, Setup}, rules_tracks::LEVELS};
    let begin = |h: &mut H, i: usize, set: Setup| h.state_mut().race.start(i, LEVELS[i].clone(), set);
    for (size, name) in [((960.0, 760.0), "race"), ((390.0, 844.0), "race-phone")] {
        let (mut h, _) = start_with(None, size);
        h.state_mut().save.settings.motion = Some(true);
        h.state_mut().open(Game::Race);
        h.run_steps(3);
        shot(&mut h, &format!("{name}-tracks"));
        // Every track is open from the start, the last one too.
        h.get_by_label("Track 10: Grand tour").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Track 10: Grand tour");
        let race = |h: &H| h.state().race.race.clone().unwrap();
        assert!(h.state().race.on, "{name}: {:?}", h.get_by_label("Track 10: Grand tour").rect());
        assert!(race(&h).level == 9 && race(&h).setup == Setup::default(), "{} {:?}", race(&h).level, race(&h).setup);
        click(&mut h, "Tracks");
        h.get_by_label("Hard").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Hard");
        h.get_by_label("Track 1: Green ring").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Track 1: Green ring");
        assert!(race(&h).level == 0 && race(&h).setup.hard == 2);
        h.run_steps(2);
        shot(&mut h, &format!("{name}-start"));
        // Room for a long curve, with nobody in the way.
        let alone = |h: &mut H| {
            let r = h.state_mut().race.race.as_mut().unwrap();
            r.cars.truncate(1);
            r.ramps.clear();
            let (p, d) = r.track.spot(r.cars[0].done);
            let c = &mut r.cars[0];
            c.at = [p[0] - d[1] * 5.0, p[1] + d[0] * 5.0];
            (c.go, c.yaw) = ([d[0] * 24.0, d[1] * 24.0], d[0].atan2(d[1]) - 0.6);
        };
        if name == "race" {
            // Keys: gas, then a drift with Space.
            h.key_down(Key::ArrowUp);
            let mut n = 0;
            while race(&h).time < 3.0 && n < 400 {
                h.step();
                n += 1;
            }
            assert!(race(&h).cars[0].speed() > 15.0, "{}", race(&h).cars[0].speed());
            alone(&mut h);
            h.key_down(Key::ArrowRight);
            h.run_steps(3);
            assert!(race(&h).cars[0].drift == 0.0);
            h.key_down(Key::Space);
            for _ in 0..90 {
                if race(&h).cars[0].drift == 1.0 && race(&h).cars[0].slip() > 0.1 {
                    break;
                }
                h.step();
            }
            assert!(race(&h).cars[0].drift == 1.0 && race(&h).cars[0].slip() > 0.1, "{:?}", race(&h).cars[0]);
            shot(&mut h, "race-drift");
            for k in [Key::ArrowRight, Key::Space, Key::ArrowUp] {
                h.key_up(k);
            }
        } else {
            // Fingers: the gas is always on, one steers and the other drifts.
            let r = h.get_by_label_contains("Race on").rect();
            let touch = |h: &mut H, id: u64, phase, pos| h.event(eframe::egui::Event::Touch { device_id: eframe::egui::TouchDeviceId(1), id: eframe::egui::TouchId(id), phase, pos, force: None });
            use eframe::egui::TouchPhase::{End, Start};
            touch(&mut h, 1, Start, r.center());
            let mut n = 0;
            while race(&h).time < 3.0 && n < 400 {
                h.step();
                n += 1;
            }
            assert!(race(&h).cars[0].speed() > 15.0, "{}", race(&h).cars[0].speed());
            let b = r.width() * 0.095;
            alone(&mut h);
            touch(&mut h, 2, Start, r.left_bottom() + vec2(b * 3.6, -b * 1.4));
            touch(&mut h, 3, Start, r.right_bottom() - vec2(b * 1.5, b * 1.4));
            for _ in 0..90 {
                if race(&h).cars[0].drift == 1.0 && race(&h).cars[0].slip() > 0.1 {
                    break;
                }
                h.step();
            }
            assert!(race(&h).cars[0].drift == 1.0, "{:?}", race(&h).cars[0]);
            shot(&mut h, "race-phone-drift");
            (1..4).for_each(|i| touch(&mut h, i, End, r.center()));
        }
        key(&mut h, Key::P);
        assert!(!h.state().race.on);
        let t = race(&h).time;
        h.run_steps(5);
        assert!(race(&h).time == t);
        // Each track on the way.
        for i in 0..LEVELS.len() {
            // Half of them full of cars and things.
            let set = if i % 2 == 1 { Setup { bots: 64, things: true, ..Setup::default() } } else { Setup { things: true, ..Setup::default() } };
            begin(&mut h, i, set);
            let mut r = Race::new(i, LEVELS[i].clone(), set);
            while r.time < 9.0 + i as f32 {
                let d = r.robot(0);
                r.step(&d);
            }
            h.state_mut().race.race = Some(r);
            h.run_steps(12);
            shot(&mut h, &format!("{name}-{i}"));
        }
        // Before a ramp, on it, in the air, and through what lies on the road.
        for (k, level, from) in [(0, 0, -16.0), (1, 2, 6.0), (2, 7, 22.0), (3, 13, 8.5)] {
            let set = Setup { things: true, crash: false, ..Setup::default() };
            begin(&mut h, level, set);
            let mut r = Race::new(level, LEVELS[level].clone(), set);
            let s = r.ramps[0].s;
            while r.cars[0].done < s + from {
                let d = r.robot(0);
                r.step(&d);
            }
            assert!(k < 2 || r.cars[0].up > 1.0, "{k} {:?}", r.cars[0]);
            h.state_mut().race.race = Some(r);
            h.run_steps(2);
            shot(&mut h, &format!("{name}-ramp-{k}"));
        }
        for (k, level) in [0, 4].into_iter().enumerate() {
            let set = Setup { things: true, bots: 20, ..Setup::default() };
            begin(&mut h, level, set);
            let mut r = Race::new(level, LEVELS[level].clone(), set);
            while !(r.time > 5.0 && r.things.iter().any(|x| x.hit && x.up > 0.6 && (x.at[0] - r.cars[0].at[0]).hypot(x.at[1] - r.cars[0].at[1]) < 20.0)) && r.time < 80.0 {
                let d = r.robot(0);
                r.step(&d);
            }
            h.state_mut().race.race = Some(r);
            h.run_steps(2);
            shot(&mut h, &format!("{name}-things-{k}"));
        }
        // To the end: the time is kept, and the next track is offered.
        let set = Setup { hard: 0, ..Setup::default() };
        begin(&mut h, 0, set);
        let mut r = Race::new(0, LEVELS[0].clone(), set);
        loop {
            let d = r.robot(0);
            assert!(!r.step(&d).iter().any(|e| matches!(e, Event::Finish(_))));
            if r.cars[0].done > r.track.long() * 3.0 - 12.0 {
                break;
            }
        }
        h.state_mut().race.race = Some(r);
        h.run_steps(40);
        assert!(race(&h).over() && h.state().save.stats.get("race-0-time") > 3000 && (1..7).contains(&h.state().save.stats.get("race-0-place")));
        shot(&mut h, &format!("{name}-end"));
        click(&mut h, "Next track");
        assert!(race(&h).level == 1 && !race(&h).over());
    }
}

#[test]
fn race_settings_and_own_maps() {
    use hexagames::games::{race_make::spot, rules_race::Race, rules_tracks::{BIOMES, EDGE}};
    for (size, name) in [((960.0, 760.0), "map"), ((390.0, 844.0), "map-phone")] {
        let (mut h, out) = start_with(None, size);
        h.state_mut().open(Game::Race);
        h.run_steps(3);
        // The settings are used, and kept.
        click(&mut h, "Drift");
        click(&mut h, "Obstacles");
        h.state_mut().save.stats.set("race-bots", 129);
        h.state_mut().save.stats.set("race-laps", 8);
        h.run_steps(3);
        shot(&mut h, &format!("{name}-settings"));
        h.get_by_label("Track 13: Moonlight").scroll_to_me();
        h.run_steps(20);
        shot(&mut h, &format!("{name}-more"));
        // Nothing is wider than the window.
        assert!(h.get_by_label("Track 14: Red planet").rect().right() <= size.0);
        click(&mut h, "Track 13: Moonlight");
        let r = h.state().race.race.clone().unwrap();
        assert!(r.cars.len() == 129 && r.setup.laps == 7 && !r.setup.drift && !r.things.is_empty());
        h.run_steps(3);
        shot(&mut h, &format!("{name}-many"));
        click(&mut h, "Tracks");

        // A new map: drag a point, add one, set a ramp, take a step back.
        click(&mut h, "New map");
        assert!(h.state().save.race_maps.len() == 1);
        let map = |h: &H| h.state().save.race_maps[0].clone();
        let r = h.get_by_label("Map").rect();
        let first = map(&h);
        let (a, b) = (spot(r, EDGE, first.way[3]), spot(r, EDGE, (14.0, 18.0)));
        h.drag_at(a);
        h.run_steps(2);
        h.hover_at(a + (b - a) * 0.5);
        h.run_steps(2);
        h.hover_at(b);
        h.run_steps(2);
        h.drop_at(b);
        h.run_steps(3);
        let moved = map(&h);
        assert!((moved.way[3].0 - 14.0).abs() < 0.3 && (moved.way[3].1 - 18.0).abs() < 0.3, "{:?}", moved.way);
        let tap = |h: &mut H, p| {
            h.drag_at(p);
            h.step();
            h.drop_at(p);
            h.run_steps(3);
        };
        // On the long straight between the first two points.
        tap(&mut h, spot(r, EDGE, (-10.3, 0.5)));
        assert!(map(&h).way.len() == 8 && (map(&h).way[1].0 + 10.3).abs() < 0.3, "{:?}", map(&h).way);
        click(&mut h, "Undo");
        assert!(map(&h) == moved);
        // Higher and lower.
        let at = spot(r, EDGE, moved.way[2]);
        tap(&mut h, at);
        let slider = h.get_all_by_role(eframe::egui::Role::Slider).last().unwrap().rect();
        tap(&mut h, slider.center() + vec2(slider.width() * 0.2, 0.0));
        assert!(map(&h).up(2) > 5.0, "{:?}", map(&h).ups);
        shot(&mut h, &format!("{name}-high"));
        h.state_mut().save.race_maps[0] = moved.clone();
        click(&mut h, "Ramps");
        click(&mut h, " 4 ");
        tap(&mut h, spot(r, EDGE, (-10.3, 1.5)));
        assert!(map(&h).ramps[0].size == 3);
        assert!(map(&h).ramps.len() == 1, "{:?}", map(&h));
        click(&mut h, "Boosts");
        click(&mut h, "Gate");
        click(&mut h, if name.contains("phone") { "5" } else { " 5 " });
        tap(&mut h, spot(r, EDGE, (11.0, 1.0)));
        assert!(map(&h).boosts.len() == 1 && map(&h).ramps.len() == 1 && (map(&h).boosts[0].size, map(&h).boosts[0].kind) == (4, 1), "{:?}", map(&h));
        h.state_mut().save.race_maps[0].biome = 6;
        h.state_mut().save.race_maps[0].name = "Home ring".into();
        h.run_steps(3);
        shot(&mut h, &format!("{name}-make"));

        // The whole map grows, and one step back makes it small again.
        let small = map(&h);
        h.get_by(|n| n.value().is_some_and(|v| v == "Normal") || n.label().is_some_and(|v| v == "Normal")).click();
        h.run_steps(4);
        shot(&mut h, &format!("{name}-sizes"));
        click(&mut h, "Giant: 2.4 km");
        h.run_steps(3);
        assert!(map(&h).size == 120.0 && (map(&h).way[3].0 - small.way[3].0 * 120.0 / 28.0).abs() < 0.1 && map(&h).ramps == small.ramps);
        shot(&mut h, &format!("{name}-giant"));
        click(&mut h, "Undo");
        assert!(map(&h) == small, "{:?}", map(&h));

        // A road through itself cannot be driven.
        let good = map(&h);
        h.state_mut().save.race_maps[0].way[3] = (-14.0, 0.0);
        h.run_steps(3);
        shot(&mut h, &format!("{name}-wrong"));
        click(&mut h, "Drive");
        assert!(h.state().race.race.is_none());
        h.state_mut().save.race_maps[0] = good.clone();
        h.run_steps(3);
        click(&mut h, "Drive");
        let r = h.state().race.race.clone().unwrap();
        assert!(r.map.name == "Home ring" && r.ramps.len() == 1 && r.level == 1001);
        let mut r = Race::new(r.level, r.map, r.setup);
        while r.time < 12.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        h.state_mut().race.race = Some(r);
        h.run_steps(5);
        shot(&mut h, &format!("{name}-drive"));
        click(&mut h, "Edit");
        click(&mut h, "Tracks");
        h.run_steps(3);
        shot(&mut h, &format!("{name}-own"));
        h.get_by_label("Your track: Home ring");

        // It is there again the next time, and nonsense is not.
        h.run_steps(200);
        let saved = out.borrow().clone();
        let (h2, _) = start_with(Some(saved.clone()), size);
        assert!(h2.state().save.race_maps == vec![good.clone()], "{}", saved.len());
        let (h3, _) = start_with(Some(saved.replace("\"biome\":6", "\"biome\":66")), size);
        assert!(h3.state().save.race_maps.is_empty() && BIOMES.len() == 12);
        click(&mut h, "Edit");
        click(&mut h, "Delete");
        assert!(h.state().save.race_maps.len() == 1);
        click(&mut h, "Really delete?");
        assert!(h.state().save.race_maps.is_empty() && h.state().race.maker.is_none());
    }
}

#[test]
fn race_cups_weather_and_ghosts() {
    use hexagames::games::rules_race::STEP;
    for (size, name) in [((960.0, 760.0), "cup"), ((390.0, 844.0), "cup-phone")] {
        let (mut h, out) = start_with(None, size);
        h.state_mut().open(Game::Race);
        h.run_steps(3);
        click(&mut h, "Rain");
        click(&mut h, "Backwards");
        click(&mut h, "Colour 7");
        shot(&mut h, &format!("{name}-settings"));
        let race = |h: &H| h.state().race.race.clone().unwrap();
        // To the end at once, as a good driver, and the last steps in the window.
        let finish = |h: &mut H| {
            let mut r = race(h);
            let all = r.track.long() * r.setup.laps as f32;
            while r.cars[0].done < all - 15.0 {
                let d = r.robot(0);
                r.step(&d);
            }
            r.cars[0].boost = 2.0;
            h.state_mut().race.race = Some(r);
            h.key_down(Key::ArrowUp);
            h.run_steps(70);
            h.key_up(Key::ArrowUp);
            h.run_steps(2);
            assert!(race(h).over(), "{:?}", race(h).cars[0]);
        };
        h.get_by_label("Thunder cup").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Thunder cup");
        for stage in 0..4 {
            let r = race(&h);
            assert!(r.level == 4 + stage && r.setup.rain && r.setup.back && r.setup.paint == 6 && r.cars.len() == 6);
            finish(&mut h);
            let cup = h.state().race.cup.clone().unwrap();
            // Six cars: 15, 12, 10, 9, 8 and 7 points.
            assert!(cup.stage == stage + 1 && cup.points.iter().sum::<u32>() == 61 * (stage as u32 + 1), "{:?}", cup.points);
            if stage == 0 {
                shot(&mut h, &format!("{name}-first"));
            }
            if stage < 3 {
                click(&mut h, "Next race");
            }
        }
        shot(&mut h, &format!("{name}-end"));
        assert!(h.state().save.stats.get("race-cup-1") > 0 && h.state().save.stats.get("race-4-back-rain-time") > 0);
        click(&mut h, "Cup again");
        assert!(race(&h).level == 4 && h.state().race.cup.clone().unwrap().points == vec![0; 6]);
        click(&mut h, "Tracks");
        assert!(h.state().race.cup.is_none());

        // A run is kept, and drives along the next time.
        h.state_mut().save.stats.set("race-laps", 2);
        h.run_steps(2);
        h.get_by_label("Track 4: Frozen bay").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Track 4: Frozen bay");
        h.run_steps(200);
        shot(&mut h, &format!("{name}-snow"));
        h.key_down(Key::ArrowUp);
        h.run_steps(40);
        h.key_up(Key::ArrowUp);
        let mut r = race(&h);
        let all = r.track.long();
        while r.cars[0].done < all - 15.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        h.state_mut().race.race = Some(r);
        h.key_down(Key::ArrowUp);
        h.run_steps(70);
        h.key_up(Key::ArrowUp);
        h.run_steps(5);
        assert!(race(&h).over());
        shot(&mut h, &format!("{name}-list"));
        let run = h.state().save.race_ghosts.get("race-3-1-back-rain-time").cloned().unwrap();
        assert!(run.len() > 3, "{}", run.len());
        h.run_steps(200);
        let saved = out.borrow().clone();
        let (h2, _) = start_with(Some(saved), size);
        assert!(h2.state().save.race_ghosts.get("race-3-1-back-rain-time") == Some(&run));

        // A ghost a little ahead of the player.
        click(&mut h, "Race again");
        let mut r = race(&h);
        let mut long: Vec<[i16; 4]> = vec![];
        while r.time < 20.0 {
            let d = r.robot(0);
            r.step(&d);
            if r.time >= 0.0 && ((r.time / STEP).round() as usize) % 12 == 0 {
                let c = &r.cars[0];
                long.push([c.at[0] * 10.0, c.at[1] * 10.0, c.yaw * 1000.0, c.up * 100.0].map(|v| v as i16));
            }
        }
        long.drain(..2);
        h.state_mut().save.race_ghosts.insert("race-3-1-back-rain-time".into(), long);
        let mut r = race(&h);
        while r.time < 3.5 {
            let d = r.robot(0);
            r.step(&d);
        }
        h.state_mut().race.race = Some(r);
        h.key_down(Key::ArrowUp);
        h.run_steps(25);
        h.key_up(Key::ArrowUp);
        shot(&mut h, &format!("{name}-ghost"));
    }
}
#[test]
fn race_strips_and_rain() {
    use hexagames::games::{rules_race::{Race, Setup}, rules_tracks::LEVELS};
    let mut h = start();
    h.state_mut().open(Game::Race);
    for (k, level, set) in [(0, 0, Setup { paint: 5, ..Setup::default() }), (1, 12, Setup { rain: true, paint: 1, ..Setup::default() }), (2, 4, Setup { rain: true, bots: 128, paint: 7, ..Setup::default() })] {
        h.state_mut().race.start(level, LEVELS[level].clone(), set);
        let mut r = Race::new(level, LEVELS[level].clone(), set);
        let pad = r.pads[0].s;
        while r.cars[0].done < pad - 14.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        h.state_mut().race.race = Some(r);
        h.run_steps(8);
        shot(&mut h, &format!("strip-{k}"));
    }
}

#[test]
fn race_crashes() {
    use hexagames::games::{rules_race::{Kind, Race, Setup}, rules_tracks::LEVELS};
    for (size, name) in [((960.0, 760.0), "crash"), ((390.0, 844.0), "crash-phone")] {
        let (mut h, _) = start_with(None, size);
        h.state_mut().open(Game::Race);
        h.run_steps(3);
        shot(&mut h, &format!("{name}-settings"));
        // Crashes of many bots, seen from behind: just before them, and some moments of them.
        for (k, level, bots, aim) in [(0, 0, 40, 0.15), (1, 7, 60, 0.45), (2, 3, 90, 0.9)] {
            let set = Setup { bots, hard: 2, ..Setup::default() };
            h.state_mut().race.start(level, LEVELS[level].clone(), set);
            let mut r = Race::new(level, LEVELS[level].clone(), set);
            let near = |r: &Race| {
                let c = &r.cars[0];
                let f = c.front();
                r.bumps.iter().any(|b| {
                    let d = [b.at[0] - c.at[0], b.at[1] - c.at[1]];
                    let on = d[0] * f[0] + d[1] * f[1];
                    b.wreck && b.car != 0 && (4.0..26.0).contains(&on) && (d[0] * f[1] - d[1] * f[0]).abs() < on * 0.4
                })
            };
            let mut old = r.clone();
            while r.time < 90.0 && !(near(&r) && r.cars[0].wreck == 0.0 && r.time > 5.0) {
                old = r.clone();
                let d = r.robot(0);
                r.step(&d);
            }
            assert!(r.time < 90.0, "{k}");
            h.state_mut().race.race = Some(old);
            h.key_down(Key::ArrowUp);
            h.run_steps((aim * 60.0) as usize + 1);
            h.key_up(Key::ArrowUp);
            shot(&mut h, &format!("{name}-{k}"));
        }
        // The own car against a boulder, after a while on the straight.
        h.state_mut().race.start(0, LEVELS[0].clone(), Setup { bots: 3, things: true, ..Setup::default() });
        let mut r = Race::new(0, LEVELS[0].clone(), Setup { bots: 3, things: true, ..Setup::default() });
        while r.time < 7.0 {
            let d = r.robot(0);
            r.step(&d);
        }
        h.state_mut().race.race = Some(r);
        h.key_down(Key::ArrowUp);
        h.run_steps(20);
        let mut r = h.state().race.race.clone().unwrap();
        let stone = r.things.iter().find(|x| x.kind == Kind::Boulder).unwrap().at;
        let next = (0..r.track.at.len()).min_by_key(|i| ((r.track.at[*i][0] - stone[0]).powi(2) + (r.track.at[*i][1] - stone[1]).powi(2)) as i32).unwrap();
        let d = r.track.dir[next];
        r.cars.truncate(1);
        let c = &mut r.cars[0];
        (c.at, c.go, c.yaw) = ([stone[0] - d[0] * 16.0, stone[1] - d[1] * 16.0], [d[0] * 40.0, d[1] * 40.0], d[0].atan2(d[1]));
        (c.next, c.done) = (next - 8, (next - 8) as f32 * r.track.gap);
        r.cars[0].boost = 0.0;
        h.state_mut().race.race = Some(r);
        let mut n = 0;
        while h.state().race.race.as_ref().unwrap().cars[0].wreck == 0.0 && n < 90 {
            h.step();
            n += 1;
        }
        assert!(n < 90);
        for k in 0..3 {
            h.run_steps(20);
            shot(&mut h, &format!("{name}-own-{k}"));
        }
        h.run_steps(150);
        h.key_up(Key::ArrowUp);
        let c = h.state().race.race.clone().unwrap().cars[0].clone();
        assert!(c.wreck == 0.0 && c.tumble == 0.0 && c.dents.iter().any(|d| *d > 0.1), "{c:?}");
        shot(&mut h, &format!("{name}-dents"));
    }
}

/// Two ways to drive with a phone: arrows, or turning it; and with or without a button for the gas.
#[test]
fn race_by_turning_the_phone() {
    use eframe::egui::{Event, TouchDeviceId, TouchId, TouchPhase, pos2};
    use hexagames::hands;
    hands::pretend(None);
    let (mut h, _) = start_with(None, (390.0, 844.0));
    h.state_mut().save.settings.motion = Some(true);
    h.state_mut().open(Game::Race);
    h.run_steps(3);
    let touch = |h: &mut H, phase, x: f32, y: f32| h.event(Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos: pos2(x, y), force: None });
    let begin = |h: &mut H, label: &str| {
        h.get_by_label(label).scroll_to_me();
        h.run_steps(20);
        click(h, label);
    };
    let car = |h: &H| h.state().race.race.as_ref().map(|r| (r.cars[0].yaw, r.cars[0].speed(), r.time)).unwrap();
    let to = |h: &mut H, time: f32| (0..900).for_each(|_| if car(h).2 < time { h.step() });
    // Once the screen was touched, the car drives off without waiting for a finger.
    touch(&mut h, TouchPhase::Start, 5.0, 840.0);
    h.step();
    touch(&mut h, TouchPhase::End, 5.0, 840.0);
    begin(&mut h, "Turning the phone");
    shot(&mut h, "turn-settings");
    begin(&mut h, "Track 1: Green ring");
    h.run_steps(3);
    shot(&mut h, "turn-no-answer");
    hands::pretend(Some(0.0));
    to(&mut h, 1.0);
    assert!(car(&h).1 > 5.0, "{:?}", car(&h));
    shot(&mut h, "turn-ready");
    let old = car(&h).0;
    hands::pretend(Some(20.0));
    to(&mut h, 2.0);
    let right = car(&h).0;
    hands::pretend(Some(-25.0));
    to(&mut h, 3.6);
    assert!(right - old > 0.15 && car(&h).0 < right - 0.1, "{old} {right} {}", car(&h).0);
    click(&mut h, "Tracks");
    begin(&mut h, "Gas button");
    begin(&mut h, "Track 1: Green ring");
    to(&mut h, 1.0);
    assert!(car(&h).1 < 1.0, "{:?}", car(&h));
    shot(&mut h, "turn-gas");
    touch(&mut h, TouchPhase::Start, 330.0, 780.0);
    to(&mut h, 2.5);
    shot(&mut h, "turn-gas-held");
    assert!(car(&h).1 > 8.0, "{:?}", car(&h));
}

/// The settings for crashes, and being out.
#[test]
fn race_out_and_slides() {
    use hexagames::games::{rules_race::{Race, Setup}, rules_tracks::LEVELS};
    for (size, name) in [((960.0, 760.0), "out"), ((390.0, 844.0), "out-phone")] {
        let (mut h, _) = start_with(None, size);
        h.state_mut().save.settings.motion = Some(true);
        h.state_mut().open(Game::Race);
        h.run_steps(3);
        for l in ["Extreme", "One crash and out", "Slide, no flips"] {
            click(&mut h, l);
        }
        shot(&mut h, &format!("{name}-settings"));
        h.get_by_label("Track 1: Green ring").scroll_to_me();
        h.run_steps(20);
        click(&mut h, "Track 1: Green ring");
        let set = h.state().race.race.as_ref().unwrap().setup;
        assert!(set.hard == 3 && set.once && set.slide && h.state().save.stats.get("race-won") == 0);
        shot(&mut h, &format!("{name}-start"));
        // A pile of sliding cars, seen by the player.
        let set = Setup { bots: 60, hard: 3, slide: true, once: true, ..Setup::default() };
        let mut r = Race::new(7, LEVELS[7].clone(), set);
        while r.time < 60.0 {
            let d = r.robot(0);
            r.step(&d);
            let (c, f) = (&r.cars[0], r.cars[0].front());
            let seen = r.cars.iter().filter(|o| o.slides() && (4.0..30.0).contains(&((o.at[0] - c.at[0]) * f[0] + (o.at[1] - c.at[1]) * f[1]))).count();
            if seen > 1 && c.out.is_none() || r.over() { break }
        }
        h.state_mut().race.start(7, LEVELS[7].clone(), set);
        h.state_mut().race.race = Some(r);
        h.run_steps(3);
        shot(&mut h, &format!("{name}-slide"));
        // Out: no time is kept, and no race won.
        let r = h.state_mut().race.race.as_mut().unwrap();
        r.cars[0].wreck = 0.3;
        for _ in 0..400 {
            if !h.state().race.race.as_ref().unwrap().over() { h.step() }
        }
        h.run_steps(5);
        shot(&mut h, &format!("{name}-over"));
        assert!(h.query_by_label_contains("Crashed out").is_some());
        assert!(h.state().save.stats.get("race-7-time") == 0 && h.state().save.stats.get("race-won") == 0);
    }
}

/// Hills, gates, a pad and the largest ramp on an own map, from behind the car.
#[test]
fn race_up_and_down() {
    use hexagames::games::rules_race::{Race, Setup};
    use hexagames::games::rules_tracks::{OwnMap, Put};
    let mut m = OwnMap { name: "Up and down".into(), hills: 4.0, ..OwnMap::default() };
    for (i, up) in [(1, 15.0), (2, 35.0), (3, 30.0), (4, -5.0), (5, -25.0)] {
        m.set_up(i, up);
    }
    m.ramps = vec![Put { at: 0.12, size: 4, kind: 0 }, Put { at: 0.62, size: 2, kind: 0 }];
    m.boosts = vec![Put { at: 0.05, size: 4, kind: 1 }, Put { at: 0.3, size: 2, kind: 1 }, Put { at: 0.42, size: 3, kind: 2 }, Put { at: 0.52, size: 3, kind: 0 }, Put { at: 0.75, size: 0, kind: 0 }];
    for (name, size) in [("hills", (1200.0, 800.0)), ("hills-phone", (390.0, 844.0))] {
        let (mut h, _) = start_with(None, size);
        click(&mut h, "Drift race");
        h.state_mut().save.race_maps = vec![m.clone()];
        let mut r = Race::new(1000, m.level(), Setup { bots: 20, ..Setup::default() });
        let all = r.track.long();
        for (k, part) in [0.04, 0.11, 0.2, 0.29, 0.41, 0.5, 0.6, 0.72].into_iter().enumerate() {
            while r.cars[0].done < part * all && r.time < 90.0 {
                let d = r.robot(0);
                r.step(&d);
            }
            h.state_mut().race.race = Some(r.clone());
            h.run_steps(3);
            shot(&mut h, &format!("{name}-{k}"));
        }
    }
}
