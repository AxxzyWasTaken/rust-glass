//! One component: a stage where it runs at full size, switches for how it is
//! shown, the code that draws it, and its options.

use rust_glass::accessibility::Role;
use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::{scroll_offset, set_scroll_offset};

use example_support::Marks;

use crate::catalog::{Entry, Example, Scene};
use crate::code::Code;
use crate::source::Api;
use crate::stage;
use crate::table;

/// Widest the page gets.
const WIDTH: f32 = 1120.0;
const MARGIN: f32 = 14.0;
/// Narrowest page that shows the options as columns.
const COLUMNS: f32 = 640.0;
/// A page narrower or lower than this scrolls as a whole.
const COMPACT: f32 = 640.0;
/// Width of the switches for the look, of the one for disabled widgets, and
/// of the buttons beside the title.
const SWITCHES: f32 = 326.0;
const ENABLED: f32 = 158.0;
const AROUND: f32 = 166.0;
/// The part of the window a stage takes at most while the text scrolls below
/// it. The page of a taller component scrolls as a whole.
const SHARE: f32 = 0.45;
/// Lowest stage.
const LOW: f32 = 112.0;

/// The component that is open.
pub struct State {
    pub entry: usize,
    pub example: usize,
    scene: Scene,
    code: Code,
    /// Height of the example, once it was laid out.
    content: Option<f32>,
    /// Height of the stage, and what is left of the way to it after another
    /// example was picked.
    height: f32,
    settle: Spring,
    resize: bool,
    /// Tells this visit from the ones before, so everything starts fresh.
    visit: u64,
    /// The key of the tile that grows into the stage.
    pub flight: Option<Id>,
    /// Runs to 1 while the page appears.
    appear: Spring,
    /// Light, dark, or as the app.
    pub dark: Option<bool>,
    pub touch: Option<bool>,
    pub enabled: bool,
    /// A text field had the keyboard in the frame before. Escape then leaves
    /// the field and not the page.
    typing: bool,
}

/// What the page asks the app to do.
pub enum Leave {
    /// Back to the table.
    Back,
    /// To the entry before or after this one.
    To(usize),
}

impl State {
    pub fn new(entry: usize, of: &Entry, assets: &crate::catalog::Assets, visit: u64) -> Self {
        Self {
            entry,
            example: 0,
            scene: of.examples[0].scene(assets),
            code: Code::new(of.code(0)),
            content: None,
            height: 0.0,
            settle: Spring::new(0.0),
            resize: false,
            visit,
            flight: None,
            appear: Spring::new(0.0),
            dark: None,
            touch: None,
            enabled: true,
            typing: false,
        }
    }

    #[cfg(test)]
    pub fn code(&self) -> &str {
        &self.code.text
    }

    pub fn show_example(&mut self, example: usize, of: &Entry, assets: &crate::catalog::Assets) {
        self.example = example;
        self.scene = of.examples[example].scene(assets);
        self.code = Code::new(of.code(example));
        self.content = None;
        self.resize = self.height > 0.0;
    }

    /// Makes room for the stage: as high as the example needs.
    fn stage(&mut self, entry: &Entry, most: f32, ui: &mut Ui, marks: &mut Marks) -> Stage {
        let full = match self.scene {
            Scene::Middle { .. } => {
                self.content.map_or(entry.height, |h| (h + stage::PADDING * 2.0).max(LOW))
            }
            _ => entry.height,
        }
        .min(most);
        let measured = self.content.is_some() || !matches!(self.scene, Scene::Middle { .. });
        if self.resize && measured {
            // From the height of the example before to the one of this.
            self.settle.set(self.height - full);
            self.resize = false;
        }
        let tuning = ui.ctx.tuning(Tuning::new(0.32, 1.0));
        if self.settle.step(0.0, tuning, ui.ctx.dt) {
            ui.ctx.request_repaint();
        }
        self.height = full + self.settle.value;
        let place = ui.allocate_min(vec2(ui.available_width(), self.height), vec2(300.0, self.height));
        marks.set("stage", place);
        Stage { place, full }
    }
}

