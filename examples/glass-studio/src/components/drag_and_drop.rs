use rust_glass::prelude::*;

use super::{Entry, Example, Group, crate_source};

pub fn entry() -> Entry {
    Entry::new(
        "Drag and drop",
        Group::Lists,
        "Views that people can drag, and areas that accept what they drop.",
        include_str!("drag_and_drop.rs"),
    )
    .example(Example::card("Basket", 400.0, basket, |_| Fruit {
        shelf: ["Apple", "Pear", "Plum"].map(String::from).to_vec(),
        basket: vec!["Fig".to_string()],
    }))
    .tile_width(400.0)
    .guide("Drag and drop")
    .docs("ui/struct.Ui.html#method.drag_source")
    .function(crate_source!("drag_drop"), "drag_source")
    .function(crate_source!("drag_drop"), "drag_source_id")
    .function(crate_source!("drag_drop"), "drop_zone")
}

struct Fruit {
    shelf: Vec<String>,
    basket: Vec<String>,
}

fn basket(ui: &mut Ui, fruit: &mut Fruit) {
    ui.grid(2, 20.0, |ui, column| {
        if column == 0 {
            ui.caption("Shelf");
            for (i, name) in fruit.shelf.iter().enumerate() {
                ui.drag_source(name, i, |ui| {
                    ui.label(name);
                });
            }
        } else {
            ui.caption("Basket: drop here");
            let room = vec2(ui.available_width(), 90.0);
            let (_, dropped) = ui.drop_zone::<usize, _>("basket", room, |ui| {
                for name in &fruit.basket {
                    ui.label(name);
                }
            });
            if let Some(i) = dropped {
                let name = fruit.shelf.remove(i);
                fruit.basket.push(name);
            }
        }
    });
}
