//! Glass Studio settings as Rust: `glass_theme.rs`, with a `material()` and
//! a `theme()` to drop into a project, and the way back from such a file.
//!
//! Every value that matches the preset or `Theme::default()` is left out,
//! so the file shows only what was changed.

use rust_glass::prelude::*;

/// One number of a [`Material`]: its Rust name, its label in the studio, the
/// range of its slider, and how to read and write it. Pairs such as
/// `light_range` appear as two fields, `light_range.0` and `light_range.1`.
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub range: (f32, f32),
    pub get: fn(&Material) -> f32,
    pub set: fn(&mut Material, f32),
}

macro_rules! fields {
    ($($label:literal $first:ident $(. $rest:tt)? => $lo:literal..$hi:literal),* $(,)?) => {
        &[$(Field {
            name: concat!(stringify!($first) $(, ".", stringify!($rest))?),
            label: $label,
            range: ($lo, $hi),
            get: |m| m.$first $(. $rest)?,
            set: |m, v| m.$first $(. $rest)? = v,
        }),*]
    };
}

/// Every number of a material, in groups for the studio.
pub const GROUPS: &[(&str, &[Field])] = &[
    (
        "Bend",
        fields![
            "Refraction" refraction => 0.0..80.0,
            "Depth" depth => 1.0..60.0,
            "Outer ring" outer_refraction => 0.0..20.0,
            "Outer width" outer_depth => 0.5..20.0,
            "Pinch" pinch => 0.0..30.0,
            "Pinch width" pinch_width => 2.0..60.0,
            "Sideways" sideways => 0.0..1.0,
            "Dispersion" dispersion => 0.0..1.5,
            "Corner color" corner_dispersion => 0.0..1.0,
            "Color along edge" across_dispersion => 0.0..1.0,
            "Magnify" magnify => 0.6..2.0,
        ],
    ),
    (
        "Frost",
        fields![
            "Blur" blur => 0.0..24.0,
            "Saturation" saturation => 0.0..2.5,
            "Light floor" light_range.0 => 0.0..1.0,
            "Light ceiling" light_range.1 => 0.0..1.0,
            "Dark floor" dark_range.0 => 0.0..1.0,
            "Dark ceiling" dark_range.1 => 0.0..1.0,
            "Light slope" range_slope.0 => 0.0..2.0,
            "Dark slope" range_slope.1 => 0.0..2.0,
            "Tint follows" tint_follow => 0.0..1.0,
            "Tint setting" glass_tint_response => 0.0..1.0,
        ],
    ),
    (
        "Edge",
        fields![
            "Rim" rim => 0.0..1.0,
            "Rim width" rim_width => 0.3..4.0,
            "Rim all round" rim_base => 0.0..1.0,
            "Dark edge" dark_edge => 0.0..1.0,
            "Edge on sides" edge_sides => 0.0..1.0,
            "Light spill" light_spill => 0.0..1.0,
            "Inner glow" inner_glow => 0.0..1.0,
            "Inner shade" inner_shadow => 0.0..0.5,
        ],
    ),
    (
        "Shadow",
        fields![
            "Shadow" shadow => 0.0..0.6,
            "Size" shadow_radius => 2.0..60.0,
            "Offset" shadow_y => 0.0..30.0,
            "Color" shadow_tint => 0.0..1.0,
            "Hollow shadow" shadow_hollow => 0.0..1.0,
        ],
    ),
    ("Motion", fields!["Liquidity" liquidity => 0.0..1.0]),
];

/// The materials of the theme the studio edits: the name of the field in
/// [`Theme`], the name of the preset and the preset.
pub const MATERIALS: [(&str, &str, Material); 4] = [
    ("regular", "REGULAR", Material::REGULAR),
    ("clear", "CLEAR", Material::CLEAR),
    ("thick", "THICK", Material::THICK),
    ("lens", "LENS", Material::LENS),
];

/// What the studio exports: the theme, and which of its materials
/// `material()` returns.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub theme_material: usize,
    pub dark: bool,
    pub accent: Color,
    pub glass_tint: f32,
    pub reduce_transparency: bool,
    pub reduce_motion: bool,
    pub increase_contrast: bool,
    pub materials: [Material; 4],
}

