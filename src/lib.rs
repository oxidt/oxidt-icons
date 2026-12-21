//! Original 20 × 20 icons that inherit the surrounding text color.
//!
//! Use [`svg`] for SVG bodies, enable `topcoat` for `IconData` constants
//! or enable `dioxus` for the `Icon` component. `motion` adds hover animations.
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

/// Styles for the classes from [`motion()`]. Add them to the page once.
#[cfg(feature = "motion")]
pub const MOTION_CSS: &str = include_str!("motion.css");

/// CSS classes that animate an icon while its control is hovered or focused.
/// Icons that look better still return `None`.
#[cfg(feature = "motion")]
pub fn motion(name: &str) -> Option<&'static str> {
    Some(match name {
        "bell" | "alarm-clock" => "oxi oxi-ring",
        "refresh" | "compass" => "oxi oxi-spin",
        "add" | "close" => "oxi oxi-turn",
        "arrow-right" | "right" | "log-in" | "log-out" | "skip-forward" => "oxi oxi-nudge",
        "arrow-left" | "left" | "reply" | "restore" => "oxi oxi-nudge oxi-left",
        "arrow-up" | "up" | "upload" | "thumbs-up" => "oxi oxi-nudge oxi-up",
        "arrow-down" | "down" | "download" | "thumbs-down" => "oxi oxi-nudge oxi-down",
        "send" | "rocket" | "open" => "oxi oxi-nudge oxi-up-right",
        "heart" | "star" | "star-filled" => "oxi oxi-beat",
        "check" | "circle-check" | "badge-check" | "trending-up" | "trending-down" | "activity"
        | "heart-pulse" => "oxi oxi-draw",
        "trash" | "edit" | "brush" | "eraser" | "wrench" | "key" | "hand" | "gift" => {
            "oxi oxi-wiggle"
        }
        "show" => "oxi oxi-blink",
        "sparkles" | "bolt" | "lightbulb" => "oxi oxi-twinkle",
        "loader" => "oxi oxi-loop",
        _ => return None,
    })
}

#[cfg(feature = "dioxus")]
use dioxus::prelude::*;

#[cfg(feature = "dioxus")]
#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    #[props(into)]
    name: String,
    #[props(default = 20)]
    size: u32,
    #[props(default, into)]
    class: String,
    /// Animate on hover and focus. Needs [`MOTION_CSS`] on the page.
    #[cfg(feature = "motion")]
    #[props(default)]
    animated: bool,
}

/// A decorative icon. Put the accessible label on the surrounding control.
/// Only bundled SVG paths are rendered.
#[cfg(feature = "dioxus")]
#[allow(non_snake_case)]
pub fn Icon(props: IconProps) -> Element {
    let Some(body) = svg::get(&props.name) else {
        return rsx! {};
    };
    let size = props.size;
    let class = props.class;
    #[cfg(feature = "motion")]
    let class = match motion(&props.name) {
        Some(motion) if props.animated => format!("{motion} {class}"),
        _ => class,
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

    #[cfg(feature = "motion")]
    #[test]
    fn motion_classes_are_styled() {
        for &(name, paths) in svg::ALL {
            let Some(classes) = motion(name) else {
                continue;
            };
            for class in classes.split(' ') {
                assert!(MOTION_CSS.contains(&format!(".{class} ")), "{class}");
            }
            // Drawing scales its dashes by the path length.
            assert_eq!(
                classes.contains("oxi-draw"),
                paths.contains("pathLength"),
                "{name}"
            );
        }
        // Names that `motion` lists must exist.
        let count = svg::ALL.iter().filter(|(n, _)| motion(n).is_some()).count();
        assert_eq!(count, 49);
    }
}
