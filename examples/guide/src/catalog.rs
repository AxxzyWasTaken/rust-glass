//! The entries of the guide: a component, the examples that show it, and
//! where to read more.

use std::any::type_name;
use std::cell::OnceCell;
use std::rc::Rc;

use rust_glass::prelude::*;

use crate::source::{self, Api, Methods};

/// The kinds of components, in the order the table shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Buttons,
    Selection,
    Values,
    Text,
    Menus,
    Bars,
    Lists,
    Presentations,
    Feedback,
    Layout,
}

impl Group {
    pub const ALL: [Group; 10] = [
        Group::Buttons,
        Group::Selection,
        Group::Values,
        Group::Text,
        Group::Menus,
        Group::Bars,
        Group::Lists,
        Group::Presentations,
        Group::Feedback,
        Group::Layout,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Group::Buttons => "Buttons",
            Group::Selection => "Selection",
            Group::Values => "Numeric Input",
            Group::Text => "Text",
            Group::Menus => "Menus & Pickers",
            Group::Bars => "Navigation",
            Group::Lists => "Lists & Tables",
            Group::Presentations => "Presentation",
            Group::Feedback => "Feedback",
            Group::Layout => "Layout & Glass",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Group::Buttons => Icon::Drop,
            Group::Selection => Icon::Check,
            Group::Values => Icon::Sliders,
            Group::Text => Icon::Keyboard,
            Group::Menus => Icon::Ellipsis,
            Group::Bars => Icon::Home,
            Group::Lists => Icon::Filter,
            Group::Presentations => Icon::Window,
            Group::Feedback => Icon::Bell,
            Group::Layout => Icon::Layers,
        }
    }
}

/// Images the examples draw.
#[derive(Clone, Copy, Default)]
pub struct Assets {
    /// A square picture.
    pub photo: ImageId,
}

/// Draws in a rectangle of the window.
type DrawIn = Box<dyn FnMut(&mut Context, Rect)>;

/// Where an example is drawn.
pub enum Scene {
    /// In the middle of the stage, at most this wide, on a card or straight
    /// over the wallpaper.
    Middle { width: f32, card: bool, run: Box<dyn FnMut(&mut Ui)> },
    /// Across the stage on a card, for what takes the space it is given.
    Whole(Box<dyn FnMut(&mut Ui)>),
    /// In the window, within the rectangle of the stage: bars, panels,
    /// dialogs. `plain` puts a solid page behind it.
    Window { plain: bool, run: DrawIn },
}

/// One use of a component, with the code that draws it.
pub struct Example {
    pub title: &'static str,
    /// The function in the file of the component that draws it.
    pub function: &'static str,
    make: Rc<dyn Fn(&Assets) -> Scene>,
}

/// The name of a function from its type.
fn function_name<F>(_: &F) -> &'static str {
    let path = type_name::<F>();
    path.rsplit("::").next().unwrap_or(path)
}

impl Example {
    fn middle<S: 'static, F: Fn(&mut Ui, &mut S) + Copy + 'static>(
        title: &'static str,
        (width, card): (f32, bool),
        draw: F,
        state: impl Fn(&Assets) -> S + 'static,
    ) -> Self {
        let function = function_name(&draw);
        let make = move |a: &Assets| {
            let mut state = state(a);
            Scene::Middle { width, card, run: Box::new(move |ui| draw(ui, &mut state)) }
        };
        Self { title, function, make: Rc::new(make) }
    }

    /// Controls over the wallpaper, in the middle of the stage. `state` gives
    /// what the example starts with.
    pub fn over<S: 'static, F: Fn(&mut Ui, &mut S) + Copy + 'static>(
        title: &'static str,
        draw: F,
        state: impl Fn(&Assets) -> S + 'static,
    ) -> Self {
        Self::middle(title, (460.0, false), draw, state)
    }

    /// Content on a card at most `width` points wide.
    pub fn card<S: 'static, F: Fn(&mut Ui, &mut S) + Copy + 'static>(
        title: &'static str,
        width: f32,
        draw: F,
        state: impl Fn(&Assets) -> S + 'static,
    ) -> Self {
        Self::middle(title, (width, true), draw, state)
    }

