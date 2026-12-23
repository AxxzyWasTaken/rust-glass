use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Radio", Group::Selection, "Picks one of a few options.", include_str!("radio.rs"))
        .example(Example::card("Options", 300.0, options, |_| Quality::High))
        .guide("Widgets")
        .docs("widgets/checkbox/struct.Radio.html")
        .options(crate_source!("checkbox"), "Radio", &[])
        .function(crate_source!("checkbox"), "radio")
}

#[derive(PartialEq)]
enum Quality {
    Low,
    High,
    Lossless,
}

fn options(ui: &mut Ui, quality: &mut Quality) {
    ui.radio(quality, Quality::Low, "Low");
    ui.radio(quality, Quality::High, "High");
    ui.radio(quality, Quality::Lossless, "Lossless");
}
