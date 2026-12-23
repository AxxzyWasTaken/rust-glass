//! Rust code on a card: line numbers, colors, and text that can be selected.

use rust_glass::accessibility::Role;
use rust_glass::context::Cursor;
use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::{scroll_offset, set_scroll_offset};

use crate::select::{Lines, Selection};

/// Font size and line height of code, in points.
const SIZE: f32 = 13.0;
const LINE: f32 = 19.0;
/// How fast a drag beyond the edge scrolls, per second and point beyond it.
const PULL: f32 = 9.0;

/// What a piece of code is, for its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    Keyword,
    Type,
    Text,
    Number,
    Comment,
}

impl Kind {
    fn color(self, surface: Surface) -> Color {
        let dark = surface.darkness() > 0.5;
        let pick = |on_dark, on_light| Color::hex(if dark { on_dark } else { on_light });
        match self {
            Kind::Plain => surface.text_color(),
            Kind::Keyword => pick(0xFF7AB2, 0xAD1F72),
            Kind::Type => pick(0x6BDFFF, 0x0B5E78),
            Kind::Text => pick(0xFF8170, 0xC01B12),
            Kind::Number => pick(0xD9C97C, 0x2A28C8),
            Kind::Comment => surface.secondary_color(),
        }
    }
}

const KEYWORDS: [&str; 36] = [
    "as", "break", "const", "continue", "crate", "dyn", "else", "enum", "false", "fn", "for", "if", "impl",
    "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static",
    "struct", "super", "trait", "true", "type", "union", "unsafe", "use", "where", "while",
];

/// A piece of one line.
#[derive(Debug)]
struct Token {
    kind: Kind,
    /// Column of the first character.
    column: usize,
    text: String,
}

/// Code split into colored pieces once, so a frame only paints.
pub struct Code {
    pub text: String,
    lines: Vec<Vec<Token>>,
    starts: Lines,
    /// Characters of the longest line.
    columns: usize,
}

impl Code {
    pub fn new(text: String) -> Self {
        let mut lines = vec![Vec::new()];
        for (kind, piece) in tokens(&text) {
            for (i, part) in piece.split('\n').enumerate() {
                if i > 0 {
                    lines.push(Vec::new());
                }
                let line: &mut Vec<Token> = lines.last_mut().unwrap();
                let column = line.last().map_or(0, |t| t.column + t.text.chars().count());
                if !part.is_empty() {
                    line.push(Token { kind, column, text: part.to_string() });
                }
            }
        }
        while lines.last().is_some_and(Vec::is_empty) {
            lines.pop();
        }
        let columns = text.lines().map(|l| l.chars().count()).max().unwrap_or(0);
        let starts = Lines::new(&text);
        Self { text, lines, starts, columns }
    }

    /// Shows the code as wide as the layout, with a scroll bar below lines
    /// that are longer. The text can be selected and copied. Returns how far
    /// the page has to scroll to show where a selection goes.
    pub fn show(&self, ui: &mut Ui) -> f32 {
        let style = TextStyle::new(SIZE).mono();
        // Every character of a monospaced font has the same width.
        let advance = ui.layout_text("0000000000", &style).size.x / 10.0;
        let digits = self.lines.len().to_string().len().max(2);
        let gutter = digits as f32 * advance + 18.0;
        let height = self.lines.len() as f32 * LINE;
        let width = ui.available_width();
        let area = ui.allocate_min(vec2(width, height + 14.0), vec2(120.0, height + 14.0));
        let faint = ui.surface.tertiary_color();
        let visible = |clip: Rect| {
            let first = ((clip.min.y - area.min.y) / LINE).floor().max(0.0) as usize;
            let last = ((clip.max.y - area.min.y) / LINE).ceil().max(0.0) as usize;
            first.min(self.lines.len())..last.min(self.lines.len())
        };
        for i in visible(ui.clip) {
            let number = ui.layout_text(&(i + 1).to_string(), &style);
            let at = vec2(area.min.x + gutter - 18.0 - number.size.x, area.min.y + i as f32 * LINE);
            ui.painter().text(at, &number, faint);
        }
        let text = Rect { min: area.min + vec2(gutter, 0.0), max: area.max };
        // Other code starts with nothing selected.
        let id = ui.make_id(("text", &self.text));
        let page = ui.clip;
        let mut pull = Vec2::ZERO;
        ui.in_rect("lines", text, |ui| {
            ScrollArea::horizontal().id("code").bar_inset(1.0).fade_sides(0.0, 24.0).show(ui, |ui| {
                let size = vec2(self.columns as f32 * advance + 24.0, height);
                let rect = ui.allocate_min(size, vec2(0.0, height));
                let whole = Rect { min: rect.min, max: vec2(rect.max.x.max(text.max.x), rect.max.y) };
                let selection = self.select(ui, id, whole, advance, page, &mut pull);
                let (accent, picked) = (ui.ctx.theme.accent, selection.range());
                for i in visible(ui.clip) {
                    let y = area.min.y + i as f32 * LINE;
                    let (start, end) = self.starts.range(&self.text, i);
                    if picked.start <= end && picked.end > start {
                        let column = |byte| self.starts.place(&self.text, byte).1 as f32 * advance;
                        // A line break shows as half a letter.
                        let after = if picked.end > end { advance * 0.5 } else { 0.0 };
                        let (from, to) =
                            (column(picked.start.max(start)), column(picked.end.min(end)) + after);
                        let line =
                            Rect { min: vec2(rect.min.x + from, y), max: vec2(rect.min.x + to, y + LINE) };
                        ui.painter().fill(line, 3.0, accent.alpha(0.30));
                    }
                    for t in &self.lines[i] {
                        let x = rect.min.x + t.column as f32 * advance;
                        if x > ui.clip.max.x || t.text.trim().is_empty() {
                            continue;
                        }
                        let layout = ui.layout_text(&t.text, &style);
                        let color = t.kind.color(ui.surface);
                        ui.painter().text(vec2(x, y), &layout, color);
                    }
                }
            });
            if pull.x != 0.0 {
                let most = (self.columns as f32 * advance + 24.0 - text.width()).max(0.0);
                let at = (scroll_offset(ui, "code").x + pull.x).clamp(0.0, most);
                set_scroll_offset(ui, "code", vec2(at, 0.0));
                ui.ctx.request_repaint();
            }
        });
        if let Some(node) = ui.access(id, Role::Label, area) {
            node.label("Code").value(&self.text);
        }
        ui.focusable(id);
        ui.focus_ring(id, area.expand(2.0), 8.0);
        pull.y
    }

