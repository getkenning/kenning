//! Kenning engine: recognises crypto addresses and spots lookalikes.
//!
//! The part of Kenning that a wallet or any other program can embed. It
//! keeps no state and touches neither files nor the network: the caller
//! brings the addresses it already knows, and the engine says whether a new
//! one is a lookalike of any of them. The rules, and the cases every
//! implementation has to pass, are in <https://github.com/getkenning/spec>.
//!
//! * [`chain`]: parse and validate addresses (EVM, Solana, Bitcoin, Tron).
//! * [`extract`]: every address in a piece of text.
//! * [`lookalike`]: compare two addresses and apply the thresholds.
//! * [`index`]: the addresses you know, and what a new one is next to them.
//! * [`labels`]: the public labels built in (exchanges, tokens, contracts).
//! * [`diff`]: the matching and differing runs, for showing a comparison.
//! * [`secret`]: recovery phrases and private keys that should not be copied.
//!
//! ```
//! use kenning_engine::{Rules, lookalike, parse};
//!
//! let known = parse("0x28C6c06298d514Db089934071355E5743bf21d60").unwrap();
//! let copied = parse("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60").unwrap();
//!
//! let sim = lookalike::compare(&copied, &known);
//! assert_eq!((sim.same_prefix, sim.same_suffix), (6, 4));
//! assert!(lookalike::is_lookalike(&sim, &Rules::default(), false));
//! ```

pub mod chain;
pub mod diff;
pub mod extract;
pub mod index;
pub mod labels;
pub mod lookalike;
pub mod secret;

pub use chain::{Address, AddressKey, Chain, ParseError, parse};
pub use index::{Entry, Index, Match, Verdict};
pub use labels::{Label, LabelKind};
pub use lookalike::{Rules, Similarity};
