//! Making an own track for the race: points that are dragged, a biome, hills, and ramps.

use super::race::ground;
use super::rules_race::Track;
use super::rules_tracks::{BIOMES, EDGE, OwnMap, POINTS};
use crate::theme;
use crate::ui::Cx;
use hexa_ui::GAMES;
use eframe::egui::{self, Align2, Color32, FontId, Key, Modifiers, Pos2, Rect, Role, Sense, Shape, Slider, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2};

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Road,
    Ramps,
    Boosts,
}
pub struct Maker {
    /// The number of the map.
    pub id: u32,
    tool: Tool,
    picked: Option<usize>,
    dragging: bool,
    undo: Vec<OwnMap>,
    /// This press of the mouse is in there already.
    kept: bool,
    /// Deleting asks once more.
    sure: bool,
    /// The road as it is now, and what is wrong with it.
    road: Option<(OwnMap, Track, Vec<usize>, Option<&'static str>)>,
}

/// Where a place of the map is on the screen.
pub fn spot(r: Rect, p: (f32, f32)) -> Pos2 {
    r.center() + vec2(p.0, -p.1) * (r.width() / 2.0 / (EDGE + 1.5))
}
fn back(r: Rect, p: Pos2) -> (f32, f32) {
    let d = (p - r.center()) / (r.width() / 2.0 / (EDGE + 1.5));
    (d.x.clamp(-EDGE, EDGE), (-d.y).clamp(-EDGE, EDGE))
}

impl Maker {
    pub fn new(id: u32) -> Maker {
        Maker { id, tool: Tool::Road, picked: None, dragging: false, undo: vec![], kept: false, sure: false, road: None }
    }
    /// What is wrong with the road, if anything.
    fn look(&mut self, m: &OwnMap) -> Option<&'static str> {
        if self.road.as_ref().is_none_or(|r| r.0 != *m) {
            let t = Track::new(&m.level());
            let (bad, said) = m.trouble(&t);
            self.road = Some((m.clone(), t, bad, said));
        }
        self.road.as_ref().and_then(|r| r.3)
    }
    fn keep(&mut self, m: &OwnMap) {
        if self.undo.last() != Some(m) {
            self.undo.push(m.clone());
            if self.undo.len() > 60 {
                self.undo.remove(0);
            }
        }
    }

    /// Returns false to leave, and true to drive.
    pub fn bar(&mut self, ui: &mut Ui, cx: &mut Cx) -> Option<bool> {
        let Some(m) = cx.maps.iter().find(|m| m.id == self.id).cloned() else { return Some(false) };
        let fine = self.look(&m).is_none();
        let mut out = None;
        if ui.add_enabled_ui(fine, |ui| hexa_ui::primary_sized(ui, &GAMES, "Drive", vec2(74.0, 26.0))).inner.clicked() && fine {
            out = Some(true);
        }
        if ui.button("Tracks").on_hover_text("The map is kept").clicked() {
            out = Some(false);
        }
        if ui.button(if self.sure { "Really delete?" } else { "Delete" }).on_hover_text("Delete this map").clicked() {
            if self.sure {
                cx.maps.retain(|m| m.id != self.id);
                let from = format!("race-{}-", 1000 + self.id);
                cx.ghosts.retain(|k, _| !k.starts_with(&from));
                return Some(false);
            }
            self.sure = true;
        }
        out
    }

