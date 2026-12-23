use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Wheel picker",
        Group::Menus,
        "Picks from lists that turn like wheels, one or more side by side.",
        include_str!("wheel_picker.rs"),
    )
    .example(Example::card("Timer", 320.0, timer, |_| Timer { minutes: 5, seconds: 30 }))
    .tile_width(440.0)
    .height(300.0)
    .guide("Widgets")
    .docs("widgets/wheel_picker/struct.WheelPicker.html")
    .options(crate_source!("wheel_picker"), "WheelPicker", &[("column", "no columns")])
    .options(crate_source!("wheel_picker"), "WheelColumn", &[("wraps", "off"), ("label", "none")])
}

struct Timer {
    minutes: usize,
    seconds: usize,
}

fn timer(ui: &mut Ui, timer: &mut Timer) {
    let number = |i: usize| i.to_string();
    ui.add(
        WheelPicker::new()
            .column(WheelColumn::new(&mut timer.minutes, 60, number).label("min").wraps())
            .column(WheelColumn::new(&mut timer.seconds, 60, number).label("sec").wraps()),
    );
}
