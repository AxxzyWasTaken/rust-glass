use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Glass container",
        Group::Layout,
        "Glass that merges when it comes close and splits when it parts.",
        include_str!("glass_container.rs"),
    )
    .example(Example::over("Split off", split, |_| true))
    .example(Example::over("Drag apart", drag, |_| 46.0))
    .example(Example::over("Union", union, |_| ()))
    .guide("Glass containers")
    .docs("widgets/container/struct.GlassContainer.html")
    .options(crate_source!("container"), "GlassContainer", &[("spacing", "12.0")])
}

fn split(ui: &mut Ui, editing: &mut bool) {
    GlassContainer::new("tools").spacing(24.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.add(Button::icon_only(Icon::Pencil).selected(*editing)).clicked() {
                *editing = !*editing;
            }
            if *editing {
                ui.icon_button(Icon::Copy);
                ui.icon_button(Icon::Trash);
            }
        });
    });
}

fn drag(ui: &mut Ui, distance: &mut f32) {
    let area = ui.allocate_response(vec2(300.0, 90.0), Sense::Drag);
    *distance = (*distance + area.delta.x).clamp(0.0, 200.0);
    let material = ui.ctx.theme.regular;
    GlassContainer::new("drops").spacing(40.0).show(ui, |ui| {
        let left = area.rect.center() - vec2(80.0, 0.0);
        for (i, x) in [0.0, 40.0 + *distance].into_iter().enumerate() {
            let drop = Rect::from_center_size(left + vec2(x, 0.0), vec2(64.0, 64.0));
            ui.glass(Id::new(("drop", i)), drop, Corner::Capsule, material, false);
        }
    });
}

fn union(ui: &mut Ui, _: &mut ()) {
    GlassContainer::new("navigation").show(ui, |ui| {
        ui.horizontal(|ui| {
            // One piece of glass around both buttons, at any distance.
            GlassContainer::union(ui, "arrows", |ui| {
                ui.icon_button(Icon::ChevronLeft);
                ui.icon_button(Icon::ChevronRight);
            });
            ui.space(30.0);
            ui.icon_button(Icon::Search);
        });
    });
}
