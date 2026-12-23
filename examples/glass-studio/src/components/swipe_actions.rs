use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Swipe actions",
        Group::Lists,
        "Actions that appear when a row is swiped to the side.",
        include_str!("swipe_actions.rs"),
    )
    .example(Example::card("Messages", 380.0, messages, |_| {
        ["Lunch on Friday?", "Your order has shipped", "Notes from today"].map(String::from).to_vec()
    }))
    .tile_width(400.0)
    .guide("Menus, dialogs and windows")
    .docs("widgets/swipe/struct.SwipeActions.html")
    .options(
        crate_source!("swipe"),
        "SwipeActions",
        &[("leading", "none"), ("trailing", "none"), ("full_swipe", "true")],
    )
    .options(crate_source!("swipe"), "SwipeAction", &[("tint", "gray"), ("destructive", "off")])
}

fn messages(ui: &mut Ui, messages: &mut Vec<String>) {
    let read = [SwipeAction::new(Icon::Mail, "Read").tint(Color::BLUE)];
    let trash = [SwipeAction::new(Icon::Trash, "Trash").destructive()];
    let mut deleted = None;
    ui.spacing = 0.0;
    for (i, message) in messages.iter().enumerate() {
        let row = SwipeActions::new(message).leading(&read).trailing(&trash);
        let picked = row.show(ui, |ui, _| {
            ui.padded(vec2(4.0, 12.0), |ui| ui.label(message));
        });
        if picked.leading == Some(0) {
            ui.ctx.toast(Some(Icon::Mail), "Marked as read");
        }
        if picked.trailing == Some(0) {
            deleted = Some(i);
        }
    }
    if let Some(i) = deleted {
        messages.remove(i);
    }
    if messages.is_empty() {
        ui.secondary("No messages");
    }
}
