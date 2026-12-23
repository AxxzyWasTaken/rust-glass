//! What the example apps share: the wallpaper and its settings, headless
//! renders, and the frame budget.

pub mod art;
pub mod backdrop;
pub mod bench;
pub mod rig;

use std::collections::HashMap;

use rust_glass::prelude::*;

pub use backdrop::Backdrop;
pub use rig::{Pages, Rig};

/// Rectangles of widgets that the capture code presses and drags.
#[derive(Default)]
pub struct Marks(HashMap<&'static str, Rect>);

impl Marks {
    pub fn set(&mut self, name: &'static str, rect: Rect) {
        self.0.insert(name, rect);
    }

    /// Rectangle of a marked widget. Panics if the widget was never drawn.
    pub fn rect(&self, name: &str) -> Rect {
        *self.0.get(name).unwrap_or_else(|| panic!("nothing marked as {name}"))
    }
}

/// The page title, on a soft shade so it reads over any wallpaper.
pub fn page_title(ui: &mut Ui, title: &str) {
    let style = TextStyle::new(ui.ctx.theme.title_size + 4.0).weight(Weight::Bold).wrap(ui.available_width());
    let layout = ui.layout_text(title, &style);
    let rect = ui.allocate(layout.size);
    let dark = ui.surface.darkness() > 0.5;
    let shade = if dark { Color::black(0.32) } else { Color::white(0.55) };
    let color = ui.surface.text_color();
    let mut painter = ui.painter();
    painter.shadow(rect.expand2(vec2(10.0, 2.0)), 14.0, 18.0, shade);
    painter.text(rect.min, &layout, color);
}

/// The tabs of a music app.
pub const MUSIC_TABS: [(Icon, &str); 5] = [
    (Icon::Home, "Home"),
    (Icon::Grid, "New"),
    (Icon::Wifi, "Radio"),
    (Icon::Music, "Library"),
    (Icon::Search, "Search"),
];

/// The argument after `flag` on the command line, or `captures` when the
/// flag is the last one.
pub fn flag(flag: &str) -> Option<String> {
    let mut args = std::env::args().skip_while(|a| a != flag);
    args.next()?;
    Some(args.next().unwrap_or_else(|| "captures".into()))
}

/// The files of `--compare BASE HEAD`.
pub fn compare_flag() -> Option<Result<(), String>> {
    let mut args = std::env::args().skip_while(|a| a != "--compare");
    args.next()?;
    Some(match (args.next(), args.next()) {
        (Some(base), Some(head)) => bench::compare(&base, &head),
        _ => Err("usage: --compare BASE HEAD, each a file or a list of files separated by commas".into()),
    })
}

/// Prints an error and ends the process with a failure.
pub fn exit_with(result: Result<(), String>) {
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// Counts heap allocations, for the frame budget.
struct Counting;

static ALLOCATIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

// SAFETY: every call goes to the system allocator unchanged.
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // SAFETY: same contract as the caller's.
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        // SAFETY: same contract as the caller's.
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // SAFETY: same contract as the caller's.
        unsafe { std::alloc::System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Heap allocations and reallocations since the start.
pub fn allocations() -> u64 {
    ALLOCATIONS.load(std::sync::atomic::Ordering::Relaxed)
}
