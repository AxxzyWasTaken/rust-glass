use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Combo box",
        Group::Menus,
        "A control for selecting one option from a list that opens in a menu.",
        include_str!("combo_box.rs"),
    )
    .example(Example::over("Language", language, |_| 1))
    .also(&["pop-up button", "select", "dropdown"])
    .guide("Widgets")
    .docs("widgets/menu/struct.ComboBox.html")
    .options(crate_source!("menu"), "ComboBox", &[("width", "180.0")])
}

const LANGUAGES: [&str; 6] = ["Deutsch", "English", "Español", "Français", "Italiano", "Português"];

fn language(ui: &mut Ui, language: &mut usize) {
    if ComboBox::new(language, &LANGUAGES).width(200.0).show(ui) {
        ui.ctx.toast(None, LANGUAGES[*language]);
    }
}