impl Default for Settings {
    fn default() -> Self {
        let t = Theme::default();
        Self {
            theme_material: 0,
            dark: t.dark,
            accent: t.accent,
            glass_tint: t.glass_tint,
            reduce_transparency: t.reduce_transparency,
            reduce_motion: t.reduce_motion,
            increase_contrast: t.increase_contrast,
            materials: MATERIALS.map(|m| m.2),
        }
    }
}

impl Settings {
    /// Takes the settings of `theme`.
    pub fn from_theme(theme: &Theme, theme_material: usize) -> Self {
        Self {
            theme_material,
            dark: theme.dark,
            accent: theme.accent,
            glass_tint: theme.glass_tint,
            reduce_transparency: theme.reduce_transparency,
            reduce_motion: theme.reduce_motion,
            increase_contrast: theme.increase_contrast,
            materials: [theme.regular, theme.clear, theme.thick, theme.lens],
        }
    }

    /// Puts the settings into `theme`.
    pub fn apply(&self, theme: &mut Theme) {
        theme.dark = self.dark;
        theme.accent = self.accent;
        theme.glass_tint = self.glass_tint;
        theme.reduce_transparency = self.reduce_transparency;
        theme.reduce_motion = self.reduce_motion;
        theme.increase_contrast = self.increase_contrast;
        [theme.regular, theme.clear, theme.thick, theme.lens] = self.materials;
    }
}

fn color(c: Color) -> String {
    format!("Color::rgba({:?}, {:?}, {:?}, {:?})", c.r, c.g, c.b, c.a)
}

/// The fields of `m` that differ from `preset`, one `name: value,` line
/// each, indented by `indent`.
fn material_lines(m: &Material, preset: &Material, indent: &str) -> String {
    let mut out = String::new();
    let fields = || GROUPS.iter().flat_map(|g| g.1.iter());
    let mut pairs_done: Vec<&str> = Vec::new();
    for f in fields() {
        match f.name.split_once('.') {
            Some((pair, _)) => {
                if pairs_done.contains(&pair) {
                    continue;
                }
                pairs_done.push(pair);
                let both: Vec<&Field> =
                    fields().filter(|g| g.name.starts_with(pair) && g.name.contains('.')).collect();
                if both.iter().any(|g| (g.get)(m) != (g.get)(preset)) {
                    let (a, b) = ((both[0].get)(m), (both[1].get)(m));
                    out += &format!("{indent}{pair}: ({a:?}, {b:?}),\n");
                }
            }
            None => {
                if (f.get)(m) != (f.get)(preset) {
                    out += &format!("{indent}{}: {:?},\n", f.name, (f.get)(m));
                }
            }
        }
    }
    if m.tint != preset.tint {
        match m.tint {
            Some(c) => out += &format!("{indent}tint: Some({}),\n", color(c)),
            None => out += &format!("{indent}tint: None,\n"),
        }
    }
    out
}

/// A material as an expression: the preset with the changed fields.
fn material_expr(m: &Material, which: usize, indent: &str) -> String {
    let (_, preset_name, preset) = &MATERIALS[which];
    let lines = material_lines(m, preset, &format!("{indent}    "));
    if lines.is_empty() {
        format!("Material::{preset_name}")
    } else {
        format!("Material {{\n{lines}{indent}    ..Material::{preset_name}\n{indent}}}")
    }
}

