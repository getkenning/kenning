//! The kenning-engine API for other languages.
//!
//! One set of plain types and functions, exported two ways:
//! * with the `uniffi` feature (default), through UniFFI, which generates
//!   the Python, Kotlin and Swift bindings (`bindings/`);
//! * with the `wasm` feature, as TypeScript types for `bindings/wasm`.
//!
//! The API takes and returns plain records so every language gets the same
//! shapes: an address is checked against [`KnownAddresses`], which wraps the
//! engine's [`Index`], and the answer is a [`Verdict`].

use std::sync::Mutex;

use kenning_engine::index::{Entry, Index};
use kenning_engine::{chain, extract, labels, lookalike, secret};
use serde::{Deserialize, Serialize};
#[cfg(feature = "wasm")]
use tsify::Tsify;

#[cfg(feature = "uniffi")]
uniffi::setup_scaffolding!("kenning");

/// A blockchain family Kenning understands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub enum Chain {
    /// Ethereum and every EVM chain (one address format).
    Evm,
    Solana,
    Bitcoin,
    Tron,
}

impl From<chain::Chain> for Chain {
    fn from(c: chain::Chain) -> Self {
        match c {
            chain::Chain::Evm => Chain::Evm,
            chain::Chain::Solana => Chain::Solana,
            chain::Chain::Bitcoin => Chain::Bitcoin,
            chain::Chain::Tron => Chain::Tron,
        }
    }
}

impl std::fmt::Display for Chain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Chain::Evm => "evm",
            Chain::Solana => "solana",
            Chain::Bitcoin => "bitcoin",
            Chain::Tron => "tron",
        })
    }
}

/// Why a text is not an address. Other languages get the variant and its
/// message (flat), which names the chain for a bad checksum.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, Serialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Error), uniffi(flat_error))]
pub enum KenningError {
    #[error("not a recognised address")]
    NotAnAddress,
    /// The right shape for `chain`, but the checksum is wrong: a typo, or an
    /// address that was edited.
    #[error("{chain} address has an invalid checksum")]
    BadChecksum { chain: Chain },
    #[error("the two addresses are on different chains")]
    DifferentChains,
}

impl From<chain::ParseError> for KenningError {
    fn from(e: chain::ParseError) -> Self {
        match e {
            chain::ParseError::NotAnAddress => KenningError::NotAnAddress,
            chain::ParseError::BadChecksum { chain } => KenningError::BadChecksum {
                chain: chain.into(),
            },
        }
    }
}

/// A valid address.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Address {
    pub chain: Chain,
    /// The canonical form: EIP-55 checksummed for EVM, lowercase for bech32.
    pub text: String,
    /// The start and end with an ellipsis, e.g. `0x28C6c0…1d60`.
    pub short: String,
    /// In groups of four, for reading aloud or comparing by eye.
    pub grouped: String,
}

impl From<&chain::Address> for Address {
    fn from(a: &chain::Address) -> Self {
        Address {
            chain: a.chain().into(),
            text: a.as_str().to_owned(),
            short: a.short(),
            grouped: a.grouped(),
        }
    }
}

/// An address found in a text, with where it is in three units, since
/// languages index strings differently: Unicode code points (Python),
/// UTF-16 code units (Kotlin, Java, JavaScript, Swift's `utf16` view) and
/// UTF-8 bytes (Rust, Swift's `utf8` view). Each end is exclusive.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct Found {
    pub address: Address,
    /// The address as it appears in the text.
    pub text: String,
    pub char_start: u32,
    pub char_end: u32,
    pub utf16_start: u32,
    pub utf16_end: u32,
    pub byte_start: u32,
    pub byte_end: u32,
}

/// How two addresses on the same chain compare, ignoring letter case and the
/// fixed prefix every address of their kind starts with (`0x`, `bc1q`…).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Similarity {
    /// Matching characters at the start.
    pub same_prefix: u32,
    /// Matching characters at the end.
    pub same_suffix: u32,
    /// Characters that differ.
    pub differing: u32,
    /// Characters compared.
    pub length: u32,
}

impl From<lookalike::Similarity> for Similarity {
    fn from(s: lookalike::Similarity) -> Self {
        Similarity {
            same_prefix: s.same_prefix as u32,
            same_suffix: s.same_suffix as u32,
            differing: s.differing as u32,
            length: s.length as u32,
        }
    }
}

