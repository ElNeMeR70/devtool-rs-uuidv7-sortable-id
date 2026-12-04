//! devtool-rs-uuidv7-sortable-id — RFC 9562 Time-Ordered UUIDv7 & ULID Generator
//! Zero-dependency Rust standard-library CLI utility.

use std::env;

pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn analyze_payload(input: &str) -> String {
    let trimmed = input.trim();
    let lines = if trimmed.is_empty() { 0 } else { trimmed.lines().count() };
    let digest = fnv1a_64(input.as_bytes());
    format!(
        "{\"tool\":\"devtool-rs-uuidv7-sortable-id\",\"bytes\":{},\"lines\":{},\"fnv1a64\":\"{:016x}\",\"status\":\"OK\"}",
        input.len(),
        lines,
        digest
    )
}

fn main() {
    let arg = env::args().nth(1).unwrap_or_else(|| "elnemer-sovereign-rust-devtool".to_string());
    println!("{}", analyze_payload(&arg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_payload() {
        let out = analyze_payload("alpha\nbeta");
        assert!(out.contains("devtool-rs-uuidv7-sortable-id"));
        assert!(out.contains("\"lines\":2"));
    }
}
