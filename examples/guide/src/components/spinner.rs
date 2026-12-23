use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Spinner", Group::Feedback, "Work that takes an unknown time.", include_str!("spinner.rs"))
        .example(Example::card("Loading", 260.0, loading, |_| ()))
        .guide("Widgets")
        .docs("widgets/progress/struct.Spinner.html")
        .options(crate_source!("progress"), "Spinner", &[("size", "24.0")])
        .function(crate_source!("progress"), "spinner")
}

fn loading(ui: &mut Ui, _: &mut ()) {
    ui.horizontal_centered(|ui| {
        ui.spinner();
        ui.label("Loading");
        ui.add(Spinner::new().size(40.0));
    });
}
