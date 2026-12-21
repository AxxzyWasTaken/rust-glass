//! Sheets: panels at the bottom of the window that rise from its edge, or
//! grow out of the control that opened them and flow back into it.

use crate::animation::{Spring, Spring2d, Tuning};
use crate::color::Color;
use crate::context::{Context, Id, Order, Sense};
use crate::geometry::{Rect, Vec2, lerp, smoothstep, vec2};
use crate::input::Key;
use crate::material::{Corner, Glass};
use crate::theme::Surface;
use crate::ui::Ui;
use crate::widgets::popup::{BLUR_WHILE_FORMING, GlassSource, forming_blur};
use crate::widgets::press::rubber_band;

/// How a sheet that grows out of a control moves, measured on iOS 27 Mail
/// at 60 fps, where the New Message sheet grows out of the compose button.
/// Its top edge follows a spring of about 0.30 seconds at 0.85 damping and
/// overshoots by under a percent, the width leads and the height follows,
/// so the card is squarer than its path at first.
const GROW_CENTER: Tuning = Tuning::new(0.30, 0.85);
const GROW_WIDTH: Tuning = Tuning::new(0.26, 0.85);
const GROW_HEIGHT: Tuning = Tuning::new(0.36, 0.85);
/// On the way back the sheet lands in about 8 frames, the width ahead of the
/// height, so it turns taller than wide as it drops into the button.
const BACK_CENTER: Tuning = Tuning::new(0.22, 0.9);
const BACK_WIDTH: Tuning = Tuning::new(0.19, 0.9);
const BACK_HEIGHT: Tuning = Tuning::new(0.24, 0.9);

/// Panel that rises from the bottom edge and can be flicked away, or grows
/// out of the control that opened it with [`Sheet::from`].
///
/// ```
/// # use rust_glass::prelude::*;
/// # fn f(ctx: &mut Context, screen: Rect, open: &mut bool) {
/// let items = [BarItem::Icon(Icon::Filter), BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];
/// let bar = Toolbar::new("tools", &items).show(ctx, screen);
/// if bar.clicked == Some(2) {
///     *open = true;
/// }
/// let mut sheet = Sheet::new("compose").size(380.0, 520.0);
/// if let Some(source) = bar.source(2) {
///     sheet = sheet.from(source);
/// }
/// sheet.show(ctx, open, |ui| {
///     ui.heading("New Message");
/// });
/// # }
/// ```
pub struct Sheet {
    id: Id,
    size: Vec2,
    area: Option<Rect>,
    gap: f32,
    corner: f32,
    from: Option<GlassSource>,
    opaque: bool,
}

/// Color of an opaque sheet: white, or in the dark appearance the lifted
/// gray of iOS 27 Mail's New Message sheet.
fn opaque_color(dark: bool) -> Color {
    if dark { Color::rgb(26.0 / 255.0, 25.0 / 255.0, 27.0 / 255.0) } else { Color::WHITE }
}

#[derive(Clone, Copy, Default)]
struct State {
    /// How far a rising sheet is below its place, 0 to 1.
    y: Spring,
    drag: f32,
    init: bool,
    /// The shape of a sheet that grows out of a control.
    center: Spring2d,
    width: Spring,
    height: Spring,
    /// It is shown, or on its way back into its control.
    live: bool,
    born: u64,
}

/// `area` to dim: where it ends at the edge of the window it goes on past it,
/// so glass at that edge has dimmed content to bend. Everywhere else it ends
/// where it is.
fn past_window(area: Rect, window: Rect) -> Rect {
    let beyond = 64.0;
    let mut r = area;
    if area.min.x <= window.min.x {
        r.min.x -= beyond;
    }
    if area.min.y <= window.min.y {
        r.min.y -= beyond;
    }
    if area.max.x >= window.max.x {
        r.max.x += beyond;
    }
    if area.max.y >= window.max.y {
        r.max.y += beyond;
    }
    r
}

impl Sheet {
    /// Creates a sheet 480 by 360 points.
    pub fn new(id: impl std::hash::Hash) -> Self {
        Self::with_id(Id::new(id))
    }

    fn with_id(id: Id) -> Self {
        Self { id, size: vec2(480.0, 360.0), area: None, gap: 14.0, corner: 34.0, from: None, opaque: false }
    }

