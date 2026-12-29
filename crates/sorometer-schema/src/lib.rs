//! The JSON Schemas of `sorometer.toml` and budget files, derived from the
//! types that read them.

use std::path::PathBuf;

use schemars::{generate::SchemaSettings, transform::RecursiveTransform, JsonSchema, Schema};
use sorometer_core::Scenario;
use sorometer_report::Budget;

/// File name and content of each schema in `schemas/`.
pub fn schemas() -> [(&'static str, String); 2] {
    [
        ("scenario.schema.json", schema::<Scenario>()),
        ("budget.schema.json", schema::<Budget>()),
    ]
}

/// The folder with the committed schemas.
pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas")
}

fn schema<T: JsonSchema>() -> String {
    // Draft 7 is the newest that Taplo reads completely.
    let schema = SchemaSettings::draft07()
        .with_transform(RecursiveTransform(|schema: &mut Schema| {
            // TOML has no null, so it is no default either.
            if schema.get("default").is_some_and(|value| value.is_null()) {
                schema.remove("default");
            }
        }))
        .into_generator()
        .into_root_schema_for::<T>();
    let mut text = serde_json::to_string_pretty(&schema).expect("a schema is plain JSON");
    text.push('\n');
    text
}
