# OmarchyRustEverything (ORE) 🥇

ORE is a Rust GUI toolkit inspired by the architecture and user experience of
Omarchy's Omawrite application. Its goal is to let an application describe its
interface once in Rust and present that interface through different hosts.

The public `omacom/omawrite` reference application is **C++17 + Qt 6 + Qt
Quick/QML**. ORE is not a Rust port of Omawrite and does not copy its source.
It takes the useful architectural lesson: keep application behavior separate
from the declarative presentation layer, and let the host render the interface.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `ore-core` | Rust GUI model, widgets, layout tree, application metadata and Chromista theme input |
| `ore-qml` | QML renderer for desktop windows, embeddable Items and Omarchy bar widgets |
| `ore-omarchy` | Omarchy bar-widget packaging and schema-version-1 manifest generation |
| `ore-gtk-theme` | Optional GTK4/libadwaita theme bridge |

ORE depends on [Chromista](https://github.com/danimesq/Chromista) in one
direction. Chromista owns color parsing, palettes, theme sources and watching;
ORE owns widgets, GUI presentation and host integration.

## Rust interface example

```rust
use ore_core::{Application, Node};
use ore_qml::QmlRenderer;

fn main() -> std::io::Result<()> {
    let app = Application::new(
        "dev.example.hello",
        "Hello from ORE",
        Node::column([
            Node::text("One Rust UI, several possible hosts"),
            Node::button("Continue").on_click("continue"),
            Node::text_field().placeholder("Type something..."),
        ])
        .spacing(16.0)
        .padding(24.0),
    );

    let qml = QmlRenderer::render_window(&app);
    std::fs::write("target/hello.qml", qml)
}
```

Run the example with:

```sh
cargo run -p ore-qml --example hello
```

## Omarchy bar-widget export

The Omarchy exporter currently targets a real `BarWidget` QML root, not a
generic Qt `Item`. It writes `BarWidget.qml` and a schema-version-1
`manifest.json` with matching entry points:

```rust
use ore_core::{Application, Node};
use ore_omarchy::{BarSection, BarWidgetOptions, PluginMetadata, export_plugin};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Application::new(
        "io.github.example.status",
        "Status",
        Node::text("All systems ready"),
    );

    let metadata = PluginMetadata::new(
        "io.github.example.status",
        "Example Status",
        "0.1.0",
    )
    .author("Example Author")
    .description("A tiny ORE-powered bar widget")
    .license("MIT");

    let options = BarWidgetOptions::new("Example Status", "Utilities")
        .default_section(BarSection::CenterEnd);

    export_plugin(&app, &metadata, &options, Path::new("./dist/status"))?;
    Ok(())
}
```

The generated folder can be checked with `omarchy plugin validate` and
`qmllint -I "$OMARCHY_PATH/shell" BarWidget.qml` on an installed Omarchy
system. Runtime-specific APIs and styling still need to be checked against the
installed Omarchy version.

## Build and tests

```sh
cargo fmt --all -- --check
cargo test
```

The default workspace members are the backend-neutral toolkit, QML renderer
and Omarchy exporter. The optional GTK adapter can be built explicitly with
`cargo test -p ore-gtk-theme`; it needs GTK 4.14+ and libadwaita 1.5+
development libraries.

The QML renderer does not need Qt installed to generate QML. Running the
resulting interface requires a Qt 6 / Qt Quick host.

## Current boundary

Implemented: a typed Rust widget tree, deterministic QML generation, Chromista
color export into QML, Omarchy bar-widget packaging, and an extracted GTK
live-theme adapter.

Not implemented yet: closure-to-QML translation, a Rust-to-QML process
runtime, IPC/action dispatch, full GTK widget rendering, panel/overlay/menu
host wrappers, automatic desktop packaging, and feature-equivalent support
for every Omarchy plugin surface. Rust closures are never translated into
QML source; the UI model carries stable action IDs for a host runtime to
dispatch.
