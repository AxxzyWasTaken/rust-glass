use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Navigation bar",
        Group::Bars,
        "The title of a screen, the way back and its actions.",
        include_str!("navigation_bar.rs"),
    )
    .example(Example::window("Large title", large_title, |_| ()).on_page())
    .example(Example::window("Grouped items", grouped, |_| ()))
    .tile_width(390.0)
    .height(320.0)
    .guide("Bars")
    .docs("widgets/bars/struct.NavigationBar.html")
    .options(
        crate_source!("bars"),
        "NavigationBar",
        &[
            ("back", "false"),
            ("title", "none"),
            ("subtitle", "none"),
            ("trailing", "none"),
            ("group", "each on its own"),
            ("large_title", "none"),
            ("scrolled", "false"),
            ("top_inset", "16.0"),
            ("edge_color", "the page color of the theme"),
            ("screen_corner", "0.0"),
        ],
    )
    .options(crate_source!("bars"), "LargeTitle", &[("subtitle", "none")])
}

const ACTIONS: [BarItem<'static>; 2] = [BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)];

fn large_title(ctx: &mut Context, screen: Rect, _: &mut ()) {
    let mut title = Rect::NOTHING;
    region(ctx, "inbox", screen, |ui| {
        // The content starts below the buttons of the bar.
        ScrollArea::new().insets(60.0, 20.0).show(ui, |ui| {
            ui.padded(vec2(20.0, 0.0), |ui| {
                title = ui.add(LargeTitle::new("Inbox").subtitle("4 Unread")).rect;
                for i in 1..=12 {
                    ui.label(&format!("Message {i}"));
                    ui.separator();
                }
            });
        });
    });
    // The bar comes after the content and shows its own title once the
    // large one has scrolled away.
    let bar = NavigationBar::new("inbox")
        .back(true)
        .title("Inbox")
        .trailing(&ACTIONS)
        .large_title(title)
        .screen_corner(20.0)
        .show(ctx, screen);
    if bar.back {
        ctx.toast(Some(Icon::ChevronLeft), "Back");
    }
}

const VIEWS: [BarItem<'static>; 3] =
    [BarItem::Icon(Icon::Layers), BarItem::Icon(Icon::Search), BarItem::Icon(Icon::Plus)];

fn grouped(ctx: &mut Context, screen: Rect, _: &mut ()) {
    // One piece of glass for the first two, one for the last.
    NavigationBar::new("calendar").title("November").trailing(&VIEWS).group(0..2).show(ctx, screen);
}
