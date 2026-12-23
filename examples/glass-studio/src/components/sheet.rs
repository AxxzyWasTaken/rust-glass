use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Sheet",
        Group::Presentations,
        "A panel for a scoped task that slides over the current view.",
        include_str!("sheet.rs"),
    )
    .example(Example::over("Basic", details, |_| false))
    .example(Example::window("From a button", from_button, |_| false))
    .example(Example::window("Detents", heights, |_| Places { open: true, stop: 0 }))
    .tile(Example::over("Open", details, |_| true))
    .tile_width(500.0)
    .height(340.0)
    .also(&["bottom sheet", "drawer"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/sheet/struct.Sheet.html")
    .options(
        crate_source!("sheet"),
        "Sheet",
        &[
            ("size", "480.0, 360.0"),
            ("within", "window"),
            ("gap", "14.0"),
            ("corner", "34.0"),
            ("opaque", "off"),
            ("from", "bottom edge"),
            ("detents", "single size"),
            ("persistent", "off"),
        ],
    )
    .function(crate_source!("sheet"), "sheet")
}

fn details(ui: &mut Ui, open: &mut bool) {
    if ui.button("Show details").clicked() {
        *open = true;
    }
    sheet(ui.ctx, Id::new("details"), open, 460.0, 260.0, |ui| {
        ui.heading("Details");
        ui.label("Drag the sheet down, or press Escape.");
    });
}

const TOOLS: [BarItem<'static>; 2] = [BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];

fn from_button(ctx: &mut Context, screen: Rect, open: &mut bool) {
    let tools = Toolbar::new("compose", &TOOLS).max_width(420.0).show(ctx, screen);
    if tools.clicked == Some(1) {
        *open = true;
    }
    let mut sheet = Sheet::new("compose").size(420.0, screen.height() - 30.0).within(screen);
    if let Some(source) = tools.source(1) {
        sheet = sheet.from(source);
    }
    sheet.show(ctx, open, |ui| {
        ui.heading("New Message");
        ui.secondary("The sheet grows out of the button and flows back into it.");
    });
}

struct Places {
    open: bool,
    stop: usize,
}

const STOPS: [Detent; 3] = [Detent::Height(62.0), Detent::Medium, Detent::Large];

fn heights(ctx: &mut Context, screen: Rect, places: &mut Places) {
    Sheet::new("places").within(screen).detents(&STOPS, &mut places.stop).persistent().show(
        ctx,
        &mut places.open,
        |ui| {
            ui.heading("Places");
            ui.space(12.0);
            ui.label("Drag me up.");
        },
    );
}
