//! Writes `schemas/`: `cargo run -p sorometer-schema`.

use std::{fs, io};

fn main() -> io::Result<()> {
    let folder = sorometer_schema::folder();
    fs::create_dir_all(&folder)?;
    for (name, text) in sorometer_schema::schemas() {
        fs::write(folder.join(name), text)?;
        println!("schemas/{name}");
    }
    Ok(())
}
