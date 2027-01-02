//! Read the same checked declaration tables as the bootstrap tools.
//! Standalone so a census needs neither Cargo nor a compiler rebuild.
#[path = "../tools/cinch-bootstrap/src/json.rs"]
mod json;
#[path = "../tools/cinch-bootstrap/src/pack_interfaces.rs"]
mod pack_interfaces;

use json::Json;
use pack_interfaces::PackedInterfaces;
use std::io::{self, BufRead};

// A provider module cannot replace itself in an object client. Build a
// temporary, object-free package containing its checked imports only.
fn trim(base: &str, output: &str) -> Result<(), String> {
    let data = std::fs::read(base).map_err(|e| e.to_string())?;
    let docs = PackedInterfaces::parse(&data)?.documents()?;
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let names: std::collections::BTreeSet<_> = line.split_whitespace().collect();
        let rows: Vec<_> = docs
            .iter()
            .filter(|(name, _, _)| names.contains(name.as_str()))
            .map(|(name, hash, doc)| (name.as_str(), hash.as_str(), doc))
            .collect();
        if rows.len() != names.len() {
            return Err("missing import in base.cpk".into());
        }
        let bytes = pack_interfaces::pack_refs(&rows, None)?;
        std::fs::write(output, bytes).map_err(|e| e.to_string())?;
        println!("ready");
    }
    Ok(())
}

fn main() -> Result<(), String> {
    if let [base, output] = &std::env::args().skip(1).collect::<Vec<_>>()[..] {
        return trim(base, output);
    }
    for line in io::stdin().lock().lines() {
        let path = line.map_err(|e| e.to_string())?;
        let data = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
        let mut package = PackedInterfaces::parse(&data)?;
        for (name, _, mut doc) in package.documents()? {
            let fields = doc.as_object_mut().ok_or("expected an interface")?;
            let declarations = fields
                .get_mut("exports")
                .and_then(Json::as_object_mut)
                .and_then(|exports| exports.get_mut("native_module"))
                .and_then(Json::as_object_mut)
                .and_then(|native| native.remove("declarations"))
                .unwrap_or(Json::Null);
            let row = Json::Array(vec![
                Json::Str(name),
                fields.remove("source_hash").unwrap_or(Json::Null),
                fields.remove("imports").unwrap_or(Json::Null),
                declarations,
            ]);
            println!("{}", row.to_canonical());
        }
    }
    Ok(())
}
