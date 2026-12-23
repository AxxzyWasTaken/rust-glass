use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Stepper",
        Group::Values,
        "A control that increments or decrements a value.",
        include_str!("stepper.rs"),
    )
    .example(Example::card("Guests", 300.0, guests, |_| 2))
    .guide("Widgets")
    .docs("widgets/slider/struct.Stepper.html")
    .options(crate_source!("slider"), "Stepper", &[])
}

fn guests(ui: &mut Ui, guests: &mut i32) {
    ui.horizontal(|ui| {
        ui.label(&format!("Guests: {guests}"));
        ui.spacer();
        ui.add(Stepper::new(guests, 1..=8));
    });
}
