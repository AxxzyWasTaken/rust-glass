//! Drives an app without a window: opens its pages, presses and drags
//! widgets, and saves what it shows. Widgets are found through the
//! rectangles the pages mark, so the scripts keep working when the layout
//! changes.

use rust_glass::headless::Headless;
use rust_glass::input::{Event, Key};
use rust_glass::prelude::*;

use crate::{Backdrop, Marks};

pub const DT: f32 = 1.0 / 60.0;

/// Wallpapers by index into `art::WALLPAPERS`.
pub const DUNES: usize = 0;
pub const PETALS: usize = 1;
pub const AURORA: usize = 2;
pub const RIBBONS: usize = 3;
pub const GRID: usize = 4;
/// The first of the photo wallpapers.
pub const PHOTOS: usize = 6;

/// An app made of pages that a [`Rig`] can open one by one.
pub trait Pages: App + Sized {
    type Page: Copy;
    fn create() -> Self;
    /// Every page, in the order it is rendered.
    fn pages() -> Vec<Self::Page>;
    fn title(page: Self::Page) -> String;
    /// The wallpaper the page is rendered on.
    fn wallpaper(page: Self::Page) -> usize;
    fn go(&mut self, page: Self::Page);
    fn backdrop(&mut self) -> &mut Backdrop;
    fn marks(&self) -> &Marks;
}

/// The quality step of headless renders, from `--quality`.
fn quality() -> Option<Quality> {
    Some(match crate::flag("--quality")?.as_str() {
        "full" => Quality::Full,
        "reduced" => Quality::Reduced,
        "low" => Quality::Low,
        _ => Quality::Auto,
    })
}

/// A headless app with helpers to drive it.
pub struct Rig<A> {
    pub host: Headless,
    pub app: A,
}

impl<A: Pages> Rig<A> {
    pub fn new(width: u32, height: u32, pixels_per_point: f32) -> Result<Self, String> {
        let mut host = Headless::new(width, height, pixels_per_point)?;
        if let Some(q) = quality() {
            host.ctx.quality = q;
        }
        let mut app = A::create();
        app.setup(&mut host.ctx);
        Ok(Self { host, app })
    }

    pub fn step(&mut self, events: &[Event]) {
        self.host.step(&mut self.app, DT as f64, events);
    }

    pub fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.step(&[]);
        }
    }

    pub fn settle(&mut self, seconds: f64) {
        self.host.settle(&mut self.app, seconds);
    }

    /// Opens `page` on `wallpaper` with the pointer outside the window.
    pub fn open(&mut self, page: A::Page, wallpaper: usize) {
        // Closes what the page before has open.
        self.step(&[Event::PointerUp, Event::Key(Key::Escape)]);
        self.app.go(page);
        self.app.backdrop().wallpaper = wallpaper;
        self.step(&[Event::PointerMoved(vec2(-50.0, -50.0))]);
        self.settle(1.5);
    }

    pub fn mark(&self, name: &str) -> Vec2 {
        self.rect(name).center()
    }

    pub fn rect(&self, name: &str) -> Rect {
        self.app.marks().rect(name)
    }

    /// Where the thumb of the marked slider sits at `value`, from 0 to 1.
    pub fn slider_point(&self, name: &str, value: f32) -> Vec2 {
        let rect = self.rect(name);
        // The thumb is 37 points wide and travels inside the track.
        vec2(rect.min.x + 18.5 + (rect.width() - 37.0) * value, rect.center().y)
    }

    pub fn move_to(&mut self, at: Vec2) {
        self.step(&[Event::PointerMoved(at)]);
    }

    pub fn press(&mut self, at: Vec2) {
        self.move_to(at);
        self.step(&[Event::PointerDown]);
    }

    pub fn click(&mut self, at: Vec2) {
        self.press(at);
        self.step(&[Event::PointerUp]);
    }

    /// Moves the held pointer from `from` to `to` in `frames` eased steps.
    pub fn drag(&mut self, from: Vec2, to: Vec2, frames: usize) {
        for i in 1..=frames {
            let t = i as f32 / frames as f32;
            self.move_to(from.lerp(to, t * t * (3.0 - 2.0 * t)));
        }
    }

    /// Scrolls the page until the marked widget is in the upper part of the
    /// window.
    pub fn reveal(&mut self, name: &str) {
        let below = self.mark(name).y - self.host.ctx.screen.height() * 0.4;
        if below > 0.0 {
            let over = vec2(self.mark(name).x, self.host.ctx.screen.height() * 0.5);
            self.scroll(over, below);
        }
    }

    pub fn scroll(&mut self, over: Vec2, amount: f32) {
        self.move_to(over);
        self.step(&[Event::Scroll(vec2(0.0, -amount))]);
        self.settle(1.5);
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let (width, height) = self.size();
        image::save_buffer(path, &self.host.pixels(), width, height, image::ColorType::Rgba8)
            .map_err(|e| e.to_string())
    }

    pub fn size(&self) -> (u32, u32) {
        let screen = self.host.ctx.screen.size() * self.host.ctx.pixels_per_point;
        (screen.x.round() as u32, screen.y.round() as u32)
    }

    /// Saves every page as `page_NN.png` in `dir`, and returns the timings.
    pub fn report(&mut self, dir: &str) -> Result<String, String> {
        let mut report = format!("{} at 1770 x 1170\n", self.host.describe());
        for (i, page) in A::pages().into_iter().enumerate() {
            self.open(page, A::wallpaper(page));
            // Average over steady frames.
            let (mut ui_ms, mut encode_ms) = (0.0, 0.0);
            for _ in 0..30 {
                self.step(&[]);
                ui_ms += self.host.info.ui_ms / 30.0;
                encode_ms += self.host.info.encode_ms / 30.0;
            }
            let gpu = self.host.info.gpu;
            let gpu_ms = gpu.gpu_ms.map_or("n/a".to_string(), |ms| format!("{ms:.2}"));
            report += &format!(
                "{:<20} ui {ui_ms:.2} ms, encode {encode_ms:.2} ms, gpu {gpu_ms} ms, {} passes, {} glass, {} shapes, {} kpx captured, {} kpx redrawn\n",
                A::title(page),
                gpu.passes,
                gpu.glasses,
                gpu.shapes,
                gpu.captured_px / 1000,
                gpu.redrawn_px / 1000
            );
            self.save(&format!("{dir}/page_{i:02}.png"))?;
        }
        Ok(report)
    }
}

