//! The table of every component: a tile each, drawn live, with its name
//! below. A tile grows into the component when it is opened.

use rust_glass::accessibility::Role;
use rust_glass::context::Cursor;
use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::{scroll_offset, set_scroll_offset};

use example_support::{Backdrop, Marks, page_title};

use crate::catalog::{Entry, Group, Scene};
use crate::stage::{self, Ground};

/// Narrowest a tile gets where there is room for more than two in a row.
const TILE: f32 = 190.0;
const GAP: f32 = 16.0;
/// Height of a tile as a part of its width.
const SHAPE: f32 = 0.66;
/// Room for the name below a tile.
const NAME: f32 = 30.0;
pub const CORNER: f32 = 18.0;

#[derive(Default)]
pub struct State {
    pub query: String,
    /// The content of the tiles, made when they first show.
    scenes: Vec<Option<Scene>>,
    /// Where the page was scrolled to before a component opened.
    offset: Option<Vec2>,
    search: Option<Id>,
    focus_search: bool,
}

impl State {
    /// The state of the tiles is lost with the images they draw.
    pub fn reset(&mut self) {
        self.scenes.clear();
    }

    /// Puts the page back where it was when it shows again.
    pub fn restore(&mut self, offset: Vec2) {
        self.offset = Some(offset);
    }

    pub fn focus_search(&mut self) {
        self.focus_search = true;
    }

    pub fn scene(&mut self, i: usize, entry: &Entry, app: &App) -> &mut Scene {
        if self.scenes.len() <= i {
            self.scenes.resize_with(i + 1, || None);
        }
        let example = entry.tile.as_ref().unwrap_or(&entry.examples[0]);
        self.scenes[i].get_or_insert_with(|| example.scene(&app.assets))
    }
}

/// What the table needs from the app.
pub struct App<'a> {
    pub entries: &'a [Entry],
    pub assets: crate::catalog::Assets,
    pub backdrop: &'a Backdrop,
    /// The entry that is on its way back from its page, and the key of its
    /// flight.
    pub returning: Option<(usize, Id)>,
}

impl App<'_> {
    /// The wallpaper behind a stage of `size`.
    pub fn ground(&self, size: Vec2) -> Ground {
        Ground { image: self.backdrop.image(), uv: self.backdrop.cover(size) }
    }
}

/// What was opened, and from where.
pub struct Opened {
    pub entry: usize,
    pub tile: Rect,
    pub offset: Vec2,
}

/// The view that shows a flying tile, for [`Context::morph`].
pub fn flight_view(open: bool) -> Id {
    Id::new(if open { "component" } else { "table" })
}

/// How many tiles fit in a row.
pub fn columns(width: f32) -> usize {
    (((width + GAP) / (TILE + GAP)) as usize).clamp(2, 6)
}

/// Draws the tiles of `group`, or of every group, that match the search.
/// Returns the one that was opened.
pub fn show(
    state: &mut State,
    app: &App,
    marks: &mut Marks,
    group: Option<Group>,
    ctx: &mut Context,
    area: Rect,
    insets: (f32, f32),
) -> Option<Opened> {
    let mut opened = None;
    let mut tiles: Vec<(Id, Rect)> = Vec::new();
    region(ctx, "table", area, |ui| {
        if let Some(offset) = state.offset.take() {
            set_scroll_offset(ui, "tiles", offset);
        }
        let offset = scroll_offset(ui, "tiles");
        // The tile that flies back is drawn over the others.
        let mut returning = None;
        ScrollArea::new().id("tiles").fade(20.0, 20.0).insets(insets.0, insets.1).show(ui, |ui| {
            ui.max_rect.max.x -= 14.0;
            ui.spacing = 14.0;
            header(state, group, ui, marks);
            let shown: Vec<Group> =
                Group::ALL.into_iter().filter(|g| group.is_none_or(|only| only == *g)).collect();
            let mut any = false;
            for g in shown {
                let of_group: Vec<usize> = (0..app.entries.len())
                    .filter(|&i| app.entries[i].group == g && app.entries[i].matches(&state.query))
                    .collect();
                if of_group.is_empty() {
                    continue;
                }
                any = true;
                if group.is_none() {
                    ui.space(4.0);
                    group_title(ui, g.name());
                }
                let width = ui.available_width();
                let n = columns(width);
                let tile = (width - GAP * (n as f32 - 1.0)) / n as f32;
                let size = vec2(tile, (tile * SHAPE).round());
                let rows = of_group.len().div_ceil(n);
                let row = size.y + NAME + GAP;
                let height = rows as f32 * row - GAP;
                let least = vec2(240.0, height);
                let place = ui.allocate_min(vec2(width, height), least);
                for (k, &i) in of_group.iter().enumerate() {
                    let at = vec2((k % n) as f32 * (tile + GAP), (k / n) as f32 * row);
                    let rect = Rect::from_min_size(place.min + at, size);
                    let r = tile_response(ui, i, &app.entries[i], rect);
                    tiles.push((r.id, rect));
                    marks.set(app.entries[i].name, rect);
                    if r.clicked() {
                        opened = Some(Opened { entry: i, tile: rect, offset });
                    }
                    if let Some((which, key)) = app.returning
                        && which == i
                    {
                        let shown = ui.ctx.morph(key, flight_view(false), rect);
                        if ui.ctx.is_morphing(key) {
                            returning = Some((i, rect, shown));
                            continue;
                        }
                    }
                    draw(state, app, i, ui, rect, r.id);
                }
            }
            if !any {
                nothing(ui, &state.query);
            }
        });
        if let Some((i, rest, shown)) = returning {
            fly(state, app, i, ui, rest, shown);
        }
        arrows(ui, &tiles);
    });
    opened
}

