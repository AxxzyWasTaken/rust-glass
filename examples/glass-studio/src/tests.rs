//! Drives the app with scripted input. No GPU needed.

use rust_glass::context::HostCommand;
use rust_glass::input::{Event, Key, Modifiers};
use rust_glass::prelude::*;

use crate::{GlassStudio, Place};

struct Rig {
    ctx: Context,
    app: GlassStudio,
    size: Vec2,
    time: f64,
}

impl Rig {
    fn new(size: Vec2) -> Self {
        let mut rig = Self { ctx: Context::new(), app: GlassStudio::new(), size, time: 0.0 };
        rig.app.setup(&mut rig.ctx);
        rig.idle(4);
        rig
    }

    fn frame(&mut self, events: &[Event]) {
        self.time += 1.0 / 30.0;
        let mut events = events;
        for _ in 0..4 {
            self.ctx.begin_frame(self.size, 1.0, self.time, events);
            self.app.update(&mut self.ctx, &FrameInfo::default());
            self.ctx.end_frame();
            events = &[];
            if !self.ctx.wants_relayout() {
                break;
            }
        }
    }

    fn idle(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame(&[]);
        }
    }

    fn key(&mut self, key: Key) {
        self.frame(&[Event::Key(key)]);
        self.idle(1);
    }

    fn click(&mut self, at: Vec2) {
        self.frame(&[Event::PointerMoved(at)]);
        self.frame(&[Event::PointerDown]);
        self.frame(&[Event::PointerUp]);
        self.idle(1);
    }

    fn mark(&self, name: &str) -> Rect {
        self.app.marks.rect(name)
    }

    fn opened(&self) -> Option<&'static str> {
        self.app.open.as_ref().map(|o| self.app.entries[o.entry].name)
    }
}

const WIDE: Vec2 = vec2(1180.0, 800.0);
const PHONE: Vec2 = vec2(380.0, 620.0);

#[test]
fn a_tile_opens_its_component_and_back_returns_to_the_same_place() {
    for size in [WIDE, PHONE] {
        let mut rig = Rig::new(size);
        let over = vec2(size.x - 100.0, 400.0);
        rig.frame(&[Event::PointerMoved(over)]);
        rig.frame(&[Event::Scroll(vec2(0.0, -500.0))]);
        rig.idle(60);
        let inside = |r: Rect| r.min.y > 60.0 && r.max.y < size.y - 100.0;
        let name = rig.app.entries.iter().map(|e| e.name).find(|n| inside(rig.mark(n))).unwrap();
        let before = rig.mark(name);
        rig.click(before.center());
        assert_eq!(rig.opened(), Some(name));
        rig.idle(40);
        rig.key(Key::Escape);
        assert_eq!(rig.opened(), None);
        rig.idle(40);
        assert_eq!(rig.mark(name), before, "the table is where it was");
        // The button does the same.
        rig.click(before.center());
        rig.idle(40);
        rig.click(rig.mark("back").center());
        assert_eq!(rig.opened(), None);
        rig.idle(40);
        assert_eq!(rig.mark(name), before);
    }
}

#[test]
fn the_keyboard_reaches_every_tile() {
    let mut rig = Rig::new(WIDE);
    let find = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
    rig.frame(&[Event::Modifiers(find), Event::Key(Key::Char('f'))]);
    rig.frame(&[Event::Modifiers(Modifiers::default())]);
    // From the search field to the first tile, then through all of them.
    rig.key(Key::Tab);
    let count = rig.app.entries.len();
    for _ in 1..count {
        rig.key(Key::Right);
    }
    rig.idle(30);
    rig.key(Key::Enter);
    assert_eq!(rig.opened(), Some(rig.app.entries[count - 1].name));
    rig.idle(30);
    rig.key(Key::Escape);
    rig.idle(30);

    // Up and down keep the column.
    rig.app.go_to(Place::Components(None));
    rig.frame(&[Event::Modifiers(find), Event::Key(Key::Char('f'))]);
    rig.frame(&[Event::Modifiers(Modifiers::default())]);
    rig.key(Key::Tab);
    rig.key(Key::Right);
    rig.key(Key::Down);
    rig.key(Key::Enter);
    let below = rig.opened().unwrap();
    rig.key(Key::Escape);
    rig.idle(30);
    let (first, second) = (rig.mark(rig.app.entries[1].name), rig.mark(below));
    assert!((first.min.x - second.min.x).abs() < 1.0 && second.min.y > first.max.y, "{below}");
}

#[test]
fn a_search_narrows_the_table() {
    let mut rig = Rig::new(WIDE);
    rig.click(rig.mark("search").center());
    rig.frame(&[Event::Text("wheel".into())]);
    rig.idle(10);
    rig.click(rig.mark("Wheel picker").center());
    assert_eq!(rig.opened(), Some("Wheel picker"));
}

