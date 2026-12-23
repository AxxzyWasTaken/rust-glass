use rust_glass::prelude::*;
use rust_glass::widgets::scroll::scroll_offset;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Tab bar",
        Group::Bars,
        "A bar for navigating between the top-level sections of an app.",
        include_str!("tab_bar.rs"),
    )
    .example(Example::window("Basic", tabs, |_| 0))
    .example(Example::window("Minimize on scroll", minimizing, |_| 0).on_page())
    .example(Example::window("Search", search, |_| (0, String::new())))
    .tile_width(390.0)
    .height(230.0)
    .also(&["bottom navigation"])
    .guide("Bars")
    .docs("widgets/tab_bar/struct.TabBar.html")
    .options(
        crate_source!("tab_bar"),
        "TabBar",
        &[
            ("search_tab", "off"),
            ("search", "none"),
            ("minimized", "false"),
            ("minimize_on_scroll", "never"),
            ("accessory", "none"),
            ("max_width", "fits the tabs"),
        ],
    )
}

const TABS: [(Icon, &str); 4] =
    [(Icon::Home, "Home"), (Icon::Grid, "Browse"), (Icon::Music, "Library"), (Icon::Search, "Search")];

fn tabs(ctx: &mut Context, screen: Rect, tab: &mut usize) {
    let center = vec2(screen.center().x, screen.max.y - 54.0);
    TabBar::new(tab, &TABS).max_width(screen.width() - 32.0).show(ctx, Id::new("tabs"), center);
}

fn minimizing(ctx: &mut Context, screen: Rect, tab: &mut usize) {
    let mut offset = 0.0;
    region(ctx, "songs", screen, |ui| {
        offset = scroll_offset(ui, "list").y;
        ScrollArea::new().id("list").insets(16.0, 110.0).show(ui, |ui| {
            ui.padded(vec2(20.0, 0.0), |ui| {
                for i in 1..=40 {
                    ui.label(&format!("Song {i}"));
                }
            });
        });
    });
    let center = vec2(screen.center().x, screen.max.y - 54.0);
    TabBar::new(tab, &TABS).max_width(screen.width() - 32.0).search_tab().minimize_on_scroll(offset).show(
        ctx,
        Id::new("minimizing tabs"),
        center,
    );
}

fn search(ctx: &mut Context, screen: Rect, state: &mut (usize, String)) {
    let center = vec2(screen.center().x, screen.max.y - 54.0);
    let (tab, query) = state;
    let bar = TabBar::new(tab, &TABS[..3])
        .max_width(screen.width() - 32.0)
        .search(query, "Songs and artists")
        .show(ctx, Id::new("search tabs"), center);
    if bar.searching {
        // Show the results for `query` in place of the content.
    }
}
