//! Helpers for the unit tests.

use crate::chain::{Address, parse};

/// A lowercase EVM address with the given body prefix and suffix, padded
/// with `fill` in between. The same helper as the engine's own tests use.
pub(crate) fn evm(prefix: &str, fill: char, suffix: &str) -> Address {
    let middle: String = std::iter::repeat_n(fill, 40 - prefix.len() - suffix.len()).collect();
    parse(&format!("0x{prefix}{middle}{suffix}")).unwrap()
}