#[test]
fn the_neighbors_go_around() {
    let mut rig = Rig::new(WIDE);
    rig.app.open(0, None);
    rig.idle(20);
    let buttons = rig.mark("neighbors");
    rig.click(buttons.min + vec2(20.0, 18.0));
    assert_eq!(rig.opened(), Some(rig.app.entries.last().unwrap().name));
    rig.idle(20);
    let buttons = rig.mark("neighbors");
    rig.click(vec2(buttons.max.x - 20.0, buttons.center().y));
    assert_eq!(rig.opened(), Some(rig.app.entries[0].name));
}

#[test]
fn escape_leaves_a_text_field_before_the_page() {
    let mut rig = Rig::new(WIDE);
    let entry = rig.app.entries.iter().position(|e| e.name == "Search field").unwrap();
    rig.app.open(entry, None);
    rig.idle(30);
    let stage = rig.mark("stage");
    rig.click(vec2(stage.center().x, stage.min.y + 58.0));
    rig.frame(&[Event::Text("x".into())]);
    rig.idle(2);
    assert!(rig.ctx.ime_area.is_some(), "the field has the keyboard");
    rig.key(Key::Escape);
    assert_eq!(rig.opened(), Some("Search field"));
    rig.key(Key::Escape);
    assert_eq!(rig.opened(), None);
}

#[test]
fn the_stage_is_as_high_as_its_component_needs() {
    for size in [WIDE, PHONE] {
        let mut rig = Rig::new(size);
        let mut height = |name: &str| {
            let entry = rig.app.entries.iter().position(|e| e.name == name).unwrap();
            rig.app.open(entry, None);
            rig.idle(30);
            rig.mark("stage").height()
        };
        let (button, settings, calendar) = (height("Button"), height("Settings row"), height("Date picker"));
        assert!(button < 160.0 && settings > button + 60.0 && calendar > settings + 60.0, "{size:?}");
    }
    // Another example moves the page to its height without a jump.
    let mut rig = Rig::new(WIDE);
    let entry = rig.app.entries.iter().position(|e| e.name == "Text").unwrap();
    rig.app.open(entry, None);
    rig.idle(30);
    let first = rig.mark("stage").height();
    let examples = rig.mark("examples");
    rig.click(vec2(examples.max.x - 20.0, examples.center().y));
    let mut before = rig.mark("stage").height();
    assert!(before > first - 40.0, "{before} after {first}");
    for _ in 0..40 {
        rig.idle(1);
        let now = rig.mark("stage").height();
        assert!(now <= before + 0.5 && before - now < 40.0, "{now} after {before}");
        before = now;
    }
    assert!(before < first - 40.0, "{before} after {first}");
}

#[test]
fn the_row_of_the_title_ends_in_the_page() {
    for width in [380.0, 720.0, 900.0, 1000.0, 1100.0, 1180.0, 1500.0] {
        let mut rig = Rig::new(vec2(width, 800.0));
        for entry in 0..rig.app.entries.len() {
            rig.app.open(entry, None);
            rig.idle(4);
            let (row, stage) = (rig.mark("neighbors"), rig.mark("stage"));
            let name = rig.app.entries[entry].name;
            assert!(row.max.x <= stage.max.x + 0.5, "{name} at {width}: {row:?} past {stage:?}");
        }
    }
}

/// The component `name` with the code at `x`, `y` in letters and lines.
fn code(name: &str, size: Vec2) -> (Rig, impl Fn(&Rig, f32, f32) -> Vec2) {
    let mut rig = Rig::new(size);
    let entry = rig.app.entries.iter().position(|e| e.name == name).unwrap();
    rig.app.open(entry, None);
    rig.idle(40);
    let style = TextStyle::new(13.0).mono();
    let advance = rig.ctx.text.layout("0000000000", &style).size.x / 10.0;
    let at = move |rig: &Rig, x: f32, y: f32| {
        rig.mark("code").min + vec2(2.0 * advance + 18.0 + x * advance, y * 19.0)
    };
    (rig, at)
}

impl Rig {
    fn copied(&mut self) -> Option<String> {
        let command = Modifiers { ctrl: true, command: true, ..Modifiers::default() };
        self.ctx.host_commands.clear();
        self.frame(&[Event::Modifiers(command), Event::Key(Key::Char('c'))]);
        let copied = self.ctx.host_commands.iter().find_map(|c| match c {
            HostCommand::Copy(text) => Some(text.clone()),
            _ => None,
        });
        self.frame(&[Event::Modifiers(Modifiers::default())]);
        copied
    }

    fn drag(&mut self, from: Vec2, to: Vec2, frames: usize) {
        self.frame(&[Event::PointerMoved(from)]);
        self.frame(&[Event::PointerDown]);
        self.frame(&[Event::PointerMoved(to)]);
        self.idle(frames);
        self.frame(&[Event::PointerUp]);
    }
}

