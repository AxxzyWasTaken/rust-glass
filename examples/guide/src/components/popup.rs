use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Popup",
        Group::Presentations,
        "A glass bubble with content of your own, next to what opened it.",
        include_str!("popup.rs"),
    )
    .example(Example::over("Info", info, |_| ()))
    .example(Example::over("From your own glass", own_glass, |_| ()))
    .tile(Example::over("Open", open, |_| ()))
    .tile_width(360.0)
    .height(300.0)
    .guide("Menus, dialogs and windows")
    .docs("widgets/popup/fn.popup.html")
    .function(crate_source!("popup"), "popup")
    .function(crate_source!("popup"), "popup_from")
    .function(crate_source!("popup"), "popup_shown")
    .function(crate_source!("popup"), "popup_cover")
}

fn info(ui: &mut Ui, _: &mut ()) {
    let button = ui.add(Button::new("Storage").icon(Icon::Info));
    let id = button.id.with("popup");
    if button.clicked() {
        ui.ctx.toggle_popup(id);
    }
    popup(ui.ctx, id, button.rect, 240.0, |ui| {
        ui.padded(vec2(10.0, 8.0), |ui| {
            ui.strong("Storage");
            ui.progress(0.7);
            ui.caption("140 of 200 GB used");
        });
    });
}

fn own_glass(ui: &mut Ui, _: &mut ()) {
    let button = ui.allocate_response(vec2(120.0, 60.0), Sense::Click);
    let id = button.id.with("popup");
    if button.clicked() {
        ui.ctx.toggle_popup(id);
    }
    let (corner, material) = (Corner::Radius(20.0), ui.ctx.theme.regular);
    let mut glass = Glass::new(button.rect, corner, material);
    let backdrop = ui.ctx.prepare_glass(button.id, &mut glass, false);
    // The popup is the glass while it is open, so there is only one piece.
    if !popup_shown(ui.ctx, id) {
        let label = ui.layout_text("Weather", &TextStyle::new(15.0));
        let color = backdrop.surface().text_color();
        let mut painter = ui.painter();
        painter.glass(&glass);
        painter.text_centered(button.rect, &label, color, 1.0);
    }
    let from =
        PopupFrom::Glass { rect: button.rect, corner, material, darkness: backdrop.darkness, glow: None };
    popup_from(ui.ctx, id, from, 220.0, |ui| {
        ui.padded(vec2(10.0, 8.0), |ui| {
            ui.strong("Sunny");
            ui.secondary("24 degrees, no wind");
        });
    });
}

/// The popup as the tile shows it.
fn open(ui: &mut Ui, _: &mut ()) {
    let button = ui.add(Button::new("Storage").icon(Icon::Info));
    let id = button.id.with("popup");
    ui.ctx.set_popup(id, true);
    popup(ui.ctx, id, button.rect, 240.0, |ui| {
        ui.padded(vec2(10.0, 8.0), |ui| {
            ui.strong("Storage");
            ui.progress(0.7);
            ui.caption("140 of 200 GB used");
        });
    });
}
