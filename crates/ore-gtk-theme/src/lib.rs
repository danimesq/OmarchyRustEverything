//! GTK4/libadwaita theme integration extracted from Chromista.
//!
//! Chromista remains independent of GUI frameworks. This crate is a consumer
//! adapter: it applies Chromista theme values to a GTK display.

use std::fmt::Write as _;
use std::time::Duration;

use gtk4 as gtk;

use chromista::{
    ColorScheme, OmarchyProvider, Theme, ThemeEvent, ThemeLoadError, ThemeWatchError,
};

/// Installs and updates a Chromista theme on a GTK display.
pub struct GtkTheme {
    display: gtk::gdk::Display,
    themed_provider: gtk::CssProvider,
}

impl GtkTheme {
    /// Install a parsed theme on the default GTK display.
    pub fn install(theme: &Theme) -> Result<Self, GtkThemeError> {
        let display = gtk::gdk::Display::default().ok_or(GtkThemeError::NoDisplay)?;
        let themed_provider = gtk::CssProvider::new();

        gtk::style_context_add_provider_for_display(
            &display,
            &themed_provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );

        let installed = Self {
            display,
            themed_provider,
        };
        installed.apply(theme);
        Ok(installed)
    }

    /// Load the current Omarchy palette and install it on GTK.
    pub fn install_omarchy(provider: &OmarchyProvider) -> Result<Self, GtkThemeError> {
        let theme = provider.load().map_err(GtkThemeError::Load)?;
        Self::install(&theme)
    }

    /// Apply a new palette to GTK and libadwaita.
    pub fn apply(&self, theme: &Theme) {
        apply_to_provider(&self.themed_provider, theme);
    }

    /// Follow Omarchy palette changes on the GLib main context.
    pub fn follow_omarchy(
        &self,
        provider: OmarchyProvider,
        interval: Duration,
    ) -> Result<GtkThemeWatch, ThemeWatchError> {
        let watcher = provider.watch(interval)?;
        let themed_provider = self.themed_provider.clone();
        let source = gtk::glib::timeout_add_local(Duration::from_millis(100), move || {
            loop {
                match watcher.try_recv() {
                    Ok(ThemeEvent::Changed(theme)) => apply_to_provider(&themed_provider, &theme),
                    Ok(ThemeEvent::Error(error)) => eprintln!("ORE GTK theme: {error}"),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        return gtk::glib::ControlFlow::Break;
                    }
                }
            }

            gtk::glib::ControlFlow::Continue
        });

        Ok(GtkThemeWatch {
            source: Some(source),
        })
    }

    /// Return the display receiving this theme.
    pub fn display(&self) -> &gtk::gdk::Display {
        &self.display
    }
}

/// Convert Omarchy source names into libadwaita named CSS colors.
fn gtk_css(theme: &Theme) -> String {
    let get = |key: &str| theme.color_ref(key);
    let accent = get("accent").or_else(|| get("blue"));
    let background = get("background");
    let foreground = get("foreground");
    let lighter = get("lighter_background");
    let view_background = get("dark_background").or(background);
    let red = get("red");

    let definitions = [
        ("accent_bg_color", accent),
        ("accent_color", accent),
        ("accent_fg_color", background),
        ("window_bg_color", background),
        ("window_fg_color", foreground),
        ("view_bg_color", view_background),
        ("view_fg_color", foreground),
        ("headerbar_bg_color", background),
        ("headerbar_fg_color", foreground),
        ("card_bg_color", lighter),
        ("card_fg_color", foreground),
        ("dialog_bg_color", lighter),
        ("dialog_fg_color", foreground),
        ("popover_bg_color", lighter),
        ("popover_fg_color", foreground),
        ("destructive_bg_color", red),
        ("destructive_color", red),
        ("error_color", red),
    ];

    let mut css = String::new();
    for (name, color) in definitions {
        if let Some(color) = color {
            let _ = writeln!(css, "@define-color {name} {};", color.as_css());
        }
    }
    css
}

fn apply_to_provider(provider: &gtk::CssProvider, theme: &Theme) {
    let scheme = match theme.color_scheme() {
        ColorScheme::Light => adw::ColorScheme::ForceLight,
        ColorScheme::Dark => adw::ColorScheme::ForceDark,
        ColorScheme::Default => adw::ColorScheme::Default,
    };

    adw::StyleManager::default().set_color_scheme(scheme);
    provider.load_from_string(&gtk_css(theme));
}

/// Keeps a live GTK theme-following source active.
pub struct GtkThemeWatch {
    source: Option<gtk::glib::SourceId>,
}

impl Drop for GtkThemeWatch {
    fn drop(&mut self) {
        if let Some(source) = self.source.take() {
            source.remove();
        }
    }
}

/// Errors produced while installing a GTK theme.
#[derive(Debug)]
pub enum GtkThemeError {
    NoDisplay,
    Load(ThemeLoadError),
}

impl std::fmt::Display for GtkThemeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoDisplay => formatter.write_str("GTK has no default display"),
            Self::Load(error) => std::fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for GtkThemeError {}

#[cfg(test)]
mod tests {
    use chromista::Theme;

    use super::gtk_css;

    #[test]
    fn projects_omarchy_tokens_to_libadwaita_names() {
        let theme = Theme::from_omarchy_toml(
            r##"mode = "dark"
accent = "#89b4fa"
background = "#1e1e2e"
dark_background = "#161622"
lighter_background = "#313244"
foreground = "#cdd6f4"
red = "#f38ba8"
"##,
        )
        .unwrap();

        let css = gtk_css(&theme);
        assert!(css.contains("@define-color accent_color #89b4fa;"));
        assert!(css.contains("@define-color window_bg_color #1e1e2e;"));
        assert!(css.contains("@define-color view_bg_color #161622;"));
        assert!(css.contains("@define-color card_bg_color #313244;"));
        assert!(css.contains("@define-color error_color #f38ba8;"));
    }
}
