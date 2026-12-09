//! Convierte assets/balance.toml a JSON en OUT_DIR para embeberlo sin parser TOML en runtime.
use std::{env, fs, path::Path};

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/balance.toml");
    println!("cargo:rerun-if-changed={}", src.display());
    let text = fs::read_to_string(&src).expect("no se pudo leer assets/balance.toml");
    let value: toml::Value = toml::from_str(&text).expect("assets/balance.toml inválido");
    let json = serde_json::to_string(&value).expect("balance serializable");
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("balance.json");
    fs::write(out, json).expect("no se pudo escribir balance.json");
}
