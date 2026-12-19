//! Kenning core: what the app and the command line remember.
//!
//! Books, history, the journal, settings and the built-in labels, on top of
//! [`kenning_engine`], which does the recognising. The engine's modules are
//! re-exported here, so `kenning_core::chain` and the rest keep working.
//!
//! This crate performs no network I/O. `deny.toml` keeps it that way.

pub mod book;
pub mod classify;
pub mod config;
pub mod error;
mod fsutil;
pub mod history;
pub mod interop;
pub mod journal;
mod kenning;
pub mod labels;
pub mod message;
#[cfg(test)]
mod testutil;

pub use kenning_engine::{chain, diff, extract, lookalike, secret};

pub use book::{Book, Edit, Entry, Owner};
pub use chain::{Address, AddressKey, Chain, ParseError, parse};
pub use classify::{KnownKind, LookalikeMatch, Recognition, Recognizer, State};
pub use config::{ClipboardMode, Config, Keys};
pub use error::{Error, Result};
pub use history::{Contact, History};
pub use kenning::{Kenning, default_home};
