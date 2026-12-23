use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new("Slider", Group::Values, "Picks a value by feel along a track.", include_str!("slider.rs"))
        .example(Example::card("Volume", 340.0, volume, |_| 0.4))
        .example(Example::card("Steps", 340.0, steps, |_| 3.0))
        .example(Example::card("Ticks and tint", 340.0, ticks, |_| 0.25))
        .guide("Widgets")
        .docs("widgets/slider/struct.Slider.html")
        .options(
            crate_source!("slider"),
            "Slider",
            &[
                ("step", "continuous"),
                ("ticks", "none"),
                ("width", "the width left, at most 420.0"),
                ("scale", "1.0"),
                ("tint", "theme.accent"),
                ("thumb_color", "from the theme"),
                ("track_color", "from the theme"),
            ],
        )
        .function(crate_source!("slider"), "slider")
}

fn volume(ui: &mut Ui, volume: &mut f32) {
    ui.slider(volume, 0.0..=1.0);
    ui.caption(&format!("Volume: {:.0} %", *volume * 100.0));
}

fn steps(ui: &mut Ui, rating: &mut f32) {
    ui.add(Slider::new(rating, 0.0..=5.0).step(1.0));
    ui.caption(&format!("{rating} of 5"));
}

fn ticks(ui: &mut Ui, balance: &mut f32) {
    ui.add(Slider::new(balance, -1.0..=1.0).ticks(3).tint(Color::PURPLE));
    ui.caption(&format!("Balance: {balance:.2}"));
}