    /// Content that takes the whole stage.
    pub fn whole<S: 'static, F: Fn(&mut Ui, &mut S) + Copy + 'static>(
        title: &'static str,
        draw: F,
        state: impl Fn(&Assets) -> S + 'static,
    ) -> Self {
        let name = function_name(&draw);
        let make = move |a: &Assets| {
            let mut state = state(a);
            Scene::Whole(Box::new(move |ui| draw(ui, &mut state)))
        };
        Self { title, function: name, make: Rc::new(make) }
    }

    /// Something that belongs to the window and not to a layout. It gets the
    /// rectangle of the stage.
    pub fn window<S: 'static, F: Fn(&mut Context, Rect, &mut S) + Copy + 'static>(
        title: &'static str,
        draw: F,
        state: impl Fn(&Assets) -> S + 'static,
    ) -> Self {
        let name = function_name(&draw);
        let make = move |a: &Assets| {
            let mut state = state(a);
            let run = Box::new(move |ctx: &mut Context, area| draw(ctx, area, &mut state));
            Scene::Window { plain: false, run }
        };
        Self { title, function: name, make: Rc::new(make) }
    }

    /// Puts a solid page behind an example of [`Self::window`].
    pub fn on_page(mut self) -> Self {
        let make = self.make.clone();
        self.make = Rc::new(move |a| match make(a) {
            Scene::Window { run, .. } => Scene::Window { plain: true, run },
            other => other,
        });
        self
    }

    /// The example with fresh state.
    pub fn scene(&self, assets: &Assets) -> Scene {
        (self.make)(assets)
    }
}

/// The options of a type: its source, its name, and the default of every
/// builder method.
struct Options {
    source: &'static str,
    of: &'static str,
    defaults: &'static [(&'static str, &'static str)],
}

/// One component of the guide.
pub struct Entry {
    pub name: &'static str,
    pub group: Group,
    /// What it is, in one sentence.
    pub summary: &'static str,
    /// The file of the component, for the code of its examples.
    file: &'static str,
    pub examples: Vec<Example>,
    /// What the tile draws, and the width of the window it shows.
    pub tile: Option<Example>,
    pub tile_width: f32,
    /// Height of the stage for what has no height of its own, and the most
    /// other content gets.
    pub height: f32,
    /// What else people call it, for the search.
    also: &'static [&'static str],
    guide: &'static str,
    docs: &'static str,
    options: Vec<Options>,
    functions: Vec<(&'static str, &'static str)>,
    reference: OnceCell<Reference>,
}

/// What the crate says about a component.
#[derive(Default)]
pub struct Reference {
    /// How to create it.
    pub create: Vec<Api>,
    /// The builder methods of each type, with their default.
    pub options: Vec<(&'static str, Vec<(Api, &'static str)>)>,
}

impl Entry {
    /// `file` is the source of the component file, from `include_str!`.
    pub fn new(name: &'static str, group: Group, summary: &'static str, file: &'static str) -> Self {
        Self {
            name,
            group,
            summary,
            file,
            examples: Vec::new(),
            tile: None,
            tile_width: 320.0,
            height: 260.0,
            also: &[],
            guide: "",
            docs: "",
            options: Vec::new(),
            functions: Vec::new(),
            reference: OnceCell::new(),
        }
    }

