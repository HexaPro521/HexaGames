use super::rules_small::{Dir, SNAKE, Snake};
use crate::theme;
use crate::ui::{Cx, Heard, LOSE, Play, Swipe, direction, fit, status};
use eframe::egui::{Key, Modifiers, Rect, Role, Sense, Ui, WidgetInfo, vec2};

#[derive(Default)]
pub struct SnakeGame {
    pub snake: Option<Snake>,
    pub on: bool,
    next: f64,
    swipe: Swipe,
}

impl SnakeGame {
    pub fn pause(&mut self) {
        self.on = false;
    }
}

impl Play for SnakeGame {
    fn heard(&self) -> Heard {
        self.snake.as_ref().map_or(Heard::default(), |s| Heard { moves: 0, good: s.score() as usize, end: s.over.then_some(LOSE) })
    }
    fn bar(&mut self, ui: &mut Ui, _: &mut Cx) {
        if ui.button("New game").clicked() {
            (self.snake, self.on) = (None, false);
        }
        let going = self.snake.as_ref().is_some_and(|s| !s.over);
        if going && self.on && ui.button("Pause").on_hover_text("Space").clicked() {
            self.on = false;
        }
    }

    fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let s = self.snake.get_or_insert_with(|| Snake::new(cx.rng));
        let (score, best) = (s.score(), cx.stats.get("snake"));
        let line = match (s.over, self.on) {
            (true, _) => format!("The end, with {score} points. Best: {best}"),
            (_, true) => format!("{score} points   Best: {best}"),
            _ if score == 0 => "Start with an arrow key or by swiping".into(),
            _ => format!("Paused with {score} points. An arrow key goes on"),
        };
        let again = status(ui, cx, &line, s.over.then_some("Play again"));
        let space = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));
        if again || (s.over && space) {
            *s = Snake::new(cx.rng);
            self.on = false;
        } else if space {
            self.on ^= true;
            self.next = cx.now;
        }
        if self.on && ui.input(|i| !i.focused) {
            self.on = false;
        }

        let area = ui.available_size();
        // A tall window shows the field turned, and the directions with it.
        let turn = area.y > area.x;
        let (w, h) = if turn { (SNAKE.1, SNAKE.0) } else { SNAKE };
        let (r, c) = fit(ui, w as usize, h as usize, 40.0);
        let resp = ui.interact(r, ui.scope_id().with("snake"), Sense::drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, format!("Snake, {score} points")));
        if let Some(d) = direction(ui).or_else(|| self.swipe.read(&resp, true))
            && !s.over
        {
            let d = match (turn, d) {
                (true, Dir::Left) => Dir::Up,
                (true, Dir::Right) => Dir::Down,
                (true, Dir::Up) => Dir::Left,
                (true, Dir::Down) => Dir::Right,
                _ => d,
            };
            s.turn(d);
            if !self.on {
                (self.on, self.next) = (true, cx.now);
            }
        }
        if self.on {
            // After a hiccup, the snake does not jump.
            self.next = self.next.max(cx.now - 0.3);
            while cx.now >= self.next && !s.over {
                s.step(cx.rng);
                self.next += s.pace();
            }
            cx.stats.most("snake", s.score());
            self.on = !s.over;
            ui.ctx().request_repaint_after_secs((self.next - cx.now).max(0.001) as f32);
        }

        let paint = ui.painter();
        paint.rect_filled(r.expand(4.0), 6.0, cx.p.panel);
        let cell = |(x, y): (i32, i32)| {
            let (x, y) = if turn { (y, x) } else { (x, y) };
            Rect::from_min_size(r.min + vec2(x as f32, y as f32) * c, vec2(c, c))
        };
        let dim = if s.over { 0.5 } else { 1.0 };
        paint.circle_filled(cell(s.food).center(), c * 0.38, theme::SNAKE_FOOD);
        for (i, b) in s.body.iter().enumerate().rev() {
            // Joined to the part in front of it.
            let me = cell(*b).shrink(c * 0.06);
            let to = if i > 0 { cell(s.body[i - 1]).shrink(c * 0.06) } else { me };
            paint.rect_filled(me.union(to), c * 0.25, theme::SNAKE_BODY.gamma_multiply(dim));
        }
        paint.rect_filled(cell(s.body[0]).shrink(c * 0.02), c * 0.3, theme::SNAKE_HEAD.gamma_multiply(dim));
    }
}
