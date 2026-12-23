//! The wallpaper behind an example app, and the settings that go with it.

use rust_glass::prelude::*;

use crate::art;

/// Light, dark, or following the wallpaper.
#[derive(Clone, Copy, PartialEq)]
enum Appearance {
    Auto,
    Light,
    Dark,
}

pub struct Backdrop {
    /// Index into [`art::WALLPAPERS`], or `art::WALLPAPERS.len()` for an
    /// image dropped on the window.
    pub wallpaper: usize,
    /// 0 follows the wallpaper, 1 is light and 2 dark.
    pub appearance: usize,
    shown: Option<usize>,
    image: Option<ImageId>,
    aspect: f32,
    dropped: Option<(Vec<u8>, u32, u32)>,
}

impl Backdrop {
    pub fn new(wallpaper: usize) -> Self {
        Self { wallpaper, appearance: 0, shown: None, image: None, aspect: 1.5, dropped: None }
    }

    fn appearance(&self) -> Appearance {
        [Appearance::Auto, Appearance::Light, Appearance::Dark][self.appearance.min(2)]
    }

    /// The wallpaper as an image, once it was drawn.
    pub fn image(&self) -> Option<ImageId> {
        self.image
    }

    /// The part of the wallpaper that covers a rectangle of `size` and keeps
    /// the proportions of the image.
    pub fn cover(&self, size: Vec2) -> Rect {
        let aspect = size.x / size.y.max(1.0);
        let (u, v) =
            if aspect > self.aspect { (1.0, self.aspect / aspect) } else { (aspect / self.aspect, 1.0) };
        Rect::from_center_size(vec2(0.5, 0.5), vec2(u, v))
    }

    /// Draws the wallpaper behind everything, covering the window, and sets
    /// the light or dark appearance.
    pub fn draw(&mut self, ctx: &mut Context) {
        let new_image = if let Some((pixels, width, height)) = self.dropped.take() {
            self.wallpaper = art::WALLPAPERS.len();
            Some((pixels, width, height))
        } else if self.shown != Some(self.wallpaper) && self.wallpaper < art::WALLPAPERS.len() {
            Some(art::WALLPAPERS[self.wallpaper].pixels())
        } else {
            None
        };
        if let Some((pixels, width, height)) = new_image {
            if let Some(old) = self.image.take() {
                ctx.remove_image(old);
            }
            self.image = Some(ctx.add_image(width, height, pixels));
            self.aspect = width as f32 / height as f32;
            self.shown = Some(self.wallpaper);
        }

        let wallpaper_is_dark = art::WALLPAPERS.get(self.wallpaper).is_some_and(|w| w.dark);
        ctx.theme.dark = match self.appearance() {
            Appearance::Auto => wallpaper_is_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        };

        let Some(image) = self.image else { return };
        let size = ctx.screen.size();
        let uv = self.cover(size);
        // The scene is slightly larger than the window, so glass at the edge
        // has something to bend. Stretch the image into that border too.
        let border = vec2(64.0, 64.0);
        let rect = Rect { min: ctx.screen.min, max: ctx.screen.max + border };
        let grow = vec2(uv.width() * border.x / size.x.max(1.0), uv.height() * border.y / size.y.max(1.0));
        let uv = Rect { min: uv.min, max: uv.max + grow };
        ctx.background().image(rect, 0.0, image, uv, Color::WHITE);
    }

    /// The settings of the footer of a sidebar: how tinted glass is, the
    /// appearance and the wallpaper.
    pub fn settings(&mut self, ui: &mut Ui) {
        ui.caption("Glass: clear to tinted");
        let mut tint = ui.ctx.theme.glass_tint;
        if ui.slider(&mut tint, 0.0..=1.0).changed() {
            ui.ctx.theme.glass_tint = tint;
        }
        ui.caption("Appearance");
        let width = ui.available_width();
        ui.add(Segmented::new(&mut self.appearance, &["Auto", "Light", "Dark"]).width(width));
        ui.caption("Wallpaper");
        let mut names: Vec<&str> = art::WALLPAPERS.iter().map(|w| w.name).collect();
        if self.wallpaper == art::WALLPAPERS.len() {
            names.push("Dropped image");
        }
        ComboBox::new(&mut self.wallpaper, &names).width(width).show(ui);
    }

    /// The images are gone from the GPU, see [`App::images_lost`].
    pub fn images_lost(&mut self) {
        // The pixels of a dropped image are not kept.
        (self.image, self.shown) = (None, None);
        if self.wallpaper >= art::WALLPAPERS.len() {
            self.wallpaper = 0;
        }
    }

    /// Makes an image dropped on the window the wallpaper.
    pub fn file_dropped(&mut self, ctx: &mut Context, path: &std::path::Path) {
        match image::open(path) {
            Ok(image) => {
                let image = image.resize(2400, 2400, image::imageops::FilterType::Triangle).to_rgba8();
                let (width, height) = image.dimensions();
                self.dropped = Some((image.into_raw(), width, height));
            }
            Err(e) => ctx.toast(Some(Icon::Warning), format!("Cannot open image: {e}")),
        }
        ctx.request_repaint();
    }
}
