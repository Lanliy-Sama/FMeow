//! The Meow kernel: its REST and WS client, the adapter over its API, and
//! the runtime that polls it into the `Snapshot` the UI renders.

pub mod api;
pub mod client;
pub mod convert;
pub mod models;
pub mod process;
pub mod runtime;
pub mod snapshot;
pub mod ws;