/// Checks that frames drawn in part match frames drawn in full: on every page,
/// clicks a few spots, lets the page settle, and compares the picture the
/// partial frames left with a full redraw of the same frame. Writes the
/// difference of each page that differs to `dir` and fails if any does.
pub fn exact<A: Pages>(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::<A>::new(1770, 1170, 1.5)?;
    let screen = rig.host.ctx.screen;
    let spots = [vec2(0.42, 0.3), vec2(0.7, 0.55), vec2(0.5, 0.8)];
    let mut failed = Vec::new();
    for (i, page) in A::pages().into_iter().enumerate() {
        rig.open(page, A::wallpaper(page));
        for s in spots {
            rig.click(screen.min + vec2(screen.width() * s.x, screen.height() * s.y));
            rig.settle(1.5);
        }
        // Both frames at the same time, so content that moves with the
        // clock, such as a spinner, is the same in both.
        rig.host.step(&mut rig.app, 0.0, &[]);
        let partial = rig.host.pixels();
        rig.host.set_full_redraw(true);
        rig.host.step(&mut rig.app, 0.0, &[]);
        let full = rig.host.pixels();
        rig.host.set_full_redraw(false);
        let (mut count, mut worst) = (0u64, 0u8);
        let mut diff = vec![0u8; full.len()];
        for (k, (a, b)) in partial.chunks(4).zip(full.chunks(4)).enumerate() {
            let d = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
            if d > 0 {
                count += 1;
                worst = worst.max(d);
                diff[k * 4..k * 4 + 3].fill(255);
            }
            diff[k * 4 + 3] = 255;
        }
        println!("{:<20} {count:7} px differ, worst {worst}", A::title(page));
        if count > 0 {
            let (width, height) = rig.size();
            image::save_buffer(
                format!("{dir}/exact_{i:02}.png"),
                &diff,
                width,
                height,
                image::ColorType::Rgba8,
            )
            .map_err(|e| e.to_string())?;
            failed.push(A::title(page));
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(format!("partial frames differ on {}", failed.join(", "))) }
}

/// Renders every page at small window sizes, to check that content stays
/// inside its containers when the window is resized.
pub fn sizes<A: Pages>(dir: &str, sizes: &[(u32, u32)]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for &(width, height) in sizes {
        let mut rig = Rig::<A>::new(width, height, 1.0)?;
        for (i, page) in A::pages().into_iter().enumerate() {
            rig.open(page, A::wallpaper(page));
            rig.save(&format!("{dir}/{width}x{height}_{i:02}.png"))?;
        }
    }
    Ok(())
}
