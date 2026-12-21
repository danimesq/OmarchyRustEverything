use ore_core::{Application, Node};
use ore_qml::QmlRenderer;

fn main() -> std::io::Result<()> {
    let app = Application::new(
        "dev.example.ore.hello",
        "Hello from ORE",
        Node::column([
            Node::text("One Rust UI, multiple possible hosts"),
            Node::button("Continue").on_click("continue"),
            Node::text_field().placeholder("Write something..."),
        ])
        .spacing(16.0)
        .padding(24.0),
    )
    .size(760, 480);

    let output = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/hello.qml".to_owned());
    if let Some(parent) = std::path::Path::new(&output).parent() {
        std::fs::create_dir_all(parent)?;
    }

    QmlRenderer::write_window(&app, &output)?;
    println!("Generated {output}");
    Ok(())
}
