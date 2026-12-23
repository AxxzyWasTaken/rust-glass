use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Toggle",
        Group::Selection,
        "A control that toggles between on and off states.",
        include_str!("toggle.rs"),
    )
    .example(Example::card("Basic", 300.0, switches, |_| Switches { wifi: true, plane: false }))
    .example(Example::card("Tint and size", 300.0, styled, |_| [true, true]))
    .also(&["switch"])
    .guide("Widgets")
    .docs("widgets/toggle/struct.Toggle.html")
    .options(
        crate_source!("toggle"),
        "Toggle",
        &[("label", "none"), ("tint", "Color::GREEN"), ("scale", "1.0")],
    )
    .function(crate_source!("toggle"), "toggle")
}

struct Switches {
    wifi: bool,
    plane: bool,
}

fn switches(ui: &mut Ui, state: &mut Switches) {
    if ui.toggle(&mut state.wifi, "Wi-Fi").changed() {
        ui.ctx.toast(Some(Icon::Wifi), if state.wifi { "Wi-Fi on" } else { "Wi-Fi off" });
    }
    ui.toggle(&mut state.plane, "Airplane mode");
}

fn styled(ui: &mut Ui, on: &mut [bool; 2]) {
    ui.add(Toggle::new(&mut on[0]).label("Orange").tint(Color::ORANGE));
    ui.add(Toggle::new(&mut on[1]).label("Larger").scale(1.4));
}
