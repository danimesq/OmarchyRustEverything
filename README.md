# OmarchyRustEverything (ORE) 🥇

ORE is a Rust GUI toolkit inspired by the real implementation of
[Omarchy Media Writer](https://github.com/TheLinuxITGuy/omarchy-media-writer).

That project is written in **Rust, GTK4 and libadwaita**. Its UI is built
directly from Rust widgets, its styling is GTK CSS, and it follows Omarchy's
active `colors.toml` while running. ORE adopts those architectural ideas and
makes the same declarative Rust UI usable by native Rust applications and
generated QML targets.

## Architecture

| Crate | Responsibility |
| --- | --- |
| `ore-core` | Backend-neutral application model, widget tree, named surfaces and semantic UI events |
| `ore-gtk` | Primary native GTK4/libadwaita renderer |
| `ore-gtk-theme` | GTK CSS, libadwaita color mapping and live theme application |
| `ore-qml` | Additional Qt Quick/QML renderer |
| `ore-omarchy` | Omarchy plugin packaging |
| `ore-build` | Multi-output manifest, target selection and artifact generation |
| `ore-cli` | `ore build` command |

ORE consumes [Chromista](https://github.com/danimesq/Chromista). Chromista
discovers, parses, validates and watches colors and themes. ORE owns widgets,
layouts, application lifecycle, GUI styling and backend-specific behavior.

```text
One Rust package
  ├── ore_project() -> UiProject
  │     ├── desktop surface
  │     ├── clock surface
  │     └── status surface
  │
  └── ore.toml build matrix
        ├── native Rust binary
        ├── QML desktop application
        ├── Omarchy bar-widget plugin
        └── another Omarchy plugin
```

**GTK4/libadwaita is the primary native implementation**, following Media
Writer. The native target is a normal Cargo binary, so the binary can select
the ORE backend that suits its platform. QML is an additional generated
presentation target for Qt Quick hosts such as Omarchy/Quickshell.

## Shared declarative Rust UI

A project exports one function from its library:

```rust
use ore_core::{Application, Node, UiProject};

pub fn ore_project() -> UiProject {
    let desktop = Application::new(
        "io.github.example.app",
        "Example",
        Node::column([
            Node::text("Same Rust UI tree"),
            Node::button("Continue").on_click("continue"),
        ])
        .spacing(16.0)
        .padding(24.0),
    );

    let clock = Application::new(
        "io.github.example.clock",
        "Clock",
        Node::text("12:34"),
    );

    UiProject::new("io.github.example.app", "Example")
        .surface("desktop", desktop)
        .and_then(|project| project.surface("clock", clock))
        .expect("surface names are valid and unique")
}
```

Component functions are ordinary Rust functions. They can be called by
multiple surfaces, and surfaces can be built from the same shared component
subtrees. A native binary calls `ore_project()` and renders the selected
surface using an ORE native backend.

## Select application and plugin outputs

The build matrix is declared in `ore.toml`. Each output selects a named
surface and a target. A single project can declare one or more native
applications, QML desktop applications, reusable QML components and multiple
Omarchy bar-widget plugins.

Example from [`examples/multi-target/ore.toml`](examples/multi-target/ore.toml):

```toml
[project]
package = "ore-multi-target"

[[outputs]]
name = "desktop-native"
surface = "desktop"
kind = "rust-app"
binary = "desktop"

[[outputs]]
name = "desktop-qml"
surface = "desktop"
kind = "qml-app"

[[outputs]]
name = "clock-plugin"
surface = "clock"
kind = "omarchy-bar-widget"
id = "io.github.example.clock"
plugin_name = "Example Clock"
version = "0.1.0"
display_name = "Example Clock"
category = "Time"
default_section = "centerEnd"

[[outputs]]
name = "status-plugin"
surface = "status"
kind = "omarchy-bar-widget"
id = "io.github.example.status"
plugin_name = "Example Status"
version = "0.1.0"
display_name = "Example Status"
category = "Utilities"
default_section = "right"
allow_multiple = true
```

Build every declared output:

```sh
cargo run -p ore-cli -- build --manifest examples/multi-target/ore.toml
```

Build only the QML desktop app and one plugin:

```sh
cargo run -p ore-cli -- build \
  --manifest examples/multi-target/ore.toml \
  --only desktop-qml \
  --only clock-plugin
```

Select multiple outputs from the same shared Rust codebase:

```sh
cargo run -p ore-cli -- build \
  --manifest examples/multi-target/ore.toml \
  --only clock-plugin,status-plugin
```

The native target compiles the named Cargo binary. The QML targets generate a
reusable `OreView.qml` component. A standalone app adds an
`ApplicationWindow` host around that component. An Omarchy plugin adds its
`BarWidget` host and its own `manifest.json`. The generated plugin directory
contains both `BarWidget.qml` and `OreView.qml`.

The current Omarchy exporter targets **bar widgets**. Panel, overlay, menu and
service wrappers are not claimed as implemented yet.

## QML host compatibility

The output shared by QML targets is `OreView.qml`. It contains the actual UI
tree and emits stable action IDs. The standalone desktop output embeds it in a
Qt Quick `ApplicationWindow`; the Omarchy output embeds the same component in
the shell's `BarWidget` host.

The generated QML does not attempt to translate arbitrary Rust closures or
Rust source code. Rust logic remains in the application package. The QML
controls emit semantic action IDs; a managed host runtime/IPC bridge that
dispatches those IDs into a long-running Rust process remains future work.

For Omarchy bar widgets, the generated host binds the shared `OreView`
theme properties to the shell's live `qs.Commons.Color` singleton
(foreground, background, accent, urgent and muted). This lets the widget
follow theme changes while Quickshell is running. Standalone QML applications
instead receive the color tokens attached to their Rust `Application`
through Chromista.

## Theme behavior

When a native GTK application does not provide an explicit Chromista theme,
the GTK backend attempts to discover the active Omarchy palette from XDG state
and config locations. It maps source colors into libadwaita named colors,
applies the ORE component CSS, and follows changes while the window stays
open. Applications can also construct a Chromista theme programmatically or
provide one from another source.

## Build and tests

```sh
cargo fmt --all -- --check
cargo test --workspace
```

GTK builds need GTK 4.14+ and libadwaita 1.5+ development libraries. QML
generation itself does not require Qt installed; rendering generated QML
requires a compatible Qt Quick host.

The Git dependency on Chromista uses Git's SHA-256 object format. A recent
system Git client is needed for dependency fetching; the CI uses a local
Chromista checkout to avoid Cargo's current remote SHA-256 fetch limitation.

## Current scope

Implemented: shared Rust widget model and named surfaces; native GTK4/
libadwaita rendering; semantic button/text-entry events; Chromista theme
application; reusable QML component generation; standalone QML app wrapping;
Omarchy bar-widget packaging; a multi-output build manifest and output
selection.

Planned: richer libadwaita navigation/preferences/dialog widgets, additional
native Rust backends, reactive state/data bindings, a managed Rust runtime
with IPC for shell plugins, more Omarchy plugin kinds and desktop packaging.
