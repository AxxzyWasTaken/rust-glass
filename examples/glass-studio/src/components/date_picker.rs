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
    .example(Example::card("Week from Sunday", 356.0, from_sunday, |_| Date::new(2027, 3, 18)))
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

fn from_sunday(ui: &mut Ui, date: &mut Date) {
    // An app sets this once, for all of its pickers. The names of the months
    // and days are in it as well.
    let before = ui.ctx.theme.dates;
    ui.ctx.theme.dates = DateStyle { first_weekday: 6, ..DateStyle::DEFAULT };
    ui.add(DatePicker::new(date));
    ui.ctx.theme.dates = before;
}