/// A run of characters that match the other address, or differ from it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Span {
    pub text: String,
    pub same: bool,
}

fn spans(spans: Vec<kenning_engine::diff::Span>) -> Vec<Span> {
    spans
        .into_iter()
        .map(|s| Span {
            text: s.text,
            same: s.same,
        })
        .collect()
}

/// Two addresses side by side.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Comparison {
    pub similarity: Similarity,
    pub candidate_spans: Vec<Span>,
    pub known_spans: Vec<Span>,
    /// Whether `candidate` counts as a lookalike of `known` under the
    /// default rules.
    pub lookalike: bool,
}

/// A secret that should never sit on a clipboard. Only the kind is
/// reported, never the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub enum Secret {
    /// A BIP-39 recovery phrase of `words` words.
    RecoveryPhrase { words: u32 },
    /// A Bitcoin private key (WIF).
    BitcoinKey,
    /// A Solana keypair secret.
    SolanaKey,
}

/// What a public label names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub enum LabelKind {
    Token,
    Contract,
    Program,
    Exchange,
    Other,
}

/// A public address with its name and where the name comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Label {
    pub address: Address,
    pub name: String,
    pub kind: LabelKind,
    /// A page that shows the address belongs to `name`.
    pub source: String,
}

impl From<&labels::Label> for Label {
    fn from(l: &labels::Label) -> Self {
        Label {
            address: (&l.address).into(),
            name: l.name.clone(),
            kind: match l.kind {
                labels::LabelKind::Token => LabelKind::Token,
                labels::LabelKind::Contract => LabelKind::Contract,
                labels::LabelKind::Program => LabelKind::Program,
                labels::LabelKind::Exchange => LabelKind::Exchange,
                labels::LabelKind::Other => LabelKind::Other,
            },
            source: l.source.clone(),
        }
    }
}

/// How long a match must be to count as a lookalike, in characters after the
/// fixed prefix. The default rules are the values the detection rules
/// specify; change them only with reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Rules {
    /// Matching characters needed at the start.
    pub min_prefix: u32,
    /// Matching characters needed at the end.
    pub min_suffix: u32,
    /// Start + end needed against one of your own addresses.
    pub min_total_personal: u32,
    /// Start + end needed against a public label.
    pub min_total_public: u32,
}

impl From<Rules> for lookalike::Rules {
    fn from(r: Rules) -> Self {
        lookalike::Rules {
            min_prefix: r.min_prefix as usize,
            min_suffix: r.min_suffix as usize,
            min_total_personal: r.min_total_personal as usize,
            min_total_public: r.min_total_public as usize,
        }
    }
}

impl From<lookalike::Rules> for Rules {
    fn from(r: lookalike::Rules) -> Self {
        Rules {
            min_prefix: r.min_prefix as u32,
            min_suffix: r.min_suffix as u32,
            min_total_personal: r.min_total_personal as u32,
            min_total_public: r.min_total_public as u32,
        }
    }
}

/// An address in a `KnownAddresses` set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Known {
    pub address: Address,
    pub label: String,
    /// A public label rather than one of the user's own addresses.
    pub public: bool,
}

/// A known address that a checked address resembles.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Match {
    pub known: Known,
    pub similarity: Similarity,
    /// The checked address, split into matching and differing runs.
    pub candidate_spans: Vec<Span>,
    /// The known address, split the same way.
    pub known_spans: Vec<Span>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub enum VerdictState {
    /// The address itself is known: `known` says what it is.
    Known,
    /// Not known, but it resembles known addresses: `matches`, best first.
    /// Warn before anyone pays it.
    Lookalike,
    /// Neither known nor a lookalike.
    New,
}

/// What an address is, measured against a `KnownAddresses` set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
pub struct Verdict {
    pub address: Address,
    pub state: VerdictState,
    pub known: Option<Known>,
    pub matches: Vec<Match>,
}

/// Parse and validate one address (surrounding whitespace is ignored).
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn parse_address(input: String) -> Result<Address, KenningError> {
    Ok((&chain::parse(&input)?).into())
}

