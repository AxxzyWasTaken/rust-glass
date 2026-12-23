use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Page dots",
        Group::Selection,
        "Shows which of a few pages is open, and moves between them.",
        include_str!("page_dots.rs"),
    )
    .example(Example::over("Pages", pages, |_| 1))
    .example(Example::over("First icon", first_icon, |_| 0))
    .guide("Widgets")
    .docs("widgets/page_dots/struct.PageDots.html")
    .options(
        crate_source!("page_dots"),
        "PageDots",
        &[("first_icon", "a dot"), ("material", "theme.regular")],
    )
}

fn pages(ui: &mut Ui, page: &mut usize) {
    ui.add(PageDots::new(page, 5));
}

fn first_icon(ui: &mut Ui, page: &mut usize) {
    ui.add(PageDots::new(page, 4).first_icon(Icon::Location));
}
