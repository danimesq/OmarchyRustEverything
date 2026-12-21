# OmarchyRustEverything (ORE) 🥇

ORE is a Rust GUI toolkit inspired by the architecture and user experience of
Omarchy's Omawrite application. Its goal is to let an application describe its
interface once in Rust and present that interface through different hosts.

The reference application is **C++17 + Qt 6 + Qt Quick/QML**. ORE is not a
Rust port of Omawrite and does not copy its source. It takes the useful
architectural lesson: keep application behavior separate from the declarative
presentation layer, and let the host render the interface.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `ore-core` | Rust GUI model, widgets, layout tree, application metadata and Chromista theme input |
| `ore-qml` | QML renderer for desktop windows and embeddable `Item` components |
| `ore-omarchy` | Omarchy plugin bundle exporter and schema-version-1 manifest generation |
| `ore-gtk-theme` | The GTK4/libadwaita theme bridge moved out of Chromista |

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

The generated QML exposes an `actionTriggered(string actionId)` signal.
The host is responsible for connecting those action identifiers to Rust
application logic. A complete process runtime / IPC bridge is a planned
milestone, not something this first implementation pretends to have completed.

## Omarchy plugin export

`ore-omarchy` can package an ORE application as a third-party Omarchy plugin.
It emits a QML `Item` entry point and a `manifest.json` using the documented
schema-version-1 fields. Bar widgets and panels are supported as separate
plugin kinds.

Third-party Omarchy plugins run inside the long-lived shell process and are
not sandboxed. ORE therefore treats exported QML as presentation code. Keep
sensitive or privileged work in a separately managed Rust process once the
runtime bridge is implemented.

## Build and tests

```sh
cargo fmt --all -- --check
cargo test --workspace
```

The GTK theme bridge needs GTK 4.14+ and libadwaita 1.5+ development libraries.
The QML renderer itself does not need Qt installed to generate QML; running
the resulting interface requires a Qt 6 / Qt Quick host.

## Current boundary

Implemented: a typed Rust widget tree, deterministic QML generation, theme
token export from Chromista into QML, Omarchy panel/bar-widget packaging, and
the extracted GTK live-theme adapter.

Not implemented yet: closure-to-QML translation, a Rust-to-QML process runtime,
IPC/action dispatch, full GTK widget rendering, automatic desktop packaging,
and feature-equivalent support for every Omarchy plugin surface. Rust closures
are never translated into QML source; the UI model carries stable action IDs
for a host runtime to dispatch.
