// SPDX-FileCopyrightText: 2026 Phosh.mobi e.V.
// SPDX-License-Identifier: GPL-3.0-or-later

use glib::Object;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use glib_macros::Properties;
use gtk::{gio, glib};

use crate::{util::gettextf, wifi};

mod imp {

    use std::cell::RefCell;

    use glib::subclass::InitializingObject;
    use gtk::{glib, CompositeTemplate};

    use super::*;

    #[derive(CompositeTemplate, Default, Properties)]
    #[template(resource = "/mobi/phosh/WifiQrConnect/wqr-window.ui")]
    #[properties(wrapper_type = super::WqrWindow)]
    pub struct WqrWindow {
        #[template_child]
        pub network_row: TemplateChild<adw::EntryRow>,

        #[template_child]
        pub security_row: TemplateChild<adw::ActionRow>,

        #[template_child]
        pub password_row: TemplateChild<adw::PasswordEntryRow>,

        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,

        #[template_child]
        pub connect_btn: TemplateChild<gtk::Button>,

        #[property(get, set)]
        pub network_name: RefCell<String>,

        #[property(get, set)]
        pub security: RefCell<String>,

        #[property(get, set)]
        pub password: RefCell<String>,

        #[property(get, set = Self::set_qrcode_text_prop)]
        pub qrcode_text: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WqrWindow {
        const NAME: &'static str = "WqrWindow";
        type Type = super::WqrWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for WqrWindow {
        fn constructed(&self) {
            self.parent_constructed();

            GtkWindowExt::set_focus(&*self.obj(), Some(&*self.connect_btn));
        }

        fn dispose(&self) {}
    }

    impl WidgetImpl for WqrWindow {}
    impl WindowImpl for WqrWindow {}
    impl ApplicationWindowImpl for WqrWindow {}
    impl AdwApplicationWindowImpl for WqrWindow {}

    impl WqrWindow {
        fn set_qrcode_text_prop(&self, qrcode_text: String) {
            let obj = self.obj();
            let parsed = wifi::parse_wifi(&qrcode_text);
            match &parsed {
                Ok(w) => {
                    obj.set_network_name(w.ssid.clone());
                    obj.set_security(w.security.clone());
                    if w.security != "nopass" {
                        obj.set_password(w.password.clone());
                    }
                    self.connect_btn.set_sensitive(true);
                }
                Err(e) => {
                    obj.show_msg(e);
                    self.connect_btn.set_sensitive(false);
                }
            }
        }
    }
}

glib::wrapper! {
    pub struct WqrWindow(ObjectSubclass<imp::WqrWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

#[gtk::template_callbacks]
impl WqrWindow {
    pub fn new(app: &adw::Application) -> Self {
        Object::builder()
            .property("application", Some(app))
            .property("title", "Wi-Fi QR Connect")
            .property("default-width", 340)
            .build()
    }

    #[template_callback]
    fn password_to_sensitivity(&self, password: String) -> bool {
        !password.is_empty()
    }

    #[template_callback]
    fn on_connect_clicked(&self) {
        let imp = self.imp();
        imp.connect_btn.set_sensitive(false);
        gtk::glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                let imp = this.imp();
                let wifi = wifi::Wifi {
                    ssid: this.network_name(),
                    password: this.password(),
                    security: this.security(),
                };
                match wifi::add_and_activate(&wifi).await {
                    Ok(()) => this.show_msg(&gettext("Connection activated.")),
                    Err(e) => {
                        this.show_msg(&gettextf("Could not connect: {}", &[&e.to_string()]));
                        imp.connect_btn.set_sensitive(true);
                    }
                }
            }
        ));
    }

    fn show_msg(&self, msg: &str) {
        let imp = self.imp();
        let toast = adw::Toast::new(msg);
        imp.toast_overlay.add_toast(toast);
    }
}
