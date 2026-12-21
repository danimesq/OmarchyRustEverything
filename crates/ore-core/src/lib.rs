//! The backend-neutral Rust GUI model used by OmarchyRustEverything.
//!
//! This crate describes UI structure and semantic actions. It deliberately
//! avoids depending on GTK, libadwaita, Qt, or any window-system API.

use std::collections::BTreeMap;

use chromista::{Color, Theme};

/// A declarative application description shared by ORE presentation backends.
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
    pub fn new(id: impl Into<String>, title: impl Into<String>, root: Node) -> Self {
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

    /// Attach an already parsed Chromista theme.
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn id(&self) -> &str { &self.id }
    pub fn title(&self) -> &str { &self.title }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn root(&self) -> &Node { &self.root }
    pub fn theme(&self) -> Option<&Theme> { self.theme.as_ref() }
}

/// A named collection of UI surfaces compiled from one Rust codebase.
///
/// A surface is a reusable application/component root. The same surface can
/// feed a native GTK binary, a standalone QML application, or one or more
/// Omarchy plugin packages. Different surfaces can share ordinary Rust
/// component functions and cloned widget subtrees.
#[derive(Clone, Debug)]
pub struct UiProject {
    id: String,
    name: String,
    surfaces: BTreeMap<String, Application>,
}

impl UiProject {
    /// Create a project that can expose several independently built surfaces.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            surfaces: BTreeMap::new(),
        }
    }

    /// Add a named surface. Names are stable build-manifest identifiers.
    pub fn add_surface(
        &mut self,
        name: impl Into<String>,
        application: Application,
    ) -> Result<(), ProjectError> {
        let name = name.into();
        if !valid_surface_name(&name) {
            return Err(ProjectError::InvalidSurfaceName(name));
        }
        if self.surfaces.contains_key(&name) {
            return Err(ProjectError::DuplicateSurface(name));
        }
        self.surfaces.insert(name, application);
        Ok(())
    }

    /// Builder form of add_surface.
    pub fn surface(
        mut self,
        name: impl Into<String>,
        application: Application,
    ) -> Result<Self, ProjectError> {
        self.add_surface(name, application)?;
        Ok(self)
    }

    /// Project identifier, commonly a reverse-DNS application ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Human-readable project name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Find a surface by its manifest-facing name.
    pub fn get(&self, name: &str) -> Option<&Application> {
        self.surfaces.get(name)
    }

    /// Iterate surfaces in deterministic name order.
    pub fn surfaces(&self) -> impl Iterator<Item = (&str, &Application)> {
        self.surfaces
            .iter()
            .map(|(name, application)| (name.as_str(), application))
    }
}

/// Errors raised while constructing a multi-surface UI project.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectError {
    InvalidSurfaceName(String),
    DuplicateSurface(String),
}

impl std::fmt::Display for ProjectError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSurfaceName(name) => write!(
                formatter,
                "invalid surface name {name:?}; use lowercase ASCII, digits, '-' or '_'"
            ),
            Self::DuplicateSurface(name) => {
                write!(formatter, "surface {name:?} is already registered")
            }
        }
    }
}

impl std::error::Error for ProjectError {}

fn valid_surface_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
        && value
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// Widget primitives supported by the initial ORE backends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Widget {
    Column,
    Row,
    Card,
    Text,
    Button,
    TextField,
    Image,
    Separator,
    ProgressBar,
    Spacer,
}

/// A node in an ORE UI tree.
///
/// Public fields keep custom backend authors able to inspect the tree. Prefer
/// the constructors and fluent setters for application code.
#[derive(Clone, Debug)]
pub struct Node {
    pub widget: Widget,
    pub id: Option<String>,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub icon_name: Option<String>,
    pub children: Vec<Node>,
    pub spacing: Option<f32>,
    pub padding: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub fraction: Option<f64>,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
    pub enabled: Option<bool>,
    pub wrap: Option<bool>,
    pub css_classes: Vec<String>,
    /// Stable semantic identifier consumed by a runtime when the control fires.
    pub action: Option<String>,
}

impl Node {
    fn new(widget: Widget) -> Self {
        Self {
            widget,
            id: None,
            text: None,
            placeholder: None,
            icon_name: None,
            children: Vec::new(),
            spacing: None,
            padding: None,
            width: None,
            height: None,
            fraction: None,
            foreground: None,
            background: None,
            enabled: None,
            wrap: None,
            css_classes: Vec::new(),
            action: None,
        }
    }

    /// Create a vertical box layout.
    pub fn column(children: impl IntoIterator<Item = Node>) -> Self {
        let mut node = Self::new(Widget::Column);
        node.children = children.into_iter().collect();
        node
    }

    /// Create a horizontal box layout.
    pub fn row(children: impl IntoIterator<Item = Node>) -> Self {
        let mut node = Self::new(Widget::Row);
        node.children = children.into_iter().collect();
        node
    }