fn header(state: &mut State, group: Option<Group>, ui: &mut Ui, marks: &mut Marks) {
    let title = group.map_or("Components", Group::name);
    let width = ui.available_width();
    let field = if width > 560.0 { 260.0 } else { width };
    let mut search = |ui: &mut Ui| {
        let r = ui.add(TextEdit::new(&mut state.query).hint("Search components").search().width(field));
        marks.set("search", r.rect);
        state.search = Some(r.id);
    };
    if width > 560.0 {
        ui.horizontal(|ui| {
            page_title(ui, title);
            ui.spacer();
            search(ui);
        });
    } else {
        page_title(ui, title);
        search(ui);
    }
    if std::mem::take(&mut state.focus_search)
        && let Some(id) = state.search
    {
        ui.ctx.move_focus_to(id);
    }
}

/// The name of a group, on a soft shade like the page title.
fn group_title(ui: &mut Ui, name: &str) {
    let style = TextStyle::new(17.0).weight(Weight::Semibold);
    let layout = ui.layout_text(name, &style);
    let rect = ui.allocate(layout.size);
    let dark = ui.surface.darkness() > 0.5;
    let shade = if dark { Color::black(0.30) } else { Color::white(0.50) };
    let color = ui.surface.text_color();
    let mut painter = ui.painter();
    painter.shadow(rect.expand2(vec2(8.0, 0.0)), 10.0, 14.0, shade);
    painter.text(rect.min, &layout, color);
    if let Some(node) = ui.access(ui.make_id(("group", name)), Role::Heading, rect) {
        node.label(name);
    }
}

fn nothing(ui: &mut Ui, query: &str) {
    ui.card(|ui| {
        ui.strong("No component found");
        ui.secondary(&format!(
            "Nothing is named \"{}\". Try the name of a group, such as Lists.",
            query.trim()
        ));
    });
}

/// Makes a tile react, also while it is scrolled out of view, so Tab and the
/// arrow keys reach every one.
fn tile_response(ui: &mut Ui, i: usize, entry: &Entry, rect: Rect) -> Response {
    let id = Id::new(("tile", i));
    let whole = Rect { min: rect.min, max: rect.max + vec2(0.0, NAME) };
    let r = ui.interact(id, whole, Sense::Click);
    ui.focusable(id);
    if let Some(node) = ui.access(id, Role::Button, whole) {
        node.label(format!("{}, {}", entry.name, entry.group.name()));
    }
    if r.hovered() {
        ui.ctx.cursor = Cursor::Pointer;
    }
    r
}

