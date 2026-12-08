#![deny(unsafe_code)]

pub mod api;
pub mod cli;
pub mod config;
pub mod domain;
pub mod hardware;
pub mod server;
pub mod service;
pub mod state;
pub mod version;

pub use api::build_router;
pub use state::AppState;
