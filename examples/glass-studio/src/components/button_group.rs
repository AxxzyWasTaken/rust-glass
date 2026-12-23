use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Button group",
        Group::Buttons,
        "A control that groups related actions on one piece of glass.",
        include_str!("button_group.rs"),
    )
    .example(Example::over("Actions", actions, |_| ()))
    .guide("Widgets")
    .docs("widgets/button/struct.ButtonGroup.html")
    .options(crate_source!("button"), "ButtonGroup", &[])
}

const ACTIONS: [(Icon, &str); 3] = [(Icon::Share, "Share"), (Icon::Copy, "Copy"), (Icon::Trash, "Delete")];

fn actions(ui: &mut Ui, _: &mut ()) {
    if let Some(i) = ButtonGroup::new(&ACTIONS).show(ui) {
        ui.ctx.toast(None, ACTIONS[i].1);
    }
}
