use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Menu button",
        Group::Menus,
        "A button that presents a menu of actions.",
        include_str!("menu_button.rs"),
    )
    .example(Example::over("Basic", sort, |_| 0))
    .example(Example::over("Palette and submenu", palette, |_| ()))
    .tile(Example::window("Open", open, |_| ()))
    .tile_width(400.0)
    .also(&["pull-down button", "dropdown"])
    .guide("Menus, dialogs and windows")
    .docs("widgets/menu/struct.MenuButton.html")
    .options(
        crate_source!("menu"),
        "MenuButton",
        &[("icon", "none"), ("chevron", "off"), ("menu_width", "230.0"), ("min_width", "0.0")],
    )
    .options(
        crate_source!("menu"),
        "MenuItem",
        &[
            ("chevron", "off"),
            ("icon", "none"),
            ("shortcut", "none"),
            ("checked", "none"),
            ("destructive", "off"),
        ],
    )
    .options(crate_source!("menu"), "MenuPalette", &[])
}

fn sort(ui: &mut Ui, order: &mut usize) {
    let mut close = false;
    let menu = MenuButton::new("Sort").icon(Icon::Sliders).show(ui, |ui| {
        for (i, name) in ["Name", "Date", "Size"].iter().enumerate() {
            if ui.add(MenuItem::new(name).checked(*order == i)).clicked() {
                *order = i;
                close = true;
            }
        }
        ui.separator();
        close |= ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked();
    });
    if close {
        ui.ctx.set_popup(menu.id, false);
    }
}

fn palette(ui: &mut Ui, _: &mut ()) {
    let mut close = false;
    let menu = MenuButton::new("").icon(Icon::Ellipsis).show(ui, |ui| {
        let actions = [(Icon::Copy, "Copy"), (Icon::Share, "Share"), (Icon::Heart, "Love")];
        close |= MenuPalette::new(&actions).show(ui).is_some();
        ui.separator();
        MenuItem::new("Add To").icon(Icon::Folder).submenu(ui, |ui| {
            for album in ["Favorites", "Holidays"] {
                close |= ui.add(MenuItem::new(album)).clicked();
            }
        });
        close |= ui.add(MenuItem::new("Rename").icon(Icon::Pencil).shortcut("F2")).clicked();
    });
    if close {
        ui.ctx.set_popup(menu.id, false);
    }
}

/// The menu as the tile shows it.
fn open(ctx: &mut Context, screen: Rect, _: &mut ()) {
    let place = Rect::from_center_size(screen.center(), vec2(230.0, 190.0));
    region(ctx, "menu", place, |ui| {
        let menu = MenuButton::new("Sort").icon(Icon::Sliders).show(ui, |ui| {
            for (i, name) in ["Name", "Date", "Size"].iter().enumerate() {
                ui.add(MenuItem::new(name).checked(i == 0));
            }
            ui.separator();
            ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive());
        });
        ui.ctx.set_popup(menu.id, true);
    });
}
