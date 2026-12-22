//! A month calendar with groups of bar buttons: three share one piece of
//! glass in the navigation bar and two in the toolbar, as in iOS 27 Calendar.
//! The menu and the search grow out of the whole group and melt back into it.
//! A new event has rows that open a calendar or a clock.

use rust_glass::prelude::*;

use super::Marks;

/// The date the calendar opens on, fixed so captures stay the same.
const TODAY: Date = Date { year: 2026, month: 12, day: 22 };

const DAYS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

/// How the events of a day are drawn.
#[derive(Clone, Copy, PartialEq)]
enum View {
    Compact,
    Stacked,
    Details,
}

struct Event {
    day: Date,
    title: String,
    color: Color,
}

pub struct State {
    /// A day of the month on show.
    month: Date,
    selected: Date,
    view: View,
    events: Vec<Event>,
    query: String,
    adding: bool,
    title: String,
    all_day: bool,
    /// Start and end of the new event.
    starts: (Date, Time),
    ends: (Date, Time),
}

impl Default for State {
    fn default() -> Self {
        let event = |month, day, title: &str, color| Event {
            day: Date::new(2026, month, day),
            title: title.to_string(),
            color,
        };
        Self {
            month: TODAY,
            selected: TODAY,
            view: View::Stacked,
            events: vec![
                event(11, 27, "Dentist", Color::ORANGE),
                event(12, 1, "Rent", Color::BLUE),
                event(12, 4, "Train to Lyon", Color::PURPLE),
                event(12, 5, "Lyon", Color::PURPLE),
                event(12, 11, "Band practice", Color::GREEN),
                event(12, 16, "Library books due", Color::ORANGE),
                event(12, 22, "Dinner with Ada", Color::PINK),
                event(12, 22, "Call the bank", Color::BLUE),
                event(12, 31, "Fireworks", Color::RED),
            ],
            query: String::new(),
            adding: false,
            title: String::new(),
            all_day: false,
            starts: (TODAY, Time::new(17, 0)),
            ends: (TODAY, Time::new(18, 0)),
        }
    }
}

