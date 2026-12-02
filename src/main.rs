// SPDX-FileCopyrightText: 2026 Phosh.mobi e.V.
// SPDX-License-Identifier: GPL-3.0-or-later

mod config;
mod util;
mod wifi;
mod window;

use adw::prelude::*;
use gettextrs::{bind_textdomain_codeset, bindtextdomain};
use gtk::{gio, glib};
use log::trace;

use crate::{config::*, window::WqrWindow};

fn main() {
    tracing_subscriber::fmt::init();

    bindtextdomain(GETTEXT_PACKAGE, LOCALE_DIR).unwrap();
    bind_textdomain_codeset(GETTEXT_PACKAGE, "UTF-8").unwrap();

    gio::resources_register_include!("mobi.phosh.WifiQrConnect.gresource")
        .expect("Failed to register resources.");

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_startup(|app| {
        let action_quit = gio::ActionEntry::builder("quit")
            .activate(|app: &adw::Application, _, _| {
                app.quit();
            })
            .build();

        app.add_action_entries([action_quit]);
        app.set_accels_for_action("app.quit", &["Escape", "<Primary>q"]);
        let _ = WqrWindow::new(app);
    });

    app.connect_open(move |app, files, _hint| {
        if let Some(file) = files.first() {
            let win = app.active_window().unwrap();
            let uri: glib::GString = file.uri();
            trace!("uri: {}", uri);
            win.downcast::<WqrWindow>().unwrap().set_qrcode_text(uri);
            app.activate();
        }
    });

    app.connect_activate(move |app| {
        let win = app.active_window().unwrap();
        win.present();
    });

    app.run();
}
