use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Card",
        Group::Layout,
        "A container that sets its content apart from the background.",
        include_str!("card.rs"),
    )
    .example(Example::over("Card", card, |_| ()))
    .example(Example::over("Glass panel", glass_panel, |_| ()))
    .also(&["group box"])
    .guide("Layout")
    .docs("ui/struct.Ui.html#method.card")
    .function(crate_source!("../ui"), "card")
    .function(crate_source!("../ui"), "glass_panel")
}

fn card(ui: &mut Ui, _: &mut ()) {
    ui.card(|ui| {
        ui.subheading("Nearly opaque");
        ui.label("Text reads well on it over any wallpaper.");
    });
}

fn glass_panel(ui: &mut Ui, _: &mut ()) {
    let material = ui.ctx.theme.thick;
    ui.glass_panel(material, |ui| {
        ui.subheading("Glass");
        ui.label("For controls that float above the content.");
    });
}
