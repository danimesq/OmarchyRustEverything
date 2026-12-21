# OmarchyRustEverything (ORE) 🥇

ORE is a Rust GUI toolkit inspired by the real implementation of
[Omarchy Media Writer](https://github.com/TheLinuxITGuy/omarchy-media-writer).

That project is written in **Rust, GTK4 and libadwaita**. Its UI is built
directly from Rust widgets, its styling is GTK CSS, and it follows Omarchy's
active `colors.toml` while running. ORE adopts those architectural ideas and
turns them into a reusable toolkit with more than one presentation target.

## Architecture

| Crate | Responsibility |
| --- | --- |
| `ore-core` | Backend-neutral application model, widget tree and semantic UI events |
| `ore-gtk` | Primary native GTK4/libadwaita renderer |
| `ore-gtk-theme` | GTK CSS, libadwaita color mapping and live theme application |
| `ore-qml` | Additional Qt Quick/QML renderer for QML-capable hosts |
| `ore-omarchy` | Omarchy plugin packaging for supported QML plugin surfaces |

ORE consumes [Chromista](https://github.com/danimesq/Chromista). Chromista
discovers, parses, validates and watches color themes. ORE owns widgets,
layouts, application lifecycle, GUI styling and backend-specific behavior.

```text
Rust application
      │
      ▼
   ore-core
      │
      ├── ore-gtk ─────── GTK4 / libadwaita desktop application
      │       └── ore-gtk-theme ── Chromista palette → GTK named colors + CSS
      │
      └── ore-qml ─────── Qt Quick / QML presentation
              └── ore-omarchy ─── Omarchy plugin package
```

**GTK4/libadwaita is the primary implementation path.** QML is an additional
backend for hosts such as Quickshell. The reference Media Writer application
does not use QML.

## Rust GUI example

The complete runnable example is in
[`crates/ore-gtk/examples/hello.rs`](crates/ore-gtk/examples/hello.rs).

```rust
use std::{cell::RefCell, rc::Rc};

use adw::prelude::*;
use gtk::glib;
use gtk4 as gtk;
use ore_core::{Application, Node, UiEvent};
use ore_gtk::GtkRenderer;

fn main() {
    let app = adw::Application::builder()
        .application_id("dev.example.ore.hello")
        .build();

    // Keep the rendered window alive so its theme watcher remains active.
    let windows = Rc::new(RefCell::new(Vec::new()));
    let windows_for_activate = Rc::clone(&windows);

    app.connect_activate(move |app| {
        let definition = Application::new(
            "dev.example.ore.hello",
            "Hello from ORE",
            Node::column([
                Node::text("Hello from Rust").css_class("hero-title"),
                Node::text("The active Omarchy theme is applied automatically."),
                Node::button("Continue").on_click("continue"),
            ])
            .spacing(16.0)
            .padding(24.0),
        );

        let rendered = GtkRenderer::build_window(app, &definition)
            .expect("could not build ORE window");
        let events = rendered.events();
        rendered.present();
        windows_for_activate.borrow_mut().push(rendered);

        glib::spawn_future_local(async move {
            while let Ok(event) = events.recv().await {
                match event {
                    UiEvent::ActionTriggered { action_id } => {
                        println!("action: {action_id}");
                    }
                    UiEvent::TextSubmitted { action_id, text } => {
                        println!("{action_id}: {text}");
                    }
                }
            }
        });
    });

    app.run();
}
```

Run the native GTK example:

```sh
cargo run -p ore-gtk --example hello
```

## Theme behavior

When an application does not provide an explicit Chromista theme, the GTK
backend attempts to discover the active Omarchy palette from the XDG state and
config locations. It maps the source palette into libadwaita named colors,
applies the base ORE component CSS, and polls for changes every two seconds.
Switching themes updates the running window without restarting it.

An application may instead attach a parsed theme explicitly:

```rust
let theme = chromista::OmarchyProvider::discover()
    .expect("Omarchy theme not found")
    .load()?;

let definition = Application::new("dev.example.app", "Example", root)
    .with_theme(theme);
```

## Additional QML target

The QML backend consumes the same `ore-core` widget tree. It can generate a
standalone `ApplicationWindow`, an embeddable `Item`, or the QML entry point
used by the Omarchy bar-widget exporter:

```sh
cargo run -p ore-qml --example hello
```

The QML target is not a translation of arbitrary Rust source or closures.
Controls emit stable action IDs; a host runtime must dispatch those IDs to
application logic. A complete cross-process Rust/QML runtime and IPC transport
remain future work.

## Cargo and Git SHA-256

ORE consumes Chromista from Git. Both repositories use Git's SHA-256 object
format, so the system Git client is required for Cargo Git dependencies. The
repository config enables Cargo's Git CLI backend. On development machines,
set the default format before Cargo initializes a fresh dependency clone:

```sh
git config --global init.defaultObjectFormat sha256
```

## Build and tests

The default workspace builds the core, GTK theme adapter, native GTK backend,
QML renderer and Omarchy packaging crate.

```sh
cargo fmt --all -- --check
cargo test --workspace
```

GTK builds need GTK 4.14+ and libadwaita 1.5+ development libraries. QML
generation itself does not require Qt installed; rendering generated QML
requires a compatible Qt Quick host.

## Current scope

Implemented: shared Rust widget model; Column, Row, Card, Text, Button,
TextField, Image, Separator, ProgressBar and Spacer primitives; native GTK
rendering; semantic button/text-entry events; Chromista theme application;
QML generation; Omarchy bar-widget packaging; GTK/QML color projection.

Planned: richer libadwaita navigation/preferences/dialog widgets, full GTK/QML
feature parity, data bindings and reactive state, a managed Rust runtime with
IPC for shell plugins, desktop packaging, and additional presentation targets.
