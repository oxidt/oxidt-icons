# Oxidt Icons

113 original SVG icons for interfaces, on a 20 × 20 grid. Each icon inherits
the text color. The Rust crate has no dependencies by default.

![All 113 Oxidt icons](https://raw.githubusercontent.com/oxidt/oxidt-icons/v0.1.0/preview.svg)

[SVG files](https://github.com/oxidt/oxidt-icons/tree/v0.1.0/icons) ·
[Download ZIP](https://github.com/oxidt/oxidt-icons/releases/download/v0.1.0/oxidt-icons-0.1.0.zip) ·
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

## Contributing

Add the SVG under `icons/` using the existing wrapper and a final newline.
Register the name in `src/catalog.rs` and run `cargo test --all-features`.

## License

The code and artwork are available under the [MIT license](LICENSE).
Include the copyright and license notice when redistributing them.
