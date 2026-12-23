//! Reads the code the guide shows out of the source it was built from: the
//! examples, and the methods of the crate with their documentation. What is
//! on screen is what was compiled.

use std::collections::HashSet;
use std::ops::Range;

use syn::spanned::Spanned;
use syn::{Attribute, Expr, FnArg, ImplItem, Item, Lit, Meta, ReturnType, Signature, Type, Visibility};

/// A method or function of the crate, as its documentation describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Api {
    /// The name, such as `icon`.
    pub name: String,
    /// How to call it, such as `Button::new(label: &str)`.
    pub call: String,
    /// The type of the first argument, empty when there is none.
    pub argument: String,
    /// The first sentence of its documentation.
    pub meaning: String,
}

/// The public methods of a type.
#[derive(Default)]
pub struct Methods {
    /// Functions that create the type.
    pub create: Vec<Api>,
    /// Builder methods: they take the value and return it changed.
    pub options: Vec<Api>,
}

/// The lines of `file` that `span` covers, as a range of line indices.
fn lines(span: proc_macro2::Span) -> Range<usize> {
    span.start().line - 1..span.end().line
}

fn cut(file: &str, range: Range<usize>) -> String {
    let lines: Vec<&str> = file.lines().skip(range.start).take(range.len()).collect();
    lines.join("\n")
}

/// The source of one expression or type, without lifetimes, on one line.
fn text(file: &str, span: proc_macro2::Span) -> String {
    let (start, end) = (span.start(), span.end());
    let mut out = String::new();
    for (i, line) in file.lines().enumerate().take(end.line).skip(start.line - 1) {
        let from = if i + 1 == start.line { start.column } else { 0 };
        let to = if i + 1 == end.line { end.column } else { usize::MAX };
        let part: String = line.chars().skip(from).take(to - from).collect();
        out += part.trim();
    }
    out.replace("&'a ", "&").replace("<'a>", "").replace(" + 'a", "")
}

/// Every identifier in `tokens`.
fn identifiers(tokens: proc_macro2::TokenStream, into: &mut HashSet<String>) {
    for t in tokens {
        match t {
            proc_macro2::TokenTree::Ident(i) => {
                into.insert(i.to_string());
            }
            proc_macro2::TokenTree::Group(g) => identifiers(g.stream(), into),
            _ => {}
        }
    }
}

fn item_name(item: &Item) -> Option<String> {
    Some(match item {
        Item::Const(i) => i.ident.to_string(),
        Item::Enum(i) => i.ident.to_string(),
        Item::Fn(i) => i.sig.ident.to_string(),
        Item::Static(i) => i.ident.to_string(),
        Item::Struct(i) => i.ident.to_string(),
        Item::Type(i) => i.ident.to_string(),
        // An implementation belongs to its type.
        Item::Impl(i) => match i.self_ty.as_ref() {
            Type::Path(p) => p.path.segments.last()?.ident.to_string(),
            _ => return None,
        },
        _ => return None,
    })
}

/// The code of the example `function` in `file`: what it uses from the
/// crate, the function, and every type, constant and function of the file
/// that it needs.
pub fn snippet(file: &str, function: &str) -> Option<String> {
    let parsed = syn::parse_file(file).ok()?;
    let start = parsed.items.iter().position(|i| matches!(i, Item::Fn(f) if f.sig.ident == function))?;
    let mut wanted = HashSet::from([start]);
    let mut used = HashSet::new();
    identifiers(quote_tokens(&parsed.items[start]), &mut used);
    // Follow the names until nothing new turns up.
    loop {
        let more: Vec<usize> = (0..parsed.items.len())
            .filter(|i| !wanted.contains(i))
            .filter(|&i| item_name(&parsed.items[i]).is_some_and(|n| used.contains(&n)))
            .collect();
        if more.is_empty() {
            break;
        }
        for i in more {
            wanted.insert(i);
            identifiers(quote_tokens(&parsed.items[i]), &mut used);
        }
    }
    let mut out = Vec::new();
    for item in &parsed.items {
        if let Item::Use(u) = item {
            let mut names = HashSet::new();
            identifiers(quote_tokens(&u.tree), &mut names);
            let local = ["crate", "super", "self", "example_support"].iter().any(|n| names.contains(*n));
            if !local && (names.contains("prelude") || names.iter().any(|n| used.contains(n))) {
                out.push(cut(file, lines(item.span())));
            }
        }
    }
    let uses = out.join("\n");
    let mut parts = if uses.is_empty() { vec![] } else { vec![uses] };
    let mut order: Vec<usize> = wanted.into_iter().collect();
    order.sort_unstable();
    // Constants on neighboring lines stay together.
    let mut last_end = None;
    for i in order {
        let range = lines(parsed.items[i].span());
        let code = cut(file, range.clone());
        match parts.last_mut() {
            Some(last) if last_end == Some(range.start) => *last = format!("{last}\n{code}"),
            _ => parts.push(code),
        }
        last_end = Some(range.end);
    }
    Some(parts.join("\n\n") + "\n")
}

