use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Text field",
        Group::Text,
        "A control for entering and editing text.",
        include_str!("text_field.rs"),
    )
    .example(Example::card("Single line", 340.0, one_line, |_| Account::default()))
    .example(Example::card("Multiline", 340.0, notes, |_| "Glass bends the light at its edge.".to_string()))
    .also(&["input", "text area"])
    .guide("Widgets")
    .docs("widgets/text_edit/struct.TextEdit.html")
    .options(
        crate_source!("text_edit"),
        "TextEdit",
        &[
            ("frameless", "off"),
            ("style", "theme body size"),
            ("hint", "none"),
            ("icon", "none"),
            ("password", "off"),
            ("rows", "1"),
            ("width", "available width"),
            ("search", "off"),
        ],
    )
    .function(crate_source!("text_edit"), "text_edit")
}

#[derive(Default)]
struct Account {
    name: String,
    password: String,
}

fn one_line(ui: &mut Ui, account: &mut Account) {
    ui.add(TextEdit::new(&mut account.name).hint("Name").icon(Icon::User));
    ui.add(TextEdit::new(&mut account.password).hint("Password").password());
}

fn notes(ui: &mut Ui, notes: &mut String) {
    ui.add(TextEdit::new(notes).hint("Notes").rows(4));
    ui.caption(&format!("{} characters", notes.chars().count()));
}
