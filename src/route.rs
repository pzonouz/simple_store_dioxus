use dioxus::prelude::*;

use crate::components::{AdminNavbar, MainNavbar};
use crate::views::{Admin, Home};

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[layout(MainNavbar)]
    #[route("/")]
    Home {},
    #[end_layout]
    #[layout(AdminNavbar)]
    #[route("/admin")]
    Admin {},
    // #[route("/blog/:id")]
    // Blog { id: i32 },
}
