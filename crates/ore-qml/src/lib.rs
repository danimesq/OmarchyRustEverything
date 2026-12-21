//! Optional Qt Quick/QML backend for ORE.
//!
//! One generated OreView.qml is shared by standalone desktop applications and
//! Omarchy plugin entry points. Host wrappers own only their platform contract.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use ore_core::{Application, Node, Widget};

/// Stateless Qt Quick/QML renderer.
pub struct QmlRenderer;

impl QmlRenderer {
    /// Render the reusable visual component shared by all QML host targets.
    pub fn render_component(application: &Application) -> String {
        let padding = application.root().padding.unwrap_or(0.0);
        let mut output = String::new();
        output.push_str("import QtQuick\nimport QtQuick.Controls\n\n");
        output.push_str("Item {\n");
        output.push_str("    id: oreView\n");
        let _ = writeln!(output, "    objectName: {}", qml_string(application.id()));
        output.push_str("    signal actionTriggered(string actionId)\n");
        let _ = writeln!(output, "    property real contentPadding: {}", number(padding));
        let _ = writeln!(output, "    property real contentSpacing: {}", number(application.root().spacing.unwrap_or(0.0)));
        output.push_str("    implicitWidth: oreContent.implicitWidth\n");
        output.push_str("    implicitHeight: oreContent.implicitHeight\n");
        write_theme_properties(&mut output, application, 1);
        write_host_theme_properties(&mut output, application, 1);
        output.push('\n');
        output.push_str("    Column {\n");
        output.push_str("        id: oreContent\n");
        output.push_str("        x: oreView.contentPadding\n");
        output.push_str("        y: oreView.contentPadding\n");
        output.push_str("        width: Math.max(0, oreView.width - oreView.contentPadding * 2)\n");
        output.push_str("        height: Math.max(0, oreView.height - oreView.contentPadding * 2)\n");
        output.push_str("        spacing: oreView.contentSpacing\n");
        output.push_str("        implicitWidth: childrenRect.width + oreView.contentPadding * 2\n");
        output.push_str("        implicitHeight: childrenRect.height + oreView.contentPadding * 2\n");
        output.push_str(&render_node(application.root(), 2, true, application));
        output.push_str("    }\n");
        output.push_str("}\n");
        output
    }

    /// Render a normal desktop QML application host.
    ///
    /// The host window does not own UI content; it embeds the shared OreView.
    pub fn render_window(application: &Application) -> String {
        let mut output = String::new();
        output.push_str("import QtQuick\nimport QtQuick.Controls\nimport \".\"\n\n");
        output.push_str("ApplicationWindow {\n");
        output.push_str("    id: oreRoot\n");
        let _ = writeln!(output, "    objectName: {}", qml_string(application.id()));
        output.push_str("    visible: true\n");
        let _ = writeln!(output, "    width: {}", application.width());
        let _ = writeln!(output, "    height: {}", application.height());
        let _ = writeln!(output, "    title: {}", qml_string(application.title()));
        output.push_str("    signal actionTriggered(string actionId)\n");
        output.push_str("    OreView {\n");
        output.push_str("        id: oreContent\n");
        output.push_str("        anchors.fill: parent\n");
        output.push_str("        onActionTriggered: oreRoot.actionTriggered(actionId)\n");
        output.push_str("    }\n");
        output.push_str("    color: oreContent.themeBackground\n");
        // The desktop host's palette is exported by OreView from Chromista.
        output.push_str("    palette.window: oreContent.themeBackground\n");
        output.push_str("    palette.windowText: oreContent.themeForeground\n");
        output.push_str("}\n");
        output
    }

    /// Render a generic embeddable component host.
    pub fn render_item(_application: &Application) -> String {
        // The reusable component is already an Item and can be embedded as-is.
        "import QtQuick\nimport QtQuick.Controls\nimport \".\"\n\nOreView { }\n".to_owned()
    }

    /// Render an Omarchy bar-widget host that embeds the same OreView.
    pub fn render_omarchy_bar_widget(
        application: &Application,
        plugin_id: &str,
    ) -> String {
        let mut output = String::new();
        output.push_str("import QtQuick\nimport qs.Ui\nimport qs.Commons as Commons\nimport \".\"\n\n");
        output.push_str("BarWidget {\n");
        output.push_str("    id: oreRoot\n");
        let _ = writeln!(output, "    moduleName: {}", qml_string(plugin_id));
        output.push_str("    signal actionTriggered(string actionId)\n");
        output.push_str("    implicitWidth: oreView.implicitWidth\n");
        output.push_str("    implicitHeight: oreView.implicitHeight\n");
        output.push_str("    OreView {\n");
        output.push_str("        id: oreView\n");
        output.push_str("        width: implicitWidth\n");
        output.push_str("        height: implicitHeight\n");
        output.push_str("        themeForeground: oreRoot.bar ? oreRoot.bar.barForeground : Commons.Color.foreground\n");
        output.push_str("        themeBackground: Commons.Color.bar.background\n");
        output.push_str("        themeAccent: Commons.Color.accent\n");
        output.push_str("        themeUrgent: Commons.Color.urgent\n");
        output.push_str("        themeMuted: Commons.Color.muted\n");
        output.push_str("        themeFontFamily: Commons.Style.font.family\n");
        output.push_str("        themeFontSize: Commons.Style.font.body\n");
        output.push_str("        onActionTriggered: oreRoot.actionTriggered(actionId)\n");
        output.push_str("    }\n");
        output.push_str("}\n");
        let _ = application;
        output
    }

