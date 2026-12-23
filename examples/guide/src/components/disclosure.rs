use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Disclosure",
        Group::Lists,
        "A title that shows or hides what is below it.",
        include_str!("disclosure.rs"),
    )
    .example(Example::card("Details", 340.0, details, |_| 0.5))
    .guide("Widgets")
    .docs("widgets/collapsing/struct.Collapsing.html")
    .options(crate_source!("collapsing"), "Collapsing", &[("default_open", "false")])
    .function(crate_source!("collapsing"), "collapsing")
}

fn details(ui: &mut Ui, quality: &mut f32) {
    Collapsing::new("Export").default_open(true).show(ui, |ui| {
        ui.caption("Quality");
        ui.slider(quality, 0.0..=1.0);
    });
    ui.collapsing("Advanced", |ui| {
        ui.label("Hidden until it is opened.");
    });
}
