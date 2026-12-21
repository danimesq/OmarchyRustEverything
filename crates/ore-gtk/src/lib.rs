//! Native GTK4/libadwaita backend for OmarchyRustEverything.
//!
//! ORE applications describe their interface in Rust. This backend materializes
//! the shared widget tree as native GTK widgets and emits semantic UI events.

use std::fmt;

use adw::prelude::*;
use gtk::prelude::*;
use gtk4 as gtk;

use chromista::OmarchyProvider;
use ore_core::{Application, Node, UiEvent, Widget};
use ore_gtk_theme::{GtkTheme, GtkThemeError, GtkThemeWatch};

/// Stateless renderer for the GTK4/libadwaita backend.
pub struct GtkRenderer;

/// A rendered window and the event stream produced by its controls.
///
/// Keep this value alive while the window is in use. It owns the live theme
/// watcher and any generated CSS provider associated with the widget tree.
pub struct RenderedWindow {
    window: adw::ApplicationWindow,
    events: async_channel::Receiver<UiEvent>,
    _theme: Option<GtkTheme>,
    _theme_watch: Option<GtkThemeWatch>,
    _custom_css: Option<gtk::CssProvider>,
}

impl RenderedWindow {
    /// Return the native GTK application window.
    pub fn window(&self) -> &adw::ApplicationWindow {
        &self.window
    }

    /// Clone the receiver for semantic control events.
    pub fn events(&self) -> async_channel::Receiver<UiEvent> {
        self.events.clone()
    }

    /// Present the window.
    pub fn present(&self) {
        self.window.present();
    }
}

#[derive(Default)]
struct RenderState {
    next_class: u64,
    custom_css: String,
}

impl GtkRenderer {
    /// Build a native libadwaita application window from an ORE application.
    ///
    /// If no explicit Chromista theme was attached, the renderer discovers the
    /// active Omarchy palette and follows it while the window stays open.
    pub fn build_window(
        application: &adw::Application,
        definition: &Application,
    ) -> Result<RenderedWindow, GtkRenderError> {
        let window = adw::ApplicationWindow::builder()
            .application(application)
            .title(definition.title())
            .default_width(definition.width() as i32)
            .default_height(definition.height() as i32)
            .build();

        let (sender, events) = async_channel::unbounded();
        let mut state = RenderState::default();
        let root = render_node(definition.root(), &sender, &mut state);
        window.set_content(Some(&root));

        let custom_css = if state.custom_css.is_empty() {
            None
        } else {
            let display = gtk::gdk::Display::default().ok_or(GtkRenderError::NoDisplay)?;
            let provider = gtk::CssProvider::new();
            provider.load_from_string(&state.custom_css);
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
            );
            Some(provider)
        };

        let (theme, watch) = install_theme(definition)?;
        Ok(RenderedWindow {
            window,
            events,
            _theme: theme,
            _theme_watch: watch,
            _custom_css: custom_css,
        })
    }
}

fn install_theme(
    definition: &Application,
) -> Result<(Option<GtkTheme>, Option<GtkThemeWatch>), GtkRenderError> {
    if let Some(theme) = definition.theme() {
        return Ok((Some(GtkTheme::install(theme)?), None));
    }

    let Some(provider) = OmarchyProvider::discover() else {
        return Ok((None, None));
    };

    let theme = match provider.load() {
        Ok(theme) => theme,
        Err(error) => {
            eprintln!("ORE: could not load the active Omarchy colors.toml: {error}");
            return Ok((None, None));
        }
    };

    let adapter = GtkTheme::install(&theme)?;
    let watch = match adapter.follow_omarchy(provider, std::time::Duration::from_secs(2)) {
        Ok(watch) => Some(watch),
        Err(error) => {
            eprintln!("ORE: could not follow Omarchy theme changes: {error}");
            None
        }
    };

    Ok((Some(adapter), watch))
}

