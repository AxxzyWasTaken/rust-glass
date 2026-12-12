//! Glass settings exported from the rust-glass Glass Studio.

use rust_glass::prelude::*;

/// The `regular` material of the theme.
pub fn material() -> Material {
    Material {
        refraction: 22.5,
        light_range: (0.5, 1.0),
        tint: Some(Color::rgba(0.2, 0.4, 1.0, 0.3)),
        ..Material::REGULAR
    }
}

/// The theme, with `material()` and every other change.
pub fn theme() -> Theme {
    Theme {
        regular: material(),
        thick: Material {
            blur: 14.0,
            ..Material::THICK
        },
        dark: true,
        accent: Color::rgba(1.0, 0.5, 0.0, 1.0),
        glass_tint: 0.6,
        reduce_motion: true,
        ..Theme::default()
    }
}
