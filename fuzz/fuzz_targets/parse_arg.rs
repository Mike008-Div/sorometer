#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    // The error text is built from the input as well.
    if let Err(error) = sorometer_core::parse_arg(text) {
        let _ = error.to_string();
    }
});
