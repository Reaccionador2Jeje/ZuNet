//! Shared ZNP v2 file messages (CBOR over authenticated libp2p QUIC).
use serde::{Serialize, Deserialize};
pub const PROTOCOL: &str = "/zunet/files/2";
pub const MAX_FILE: usize = 1024 * 1024;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request { pub path: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response { pub data: Vec<u8>, pub error: Option<String> }

/// Convert a ZNP resource path to a relative file inside a site's root.
/// Directory URLs use index.html; both clients and servers enforce the same rules.
pub fn resource_path(path: &str) -> Result<String, &'static str> {
    if path.len() > 2048 || path.contains('\\') || path.contains(':')
        || path.chars().any(char::is_control) {
        return Err("invalid resource path");
    }
    let trimmed = path.trim_start_matches('/');
    let mut components = Vec::new();
    for component in trimmed.split('/') {
        if component == "." || component == ".." {
            return Err("invalid resource path");
        }
        if !component.is_empty() {
            components.push(component);
        }
    }
    if components.is_empty() || path.ends_with('/') {
        components.push("index.html");
    }
    Ok(components.join("/"))
}

#[cfg(test)]
mod path_tests {
    use super::*;
    #[test]
    fn directory_indexes_and_relative_paths() {
        assert_eq!(resource_path("").unwrap(), "index.html");
        assert_eq!(resource_path("/").unwrap(), "index.html");
        assert_eq!(resource_path("/docs/").unwrap(), "docs/index.html");
        assert_eq!(resource_path("/assets/site.css").unwrap(), "assets/site.css");
    }
    #[test]
    fn rejects_unsafe_paths() {
        for path in ["../private", "/docs/../private", "./index.html", "a\\b", "a\0b", "C:/secret"] {
            assert!(resource_path(path).is_err(), "{path:?}");
        }
        assert!(resource_path(&"x".repeat(2049)).is_err());
    }
}
