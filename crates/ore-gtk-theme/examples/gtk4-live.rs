use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::prelude::*;
use gtk4 as gtk;

use chromista::OmarchyProvider;
use ore_gtk_theme::{GtkTheme, GtkThemeWatch};

fn main() {
    let provider = OmarchyProvider::discover().unwrap_or_else(|| {
        eprintln!("ORE: no Omarchy colors.toml was found in XDG state/config directories");
        std::process::exit(1);
    });

    let application = adw::Application::builder()
        .application_id("dev.omarchy.ore.GtkLiveExample")
        .build();

    let theme_state: Rc<RefCell<Option<(GtkTheme, GtkThemeWatch)>>> =
        Rc::new(RefCell::new(None));
    let state_for_activate = Rc::clone(&theme_state);

    application.connect_activate(move |application| {
        if let Some(window) = application.active_window() {
            window.present();
            return;
        }

        let theme = GtkTheme::install_omarchy(&provider)
            .expect("could not install the active Omarchy theme");
        let watch = theme
            .follow_omarchy(provider.clone(), Duration::from_secs(2))
            .expect("could not watch the Omarchy theme");
        *state_for_activate.borrow_mut() = Some((theme, watch));

        let root = gtk::Box::new(gtk::Orientation::Vertical, 18);
        root.set_margin_top(32);
        root.set_margin_bottom(32);
        root.set_margin_start(32);
        root.set_margin_end(32);

        let title = gtk::Label::new(Some("ORE"));
        title.add_css_class("title-1");

        let subtitle = gtk::Label::new(Some(
            "This GTK4/libadwaita example follows the active Omarchy palette.",
        ));
        subtitle.set_wrap(true);

        let hint = gtk::Label::new(Some(
            "Switch the Omarchy theme. This window should update without restarting.",
        ));
        hint.set_wrap(true);
        hint.add_css_class("dim-label");

        root.append(&title);
        root.append(&subtitle);
        root.append(&hint);

        let window = adw::ApplicationWindow::builder()
            .application(application)
            .title("ORE GTK theme bridge")
            .default_width(620)
            .default_height(360)
            .content(&root)
            .build();
        window.present();
    });

    application.run();
}