/// A tile at rest and its name.
fn draw(state: &mut State, app: &App, i: usize, ui: &mut Ui, rect: Rect, id: Id) {
    let whole = Rect { min: rect.min, max: rect.max + vec2(0.0, NAME) };
    if !whole.intersect(ui.clip).is_positive() {
        return;
    }
    let edge = ui.surface.separator_color();
    ui.painter().shadow(rect.translate(vec2(0.0, 3.0)), CORNER, 10.0, Color::black(0.16));
    picture(state, app, i, ui, rect, 1.0, Some(app.ground(rect.size())));
    ui.painter().stroke(rect, CORNER, 1.0, edge);
    ui.focus_ring(id, rect, CORNER);
    name(ui, app.entries[i].name, rect);
}

fn name(ui: &mut Ui, name: &str, tile: Rect) {
    let style = TextStyle::new(ui.ctx.theme.body_size).weight(Weight::Medium).truncate(tile.width());
    let layout = ui.layout_text(name, &style);
    let place = Rect { min: vec2(tile.min.x, tile.max.y), max: vec2(tile.max.x, tile.max.y + NAME) };
    let text = Rect::from_center_size(place.center(), layout.size);
    let dark = ui.surface.darkness() > 0.5;
    let shade = if dark { Color::black(0.34) } else { Color::white(0.55) };
    let color = ui.surface.text_color();
    let mut painter = ui.painter();
    painter.shadow(text.expand2(vec2(6.0, 0.0)), 10.0, 12.0, shade);
    painter.text(text.min, &layout, color);
}

/// The live picture on a tile, drawn in `rect`: over its own ground, or over
/// what is there already.
pub fn picture(
    state: &mut State,
    app: &App,
    i: usize,
    ui: &mut Ui,
    rect: Rect,
    opacity: f32,
    ground: Option<Ground>,
) {
    let entry = &app.entries[i];
    let window = vec2(entry.tile_width, entry.tile_width * SHAPE);
    let scene = state.scene(i, entry, app);
    let before = ui.opacity;
    ui.opacity *= opacity;
    Thumbnail::new(("tile", i), window).corner(CORNER).show(ui, rect, |ctx| {
        stage::thumbnail(scene, ctx, ground);
    });
    ui.opacity = before;
}

/// The tile on its way back from its page.
fn fly(state: &mut State, app: &App, i: usize, ui: &mut Ui, rest: Rect, shown: Rect) {
    let entry = &app.entries[i];
    let (dark, page) = (ui.ctx.theme.dark, ui.ctx.theme.background_color());
    let plain = matches!(state.scene(i, entry, app), Scene::Window { plain: true, .. }).then_some(page);
    stage::ground(&mut ui.painter(), shown, CORNER, app.ground(shown.size()), plain, dark);
    // The picture keeps its shape in the middle and fades in as the stage
    // shrinks to it.
    let width = shown.width().min(shown.height() / SHAPE);
    let place = Rect::from_center_size(shown.center(), vec2(width, width * SHAPE));
    let away = (shown.width() - rest.width()).abs() / rest.width().max(1.0);
    picture(state, app, i, ui, place, (1.3 - away * 0.6).clamp(0.0, 1.0), None);
    name(ui, entry.name, rest);
}

/// Moves the keyboard focus between tiles with the arrow keys.
fn arrows(ui: &mut Ui, tiles: &[(Id, Rect)]) {
    let Some(at) = tiles.iter().position(|t| ui.ctx.shows_focus(t.0)) else { return };
    let from = tiles[at].1;
    // The tile nearest in the next row, up or down.
    let row = |down: bool| {
        let beyond = |r: &Rect| if down { r.min.y > from.max.y } else { r.max.y < from.min.y };
        tiles.iter().filter(|t| beyond(&t.1)).min_by(|a, b| {
            let far = |r: &Rect| (r.min.y - from.min.y).abs() * 100.0 + (r.min.x - from.min.x).abs();
            far(&a.1).total_cmp(&far(&b.1))
        })
    };
    let steps = [
        (Key::Left, at.checked_sub(1).map(|i| tiles[i].0)),
        (Key::Right, tiles.get(at + 1).map(|t| t.0)),
        (Key::Up, row(false).map(|t| t.0)),
        (Key::Down, row(true).map(|t| t.0)),
        (Key::Home, tiles.first().map(|t| t.0)),
        (Key::End, tiles.last().map(|t| t.0)),
    ];
    for (key, to) in steps {
        if ui.ctx.input.take_key(key)
            && let Some(to) = to
        {
            ui.ctx.move_focus_to(to);
        }
    }
}
