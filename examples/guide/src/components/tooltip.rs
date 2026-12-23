use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Tooltip",
        Group::Presentations,
        "A short description that appears when the pointer rests on a control.",
        include_str!("tooltip.rs"),
    )
    .example(Example::over("On a button", on_button, |_| ()))
    .also(&["help tag"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/popup/fn.tooltip.html")
    .function(crate_source!("popup"), "on_hover_text")
    .function(crate_source!("popup"), "tooltip")
}

fn on_button(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.icon_button(Icon::Bell).on_hover_text(ui, "Notifications");
        ui.icon_button(Icon::Download).on_hover_text(ui, "Download");
        // For an area of your own.
        let area = ui.allocate_response(vec2(44.0, 44.0), Sense::Hover);
        let color = ui.ctx.theme.accent;
        ui.painter().fill(area.rect, 12.0, color);
        if area.hovered() {
            tooltip(ui.ctx, area.id, area.rect, "Accent color");
        }
    });
}
