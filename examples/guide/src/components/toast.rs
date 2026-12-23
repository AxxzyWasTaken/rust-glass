use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Toast",
        Group::Feedback,
        "A short message that goes away on its own.",
        include_str!("toast.rs"),
    )
    .example(Example::over("Messages", messages, |_| ()))
    .tile(Example::over("Shown", shown, |_| false))
    .guide("Menus, dialogs and windows")
    .docs("context/struct.Context.html#method.toast")
    .function(crate_source!("../context"), "toast")
}

fn messages(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        if ui.button("Copy link").clicked() {
            ui.ctx.toast(Some(Icon::Link), "Link copied");
        }
        if ui.button("Save").clicked() {
            ui.ctx.toast(None, "Saved");
        }
    });
}

/// The toast as the tile shows it.
fn shown(ui: &mut Ui, done: &mut bool) {
    ui.button("Copy link");
    if !std::mem::replace(done, true) {
        ui.ctx.toast(Some(Icon::Link), "Link copied");
    }
}
