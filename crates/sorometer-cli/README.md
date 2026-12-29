# sorometer-cli

The `sorometer` command: measure what each call to a Soroban contract costs (CPU, memory, ledger entries, bytes, events and the fee) and fail CI when a call exceeds a budget, grows past a baseline or approaches a Mainnet limit.

```bash
cargo install --locked sorometer-cli
sorometer init      # writes a starter sorometer.toml
sorometer run       # table of costs
```

`--locked` builds with the exact dependencies sorometer was tested and released with, including the soroban-sdk whose host and limits produce the numbers. The first build compiles the Soroban host and takes a few minutes; prebuilt binaries are on each [GitHub release](https://github.com/sorocon-labs/sorometer/releases).

See the [documentation](https://github.com/sorocon-labs/sorometer/tree/main/docs) for the scenario file, budgets, baselines and the GitHub Action.

License: Apache-2.0
