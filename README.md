# Oxidt Icons

238 original SVG icons for interfaces, on a 20 × 20 grid. Each icon inherits
the text color. The Rust crate has no dependencies by default.

![All 238 Oxidt icons](https://raw.githubusercontent.com/oxidt/oxidt-icons/v0.1.5/preview.svg)

[SVG files](https://github.com/oxidt/oxidt-icons/tree/v0.1.5/icons) ·
[Download ZIP](https://github.com/oxidt/oxidt-icons/releases/download/v0.1.5/oxidt-icons-0.1.5.zip) ·
[Rust API](https://docs.rs/oxidt-icons)

## Rust

```toml
[dependencies]
oxidt-icons = "0.1"
```

```rust
use oxidt_icons::svg;

let body = svg::DATABASE;
assert_eq!(svg::get("database"), Some(body));
let markup = format!(r#"<svg viewBox="0 0 20 20" aria-hidden="true">{body}</svg>"#);
```

Use `svg::ALL` to iterate over names and SVG bodies. Names use kebab case,
so `svg::ARROW_RIGHT` corresponds to `arrow-right.svg`. Unknown names return
`None`. Only bundled artwork reaches the renderer.

## Topcoat

```toml
oxidt-icons = { version = "0.1", features = ["topcoat"] }
```

With Topcoat 0.12 and its `icon` feature, use the constants in a view.

```rust,ignore
icon(data: oxidt_icons::DATABASE)
```

## Dioxus

```toml
oxidt-icons = { version = "0.1", features = ["dioxus"] }
```

```rust,ignore
use dioxus::prelude::*;
use oxidt_icons::Icon;

#[component]
fn AddButton() -> Element {
    rsx! { button { Icon { name: "add", size: 16 } "Add" } }
}
```

Icons are decorative. Give icon-only buttons an accessible label.
For inline SVGs outside Rust, copy the file contents into the page to inherit
the surrounding color.

## Motion

49 icons can move when their button or link is hovered or focused: the bell
rings, the check draws itself, arrows nudge. It is off by default, needs no
JavaScript and respects the "reduce motion" system setting. Only `loader`
moves all the time.

```toml
oxidt-icons = { version = "0.1", features = ["dioxus", "motion"] }
```

Add `oxidt_icons::MOTION_CSS` to the page once. In Dioxus, set `animated`:

```rust,ignore
document::Style { {oxidt_icons::MOTION_CSS} }
button { Icon { name: "bell", animated: true } }
```

Elsewhere, put the classes from `oxidt_icons::motion("bell")` on the `<svg>`.
It returns `None` for icons without a motion.

## Contributing

Add the SVG under `icons/` using the existing wrapper and a final newline.
Register the name in `src/catalog.rs` and run `cargo test --all-features`.

## License

The code and artwork are available under the [MIT license](LICENSE).
Include the copyright and license notice when redistributing them.
