use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Confirmation dialog",
        Group::Presentations,
        "A set of choices that appears next to the control that asks for them.",
        include_str!("confirmation.rs"),
    )
    .example(Example::window("From a toolbar", from_toolbar, |_| ()))
    .tile(Example::window("Open", open, |_| ()))
    .tile_width(400.0)
    .height(240.0)
    .also(&["action sheet"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/dialog/fn.confirmation.html")
    .function(crate_source!("dialog"), "confirmation")
    .options(crate_source!("dialog"), "Action", &[])
}

const TOOLS: [BarItem<'static>; 2] = [BarItem::Icon(Icon::Trash), BarItem::Icon(Icon::Share)];

fn from_toolbar(ctx: &mut Context, screen: Rect, _: &mut ()) {
    let bar = Toolbar::new("draft", &TOOLS).show(ctx, screen);
    let id = Id::new("delete draft");
    if bar.clicked == Some(0) {
        ctx.set_popup(id, true);
    }
    // The panel grows out of the glass of the button.
    if let Some(trash) = bar.source(0) {
        let actions = [Action::destructive("Delete Draft")];
        if confirmation(ctx, id, trash, "The draft is not saved anywhere else.", &actions) == Some(0) {
            ctx.toast(Some(Icon::Trash), "Deleted");
        }
    }
}

/// The confirmation as the tile shows it.
fn open(ctx: &mut Context, screen: Rect, state: &mut ()) {
    ctx.set_popup(Id::new("delete draft"), true);
    from_toolbar(ctx, screen, state);
}
