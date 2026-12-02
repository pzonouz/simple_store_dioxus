use dioxus::prelude::*;

#[component]
pub fn Collapsible(children: Element) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div { class: "m-2 p-2",
            button {
                class: "btn btn-ghost",
                onclick: move |_| {
                    open.toggle();
                },
                span { class: if open() { "icon-[material-symbols--keyboard-arrow-up] size-10" } else { "icon-[material-symbols--keyboard-arrow-down] size-10" } }
            }
            if open() {
                div { class: "p-2 m-2 border rounded-md", {children} }
            }
        }

    }
}