/// The settings as the Rust source of `glass_theme.rs`.
pub fn to_rust(s: &Settings) -> String {
    let which = s.theme_material;
    let field = MATERIALS[which].0;
    let mut out = String::from(
        "//! Glass settings exported from the rust-glass Glass Studio.\n\nuse rust_glass::prelude::*;\n\n",
    );
    out += &format!("/// The `{field}` material of the theme.\npub fn material() -> Material {{\n");
    out += &format!("    {}\n}}\n\n", material_expr(&s.materials[which], which, "    "));
    out +=
        "/// The theme, with `material()` and every other change.\npub fn theme() -> Theme {\n    Theme {\n";
    let d = Settings::default();
    out += &format!("        {field}: material(),\n");
    for (i, (name, _, preset)) in MATERIALS.iter().enumerate() {
        if i != which && s.materials[i] != *preset {
            out += &format!("        {name}: {},\n", material_expr(&s.materials[i], i, "        "));
        }
    }
    if s.dark != d.dark {
        out += &format!("        dark: {},\n", s.dark);
    }
    if s.accent != d.accent {
        out += &format!("        accent: {},\n", color(s.accent));
    }
    if s.glass_tint != d.glass_tint {
        out += &format!("        glass_tint: {:?},\n", s.glass_tint);
    }
    for (name, on, default) in [
        ("reduce_transparency", s.reduce_transparency, d.reduce_transparency),
        ("reduce_motion", s.reduce_motion, d.reduce_motion),
        ("increase_contrast", s.increase_contrast, d.increase_contrast),
    ] {
        if on != default {
            out += &format!("        {name}: {on},\n");
        }
    }
    out += "        ..Theme::default()\n    }\n}\n";
    out
}

/// Reads the values of a file that [`to_rust`] wrote. Lines it does not
/// know are skipped, so a file edited by hand still loads what it can.
pub fn from_rust(source: &str) -> Result<Settings, String> {
    let mut s = Settings::default();
    // The material that `material()` returns, and its fields.
    let mut current: Option<usize> = None;
    let mut fields: Vec<(String, String)> = Vec::new();
    let mut in_material_fn = false;
    let mut found = false;
    let finish = |s: &mut Settings, which: usize, fields: &mut Vec<(String, String)>, base: usize| {
        let mut m = MATERIALS[base].2;
        for (name, value) in fields.drain(..) {
            set_material_field(&mut m, &name, &value);
        }
        s.materials[which] = m;
    };
    let mut target: Option<usize> = None;
    for line in source.lines().map(str::trim) {
        if line.starts_with("pub fn material()") {
            in_material_fn = true;
            found = true;
            continue;
        }
        if line.starts_with("pub fn theme()") {
            in_material_fn = false;
            continue;
        }
        // `Material::PRESET` on its own, or the end of `Material { .. }`.
        if let Some(preset) = line
            .trim_start_matches("..")
            .strip_prefix("Material::")
            .map(|p| p.trim_end_matches([',', ';']))
            .and_then(|p| MATERIALS.iter().position(|m| m.1 == p))
        {
            let which = if in_material_fn { preset } else { target.unwrap_or(preset) };
            if in_material_fn {
                current = Some(preset);
            }
            finish(&mut s, which, &mut fields, preset);
            target = None;
            continue;
        }
        let Some((name, value)) = line.split_once(':') else { continue };
        let (name, value) = (name.trim(), value.trim().trim_end_matches(','));
        if !in_material_fn && let Some(i) = MATERIALS.iter().position(|m| m.0 == name) {
            if value == "material()" {
                if let Some(c) = current {
                    s.theme_material = i;
                    s.materials[i] = s.materials[c];
                    if i != c {
                        s.materials[c] = MATERIALS[c].2;
                    }
                }
            } else if let Some(preset) = value.strip_prefix("Material::") {
                if let Some(p) = MATERIALS.iter().position(|m| m.1 == preset) {
                    s.materials[i] = MATERIALS[p].2;
                }
            } else {
                target = Some(i);
            }
            continue;
        }
        match name {
            "dark" => s.dark = value == "true",
            "reduce_transparency" => s.reduce_transparency = value == "true",
            "reduce_motion" => s.reduce_motion = value == "true",
            "increase_contrast" => s.increase_contrast = value == "true",
            "glass_tint" => s.glass_tint = number(value)?,
            "accent" => s.accent = parse_color(value).ok_or(format!("cannot read the accent {value}"))?,
            _ => fields.push((name.to_string(), value.to_string())),
        }
    }
    if !found {
        return Err("no `pub fn material()` in the file".into());
    }
    Ok(s)
}

fn number(v: &str) -> Result<f32, String> {
    v.trim().parse::<f32>().map_err(|_| format!("cannot read the number {v}"))
}

