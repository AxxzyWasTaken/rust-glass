use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Window",
        Group::Presentations,
        "A floating panel that can be moved, folded and closed.",
        include_str!("window.rs"),
    )
    .example(Example::window("Inspector", inspector, |_| Inspector { open: true, blur: 0.4 }))
    .tile(Example::window("Open", tile, |_| ()))
    .height(300.0)
    .guide("Menus, dialogs and windows")
    .docs("widgets/window/struct.Window.html")
    .options(
        crate_source!("window"),
        "Window",
        &[("pos", "80.0, 80.0"), ("width", "280.0"), ("open", "no close button")],
    )
}

struct Inspector {
    open: bool,
    blur: f32,
}

fn inspector(ctx: &mut Context, screen: Rect, state: &mut Inspector) {
    region(ctx, "inspector button", screen.shrink(20.0), |ui| {
        if ui.button("Show inspector").clicked() {
            state.open = true;
        }
    });
    let position = screen.center() - vec2(130.0, 60.0);
    Window::new("Inspector").pos(position).width(260.0).open(&mut state.open).show(ctx, |ui| {
        ui.caption("Blur");
        ui.slider(&mut state.blur, 0.0..=1.0);
        ui.caption("Double click the title to fold.");
    });
}

/// The window as the tile shows it.
fn tile(ctx: &mut Context, screen: Rect, _: &mut ()) {
    Window::new("Inspector").pos(screen.center() - vec2(130.0, 75.0)).width(260.0).open(&mut true).show(
        ctx,
        |ui| {
            ui.caption("Blur");
            ui.slider(&mut 0.4, 0.0..=1.0);
        },
    );
}