#[test]
fn part_of_the_code_can_be_copied() {
    let (mut rig, at) = code("Slider", WIDE);
    let text = rig.app.open.as_ref().unwrap().code().to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "use rust_glass::prelude::*;");
    assert_eq!(rig.copied(), None);
    // From the middle of the first line into the third.
    let (from, to) = (at(&rig, 4.1, 0.5), at(&rig, 9.1, 2.5));
    rig.drag(from, to, 1);
    assert_eq!(rig.copied(), Some(format!("{}\n\n{}", &lines[0][4..], &lines[2][..9])));
    // A double click takes a word. A click elsewhere takes the selection back.
    let word = at(&rig, 8.0, 0.5);
    rig.idle(30);
    rig.click(word);
    rig.click(word);
    assert_eq!(rig.copied().as_deref(), Some("rust_glass"));
    rig.idle(30);
    rig.click(rig.mark("stage").min + vec2(10.0, 10.0));
    assert_eq!(rig.copied(), None);
    // Escape takes the selection back before it leaves the page.
    rig.drag(from, to, 1);
    rig.key(Key::Escape);
    assert_eq!((rig.copied(), rig.opened()), (None, Some("Slider")));
    rig.key(Key::Escape);
    assert_eq!(rig.opened(), None);
}

#[test]
fn a_drag_past_the_edge_scrolls_the_page() {
    let (mut rig, at) = code("Menu button", vec2(1180.0, 660.0));
    let lines = rig.app.open.as_ref().unwrap().code().lines().count() as f32;
    let before = rig.mark("code").min.y;
    // Inside the first letter: on the edge of the text, rounding decides
    // whether the press hits it, and that depends on the font.
    let from = at(&rig, 0.2, 0.5);
    rig.drag(from, vec2(from.x + 300.0, 700.0), 90);
    assert!(rig.mark("code").min.y < before - 40.0, "it scrolled");
    let copied = rig.copied().unwrap();
    assert!(copied.lines().count() as f32 > lines - 2.0, "{copied}");
}

#[test]
fn a_finger_scrolls_the_code_and_selects_with_two_taps() {
    let (mut rig, at) = code("Slider", WIDE);
    let before = rig.mark("code").min.y;
    let from = at(&rig, 8.0, 3.5);
    let tap = |rig: &mut Rig, p: Vec2| {
        rig.frame(&[Event::PointerMoved(p)]);
        rig.frame(&[Event::TouchDown]);
        rig.frame(&[Event::PointerUp]);
    };
    rig.frame(&[Event::PointerMoved(from)]);
    rig.frame(&[Event::TouchDown]);
    for i in 1..8 {
        rig.frame(&[Event::PointerMoved(from - vec2(0.0, i as f32 * 5.0))]);
    }
    rig.frame(&[Event::PointerUp]);
    rig.idle(60);
    assert!(rig.mark("code").min.y < before - 15.0, "it scrolled");
    assert_eq!(rig.copied(), None);
    let word = at(&rig, 9.0, 3.5);
    tap(&mut rig, word);
    tap(&mut rig, word);
    rig.idle(2);
    assert_eq!(rig.copied().as_deref(), Some("slider"));
    rig.idle(30);
    tap(&mut rig, word);
    rig.idle(2);
    assert_eq!(rig.copied(), None);
}

/// Clicks all over the stage of every example, as light and dark, desktop
/// and touch, enabled and disabled.
#[test]
fn every_example_takes_any_click() {
    let mut rig = Rig::new(WIDE);
    for entry in 0..rig.app.entries.len() {
        for example in 0..rig.app.entries[entry].examples.len() {
            for mode in 0..3 {
                rig.app.open(entry, None);
                let app = &mut rig.app;
                let open = app.open.as_mut().unwrap();
                open.show_example(example, &app.entries[entry], &app.assets);
                open.dark = Some(mode == 1);
                open.touch = Some(mode == 1);
                open.enabled = mode != 2;
                rig.idle(8);
                let stage = rig.mark("stage");
                for i in 0..12 {
                    let part = vec2((i as f32 * 0.37 + 0.5) % 1.0, (i as f32 * 0.23 + 0.5) % 1.0);
                    // From near the middle outwards.
                    let near = 0.3 + 0.05 * i as f32;
                    let size = stage.size() * near;
                    let at = stage.center() + vec2((part.x - 0.5) * size.x, (part.y - 0.5) * size.y);
                    rig.click(at);
                    rig.frame(&[Event::Text("a".into())]);
                }
                assert_eq!(rig.opened(), Some(rig.app.entries[entry].name));
                assert_eq!(rig.app.open.as_ref().unwrap().example, example);
            }
        }
    }
}

#[test]
fn a_lost_gpu_keeps_the_open_component() {
    let mut rig = Rig::new(WIDE);
    rig.app.open(3, None);
    rig.idle(5);
    rig.app.images_lost(&mut rig.ctx);
    rig.idle(5);
    assert_eq!(rig.app.open.as_ref().unwrap().entry, 3);
}
