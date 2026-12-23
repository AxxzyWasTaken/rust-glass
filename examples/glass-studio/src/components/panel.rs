use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Panel",
        Group::Layout,
        "A glass surface at a fixed position in the window.",
        include_str!("panel.rs"),
    )
    .example(Example::window("Sidebar", sidebar, |_| 0))
    .tile_width(420.0)
    .height(260.0)
    .also(&["sidebar"])
    .guide("Put things on screen")
    .docs("widgets/panel/struct.Panel.html")
    .options(
        crate_source!("panel"),
        "Panel",
        &[
            ("corner", "28.0"),
            ("material", "theme.thick"),
            ("padding", "14.0"),
            ("adaptive", "off"),
            ("min_size", "fits the content"),
            ("order", "Order::Bar"),
        ],
    )
    .function(crate_source!("panel"), "region")
}

const PAGES: [(Icon, &str); 3] =
    [(Icon::Photo, "Photos"), (Icon::Folder, "Albums"), (Icon::Heart, "Favorites")];

fn sidebar(ctx: &mut Context, screen: Rect, page: &mut usize) {
    let place = Rect::from_min_size(screen.min + vec2(12.0, 12.0), vec2(190.0, screen.height() - 24.0));
    Panel::new("photos sidebar", place).corner(20.0).padding(10.0).show(ctx, |ui| {
        nav_list(ui, page, &PAGES);
    });
    // A region is a layout at a fixed place without a surface.
    let content = Rect { min: vec2(place.max.x + 16.0, place.min.y), max: screen.max - vec2(12.0, 12.0) };
    region(ctx, "photos content", content, |ui| {
        section(ui, PAGES[*page].1, |ui| {
            ui.label("The page next to the sidebar.");
        });
    });
}
