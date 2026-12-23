use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Time picker",
        Group::Menus,
        "Picks an hour and a minute on wheels.",
        include_str!("time_picker.rs"),
    )
    .example(Example::card("Time", 300.0, time, |_| Time::new(17, 5)))
    .example(Example::card("Every 15 minutes", 300.0, quarters, |_| Time::new(9, 30)))
    .tile_width(440.0)
    .height(300.0)
    .guide("Widgets")
    .docs("widgets/date_picker/struct.TimePicker.html")
    .options(crate_source!("date_picker"), "TimePicker", &[("minute_step", "1")])
}

fn time(ui: &mut Ui, time: &mut Time) {
    ui.add(TimePicker::new(time));
}

fn quarters(ui: &mut Ui, start: &mut Time) {
    ui.add(TimePicker::new(start).minute_step(15));
}