    pub fn write_component(application: &Application, path: impl AsRef<Path>) -> io::Result<()> {
        std::fs::write(path, Self::render_component(application))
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

/// Emit the semantic palette consumed by ORE controls.
///
/// A desktop QML app gets the parsed Chromista palette when one is attached.
/// An Omarchy wrapper can override these bindings with the shell's live Color
/// singleton, so bar widgets track theme changes while the shell is running.
fn write_host_theme_properties(
    output: &mut String,
    application: &Application,
    depth: usize,
) {
    let indent = "    ".repeat(depth);
    let foreground = theme_color(application, "foreground").unwrap_or("#242424");
    let background = theme_color(application, "background").unwrap_or("#f5f5f5");
    let accent = theme_color(application, "accent").unwrap_or("#3584e4");
    let urgent = theme_color(application, "red").unwrap_or("#c01c28");
    let muted = theme_color(application, "muted").unwrap_or("#777777");

    let properties = [
        ("themeForeground", foreground),
        ("themeBackground", background),
        ("themeAccent", accent),
        ("themeUrgent", urgent),
        ("themeMuted", muted),
    ];

    for (name, value) in properties {
        let _ = writeln!(
            output,
            "{indent}property color {name}: {}",
            qml_string(value)
        );
    }
    let _ = writeln!(
        output,
        "{indent}property string themeFontFamily: {}",
        qml_string("Sans Serif")
    );
    let _ = writeln!(output, "{indent}property real themeFontSize: 14");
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

    // QML Column and Row are Positioners, not Controls, so they do not
    // support a background property. Wrap layouts that need a visual surface
    // or nested padding in a Rectangle and keep the layout inside it.
    let wrap_layout = matches!(node.widget, Widget::Column | Widget::Row)
        && (node.background.is_some()
            || (!is_root && node.padding.is_some_and(|padding| padding > 0.0)));

    let component = if wrap_layout {
        "Rectangle"
    } else {
        match node.widget {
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
        }
    };
    let _ = writeln!(output, "{indent}{component} {{");

    if let Some(id) = node.id.as_deref().filter(|id| valid_qml_identifier(id)) {
        let _ = writeln!(output, "{child_indent}objectName: {}", qml_string(id));
    }

    match node.widget {
        Widget::Column | Widget::Row => {
            if wrap_layout {
                let padding = if is_root {
                    0.0
                } else {
                    node.padding.unwrap_or(0.0)
                };
                let background = node
                    .background
                    .as_ref()
                    .map(|color| color.as_css())
                    .unwrap_or("transparent");
                let _ = writeln!(
                    output,
                    "{child_indent}color: {}",
                    qml_string(background)
                );
                let _ = writeln!(
                    output,
                    "{child_indent}implicitWidth: childrenRect.width + {}",
                    number(padding * 2.0)
                );
                let _ = writeln!(
                    output,
                    "{child_indent}implicitHeight: childrenRect.height + {}",
                    number(padding * 2.0)
                );
                if let Some(width) = node.width {
                    let _ = writeln!(output, "{child_indent}width: {}", number(width));
                }
                if let Some(height) = node.height {
                    let _ = writeln!(output, "{child_indent}height: {}", number(height));
                }

                let layout = if node.widget == Widget::Column {
                    "Column"
                } else {
                    "Row"
                };
                let _ = writeln!(output, "{child_indent}{layout} {{");
                let layout_indent = "    ".repeat(depth + 2);
                let _ = writeln!(output, "{layout_indent}x: {}", number(padding));
                let _ = writeln!(output, "{layout_indent}y: {}", number(padding));
                if node.width.is_some() {
                    let _ = writeln!(
                        output,
                        "{layout_indent}width: Math.max(0, parent.width - {})",
                        number(padding * 2.0)
                    );
                }
                if node.height.is_some() {
                    let _ = writeln!(
                        output,
                        "{layout_indent}height: Math.max(0, parent.height - {})",
                        number(padding * 2.0)
                    );
                }
                if let Some(spacing) = node.spacing {
                    let _ = writeln!(
                        output,
                        "{layout_indent}spacing: {}",
                        number(spacing)
                    );
                }
                for child in &node.children {
                    output.push_str(&render_node(child, depth + 2, false, application));
                }
                let _ = writeln!(output, "{child_indent}}}");
            } else {
                if let Some(spacing) = node.spacing {
                    let _ = writeln!(output, "{child_indent}spacing: {}", number(spacing));
                }
                if let Some(width) = node.width {
                    let _ = writeln!(output, "{child_indent}width: {}", number(width));
                }
                if let Some(height) = node.height {
                    let _ = writeln!(output, "{child_indent}height: {}", number(height));
                }
                for child in &node.children {
                    output.push_str(&render_node(child, depth + 1, false, application));
                }
            }
        }
        Widget::Card => {
            let _ = writeln!(
                output,
                "{child_indent}padding: {}",
                number(node.padding.unwrap_or(16.0))
            );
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
            } else {
                output.push_str(&format!(
                    "{child_indent}color: oreView.themeForeground\\n"
                ));
            }
            let _ = writeln!(
                output,
                "{child_indent}font.family: oreView.themeFontFamily"
            );
            let _ = writeln!(
                output,
                "{child_indent}font.pixelSize: oreView.themeFontSize"
            );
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
            output.push_str(&format!(
                "{child_indent}palette.buttonText: oreView.themeForeground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.button: oreView.themeBackground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.highlight: oreView.themeAccent\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.highlightedText: oreView.themeBackground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}font.family: oreView.themeFontFamily\\n"
            ));
            output.push_str(&format!(
                "{child_indent}font.pixelSize: oreView.themeFontSize\\n"
            ));
            if let Some(action) = node.action.as_deref() {
                let _ = writeln!(
                    output,
                    "{child_indent}onClicked: oreView.actionTriggered({})",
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
            output.push_str(&format!(
                "{child_indent}palette.text: oreView.themeForeground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.placeholderText: oreView.themeMuted\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.base: oreView.themeBackground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.highlight: oreView.themeAccent\\n"
            ));
            output.push_str(&format!(
                "{child_indent}palette.highlightedText: oreView.themeBackground\\n"
            ));
            output.push_str(&format!(
                "{child_indent}font.family: oreView.themeFontFamily\\n"
            ));
            output.push_str(&format!(
                "{child_indent}font.pixelSize: oreView.themeFontSize\\n"
            ));
            if let Some(action) = node.action.as_deref() {
                let _ = writeln!(
                    output,
                    "{child_indent}onAccepted: oreView.actionTriggered({})",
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

    fn sample() -> Application {
        Application::new(
            "dev.example.demo",
            "Hello",
            Node::column([
                Node::text("Shared content"),
                Node::button("Continue").on_click("continue"),
            ])
            .spacing(12.0),
        )
        .size(760, 480)
    }

    #[test]
    fn desktop_window_embeds_the_common_qml_component() {
        let qml = QmlRenderer::render_window(&sample());
        assert!(qml.contains("ApplicationWindow {"));
        assert!(qml.contains("import \".\""));
        assert!(qml.contains("OreView {"));
        assert!(qml.contains("onActionTriggered: oreRoot.actionTriggered(actionId)"));
    }

    #[test]
    fn omarchy_plugin_embeds_the_same_component() {
        let qml = QmlRenderer::render_omarchy_bar_widget(&sample(), "io.github.example.clock");
        assert!(qml.contains("import qs.Ui"));
        assert!(qml.contains("import qs.Commons as Commons"));
        assert!(qml.contains("themeForeground: oreRoot.bar ? oreRoot.bar.barForeground : Commons.Color.foreground"));
        assert!(qml.contains("themeFontFamily: Commons.Style.font.family"));
        assert!(qml.contains("themeFontSize: Commons.Style.font.body"));
        assert!(qml.contains("BarWidget {"));
        assert!(qml.contains("import \".\""));
        assert!(qml.contains("moduleName: \"io.github.example.clock\""));
        assert!(qml.contains("OreView {"));
    }

    #[test]
    fn shared_component_contains_widgets_and_semantic_actions() {
        let qml = QmlRenderer::render_component(&sample());
        assert!(qml.starts_with("import QtQuick"));
        assert!(qml.contains("Column {"));
        assert!(qml.contains("onClicked: oreView.actionTriggered(\"continue\")"));
        assert!(qml.contains("implicitWidth: oreContent.implicitWidth"));
    }

    #[test]
    fn renders_layout_backgrounds_with_a_rectangle_host() {
        let app = Application::new(
            "dev.example.surface",
            "Surface",
            Node::column([
                Node::text("Surface content"),
                Node::row([Node::text("Nested row")])
                    .padding(8.0)
                    .background(chromista::Color::parse("#223344").unwrap()),
            ])
            .background(chromista::Color::parse("#101820").unwrap()),
        );
        let qml = QmlRenderer::render_component(&app);

        assert!(qml.contains("Rectangle {"));
        assert!(qml.contains("color: \"#101820\""));
        assert!(qml.contains("color: \"#223344\""));
        assert!(!qml.contains("background: Rectangle"));
    }

    #[test]
    fn shared_component_exports_chromista_colors() {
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
        let qml = QmlRenderer::render_component(&app);

        assert!(qml.contains("oreColorAccent: \"#89b4fa\""));
        assert!(qml.contains("oreColorForeground: \"#cdd6f4\""));
        assert!(qml.contains("property color themeForeground: \"#cdd6f4\""));
        assert!(qml.contains("property color themeBackground: \"#1e1e2e\""));
    }
}
