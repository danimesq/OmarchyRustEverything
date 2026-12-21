//! Optional Qt Quick/QML output backend for ORE.
//!
//! The primary reference implementation uses GTK4/libadwaita. This renderer
//! is an additional target for hosts such as Quickshell and Omarchy plugins.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use ore_core::{Application, Node, Widget};

/// Stateless QML renderer.
pub struct QmlRenderer;

impl QmlRenderer {
    /// Render an application as a standalone Qt Quick ApplicationWindow.
    pub fn render_window(application: &Application) -> String {
        let mut output = String::new();
        output.push_str("import QtQuick\nimport QtQuick.Controls\n\n");
        output.push_str("ApplicationWindow {\n");
        output.push_str("    id: oreRoot\n");
        let _ = writeln!(output, "    objectName: {}", qml_string(application.id()));
        output.push_str("    visible: true\n");
        let _ = writeln!(output, "    width: {}", application.width());
        let _ = writeln!(output, "    height: {}", application.height());
        let _ = writeln!(output, "    title: {}", qml_string(application.title()));
        output.push_str("    signal actionTriggered(string actionId)\n");
        write_theme_properties(&mut output, application, 1);
        if let Some(background) = theme_color(application, "background") {
            let _ = writeln!(output, "    color: {}", qml_string(background));
        }
        output.push('\n');
        output.push_str(&render_node(application.root(), 1, true, application));
        output.push_str("}\n");
        output
    }

    /// Render an embeddable QML Item for a non-Omarchy host.
    pub fn render_item(application: &Application) -> String {
        let mut output = String::new();
        output.push_str("import QtQuick\nimport QtQuick.Controls\n\n");
        output.push_str("Item {\n");
        output.push_str("    id: oreRoot\n");
        let _ = writeln!(output, "    objectName: {}", qml_string(application.id()));
        let _ = writeln!(output, "    width: {}", application.width());
        let _ = writeln!(output, "    height: {}", application.height());
        let _ = writeln!(output, "    implicitWidth: {}", application.width());
        let _ = writeln!(output, "    implicitHeight: {}", application.height());
        output.push_str("    signal actionTriggered(string actionId)\n");
        write_theme_properties(&mut output, application, 1);
        output.push('\n');
        output.push_str(&render_node(application.root(), 1, true, application));
        output.push_str("}\n");
        output
    }

    /// Render an Omarchy bar-widget entry point using the shell's BarWidget type.
    ///
    /// This is deliberately separate from render_item: Omarchy needs its host
    /// component and moduleName contract, not merely a generic Qt Quick Item.
    pub fn render_omarchy_bar_widget(
        application: &Application,
        plugin_id: &str,
    ) -> String {
        let mut output = String::new();
        output.push_str("import QtQuick\nimport QtQuick.Controls\nimport qs.Ui\n\n");
        output.push_str("BarWidget {\n");
        output.push_str("    id: oreRoot\n");
        let _ = writeln!(output, "    moduleName: {}", qml_string(plugin_id));
        output.push_str("    signal actionTriggered(string actionId)\n");
        output.push_str("    implicitWidth: oreContent.implicitWidth\n");
        output.push_str("    implicitHeight: oreContent.implicitHeight\n");
        write_theme_properties(&mut output, application, 1);
        output.push('\n');

        let padding = application.root().padding.unwrap_or(0.0);
        output.push_str("    Item {\n");
        output.push_str("        id: oreContent\n");
        let _ = writeln!(
            output,
            "        implicitWidth: oreLayout.implicitWidth + {}",
            number(padding * 2.0)
        );
        let _ = writeln!(
            output,
            "        implicitHeight: oreLayout.implicitHeight + {}",
            number(padding * 2.0)
        );
        output.push_str("        Column {\n");
        output.push_str("            id: oreLayout\n");
        let _ = writeln!(output, "            x: {}", number(padding));
        let _ = writeln!(output, "            y: {}", number(padding));
        output.push_str("            implicitWidth: childrenRect.width\n");
        output.push_str("            implicitHeight: childrenRect.height\n");
        output.push_str(&render_node(application.root(), 3, false, application));
        output.push_str("        }\n");
        output.push_str("    }\n");
        output.push_str("}\n");
        output
    }

    pub fn write_window(application: &Application, path: impl AsRef<Path>) -> io::Result<()> {
        std::fs::write(path, Self::render_window(application))
    }

    pub fn write_item(application: &Application, path: impl AsRef<Path>) -> io::Result<()> {
        std::fs::write(path, Self::render_item(application))
    }

    pub fn write_omarchy_bar_widget(
        application: &Application,
        plugin_id: &str,
        path: impl AsRef<Path>,
    ) -> io::Result<()> {
        std::fs::write(
            path,
            Self::render_omarchy_bar_widget(application, plugin_id),
        )
    }
}

