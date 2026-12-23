//! What is selected in a text of lines with characters of one width: by the
//! mouse in characters, words and lines, and with Shift and the arrow keys.

use rust_glass::input::{Input, Key, Modifiers};
use rust_glass::prelude::*;

/// Longest time between the second and the third press of a triple click, and
/// how far apart they may be.
const TRIPLE: f64 = 0.45;
const NEAR: f32 = 6.0;

/// What a drag selects by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Letter,
    Word,
    Line,
}

/// Where each line of a text starts, to get from a place to a byte and back.
#[derive(Debug)]
pub struct Lines(Vec<usize>);

impl Lines {
    pub fn new(text: &str) -> Self {
        Self(std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect())
    }

    /// The bytes of line `i`, without the line break.
    pub fn range(&self, text: &str, i: usize) -> (usize, usize) {
        let start = self.0[i];
        (start, text[start..].find('\n').map_or(text.len(), |n| start + n))
    }

    /// The byte at a line and column. Past the end of a line or the text it
    /// is the end.
    pub fn byte(&self, text: &str, line: usize, column: usize) -> usize {
        let (start, end) = self.range(text, line.min(self.0.len() - 1));
        text[start..end].char_indices().nth(column).map_or(end, |c| start + c.0)
    }

    /// The line and column of a byte.
    pub fn place(&self, text: &str, byte: usize) -> (usize, usize) {
        let line = self.0.partition_point(|&start| start <= byte) - 1;
        (line, text[self.0[line]..byte].chars().count())
    }
}

/// A selection. It covers what was pressed first and where the pointer is
/// now, so a drag by words keeps the first word in both directions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Selection {
    from: (usize, usize),
    to: (usize, usize),
    unit: Unit,
    /// When and where the last double click was.
    double: Option<(f64, Vec2)>,
}

/// The word, the spaces or the sign at `byte`.
fn word(text: &str, byte: usize) -> (usize, usize) {
    let kind = |c: char| match c {
        '\n' => 0,
        c if c.is_whitespace() => 1,
        c if c.is_alphanumeric() || c == '_' => 2,
        _ => 3,
    };
    let Some(c) = text[byte..].chars().next().filter(|c| *c != '\n') else {
        // The end of a line selects its last word.
        return match text[..byte].chars().next_back() {
            Some(c) if c != '\n' => word(text, byte - c.len_utf8()),
            _ => (byte, byte),
        };
    };
    if kind(c) == 3 {
        return (byte, byte + c.len_utf8());
    }
    let same = |o: &char| kind(*o) == kind(c);
    let before: usize = text[..byte].chars().rev().take_while(same).map(char::len_utf8).sum();
    let after: usize = text[byte..].chars().take_while(same).map(char::len_utf8).sum();
    (byte - before, byte + after)
}

impl Selection {
    pub fn all(text: &str) -> Self {
        Self { from: (0, 0), to: (text.len(), text.len()), ..Default::default() }
    }

    pub fn range(&self) -> std::ops::Range<usize> {
        self.from.0.min(self.to.0)..self.from.1.max(self.to.1)
    }

    pub fn is_empty(&self) -> bool {
        self.range().is_empty()
    }

    /// The end that moves with Shift and the arrow keys.
    pub fn head(&self) -> usize {
        if self.to.0 < self.from.0 { self.to.0 } else { self.to.1 }
    }

    /// What `unit` covers at a place given in lines and columns.
    fn covered(unit: Unit, text: &str, lines: &Lines, at: Vec2) -> (usize, usize) {
        let line = (at.y.max(0.0) as usize).min(lines.0.len() - 1);
        match unit {
            // Between two letters: the closer gap.
            Unit::Letter => {
                let byte = lines.byte(text, line, at.x.max(0.0).round() as usize);
                (byte, byte)
            }
            Unit::Word => word(text, lines.byte(text, line, at.x.max(0.0) as usize)),
            Unit::Line => {
                let (start, end) = lines.range(text, line);
                (start, (end + 1).min(text.len()))
            }
        }
    }

    /// The button went down at `at`. Two presses select by words, three by
    /// lines, and one with Shift moves the end of the selection.
    pub fn press(&mut self, text: &str, lines: &Lines, at: Vec2, input: &Input, now: f64) {
        let p = input.press_origin;
        let triple = self.double.is_some_and(|(t, o)| now - t < TRIPLE && (p - o).length() < NEAR);
        self.unit = match () {
            _ if input.double_clicked => Unit::Word,
            _ if triple => Unit::Line,
            _ => Unit::Letter,
        };
        self.double = input.double_clicked.then_some((now, p));
        let covered = Self::covered(self.unit, text, lines, at);
        if !(input.modifiers.shift && self.unit == Unit::Letter) {
            self.from = covered;
        }
        self.to = covered;
    }

    /// Selects the word at `at`.
    pub fn word_at(&mut self, text: &str, lines: &Lines, at: Vec2) {
        self.from = Self::covered(Unit::Word, text, lines, at);
        self.to = self.from;
    }

    /// A finger went down once. What it does shows when it goes up.
    pub fn touch(&mut self) {
        self.double = None;
    }

    /// Whether the last press was the second of a double click.
    pub fn doubled(&self) -> bool {
        self.double.is_some()
    }