    /// Follows the pointer and the keys, and returns what is selected. `rect`
    /// is where the text is and `page` what is visible of the page around it.
    fn select(
        &self,
        ui: &mut Ui,
        id: Id,
        rect: Rect,
        advance: f32,
        page: Rect,
        pull: &mut Vec2,
    ) -> Selection {
        let mut selection: Selection = ui.ctx.get(id);
        let r = ui.interact(id, rect, Sense::Click);
        let menu = id.with("ctx");
        let (text, lines) = (&self.text, &self.starts);
        // A finger scrolls. It selects a word with two taps, and opens the
        // menu when it rests.
        let touch = ui.ctx.input.touch || ui.ctx.theme.idiom == Idiom::Touch;
        if r.hovered {
            ui.ctx.cursor = Cursor::Text;
        }
        if !r.focused && !r.pressed && !popup_shown(ui.ctx, menu) {
            selection = Selection::default();
        }
        let view = ui.clip.intersect(page);
        if let Some(p) = r.pointer {
            let at = vec2((p.x - rect.min.x) / advance, (p.y - rect.min.y) / LINE);
            if r.pressed {
                ui.ctx.set_focus(Some(id));
                if !touch || r.double_clicked {
                    selection.press(text, lines, at, &ui.ctx.input, ui.ctx.time);
                } else {
                    selection.touch();
                }
            } else if r.held && !touch {
                selection.drag(text, lines, at);
                // Past an edge the text comes to the pointer.
                let beyond = p - p.max(view.min).min(view.max);
                *pull = beyond * PULL * ui.ctx.dt.min(0.05);
                if beyond != Vec2::ZERO {
                    ui.ctx.request_repaint();
                }
            } else if r.clicked && touch && !selection.doubled() {
                selection = Selection::default();
            }
            if r.secondary_clicked {
                ui.ctx.set_focus(Some(id));
                if selection.is_empty() {
                    selection.word_at(text, lines, at);
                }
            }
        }
        if r.focused {
            self.keys(ui, &mut selection, rect, advance, view, pull);
        }
        let mut chosen = false;
        context_menu(ui.ctx, &r, 200.0, |ui| {
            if ui.add(MenuItem::new("Copy").icon(Icon::Copy).shortcut("Ctrl+C")).clicked() {
                ui.ctx.copy_text(&text[selection.range()]);
                chosen = true;
            }
            if ui.add(MenuItem::new("Select All").shortcut("Ctrl+A")).clicked() {
                selection = Selection::all(text);
                chosen = true;
            }
        });
        if chosen {
            ui.ctx.set_popup(menu, false);
            ui.ctx.set_focus(Some(id));
        }
        // Only as far as there is text to show.
        pull.y = pull.y.clamp((rect.min.y - page.min.y).min(0.0), (rect.max.y - page.max.y).max(0.0));
        ui.ctx.set(id, selection);
        selection
    }

