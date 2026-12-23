use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Date and time row",
        Group::Menus,
        "A form row for selecting a date and a time.",
        include_str!("date_time_row.rs"),
    )
    .example(Example::card("Event", 370.0, event, |_| Event {
        starts: (Date::new(2027, 3, 18), Time::new(14, 0)),
        ends: Date::new(2027, 3, 19),
    }))
    .tile_width(410.0)
    .height(420.0)
    .also(&["picker"])
    .guide("Widgets")
    .docs("widgets/date_picker/struct.DateTimeRow.html")
    .options(
        crate_source!("date_picker"),
        "DateTimeRow",
        &[
            ("date", "none"),
            ("time", "none"),
            ("today", "none"),
            ("minute_step", "1"),
            ("tint", "theme.accent"),
        ],
    )
}

struct Event {
    starts: (Date, Time),
    ends: Date,
}

fn event(ui: &mut Ui, event: &mut Event) {
    let (date, time) = (&mut event.starts.0, &mut event.starts.1);
    DateTimeRow::new("Starts").date(date).time(time).minute_step(5).show(ui);
    ui.separator();
    DateTimeRow::new("Ends").date(&mut event.ends).show(ui);
}
