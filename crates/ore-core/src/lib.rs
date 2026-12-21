//! The backend-neutral Rust GUI model used by OmarchyRustEverything.
//!
//! This crate describes widgets and actions. It does not create windows and
//! does not translate arbitrary Rust closures into QML source.

use chromista::{Color, Theme};

/// A declarative application description.
#[derive(Clone, Debug)]
pub struct Application {
    id: String,
    title: String,
    width: u32,
    height: u32,
    root: Node,
    theme: Option<Theme>,
}

impl Application {
    /// Create an application with a root widget tree.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        root: Node,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            width: 960,
            height: 640,
            root,
            theme: None,
        }
    }

    /// Set the preferred desktop window size.
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width.max(1);
        self.height = height.max(1);
        self
    }

    /// Attach a parsed Chromista theme to the application.
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Return the application identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Return the application title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Return the preferred window width.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Return the preferred window height.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Return the root widget tree.
    pub fn root(&self) -> &Node {
        &self.root
    }

    /// Return the optional Chromista theme.
    pub fn theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }
}

/// Supported first-pass widgets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Widget {
    Column,
    Row,
    Text,
    Button,
    TextField,
    Spacer,
}

/// A node in an ORE widget tree.
#[derive(Clone, Debug)]
pub struct Node {
    /// Widget kind rendered by a backend.
    pub widget: Widget,
    /// Optional QML-compatible identifier.
    pub id: Option<String>,
    /// Text content for Text and Button.
    pub text: Option<String>,
    /// Placeholder for TextField.
    pub placeholder: Option<String>,
    /// Child widgets for layout containers.
    pub children: Vec<Node>,
    /// Layout spacing in logical pixels.
    pub spacing: Option<f32>,
    /// Outer padding requested by the layout.
    pub padding: Option<f32>,
    /// Preferred widget width.
    pub width: Option<f32>,
    /// Preferred widget height.
    pub height: Option<f32>,
    /// Foreground color supplied by Chromista.
    pub foreground: Option<Color>,
    /// Background color supplied by Chromista.
    pub background: Option<Color>,
    /// Whether the control is enabled.
    pub enabled: Option<bool>,
    /// Stable host action identifier emitted by interactive widgets.
    pub action: Option<String>,
}

impl Node {
    fn new(widget: Widget) -> Self {
        Self {
            widget,
            id: None,
            text: None,
            placeholder: None,
            children: Vec::new(),
            spacing: None,
            padding: None,
            width: None,
            height: None,
            foreground: None,
            background: None,
            enabled: None,
            action: None,
        }
    }

    /// Create a vertical layout.
    pub fn column(children: impl IntoIterator<Item = Node>) -> Self {
        let mut node = Self::new(Widget::Column);
        node.children = children.into_iter().collect();
        node
    }

    /// Create a horizontal layout.
    pub fn row(children: impl IntoIterator<Item = Node>) -> Self {
        let mut node = Self::new(Widget::Row);
        node.children = children.into_iter().collect();
        node
    }

    /// Create a text label.
    pub fn text(value: impl Into<String>) -> Self {
        let mut node = Self::new(Widget::Text);
        node.text = Some(value.into());
        node
    }

    /// Create a button.
    pub fn button(label: impl Into<String>) -> Self {
        let mut node = Self::new(Widget::Button);
        node.text = Some(label.into());
        node
    }

    /// Create a text input.
    pub fn text_field() -> Self {
        Self::new(Widget::TextField)
    }

    /// Create a flexible spacer item.
    pub fn spacer() -> Self {
        Self::new(Widget::Spacer)
    }

    /// Assign an optional widget identifier.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set spacing between children in a Column or Row.
    pub fn spacing(mut self, spacing: f32) -> Self {
        if spacing.is_finite() && spacing >= 0.0 {
            self.spacing = Some(spacing);
        }
        self
    }

    /// Set layout padding in logical pixels.
    pub fn padding(mut self, padding: f32) -> Self {
        if padding.is_finite() && padding >= 0.0 {
            self.padding = Some(padding);
        }
        self
    }

    /// Set a preferred width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Set a preferred height in logical pixels.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height >= 0.0 {
            self.height = Some(height);
        }
        self
    }

    /// Set a foreground color.
    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    /// Set a background color for a host-supported container.
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Set whether an interactive control is enabled.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Set the action identifier emitted when a button is clicked.
    ///
    /// The identifier is data, not executable QML. A host runtime maps it to
    /// the corresponding Rust action.
    pub fn on_click(mut self, action_id: impl Into<String>) -> Self {
        self.action = Some(action_id.into());
        self
    }

    /// Set a text field placeholder.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = Some(value.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{Application, Node, Widget};

    #[test]
    fn builds_a_composable_widget_tree() {
        let app = Application::new(
            "dev.example.demo",
            "ORE demo",
            Node::column([
                Node::text("Hello"),
                Node::button("Continue").on_click("continue"),
            ])
            .spacing(12.0),
        )
        .size(800, 600);

        assert_eq!(app.id(), "dev.example.demo");
        assert_eq!(app.width(), 800);
        assert_eq!(app.height(), 600);
        assert_eq!(app.root().widget, Widget::Column);
        assert_eq!(app.root().children.len(), 2);
        assert_eq!(app.root().children[1].action.as_deref(), Some("continue"));
    }

    #[test]
    fn invalid_layout_numbers_are_ignored() {
        let node = Node::column([]).spacing(f32::NAN).padding(-1.0);
        assert_eq!(node.spacing, None);
        assert_eq!(node.padding, None);
    }
}
