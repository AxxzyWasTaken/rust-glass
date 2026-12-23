use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Reorderable list",
        Group::Lists,
        "A list whose rows can be dragged into a different order.",
        include_str!("reorder_list.rs"),
    )
    .example(Example::card("Tasks", 320.0, tasks, |_| ["Sand", "Polish", "Mount"].map(String::from).to_vec()))
    .guide("Drag and drop")
    .docs("ui/struct.Ui.html#method.reorder")
    .function(crate_source!("drag_drop"), "reorder")
}

fn tasks(ui: &mut Ui, tasks: &mut Vec<String>) {
    ui.reorder("tasks", tasks, |ui, task| {
        let row = ui.allocate(vec2(ui.available_width(), 40.0));
        let fill = ui.surface.fill_color();
        ui.painter().fill(row, 12.0, fill);
        ui.row_in_rect("row", row.shrink(10.0), |ui| ui.label(task));
    });
}