    /// Sets the size of the sheet. It stays inside its area.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = vec2(width, height);
        self
    }

    /// Sets the area the sheet sits at the bottom of and dims, such as a
    /// phone sized screen inside the window. The default is the window.
    pub fn within(mut self, area: Rect) -> Self {
        self.area = Some(area);
        self
    }

    /// Sets the space between the sheet and the bottom of its area. The
    /// default is 14; 0 attaches it to the edge.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the corner radius. The default is 34.
    pub fn corner(mut self, radius: f32) -> Self {
        self.corner = radius;
        self
    }

    /// Fills the sheet with a solid color instead of glass, as iOS does for
    /// a sheet at full height: white, or a lifted gray in the dark
    /// appearance. A sheet that grows out of a control turns solid as it
    /// leaves the control.
    pub fn opaque(mut self) -> Self {
        self.opaque = true;
        self
    }

    /// Grows the sheet out of the glass of a control, as sheets grow out of
    /// toolbar buttons on iOS 27: the glass of the button swells into a card
    /// that shows the content of the sheet at a small scale and grows into
    /// the sheet, and it flows back into the button when it closes. The
    /// content takes input once the sheet is in place.
    pub fn from(mut self, source: GlassSource) -> Self {
        self.from = Some(source);
        self
    }

    /// Shows the sheet while `open` is set, and while it leaves. `f` draws
    /// the content. A click outside, Escape, or flicking the sheet down
    /// clears `open`.
    pub fn show(self, ctx: &mut Context, open: &mut bool, f: impl FnOnce(&mut Ui)) {
        let area = self.area.unwrap_or(ctx.screen);
        let size = self.size.min(area.size());
        let rest =
            Rect::from_min_size(vec2(area.center().x - size.x * 0.5, area.max.y - self.gap - size.y), size);
        match self.from {
            Some(source) => self.grow(ctx, open, area, rest, source, f),
            None => self.rise(ctx, open, area, rest, f),
        }
    }

    /// Reads the grip at the top of the sheet: dragging it down by more than
    /// a little over a quarter of the sheet closes it on release.
    fn grip(&self, ctx: &mut Context, s: &mut State, open: &mut bool, layer: usize, rect: Rect, area: Rect) {
        let id = self.id;
        let dim = ctx.interact(id.with("dim"), area, Rect::EVERYTHING, layer, Sense::Click);
        if *open {
            ctx.hold_focus(layer);
        }
        ctx.interact(id.with("block"), rect, Rect::EVERYTHING, layer, Sense::Hover);
        let grip = Rect::from_min_size(rect.min, vec2(rect.width(), 34.0));
        let gr = ctx.interact(id.with("grip"), grip, Rect::EVERYTHING, layer, Sense::Drag);
        if gr.held {
            let d = ctx.pointer_or(Vec2::ZERO).y - ctx.input.press_origin.y;
            s.drag = if d < 0.0 { rubber_band(d, 24.0) } else { d };
        }
        if gr.released {
            if s.drag > rect.height() * 0.28 {
                *open = false;
            }
            s.drag = 0.0;
        }
        if dim.clicked {
            *open = false;
        }
    }

    /// The sheet that rises from the bottom edge.
    fn rise(self, ctx: &mut Context, open: &mut bool, area: Rect, rest: Rect, f: impl FnOnce(&mut Ui)) {
        let id = self.id;
        let mut s: State = ctx.get(id);
        if !s.init {
            s.y = Spring::new(1.0);
            s.init = true;
        }
        let travel = rest.height() + self.gap + 26.0;
        let layer = ctx.layer(id, Order::Modal);
        let target = if *open { s.drag / travel } else { 1.0 };
        let tune = if s.drag != 0.0 { Tuning::new(0.08, 1.0) } else { Tuning::new(0.42, 0.82) };
        if s.y.step(target, ctx.tuning(tune), ctx.dt) {
            ctx.request_repaint();
        }
        if s.y.value > 0.998 && !*open {
            s.drag = 0.0;
            ctx.set(id, s);
            return;
        }
        let k = (1.0 - s.y.value).clamp(0.0, 1.0);
        let r = rest.translate(vec2(0.0, s.y.value * travel));
        self.grip(ctx, &mut s, open, layer, r, area);
        // The sheet stretches a little when pulled up.
        let stretch = (-s.y.value * travel).max(0.0);
        let body = Rect { min: r.min, max: vec2(r.max.x, r.max.y + stretch) };
        let mut g = Glass::new(body, Corner::Radius(self.corner), ctx.theme.thick).presence(k.max(0.4));
        let a = ctx.prepare_glass(id, &mut g, false);
        let screen = ctx.screen;
        let mut p = ctx.painter(layer, area.expand(64.0));
        p.fill(past_window(area, screen), 0.0, Color::black(0.22 * k));
        p.glass(&g);
        let mut surface = a.surface();
        if self.opaque {
            let dark = ctx.theme.dark;
            let fill = opaque_color(dark).alpha(k.max(0.4));
            ctx.painter(layer, area.expand(64.0)).fill(body, Corner::Radius(self.corner), fill);
            surface = Surface::Content { dark };
        }
        grip_bar(ctx, layer, r, surface.tertiary_color());
        let inner = Rect { min: r.min + vec2(24.0, 34.0), max: r.max - vec2(24.0, 20.0) };
        let mut ui = Ui::new(ctx, layer, id, inner);
        ui.surface = surface;
        ui.clip = body;
        f(&mut ui);
        // The content comes into focus as the sheet arrives, but stays sharp
        // while the sheet is dragged.
        if s.drag == 0.0 {
            let blur = BLUR_WHILE_FORMING * (1.0 - smoothstep(0.5, 1.0, k));
            let corner = Corner::Radius((self.corner - 2.0).max(0.0));
            forming_blur(&mut ctx.painter(layer, area), body.shrink(2.0), corner, blur, k);
        }
        ctx.set(id, s);
        if *open && ctx.input.take_key(Key::Escape) {
            *open = false;
        }
    }

    /// The sheet that grows out of the glass of `source`.
    fn grow(
        self,
        ctx: &mut Context,
        open: &mut bool,
        area: Rect,
        rest: Rect,
        source: GlassSource,
        f: impl FnOnce(&mut Ui),
    ) {
        let id = self.id;
        let mut s: State = ctx.get(id);
        if !*open && !s.live {
            return;
        }
        let from = source.rect;
        if *open && !s.live {
            s = State {
                center: Spring2d::new(from.center()),
                width: Spring::new(from.width()),
                height: Spring::new(from.height()),
                live: true,
                born: ctx.frame,
                ..State::default()
            };
        }
        // The control drew its glass already in the frame the sheet opens,
        // so the sheet takes over from the next frame on.
        if ctx.frame == s.born {
            ctx.take_glass(source.id);
            ctx.request_repaint();
            ctx.set(id, s);
            return;
        }
        let place = rest.translate(vec2(0.0, s.drag.max(0.0)));
        let target = if *open { place } else { from };
        let (center, width, height) = if *open {
            (GROW_CENTER, GROW_WIDTH, GROW_HEIGHT)
        } else {
            (BACK_CENTER, BACK_WIDTH, BACK_HEIGHT)
        };
        let dragging = s.drag != 0.0;
        let quick = Tuning::new(0.08, 1.0);
        let dt = ctx.dt;
        let mut moving =
            s.center.step(target.center(), ctx.tuning(if dragging { quick } else { center }), dt);
        moving |= s.width.step(target.width(), ctx.tuning(width), dt);
        moving |= s.height.step(target.height(), ctx.tuning(height), dt);
        if moving {
            ctx.request_repaint();
        }
        let shape = Rect::from_center_size(
            s.center.value(),
            vec2(s.width.value, s.height.value).max(Vec2::splat(1.0)),
        );
        // How far the sheet has grown out of the control, by its width.
        let k = ((shape.width() - from.width()) / (rest.width() - from.width()).max(1.0)).clamp(0.0, 1.0);
        let home = {
            let off = (shape.min - from.min).abs().max((shape.max - from.max).abs());
            off.x.max(off.y) < 1.0
        };
        let back = !*open && (home || !moving);
        // In the frame it lands the control has left its glass out already,
        // so the sheet draws it once more and hands it back for the next.
        if !back {
            ctx.take_glass(source.id);
        }
        let layer = ctx.layer(id, Order::Modal);
        if *open {
            self.grip(ctx, &mut s, open, layer, shape, area);
        }

        // The glass of the control turns into the sheet: its shape, corners,
        // material and press glow give way to those of the sheet.
        let corner = source.corner.blend(Corner::Radius(self.corner), smoothstep(0.0, 0.6, k), shape.size());
        let material = source.material.lerp(&ctx.theme.thick, k);
        let mut g = Glass::new(shape, corner, material);
        let mut a = ctx.prepare_glass(id, &mut g, false);
        a.darkness = lerp(source.darkness, a.darkness, k);
        g.darkness = a.darkness;
        g.glow = source.glow.map(|(at, glow)| (at, glow * (1.0 - k)));
        let screen = ctx.screen;
        let mut p = ctx.painter(layer, area.expand(64.0));
        p.fill(past_window(area, screen), 0.0, Color::black(0.22 * k));
        p.glass(&g);
        let mut surface = a.surface();
        if self.opaque {
            // The glass of the button turns solid as soon as it has left
            // the button: in the second frame of the recording it is white.
            let solid = smoothstep(0.03, 0.25, k);
            let dark = ctx.theme.dark;
            ctx.painter(layer, area.expand(64.0)).fill(shape, corner, opaque_color(dark).alpha(solid));
            if solid > 0.5 {
                surface = Surface::Content { dark };
            }
        }

        // The content is laid out in place and shown at the scale of the
        // card, inside its rounded shape, coming into view as the card grows.
        let scale = shape.width() / rest.width().max(1.0);
        let (radius, power) = corner.resolve(shape.size());
        let inside = Corner::Exact { radius: (radius - Vec2::splat(1.0)).max(Vec2::ZERO), power };
        let mask = ctx.painter(layer, area).add_mask(shape.shrink(1.0), inside, false, Default::default());
        let show = smoothstep(0.02, 0.35, k);
        if show > 0.002 {
            let settled = *open && !moving && !dragging;
            ctx.paint_scaled(layer, rest.min, shape.min, scale, |ctx| {
                let mut p = ctx.painter(layer, rest);
                p.mask = mask;
                p.opacity = show;
                grip_bar_with(&mut p, rest, surface.tertiary_color());
                let inner = Rect { min: rest.min + vec2(24.0, 34.0), max: rest.max - vec2(24.0, 20.0) };
                let mut ui = Ui::new(ctx, layer, id, inner);
                ui.surface = surface;
                ui.clip = rest;
                ui.mask = mask;
                ui.opacity = show;
                ui.enabled = settled || (*open && k > 0.98);
                f(&mut ui);
            });
        }

        // The icon of the control grows with the card and fades as the
        // content takes its place, and comes back as the card lands.
        if let Some((icon, size, stroke)) = source.icon {
            let fade = 1.0 - smoothstep(0.0, 0.3, k);
            if fade > 0.002 {
                let grow = (shape.width() / from.width().max(1.0)).min(2.2);
                let color = surface.text_color().fade(fade);
                let mut p = ctx.painter(layer, area);
                p.mask = mask;
                p.icon_with_stroke(shape.center(), size * grow, icon, color, stroke);
            }
        }
        // What is in the card is blurred while it forms and is sharp by half
        // way, as in the recording, and blurs again on the way back. Neither end is
        // blurred, so the icon is sharp in the first and last frame.
        let blur = BLUR_WHILE_FORMING * smoothstep(0.0, 0.12, k) * (1.0 - smoothstep(0.15, 0.5, k));
        forming_blur(&mut ctx.painter(layer, area), shape.shrink(1.0), inside, blur, 1.0);

        if back {
            // The control takes its glass back from the next frame on.
            s = State::default();
            ctx.request_repaint();
        }
        ctx.set(id, s);
        if *open && ctx.input.take_key(Key::Escape) {
            *open = false;
        }
    }
}

/// The small capsule at the top of a sheet that shows it can be dragged.
fn grip_bar(ctx: &mut Context, layer: usize, sheet: Rect, color: Color) {
    let mut p = ctx.painter(layer, sheet);
    grip_bar_with(&mut p, sheet, color);
}

fn grip_bar_with(p: &mut crate::paint::Painter, sheet: Rect, color: Color) {
    let at = Rect::from_center_size(vec2(sheet.center().x, sheet.min.y + 12.0), vec2(40.0, 5.0));
    p.fill(at, Corner::Capsule, color);
}

/// Panel that rises from the bottom edge and can be flicked away. A shorter
/// way to write a [`Sheet`] of `width` by `height`.
pub fn sheet(ctx: &mut Context, id: Id, open: &mut bool, width: f32, height: f32, f: impl FnOnce(&mut Ui)) {
    Sheet::with_id(id).size(width, height).show(ctx, open, f);
}
