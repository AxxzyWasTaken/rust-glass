use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Stacks and grids",
        Group::Layout,
        "Containers that arrange views in rows, columns and grids.",
        include_str!("rows_and_grids.rs"),
    )
    .example(Example::card("Row", 360.0, row, |_| ()))
    .example(Example::card("Grid", 360.0, grid, |_| ()))
    .example(Example::card("Alignment", 360.0, aligned, |_| ()))
    .tile(Example::card("Grid", 360.0, grid, |_| ()))
    .also(&["rows", "columns"])
    .guide("Layout")
    .docs("ui/struct.Ui.html")
    .function(crate_source!("../ui"), "horizontal")
    .function(crate_source!("../ui"), "horizontal_centered")
    .function(crate_source!("../ui"), "horizontal_right")
    .function(crate_source!("../ui"), "vertical")
    .function(crate_source!("../ui"), "grid")
    .function(crate_source!("../ui"), "padded")
    .function(crate_source!("../ui"), "bottom")
    .function(crate_source!("../ui"), "with_max_width")
}

fn row(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.spacing = 12.0;
        ui.icon_button(Icon::User);
        ui.vertical(220.0, |ui| {
            ui.spacing = 2.0;
            ui.strong("Sam Rivera");
            ui.caption("Online");
        });
    });
}

fn grid(ui: &mut Ui, _: &mut ()) {
    let colors = [Color::TEAL, Color::INDIGO, Color::PINK];
    ui.grid(3, 10.0, |ui, column| {
        for _ in 0..2 {
            let tile = ui.allocate(vec2(ui.available_width(), 56.0));
            ui.painter().fill(tile, 12.0, colors[column]);
        }
    });
}

fn aligned(ui: &mut Ui, _: &mut ()) {
    ui.horizontal_centered(|ui| ui.label("In the middle"));
    ui.horizontal_right(|ui| {
        ui.button("Cancel");
        ui.prominent_button("Save");
    });
}