    /// Ctrl+C, Ctrl+A, Escape, and Shift with the arrow keys.
    fn keys(
        &self,
        ui: &mut Ui,
        selection: &mut Selection,
        rect: Rect,
        advance: f32,
        view: Rect,
        pull: &mut Vec2,
    ) {
        for (key, held) in ui.ctx.input.keys.clone() {
            match key {
                Key::Char('c') if held.command && !selection.is_empty() => {
                    ui.ctx.copy_text(&self.text[selection.range()]);
                }
                Key::Char('a') if held.command => *selection = Selection::all(&self.text),
                Key::Escape if !selection.is_empty() => {
                    ui.ctx.input.take_key(Key::Escape);
                    *selection = Selection::default();
                }
                _ if selection.key(&self.text, &self.starts, key, held) => {
                    // Keep the end that moves in view.
                    let (line, column) = self.starts.place(&self.text, selection.head());
                    let at = rect.min + vec2(column as f32 * advance, line as f32 * LINE);
                    let (low, high) = (view.min + vec2(12.0, 12.0), view.max - vec2(36.0, LINE + 24.0));
                    *pull = at - at.max(low).min(high.max(low));
                }
                _ => {}
            }
        }
    }
}

/// Splits Rust source into pieces. Together they are the whole source.
fn tokens(source: &str) -> Vec<(Kind, String)> {
    let chars: Vec<char> = source.chars().collect();
    let mut out: Vec<(Kind, String)> = Vec::new();
    let mut push = |kind: Kind, text: String| match out.last_mut() {
        Some(last) if last.0 == kind => last.1 += &text,
        _ => out.push((kind, text)),
    };
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let kind = if c == '/' && next == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            Kind::Comment
        } else if c == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                i += if chars[i] == '\\' { 2 } else { 1 };
            }
            i = (i + 1).min(chars.len());
            Kind::Text
        } else if c == '\'' && (next == '\\' || chars.get(i + 2) == Some(&'\'')) {
            // A character. A lifetime has no closing quote.
            i += if next == '\\' { 3 } else { 2 };
            while i < chars.len() && chars[i] != '\'' {
                i += 1;
            }
            i = (i + 1).min(chars.len());
            Kind::Text
        } else if c.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_alphanumeric()
                    || chars[i] == '_'
                    // A point goes on with the number, two are a range.
                    || (chars[i] == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
            Kind::Number
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if KEYWORDS.contains(&word.as_str()) {
                Kind::Keyword
            } else if c.is_uppercase() || PRIMITIVES.contains(&word.as_str()) {
                Kind::Type
            } else {
                Kind::Plain
            }
        } else {
            i += 1;
            Kind::Plain
        };
        push(kind, chars[start..i].iter().collect());
    }
    out
}

const PRIMITIVES: [&str; 10] = ["bool", "char", "f32", "f64", "i32", "str", "u8", "u32", "u64", "usize"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_split_by_what_it_is() {
        let source = "let x: f32 = 1.5; // half\nfor c in 0..10 { ui.label(\"a \\\" b\"); }";
        let pieces = tokens(source);
        assert_eq!(pieces.iter().map(|p| p.1.as_str()).collect::<String>(), source);
        for (kind, text) in [
            (Kind::Keyword, "let"),
            (Kind::Type, "f32"),
            (Kind::Number, "1.5"),
            (Kind::Comment, "// half"),
            (Kind::Number, "0"),
            (Kind::Number, "10"),
            (Kind::Text, "\"a \\\" b\""),
        ] {
            assert!(pieces.iter().any(|p| p.0 == kind && p.1 == text), "{text} in {pieces:?}");
        }
    }

    #[test]
    fn a_lifetime_is_no_character() {
        let pieces = tokens("fn f(a: &'static str) -> char { 'x' }");
        assert!(pieces.iter().any(|p| p.0 == Kind::Text && p.1 == "'x'"));
        assert!(!pieces.iter().any(|p| p.0 == Kind::Text && p.1.contains("static")));
        // Source that ends in the middle of something is kept as it is.
        for cut in ["\"open", "'\\", "'", "/", "1."] {
            assert_eq!(tokens(cut).iter().map(|p| p.1.as_str()).collect::<String>(), cut);
        }
    }

    #[test]
    fn every_line_keeps_its_place() {
        let code = Code::new("fn a() {\n\n    b(1);\n}\n".into());
        assert_eq!(code.lines.len(), 4);
        assert!(code.lines[1].is_empty());
        assert_eq!(code.columns, 9);
        let number = code.lines[2].iter().find(|t| t.kind == Kind::Number).unwrap();
        assert_eq!((number.column, number.text.as_str()), (6, "1"));
    }
}