fn write_theme_properties(output: &mut String, application: &Application, depth: usize) {
    let Some(theme) = application.theme() else {
        return;
    };

    let indent = "    ".repeat(depth);
    for (key, color) in theme.palette().iter() {
        let property = qml_theme_property(key);
        let _ = writeln!(
            output,
            "{indent}readonly property color {property}: {}",
            qml_string(color.as_css())
        );
    }
}

fn theme_color<'a>(application: &'a Application, key: &str) -> Option<&'a str> {
    application.theme()?.color_ref(key).map(|color| color.as_css())
}

fn qml_theme_property(key: &str) -> String {
    let mut result = String::from("oreColor");
    let mut uppercase = true;

    for character in key.chars() {
        if !character.is_ascii_alphanumeric() {
            uppercase = true;
            continue;
        }

        if uppercase {
            result.push(character.to_ascii_uppercase());
            uppercase = false;
        } else {
            result.push(character);
        }
    }

    if result == "oreColor" {
        result.push_str("Value");
    }
    result
}

fn render_node(
    node: &Node,
    depth: usize,
    is_root: bool,
    application: &Application,
) -> String {
    let indent = "    ".repeat(depth);
    let child_indent = "    ".repeat(depth + 1);
    let mut output = String::new();

    let component = match node.widget {
        Widget::Column => "Column",
        Widget::Row => "Row",
        Widget::Card => "Frame",
        Widget::Text => "Text",
        Widget::Button => "Button",
        Widget::TextField => "TextField",
        Widget::Image => "ToolButton",
        Widget::Separator => "Rectangle",
        Widget::ProgressBar => "ProgressBar",
        Widget::Spacer => "Item",
    };
    let _ = writeln!(output, "{indent}{component} {{");

    if let Some(id) = node.id.as_deref().filter(|id| valid_qml_identifier(id)) {
        let _ = writeln!(output, "{child_indent}objectName: {}", qml_string(id));
    }

    match node.widget {
        Widget::Column | Widget::Row => {
            if is_root {
                let _ = writeln!(output, "{child_indent}anchors.fill: parent");
                let padding = node.padding.unwrap_or(24.0);
                let _ = writeln!(output, "{child_indent}anchors.margins: {}", number(padding));
            }
            if let Some(spacing) = node.spacing {
                let _ = writeln!(output, "{child_indent}spacing: {}", number(spacing));
            }
            if let Some(width) = node.width {
                let _ = writeln!(output, "{child_indent}width: {}", number(width));
            }
            if let Some(height) = node.height {
                let _ = writeln!(output, "{child_indent}height: {}", number(height));
            }
            if let Some(background) = node.background.as_ref() {
                let _ = writeln!(
                    output,
                    "{child_indent}Rectangle {{ anchors.fill: parent; z: -1; color: {} }}",
                    qml_string(background.as_css())
                );
            }
            for child in &node.children {
                output.push_str(&render_node(child, depth + 1, false, application));
            }
        }
        Widget::Card => {
            if let Some(width) = node.width {
                let _ = writeln!(output, "{child_indent}width: {}", number(width));
            }
            if let Some(height) = node.height {
                let _ = writeln!(output, "{child_indent}height: {}", number(height));
            }
            let padding = node.padding.unwrap_or(16.0);
            let _ = writeln!(output, "{child_indent}padding: {}", number(padding));
            if let Some(background) = node.background.as_ref() {
                let _ = writeln!(
                    output,
                    "{child_indent}background: Rectangle {{ color: {} }}",
                    qml_string(background.as_css())
                );
            }
            output.push_str(&format!("{child_indent}Column {{\n"));
            let _ = writeln!(
                output,
                "{}spacing: {}",
                "    ".repeat(depth + 2),
                number(node.spacing.unwrap_or(12.0))
            );
            for child in &node.children {
                output.push_str(&render_node(child, depth + 2, false, application));
            }
            let _ = writeln!(output, "{child_indent}}}");
        }
        Widget::Text => {
            let _ = writeln!(
                output,
                "{child_indent}text: {}",
                qml_string(node.text.as_deref().unwrap_or_default())
            );
            if let Some(foreground) = node.foreground.as_ref() {
                let _ = writeln!(
                    output,
                    "{child_indent}color: {}",
                    qml_string(foreground.as_css())
                );
            } else if theme_color(application, "foreground").is_some() {
                let _ = writeln!(
                    output,
                    "{child_indent}color: oreRoot.{}",
                    qml_theme_property("foreground")
                );
            }
            if node.wrap.unwrap_or(true) {
                let _ = writeln!(output, "{child_indent}wrapMode: Text.WordWrap");
            }
            if let Some(width) = node.width {
                let _ = writeln!(output, "{child_indent}width: {}", number(width));
            }
        }
        Widget::Button => {
            let _ = writeln!(
                output,
                "{child_indent}text: {}",
                qml_string(node.text.as_deref().unwrap_or_default())
            );
            if let Some(enabled) = node.enabled {
                let _ = writeln!(output, "{child_indent}enabled: {enabled}");
            }
            if let Some(action) = node.action.as_deref() {
                let _ = writeln!(
                    output,
                    "{child_indent}onClicked: oreRoot.actionTriggered({})",
                    qml_string(action)
                );
            }
        }
        Widget::TextField => {
            if let Some(placeholder) = node.placeholder.as_deref() {
                let _ = writeln!(
                    output,
                    "{child_indent}placeholderText: {}",
                    qml_string(placeholder)
                );
            }
            if let Some(enabled) = node.enabled {
                let _ = writeln!(output, "{child_indent}enabled: {enabled}");
            }
            if let Some(action) = node.action.as_deref() {
                let _ = writeln!(
                    output,
                    "{child_indent}onAccepted: oreRoot.actionTriggered({})",
                    qml_string(action)
                );
            }
        }
        Widget::Image => {
            let _ = writeln!(
                output,
                "{child_indent}icon.name: {}",
                qml_string(node.icon_name.as_deref().unwrap_or("image-missing"))
            );
            output.push_str(&format!("{child_indent}enabled: false\n"));
            if let Some(height) = node.height {
                let _ = writeln!(output, "{child_indent}icon.height: {}", number(height));
                let _ = writeln!(output, "{child_indent}icon.width: {}", number(height));
            }
        }
        Widget::Separator => {
            output.push_str(&format!("{child_indent}height: 1\n"));
            let _ = writeln!(
                output,
                "{child_indent}width: {}",
                node.width.map(number).unwrap_or_else(|| "200".into())
            );
            let color = node
                .foreground
                .as_ref()
                .map(|color| color.as_css())
                .or_else(|| theme_color(application, "foreground"))
                .unwrap_or("#808080");
            let _ = writeln!(output, "{child_indent}color: {}", qml_string(color));
            output.push_str(&format!("{child_indent}opacity: 0.35\n"));
        }
        Widget::ProgressBar => {
            output.push_str(&format!("{child_indent}from: 0\n"));
            output.push_str(&format!("{child_indent}to: 1\n"));
            let _ = writeln!(
                output,
                "{child_indent}value: {}",
                node.fraction.unwrap_or(0.0).clamp(0.0, 1.0)
            );
        }
        Widget::Spacer => {
            let _ = writeln!(
                output,
                "{child_indent}implicitWidth: {}",
                number(node.width.unwrap_or(1.0))
            );
            let _ = writeln!(
                output,
                "{child_indent}implicitHeight: {}",
                number(node.height.unwrap_or(1.0))
            );
        }
    }

    let _ = writeln!(output, "{indent}}}");
    output
}

