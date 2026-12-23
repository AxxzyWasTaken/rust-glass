use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Section",
        Group::Lists,
        "Content that belongs together, with a title.",
        include_str!("section.rs"),
    )
    .example(Example::over("Profile", profile, |_| false))
    .guide("Widgets")
    .docs("widgets/list/fn.section.html")
    .function(crate_source!("list"), "section")
}

fn profile(ui: &mut Ui, public: &mut bool) {
    section(ui, "Profile", |ui| {
        ui.label("People who follow you see your name and photo.");
        ui.toggle(public, "Public profile");
    });
}
