use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Navigation list",
        Group::Bars,
        "A list for navigating between the sections of an app.",
        include_str!("navigation_list.rs"),
    )
    .example(Example::card("Sidebar", 250.0, sidebar, |_| 0))
    .tile_width(380.0)
    .also(&["sidebar"])
    .guide("Widgets")
    .docs("widgets/list/fn.nav_list.html")
    .function(crate_source!("list"), "nav_list")
}

const PAGES: [(Icon, &str); 4] =
    [(Icon::Mail, "Inbox"), (Icon::Flag, "Flagged"), (Icon::Folder, "Archive"), (Icon::Trash, "Trash")];

fn sidebar(ui: &mut Ui, page: &mut usize) {
    if nav_list(ui, page, &PAGES) {
        ui.ctx.toast(Some(PAGES[*page].0), PAGES[*page].1);
    }
}
