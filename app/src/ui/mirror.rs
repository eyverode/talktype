//! Right-to-left windows for Arabic and Hebrew. egui only lays out left to
//! right, so the pages stay as they are and this turns the finished picture
//! over, and the pointer with it. Letters are never turned: egui shapes each
//! Arabic or Hebrew word well but puts the words in left-to-right order, so
//! moving every word to its mirrored place also puts them in reading order.
//!
//! shortcut: a simple take on Unicode's bidi rules, one level deep; drop this
//! when egui lays out right-to-left text itself.

use eframe::egui::epaint::text::{Glyph, Row};
use eframe::egui::epaint::{CornerRadius, TextShape};
use eframe::egui::{
    self, accesskit, pos2, vec2, Context, Event, Key, Margin, Pos2, RawInput, Rect, Response,
    Shape,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

static ON: AtomicBool = AtomicBool::new(false);

pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// `x` on a drawing `width` wide that must look the same in both directions.
pub fn keep(x: f32, width: f32) -> f32 {
    if on() {
        width - x
    } else {
        x
    }
}

/// Tells the mirror about a text field. One that holds only left-to-right
/// text, like an address or a key, moves whole so its caret stays right.
pub fn field(response: &Response, text: &str, margin: Margin) {
    if on() && !text.is_empty() && !text.chars().any(is_rtl) {
        let inside = response.rect - margin;
        let focused = response.has_focus();
        response.ctx.with_plugin(|m: &mut Mirror| {
            m.fields.push(inside);
            m.typing |= focused;
        });
    }
}

#[derive(Default)]
pub struct Mirror {
    /// Left-to-right fields of the last pass, in page coordinates.
    fields: Vec<Rect>,
    /// One of them has the keyboard.
    typing: bool,
    /// How the pointer was mapped when it was pressed, so a drag keeps it.
    held: Option<Option<f32>>,
}

impl Mirror {
    fn field_at(&self, screen: Pos2, sum: f32) -> Option<f32> {
        self.fields
            .iter()
            .find(|f| turned(**f, sum).contains(screen))
            .map(|f| sum - f.left() - f.right())
    }

    fn to_page(&self, at: &mut Pos2, sum: f32) {
        at.x = match self.held.unwrap_or_else(|| self.field_at(*at, sum)) {
            Some(shift) => at.x - shift,
            None => sum - at.x,
        };
    }
}

impl egui::Plugin for Mirror {
    fn debug_name(&self) -> &'static str {
        "mirror"
    }

    fn on_begin_pass(&mut self, _ui: &mut egui::Ui) {
        self.fields.clear();
        self.typing = false;
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        if !on() {
            return;
        }
        let sum = sum(input.screen_rect.unwrap_or_else(|| ctx.content_rect()));
        for event in &mut input.events {
            match event {
                Event::PointerMoved(pos)
                | Event::Touch { pos, .. }
                | Event::MiddleClickPaste { pos, .. } => self.to_page(pos, sum),
                Event::PointerButton { pos, pressed, .. } => {
                    if *pressed {
                        self.held = Some(self.field_at(*pos, sum));
                    }
                    self.to_page(pos, sum);
                    if !*pressed {
                        self.held = None;
                    }
                }
                Event::PointerGone => self.held = None,
                Event::MouseMoved(delta) | Event::MouseWheel { delta, .. } => delta.x = -delta.x,
                Event::Key { key, .. } if !self.typing => {
                    *key = match *key {
                        Key::ArrowLeft => Key::ArrowRight,
                        Key::ArrowRight => Key::ArrowLeft,
                        other => other,
                    }
                }
                _ => {}
            }
        }
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut egui::FullOutput) {
        if !on() {
            return;
        }
        let sum = sum(ctx.content_rect());
        for clipped in &mut output.shapes {
            let clip = clipped.clip_rect;
            // A field paints its text inside its own box, one point wider.
            match self.fields.iter().find(|f| f.expand(1.5).contains_rect(clip)) {
                Some(f) => {
                    let shift = vec2(sum - f.left() - f.right(), 0.0);
                    clipped.clip_rect = clip.translate(shift);
                    clipped.shape.translate(shift);
                }
                None => {
                    clipped.clip_rect = turned(clip, sum);
                    turn(&mut clipped.shape, sum);
                }
            }
        }
        if let Some(ime) = &mut output.platform_output.ime {
            ime.rect = turned(ime.rect, sum);
            ime.cursor_rect = turned(ime.cursor_rect, sum);
        }
        if let Some(update) = &mut output.platform_output.accesskit_update {
            for (_, node) in &mut update.nodes {
                if let Some(b) = node.bounds() {
                    let sum = f64::from(sum);
                    node.set_bounds(accesskit::Rect { x0: sum - b.x1, x1: sum - b.x0, ..b });
                }
            }
        }
    }
}

fn sum(screen: Rect) -> f32 {
    screen.left() + screen.right()
}

