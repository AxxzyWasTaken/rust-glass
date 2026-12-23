//! The components of the guide, one file each: what it is, the examples that
//! show it, and where to read more. The guide runs the examples and shows
//! their code from the same file.

mod alert;
mod button;
mod button_group;
mod card;
mod checkbox;
mod color_picker;
mod combo_box;
mod confirmation;
mod context_menu;
mod custom_glass;
mod date_picker;
mod date_time_row;
mod disclosure;
mod drag_and_drop;
mod drag_value;
mod flexible_space;
mod gauge;
mod glass_container;
mod image;
mod link;
mod menu_button;
mod modal;
mod navigation_bar;
mod navigation_list;
mod page_dots;
mod panel;
mod popup;
mod progress_bar;
mod radio;
mod reorder_list;
mod rows_and_grids;
mod scroll_area;
mod search_field;
mod section;
mod segmented;
mod settings_row;
mod sheet;
mod slider;
mod spinner;
mod split_button;
mod stepper;
mod swipe_actions;
mod tab_bar;
mod table;
mod text;
mod text_field;
mod thumbnail;
mod time_picker;
mod toast;
mod toggle;
mod toolbar;
mod tooltip;
mod wheel_picker;
mod window;

use crate::catalog::{Entry, Example, Group};

/// The source of a file of the crate, by its path from the `widgets` folder.
macro_rules! crate_source {
    ($file:literal) => {
        include_str!(concat!("../../../../crates/rust-glass/src/widgets/", $file, ".rs"))
    };
}
use crate_source;

