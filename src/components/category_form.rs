use crate::models::categories::CategoryCreate;
use crate::server::categories::{create_category, get_all_categories};
use crate::shared::utils::flat_validation_errors;
use dioxus::prelude::*;
use std::collections::HashMap;
use validator::Validate;

#[component]
pub fn CategoryForm(on_created: EventHandler<()>) -> Element {
    let mut errors: Signal<HashMap<String, Vec<String>>> = use_signal(|| HashMap::new());
    let mut categories =
        use_resource(move || async move { get_all_categories().await.unwrap_or_default() });
    rsx! {
        form {
            id: "category_form",
            onsubmit: move |e| {
                e.prevent_default();
                errors.clear();
                let input: CategoryCreate = match e.parsed_values() {
                    Ok(v) => v,
                    Err(err) => {
                        println!("failed to parse:{err}");
                        return;
                    }
                };
                match input.validate() {
                    Ok(_) => {
                        spawn(async move {
                            match create_category(input.name, input.parent).await {
                                Ok(_) => {
                                    document::eval(
                                        "document.getElementById('category_form').reset()",
                                    );
                                    categories.restart();
                                    on_created.call(());
                                }
                                Err(err) => error!("creating failed:{err}"),
                            }
                        });
                    }
                    Err(e) => errors.set(flat_validation_errors(e)),
                }
            },
            class: "grid grid-cols-2 gap-2",
            fieldset { class: "fieldset",
                legend { class: "fieldset-legend", "نام" }
                input {
                    r#type: "text",
                    placeholder: "نام",
                    class: if errors().get("name").is_some() { "input w-full input-error" } else { "input w-full" },
                    name: "name",
                }
                if errors().get("name").is_some() {
                    if let Some(msgs) = errors().get("name") {
                        for msg in msgs {
                            p { class: "text-error", "{msg}" }
                        }
                    }
                }
            }
            fieldset { class: "fieldset",
                legend { class: "fieldset-legend", "والد" }
                select { name: "parent", class: "select w-full",
                    option { disabled: true, selected: true, "بدون والد" }
                    if let Some(list) = &*categories.read() {
                        for category in list {
                            option { value: category.id.to_string(), "{category.name}" }
                        }
                    }
                }
            }
            button { r#type: "submit", class: "btn btn-primary", "ثبت" }
        }
    }
}