fn parse_color(v: &str) -> Option<Color> {
    let inner = v.trim().strip_prefix("Color::rgba(")?.strip_suffix(')')?;
    let n: Vec<f32> = inner.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (n.len() == 4).then(|| Color::rgba(n[0], n[1], n[2], n[3]))
}

fn set_material_field(m: &mut Material, name: &str, value: &str) {
    if name == "tint" {
        m.tint = value.strip_prefix("Some(").and_then(|c| parse_color(c.strip_suffix(')')?));
        return;
    }
    let fields = || GROUPS.iter().flat_map(|g| g.1.iter());
    if let Some(inner) = value.strip_prefix('(').and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').collect();
        for (i, part) in parts.iter().enumerate().take(2) {
            let path = format!("{name}.{i}");
            if let (Some(f), Ok(v)) = (fields().find(|f| f.name == path), number(part)) {
                (f.set)(m, v);
            }
        }
    } else if let (Some(f), Ok(v)) = (fields().find(|f| f.name == name), number(value)) {
        (f.set)(m, v);
    }
}

/// An exported file, compiled here so an export always builds. It stays
/// as the studio writes it.
#[cfg(test)]
#[rustfmt::skip]
#[path = "export_example.rs"]
mod example;

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings that `export_example.rs` was exported from.
    fn sample() -> Settings {
        let mut s = Settings { theme_material: 0, glass_tint: 0.6, dark: true, ..Settings::default() };
        s.materials[0].refraction = 22.5;
        s.materials[0].light_range = (0.5, 1.0);
        s.materials[0].tint = Some(Color::rgba(0.2, 0.4, 1.0, 0.3));
        s.materials[2].blur = 14.0;
        s.accent = Color::rgba(1.0, 0.5, 0.0, 1.0);
        s.reduce_motion = true;
        s
    }

    #[test]
    fn an_export_compiles_and_matches_the_example() {
        assert_eq!(to_rust(&sample()), include_str!("export_example.rs"));
        // The example builds, and gives the theme the studio showed.
        let theme = example::theme();
        assert_eq!(Settings::from_theme(&theme, 0), sample());
        assert_eq!(example::material(), sample().materials[0]);
    }

    #[test]
    fn an_export_loads_back() {
        for s in [sample(), Settings::default(), Settings { theme_material: 3, ..sample() }] {
            assert_eq!(from_rust(&to_rust(&s)).unwrap(), s);
        }
    }

    #[test]
    fn defaults_are_left_out() {
        let text = to_rust(&Settings::default());
        assert!(text.contains("    Material::REGULAR\n"), "{text}");
        assert!(text.contains("        regular: material(),\n        ..Theme::default()"), "{text}");
    }

    #[test]
    fn every_field_of_a_material_has_a_slider() {
        // A material with every number changed exports every one of them.
        let mut m = Material::REGULAR;
        for f in GROUPS.iter().flat_map(|g| g.1.iter()) {
            let v = (f.get)(&m) + 0.25;
            (f.set)(&mut m, v);
        }
        let lines = material_lines(&m, &Material::REGULAR, "");
        // The three pairs come out as one line each, and the tint is left.
        let numbers = GROUPS.iter().map(|g| g.1.len()).sum::<usize>() - 3;
        assert_eq!(lines.lines().count(), numbers);
        // Every field is named here, so a new one does not compile until it
        // has a slider above and a line in this list.
        let Material {
            refraction: _,
            depth: _,
            outer_refraction: _,
            outer_depth: _,
            pinch: _,
            pinch_width: _,
            sideways: _,
            dispersion: _,
            corner_dispersion: _,
            across_dispersion: _,
            blur: _,
            magnify: _,
            light_range: _,
            dark_range: _,
            range_slope: _,
            saturation: _,
            rim: _,
            rim_width: _,
            rim_base: _,
            dark_edge: _,
            edge_sides: _,
            light_spill: _,
            inner_glow: _,
            inner_shadow: _,
            shadow: _,
            shadow_radius: _,
            shadow_y: _,
            shadow_tint: _,
            shadow_hollow: _,
            tint: _,
            tint_follow: _,
            glass_tint_response: _,
            liquidity: _,
        } = m;
        // 33 fields: 29 numbers, three pairs and the tint.
        assert_eq!(numbers, 32);
    }
}