/// Every valid address in `text`, in order, without repeats.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn extract_addresses(text: String) -> Vec<Found> {
    // Addresses are ASCII, so the units differ only by what comes before.
    let before = |end: usize| {
        let s = &text[..end];
        (s.chars().count() as u32, s.encode_utf16().count() as u32)
    };
    extract::extract(&text)
        .into_iter()
        .map(|f| {
            let (char_start, utf16_start) = before(f.start);
            let len = (f.end - f.start) as u32;
            Found {
                address: (&f.address).into(),
                text: text[f.start..f.end].to_owned(),
                char_start,
                char_end: char_start + len,
                utf16_start,
                utf16_end: utf16_start + len,
                byte_start: f.start as u32,
                byte_end: f.end as u32,
            }
        })
        .collect()
}

/// Compare `candidate` with `known`, character by character. `public` says
/// whether `known` is a public label, which needs a longer match to count as
/// a lookalike.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn compare_addresses(candidate: String, known: String, public: bool) -> Result<Comparison, KenningError> {
    let c = chain::parse(&candidate)?;
    let k = chain::parse(&known)?;
    if c.chain() != k.chain() {
        return Err(KenningError::DifferentChains);
    }
    let sim = lookalike::compare(&c, &k);
    let back = lookalike::compare(&k, &c);
    Ok(Comparison {
        similarity: sim.into(),
        candidate_spans: spans(kenning_engine::diff::spans(&c, &k, &sim)),
        known_spans: spans(kenning_engine::diff::spans(&k, &c, &back)),
        lookalike: lookalike::is_lookalike(&sim, &lookalike::Rules::default(), public),
    })
}

/// The secret `text` holds, if it is one: a recovery phrase or a private key.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn detect_secret(text: String) -> Option<Secret> {
    secret::detect(&text).map(|s| match s {
        secret::Secret::RecoveryPhrase { words } => Secret::RecoveryPhrase { words: words as u32 },
        secret::Secret::BitcoinKey => Secret::BitcoinKey,
        secret::Secret::SolanaKey => Secret::SolanaKey,
    })
}

/// The public labels built in: exchanges, tokens, contracts, programs.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn public_labels() -> Vec<Label> {
    labels::builtin().iter().map(Label::from).collect()
}

/// The thresholds the detection rules specify.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn default_rules() -> Rules {
    lookalike::Rules::default().into()
}

/// The addresses you know, to check new ones against.
///
/// Add the user's own addresses (address book, addresses they have paid)
/// and, if you like, the public labels; then `check` each address before
/// it is used.
#[cfg_attr(feature = "uniffi", derive(uniffi::Object))]
pub struct KnownAddresses {
    index: Mutex<Index<String>>,
}

/// Personal entries win over public ones for the same address.
const PERSONAL: u8 = 0;
const PUBLIC: u8 = 1;

