//! Renders without a window. Each test returns early on a machine without a
//! graphics adapter.

use rust_glass::headless::Headless;
use rust_glass::prelude::*;

/// Paints `count` small adaptive glass elements on a black background, or
/// all of them on the same spot when `stacked`, and keeps the surface of the
/// last one.
struct Many {
    count: usize,
    stacked: bool,
    last: Option<Surface>,
}

impl App for Many {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen = ctx.screen;
        ctx.background().fill(screen.expand(64.0), 0.0, Color::BLACK);
        let (count, stacked) = (self.count, self.stacked);
        let mut last = None;
        region(ctx, "page", screen, |ui| {
            for i in 0..count {
                let at = if stacked {
                    vec2(40.0, 40.0)
                } else {
                    vec2((i % 40) as f32 * 8.0, (i / 40) as f32 * 8.0)
                };
                let r = Rect::from_min_size(at, vec2(6.0, 6.0));
                let m = ui.ctx.theme.regular;
                last = Some(ui.glass(Id::new(("glass", i)), r, Corner::Capsule, m, true));
            }
        });
        self.last = last;
    }
}

fn host() -> Option<Headless> {
    Headless::new(320, 240, 1.0).ok()
}

#[test]
fn more_adaptive_glass_than_the_first_buffers_hold() {
    let Some(mut host) = host() else { return };
    let mut app = Many { count: 1200, stacked: false, last: None };
    for _ in 0..60 {
        host.step(&mut app, 1.0 / 60.0, &[]);
    }
    // The last element measured the black behind it and turned dark.
    let dark = app.last.map_or(0.0, |s| s.darkness());
    assert!(dark > 0.5, "the last glass element was not measured: darkness {dark}");
}

#[test]
fn more_levels_of_glass_than_the_first_buffers_hold() {
    let Some(mut host) = host() else { return };
    let mut app = Many { count: 80, stacked: true, last: None };
    for _ in 0..4 {
        host.step(&mut app, 1.0 / 60.0, &[]);
    }
    // One pass under the glass, then one per level.
    assert_eq!(host.info.gpu.passes, 81);
}

/// Paints a white square with `corner` on black, as a fill or as glass.
struct Square {
    corner: Corner,
    glass: bool,
}

impl App for Square {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen = ctx.screen;
        ctx.background().fill(screen.expand(64.0), 0.0, Color::BLACK);
        let (corner, glass) = (self.corner, self.glass);
        region(ctx, "page", screen, |ui| {
            let r = Rect::from_min_size(vec2(20.0, 20.0), vec2(100.0, 100.0));
            if glass {
                let m = Material::REGULAR.tinted(Color::WHITE);
                ui.painter().glass(&Glass::new(r, corner, m));
            } else {
                ui.painter().fill(r, corner, Color::WHITE);
            }
        });
    }
}

#[test]
fn each_corner_takes_its_own_radius() {
    let Some(mut host) = host() else { return };
    for glass in [false, true] {
        let mut app = Square { corner: Corner::Each([40.0, 0.0, 20.0, 0.0]), glass };
        host.step(&mut app, 1.0 / 60.0, &[]);
        let px = host.pixels();
        let at = |x: usize, y: usize| px[(y * 320 + x) * 4] as f32;
        // 3 points in from each corner of the square.
        let (tl, tr, br, bl) = (at(23, 23), at(116, 23), at(116, 116), at(23, 116));
        assert!(tl < 40.0, "top left should be cut by its radius of 40 (glass {glass}): {tl}");
        assert!(br < 40.0, "bottom right should be cut by its radius of 20 (glass {glass}): {br}");
        assert!(tr > 120.0 && bl > 120.0, "square corners should be filled (glass {glass}): {tr} {bl}");
    }
}
