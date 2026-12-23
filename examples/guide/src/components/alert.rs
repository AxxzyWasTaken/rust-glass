use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Alert",
        Group::Presentations,
        "Asks a question that has to be answered first.",
        include_str!("alert.rs"),
    )
    .example(Example::over("Question", question, |_| false))
    .tile(Example::over("Open", question, |_| true))
    .tile_width(380.0)
    .guide("Menus, dialogs and windows")
    .docs("widgets/dialog/fn.alert.html")
    .function(crate_source!("dialog"), "alert")
}

fn question(ui: &mut Ui, open: &mut bool) {
    if ui.button("Delete file").clicked() {
        *open = true;
    }
    // Listed from cancel to primary. The alert puts them in the order of
    // the platform.
    let buttons = ["Cancel", "Delete"];
    let id = Id::new("delete file");
    if alert(ui.ctx, id, open, "Delete file?", "This cannot be undone.", &buttons) == Some(1) {
        ui.ctx.toast(Some(Icon::Trash), "Deleted");
    }
}
