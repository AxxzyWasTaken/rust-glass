use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Date picker",
        Group::Menus,
        "A control for selecting a date from a calendar.",
        include_str!("date_picker.rs"),
    )
    .example(Example::card("Calendar", 356.0, calendar, |_| Date::new(2027, 3, 18)))
    .tile_width(460.0)
    .height(420.0)
    .guide("Widgets")
    .docs("widgets/date_picker/struct.DatePicker.html")
    .options(
        crate_source!("date_picker"),
        "DatePicker",
        &[("today", "none"), ("years", "1900..=2100"), ("tint", "theme.accent")],
    )
}

fn calendar(ui: &mut Ui, date: &mut Date) {
    ui.add(DatePicker::new(date).today(Date::new(2027, 3, 9)));
}
