use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Link", Group::Buttons, "A control that navigates to a URL.", include_str!("link.rs"))
        .example(Example::card("Links", 320.0, links, |_| ()))
        .also(&["hyperlink"])
        .guide("Keyboard, clipboard and links")
        .docs("ui/struct.Ui.html#method.link")
        .function(crate_source!("button"), "link")
        .function(crate_source!("button"), "hyperlink")
}

fn links(ui: &mut Ui, _: &mut ()) {
    ui.hyperlink("Read the guide", "https://docs.rs/rust-glass/latest/rust_glass/guide/");
    if ui.link("Show details").clicked() {
        ui.ctx.toast(Some(Icon::Info), "Version 1.0");
    }
}
