use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Gauge", Group::Feedback, "A level within a range, as a ring.", include_str!("gauge.rs"))
        .example(Example::card("Levels", 300.0, levels, |_| ()))
        .guide("Widgets")
        .docs("widgets/progress/struct.Gauge.html")
        .options(
            crate_source!("progress"),
            "Gauge",
            &[
                ("size", "64.0"),
                ("tint", "Color::GREEN"),
                ("thickness", "11 percent of the size"),
                ("label_size", "22 percent of the size"),
                ("label_padding", "9 percent of the size"),
            ],
        )
}

fn levels(ui: &mut Ui, _: &mut ()) {
    ui.horizontal_centered(|ui| {
        ui.spacing = 20.0;
        ui.add(Gauge::new(0.72, "72 %").size(80.0));
        ui.add(Gauge::new(0.35, "CPU").size(80.0).tint(Color::ORANGE).thickness(5.0));
    });
}
