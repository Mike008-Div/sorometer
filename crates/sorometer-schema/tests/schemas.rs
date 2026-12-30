use std::{fs, path::Path};

use boon::{Compiler, SchemaIndex, Schemas};
use serde_json::Value;
use sorometer_core::Scenario;
use sorometer_report::Budget;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The committed schema, as an editor uses it.
struct Committed {
    schemas: Schemas,
    index: SchemaIndex,
}

impl Committed {
    fn new(name: &str) -> Self {
        let schema = serde_json::from_str(&read(&format!("schemas/{name}"))).unwrap();
        let mut compiler = Compiler::new();
        compiler.add_resource(name, schema).unwrap();
        let mut schemas = Schemas::new();
        let index = compiler.compile(name, &mut schemas).unwrap();
        Committed { schemas, index }
    }

    /// What is wrong with a file, or nothing.
    fn error(&self, text: &str) -> Option<String> {
        let file: Value = toml::from_str(text).unwrap();
        let result = self.schemas.validate(&file, self.index);
        result.err().map(|error| error.to_string())
    }
}

#[test]
fn committed_schemas_are_up_to_date() {
    for (name, text) in sorometer_schema::schemas() {
        assert!(
            read(&format!("schemas/{name}")) == text,
            "schemas/{name} is stale; run `cargo run -p sorometer-schema` and commit the result"
        );
    }
}

#[test]
fn example_files_are_valid() {
    let scenario = Committed::new("scenario.schema.json");
    for path in [
        "examples/sorometer.toml",
        "crates/sorometer-cli/src/starter.toml",
    ] {
        assert_eq!(scenario.error(&read(path)), None, "{path}");
    }
    let budget = Committed::new("budget.schema.json");
    assert_eq!(budget.error(&read("examples/budget.toml")), None);
}

const SCENARIO: &str = r#"
accounts = ["alice"]
[ledger]
timestamp = 1
sequence = 2
[[tokens]]
name = "xlm"
admin = "alice"
mint = { alice = MINT }
[[contracts]]
name = "vault"
wasm = "${DIR:-target}/vault.wasm"
constructor = ["@xlm"]
[[calls]]
name = "deposit"
contract = "vault"
function = "deposit"
args = ["@alice", "i128:1"]
CALL
"#;

/// Checks each value with the schema and with the parser: both have to agree.
#[test]
fn scenario_schema_agrees_with_the_parser() {
    let schema = Committed::new("scenario.schema.json");
    let check = |mint: &str, call: &str, valid: bool| {
        let text = SCENARIO.replace("MINT", mint).replace("CALL", call);
        let error = schema.error(&text);
        assert_eq!(error.is_none(), valid, "schema: {mint} {call}: {error:?}");
        assert_eq!(
            Scenario::parse(&text).is_ok(),
            valid,
            "parser: {mint} {call}"
        );
    };
    for mint in [
        "5",
        "-5",
        r#""100_000_000_000_000_000_000""#,
        r#""-5""#,
        r#""+5""#,
    ] {
        check(mint, "", true);
    }
    for mint in ["1.5", "true", r#""""#, r#""_""#, r#""5 XLM""#, r#""0x10""#] {
        check(mint, "", false);
    }
    for call in [
        "repeat = 3",
        "advance_seconds = 0",
        r#"advance_seconds = "30s""#,
        r#"advance_seconds = " 1d  12h ""#,
        r#"expect = "ok""#,
        r#"expect = "error""#,
        r#"expect_error = "Error(Contract, #3)""#,
    ] {
        check("5", call, true);
    }
    for call in [
        "repeat = 0",
        "repeat = -1",
        "repaet = 1",
        "advance_seconds = -1",
        r#"advance_seconds = """#,
        r#"advance_seconds = "30""#,
        r#"advance_seconds = "2 h""#,
        r#"advance_seconds = "1w""#,
        r#"expect = "fail""#,
        r#"expect_error = " ""#,
    ] {
        check("5", call, false);
    }
}

#[test]
fn a_scenario_needs_a_call() {
    let schema = Committed::new("scenario.schema.json");
    for text in ["", "calls = []", "[[calls]]\nname = \"a\"", "[[call]]"] {
        assert!(schema.error(text).is_some(), "schema: {text}");
        assert!(Scenario::parse(text).is_err(), "parser: {text}");
    }
}

#[test]
fn budget_schema_agrees_with_the_parser() {
    let schema = Committed::new("budget.schema.json");
    let check = |cap: &str, valid: bool| {
        let text = format!("[calls.\"swap_*\"]\n{cap}");
        let error = schema.error(&text);
        assert_eq!(error.is_none(), valid, "schema: {cap}: {error:?}");
        assert_eq!(Budget::parse(&text).is_ok(), valid, "parser: {cap}");
    };
    for metric in sorometer_report::METRICS {
        check(&format!("{} = 2_000", metric.name()), true);
        check(&format!("{} = \"2_000\"", metric.name()), true);
    }
    for cap in [
        r#"write_bytes = "64 KiB""#,
        r#"mem_bytes = "1.5MB""#,
        r#"fee = "0.5 XLM""#,
        r#"fee = " 300 stroops ""#,
    ] {
        check(cap, true);
    }
    for cap in [
        "instruction = 1",
        "fee = 1.5",
        r#"fee = """#,
        r#"fee = "1.5""#,
        r#"fee = "4 KiB""#,
        r#"fee = "-1""#,
        r#"fee = "1__0 XLM""#,
        r#"read_bytes = "1 XLM""#,
        r#"read_bytes = "1 kb""#,
        r#"instructions = "5 B""#,
    ] {
        check(cap, false);
    }
}