/// Where the stage is, and the height it has at rest.
struct Stage {
    place: Rect,
    full: f32,
}

/// Draws the page in `area`. Returns where to go when it is left.
pub fn show(
    state: &mut State,
    app: &table::App,
    tiles: &mut table::State,
    marks: &mut Marks,
    ctx: &mut Context,
    area: Rect,
    bottom: f32,
) -> Option<Leave> {
    let entry = &app.entries[state.entry];
    let tuning = ctx.tuning(Tuning::new(0.36, 1.0));
    if state.appear.step(1.0, tuning, ctx.dt) {
        ctx.request_repaint();
    }
    let appear = state.appear.value.clamp(0.0, 1.0);
    let width = (area.width() - MARGIN * 2.0).min(WIDTH);
    let left = area.min.x + (area.width() - width) * 0.5;
    let page = Rect { min: vec2(left, area.min.y + MARGIN), max: vec2(left + width, area.max.y) };
    let mut leave = None;
    region(ctx, ("component", state.visit), page, |ui| {
        ui.spacing = 12.0;
        ui.opacity = appear;
        leave = header(state, app.entries, ui, marks);
        // A small window and a tall component scroll the page as a whole.
        // Otherwise the stage stays in view.
        let most = area.height() * SHARE;
        if area.width() < COMPACT || area.height() < COMPACT || entry.height > most {
            let page = page_of(ui);
            ui.in_rect("page", page, |ui| {
                let mut pull = 0.0;
                ScrollArea::new().id("page").fade(10.0, 20.0).insets(2.0, bottom).show(ui, |ui| {
                    ui.max_rect.max.x -= MARGIN;
                    controls(state, entry, app, ui, marks);
                    let place = state.stage(entry, f32::MAX, ui, marks);
                    pull = reference(state, entry, ui, marks);
                    ui.opacity = 1.0;
                    on_stage(state, app, tiles, ui, place, appear);
                });
                scroll_by(ui, "page", pull);
            });
        } else {
            controls(state, entry, app, ui, marks);
            let place = state.stage(entry, most, ui, marks);
            let below = page_of(ui);
            ui.in_rect("below", below, |ui| {
                let mut pull = 0.0;
                ScrollArea::new().id("reference").fade(0.0, 20.0).insets(2.0, bottom).show(ui, |ui| {
                    ui.max_rect.max.x -= MARGIN;
                    pull = reference(state, entry, ui, marks);
                });
                scroll_by(ui, "reference", pull);
            });
            // Last, since it flies over the rest.
            ui.opacity = 1.0;
            on_stage(state, app, tiles, ui, place, appear);
        }
        // After the stage, which closes its own menus with Escape first.
        if !state.typing && ui.ctx.input.take_key(Key::Escape) {
            leave = Some(Leave::Back);
        }
        state.typing = ui.ctx.ime_area.is_some();
    });
    leave
}

/// The rest of the page. The scroll bar runs in the margin, so the cards end
/// where the stage does.
fn page_of(ui: &Ui) -> Rect {
    Rect { min: ui.next_pos(), max: ui.max_rect.max + vec2(MARGIN, 0.0) }
}

/// Scrolls the area `id` after a selection that goes on beyond its edge.
fn scroll_by(ui: &mut Ui, id: &'static str, distance: f32) {
    if distance != 0.0 {
        let at = scroll_offset(ui, id) + vec2(0.0, distance);
        set_scroll_offset(ui, id, at);
        ui.ctx.request_repaint();
    }
}

