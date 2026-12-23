use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Drag value",
        Group::Values,
        "A number field that changes its value when dragged.",
        include_str!("drag_value.rs"),
    )
    .example(Example::card("Size", 300.0, size, |_| Shape { width: 120.0, angle: 45.0 }))
    .also(&["number field"])
    .guide("Widgets")
    .docs("widgets/slider/struct.DragValue.html")
    .options(
        crate_source!("slider"),
        "DragValue",
        &[("speed", "0.1"), ("range", "unbounded"), ("decimals", "1"), ("suffix", "none")],
    )
}

struct Shape {
    width: f32,
    angle: f32,
}

fn size(ui: &mut Ui, shape: &mut Shape) {
    ui.horizontal(|ui| {
        ui.label("Width");
        ui.spacer();
        ui.add(DragValue::new(&mut shape.width).range(1.0..=500.0).speed(0.5).suffix(" pt"));
    });
    ui.horizontal(|ui| {
        ui.label("Angle");
        ui.spacer();
        ui.add(DragValue::new(&mut shape.angle).range(0.0..=360.0).speed(1.0).decimals(0).suffix("°"));
    });
}