fn quote_tokens(item: &impl quote::ToTokens) -> proc_macro2::TokenStream {
    let mut tokens = proc_macro2::TokenStream::new();
    item.to_tokens(&mut tokens);
    tokens
}

/// The first sentence of a documentation comment, without its markup.
fn first_sentence(attributes: &[Attribute]) -> String {
    let mut doc = String::new();
    for a in attributes {
        let Meta::NameValue(m) = &a.meta else { continue };
        let Expr::Lit(value) = &m.value else { continue };
        let Lit::Str(line) = &value.lit else { continue };
        if !m.path.is_ident("doc") {
            continue;
        }
        let line = line.value();
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if !doc.is_empty() {
            doc.push(' ');
        }
        doc += line;
    }
    let doc = plain(&doc);
    match doc.find(". ") {
        Some(end) => doc[..=end].to_string(),
        None => doc,
    }
}

/// Text without links and code marks: ``[`Button`](x)`` becomes `Button`.
fn plain(markdown: &str) -> String {
    let mut out = String::new();
    let mut rest = markdown;
    while let Some(at) = rest.find('[') {
        out += &rest[..at];
        rest = &rest[at + 1..];
        let Some(end) = rest.find(']') else { break };
        out += &rest[..end];
        rest = &rest[end + 1..];
        if rest.starts_with('(')
            && let Some(end) = rest.find(')')
        {
            rest = &rest[end + 1..];
        }
    }
    out += rest;
    out.replace("Self::", "").replace('`', "")
}

fn arguments(file: &str, sig: &Signature) -> Vec<(String, String)> {
    sig.inputs
        .iter()
        .filter_map(|a| match a {
            FnArg::Typed(t) => Some((
                text(file, t.pat.span()).trim_start_matches("mut ").to_string(),
                text(file, t.ty.span()),
            )),
            FnArg::Receiver(_) => None,
        })
        .collect()
}

fn api(file: &str, on: &str, sig: &Signature, attributes: &[Attribute]) -> Api {
    let arguments = arguments(file, sig);
    let list: Vec<String> = arguments.iter().map(|(n, t)| format!("{n}: {t}")).collect();
    Api {
        name: sig.ident.to_string(),
        call: format!("{on}{}({})", sig.ident, list.join(", ")),
        argument: arguments.into_iter().next().map(|a| a.1).unwrap_or_default(),
        meaning: first_sentence(attributes),
    }
}

/// The name of a type without what comes after it, such as `Button`.
fn type_name(t: &Type) -> Option<String> {
    let Type::Path(p) = t else { return None };
    Some(p.path.segments.last()?.ident.to_string())
}

