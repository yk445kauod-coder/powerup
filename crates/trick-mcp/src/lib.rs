//! Model Context Protocol server for Tricks.
//!
//! It speaks JSON-RPC 2.0 over stdio (one JSON message per line), exposes a
//! single tool named `trick`, and never writes anything except protocol
//! messages to stdout. Logs go to stderr.

mod server;

pub use server::{PROTOCOL_VERSION, Server, serve, serve_stdio};