/// The way back, the name, and the neighbors.
fn header(state: &mut State, entries: &[Entry], ui: &mut Ui, marks: &mut Marks) -> Option<Leave> {
    let mut leave = None;
    let entry = &entries[state.entry];
    ui.horizontal(|ui| {
        ui.spacing = 10.0;
        let back = ui.add(Button::icon_only(Icon::ChevronLeft));
        marks.set("back", back.rect);
        if back.clicked() {
            leave = Some(Leave::Back);
        }
        back.on_hover_text(ui, "All Components");
        let row = one_row(ui, entry.name, &state.scene);
        title(ui, entry.name);
        ui.spacer();
        if row {
            switches(state, ui, marks);
        }
        let last = entries.len() - 1;
        let before = state.entry.checked_sub(1).unwrap_or(last);
        let after = if state.entry == last { 0 } else { state.entry + 1 };
        let items = [(Icon::ChevronUp, entries[before].name), (Icon::ChevronDown, entries[after].name)];
        let (picked, rect) = ui.scope(|ui| ButtonGroup::new(&items).show(ui));
        marks.set("neighbors", rect);
        if let Some(i) = picked {
            leave = Some(Leave::To([before, after][i]));
        }
    });
    leave
}

fn title_style(ui: &Ui) -> TextStyle {
    TextStyle::new(ui.ctx.theme.title_size + 2.0).weight(Weight::Bold)
}

/// Whether the switches fit beside the title.
fn one_row(ui: &mut Ui, name: &str, scene: &Scene) -> bool {
    let style = title_style(ui);
    let enabled = if can_disable(scene) { ENABLED } else { 0.0 };
    ui.layout_text(name, &style).size.x + AROUND + SWITCHES + enabled <= ui.max_rect.width()
}

/// A bar or a dialog is part of the window, not of a layout that can be
/// disabled.
fn can_disable(scene: &Scene) -> bool {
    !matches!(scene, Scene::Window { .. })
}

fn title(ui: &mut Ui, name: &str) {
    let room = (ui.available_width() - 110.0).max(60.0);
    let style = title_style(ui).truncate(room);
    let layout = ui.layout_text(name, &style);
    let rect = ui.allocate(layout.size);
    let dark = ui.surface.darkness() > 0.5;
    let shade = if dark { Color::black(0.32) } else { Color::white(0.55) };
    let color = ui.surface.text_color();
    let mut painter = ui.painter();
    painter.shadow(rect.expand2(vec2(10.0, 0.0)), 14.0, 18.0, shade);
    painter.text(rect.min, &layout, color);
    if let Some(node) = ui.access(ui.make_id("title"), Role::Heading, rect) {
        node.label(name);
    }
}

/// The example to show, and how where that does not fit beside the title.
fn controls(state: &mut State, entry: &Entry, app: &table::App, ui: &mut Ui, marks: &mut Marks) {
    let mut example = state.example;
    let titles: Vec<&str> = entry.examples.iter().map(|e: &Example| e.title).collect();
    let row = one_row(ui, entry.name, &state.scene);
    if row && titles.len() < 2 {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing = 10.0;
        if titles.len() > 1 {
            let style = TextStyle::new(ui.ctx.theme.body_size).weight(Weight::Semibold);
            let wide: f32 = titles.iter().map(|t| ui.layout_text(t, &style).size.x + 32.0).sum();
            if wide <= ui.max_rect.width() {
                let r = ui.add(Segmented::new(&mut example, &titles).fit());
                marks.set("examples", r.rect);
            } else {
                ComboBox::new(&mut example, &titles).show(ui);
            }
        }
        if !row {
            switches(state, ui, marks);
        }
    });
    if example != state.example {
        state.show_example(example, entry, &app.assets);
        ui.ctx.request_relayout();
    }
}

/// Light or dark, desktop or touch, enabled or not.
fn switches(state: &mut State, ui: &mut Ui, marks: &mut Marks) {
    let mut dark = state.dark.unwrap_or(ui.ctx.theme.dark) as usize;
    let mut touch = state.touch.unwrap_or(ui.ctx.theme.idiom == Idiom::Touch) as usize;
    let light = ui.segmented(&mut dark, &["Light", "Dark"]);
    marks.set("light", light.rect);
    if light.changed() {
        state.dark = Some(dark == 1);
    }
    let touched = ui.segmented(&mut touch, &["Desktop", "Touch"]);
    marks.set("touch", touched.rect);
    if touched.changed() {
        state.touch = Some(touch == 1);
    }
    if can_disable(&state.scene) {
        enabled(state, ui, marks);
    }
}

