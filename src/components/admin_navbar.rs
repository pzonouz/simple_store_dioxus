use std::sync::LazyLock;

use dioxus::prelude::*;

use crate::{components::MobileMenu, route::Route, shared::MenuItem};

static ADMINMENU: LazyLock<Vec<MenuItem>> = LazyLock::new(|| {
    vec![
        MenuItem {
            name: "خانه".to_string(),
            href: Some("/admin".to_string()),
            children: None,
        },
        MenuItem {
            name: "دسته بندی".to_string(),
            href: Some("/admin/categories".to_string()),
            children: None,
        },
        MenuItem {
            name: "پارامترها".to_string(),
            href: None,
            children: Some(vec![
                MenuItem {
                    name: "گروه بندی".to_string(),
                    href: Some("/admin/paramters_groups".to_string()),
                    children: None,
                },
                MenuItem {
                    name: "پارامترها".to_string(),
                    href: Some("/admin/paramters".to_string()),
                    children: None,
                },
            ]),
        },
    ]
});
#[component]
pub fn AdminNavbar() -> Element {
    rsx! {
        div { class: "navbar bg-base-100 shadow-sm",
            div { class: "bavar-start",
                MobileMenu { items: ADMINMENU.to_vec() }
            }

            div { class: "navbar-center" }
            div { class: "navbar-end" }

        }
        Outlet::<Route> {}
    }
}
