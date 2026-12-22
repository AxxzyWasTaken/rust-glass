use rust_glass::paint::Painter;
use rust_glass::prelude::*;

use super::{Marks, hint, section};

pub struct State {
    sort_by_date: bool,
    folder: usize,
    size: usize,
    /// Hours and minutes of a timer.
    timer: (usize, usize),
    color: Color,
}

impl Default for State {
    fn default() -> Self {
        Self { sort_by_date: false, folder: 0, size: 1, timer: (1, 30), color: Color::INDIGO }
    }
}

pub fn show(state: &mut State, marks: &mut Marks, ui: &mut Ui) {
    section(ui, "Menus", |ui| {
        hint(ui, "The button turns into the menu. Press, slide to an item and release to pick it.");
        ui.horizontal(|ui| {
            let mut close = false;
            let options = MenuButton::new("Options").icon(Icon::Sliders).show(ui, |ui| {
                close |= ui.add(MenuItem::new("New Folder").icon(Icon::Folder).shortcut("Ctrl N")).clicked();
                close |= ui.add(MenuItem::new("Duplicate").icon(Icon::Copy).shortcut("Ctrl D")).clicked();
                close |= ui.add(MenuItem::new("Share").icon(Icon::Share)).clicked();
                let moves = MenuItem::new("Move to").icon(Icon::Folder).submenu(ui, |ui| {
                    close |= ui.add(MenuItem::new("New Folder").icon(Icon::Plus)).clicked();
                    ui.separator();
                    let folders =
                        [(Icon::Mail, "Inbox"), (Icon::Layers, "Archive"), (Icon::Star, "Favorites")];
                    for (i, (icon, name)) in folders.into_iter().enumerate() {
                        if ui.add(MenuItem::new(name).icon(icon).checked(state.folder == i)).clicked() {
                            state.folder = i;
                            close = true;
                        }
                    }
                });
                marks.set("move submenu", moves.rect);
                ui.separator();
                for (by_date, name) in [(false, "Sort by Name"), (true, "Sort by Date")] {
                    if ui.add(MenuItem::new(name).checked(state.sort_by_date == by_date)).clicked() {
                        state.sort_by_date = by_date;
                        close = true;
                    }
                }
                ui.separator();
                close |= ui.add(MenuItem::new("Delete").icon(Icon::Trash).destructive()).clicked();
            });
            marks.set("options menu", options.rect);
            if close {
                ui.ctx.set_popup(options.id, false);
            }

            let mut close = false;
            let more = MenuButton::new("").icon(Icon::Ellipsis).menu_width(180.0).show(ui, |ui| {
                for (icon, name) in
                    [(Icon::Heart, "Favorite"), (Icon::Download, "Download"), (Icon::Link, "Copy Link")]
                {
                    close |= ui.add(MenuItem::new(name).icon(icon)).clicked();
                }
            });
            if close {
                ui.ctx.set_popup(more.id, false);
            }
        });
    });

    section(ui, "Combo box", |ui| {
        ComboBox::new(&mut state.size, &["Small", "Medium", "Large", "Extra Large"]).width(190.0).show(ui);
    });

    section(ui, "Wheel picker", |ui| {
        hint(
            ui,
            "Drag or throw a wheel, or click a row. The calendar and the clock are on the Calendar page.",
        );
        ui.with_max_width(340.0, |ui| {
            let (hours, minutes) = (&mut state.timer.0, &mut state.timer.1);
            ui.add(
                WheelPicker::new()
                    .column(WheelColumn::new(hours, 24, |i| format!("{i} h")).wraps().label("Hours"))
                    .column(WheelColumn::new(minutes, 60, |i| format!("{i} min")).wraps().label("Minutes")),
            );
        });
    });

    section(ui, "Color picker", |ui| {
        ui.horizontal(|ui| {
            let well = ui.color_picker(&mut state.color);
            marks.set("color well", well.rect);
            let hex = format!("#{:06X}", state.color.to_hex());
            ui.label(&hex);
            let tinted = ui.add(Button::new("Tinted with it").tinted(state.color));
            marks.set("tinted button", tinted.rect);
        });
    });

    section(ui, "Context menu", |ui| {
        hint(ui, "Right click the card.");
        let rect = ui.allocate(vec2(ui.available_width().min(420.0), 120.0));
        let id = ui.make_id("context menu card");
        let response = ui.interact(id, rect, Sense::Click);
        marks.set("context card", rect);
        let other = Color::from_hsv(state.color.to_hsv().0 + 0.12, 0.7, 0.9);
        ui.painter().gradient(rect, 22.0, state.color, other, vec2(0.7, 0.7));
        context_menu(ui.ctx, &response, 200.0, |ui| {
            ui.add(MenuItem::new("Open").icon(Icon::Window));
            ui.add(MenuItem::new("Rename").icon(Icon::Pencil));
            ui.add(MenuItem::new("Move to Trash").icon(Icon::Trash).destructive());
        });
    });

    section(ui, "Lifted out of the page", |ui| {
        hint(
            ui,
            "Right click the address, or hold it with a finger. The bar rises and its menu grows out of it.",
        );
        let rect = ui.allocate(vec2(ui.available_width().min(260.0), 48.0));
        let id = ui.make_id("address bar");
        let response = ui.interact(id, rect, Sense::Click);
        marks.set("address bar", rect);
        let glass = Glass::new(rect, Corner::Capsule, ui.ctx.theme.regular);
        let color = ui.surface.text_color();
        let name = ui.layout_text("example.com", &TextStyle::new(16.0).weight(Weight::Medium));
        let bar = |p: &mut Painter, at: Rect| {
            p.glass(&glass);
            p.icon(vec2(at.min.x + 24.0, at.center().y), 18.0, Icon::Filter, color);
            p.icon(vec2(at.max.x - 24.0, at.center().y), 18.0, Icon::Star, color);
            p.text(at.center() - name.size * 0.5, &name, color);
        };
        if !ContextMenu::shown(ui.ctx, &response) {
            bar(&mut ui.painter(), rect);
        }
        let mut done = false;
        ContextMenu::new(&response).lift(bar).show(ui.ctx, |ui| {
            for (icon, label) in [(Icon::Share, "Share"), (Icon::Link, "Copy"), (Icon::Mic, "Voice Search")] {
                done |= ui.add(MenuItem::new(label).icon(icon)).clicked;
            }
            ui.separator();
            done |= ui.add(MenuItem::new("Close Tab").icon(Icon::Close).destructive()).clicked;
        });
        if done {
            ContextMenu::close(ui.ctx, &response);
        }
    });
}