    pub fn board(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let Some(at) = cx.maps.iter().position(|m| m.id == self.id) else { return };
        let mut m = cx.maps[at].clone();
        let was = m.clone();
        let p = cx.p;
        ui.add_space(6.0);
        let small = ui.available_width() < 700.0;
        ui.spacing_mut().item_spacing.y = 7.0;
        let looks = |ui: &mut Ui, m: &mut OwnMap| {
            ui.add(egui::TextEdit::singleline(&mut m.name).desired_width(130.0).char_limit(24).hint_text("Name"));
            egui::ComboBox::from_id_salt("biome").selected_text(BIOMES[m.biome]).width(130.0).show_ui(ui, |ui| {
                for (i, n) in BIOMES.iter().enumerate() {
                    ui.selectable_value(&mut m.biome, i, *n);
                }
            });
        };
        let sizes = |ui: &mut Ui, m: &mut OwnMap| {
            ui.spacing_mut().slider_width = if small { 84.0 } else { 100.0 };
            ui.add(Slider::new(&mut m.hills, 0.0..=15.0).show_value(false).text("Hills"));
            ui.add(Slider::new(&mut m.half, 5.0..=9.0).show_value(false).text("Width"));
        };
        if small {
            ui.horizontal(|ui| looks(ui, &mut m));
            ui.horizontal(|ui| sizes(ui, &mut m));
        } else {
            ui.horizontal(|ui| {
                looks(ui, &mut m);
                sizes(ui, &mut m);
            });
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tool, Tool::Road, "Road");
            ui.selectable_value(&mut self.tool, Tool::Ramps, "Ramps");
            ui.selectable_value(&mut self.tool, Tool::Boosts, "Boosts");
            let can = self.picked.is_some() && m.way.len() > *POINTS.start();
            let typing = ui.ctx().egui_wants_keyboard_input();
            let key = |ui: &Ui, mods: Modifiers, k: Key| !typing && ui.input_mut(|i| i.consume_key(mods, k));
            if (ui.add_enabled(can, egui::Button::new("Remove")).on_hover_text("Remove the point").clicked() || key(ui, Modifiers::NONE, Key::Delete)) && can
                && let Some(i) = self.picked.take()
            {
                m.way.remove(i);
            }
            if (ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo")).clicked() || key(ui, Modifiers::COMMAND, Key::Z))
                && let Some(old) = self.undo.pop()
            {
                (m, self.picked) = (old.clone(), None);
                cx.maps[at] = old;
            }
        });
        let trouble = self.look(&m);
        let hint = match self.tool {
            _ if trouble.is_some() => trouble.unwrap_or_default(),
            Tool::Road => "Drag the points. Tap the road to add one.",
            Tool::Boosts => "Tap the road to set a boost strip, tap it again to take it away.",
            Tool::Ramps => "Tap the road to set a ramp, tap it again to take it away.",
        };
        ui.add_space(4.0);
        ui.label(egui::RichText::new(hint).size(14.0).color(if trouble.is_some() { p.error } else { p.dim }));

        let area = ui.available_rect_before_wrap();
        let r = Rect::from_center_size(area.center(), Vec2::splat(area.width().min(area.height())));
        let resp = ui.interact(r, ui.scope_id().with("map"), Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::labeled(Role::Canvas, true, "Map"));
        let paint = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        paint.rect(r, 10.0, p.panel, Stroke::new(1.0, p.line), StrokeKind::Inside);
        // A line for every hundred metres.
        for i in -2..=2 {
            let a = i as f32 * 10.0;
            paint.line_segment([spot(r, (a, -40.0)), spot(r, (a, 40.0))], Stroke::new(1.0, p.line.gamma_multiply(0.5)));
            paint.line_segment([spot(r, (-40.0, a)), spot(r, (40.0, a))], Stroke::new(1.0, p.line.gamma_multiply(0.5)));
        }

        let reach = if ui.input(|i| i.any_touches()) { 26.0 } else { 16.0 };
        let handle = |m: &OwnMap, at: Pos2| {
            let far = |i: &usize| (spot(r, m.way[*i]) - at).length();
            (0..m.way.len()).min_by(|a, b| far(a).total_cmp(&far(b))).filter(|i| far(i) < reach)
        };
        if self.tool == Tool::Road && resp.drag_started() {
            let from = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
            if let Some(i) = handle(&m, from) {
                (self.picked, self.dragging) = (Some(i), true);
            }
        }
        if self.dragging {
            if let (Some(i), Some(at)) = (self.picked, resp.interact_pointer_pos())
                && i < m.way.len()
            {
                m.way[i] = back(r, at);
            }
            if !resp.dragged() {
                self.dragging = false;
            }
        }
        if resp.clicked()
            && let Some(at) = resp.interact_pointer_pos()
            && let Some((_, t, ..)) = &self.road
        {
            let far = |i: &usize| (spot(r, (t.at[*i][0] / 10.0, t.at[*i][1] / 10.0)) - at).length();
            let near = (0..t.at.len()).min_by(|a, b| far(a).total_cmp(&far(b))).filter(|i| far(i) < reach);
            match (self.tool, handle(&m, at), near) {
                (Tool::Road, Some(i), _) => self.picked = Some(i),
                (Tool::Road, None, Some(i)) if m.way.len() < *POINTS.end() => {
                    // Between the two points that it lies between on the road.
                    let n = t.at.len();
                    let along: Vec<usize> = m.way.iter().map(|w| (0..n).min_by(|a, b| {
                        let far = |i: &usize| (t.at[*i][0] - w.0 * 10.0).hypot(t.at[*i][1] - w.1 * 10.0);
                        far(a).total_cmp(&far(b))
                    }).unwrap_or(0)).collect();
                    let first = along[0];
                    let way = |k: usize| (k + n - first) % n;
                    let after = (1..along.len()).filter(|k| way(along[*k]) <= way(i)).max().unwrap_or(0);
                    m.way.insert(after + 1, back(r, at));
                    self.picked = Some(after + 1);
                }
                (Tool::Ramps | Tool::Boosts, _, Some(i)) => {
                    let list = if self.tool == Tool::Ramps { &mut m.ramps } else { &mut m.boosts };
                    let all = t.long();
                    let here = i as f32 / t.at.len() as f32;
                    let apart = |r: &f32| {
                        let d = (r - here).abs();
                        d.min(1.0 - d) * all
                    };
                    let old = list.len();
                    list.retain(|r| apart(r) > 16.0);
                    if list.len() == old && old < 20 {
                        list.push(here);
                        list.sort_by(f32::total_cmp);
                    }
                }
                _ => self.picked = None,
            }
        }

