use crate::{
    components::{category_form::CategoryForm, collapsible::Collapsible},
    server::categories::get_all_categories,
};
use dioxus::prelude::*;

#[component]
pub fn CategoriesAdmin() -> Element {
    let mut categories = use_resource(|| async { get_all_categories().await.unwrap_or_default() });
    rsx! {
        Collapsible {
            CategoryForm { on_created: move |_| categories.restart() }
        }
        div { class: "overflow-x-auto",
            table { class: "table",
                thead {
                    tr {
                        th {
                            label {
                                input { r#type: "checkbox", class: "checkbox" }
                            }
                        }
                        th {
                            label { "نام" }
                        }
                        th {
                            label { "والد" }
                        }
                    }
                }
                tbody {
                    if let Some(list) = &*categories.read() {
                        for (index , category) in list.iter().enumerate() {
                            tr {
                                td { "{index+1}" }
                                td { "{category.name}" }
                                td { "{category.parent_name.clone().unwrap_or_default()}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
