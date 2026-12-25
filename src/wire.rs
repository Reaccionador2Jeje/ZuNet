//! Shared ZNP v2 file messages (CBOR over authenticated libp2p QUIC).
use serde::{Serialize, Deserialize};
pub const PROTOCOL: &str = "/zunet/files/2";
pub const MAX_FILE: usize = 1024 * 1024;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request { pub path: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response { pub data: Vec<u8>, pub error: Option<String> }