fn number(value: f32) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

fn valid_qml_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };

    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn qml_string(value: &str) -> String {
    let mut result = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character.is_control() => {
                let _ = write!(result, "\\u{:04x}", character as u32);
            }
            character => result.push(character),
        }
    }
    result.push('"');
    result
}

#[cfg(test)]
mod tests {
    use chromista::Theme;
    use ore_core::{Application, Node};

    use super::QmlRenderer;

    #[test]
    fn renders_a_window_and_escapes_user_text() {
        let app = Application::new(
            "dev.example.demo",
            "A \"quoted\" title",
            Node::column([
                Node::text("Hello\\world\nORE"),
                Node::button("Run").on_click("run-now"),
            ]),
        );

        let qml = QmlRenderer::render_window(&app);
        assert!(qml.contains("ApplicationWindow"));
        assert!(qml.contains("objectName: \"dev.example.demo\""));
        assert!(qml.contains("A \\\"quoted\\\" title"));
        assert!(qml.contains("Hello\\\\world\\nORE"));
        assert!(qml.contains("oreRoot.actionTriggered(\"run-now\")"));
    }

    #[test]
    fn emits_chromista_colors_as_qml_properties() {
        let theme = Theme::from_omarchy_toml(
            r##"mode = "dark"
accent = "#89b4fa"
background = "#1e1e2e"
foreground = "#cdd6f4"
"##,
        )
        .unwrap();

        let app = Application::new("dev.example.theme", "Theme", Node::text("Themed"))
            .with_theme(theme);
        let qml = QmlRenderer::render_window(&app);

        assert!(qml.contains("oreColorAccent: \"#89b4fa\""));
        assert!(qml.contains("oreColorForeground: \"#cdd6f4\""));
        assert!(qml.contains("color: \"#1e1e2e\""));
    }

    #[test]
    fn renders_embedded_hosts_and_native_bar_widget_root() {
        let app = Application::new("dev.example.widget", "Widget", Node::card([Node::text("Clock")]));
        let item = QmlRenderer::render_item(&app);
        assert!(item.starts_with("import QtQuick"));
        assert!(item.contains("Item {"));
        assert!(item.contains("Frame {"));

        let bar = QmlRenderer::render_omarchy_bar_widget(&app, "dev.example.widget");
        assert!(bar.contains("import qs.Ui"));
        assert!(bar.contains("BarWidget {"));
        assert!(bar.contains("moduleName: \"dev.example.widget\""));
    }
}