/// The switch for disabled widgets, on a capsule so its label reads over the
/// wallpaper.
fn enabled(state: &mut State, ui: &mut Ui, marks: &mut Marks) {
    let id = ui.make_id("enabled");
    let size: Vec2 = ui.ctx.try_get(id).unwrap_or(vec2(130.0, 36.0));
    let rect = ui.allocate(size + vec2(24.0, 0.0));
    let dark = ui.surface.darkness() > 0.5;
    let fill = if dark { Color::gray(0.13).alpha(0.80) } else { Color::white(0.72) };
    ui.painter().fill(rect, Corner::Capsule, fill);
    marks.set("enabled", rect);
    let inner = rect.shrink2(vec2(12.0, 0.0));
    let used = ui.row_in_rect("enabled row", inner, |ui| {
        ui.toggle(&mut state.enabled, "Enabled");
        ui.used().size()
    });
    let used = vec2(used.x, 36.0);
    if (used - size).length() > 0.5 {
        ui.ctx.request_relayout();
    }
    ui.ctx.set(id, used);
}

/// The component itself, in the light and the idiom the switches ask for.
fn on_stage(
    state: &mut State,
    app: &table::App,
    tiles: &mut table::State,
    ui: &mut Ui,
    Stage { place, full }: Stage,
    appear: f32,
) {
    let shown = match state.flight {
        Some(key) => ui.ctx.morph(key, table::flight_view(true), place),
        None => place,
    };
    let flying = state.flight.is_some_and(|key| ui.ctx.is_morphing(key));
    let theme = (ui.ctx.theme.dark, ui.ctx.theme.idiom);
    let dark = state.dark.unwrap_or(theme.0);
    ui.ctx.theme.dark = dark;
    if let Some(touch) = state.touch {
        ui.ctx.theme.idiom = if touch { Idiom::Touch } else { Idiom::Desktop };
    }
    let page = ui.ctx.theme.background_color();
    let plain = matches!(state.scene, Scene::Window { plain: true, .. }).then_some(page);
    let ground = app.ground(shown.size());
    let flat = ui.surface;
    ui.surface = Surface::Content { dark };
    // Without a tile to grow out of, the stage fades in with the page.
    let opacity = if state.flight.is_some() { 1.0 } else { appear };
    let mut painter = ui.painter();
    painter.opacity = opacity;
    painter.shadow(shown.translate(vec2(0.0, 4.0)), stage::CORNER, 16.0, Color::black(0.16));
    stage::ground(&mut painter, shown, stage::CORNER, ground, plain, dark);
    if flying {
        // The picture of the tile gives way to the component.
        let width = shown.width().min(shown.height() / 0.66);
        let at = Rect::from_center_size(shown.center(), vec2(width, width * 0.66));
        table::picture(tiles, app, state.entry, ui, at, (1.0 - appear * 1.6).clamp(0.0, 1.0), None);
    }
    let ready = !flying || !matches!(state.scene, Scene::Window { .. });
    if ready {
        let clip = ui.clip;
        ui.clip = clip.intersect(shown);
        ui.opacity = opacity * if flying { smooth(0.3, 0.9, appear) } else { 1.0 };
        let mask = ui.mask;
        ui.mask = ui.painter().add_mask(shown, stage::CORNER, false, Default::default());
        // At its full size from the start, in the middle of the growing stage.
        let at = Rect::from_center_size(shown.center(), vec2(place.width(), full));
        let content = ui.add_enabled(state.enabled, |ui| {
            ui.in_rect(("stage", state.example), at, |ui| stage::run(&mut state.scene, ui, at))
        });
        state.content = content.map(|size| size.y);
        (ui.clip, ui.mask) = (clip, mask);
    }
    ui.surface = flat;
    (ui.ctx.theme.dark, ui.ctx.theme.idiom) = theme;
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What there is to read: a line on what it is for, the code, and how to
/// create and change it. Returns how far the page has to scroll to follow a
/// selection in the code.
fn reference(state: &State, entry: &Entry, ui: &mut Ui, marks: &mut Marks) -> f32 {
    let mut pull = 0.0;
    ui.card(|ui| {
        ui.label(entry.summary);
        ui.horizontal(|ui| {
            ui.spacing = 18.0;
            ui.hyperlink("Documentation", &entry.guide_url());
            ui.hyperlink("API Reference", &entry.docs_url());
        });
    });
    ui.card(|ui| {
        ui.horizontal(|ui| {
            ui.subheading("Code");
            ui.spacer();
            let copy = ui.add(Button::new("Copy").icon(Icon::Copy).small());
            marks.set("copy", copy.rect);
            if copy.clicked() {
                ui.ctx.copy_text(state.code.text.as_str());
                ui.ctx.toast(Some(Icon::Copy), "Copied");
            }
        });
        let (moved, rect) = ui.scope(|ui| state.code.show(ui));
        pull = moved;
        marks.set("code", rect);
    });
    let about = entry.reference();
    if !about.create.is_empty() {
        ui.card(|ui| {
            ui.subheading(&entry.creating());
            for (i, api) in about.create.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                calls(ui, api);
            }
        });
    }
    for (of, options) in &about.options {
        ui.card(|ui| {
            ui.subheading(&format!("{of} modifiers"));
            table_of(ui, options);
        });
    }
    pull
}