    /// Create a card/container with vertically arranged children.
    pub fn card(children: impl IntoIterator<Item = Node>) -> Self {
        let mut node = Self::new(Widget::Card);
        node.children = children.into_iter().collect();
        node
    }

    /// Create a text label.
    pub fn text(value: impl Into<String>) -> Self {
        let mut node = Self::new(Widget::Text);
        node.text = Some(value.into());
        node
    }

    /// Create a push button.
    pub fn button(label: impl Into<String>) -> Self {
        let mut node = Self::new(Widget::Button);
        node.text = Some(label.into());
        node
    }

    /// Create a text entry.
    pub fn text_field() -> Self {
        Self::new(Widget::TextField)
    }

    /// Create an icon from the current icon theme.
    pub fn image(icon_name: impl Into<String>) -> Self {
        let mut node = Self::new(Widget::Image);
        node.icon_name = Some(icon_name.into());
        node
    }

    /// Create a horizontal separator.
    pub fn separator() -> Self {
        Self::new(Widget::Separator)
    }

    /// Create a progress bar with an optional fraction between 0 and 1.
    pub fn progress_bar(fraction: f64) -> Self {
        let mut node = Self::new(Widget::ProgressBar);
        node.fraction = Some(fraction.clamp(0.0, 1.0));
        node
    }

    /// Create an expanding spacer.
    pub fn spacer() -> Self {
        Self::new(Widget::Spacer)
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        if spacing.is_finite() && spacing >= 0.0 {
            self.spacing = Some(spacing);
        }
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        if padding.is_finite() && padding >= 0.0 {
            self.padding = Some(padding);
        }
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 0.0 {
            self.width = Some(width);
        }
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height >= 0.0 {
            self.height = Some(height);
        }
        self
    }

    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Enable or disable wrapping for text labels.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = Some(wrap);
        self
    }

    /// Add a validated CSS class for backend-provided styles.
    pub fn css_class(mut self, class: impl Into<String>) -> Self {
        let class = class.into();
        if valid_css_class(&class) {
            self.css_classes.push(class);
        }
        self
    }

    /// Emit this action identifier when a button is activated.
    ///
    /// This is a stable event key, not executable source code. The application
    /// runtime decides how that event is handled.
    pub fn on_click(mut self, action_id: impl Into<String>) -> Self {
        self.action = Some(action_id.into());
        self
    }

    /// Emit this action identifier when a text entry is activated.
    pub fn on_submit(mut self, action_id: impl Into<String>) -> Self {
        self.action = Some(action_id.into());
        self
    }

    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = Some(value.into());
        self
    }
}

/// Semantic events emitted by interactive widgets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UiEvent {
    ActionTriggered { action_id: String },
    TextSubmitted { action_id: String, text: String },
}

fn valid_css_class(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::{Application, Node, ProjectError, UiEvent, UiProject, Widget};

    #[test]
    fn one_project_can_register_several_buildable_surfaces() {
        let shared_header = Node::text("Shared header").css_class("hero-title");
        let mut project = UiProject::new("dev.example.multi", "Multi-target app");
        project
            .add_surface(
                "desktop",
                Application::new(
                    "dev.example.multi",
                    "Desktop",
                    Node::column([shared_header.clone(), Node::text("Full app")]),
                ),
            )
            .unwrap();
        project
            .add_surface(
                "clock",
                Application::new(
                    "dev.example.multi.clock",
                    "Clock plugin",
                    Node::row([shared_header, Node::text("12:34")]),
                ),
            )
            .unwrap();

        assert!(project.get("desktop").is_some());
        assert!(project.get("clock").is_some());
        assert_eq!(project.surfaces().count(), 2);
    }

    #[test]
    fn project_rejects_invalid_and_duplicate_surface_names() {
        let app = Application::new("dev.example.app", "App", Node::text("Hello"));
        let mut project = UiProject::new("dev.example.app", "App");
        project.add_surface("desktop", app.clone()).unwrap();

        assert_eq!(
            project.add_surface("Desktop", app.clone()),
            Err(ProjectError::InvalidSurfaceName("Desktop".into()))
        );
        assert_eq!(
            project.add_surface("desktop", app),
            Err(ProjectError::DuplicateSurface("desktop".into()))
        );
    }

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
    fn validates_layout_values_progress_and_css_classes() {
        let node = Node::card([])
            .spacing(f32::NAN)
            .padding(-1.0)
            .css_class("valid-class")
            .css_class("bad class");

        assert_eq!(node.spacing, None);
        assert_eq!(node.padding, None);
        assert_eq!(node.css_classes, ["valid-class"]);
        assert_eq!(Node::progress_bar(1.5).fraction, Some(1.0));
    }

    #[test]
    fn defines_backend_neutral_semantic_events() {
        let event = UiEvent::ActionTriggered {
            action_id: "save".into(),
        };
        assert_eq!(
            event,
            UiEvent::ActionTriggered {
                action_id: "save".into()
            }
        );
    }
}
