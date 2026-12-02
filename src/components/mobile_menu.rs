use dioxus::prelude::*;

use crate::shared::types::MenuItem;

//using daisyui
#[component]
fn RecursiveMobileMenu(item: MenuItem) -> Element {
    if let Some(children) = item.children.clone() {
        if !children.is_empty() {
            return rsx! {
                li {
                    details {
                        summary { "{item.name}" }
                        ul {
                            for child in children {
                                RecursiveMobileMenu { key: "{child.name}", item: child }
                            }
                        }
                    }
                }
            };
        }
    }

    rsx! {
        li {
            if let Some(href) = item.href.clone() {
                a { href: "{href}", "{item.name}" }
            } else {
                span { "{item.name}" }
            }
        }
    }
}

#[component]
pub fn MobileMenu(items: Vec<MenuItem>) -> Element {
    let mut open = use_signal(move || false);
    rsx! {
        button { class: "btn btn-ghost relative", onclick: move |_| open.toggle(),
            span { class: "icon-[material-symbols--menu] size-6" }
        }
        if open() {
            div {
                class: "fixed inset-0 z-40 bg-black/20",
                onclick: move |_| open.toggle(),
                ul {
                    class: "fixed menu top-16 bg-base-200 rounded-box w-56",
                    onclick: move |evt| evt.stop_propagation(),
                    for item in items {
                        RecursiveMobileMenu { key: "{item.name}", item }
                    }
                }
            }
        }
    }
}
