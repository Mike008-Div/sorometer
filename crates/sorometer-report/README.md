# sorometer-report

The report side of [sorometer](https://github.com/sorocon-labs/sorometer): the JSON report model, the table and Markdown renderers, and the budget, baseline and network-limit checks.

It has no Soroban dependency, so other tools can read, compare and render sorometer reports without building the host.

```toml
[dependencies]
sorometer-report = "0.1"
```

```rust,no_run
let text = std::fs::read_to_string("sorometer-report.json").unwrap();
let report = sorometer_report::Report::from_json(&text).unwrap();
for m in &report.measurements {
    println!("{}: {} instructions", m.name, m.resources.instructions);
}
```

`Report::from_json` refuses a report written in a newer format than this version knows. The format is described in the [JSON report decision record](https://github.com/sorocon-labs/sorometer/blob/main/docs/adr/003-json-report.md).

License: Apache-2.0
