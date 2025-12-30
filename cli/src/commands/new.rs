use std::fs;
use std::path::Path;
use anyhow::Result;
use tracing::info;

pub fn create_new_bot(name: &str) -> Result<()> {
    let root = Path::new(name);
    if root.exists() {
        return Err(anyhow::anyhow!("Directory '{}' already exists", name));
    }

    fs::create_dir(root)?;
    fs::create_dir(root.join("src"))?;

    // Create Cargo.toml
    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
botforge-core = {{ path = "../core", default-features = false }}
sdk = {{ path = "../sdk" }}
rust_decimal = "1.33"
serde_json = "1.0"
"#, name);

    fs::write(root.join("Cargo.toml"), cargo_toml)?;

    // Create src/lib.rs template
    let lib_rs = r#"use sdk::{Bot, log, export_bot};
use botforge_core::MarketEvent;

struct Strategy;

impl Bot for Strategy {
    fn new(config: &str) -> Self {
        log(&format!("Strategy initialized with config: {}", config));
        Self
    }

    fn on_event(&mut self, event: &MarketEvent) {
        match event {
            MarketEvent::Trade(t) => {
                // Example: Log large trades
                if t.size > rust_decimal::Decimal::from(100) {
                     log(&format!("Whale alert! {} @ {}", t.size, t.price));
                }
            }
            _ => {}
        }
    }
}

export_bot!(Strategy);
"#;

    fs::write(root.join("src/lib.rs"), lib_rs)?;

    info!("Created new bot project: {}", name);
    info!("To build: cd {} && cargo build --target wasm32-unknown-unknown --release", name);

    Ok(())
}
