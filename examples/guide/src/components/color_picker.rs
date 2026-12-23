use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Color picker",
        Group::Values,
        "A swatch that opens a picker for its color.",
        include_str!("color_picker.rs"),
    )
    .example(Example::card("Accent", 300.0, accent, |_| Color::BLUE))
    .guide("Widgets")
    .docs("widgets/color_picker/struct.ColorPicker.html")
    .options(crate_source!("color_picker"), "ColorPicker", &[])
    .function(crate_source!("color_picker"), "color_picker")
}

fn accent(ui: &mut Ui, color: &mut Color) {
    ui.horizontal(|ui| {
        ui.label("Accent color");
        ui.spacer();
        ui.add(ColorPicker::new(color));
    });
    ui.caption(&format!("#{:06X}", color.to_hex()));
}