fn render_node(
    node: &Node,
    events: &async_channel::Sender<UiEvent>,
    state: &mut RenderState,
) -> gtk::Widget {
    let widget: gtk::Widget = match node.widget {
        Widget::Column | Widget::Row => {
            let orientation = if node.widget == Widget::Column {
                gtk::Orientation::Vertical
            } else {
                gtk::Orientation::Horizontal
            };
            let container = gtk::Box::new(
                orientation,
                node.spacing.unwrap_or(0.0).round() as i32,
            );
            apply_padding(&container, node.padding.unwrap_or(0.0));
            for child in &node.children {
                let child = render_node(child, events, state);
                container.append(&child);
            }
            container.upcast()
        }
        Widget::Card => {
            let frame = gtk::Frame::new(None);
            let container = gtk::Box::new(
                gtk::Orientation::Vertical,
                node.spacing.unwrap_or(12.0).round() as i32,
            );
            apply_padding(&container, node.padding.unwrap_or(18.0));
            for child in &node.children {
                let child = render_node(child, events, state);
                container.append(&child);
            }
            frame.set_child(Some(&container));
            frame.upcast()
        }
        Widget::Text => {
            let label = gtk::Label::new(node.text.as_deref());
            label.set_xalign(0.0);
            label.set_wrap(node.wrap.unwrap_or(true));
            label.upcast()
        }
        Widget::Button => {
            let button = gtk::Button::with_label(node.text.as_deref().unwrap_or_default());
            if let Some(enabled) = node.enabled {
                button.set_sensitive(enabled);
            }
            if let Some(action_id) = node.action.as_deref() {
                let sender = events.clone();
                let action_id = action_id.to_owned();
                button.connect_clicked(move |_| {
                    let _ = sender.try_send(UiEvent::ActionTriggered {
                        action_id: action_id.clone(),
                    });
                });
            }
            button.upcast()
        }
        Widget::TextField => {
            let entry = gtk::Entry::new();
            if let Some(placeholder) = node.placeholder.as_deref() {
                entry.set_placeholder_text(Some(placeholder));
            }
            if let Some(enabled) = node.enabled {
                entry.set_sensitive(enabled);
            }
            if let Some(action_id) = node.action.as_deref() {
                let sender = events.clone();
                let action_id = action_id.to_owned();
                entry.connect_activate(move |entry| {
                    let _ = sender.try_send(UiEvent::TextSubmitted {
                        action_id: action_id.clone(),
                        text: entry.text().to_string(),
                    });
                });
            }
            entry.upcast()
        }
        Widget::Image => {
            let image = gtk::Image::from_icon_name(
                node.icon_name.as_deref().unwrap_or("image-missing-symbolic"),
            );
            if let Some(size) = node.height {
                image.set_pixel_size(size.max(1.0).round() as i32);
            }
            image.upcast()
        }
        Widget::Separator => gtk::Separator::new(gtk::Orientation::Horizontal).upcast(),
        Widget::ProgressBar => {
            let progress = gtk::ProgressBar::new();
            progress.set_fraction(node.fraction.unwrap_or(0.0).clamp(0.0, 1.0));
            progress.upcast()
        }
        Widget::Spacer => {
            let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            spacer.set_vexpand(true);
            spacer.upcast()
        }
    };

    if let Some(id) = node.id.as_deref() {
        widget.set_widget_name(id);
    }

    for class in &node.css_classes {
        widget.add_css_class(class);
    }

    if node.width.is_some() || node.height.is_some() {
        widget.set_size_request(
            node.width.map(|value| value.round() as i32).unwrap_or(-1),
            node.height.map(|value| value.round() as i32).unwrap_or(-1),
        );
    }

    if node.foreground.is_some() || node.background.is_some() {
        let class = format!("ore-generated-{}", state.next_class);
        state.next_class += 1;
        widget.add_css_class(&class);

        state.custom_css.push('.');
        state.custom_css.push_str(&class);
        state.custom_css.push_str(" {");
        if let Some(color) = node.foreground.as_ref() {
            state.custom_css.push_str(" color: ");
            state.custom_css.push_str(color.as_css());
            state.custom_css.push(';');
        }
        if let Some(color) = node.background.as_ref() {
            state.custom_css.push_str(" background-color: ");
            state.custom_css.push_str(color.as_css());
            state.custom_css.push(';');
        }
        state.custom_css.push_str(" }\n");
    }

    widget
}

fn apply_padding(widget: &impl IsA<gtk::Widget>, padding: f32) {
    let margin = padding.max(0.0).round() as i32;
    widget.set_margin_top(margin);
    widget.set_margin_bottom(margin);
    widget.set_margin_start(margin);
    widget.set_margin_end(margin);
}

/// Errors raised while constructing a native ORE window.
#[derive(Debug)]
pub enum GtkRenderError {
    NoDisplay,
    Theme(GtkThemeError),
}

impl fmt::Display for GtkRenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDisplay => formatter.write_str("GTK has no default display"),
            Self::Theme(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for GtkRenderError {}

impl From<GtkThemeError> for GtkRenderError {
    fn from(error: GtkThemeError) -> Self {
        Self::Theme(error)
    }
}