        self.look(&m);
        if let Some((_, t, bad, _)) = &self.road {
            let k = r.width() / 2.0 / (EDGE + 1.5) / 10.0;
            let line: Vec<Pos2> = t.at.iter().map(|q| spot(r, (q[0] / 10.0, q[1] / 10.0))).collect();
            paint.add(Shape::closed_line(line.clone(), Stroke::new((m.half + 7.0) * 2.0 * k, ground(m.biome).gamma_multiply(0.45))));
            paint.add(Shape::closed_line(line.clone(), Stroke::new((m.half * 2.0 * k).max(2.0), p.dim)));
            for i in bad {
                paint.circle_filled(line[*i], (m.half * k).max(2.0), p.error);
            }
            // The start, and which way it goes.
            let (a, d) = (line[0], vec2(t.dir[0][0], -t.dir[0][1]));
            let q = vec2(-d.y, d.x) * 9.0;
            paint.line_segment([a - q, a + q], Stroke::new(3.0, Color32::WHITE));
            let tip = a + d * 24.0;
            paint.add(Shape::convex_polygon(vec![tip, tip - d * 10.0 + q * 0.7, tip - d * 10.0 - q * 0.7], Color32::WHITE, Stroke::NONE));
            let (ramps, pads) = (t.ramps(&m.level()), t.pads(&m.level(), &[]));
            for (at, own) in ramps.iter().map(|r| (r, theme::RACE_LARGE)).chain(pads.iter().map(|r| (r, theme::RACE_SMALL))) {
                let i = (at.s / t.gap) as usize % line.len();
                let (a, d) = (line[i], vec2(t.dir[i][0], -t.dir[i][1]));
                let q = vec2(-d.y, d.x) * 7.0;
                paint.add(Shape::convex_polygon(vec![a - d * 6.0 - q, a - d * 6.0 + q, a + d * 8.0], own, Stroke::new(1.0, Color32::BLACK)));
            }
            if self.tool == Tool::Road {
                for (i, w) in m.way.iter().enumerate() {
                    let on = self.picked == Some(i);
                    paint.circle(spot(r, *w), if on { 9.0 } else { 7.0 }, if on { p.accent } else { p.raised }, Stroke::new(2.0, p.text));
                }
            }
            paint.text(r.left_bottom() + vec2(12.0, -10.0), Align2::LEFT_BOTTOM, format!("{:.0} m", t.long()), FontId::proportional(13.0), p.dim);
        }
        if !ui.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
            self.kept = false;
        }
        if m != was {
            self.sure = false;
            // One step back for each press, however long a slider or a point is dragged.
            let down = ui.input(|i| i.pointer.any_down());
            if cx.maps[at] == was && !(down && self.kept) {
                self.keep(&was);
                self.kept = down;
            }
            if m.way != was.way || m.half != was.half {
                let from = format!("race-{}-", super::race::number(&m));
                cx.ghosts.retain(|k, _| !k.starts_with(&from));
                // Another road has other times.
                for what in ["time", "lap", "place"] {
                    cx.stats.forget(&format!("race-{}-", super::race::number(&m)), what);
                }
            }
            cx.maps[at] = m;
        }
    }
}
