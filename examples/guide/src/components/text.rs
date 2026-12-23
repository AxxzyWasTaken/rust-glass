use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Text", Group::Text, "Titles, body text and captions.", include_str!("text.rs"))
        .example(Example::card("Styles", 380.0, styles, |_| ()))
        .example(Example::card("Your own", 380.0, own, |_| ()))
        .height(290.0)
        .guide("Widgets")
        .docs("text/struct.TextStyle.html")
        .function(crate_source!("../ui"), "heading")
        .function(crate_source!("../ui"), "subheading")
        .function(crate_source!("../ui"), "strong")
        .function(crate_source!("../ui"), "label")
        .function(crate_source!("../ui"), "secondary")
        .function(crate_source!("../ui"), "caption")
        .function(crate_source!("../ui"), "styled_text")
        .options(
            crate_source!("../text"),
            "TextStyle",
            &[
                ("truncate", "wraps"),
                ("weight", "Weight::Regular"),
                ("mono", "off"),
                ("wrap", "the width left"),
                ("align", "TextAlign::Start"),
            ],
        )
}

fn styles(ui: &mut Ui, _: &mut ()) {
    ui.heading("Heading");
    ui.subheading("Subheading");
    ui.strong("Strong");
    ui.label("Body text wraps at the width of its layout.");
    ui.secondary("Less important");
    ui.caption("Caption");
}

fn own(ui: &mut Ui, _: &mut ()) {
    let color = ui.ctx.theme.accent;
    ui.styled_text("Large", TextStyle::new(34.0).weight(Weight::Bold), color);
    let text = ui.surface.text_color();
    ui.styled_text("let glass = true;", TextStyle::new(14.0).mono(), text);
    ui.styled_text("Centered", TextStyle::new(17.0).align(TextAlign::Center), text);
}