/// How to call something, and what it does.
fn calls(ui: &mut Ui, api: &Api) {
    ui.spacing = 6.0;
    let color = ui.surface.text_color();
    ui.styled_text(&api.call, TextStyle::new(13.0).mono(), color);
    ui.secondary(&api.meaning);
}

/// The options with their type, default and meaning: columns where there is
/// room, else one below the other.
fn table_of(ui: &mut Ui, options: &[(Api, &'static str)]) {
    let width = ui.available_width();
    let (text, faint) = (ui.surface.text_color(), ui.surface.secondary_color());
    let mono = TextStyle::new(13.0).mono();
    let body = TextStyle::new(14.0);
    ui.spacing = 9.0;
    if width < COLUMNS {
        for (api, default) in options {
            ui.separator();
            let argument = &api.argument;
            let head = if argument.is_empty() {
                format!(".{}()", api.name)
            } else {
                format!(".{}({argument})", api.name)
            };
            ui.styled_text(&head, mono, text);
            ui.styled_text(&api.meaning, body, text);
            ui.caption(&format!("Default: {default}"));
        }
        return;
    }
    let parts = [0.21, 0.22, 0.22, 0.35];
    let line = |ui: &mut Ui, cells: [(&str, TextStyle, Color); 4]| {
        let mut x = 0.0;
        let mut placed = Vec::with_capacity(4);
        let mut height: f32 = 0.0;
        for ((words, style, color), part) in cells.into_iter().zip(parts) {
            let layout = ui.layout_text(words, &style.wrap(width * part - 14.0));
            height = height.max(layout.size.y);
            placed.push((x, layout, color));
            x += width * part;
        }
        let place = ui.allocate_min(vec2(width, height), vec2(300.0, height));
        for (x, layout, color) in &placed {
            ui.painter().text(place.min + vec2(*x, 0.0), layout, *color);
        }
        let words: Vec<&str> = cells.iter().map(|c| c.0).filter(|w| !w.is_empty()).collect();
        let id = ui.make_id(("option", cells[0].0));
        if let Some(node) = ui.access(id, Role::Label, place) {
            node.label(words.join(", "));
        }
    };
    let head = TextStyle::new(12.0).weight(Weight::Semibold);
    line(
        ui,
        [
            ("Modifier", head, faint),
            ("Type", head, faint),
            ("Default", head, faint),
            ("Description", head, faint),
        ],
    );
    for (api, default) in options {
        ui.separator();
        line(
            ui,
            [
                (&api.name, mono, text),
                (&api.argument, mono, faint),
                (default, mono, faint),
                (&api.meaning, body, text),
            ],
        );
    }
}
