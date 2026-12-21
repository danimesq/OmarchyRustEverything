//! Example project demonstrating shared Rust components and named UI surfaces.

use ore_core::{Application, Node, UiProject};

/// Component functions are ordinary Rust and can be reused by every surface.
fn project_header() -> Node {
    Node::row([
        Node::image("applications-graphics-symbolic").height(36.0),
        Node::column([
            Node::text("One Rust codebase").css_class("hero-title"),
            Node::text("GTK app · QML app · multiple Omarchy plugins")
                .css_class("dim-label"),
        ])
        .spacing(4.0),
    ])
    .spacing(14.0)
}

fn shared_status(label: &str, detail: &str) -> Node {
    Node::card([
        Node::text(label).css_class("heading"),
        Node::text(detail).wrap(true),
    ])
    .padding(16.0)
    .spacing(8.0)
}

/// The build runner calls this function and selects named surfaces from the
/// returned project according to ore.toml.
pub fn ore_project() -> UiProject {
    let desktop = Application::new(
        "io.github.example.ore.multitarget",
        "ORE Multi-target Demo",
        Node::column([
            project_header(),
            Node::separator(),
            shared_status(
                "Shared application view",
                "This surface is rendered as a native GTK application or as a standalone QML app.",
            ),
            Node::button("Run shared action").on_click("run-shared-action"),
            Node::text_field()
                .placeholder("Send a message")
                .on_submit("submit-message"),
            Node::progress_bar(0.68),
        ])
        .spacing(18.0)
        .padding(24.0),
    )
    .size(760, 540);

    let clock = Application::new(
        "io.github.example.clock",
        "Example Clock",
        Node::row([
            Node::image("preferences-system-time-symbolic").height(18.0),
            Node::text("12:34").css_class("heading"),
        ])
        .spacing(6.0)
        .padding(4.0),
    )
    .size(112, 32);

    let status = Application::new(
        "io.github.example.status",
        "Example Status",
        Node::row([
            Node::image("emblem-ok-symbolic").height(18.0),
            Node::text("Ready"),
        ])
        .spacing(6.0)
        .padding(4.0),
    )
    .size(96, 32);

    UiProject::new("io.github.example.ore.multitarget", "ORE Multi-target")
        .surface("desktop", desktop)
        .and_then(|project| project.surface("clock", clock))
        .and_then(|project| project.surface("status", status))
        .expect("the example surface names are valid and unique")
}
