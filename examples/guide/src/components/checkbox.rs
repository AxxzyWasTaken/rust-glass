use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Checkbox",
        Group::Selection,
        "Marks an item, or agrees to something before it is sent.",
        include_str!("checkbox.rs"),
    )
    .example(Example::card("List", 300.0, list, |_| [true, false, false]))
    .guide("Widgets")
    .docs("widgets/checkbox/struct.Checkbox.html")
    .options(crate_source!("checkbox"), "Checkbox", &[])
    .function(crate_source!("checkbox"), "checkbox")
}

fn list(ui: &mut Ui, done: &mut [bool; 3]) {
    ui.checkbox(&mut done[0], "Passport");
    ui.checkbox(&mut done[1], "Tickets");
    ui.checkbox(&mut done[2], "Charger");
}