// The constructor has its own block: UniFFI reads `#[uniffi::constructor]`
// only when it is written as is, not through `cfg_attr`.
#[cfg(feature = "uniffi")]
#[uniffi::export]
impl KnownAddresses {
    /// An empty set, with `rules` or the default ones.
    #[uniffi::constructor(default(rules = None))]
    pub fn new(rules: Option<Rules>) -> Self {
        KnownAddresses::with_rules(rules)
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
impl KnownAddresses {

    /// Add an address with its label. `public` marks a public label rather
    /// than one of the user's own addresses. Returns false if the address was
    /// already there with a stronger entry (personal beats public).
    pub fn add(&self, address: String, label: String, public: bool) -> Result<bool, KenningError> {
        let address = chain::parse(&address)?;
        Ok(self.lock().insert(Entry {
            address,
            public,
            priority: if public { PUBLIC } else { PERSONAL },
            value: label,
        }))
    }

    /// Add every built-in public label. Returns how many were added.
    pub fn add_public_labels(&self) -> u32 {
        let mut index = self.lock();
        let mut added = 0;
        for l in labels::builtin() {
            let kept = index.insert(Entry {
                address: l.address,
                public: true,
                priority: PUBLIC,
                value: l.name,
            });
            added += u32::from(kept);
        }
        added
    }

    pub fn len(&self) -> u32 {
        self.lock().len() as u32
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    /// Check an address: known, a lookalike of something known, or new.
    pub fn check(&self, address: String) -> Result<Verdict, KenningError> {
        let address = chain::parse(&address)?;
        let index = self.lock();
        let known = |e: &Entry<String>| Known {
            address: (&e.address).into(),
            label: e.value.clone(),
            public: e.public,
        };
        let mut v = Verdict {
            address: (&address).into(),
            state: VerdictState::New,
            known: None,
            matches: Vec::new(),
        };
        match index.check(&address) {
            kenning_engine::Verdict::Known(e) => {
                v.state = VerdictState::Known;
                v.known = Some(known(e));
            }
            kenning_engine::Verdict::Lookalike(matches) => {
                v.state = VerdictState::Lookalike;
                v.matches = matches
                    .into_iter()
                    .map(|m| Match {
                        known: known(m.entry),
                        similarity: m.similarity.into(),
                        candidate_spans: spans(m.candidate_spans),
                        known_spans: spans(m.known_spans),
                    })
                    .collect();
            }
            kenning_engine::Verdict::New => {}
        }
        Ok(v)
    }
}

impl KnownAddresses {
    /// An empty set, with `rules` or the default ones.
    pub fn with_rules(rules: Option<Rules>) -> Self {
        let rules = rules.map(Into::into).unwrap_or_default();
        KnownAddresses {
            index: Mutex::new(Index::new(rules)),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Index<String>> {
        // A panic while holding the lock leaves the index as it was before
        // the call that panicked, so it is still safe to use.
        self.index.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Default for KnownAddresses {
    fn default() -> Self {
        KnownAddresses::with_rules(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BINANCE_14: &str = "0x28C6c06298d514Db089934071355E5743bf21d60";
    const FAKE: &str = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60";

    #[test]
    fn check_known_lookalike_new() {
        let k = KnownAddresses::default();
        assert!(k.add(BINANCE_14.into(), "Binance".into(), false).unwrap());
        assert!(k.add_public_labels() > 20);

        let v = k.check(BINANCE_14.to_lowercase()).unwrap();
        assert_eq!(v.state, VerdictState::Known);
        assert_eq!(v.known.unwrap().label, "Binance");
        assert_eq!(v.address.text, BINANCE_14);

        let v = k.check(FAKE.into()).unwrap();
        assert_eq!(v.state, VerdictState::Lookalike);
        assert_eq!(v.matches[0].known.label, "Binance");
        assert_eq!(v.matches[0].similarity.same_prefix, 6);

        let v = k.check("0x1111111111111111111111111111111111111111".into()).unwrap();
        assert_eq!(v.state, VerdictState::New);
    }

    #[test]
    fn errors() {
        assert_eq!(parse_address("hello".into()), Err(KenningError::NotAnAddress));
        let bad = BINANCE_14.replace('C', "c").replacen('d', "D", 1);
        assert!(matches!(parse_address(bad), Err(KenningError::BadChecksum { chain: Chain::Evm })));
        assert_eq!(
            compare_addresses(BINANCE_14.into(), "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq".into(), false),
            Err(KenningError::DifferentChains)
        );
    }

    #[test]
    fn extract_reports_offsets_in_every_unit() {
        // é: 1 code point, 1 UTF-16 unit, 2 bytes. 😀: 1, 2, 4.
        let text = format!("pay é 😀 {BINANCE_14} now");
        let found = extract_addresses(text.clone());
        assert_eq!(found.len(), 1);
        let f = &found[0];
        assert_eq!(f.text, BINANCE_14);
        assert_eq!(&text[f.byte_start as usize..f.byte_end as usize], BINANCE_14);
        assert_eq!((f.char_start, f.utf16_start, f.byte_start), (8, 9, 12));
        assert_eq!(f.char_end - f.char_start, 42);
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let slice = String::from_utf16(&utf16[f.utf16_start as usize..f.utf16_end as usize]).unwrap();
        assert_eq!(slice, BINANCE_14);
    }

    #[test]
    fn compare_marks_differences() {
        let c = compare_addresses(FAKE.into(), BINANCE_14.into(), false).unwrap();
        assert!(c.lookalike);
        let first = &c.candidate_spans[0];
        assert!(first.same && first.text.eq_ignore_ascii_case("0x28c6c0"), "{first:?}");
        assert!(c.candidate_spans.iter().any(|s| !s.same));
    }
}