    /// The pointer is at `at` with the button down.
    pub fn drag(&mut self, text: &str, lines: &Lines, at: Vec2) {
        self.to = Self::covered(self.unit, text, lines, at);
    }

    /// Shift and an arrow key, Home or End. Returns `false` for other keys.
    pub fn key(&mut self, text: &str, lines: &Lines, key: Key, held: Modifiers) -> bool {
        if !held.shift {
            return false;
        }
        let head = self.head();
        let (line, column) = lines.place(text, head);
        let to = match key {
            Key::Left => {
                let c = text[..head].chars().next_back().map_or(0, char::len_utf8);
                if held.ctrl && c > 0 { word(text, head - c).0.min(head - c) } else { head - c }
            }
            Key::Right => {
                let c = text[head..].chars().next().map_or(0, char::len_utf8);
                if held.ctrl && c > 0 { word(text, head).1.max(head + c) } else { head + c }
            }
            Key::Up if line == 0 => 0,
            Key::Up => lines.byte(text, line - 1, column),
            Key::Down if line + 1 == lines.0.len() => text.len(),
            Key::Down => lines.byte(text, line + 1, column),
            Key::Home if held.ctrl => 0,
            Key::End if held.ctrl => text.len(),
            Key::Home => lines.range(text, line).0,
            Key::End => lines.range(text, line).1,
            _ => return false,
        };
        // The end that stays is the one across from the head.
        let stays = if self.to.0 < self.from.0 { self.from.1 } else { self.from.0 };
        (self.from, self.to) = ((stays, stays), (to, to));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "let é_1 = a.b();\n\n    end";

    fn picked(s: &Selection) -> &'static str {
        &TEXT[s.range()]
    }

    fn input(double: bool, shift: bool) -> Input {
        let mut input = Input::new();
        input.double_clicked = double;
        input.modifiers.shift = shift;
        input
    }

    #[test]
    fn places_and_bytes_match() {
        let lines = Lines::new(TEXT);
        assert_eq!(lines.byte(TEXT, 0, 5), 6);
        assert_eq!(lines.place(TEXT, 6), (0, 5));
        // Past the end of a line, an empty line, and past the text.
        assert_eq!(lines.place(TEXT, lines.byte(TEXT, 0, 99)), (0, 16));
        assert_eq!(lines.place(TEXT, lines.byte(TEXT, 1, 3)), (1, 0));
        assert_eq!(lines.byte(TEXT, 9, 99), TEXT.len());
        assert_eq!(Lines::new("").byte("", 0, 0), 0);
    }

    #[test]
    fn a_drag_selects_letters_words_and_lines() {
        let lines = Lines::new(TEXT);
        let mut s = Selection::default();
        s.press(TEXT, &lines, vec2(4.4, 0.5), &input(false, false), 0.0);
        assert!(s.is_empty());
        s.drag(TEXT, &lines, vec2(6.6, 0.5));
        assert_eq!(picked(&s), "é_1");
        // Back over the start.
        s.drag(TEXT, &lines, vec2(-9.0, -9.0));
        assert_eq!(picked(&s), "let ");

        s.press(TEXT, &lines, vec2(5.5, 0.5), &input(true, false), 1.0);
        assert_eq!(picked(&s), "é_1");
        s.drag(TEXT, &lines, vec2(1.0, 0.5));
        assert_eq!(picked(&s), "let é_1");
        s.drag(TEXT, &lines, vec2(8.0, 0.5));
        assert_eq!(picked(&s), "é_1 =");

        s.press(TEXT, &lines, vec2(5.5, 0.5), &input(false, false), 1.2);
        assert_eq!(picked(&s), "let é_1 = a.b();\n");
        s.drag(TEXT, &lines, vec2(0.0, 2.5));
        assert_eq!(picked(&s), TEXT);
        // Later it is a single click again.
        s.press(TEXT, &lines, vec2(8.2, 0.5), &input(false, false), 3.0);
        assert!(s.is_empty());
        s.press(TEXT, &lines, vec2(99.0, 0.5), &input(false, true), 4.0);
        assert_eq!(picked(&s), "= a.b();");
    }

    #[test]
    fn shift_and_the_arrows_move_one_end() {
        let lines = Lines::new(TEXT);
        let shift = Modifiers { shift: true, ..Default::default() };
        let word = Modifiers { ctrl: true, ..shift };
        let mut s = Selection::default();
        s.press(TEXT, &lines, vec2(4.0, 0.5), &input(false, false), 0.0);
        assert!(!s.key(TEXT, &lines, Key::Right, Modifiers::default()));
        for (key, held, want) in [
            (Key::Right, shift, "é"),
            (Key::Right, word, "é_1"),
            (Key::End, shift, "é_1 = a.b();"),
            (Key::Down, shift, "é_1 = a.b();\n"),
            (Key::Up, shift, "let "),
            (Key::Right, shift, "et "),
            (Key::Down, word, "é_1 = a.b();\n"),
            (Key::End, word, "é_1 = a.b();\n\n    end"),
            (Key::Home, word, "let "),
            (Key::Left, shift, "let "),
        ] {
            assert!(s.key(TEXT, &lines, key, held));
            assert_eq!(picked(&s), want, "{key:?}");
        }
        assert_eq!(&TEXT[Selection::all(TEXT).range()], TEXT);
    }
}
