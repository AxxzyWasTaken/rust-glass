//! Draws an example: on a stage at full size, or in the small window of a
//! tile. Both show it over a piece of the wallpaper.

use rust_glass::Painter;
use rust_glass::prelude::*;

use crate::catalog::Scene;

/// Space between an example and the edge of its stage.
pub const PADDING: f32 = 24.0;
/// Corner radius of a stage at full size.
pub const CORNER: f32 = 20.0;

/// The wallpaper behind an example.
#[derive(Clone, Copy)]
pub struct Ground {
    pub image: Option<ImageId>,
    /// The part of the image that covers the stage.
    pub uv: Rect,
}

/// Paints the ground of a stage: the wallpaper, toned towards light or dark
/// so the theme of the stage reads on it, or a solid page.
pub fn ground(
    painter: &mut Painter,
    rect: Rect,
    corner: f32,
    ground: Ground,
    plain: Option<Color>,
    dark: bool,
) {
    match (plain, ground.image) {
        (Some(color), _) => painter.fill(rect, corner, color),
        (None, Some(image)) => {
            let tone = if dark { Color::black(0.34) } else { Color::white(0.30) };
            painter.image(rect, corner, image, ground.uv, Color::WHITE);
            painter.fill(rect, corner, tone);
        }
        (None, None) => {}
    }
}

/// Runs `scene` in `area`, inside the layout `ui`. Returns the size of what
/// stands in the middle of it.
pub fn run(scene: &mut Scene, ui: &mut Ui, area: Rect) -> Option<Vec2> {
    match scene {
        Scene::Middle { width, card, run } => return Some(middle(ui, area, *width, *card, run)),
        Scene::Whole(run) => {
            let place = area.shrink(PADDING.min(area.width() * 0.05));
            ui.in_rect("whole", place, |ui| {
                let dark = ui.surface.darkness() > 0.5;
                let fill = if dark { Color::gray(0.13).alpha(0.88) } else { Color::white(0.86) };
                ui.painter().fill(place, 20.0, fill);
                ui.in_rect("content", place.shrink(16.0), |ui| run(ui));
            });
        }
        Scene::Window { run, .. } => run(ui.ctx, area),
    }
    None
}

/// Puts content in the middle of `area` and scrolls it when it is taller.
fn middle(ui: &mut Ui, area: Rect, width: f32, card: bool, run: &mut dyn FnMut(&mut Ui)) -> Vec2 {
    let id = ui.make_id("size");
    let known: Option<Vec2> = ui.ctx.try_get(id);
    let size = known.unwrap_or_default();
    let room = (area.width() - PADDING * 2.0).max(40.0).min(width);
    let height = area.height() - PADDING * 2.0;
    let top = ((height - size.y) * 0.5).max(0.0) + PADDING;
    let mut used = Vec2::ZERO;
    ui.in_rect("middle", area, |ui| {
        ScrollArea::new().insets(top, PADDING).show(ui, |ui| {
            // A card takes the width it is given. Loose controls are centered
            // by the width they had last.
            let wide = if card || size.x <= 0.0 { room } else { size.x.min(room) };
            let left = area.min.x + (area.width() - wide) * 0.5;
            let at = vec2(left, ui.next_pos().y);
            let place = Rect { min: at, max: vec2(left + room, at.y + size.y.max(height)) };
            used =
                ui.in_rect_sized("content", place, |ui| if card { ui.card(|ui| run(ui)) } else { run(ui) }).1;
            ui.reserve(vec2(0.0, used.y));
        });
    });
    if known.is_none_or(|k| (k - used).length() > 0.5) {
        ui.ctx.set(id, used);
        ui.ctx.request_relayout();
    } else {
        ui.ctx.set(id, size);
    }
    used
}

/// Draws `scene` as the content of a small window.
pub fn thumbnail(scene: &mut Scene, ctx: &mut Context, back: Option<Ground>) {
    let screen = ctx.screen;
    let (dark, page) = (ctx.theme.dark, ctx.theme.background_color());
    let plain = matches!(scene, Scene::Window { plain: true, .. }).then_some(page);
    if let Some(back) = back {
        ground(&mut ctx.background(), screen, 0.0, back, plain, dark);
    }
    region(ctx, "stage", screen, |ui| run(scene, ui, screen));
}
