#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    if let Err(error) = sorometer_report::Budget::parse(text) {
        let _ = error.to_string();
    }
});
