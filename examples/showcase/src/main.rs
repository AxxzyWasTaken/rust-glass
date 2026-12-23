//! Every widget of rust-glass in one app.
//!
//! ```text
//! cargo run --release -p showcase
//! cargo run --release -p showcase -- --capture captures
//! cargo run --release -p showcase -- --preview captures/preview
//! ```
//!
//! `--capture DIR` renders every page to PNG without a window and prints
//! timings. `--preview DIR` renders the pictures and clips of the preview
//! folder. `--motion DIR` renders drops, presses and the album view frame by
//! frame, and `--only a,b` limits it to the clips named. `--quality full|reduced|low` renders them at that quality step.
//! `--sizes DIR` renders every page at small window sizes, to check that
//! content stays inside its containers.
//! `--bench FILE` writes the frame budget, and `--compare BASE HEAD`
//! fails when HEAD is more than 15 percent over the budget of BASE.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bench;
mod capture;
mod pages;

use example_support::{Backdrop, Marks, Pages, art, flag, rig};
use rust_glass::prelude::*;

use pages::Page;

/// Width of the sidebar, in points.
const SIDEBAR_WIDTH: f32 = 232.0;
/// Gap between the window edge, the sidebar and the page.
const MARGIN: f32 = 14.0;

pub struct Showcase {
    pub page: Page,
    pub backdrop: Backdrop,
    pub covers: Vec<ImageId>,
    pub pages: pages::State,
    /// Draws the page across the whole window without the sidebar, as on a
    /// phone. The `--phone` renders use it.
    pub phone: bool,
}

impl Showcase {
    fn new() -> Self {
        Self {
            page: Page::Player,
            backdrop: Backdrop::new(rig::RIBBONS),
            covers: Vec::new(),
            pages: pages::State::default(),
            phone: false,
        }
    }

    fn sidebar(&mut self, ctx: &mut Context, rect: Rect) {
        Panel::new("sidebar", rect).corner(26.0).padding(12.0).show(ctx, |ui| {
            ui.padded(vec2(8.0, 4.0), |ui| ui.subheading("rust-glass"));
            ui.bottom(|ui| {
                ui.spacing = 6.0;
                ui.separator();
                self.backdrop.settings(ui);
            });
            // The pages scroll above the footer when the window is short.
            let mut index = self.page as usize;
            ScrollArea::new().id("pages").fade(0.0, 16.0).show(ui, |ui| {
                if nav_list(ui, &mut index, &Page::NAVIGATION) {
                    self.page = Page::ALL[index];
                }
            });
        });
    }
}

impl App for Showcase {
    fn setup(&mut self, ctx: &mut Context) {
        self.covers = (0..12).map(|i| ctx.add_image(280, 280, art::cover(i, 280))).collect();
    }

    fn images_lost(&mut self, ctx: &mut Context) {
        self.setup(ctx);
        self.backdrop.images_lost();
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        self.backdrop.draw(ctx);
        let screen = ctx.screen;
        if self.phone {
            pages::show(self, ctx, screen);
            return;
        }
        let sidebar =
            Rect { min: vec2(MARGIN, MARGIN), max: vec2(MARGIN + SIDEBAR_WIDTH, screen.max.y - MARGIN) };
        let page = Rect { min: vec2(sidebar.max.x + MARGIN, 0.0), max: screen.max };
        pages::show(self, ctx, page);
        self.sidebar(ctx, sidebar);
    }

    fn file_dropped(&mut self, ctx: &mut Context, path: &std::path::Path) {
        self.backdrop.file_dropped(ctx, path);
    }
}

impl Pages for Showcase {
    type Page = Page;
    fn create() -> Self {
        Self::new()
    }
    fn pages() -> Vec<Page> {
        Page::ALL.to_vec()
    }
    fn title(page: Page) -> String {
        page.title().into()
    }
    fn wallpaper(page: Page) -> usize {
        capture::wallpaper_for(page)
    }
    fn go(&mut self, page: Page) {
        self.page = page;
    }
    fn backdrop(&mut self) -> &mut Backdrop {
        &mut self.backdrop
    }
    fn marks(&self) -> &Marks {
        &self.pages.marks
    }
}

fn main() {
    example_support::exit_with(if let Some(result) = example_support::compare_flag() {
        result
    } else if let Some(dir) = flag("--phone") {
        capture::phone(&dir)
    } else if let Some(file) = flag("--bench") {
        example_support::bench::run(&file, bench::interactions)
    } else if let Some(dir) = flag("--sizes") {
        rig::sizes::<Showcase>(&dir, &[(480, 360), (720, 520), (1000, 640)])
    } else if let Some(dir) = flag("--exact") {
        rig::exact::<Showcase>(&dir)
    } else if let Some(dir) = flag("--capture") {
        capture::pages(&dir)
    } else if let Some(dir) = flag("--preview") {
        capture::preview(&dir)
    } else if let Some(dir) = flag("--motion") {
        capture::motion(&dir)
    } else {
        run(
            Options {
                title: "rust-glass showcase".into(),
                size: (1180.0, 800.0),
                // The minimum size comes from the sidebar and the page.
                ..Default::default()
            },
            Showcase::new(),
        )
    });
}
