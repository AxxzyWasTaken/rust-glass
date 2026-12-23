//! Drives the guide with scripted input. No GPU needed.

use rust_glass::input::{Event, Key, Modifiers};
use rust_glass::prelude::*;

use crate::{Guide, Place};

struct Rig {
    ctx: Context,
    guide: Guide,
    size: Vec2,
    time: f64,
}

impl Rig {
    fn new(size: Vec2) -> Self {
        let mut rig = Self { ctx: Context::new(), guide: Guide::new(), size, time: 0.0 };
        rig.guide.setup(&mut rig.ctx);
        rig.idle(4);
        rig
    }

    fn frame(&mut self, events: &[Event]) {
        self.time += 1.0 / 30.0;
        let mut events = events;
        for _ in 0..4 {
            self.ctx.begin_frame(self.size, 1.0, self.time, events);
            self.guide.update(&mut self.ctx, &FrameInfo::default());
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
        self.guide.marks.rect(name)
    }

    fn opened(&self) -> Option<&'static str> {
        self.guide.open.as_ref().map(|o| self.guide.entries[o.entry].name)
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
        let name = rig.guide.entries.iter().map(|e| e.name).find(|n| inside(rig.mark(n))).unwrap();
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
    let count = rig.guide.entries.len();
    for _ in 1..count {
        rig.key(Key::Right);
    }
    rig.idle(30);
    rig.key(Key::Enter);
    assert_eq!(rig.opened(), Some(rig.guide.entries[count - 1].name));
    rig.idle(30);
    rig.key(Key::Escape);
    rig.idle(30);

    // Up and down keep the column.
    rig.guide.go_to(Place::Components(None));
    rig.frame(&[Event::Modifiers(find), Event::Key(Key::Char('f'))]);
    rig.frame(&[Event::Modifiers(Modifiers::default())]);
    rig.key(Key::Tab);
    rig.key(Key::Right);
    rig.key(Key::Down);
    rig.key(Key::Enter);
    let below = rig.opened().unwrap();
    rig.key(Key::Escape);
    rig.idle(30);
    let (first, second) = (rig.mark(rig.guide.entries[1].name), rig.mark(below));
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
    rig.guide.open(0, None);
    rig.idle(20);
    let buttons = rig.mark("neighbors");
    rig.click(buttons.min + vec2(20.0, 18.0));
    assert_eq!(rig.opened(), Some(rig.guide.entries.last().unwrap().name));
    rig.idle(20);
    let buttons = rig.mark("neighbors");
    rig.click(vec2(buttons.max.x - 20.0, buttons.center().y));
    assert_eq!(rig.opened(), Some(rig.guide.entries[0].name));
}

#[test]
fn escape_leaves_a_text_field_before_the_page() {
    let mut rig = Rig::new(WIDE);
    let entry = rig.guide.entries.iter().position(|e| e.name == "Search field").unwrap();
    rig.guide.open(entry, None);
    rig.idle(30);
    let stage = rig.mark("stage");
    rig.click(vec2(stage.center().x, stage.min.y + 80.0));
    rig.frame(&[Event::Text("x".into())]);
    rig.idle(2);
    assert!(rig.ctx.ime_area.is_some(), "the field has the keyboard");
    rig.key(Key::Escape);
    assert_eq!(rig.opened(), Some("Search field"));
    rig.key(Key::Escape);
    assert_eq!(rig.opened(), None);
}

/// Clicks all over the stage of every example, as light and dark, desktop
/// and touch, enabled and disabled.
#[test]
fn every_example_takes_any_click() {
    let mut rig = Rig::new(WIDE);
    for entry in 0..rig.guide.entries.len() {
        for example in 0..rig.guide.entries[entry].examples.len() {
            for mode in 0..3 {
                rig.guide.open(entry, None);
                let guide = &mut rig.guide;
                let open = guide.open.as_mut().unwrap();
                open.show_example(example, &guide.entries[entry], &guide.assets);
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
                assert_eq!(rig.opened(), Some(rig.guide.entries[entry].name));
                assert_eq!(rig.guide.open.as_ref().unwrap().example, example);
            }
        }
    }
}

#[test]
fn a_lost_gpu_keeps_the_open_component() {
    let mut rig = Rig::new(WIDE);
    rig.guide.open(3, None);
    rig.idle(5);
    rig.guide.images_lost(&mut rig.ctx);
    rig.idle(5);
    assert_eq!(rig.guide.open.as_ref().unwrap().entry, 3);
}
