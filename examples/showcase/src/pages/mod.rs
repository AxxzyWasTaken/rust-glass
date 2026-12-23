//! The pages of the showcase. Each module draws one page and owns its state.

mod buttons;
mod calendar;
mod controls;
mod feedback;
pub mod inbox;
mod lists;
mod menus;
mod player;
mod selection;
mod settings;
mod text;
mod windows;

use example_support::page_title;
pub use example_support::{MUSIC_TABS, Marks};
use rust_glass::prelude::*;

use crate::Showcase;

/// A page of the showcase, in sidebar order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Player,
    Inbox,
    Calendar,
    Buttons,
    Controls,
    Selection,
    Text,
    Menus,
    Feedback,
    Windows,
    Lists,
    Settings,
}

impl Page {
    pub const ALL: [Page; 12] = [
        Page::Player,
        Page::Inbox,
        Page::Calendar,
        Page::Buttons,
        Page::Controls,
        Page::Selection,
        Page::Text,
        Page::Menus,
        Page::Feedback,
        Page::Windows,
        Page::Lists,
        Page::Settings,
    ];

    /// Icon and title of every page, for the sidebar.
    pub const NAVIGATION: [(Icon, &'static str); 12] = [
        (Icon::Music, "Player"),
        (Icon::Mail, "Inbox"),
        (Icon::Calendar, "Calendar"),
        (Icon::Drop, "Buttons"),
        (Icon::Sliders, "Sliders & Switches"),
        (Icon::Layers, "Segments & Tabs"),
        (Icon::Keyboard, "Text Fields"),
        (Icon::Ellipsis, "Menus & Pickers"),
        (Icon::Bell, "Feedback"),
        (Icon::Window, "Windows & Sheets"),
        (Icon::Grid, "Lists & Drag"),
        (Icon::Gear, "Settings"),
    ];

    pub fn title(self) -> &'static str {
        Self::NAVIGATION[self as usize].1
    }
}

/// State of every page, so it survives switching pages.
pub struct State {
    shown: Option<Page>,
    /// Runs from 0 to 1 while a page appears.
    appear: Spring,
    pub marks: Marks,
    player: player::State,
    pub inbox: inbox::State,
    calendar: calendar::State,
    pub buttons: buttons::State,
    controls: controls::State,
    selection: selection::State,
    text: text::State,
    menus: menus::State,
    feedback: feedback::State,
    windows: windows::State,
    lists: lists::State,
    settings: settings::State,
}

impl Default for State {
    fn default() -> Self {
        Self {
            shown: None,
            appear: Spring::new(1.0),
            marks: Marks::default(),
            player: Default::default(),
            inbox: Default::default(),
            calendar: Default::default(),
            buttons: Default::default(),
            controls: Default::default(),
            selection: Default::default(),
            text: Default::default(),
            menus: Default::default(),
            feedback: Default::default(),
            windows: Default::default(),
            lists: Default::default(),
            settings: Default::default(),
        }
    }
}

/// Draws the current page into `area`, the window right of the sidebar.
pub fn show(app: &mut Showcase, ctx: &mut Context, area: Rect) {
    let state = &mut app.pages;
    match app.page {
        Page::Player => player::show(&mut state.player, &mut state.marks, &app.covers, ctx, area),
        Page::Inbox => inbox::show(&mut state.inbox, &mut state.marks, ctx, area, app.phone),
        Page::Calendar => calendar::show(&mut state.calendar, &mut state.marks, ctx, area),
        page => scrolling_page(state, &app.covers, ctx, area, page),
    }
    windows::overlays(&mut state.windows, ctx, area, app.page == Page::Windows);
}

/// A page that is a title and a column of sections.
fn scrolling_page(state: &mut State, covers: &[ImageId], ctx: &mut Context, area: Rect, page: Page) {
    // A new page forms out of nothing: it slides up a little and fades in.
    if state.shown != Some(page) {
        state.shown = Some(page);
        state.appear = Spring::new(0.0);
    }
    let tuning = ctx.tuning(Tuning::new(0.42, 1.0));
    if state.appear.step(1.0, tuning, ctx.dt) {
        ctx.request_repaint();
    }
    let appear = state.appear.value;
    let rect = Rect { min: area.min + vec2(14.0, 0.0), max: area.max - vec2(10.0, 0.0) }
        .translate(vec2(0.0, 12.0 * (1.0 - appear)));
    let marks = &mut state.marks;
    region(ctx, ("page", page as usize), rect, |ui| {
        ui.opacity = appear;
        ScrollArea::new().fade(36.0, 36.0).insets(34.0, 40.0).show(ui, |ui| {
            ui.max_rect.max.x -= 18.0;
            ui.spacing = 14.0;
            page_title(ui, page.title());
            match page {
                Page::Buttons => buttons::show(&mut state.buttons, marks, ui),
                Page::Controls => controls::show(&mut state.controls, marks, ui),
                Page::Selection => selection::show(&mut state.selection, marks, covers, ui),
                Page::Text => text::show(&mut state.text, ui),
                Page::Menus => menus::show(&mut state.menus, marks, ui),
                Page::Feedback => feedback::show(&mut state.feedback, marks, ui),
                Page::Windows => windows::show(&mut state.windows, marks, ui),
                Page::Lists => lists::show(&mut state.lists, marks, ui),
                Page::Settings => settings::show(&mut state.settings, ui),
                Page::Player | Page::Inbox | Page::Calendar => {}
            }
        });
    });
}

/// Blur of a page's content when it starts to appear, in points.
const APPEAR_BLUR: f32 = 8.0;

/// A titled card, like [`rust_glass::prelude::section`], that comes into
/// focus while its page appears. The page sets the opacity of the `Ui` as it
/// appears, and the blur follows it.
fn section(ui: &mut Ui, title: &str, f: impl FnOnce(&mut Ui)) {
    let appear = ui.opacity;
    let (_, rect) = ui.scope(|ui| rust_glass::prelude::section(ui, title, f));
    ui.painter().blur(rect, 20.0, APPEAR_BLUR * (1.0 - appear));
}

/// A short explanation under a section title.
fn hint(ui: &mut Ui, text: &str) {
    let style = TextStyle::new(ui.ctx.theme.body_size - 1.0);
    let color = ui.surface.secondary_color();
    ui.styled_text(text, style, color);
}