fn turned(r: Rect, sum: f32) -> Rect {
    Rect::from_min_max(pos2(sum - r.right(), r.top()), pos2(sum - r.left(), r.bottom()))
}

fn turn(shape: &mut Shape, sum: f32) {
    let flip = |p: &mut Pos2| p.x = sum - p.x;
    match shape {
        Shape::Noop => {}
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|s| turn(s, sum)),
        Shape::Circle(c) => flip(&mut c.center),
        Shape::Ellipse(e) => {
            flip(&mut e.center);
            e.angle = -e.angle;
        }
        Shape::LineSegment { points, .. } => points.iter_mut().for_each(flip),
        Shape::Path(path) => {
            path.points.iter_mut().for_each(flip);
            path.points.reverse();
        }
        Shape::Band(band) => {
            band.points.iter_mut().for_each(|p| p.x = sum - p.x);
            band.points.reverse();
            band.angle = -band.angle;
        }
        Shape::Rect(r) => {
            r.rect = turned(r.rect, sum);
            r.angle = -r.angle;
            let c = r.corner_radius;
            r.corner_radius = CornerRadius { nw: c.ne, ne: c.nw, sw: c.se, se: c.sw };
        }
        Shape::Text(text) => turn_text(text, sum),
        Shape::Mesh(mesh) => Arc::make_mut(mesh)
            .vertices
            .iter_mut()
            .for_each(|v| flip(&mut v.pos)),
        Shape::QuadraticBezier(curve) => curve.points.iter_mut().for_each(flip),
        Shape::CubicBezier(curve) => curve.points.iter_mut().for_each(flip),
        Shape::Callback(callback) => callback.rect = turned(callback.rect, sum),
        Shape::Clear(rect) => *rect = turned(*rect, sum),
    }
}

fn turn_text(text: &mut TextShape, sum: f32) {
    text.pos.x = sum - text.pos.x;
    let galley = Arc::make_mut(&mut text.galley);
    // Whole pixels, or the letters blur.
    let scale = galley.pixels_per_point;
    let round = |x: f32| (x * scale).round() / scale;
    for placed in &mut galley.rows {
        let width = round(placed.row.size.x);
        placed.pos.x = -(placed.pos.x + width);
        turn_row(Arc::make_mut(&mut placed.row), width, round);
    }
    galley.rect = turned(galley.rect, 0.0);
    galley.mesh_bounds = galley
        .rows
        .iter()
        .map(|r| r.row.visuals.mesh_bounds.translate(r.pos.to_vec2()))
        .fold(Rect::NOTHING, Rect::union);
}

fn turn_row(row: &mut Row, width: f32, round: impl Fn(f32) -> f32) {
    let Row { glyphs, visuals, .. } = row;
    let (Some(first), Some(last)) = (glyphs.first(), glyphs.last()) else {
        return;
    };
    let vertices = &mut visuals.mesh.vertices;
    if !glyphs.iter().any(|g| is_rtl(g.chr)) {
        let shift = round(width - first.pos.x - last.max_x());
        vertices.iter_mut().for_each(|v| v.pos.x += shift);
    } else {
        let before: Vec<f32> = vertices.iter().map(|v| v.pos.x).collect();
        vertices.iter_mut().for_each(|v| v.pos.x = width - v.pos.x);
        for (from, to) in blocks(glyphs) {
            let block = &glyphs[from..to];
            if block.len() == 1 && "()[]{}<>«»‹›".contains(block[0].chr) {
                continue; // brackets do turn
            }
            // An accent can come first and sit inside its letter.
            let left = block.iter().map(|g| g.pos.x).fold(f32::INFINITY, f32::min);
            let right = glyphs.get(to).map_or_else(
                || block.iter().map(Glyph::max_x).fold(0.0, f32::max),
                |next| next.pos.x,
            );
            let shift = round(width - left - right);
            for glyph in block.iter().filter(|g| !g.uv_rect.is_nothing()) {
                let start = glyph.first_vertex as usize;
                for i in start..start + 4 {
                    vertices[i].pos.x = before[i] + shift;
                }
            }
        }
    }
    visuals.mesh_bounds = visuals.mesh.calc_bounds();
}

/// Glyphs that move together: a right-to-left word, a left-to-right stretch
/// with the spaces and signs inside it, or any other sign on its own.
fn blocks(glyphs: &[Glyph]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < glyphs.len() {
        let mut end = i + 1;
        if is_rtl(glyphs[i].chr) {
            while end < glyphs.len() && is_rtl(glyphs[end].chr) {
                end += 1;
            }
        } else if is_ltr(glyphs[i].chr) {
            for (j, glyph) in glyphs.iter().enumerate().skip(end) {
                if is_rtl(glyph.chr) {
                    break;
                }
                if is_ltr(glyph.chr) {
                    end = j + 1;
                }
            }
        }
        out.push((i, end));
        i = end;
    }
    out
}