    /// Other names a search finds it by.
    pub fn also(mut self, names: &'static [&'static str]) -> Self {
        self.also = names;
        self
    }

    /// Links the section of the guide with this heading.
    pub fn guide(mut self, heading: &'static str) -> Self {
        self.guide = heading;
        self
    }

    /// Links this page of docs.rs, such as `widgets/button/struct.Button.html`.
    pub fn docs(mut self, page: &'static str) -> Self {
        self.docs = page;
        self
    }

    pub fn example(mut self, example: Example) -> Self {
        self.examples.push(example);
        self
    }

    /// Draws something else on the tile than the first example.
    pub fn tile(mut self, example: Example) -> Self {
        self.tile = Some(example);
        self
    }

    /// Width of the small window on the tile, 320 points by default. A wider
    /// one shows more at a smaller size.
    pub fn tile_width(mut self, width: f32) -> Self {
        self.tile_width = width;
        self
    }

    /// Height of the stage for an example that takes the room it is given,
    /// 260 points by default. Other examples get the height they need. Set it
    /// for one that opens to something tall, such as a calendar.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Lists how to create `of` and its builder methods, read from the crate
    /// source, with the default of each.
    pub fn options(
        mut self,
        source: &'static str,
        of: &'static str,
        defaults: &'static [(&'static str, &'static str)],
    ) -> Self {
        self.options.push(Options { source, of, defaults });
        self
    }

    /// Lists a function of the crate, or a method of `Ui`.
    pub fn function(mut self, source: &'static str, name: &'static str) -> Self {
        self.functions.push((source, name));
        self
    }

    pub fn code(&self, example: usize) -> String {
        source::snippet(self.file, self.examples[example].function).unwrap_or_default()
    }

    pub fn guide_url(&self) -> String {
        format!("https://docs.rs/rust-glass/latest/rust_glass/guide/index.html#{}", anchor(self.guide))
    }

    pub fn docs_url(&self) -> String {
        format!("https://docs.rs/rust-glass/latest/rust_glass/{}", self.docs)
    }

    /// How the page calls making one: "Creating a button".
    pub fn creating(&self) -> String {
        let name = self.name.to_lowercase();
        match self.name {
            "Drag and drop" | "Swipe actions" | "Text" | "Stacks and grids" => format!("Adding {name}"),
            _ if name.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("Creating an {name}"),
            _ => format!("Creating a {name}"),
        }
    }

    /// Returns `true` if every word of `query` is in the name, another name,
    /// the types of the crate or the group.
    pub fn matches(&self, query: &str) -> bool {
        let types: Vec<&str> = self.options.iter().map(|o| o.of).collect();
        let parts = [self.name, &self.also.join(" "), &types.join(" "), self.group.name()];
        let text = parts.join(" ").to_lowercase();
        query.to_lowercase().split_whitespace().all(|word| text.contains(word))
    }

    pub fn reference(&self) -> &Reference {
        self.reference.get_or_init(|| {
            let mut out = Reference::default();
            for o in &self.options {
                let Methods { create, options } = source::methods(o.source, o.of);
                out.create.extend(create);
                let default = |name: &str| o.defaults.iter().find(|d| d.0 == name).map_or("", |d| d.1);
                let options: Vec<_> = options.into_iter().map(|a| (default(&a.name), a)).collect();
                if !options.is_empty() {
                    out.options.push((o.of, options.into_iter().map(|(d, a)| (a, d)).collect()));
                }
            }
            out.create.extend(self.functions.iter().filter_map(|(file, name)| source::function(file, name)));
            out
        })
    }
}

/// The anchor docs.rs gives a heading.
pub fn anchor(heading: &str) -> String {
    heading.to_lowercase().replace(',', "").replace(' ', "-")
}

#[cfg(test)]
impl Entry {
    /// Defaults of methods that do not exist, such as a renamed one.
    pub fn unknown_defaults(&self) -> Vec<String> {
        let mut out = Vec::new();
        for o in &self.options {
            let known = source::methods(o.source, o.of).options;
            for (name, _) in o.defaults {
                if !known.iter().any(|a| a.name == *name) {
                    out.push(format!("{} has no option {name}", o.of));
                }
            }
        }
        out
    }

    /// Checks that the page of docs.rs shows something this entry lists.
    pub fn check_docs(&self) {
        let (page, method) = self.docs.split_once("#method.").unwrap_or((self.docs, ""));
        let (module, file) = page.rsplit_once('/').expect("a module and a page");
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/rust-glass/src/");
        let source = std::fs::read_to_string(format!("{root}{module}.rs")).expect(module);
        let (kind, name) = file.trim_end_matches(".html").split_once('.').expect("a kind and a name");
        assert!(source.contains(&format!("pub {kind} {name}")), "{}: no {kind} {name}", self.name);
        if !method.is_empty() {
            let listed =
                self.functions.iter().any(|(file, f)| *f == method && source::function(file, f).is_some());
            assert!(listed, "{}: no method {method}", self.name);
        }
    }
}
