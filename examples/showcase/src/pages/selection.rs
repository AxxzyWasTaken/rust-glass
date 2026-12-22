use rust_glass::prelude::*;

use super::{Marks, hint, section};

const ALBUMS: [&str; 6] = ["Favorites", "Lyon", "Map", "Recents", "Screenshots", "Selfies"];

/// Pages below the page dots.
const PLACES: usize = 4;

#[derive(Default)]
pub struct State {
    library: usize,
    period: usize,
    filter: usize,
    tab: usize,
    photo_tab: usize,
    query: String,
    place: usize,
    on_glass_period: usize,
    on_glass_level: f32,
    on_glass_switch: bool,
}

pub fn show(state: &mut State, marks: &mut Marks, covers: &[ImageId], ui: &mut Ui) {
    section(ui, "Segmented controls", |ui| {
        hint(ui, "Click a segment, or drag the selection. It lifts into a lens on the way.");
        let library = ui.segmented(&mut state.library, &["For You", "Library"]);
        marks.set("segmented control", library.rect);
        ui.segmented(&mut state.period, &["Day", "Week", "Month", "Year"]);
        ui.add(Segmented::new(&mut state.filter, &["All", "Invitations", "Photos", "Files", "Links"]).fit());
    });

    section(ui, "Tab bar", |ui| {
        hint(ui, "Drag across the bar. The selection lifts into a clear blob that stands out from it.");
        let space = ui.allocate(vec2(ui.available_width(), 96.0));
        let center = vec2(space.min.x + (space.width() * 0.5).min(230.0), space.center().y);
        if ui.clip.contains(center) {
            TabBar::new(&mut state.tab, &super::MUSIC_TABS).max_width(space.width()).show_at(
                ui.ctx,
                Id::new("demo tab bar"),
                center,
            );
            marks.set("tab bar", Rect::from_center_size(center, vec2(400.0, 62.0)));
        }
    });

    section(ui, "Search beside the tabs", |ui| {
        hint(ui, "Click the magnifier. It stretches into a field, and the close button parts from it.");
        let space = ui.allocate(vec2(ui.available_width(), 150.0));
        let mask = ui.mask;
        ui.mask = ui.painter().add_mask(space, 18.0, false, Default::default());
        if let Some(image) = covers.first() {
            let part = (space.height() / space.width()).min(1.0) * 0.5;
            let uv = Rect { min: vec2(0.0, 0.5 - part), max: vec2(1.0, 0.5 + part) };
            ui.painter().image(space, 0.0, *image, uv, Color::WHITE);
        }
        ui.mask = mask;
        let center = vec2(space.center().x, space.max.y - 48.0);
        if ui.clip.contains(center) {
            let tabs = [(Icon::Photo, "Library"), (Icon::Layers, "Collections")];
            let bar = TabBar::new(&mut state.photo_tab, &tabs)
                .max_width(space.width() - 28.0)
                .search(&mut state.query, "Search your library...")
                .show(ui.ctx, Id::new("photo tabs"), center);
            let title = if bar.searching {
                let query = state.query.to_lowercase();
                let found: Vec<_> =
                    ALBUMS.into_iter().filter(|a| a.to_lowercase().contains(&query)).collect();
                if found.is_empty() { "No Results".to_string() } else { found.join(", ") }
            } else {
                tabs[state.photo_tab].1.to_string()
            };
            let style = TextStyle::new(17.0).weight(Weight::Semibold).truncate(space.width() - 36.0);
            let title = ui.layout_text(&title, &style);
            ui.painter().text(space.min + vec2(18.0, 16.0), &title, Color::WHITE);
            let row = (space.width() - 28.0).min(352.0);
            marks.set(
                "photo search",
                Rect::from_center_size(center + vec2(row * 0.5 - 31.0, 0.0), vec2(62.0, 62.0)),
            );
        }
    });

    section(ui, "Page dots", |ui| {
        hint(ui, "Click beside the current dot, or hold the glass and drag across it.");
        let width = ui.available_width();
        let view = ui.allocate(vec2(width, 190.0));
        // The pages lie side by side and slide under the dots.
        let slide = ui.ctx.animate(Id::new("place"), state.place as f32, Tuning::new(0.45, 1.0));
        let clip = ui.clip;
        ui.clip = clip.intersect(view);
        let mask = ui.mask;
        ui.mask = ui.painter().add_mask(view, 18.0, false, Default::default());
        for (i, image) in covers.iter().take(PLACES).enumerate() {
            let page = view.translate(vec2((i as f32 - slide) * width, 0.0));
            let part = (view.height() / width).min(1.0) * 0.5;
            let uv = Rect { min: vec2(0.0, 0.5 - part), max: vec2(1.0, 0.5 + part) };
            ui.painter().image(page, 0.0, *image, uv, Color::WHITE);
        }
        (ui.clip, ui.mask) = (clip, mask);
        let dots = Rect::from_center_size(vec2(view.center().x, view.max.y - 36.0), vec2(104.0, 48.0));
        ui.in_rect("dots", dots, |ui| {
            ui.add(PageDots::new(&mut state.place, PLACES).first_icon(Icon::Location));
        });
        marks.set("page dots", dots);
    });

    section(ui, "On a glass panel", |ui| {
        hint(ui, "Controls take their colors from the glass below them.");
        let material = ui.ctx.theme.thick;
        ui.glass_panel(material, |ui| {
            ui.segmented(&mut state.on_glass_period, &["Day", "Week", "Month", "Year"]);
            ui.add(Slider::new(&mut state.on_glass_level, 0.0..=1.0));
            ui.toggle(&mut state.on_glass_switch, "Switch on glass");
        });
    });
}
