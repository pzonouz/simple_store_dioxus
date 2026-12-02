use std::collections::HashMap;

use validator::ValidationErrors;

pub fn flat_validation_errors(e: ValidationErrors) -> HashMap<String, Vec<String>> {
    let errors: HashMap<String, Vec<String>> = HashMap::new();

    let err: ValidationErrors = e;
    let field_errors = err.field_errors();
    let mut map = errors;

    for (name, verrors) in field_errors {
        let msgs: Vec<String> = verrors
            .iter()
            .map(|v| {
                v.message
                    .as_ref()
                    .map(|m| m.to_string())
                    .unwrap_or_else(|| v.code.to_string())
            })
            .collect();
        map.insert(name.to_string(), msgs);
    }
    return map;
}
