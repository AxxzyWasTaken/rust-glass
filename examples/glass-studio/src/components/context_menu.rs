use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Context menu",
        Group::Menus,
        "A menu of actions for an item, opened with a secondary click or a long press.",
        include_str!("context_menu.rs"),
    )
    .example(Example::over("Basic", pointer, |_| ()))
    .example(Example::over("Preview", preview, |a| a.photo))
    .example(Example::over("Lift", lifted, |a| a.photo))
    .tile(Example::window("Open", open, |_| ()))
    .tile_width(400.0)
    .also(&["right click"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/menu/struct.ContextMenu.html")
    .options(
        crate_source!("menu"),
        "ContextMenu",
        &[("width", "250.0"), ("preview", "none"), ("lift", "none")],
    )
    .function(crate_source!("menu"), "context_menu")
}

fn pointer(ui: &mut Ui, _: &mut ()) {
    let file = ui.add(Button::new("Report.pdf").icon(Icon::Folder));
    let mut chosen = false;
    context_menu(ui.ctx, &file, 220.0, |ui| {
        chosen |= ui.add(MenuItem::new("Open").icon(Icon::Eye)).clicked();
        chosen |= ui.add(MenuItem::new("Copy").icon(Icon::Copy)).clicked();
        ui.separator();
        chosen |= ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked();
    });
    if chosen {
        ContextMenu::close(ui.ctx, &file);
    }
}

fn preview(ui: &mut Ui, photo: &mut ImageId) {
    let whole = rect(0.0, 0.0, 1.0, 1.0);
    let target = ui.allocate_response(vec2(120.0, 120.0), Sense::Click);
    // The menu draws the photo while it is lifted.
    if !ContextMenu::shown(ui.ctx, &target) {
        ui.painter().image(target.rect, 14.0, *photo, whole, Color::WHITE);
    }
    let mut chosen = false;
    ContextMenu::new(&target)
        .preview(vec2(240.0, 240.0), |p, at| p.image(at, 22.0, *photo, whole, Color::WHITE))
        .show(ui.ctx, |ui| {
            chosen |= ui.add(MenuItem::new("Share").icon(Icon::Share)).clicked();
            chosen |= ui.add(MenuItem::new("Favorite").icon(Icon::Heart)).clicked();
        });
    if chosen {
        ContextMenu::close(ui.ctx, &target);
    }
}

fn lifted(ui: &mut Ui, photo: &mut ImageId) {
    let whole = rect(0.0, 0.0, 1.0, 1.0);
    let target = ui.allocate_response(vec2(120.0, 120.0), Sense::Click);
    if !ContextMenu::shown(ui.ctx, &target) {
        ui.painter().image(target.rect, 14.0, *photo, whole, Color::WHITE);
    }
    let mut chosen = false;
    ContextMenu::new(&target).width(200.0).lift(|p, at| p.image(at, 14.0, *photo, whole, Color::WHITE)).show(
        ui.ctx,
        |ui| {
            chosen |= ui.add(MenuItem::new("Copy").icon(Icon::Copy)).clicked();
        },
    );
    if chosen {
        ContextMenu::close(ui.ctx, &target);
    }
}

/// The menu as the tile shows it.
fn open(ctx: &mut Context, screen: Rect, _: &mut ()) {
    let id = Id::new("menu");
    ctx.set_popup(id, true);
    let at = screen.center() - vec2(110.0, 75.0);
    popup_from(ctx, id, PopupFrom::Point(at), 220.0, |ui| {
        ui.add(MenuItem::new("Open").icon(Icon::Eye));
        ui.add(MenuItem::new("Copy").icon(Icon::Copy));
        ui.separator();
        ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive());
    });
}
