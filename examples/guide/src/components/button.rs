use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Button", Group::Buttons, "Runs an action when it is clicked.", include_str!("button.rs"))
        .example(Example::over("Kinds", kinds, |_| ()))
        .example(Example::over("Sizes", sizes, |_| ()))
        .example(Example::over("Icons", icons, |_| false))
        .example(Example::over("Tints", tints, |_| ()))
        .tile_width(360.0)
        .guide("Widgets")
        .docs("widgets/button/struct.Button.html")
        .options(
            crate_source!("button"),
            "Button",
            &[
                ("icon", "none"),
                ("kind", "ButtonKind::Glass"),
                ("prominent", "off"),
                ("clear", "off"),
                ("plain", "off"),
                ("tinted", "off"),
                ("size", "ButtonSize::Regular"),
                ("small", "off"),
                ("large", "off"),
                ("corner", "Corner::Capsule"),
                ("min_width", "0.0"),
                ("width", "fits the label"),
                ("selected", "false"),
                ("id", "from its place"),
            ],
        )
        .function(crate_source!("button"), "button")
        .function(crate_source!("button"), "prominent_button")
        .function(crate_source!("button"), "icon_button")
}

fn kinds(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        if ui.prominent_button("Save").clicked() {
            ui.ctx.toast(Some(Icon::Check), "Saved");
        }
        ui.button("Edit");
        ui.add(Button::new("Clear").clear());
        ui.add(Button::new("Plain").plain());
    });
}

fn sizes(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.add(Button::new("Small").small());
        ui.add(Button::new("Regular"));
        ui.add(Button::new("Large").large());
    });
}

fn icons(ui: &mut Ui, liked: &mut bool) {
    ui.horizontal(|ui| {
        ui.add(Button::new("Share").icon(Icon::Share));
        ui.icon_button(Icon::Plus).on_hover_text(ui, "New item");
        if ui.add(Button::icon_only(Icon::Heart).selected(*liked)).clicked() {
            *liked = !*liked;
        }
    });
}

fn tints(ui: &mut Ui, _: &mut ()) {
    ui.horizontal(|ui| {
        ui.add(Button::new("Delete").icon(Icon::Trash).tinted(Color::RED));
        ui.add(Button::new("Accept").tinted(Color::GREEN));
        ui.add(Button::new("Square").corner(10.0).tinted(Color::INDIGO));
    });
}
