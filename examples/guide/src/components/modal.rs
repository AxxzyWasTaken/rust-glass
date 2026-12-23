use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Modal",
        Group::Presentations,
        "A dialog with custom content that blocks interaction with the window.",
        include_str!("modal.rs"),
    )
    .example(Example::over("New folder", new_folder, |_| Folder { open: false, name: String::new() }))
    .tile(Example::over("Open", new_folder, |_| Folder { open: true, name: "Holidays".into() }))
    .tile_width(420.0)
    .also(&["dialog"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/dialog/fn.modal.html")
    .function(crate_source!("dialog"), "modal")
}

struct Folder {
    open: bool,
    name: String,
}

fn new_folder(ui: &mut Ui, folder: &mut Folder) {
    if ui.button("New folder").clicked() {
        folder.open = true;
    }
    let mut create = false;
    modal(ui.ctx, Id::new("new folder"), &mut folder.open, 340.0, |ui| {
        ui.subheading("New Folder");
        ui.text_edit(&mut folder.name, "Name");
        create = ui.add(Button::new("Create").prominent()).clicked();
    });
    if create {
        folder.open = false;
        ui.ctx.toast(Some(Icon::Folder), format!("Created {}", folder.name));
    }
}
