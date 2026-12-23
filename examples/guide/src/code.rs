//! Rust code on a card: line numbers, colors, and a copy button.

use rust_glass::accessibility::Role;
use rust_glass::prelude::*;

/// Font size and line height of code, in points.
const SIZE: f32 = 13.0;
const LINE: f32 = 19.0;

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
        Self { text, lines, columns }
    }

    /// Shows the code as wide as the layout, with a scroll bar below lines
    /// that are longer.
    pub fn show(&self, ui: &mut Ui) {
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
        ui.in_rect("lines", text, |ui| {
            ScrollArea::horizontal().id("code").bar_inset(1.0).fade_sides(0.0, 24.0).show(ui, |ui| {
                let size = vec2(self.columns as f32 * advance + 24.0, height);
                let rect = ui.allocate_min(size, vec2(0.0, height));
                let top = area.min.y;
                for i in visible(ui.clip) {
                    for t in &self.lines[i] {
                        let x = rect.min.x + t.column as f32 * advance;
                        if x > ui.clip.max.x || t.text.trim().is_empty() {
                            continue;
                        }
                        let layout = ui.layout_text(&t.text, &style);
                        let color = t.kind.color(ui.surface);
                        ui.painter().text(vec2(x, top + i as f32 * LINE), &layout, color);
                    }
                }
            });
        });
        let id = ui.make_id("text");
        if let Some(node) = ui.access(id, Role::Label, area) {
            node.label("Code").value(&self.text);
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