/// Every entry, in the order the table shows them.
pub fn all() -> Vec<Entry> {
    vec![
        button::entry(),
        button_group::entry(),
        split_button::entry(),
        link::entry(),
        toggle::entry(),
        checkbox::entry(),
        radio::entry(),
        segmented::entry(),
        slider::entry(),
        stepper::entry(),
        drag_value::entry(),
        text::entry(),
        text_field::entry(),
        search_field::entry(),
        menu_button::entry(),
        combo_box::entry(),
        context_menu::entry(),
        color_picker::entry(),
        date_picker::entry(),
        time_picker::entry(),
        date_time_row::entry(),
        wheel_picker::entry(),
        navigation_bar::entry(),
        toolbar::entry(),
        tab_bar::entry(),
        page_dots::entry(),
        navigation_list::entry(),
        section::entry(),
        settings_row::entry(),
        table::entry(),
        disclosure::entry(),
        swipe_actions::entry(),
        reorder_list::entry(),
        drag_and_drop::entry(),
        alert::entry(),
        confirmation::entry(),
        modal::entry(),
        sheet::entry(),
        window::entry(),
        popup::entry(),
        tooltip::entry(),
        progress_bar::entry(),
        gauge::entry(),
        spinner::entry(),
        toast::entry(),
        rows_and_grids::entry(),
        flexible_space::entry(),
        card::entry(),
        scroll_area::entry(),
        panel::entry(),
        glass_container::entry(),
        image::entry(),
        thumbnail::entry(),
        custom_glass::entry(),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const LIBRARY: &str = include_str!("../../../../crates/rust-glass/src/lib.rs");
    const GUIDE: &str = include_str!("../../../../crates/rust-glass/GUIDE.md");

    /// What the prelude has from the widgets that is part of another entry:
    /// the answers of widgets, their values, and their settings.
    const PARTS: [&str; 7] = [
        "BarResponse",
        "ButtonKind",
        "ButtonSize",
        "GlassIcon",
        "GlassSource",
        "SwipeResponse",
        "TabBarResponse",
    ];

    /// The names after `crate::widgets` in the prelude.
    fn widgets() -> Vec<String> {
        let prelude = &LIBRARY[LIBRARY.find("pub mod prelude").unwrap()..];
        let mut out = Vec::new();
        for part in prelude.split("pub use crate::widgets::").skip(1) {
            let path = part[..part.find(';').unwrap()].rsplit_once("::").unwrap().1;
            let names = path.trim_matches(['{', '}']).split(',').map(str::trim);
            out.extend(names.filter(|n| !n.is_empty()).map(String::from));
        }
        out
    }

    #[test]
    fn every_widget_of_the_prelude_is_in_the_guide() {
        let entries = all();
        let mut words = HashSet::new();
        for e in &entries {
            for i in 0..e.examples.len() {
                let code = e.code(i);
                let word = |c: char| !c.is_alphanumeric() && c != '_';
                words.extend(code.split(word).map(String::from));
            }
            let about = e.reference();
            words.extend(about.create.iter().map(|a| a.name.clone()));
            words.extend(about.create.iter().filter_map(|a| Some(a.call.split_once("::")?.0.into())));
        }
        let widgets = widgets();
        assert!(widgets.len() > 50, "{widgets:?}");
        let missing: Vec<_> =
            widgets.iter().filter(|w| !words.contains(*w) && !PARTS.contains(&w.as_str())).collect();
        assert!(missing.is_empty(), "no example uses {missing:?}");
    }

    #[test]
    fn every_example_shows_its_code() {
        for e in all() {
            assert!(!e.examples.is_empty(), "{}", e.name);
            for (i, example) in e.examples.iter().enumerate() {
                let code = e.code(i);
                assert!(code.contains(&format!("fn {}(", example.function)), "{}: {code}", e.name);
                for other in e.examples.iter().filter(|o| o.function != example.function) {
                    let name = format!("fn {}(", other.function);
                    assert!(!code.contains(&name), "{}: {} also shows {name}", e.name, example.function);
                }
                assert!(syn::parse_file(&code).is_ok(), "{}: {code}", e.name);
                // It stands on its own in a project.
                for own in ["super::", "crate::", "crate_source", "Entry", "Example"] {
                    assert!(!code.contains(own), "{} shows {own}: {code}", e.name);
                }
                assert!(code.lines().count() > 4, "{}: {code}", e.name);
            }
        }
    }

    #[test]
    fn every_option_has_a_default_and_a_meaning() {
        let mut wrong = Vec::new();
        for e in all() {
            let about = e.reference();
            assert!(!about.create.is_empty(), "{} says nothing on how to create it", e.name);
            for api in &about.create {
                if api.meaning.is_empty() {
                    wrong.push(format!("{}: {} has no meaning", e.name, api.call));
                }
            }
            for (of, options) in &about.options {
                for (api, default) in options {
                    if default.is_empty() || api.meaning.is_empty() {
                        wrong.push(format!(
                            "{of}::{} default {default:?} meaning {:?}",
                            api.name, api.meaning
                        ));
                    }
                }
            }
            wrong.extend(e.unknown_defaults());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn links_go_to_pages_that_exist() {
        let headings: Vec<String> = GUIDE
            .lines()
            .filter(|l| l.starts_with('#'))
            .map(|l| crate::catalog::anchor(l.trim_start_matches('#').trim()))
            .collect();
        for e in all() {
            let url = e.guide_url();
            let anchor = url.rsplit_once('#').unwrap().1;
            assert!(headings.iter().any(|h| h == anchor), "{}: no heading {anchor}", e.name);
            e.check_docs();
        }
    }

    #[test]
    fn names_are_unique_and_in_the_order_of_the_groups() {
        let entries = all();
        let names: HashSet<_> = entries.iter().map(|e| e.name).collect();
        assert_eq!(names.len(), entries.len());
        let order: Vec<usize> = entries.iter().map(|e| e.group as usize).collect();
        assert!(order.is_sorted());
        for group in Group::ALL {
            assert!(entries.iter().any(|e| e.group == group), "{group:?} is empty");
        }
    }

    #[test]
    fn a_search_finds_names_and_groups() {
        let find =
            |query: &str| all().iter().filter(|e| e.matches(query)).map(|e| e.name).collect::<Vec<_>>();
        assert_eq!(find("tab bar"), ["Tab bar"]);
        assert!(find("PICKER").contains(&"Color picker"));
        assert!(find("lists").contains(&"Table"));
        // Other frameworks and the crate call some of them by another name.
        assert_eq!(find("switch"), ["Toggle"]);
        assert_eq!(find("PageDots"), ["Page control"]);
        assert_eq!(find("  ").len(), all().len());
        assert!(find("no such thing").is_empty());
    }
}
