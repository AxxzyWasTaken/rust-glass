use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Spacer",
        Group::Layout,
        "A flexible space that expands along the axis of its row or column.",
        include_str!("flexible_space.rs"),
    )
    .example(Example::card("Between items", 380.0, spacer, |_| ()))
    .example(Example::card("Fill", 380.0, fill, |_| String::new()))
    .also(&["flexible space"])
    .guide("Layout")
    .docs("ui/struct.Fill.html")
    .options(crate_source!("../ui"), "Fill", &[("min", "0.0"), ("max", "unlimited")])
    .function(crate_source!("../ui"), "spacer")
}

fn spacer(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.icon_button(Icon::ChevronLeft);
        ui.spacer();
        ui.strong("Album");
        ui.spacer();
        ui.icon_button(Icon::Share);
    });
}

fn fill(ui: &mut Ui, message: &mut String) {
    ui.horizontal(|ui| {
        ui.icon_button(Icon::Plus);
        // The field takes the room the buttons leave.
        Fill::default().min(80.0).show(ui, |ui| ui.text_edit(message, "Message"));
        ui.icon_button(Icon::ArrowUp);
    });
}
