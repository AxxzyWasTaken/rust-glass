use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Segmented",
        Group::Selection,
        "Switches between a few views or options that are all visible.",
        include_str!("segmented.rs"),
    )
    .example(Example::over("Equal", equal, |_| 1))
    .example(Example::over("Fitted", fitted, |_| 0))
    .guide("Widgets")
    .docs("widgets/segmented/struct.Segmented.html")
    .options(
        crate_source!("segmented"),
        "Segmented",
        &[
            ("width", "fits the labels"),
            ("scale", "1.0"),
            ("thumb_color", "from the theme"),
            ("track_color", "from the theme"),
            ("fit", "off"),
        ],
    )
    .function(crate_source!("segmented"), "segmented")
}

fn equal(ui: &mut Ui, range: &mut usize) {
    ui.segmented(range, &["Day", "Week", "Month"]);
}

fn fitted(ui: &mut Ui, filter: &mut usize) {
    ui.add(Segmented::new(filter, &["All", "Photos", "Shared with you"]).fit());
}
