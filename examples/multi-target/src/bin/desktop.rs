//! Native Rust/GTK target for the multi-output sample application.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use ore_core::UiEvent;
use ore_gtk::GtkRenderer;

fn main() {
    let application = adw::Application::builder()
        .application_id("io.github.example.ore.multitarget")
        .build();

    let windows = Rc::new(RefCell::new(Vec::new()));
    let windows_for_activate = Rc::clone(&windows);

    application.connect_activate(move |application| {
        let project = ore_multi_target::ore_project();
        let definition = project.get("desktop").expect("desktop surface exists");
        let rendered =
            GtkRenderer::build_window(application, definition).expect("build GTK window");
        let events = rendered.events();
        rendered.present();
        windows_for_activate.borrow_mut().push(rendered);

        glib::spawn_future_local(async move {
            while let Ok(event) = events.recv().await {
                match event {
                    UiEvent::ActionTriggered { action_id } => {
                        eprintln!("ORE action: {action_id}");
                    }
                    UiEvent::TextSubmitted { action_id, text } => {
                        eprintln!("ORE input ({action_id}): {text}");
                    }
                }
            }
        });
    });

    application.run();
}
