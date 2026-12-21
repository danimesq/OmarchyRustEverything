use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;

use ore_core::{Application, Node, UiEvent};
use ore_gtk::{GtkRenderer, RenderedWindow};

fn main() {
    let app = adw::Application::builder()
        .application_id("dev.omarchy.ore.Hello")
        .build();

    // Keep the rendered window and its live theme watcher alive.
    let rendered: Rc<RefCell<Option<RenderedWindow>>> = Rc::new(RefCell::new(None));
    let rendered_for_activate = Rc::clone(&rendered);

    app.connect_activate(move |app| {
        if let Some(current) = rendered_for_activate.borrow().as_ref() {
            current.present();
            return;
        }

        let definition = Application::new(
            "dev.omarchy.ore.hello",
            "Hello from ORE",
            Node::column([
                Node::image("dialog-information-symbolic").height(42.0),
                Node::text("A Rust GUI, rendered natively with GTK4 and libadwaita")
                    .css_class("title-1"),
                Node::text(
                    "ORE follows the active Omarchy palette through Chromista.                      Switch your system theme while this window is open.",
                )
                .css_class("dim-label"),
                Node::separator(),
                Node::card([
                    Node::text("A card built from the shared widget tree")
                        .css_class("heading"),
                    Node::text("The same application description can target another backend."),
                ])
                .padding(18.0)
                .spacing(10.0),
                Node::button("Continue").on_click("continue"),
                Node::text_field()
                    .placeholder("Type a message and press Enter")
                    .on_submit("message-submitted"),
                Node::progress_bar(0.72),
            ])
            .spacing(16.0)
            .padding(28.0)
            .background(chromista::Color::parse("#1e1e2e").unwrap()),
        )
        .size(620, 520);

        let output = GtkRenderer::build_window(app, &definition)
            .expect("could not create the ORE GTK window");
        let window = output.window().clone();
        let events = output.events();

        glib::spawn_future_local(async move {
            while let Ok(event) = events.recv().await {
                match event {
                    UiEvent::ActionTriggered { action_id } => {
                        eprintln!("ORE action: {action_id}");
                    }
                    UiEvent::TextSubmitted { action_id, text } => {
                        eprintln!("ORE text event ({action_id}): {text}");
                    }
                }
            }
        });

        *rendered_for_activate.borrow_mut() = Some(output);
        window.present();
    });

    app.run();
}
