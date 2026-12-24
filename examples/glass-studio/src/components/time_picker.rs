use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Time picker",
        Group::Menus,
        "A control for selecting an hour and a minute.",
        include_str!("time_picker.rs"),
    )
    .example(Example::card("Basic", 300.0, time, |_| Time::new(17, 5)))
    .example(Example::card("Minute interval", 300.0, quarters, |_| Time::new(9, 30)))
    .example(Example::card("12-hour clock", 300.0, twelve_hours, |_| Time::new(17, 5)))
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

fn twelve_hours(ui: &mut Ui, start: &mut Time) {
    // An app sets this once, for all of its pickers.
    let before = ui.ctx.theme.dates;
    ui.ctx.theme.dates = DateStyle { twelve_hour: true, ..DateStyle::DEFAULT };
    ui.add(TimePicker::new(start));
    ui.ctx.theme.dates = before;
}
