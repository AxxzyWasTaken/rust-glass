use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Table",
        Group::Lists,
        "A container that arranges data in rows and columns.",
        include_str!("table.rs"),
    )
    .example(Example::card("Files", 420.0, files, |_| ()))
    .guide("Widgets")
    .docs("widgets/list/fn.table.html")
    .function(crate_source!("list"), "table")
}

fn files(ui: &mut Ui, _: &mut ()) {
    let row = |cells: [&str; 3]| cells.map(String::from).to_vec();
    let rows = [
        row(["main.rs", "4 KB", "Today"]),
        row(["theme.rs", "2 KB", "Yesterday"]),
        row(["icon.png", "18 KB", "12 March"]),
    ];
    table(ui, &["Name", "Size", "Changed"], &rows);
}
