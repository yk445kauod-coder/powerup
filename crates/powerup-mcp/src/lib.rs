//! Model Context Protocol server for Powerup.
//!
//! It speaks JSON-RPC 2.0 over stdio (one JSON message per line). It exposes a
//! management tool named `powerup`, a tool per powerup, `POWERUP.md` resources
//! and prompts. It never writes anything except protocol messages to stdout;
//! logs go to stderr.

mod server;

pub use server::{PROTOCOL_VERSION, Server, serve, serve_stdio};
