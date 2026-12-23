use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Settings row",
        Group::Lists,
        "A form row with a label, an icon and a control.",
        include_str!("settings_row.rs"),
    )
    .example(Example::card("Network", 360.0, network, |_| Network { wifi: true, sound: 0.6 }))
    .tile_width(400.0)
    .also(&["form"])
    .guide("Widgets")
    .docs("widgets/list/struct.SettingsRow.html")
    .options(crate_source!("list"), "SettingsRow", &[("icon", "none")])
}

struct Network {
    wifi: bool,
    sound: f32,
}

fn network(ui: &mut Ui, state: &mut Network) {
    SettingsRow::new("Wi-Fi").icon(Icon::Wifi, Color::BLUE).show(ui, |ui| {
        ui.add(Toggle::new(&mut state.wifi));
    });
    ui.separator();
    SettingsRow::new("Sound").icon(Icon::Volume, Color::PINK).show(ui, |ui| {
        ui.add(Slider::new(&mut state.sound, 0.0..=1.0).width(150.0));
    });
    ui.separator();
    SettingsRow::new("Bluetooth").icon(Icon::Bluetooth, Color::INDIGO).show(ui, |ui| {
        ui.secondary("Off");
    });
}
