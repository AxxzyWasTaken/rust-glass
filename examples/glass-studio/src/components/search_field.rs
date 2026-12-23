use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Search field",
        Group::Text,
        "A text field for searching or filtering content.",
        include_str!("search_field.rs"),
    )
    .example(Example::card("Filter", 320.0, filter, |_| "ma".to_string()))
    .guide("Widgets")
    .docs("ui/struct.Ui.html#method.search_field")
    .function(crate_source!("text_edit"), "search_field")
}

const CITIES: [&str; 5] = ["Lima", "Madrid", "Manila", "Oslo", "Panama City"];

fn filter(ui: &mut Ui, query: &mut String) {
    ui.search_field(query, "Search cities");
    let wanted = query.to_lowercase();
    for city in CITIES.iter().filter(|c| c.to_lowercase().contains(&wanted)) {
        ui.label(city);
    }
}
