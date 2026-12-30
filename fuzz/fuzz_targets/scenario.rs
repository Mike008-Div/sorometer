#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    match sorometer_core::Scenario::parse(text) {
        Ok(scenario) => drop(scenario.warnings()),
        Err(error) => drop(error.to_string()),
    }
});
