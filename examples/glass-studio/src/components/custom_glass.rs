use rust_glass::prelude::*;
use rust_glass::widgets::press::PressEffect;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Glass effect",
        Group::Layout,
        "A glass material in any shape, for custom views and controls.",
        include_str!("custom_glass.rs"),
    )
    .example(Example::over("Custom button", own_button, |_| 0))
    .example(Example::over("Materials", materials, |_| ()))
    .also(&["custom glass", "material"])
    .guide("Custom painting and your own widgets")
    .docs("material/struct.Glass.html")
    .options(
        crate_source!("../material"),
        "Glass",
        &[
            ("id", "widget id"),
            ("presence", "1.0"),
            ("glow", "none"),
            ("fuse", "12.0"),
            ("darkness", "theme.dark"),
        ],
    )
}

fn own_button(ui: &mut Ui, count: &mut u32) {
    let button = ui.allocate_response(vec2(150.0, 90.0), Sense::Click);
    let mut glass = Glass::new(button.rect, Corner::Radius(30.0), ui.ctx.theme.regular);
    // Swells and glows under the pointer while it is pressed.
    PressEffect::update(ui.ctx, &button, 1.0).apply(&mut glass);
    let surface = ui.ctx.prepare_glass(button.id, &mut glass, false).surface();
    let label = ui.layout_text(&count.to_string(), &TextStyle::new(28.0).weight(Weight::Semibold));
    let mut painter = ui.painter();
    painter.glass(&glass);
    painter.text_centered(button.rect, &label, surface.text_color(), 1.0);
    if button.clicked() {
        *count += 1;
    }
}

fn materials(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.spacing = 20.0;
        let materials = [Material::REGULAR, Material::CLEAR, Material::THICK, Material::LENS];
        for (i, material) in materials.into_iter().enumerate() {
            let place = ui.allocate(vec2(72.0, 72.0));
            ui.glass(Id::new(("material", i)), place, Corner::Capsule, material, false);
        }
    });
}
