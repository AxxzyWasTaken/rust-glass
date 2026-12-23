use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Toolbar",
        Group::Bars,
        "A bar at the bottom of a screen with the actions for its content.",
        include_str!("toolbar.rs"),
    )
    .example(Example::window("Search field", search, |_| String::new()))
    .example(Example::window("Spacing", spread, |_| ()))
    .tile_width(390.0)
    .height(150.0)
    .guide("Bars")
    .docs("widgets/bars/struct.Toolbar.html")
    .options(
        crate_source!("bars"),
        "Toolbar",
        &[("max_width", "screen width"), ("group", "ungrouped"), ("search", "none")],
    )
}

const TOOLS: [BarItem<'static>; 3] =
    [BarItem::Icon(Icon::Filter), BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];

fn search(ctx: &mut Context, screen: Rect, query: &mut String) {
    let bar = Toolbar::new("mail", &TOOLS).max_width(560.0).search(query).show(ctx, screen);
    if bar.clicked == Some(2) {
        ctx.toast(Some(Icon::Compose), "New message");
    }
    if bar.searching {
        // Show the results for `query` in place of the content.
    }
}

const PHOTO: [BarItem<'static>; 5] = [
    BarItem::Icon(Icon::Share),
    BarItem::Spacer,
    BarItem::Icon(Icon::Heart),
    BarItem::Spacer,
    BarItem::Icon(Icon::Trash),
];

fn spread(ctx: &mut Context, screen: Rect, _: &mut ()) {
    Toolbar::new("photo", &PHOTO).max_width(560.0).show(ctx, screen);
}
