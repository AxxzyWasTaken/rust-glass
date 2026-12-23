use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Scroll area",
        Group::Layout,
        "A scrollable view of content larger than its bounds.",
        include_str!("scroll_area.rs"),
    )
    .example(Example::whole("Vertical", vertical, |_| ()))
    .example(Example::whole("Horizontal", horizontal, |_| ()))
    .example(Example::whole("Virtualized list", long_list, |_| ()))
    .height(220.0)
    .also(&["scroll view"])
    .guide("Scrolling and long lists")
    .docs("widgets/scroll/struct.ScrollArea.html")
    .options(
        crate_source!("scroll"),
        "ScrollArea",
        &[
            ("id", "\"scroll\""),
            ("height", "available height"),
            ("width", "available width"),
            ("content_width", "area width"),
            ("bar_inset", "4.0"),
            ("fade", "0.0, 0.0"),
            ("fade_sides", "0.0, 0.0"),
            ("insets", "0.0, 0.0"),
            ("refresh", "none"),
        ],
    )
}

fn vertical(ui: &mut Ui, _: &mut ()) {
    ScrollArea::new().fade(0.0, 24.0).show(ui, |ui| {
        for i in 1..=30 {
            ui.label(&format!("Line {i}"));
        }
    });
}

fn horizontal(ui: &mut Ui, _: &mut ()) {
    ScrollArea::horizontal().height(130.0).fade_sides(0.0, 24.0).show(ui, |ui| {
        for i in 0..12 {
            let tile = ui.allocate(vec2(150.0, 110.0));
            let color = Color::from_hsv(i as f32 / 12.0, 0.55, 0.85);
            ui.painter().fill(tile, 18.0, color);
        }
    });
}

fn long_list(ui: &mut Ui, _: &mut ()) {
    // Only the rows in view are laid out.
    ScrollArea::new().show_rows(ui, 24.0, 100_000, |ui, rows| {
        for i in rows {
            let row = ui.allocate(vec2(ui.available_width(), 24.0));
            ui.row_in_rect(i, row, |ui| ui.label(&format!("Row {}", i + 1)));
        }
    });
}