/// The public methods of `of` in the crate source `file`.
pub fn methods(file: &str, of: &str) -> Methods {
    let mut out = Methods::default();
    let Ok(parsed) = syn::parse_file(file) else { return out };
    for item in &parsed.items {
        let Item::Impl(block) = item else { continue };
        if block.trait_.is_some() || type_name(&block.self_ty).as_deref() != Some(of) {
            continue;
        }
        for item in &block.items {
            let ImplItem::Fn(f) = item else { continue };
            let returns = match &f.sig.output {
                ReturnType::Type(_, t) => type_name(t),
                ReturnType::Default => None,
            };
            let itself = returns.as_deref().is_some_and(|r| r == "Self" || r == of);
            if !matches!(f.vis, Visibility::Public(_)) || !itself {
                continue;
            }
            if f.sig.receiver().is_some() {
                out.options.push(api(file, ".", &f.sig, &f.attrs));
            } else {
                out.create.push(api(file, &format!("{of}::"), &f.sig, &f.attrs));
            }
        }
    }
    out
}

/// The public function `name` in the crate source `file`, or the method of
/// `Ui`, `Context` or `Response` of that name.
pub fn function(file: &str, name: &str) -> Option<Api> {
    let parsed = syn::parse_file(file).ok()?;
    parsed.items.iter().find_map(|item| match item {
        Item::Fn(f) if f.sig.ident == name => Some(api(file, "", &f.sig, &f.attrs)),
        Item::Impl(block) => {
            let on = match type_name(&block.self_ty)?.as_str() {
                "Ui" => "ui.",
                "Context" => "ctx.",
                "Response" => "response.",
                _ => return None,
            };
            block.items.iter().find_map(|i| match i {
                ImplItem::Fn(f) if f.sig.ident == name => Some(api(file, on, &f.sig, &f.attrs)),
                _ => None,
            })
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::scroll_offset;

use super::Entry;

pub fn entry() -> Entry {
    Entry::new()
}

const NAMES: [&str; 2] = ["a", "b"];
const OTHER: u8 = 1;

/// What is chosen.
#[derive(Default)]
struct Choice(usize);

fn show(ui: &mut Ui, state: &mut Choice) {
    label(ui, NAMES[state.0]);
}

fn label(ui: &mut Ui, text: &str) {
    ui.label(text);
}

fn unrelated() {}
"#;

    #[test]
    fn a_snippet_is_the_function_and_what_it_needs() {
        let code = snippet(FILE, "show").unwrap();
        assert!(code.starts_with("use rust_glass::prelude::*;\n\nconst NAMES"), "{code}");
        for wanted in ["/// What is chosen.\n#[derive(Default)]\nstruct Choice", "fn show(", "fn label("] {
            assert!(code.contains(wanted), "{code}");
        }
        for other in ["OTHER", "Entry", "unrelated", "scroll_offset"] {
            assert!(!code.contains(other), "{code}");
        }
        assert!(syn::parse_file(&code).is_ok());
        assert_eq!(snippet(FILE, "missing"), None);
    }

    #[test]
    fn methods_come_with_their_type_and_meaning() {
        let file = r#"
impl<'a> Knob<'a> {
    /// Creates a knob for [`Ui::add`](crate::Ui::add). It turns.
    pub fn new(label: &'a str, range: RangeInclusive<f32>) -> Self { todo!() }
    /// Sets the `size`
    /// in points. The default is 3.
    pub fn size(mut self, size: impl Into<Corner>) -> Self { self }
    fn hidden(mut self) -> Self { self }
    pub fn show(self, ui: &mut Ui) -> bool { true }
}
impl Ui<'_> {
    /// Adds a knob.
    pub fn knob(&mut self, label: &str) -> Response { todo!() }
}
"#;
        let m = methods(file, "Knob");
        assert_eq!(m.create.len(), 1);
        assert_eq!(m.create[0].call, "Knob::new(label: &str, range: RangeInclusive<f32>)");
        assert_eq!(m.create[0].meaning, "Creates a knob for Ui::add.");
        assert_eq!(m.options.len(), 1);
        let size = &m.options[0];
        assert_eq!((size.name.as_str(), size.argument.as_str()), ("size", "impl Into<Corner>"));
        assert_eq!(size.meaning, "Sets the size in points.");
        assert_eq!(function(file, "knob").unwrap().call, "ui.knob(label: &str)");
    }
}
