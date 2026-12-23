use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Image", Group::Layout, "A view that displays an image.", include_str!("image.rs"))
        .example(Example::over("Corner radius", corners, |a| a.photo))
        .guide("Images and wallpaper")
        .docs("widgets/image/struct.Image.html")
        .options(crate_source!("image"), "Image", &[("corner", "0.0")])
        .function(crate_source!("image"), "image")
}

/// `photo` comes from `ctx.add_image(width, height, rgba)` in `App::setup`.
fn corners(ui: &mut Ui, photo: &mut ImageId) {
    ui.horizontal(|ui| {
        ui.image(*photo, vec2(110.0, 110.0), 18.0);
        ui.add(Image::new(*photo, vec2(110.0, 110.0)).corner(Corner::Capsule));
    });
}
