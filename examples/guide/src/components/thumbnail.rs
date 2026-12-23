use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Thumbnail",
        Group::Layout,
        "A small live picture of a whole window, as on the tiles of this guide.",
        include_str!("thumbnail.rs"),
    )
    .example(Example::over("Overview", overview, |_| ()))
    .guide("Images and wallpaper")
    .docs("widgets/thumbnail/struct.Thumbnail.html")
    .options(crate_source!("thumbnail"), "Thumbnail", &[("corner", "0.0")])
}

fn overview(ui: &mut Ui, _: &mut ()) {
    let window = vec2(480.0, 300.0);
    let card = ui.allocate_response(vec2(256.0, 160.0), Sense::Click);
    Thumbnail::new("page", window).corner(16.0).show(ui, card.rect, |ctx| {
        // The content has a window of its own.
        let screen = ctx.screen;
        let page = ctx.theme.background_color();
        ctx.background().fill(screen, 0.0, page);
        region(ctx, "page", screen.shrink(24.0), |ui| {
            ui.heading("Summary");
            ui.progress(0.6);
            ui.prominent_button("Continue");
        });
    });
    if card.clicked() {
        ui.ctx.toast(None, "Open the page");
    }
}
