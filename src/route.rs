use crate::{
    components::{admin_navbar::AdminNavbar, main_navbar::MainNavbar},
    views::{Admin, CategoriesAdmin, Home},
};
use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[layout(MainNavbar)]
    #[route("/")]
    Home {},
    #[end_layout]
    #[layout(AdminNavbar)]
    #[route("/admin")]
    Admin {},
    #[route("/admin/categories")]
    CategoriesAdmin {},
    // #[route("/blog/:id")]
    // Blog { id: i32 },
}