const VIEW_BAR: [BarItem<'static>; 3] =
    [BarItem::Icon(Icon::Layers), BarItem::Icon(Icon::Search), BarItem::Icon(Icon::Plus)];
const TOOLS: [BarItem<'static>; 4] = [
    BarItem::Text("Today"),
    BarItem::Spacer,
    BarItem::Icon(Icon::ChevronLeft),
    BarItem::Icon(Icon::ChevronRight),
];

pub fn show(state: &mut State, marks: &mut Marks, ctx: &mut Context, area: Rect) {
    let screen = Rect { min: vec2(area.min.x, 14.0), max: vec2(area.max.x - 14.0, area.max.y - 14.0) };
    let background = if ctx.theme.dark { Color::BLACK } else { Color::WHITE };
    region(ctx, "calendar", area, |ui| {
        ui.painter().fill(screen, 26.0, background);
        ui.clip = screen;
        let inner = Rect { min: screen.min + vec2(16.0, 72.0), max: screen.max - vec2(16.0, 92.0) };
        ui.in_rect("month", inner, |ui| month(ui, state, inner));
    });

    let year = state.month.year.to_string();
    let bar = NavigationBar::new("calendar")
        .title(&year)
        .trailing(&VIEW_BAR)
        .group(0..3)
        .edge_color(background)
        .screen_corner(26.0)
        .show(ctx, screen);
    if let Some(rect) = bar.item(0) {
        marks.set("calendar view", rect);
    }
    if let Some(rect) = bar.item(2) {
        marks.set("calendar add", rect);
    }
    let (view, search) = (Id::new("calendar view"), Id::new("calendar search"));
    match bar.clicked {
        Some(0) => ctx.set_popup(view, true),
        Some(1) => ctx.set_popup(search, true),
        Some(2) => {
            (state.starts.0, state.ends.0) = (state.selected, state.selected);
            state.adding = true;
        }
        _ => {}
    }
    if let Some(source) = bar.source(0) {
        popup_from(ctx, view, source.into(), 220.0, |ui| {
            for (option, name) in
                [(View::Compact, "Compact"), (View::Stacked, "Stacked"), (View::Details, "Details")]
            {
                if ui.add(MenuItem::new(name).checked(state.view == option)).clicked() {
                    state.view = option;
                    ui.ctx.set_popup(view, false);
                }
            }
        });
    }
    if let Some(source) = bar.source(1) {
        popup_from(ctx, search, source.into(), 280.0, |ui| {
            let width = ui.available_width();
            ui.add(TextEdit::new(&mut state.query).icon(Icon::Search).hint("Search events").width(width));
            let query = state.query.to_lowercase();
            let mut found = None;
            for event in state.events.iter().filter(|e| e.title.to_lowercase().contains(&query)) {
                if ui.add(MenuItem::new(&event.title).icon(Icon::Calendar)).clicked() {
                    found = Some(event.day);
                }
            }
            if let Some(day) = found {
                (state.month, state.selected) = (day, day);
                ui.ctx.set_popup(search, false);
            }
        });
    }

    let tools = Toolbar::new("calendar", &TOOLS).group(2..4).show(ctx, screen);
    match tools.clicked {
        Some(0) => (state.month, state.selected) = (TODAY, TODAY),
        Some(2) => state.month = state.month.add_months(-1),
        Some(3) => state.month = state.month.add_months(1),
        _ => {}
    }

    new_event(state, marks, ctx, screen);
}

/// The sheet for a new event.
fn new_event(state: &mut State, marks: &mut Marks, ctx: &mut Context, screen: Rect) {
    let State { title, all_day, starts, ends, events, adding, .. } = state;
    let mut done = false;
    let height = (screen.height() - 40.0).min(620.0);
    Sheet::new("calendar event").size(screen.width().min(460.0), height).within(screen).show(
        ctx,
        adding,
        |ui| {
            ui.subheading("New Event");
            let width = ui.available_width();
            ui.add(TextEdit::new(title).hint("Title").width(width));
            ui.bottom(|ui| {
                let add = Button::new("Add").prominent().width(width);
                done = ui.add_enabled(!title.trim().is_empty(), |ui| ui.add(add)).clicked();
            });
            ScrollArea::new().id("new event").show(ui, |ui| {
                let from = ui.next_pos();
                let before = *starts;
                ui.card(|ui| {
                    for (name, at) in [("Starts", &mut *starts), ("Ends", &mut *ends)] {
                        let row = DateTimeRow::new(name).date(&mut at.0).today(TODAY).tint(Color::RED);
                        let row = if *all_day { row } else { row.time(&mut at.1).minute_step(5) };
                        row.show(ui);
                        ui.separator();
                    }
                    SettingsRow::new("All-day").show(ui, |ui| {
                        ui.add(Toggle::new(all_day));
                    });
                });
                marks.set("event dates", Rect::from_min_size(from, vec2(width, 60.0)));
                // An event ends after it starts.
                if *starts != before && *ends < *starts {
                    *ends = (starts.0, Time::new(starts.1.hour + 1, starts.1.minute));
                }
            });
        },
    );
    if done {
        events.push(Event { day: starts.0, title: std::mem::take(title), color: Color::TEAL });
        *adding = false;
    }
}

/// The name of the month and a grid of its days.
fn month(ui: &mut Ui, state: &mut State, area: Rect) {
    let (text, secondary) = (ui.surface.text_color(), ui.surface.secondary_color());
    let title = ui.ctx.theme.typography.large_title;
    ui.styled_text(state.month.month_name(), title, text);
    let top = area.min.y + 52.0;
    let cell = vec2(area.width() / 7.0, ((area.max.y - top - 24.0) / 6.0).max(36.0));
    for (i, name) in DAYS.iter().enumerate() {
        let layout = ui.layout_text(name, &TextStyle::new(12.0).weight(Weight::Semibold));
        let at = vec2(area.min.x + (i as f32 + 0.5) * cell.x, top + 8.0);
        ui.painter().text(at - layout.size * 0.5, &layout, secondary);
    }
    let line_color = ui.surface.separator_color();
    let (year, month) = (state.month.year, state.month.month);
    let start = Date::new(year, month, 1).weekday();
    for day in 1..=Date::days_in_month(year, month) {
        let (column, row) = ((start + day - 1) % 7, (start + day - 1) / 7);
        let min = vec2(area.min.x + column as f32 * cell.x, top + 24.0 + row as f32 * cell.y);
        let rect = Rect::from_min_size(min, cell);
        let date = Date::new(year, month, day);
        let id = ui.make_id(("day", day));
        if ui.interact(id, rect, Sense::Click).clicked() {
            state.selected = date;
        }
        let (today, selected) = (date == TODAY, date == state.selected);
        let number = ui.layout_text(&day.to_string(), &TextStyle::new(17.0).weight(Weight::Semibold));
        let at = vec2(rect.center().x, min.y + 20.0);
        let mut p = ui.painter();
        if row > 0 {
            let line = Rect::from_min_size(min, vec2(cell.x, 0.5));
            p.fill(line, 0.0, line_color);
        }
        if selected {
            let fill = if today { Color::RED } else { text };
            p.fill(Rect::from_center_size(at, Vec2::splat(30.0)), Corner::Capsule, fill);
        }
        let color = match (selected, today, column > 4) {
            (true, true, _) => Color::WHITE,
            (true, false, _) => Color::gray(1.0 - text.r),
            (false, true, _) => Color::RED,
            (false, false, true) => secondary,
            _ => text,
        };
        p.text(at - number.size * 0.5, &number, color);
        events(ui, state, date, rect);
    }
}

/// The events of one day below its number: a dot, bars, or bars with titles.
fn events(ui: &mut Ui, state: &State, date: Date, cell: Rect) {
    let mut y = cell.min.y + 40.0;
    for event in state.events.iter().filter(|e| e.day == date) {
        let height = match state.view {
            View::Compact => 5.0,
            View::Stacked => 5.0,
            View::Details => 18.0,
        };
        if y + height > cell.max.y - 2.0 {
            break;
        }
        let bar = Rect::from_min_size(vec2(cell.min.x + 4.0, y), vec2(cell.width() - 8.0, height));
        match state.view {
            View::Compact => {
                let dot = Rect::from_center_size(vec2(cell.center().x, y + 2.5), Vec2::splat(5.0));
                ui.painter().fill(dot, Corner::Capsule, event.color);
                break;
            }
            View::Stacked => ui.painter().fill(bar, Corner::Capsule, event.color),
            View::Details => {
                let style = TextStyle::new(12.0).weight(Weight::Medium).truncate(bar.width() - 10.0);
                let title = ui.layout_text(&event.title, &style);
                let color = ui.surface.text_color();
                let mut p = ui.painter();
                p.fill(bar, 5.0, event.color.alpha(0.28));
                p.text(vec2(bar.min.x + 5.0, bar.center().y - title.size.y * 0.5), &title, color);
            }
        }
        y += height + 3.0;
    }
}
