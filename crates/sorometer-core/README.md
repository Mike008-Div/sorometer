# sorometer-core

Scenario loading and the Soroban host runner behind [sorometer](https://github.com/sorocon-labs/sorometer). It deploys contract WASM into a local Soroban host from `soroban-sdk`, runs the calls in a `sorometer.toml` scenario and measures what each one costs.

```toml
[dependencies]
sorometer-core = "0.1"
```

```rust,no_run
let scenario = sorometer_core::Scenario::load("sorometer.toml".as_ref()).unwrap();
let report = sorometer_core::run(&scenario).unwrap();
println!("{} calls measured", report.measurements.len());
```

The result is a `sorometer_report::Report`. The scenario format is documented in [configuration](https://github.com/sorocon-labs/sorometer/blob/main/docs/configuration.md).

Reports name the soroban-sdk version they were measured with, read from `Cargo.lock` at build time. Build with `--locked` so that name matches the SDK actually linked.

License: Apache-2.0
