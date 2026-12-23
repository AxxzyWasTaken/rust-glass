use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Progress bar",
        Group::Feedback,
        "How much of a task is done.",
        include_str!("progress_bar.rs"),
    )
    .example(Example::card("Download", 320.0, download, |_| 0.4))
    .example(Example::card("Styled", 320.0, styled, |_| ()))
    .guide("Widgets")
    .docs("widgets/progress/struct.ProgressBar.html")
    .options(
        crate_source!("progress"),
        "ProgressBar",
        &[("height", "6.0"), ("tint", "theme.accent"), ("track", "from the theme")],
    )
    .function(crate_source!("progress"), "progress")
}

fn download(ui: &mut Ui, done: &mut f32) {
    ui.label("Downloading");
    ui.progress(*done);
    if ui.add(Button::new("Next part").small()).clicked() {
        *done = if *done >= 1.0 { 0.0 } else { (*done + 0.2).min(1.0) };
    }
}

fn styled(ui: &mut Ui, _: &mut ()) {
    ui.add(ProgressBar::new(0.7).height(4.0).tint(Color::GREEN));
    ui.add(ProgressBar::new(0.3).height(12.0).tint(Color::ORANGE).track(Color::ORANGE.alpha(0.2)));
}
