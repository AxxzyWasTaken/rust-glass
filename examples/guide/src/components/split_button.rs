use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Split button",
        Group::Buttons,
        "A round button that splits into several when it is pressed.",
        include_str!("split_button.rs"),
    )
    .example(Example::over("Attach", attach, |_| ()))
    .guide("Widgets")
    .docs("widgets/button/struct.SplitButton.html")
    .options(crate_source!("button"), "SplitButton", &[])
}

const DROPS: [(Icon, Color); 3] =
    [(Icon::Camera, Color::ORANGE), (Icon::Photo, Color::GREEN), (Icon::Mic, Color::PINK)];

fn attach(ui: &mut Ui, _: &mut ()) {
    if let Some(i) = SplitButton::new(Icon::Plus, &DROPS).show(ui) {
        ui.ctx.toast(Some(DROPS[i].0), DROPS[i].0.name());
    }
}
