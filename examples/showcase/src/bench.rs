//! The interactions of the showcase in the frame budget.

use example_support::bench::{Sheet, click, interaction};
use example_support::rig::{AURORA, DUNES, PETALS, RIBBONS, Rig};
use rust_glass::input::{Event, Key};
use rust_glass::prelude::*;

use crate::Showcase;
use crate::pages::Page;

pub fn interactions(sheet: &mut Sheet, rig: &mut Rig<Showcase>) {
    rig.open(Page::Buttons, PETALS);
    rig.app.page = Page::Menus;
    interaction(sheet, rig, "page switch", &[]);

    rig.open(Page::Buttons, PETALS);
    let up = click(rig, "regular button", Vec2::ZERO);
    interaction(sheet, rig, "button click", &up);

    rig.open(Page::Controls, AURORA);
    let up = click(rig, "wifi switch", Vec2::ZERO);
    interaction(sheet, rig, "switch", &up);

    rig.open(Page::Selection, RIBBONS);
    let up = click(rig, "tab bar", vec2(77.0, 0.0));
    interaction(sheet, rig, "tab tap", &up);

    rig.open(Page::Menus, PETALS);
    let up = click(rig, "options menu", Vec2::ZERO);
    interaction(sheet, rig, "menu open", &up);
    interaction(sheet, rig, "menu close", &[Event::Key(Key::Escape)]);

    rig.open(Page::Windows, AURORA);
    let up = click(rig, "sheet button", Vec2::ZERO);
    interaction(sheet, rig, "sheet open", &up);

    rig.open(Page::Player, DUNES);
    rig.scroll(rig.mark("player content"), -1000.0);
    let up = click(rig, "first album", Vec2::ZERO);
    interaction(sheet, rig, "album open", &up);
    let up = click(rig, "album back", Vec2::ZERO);
    interaction(sheet, rig, "album close", &up);
}
