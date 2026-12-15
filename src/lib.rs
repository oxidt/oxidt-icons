//! Original 20 × 20 icons that inherit the surrounding text color.
//!
//! Use [`svg`] for SVG bodies, enable `topcoat` for `IconData` constants
//! or enable `dioxus` for the `Icon` component.
//!
//! ```
//! assert_eq!(oxidt_icons::svg::get("table"), Some(oxidt_icons::svg::TABLE));
//! ```
#![forbid(unsafe_code)]

const HEADER: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 20 20">"#;
const FOOTER: &str = "</svg>\n";

// The SVG files are the only artwork source. Check the wrapper in tests.
const fn body(file: &'static str) -> &'static str {
    let (_, rest) = file.split_at(HEADER.len());
    rest.split_at(rest.len() - FOOTER.len()).0
}

macro_rules! icons {
    ($($id:ident $name:literal;)+) => {
        /// Inner SVG markup for a parent with `viewBox="0 0 20 20"`.
        pub mod svg {
            $(pub const $id: &str = super::body(include_str!(concat!("../icons/", $name, ".svg")));)+

            /// All kebab-case names paired with their SVG bodies.
            pub const ALL: &[(&str, &str)] = &[$(($name, $id)),+];

            /// Look up a trusted icon by name. Unknown names render nothing.
            pub fn get(name: &str) -> Option<&'static str> {
                match name {
                    $($name => Some($id),)+
                    _ => None,
                }
            }
        }

        $(
            #[cfg(feature = "topcoat")]
            pub const $id: topcoat_icon::IconData = topcoat_icon::IconData::unescaped_unchecked(
                topcoat_view::svg::ViewBox::new(0.0, 0.0, 20.0, 20.0),
                svg::$id,
            );
        )+
    };
}

include!("catalog.rs");

#[cfg(feature = "dioxus")]
use dioxus::prelude::*;

/// A decorative icon. Put the accessible label on the surrounding control.
/// Only bundled SVG paths are rendered.
#[cfg(feature = "dioxus")]
#[component]
pub fn Icon(
    name: String,
    #[props(default = 20)] size: u32,
    #[props(default)] class: String,
) -> Element {
    let Some(body) = svg::get(&name) else {
        return rsx! {};
    };
    rsx! {
        svg {
            class,
            width: "{size}",
            height: "{size}",
            view_box: "0 0 20 20",
            "aria-hidden": "true",
            dangerous_inner_html: body,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_matches_files() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons");
        let files = std::fs::read_dir(&dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|s| s == "svg")
            })
            .count();
        assert_eq!(files, svg::ALL.len());
        let mut names = std::collections::HashSet::new();
        for &(name, paths) in svg::ALL {
            assert!(names.insert(name));
            assert_eq!(svg::get(name), Some(paths));
            assert_eq!(
                std::fs::read_to_string(dir.join(format!("{name}.svg"))).unwrap(),
                format!("{HEADER}{paths}{FOOTER}")
            );
            assert!(paths.starts_with("<path ") && paths.contains("currentColor"));
        }
        assert!(svg::get("<script>").is_none());
    }
}
