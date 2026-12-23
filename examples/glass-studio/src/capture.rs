//! Renders the app without a window: the table, every component in light
//! and dark, and the studio.

use example_support::bench::{Sheet, click, interaction};
use example_support::rig::{self, DUNES, GRID, PETALS, PHOTOS, RIBBONS};
use example_support::{Backdrop, Marks, Pages, art};
use rust_glass::input::{Event, Key};
use rust_glass::prelude::*;

use crate::catalog::Group;
use crate::{GlassStudio, Place};

type Rig = rig::Rig<GlassStudio>;

/// A page to render.
#[derive(Clone, Copy)]
pub enum Page {
    Place(Place),
    /// The component of this name.
    Component(&'static str),
}

impl GlassStudio {
    fn find(&self, name: &str) -> usize {
        self.entries.iter().position(|e| e.name == name).expect("a component of that name")
    }
}

impl Pages for GlassStudio {
    type Page = Page;
    fn create() -> Self {
        Self::new()
    }
    fn pages() -> Vec<Page> {
        vec![
            Page::Place(Place::Components(None)),
            Page::Place(Place::Components(Some(Group::Menus))),
            Page::Component("Button"),
            Page::Component("Date picker"),
            Page::Component("Tab bar"),
            Page::Place(Place::Studio),
        ]
    }
    fn title(page: Page) -> String {
        match page {
            Page::Place(Place::Components(None)) => "All Components".into(),
            Page::Place(Place::Components(Some(g))) => g.name().into(),
            Page::Place(Place::Studio) => "Glass Studio".into(),
            Page::Place(Place::Look) => "Appearance".into(),
            Page::Component(name) => name.into(),
        }
    }
    fn wallpaper(page: Page) -> usize {
        match page {
            Page::Place(Place::Components(Some(_))) => PETALS,
            Page::Component("Date picker") => DUNES,
            _ => RIBBONS,
        }
    }
    fn go(&mut self, page: Page) {
        match page {
            Page::Place(place) => self.go_to(place),
            Page::Component(name) => {
                self.go_to(Place::Components(None));
                self.open(self.find(name), None);
            }
        }
    }
    fn backdrop(&mut self) -> &mut Backdrop {
        &mut self.backdrop
    }
    fn marks(&self) -> &Marks {
        &self.marks
    }
}

/// Renders the pages, every example of every component in light and dark, a
/// tile that opens and closes, and a search.
pub fn pages(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::new(1770, 1170, 1.5)?;
    let report = rig.report(dir)?;
    println!("{report}");
    std::fs::write(format!("{dir}/timings.txt"), &report).map_err(|e| e.to_string())?;

    let table = Page::Place(Place::Components(None));
    // A tile grows into its component and goes back to it.
    rig.open(table, RIBBONS);
    rig.click(rig.mark("Toggle"));
    for (name, frames) in [("open_1", 3), ("open_2", 4), ("open_3", 5), ("open_4", 8)] {
        rig.wait(frames);
        rig.save(&format!("{dir}/shot_{name}.png"))?;
    }
    rig.settle(1.5);
    rig.step(&[Event::Key(Key::Escape)]);
    for (name, frames) in [("close_1", 3), ("close_2", 5), ("close_3", 8)] {
        rig.wait(frames);
        rig.save(&format!("{dir}/shot_{name}.png"))?;
    }
    // The rest of the table.
    rig.settle(1.5);
    for part in 1..=5 {
        rig.scroll(vec2(700.0, 500.0), 640.0);
        rig.save(&format!("{dir}/shot_table_{part}.png"))?;
    }
    // Searches that find something and nothing.
    rig.open(table, PETALS);
    for (name, text) in [("search", "picker"), ("nothing", " for nothing")] {
        rig.click(rig.mark("search"));
        rig.step(&[Event::Text(text.into())]);
        rig.settle(1.5);
        rig.save(&format!("{dir}/shot_{name}.png"))?;
    }
    rig.app.table.query.clear();

    // The modifiers below the code, a selection in it, a menu that is open, the touch form and a
    // disabled component.
    rig.open(Page::Component("Slider"), PETALS);
    rig.scroll(vec2(700.0, 700.0), 560.0);
    rig.save(&format!("{dir}/shot_options.png"))?;
    rig.open(Page::Component("Toggle"), PETALS);
    let code = rig.app.marks.rect("code");
    rig.move_to(code.min + vec2(80.0, 50.0));
    rig.step(&[Event::PointerDown]);
    rig.step(&[Event::PointerMoved(code.min + vec2(230.0, 180.0))]);
    rig.step(&[Event::PointerUp]);
    rig.settle(1.0);
    rig.save(&format!("{dir}/shot_selection.png"))?;
    rig.open(Page::Component("Menu button"), RIBBONS);
    rig.click(rig.mark("stage"));
    rig.settle(1.5);
    rig.save(&format!("{dir}/shot_menu.png"))?;
    for (name, component) in [("touch", "Toggle"), ("disabled", "Button")] {
        rig.open(Page::Component(component), RIBBONS);
        let open = rig.app.open.as_mut().expect("the component is open");
        (open.dark, open.touch, open.enabled) = (Some(false), Some(true), name == "touch");
        rig.settle(1.5);
        rig.save(&format!("{dir}/shot_{name}.png"))?;
    }

    // Glass Studio on each photo wallpaper.
    for (i, wallpaper) in art::WALLPAPERS.iter().enumerate().skip(PHOTOS) {
        rig.open(Page::Place(Place::Studio), i);
        rig.save(&format!("{dir}/shot_wallpaper_{}.png", wallpaper.name.to_lowercase()))?;
    }

    // Every component, light over one wallpaper and dark over another.
    for entry in 0..rig.app.entries.len() {
        let (name, examples) = (rig.app.entries[entry].name, rig.app.entries[entry].examples.len());
        for (light, wallpaper) in [("light", PETALS), ("dark", RIBBONS)] {
            rig.open(Page::Component(name), wallpaper);
            for example in 0..examples {
                let app = &mut rig.app;
                let open = app.open.as_mut().expect("the component is open");
                open.show_example(example, &app.entries[entry], &app.assets);
                rig.settle(1.5);
                let file = name.to_lowercase().replace(' ', "_");
                rig.save(&format!("{dir}/component_{entry:02}_{file}_{}_{light}.png", example + 1))?;
            }
        }
    }
    Ok(())
}

/// Renders the pictures of the preview folder that show Glass Studio, with a
/// lens of each kind of glass.
pub fn preview(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::new(2360, 1600, 2.0)?;
    let shots = [
        ("lab-clear", 1, Material::CLEAR, vec2(560.0, 520.0), 200.0, RIBBONS),
        ("lab-lens", 3, Material::LENS.scaled(3.2), vec2(560.0, 520.0), 190.0, RIBBONS),
        ("lab-thick", 2, Material::THICK, vec2(560.0, 520.0), 210.0, RIBBONS),
        ("lab-regular", 0, Material::REGULAR, vec2(560.0, 520.0), 160.0, RIBBONS),
        ("lab-grid", 1, Material::CLEAR, vec2(560.0, 520.0), 200.0, GRID),
    ];
    let theme = rig.host.ctx.theme.clone();
    for (name, editing, material, position, size, wallpaper) in shots {
        rig.open(Page::Place(Place::Studio), wallpaper);
        let studio = &mut rig.app.studio;
        (studio.editing, studio.position, studio.size) = (editing, position, size);
        let t = &mut rig.host.ctx.theme;
        *[&mut t.regular, &mut t.clear, &mut t.thick, &mut t.lens][editing] = material;
        rig.settle(2.0);
        rig.save(&format!("{dir}/{name}.png"))?;
        rig.host.ctx.theme = theme.clone();
    }
    rig.open(Page::Place(Place::Components(None)), RIBBONS);
    rig.save(&format!("{dir}/glass-studio.png"))?;
    rig.open(Page::Component("Button"), RIBBONS);
    rig.save(&format!("{dir}/glass-studio-code.png"))
}

/// The interactions of the app in the frame budget.
pub fn interactions(sheet: &mut Sheet, rig: &mut Rig) {
    let table = Page::Place(Place::Components(None));
    rig.open(table, RIBBONS);
    let up = click(rig, "Button", Vec2::ZERO);
    interaction(sheet, rig, "component open", &up);
    interaction(sheet, rig, "component close", &[Event::Key(Key::Escape)]);

    rig.open(table, RIBBONS);
    let over = vec2(700.0, 500.0);
    rig.move_to(over);
    interaction(sheet, rig, "table scroll", &[Event::Scroll(vec2(0.0, -900.0))]);
}