fn is_rtl(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
}

fn is_ltr(c: char) -> bool {
    !is_rtl(c) && (c.is_alphanumeric() || c == '%')
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use eframe::egui::{FontData, FontFamily, FontId};

    /// Everything in one test: `ON` is shared by the whole process.
    #[test]
    fn a_window_turns_over_but_its_letters_do_not() {
        let mut fonts = super::super::theme::fonts();
        let arial = std::fs::read("C:\\Windows\\Fonts\\arial.ttf").unwrap();
        fonts.font_data.insert("arial".into(), Arc::new(FontData::from_owned(arial)));
        for names in fonts.families.values_mut() {
            names.push("arial".into());
        }
        let ctx = Context::default();
        ctx.set_fonts(fonts);
        ctx.add_plugin(Mirror::default());
        set(true);
        let input = |events| RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
            events,
            ..Default::default()
        };
        let place = Rect::from_min_size(pos2(10.0, 10.0), vec2(80.0, 30.0));
        let mut url = "https://a.b".to_owned();
        let mut clicked = false;
        let mut frame = |events| {
            ctx.run_ui(input(events), |ui| {
                let font = FontId::new(16.0, FontFamily::Proportional);
                let text = "שלום (Hello big) עולם 12%";
                ui.painter().text(
                    pos2(20.0, 60.0),
                    egui::Align2::LEFT_TOP,
                    text,
                    font,
                    egui::Color32::WHITE,
                );
                ui.painter().text(
                    pos2(20.0, 85.0),
                    egui::Align2::LEFT_TOP,
                    "اضغط مطوّلاً للتسجيل",
                    FontId::new(16.0, FontFamily::Proportional),
                    egui::Color32::WHITE,
                );
                clicked |= ui.put(place, egui::Button::new("ok")).clicked();
                let at = Rect::from_min_size(pos2(10.0, 120.0), vec2(200.0, 24.0));
                let edit = egui::TextEdit::singleline(&mut url).margin(Margin::ZERO);
                let response = ui.put(at, edit);
                field(&response, &url, Margin::ZERO);
            })
        };
        frame(vec![]);
        let press = |pressed| Event::PointerButton {
            pos: pos2(350.0, 25.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(vec![Event::PointerMoved(pos2(350.0, 25.0))]);
        frame(vec![press(true)]);
        let output = frame(vec![press(false)]);
        set(false);
        assert!(clicked, "the button answers where it is seen");

        // Where each letter ends up on screen.
        let letters = |start: &str| -> Vec<(char, f32)> {
            let text = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text().starts_with(start) => Some(t),
                    _ => None,
                })
                .expect("the text is painted");
            let row = &text.galley.rows[0];
            let x = |g: &Glyph| row.visuals.mesh.vertices[g.first_vertex as usize].pos.x;
            row.glyphs
                .iter()
                .filter(|g| !g.uv_rect.is_nothing())
                .map(|g| (g.chr, text.pos.x + row.pos.x + x(g)))
                .collect()
        };
        let line = letters("של");
        let x = |c: char| line.iter().find(|l| l.0 == c).unwrap().1;
        assert!(line.iter().all(|l| l.1 > 200.0 && l.1 < 382.0), "{line:?}");
        assert!(x('ש') > x('H'), "the first word is on the right: {line:?}");
        assert!(x('H') < x('o') && x('o') < x('b') && x('b') < x('g'), "{line:?}");
        assert!(x('H') > x('ע') && x('ע') > x('1'), "{line:?}");
        assert!(x('ש') > x('ל'), "Hebrew letters run leftwards: {line:?}");
        assert!(x('1') < x('2') && x('2') < x('%'), "{line:?}");
        // A word that ends in an accent keeps its distance from the next one.
        let row = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                Shape::Text(t) if t.galley.text().starts_with('ا') => Some(&t.galley.rows[0].row),
                _ => None,
            })
            .expect("the Arabic text is painted");
        let ink: Vec<(f32, f32)> = row
            .glyphs
            .split(|g| g.chr == ' ')
            .map(|word| {
                word.iter()
                    .filter(|g| !g.uv_rect.is_nothing())
                    .flat_map(|g| (0..4).map(move |i| g.first_vertex as usize + i))
                    .map(|i| row.visuals.mesh.vertices[i].pos.x)
                    .fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)))
            })
            .collect();
        assert_eq!(ink.len(), 3);
        let gaps = [ink[0].0 - ink[1].1, ink[1].0 - ink[2].1];
        assert!(gaps.iter().all(|g| (1.0..9.0).contains(g)), "{gaps:?} {ink:?}");
        let address = letters("https");
        assert!((address[0].1 - 190.0).abs() < 4.0, "the field moves whole: {address:?}");
        assert!(address.windows(2).all(|w| w[0].1 < w[1].1), "{address:?}");
    }
}
