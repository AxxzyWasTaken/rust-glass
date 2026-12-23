use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Page control",
        Group::Bars,
        "A control that indicates the current page and moves between pages.",
        include_str!("page_dots.rs"),
    )
    .example(Example::over("Basic", pages, |_| 1))
    .example(Example::over("Leading icon", first_icon, |_| 0))
    .also(&["page dots", "pagination"])
    .guide("Widgets")
    .docs("widgets/page_dots/struct.PageDots.html")
    .options(
        crate_source!("page_dots"),
        "PageDots",
        &[("first_icon", "dot"), ("material", "theme.regular")],
    )
}

fn pages(ui: &mut Ui, page: &mut usize) {
    ui.add(PageDots::new(page, 5));
}

fn first_icon(ui: &mut Ui, page: &mut usize) {
    ui.add(PageDots::new(page, 4).first_icon(Icon::Location));
}
