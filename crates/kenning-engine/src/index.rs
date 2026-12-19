//! An index of known addresses: the ones a copied address is checked
//! against.
//!
//! Each entry is either personal (an address book, a send history) or public
//! (a label anyone can look up), which sets how long a match must be to
//! count as a lookalike (see [`Rules`]). Entries carry a payload of the
//! caller's choosing, such as a label, and a priority: lower is stronger.
//! When the same address is added twice, the stronger entry stays; among
//! lookalike matches that are equally close, the stronger one comes first.

use std::collections::HashMap;

use crate::chain::{Address, AddressKey, Chain};
use crate::diff::{self, Span};
use crate::lookalike::{self, Rules, Similarity};

/// One known address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry<T> {
    pub address: Address,
    /// A public label rather than one of the user's own addresses.
    pub public: bool,
    /// Lower is stronger.
    pub priority: u8,
    pub value: T,
}

/// A known address that a candidate resembles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match<'a, T> {
    pub entry: &'a Entry<T>,
    pub similarity: Similarity,
    /// The candidate, split into matching and differing runs.
    pub candidate_spans: Vec<Span>,
    /// The known address, split the same way.
    pub known_spans: Vec<Span>,
}

/// What an address is, measured against an index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict<'a, T> {
    /// The address itself is in the index.
    Known(&'a Entry<T>),
    /// Not in the index, but it resembles these entries, best first.
    Lookalike(Vec<Match<'a, T>>),
    /// Neither.
    New,
}

#[derive(Clone, Debug)]
pub struct Index<T> {
    rules: Rules,
    entries: Vec<Entry<T>>,
    exact: HashMap<AddressKey, usize>,
    buckets: HashMap<(Chain, String), Vec<usize>>,
}

impl<T> Default for Index<T> {
    fn default() -> Self {
        Index::new(Rules::default())
    }
}

impl<T> Index<T> {
    pub fn new(rules: Rules) -> Self {
        Index {
            rules,
            entries: Vec::new(),
            exact: HashMap::new(),
            buckets: HashMap::new(),
        }
    }

    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry<T>> {
        self.entries.iter()
    }

    /// Add an entry. If its address is already known, the entry with the
    /// lower priority stays (the earlier one on a tie). Returns whether the
    /// entry was kept.
    pub fn insert(&mut self, entry: Entry<T>) -> bool {
        let key = entry.address.key();
        if let Some(&i) = self.exact.get(&key) {
            if entry.priority < self.entries[i].priority {
                self.entries[i] = entry;
                return true;
            }
            return false;
        }
        let i = self.entries.len();
        if let Some(b) = lookalike::bucket(&entry.address, &self.rules) {
            self.buckets
                .entry((entry.address.chain(), b))
                .or_default()
                .push(i);
        }
        self.exact.insert(key, i);
        self.entries.push(entry);
        true
    }

    /// The entry for exactly this address, if any.
    pub fn get(&self, key: &AddressKey) -> Option<&Entry<T>> {
        self.exact.get(key).map(|&i| &self.entries[i])
    }

    /// Every entry `address` is a lookalike of, best first: the longest
    /// matching start and end, then the lowest priority.
    pub fn lookalikes(&self, address: &Address) -> Vec<Match<'_, T>> {
        let key = address.key();
        let Some(b) = lookalike::bucket(address, &self.rules) else {
            return Vec::new();
        };
        let Some(ids) = self.buckets.get(&(address.chain(), b)) else {
            return Vec::new();
        };
        let mut out: Vec<Match<'_, T>> = ids
            .iter()
            .map(|&i| &self.entries[i])
            .filter(|e| e.address.key() != key)
            .filter_map(|e| {
                let sim = lookalike::compare(address, &e.address);
                lookalike::is_lookalike(&sim, &self.rules, e.public).then(|| {
                    // Spans for the known side use its own comparison so
                    // suffix runs line up from its end.
                    let back = lookalike::compare(&e.address, address);
                    Match {
                        entry: e,
                        similarity: sim,
                        candidate_spans: diff::spans(address, &e.address, &sim),
                        known_spans: diff::spans(&e.address, address, &back),
                    }
                })
            })
            .collect();
        out.sort_by(|a, b| {
            b.similarity
                .total()
                .cmp(&a.similarity.total())
                .then(a.entry.priority.cmp(&b.entry.priority))
        });
        out
    }

    /// Check `address`: known, a lookalike of something known, or new.
    pub fn check(&self, address: &Address) -> Verdict<'_, T> {
        if let Some(e) = self.get(&address.key()) {
            return Verdict::Known(e);
        }
        let matches = self.lookalikes(address);
        if matches.is_empty() {
            Verdict::New
        } else {
            Verdict::Lookalike(matches)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::parse;
    use crate::lookalike::tests::evm;

    const BINANCE_14: &str = "0x28C6c06298d514Db089934071355E5743bf21d60";

    fn entry(address: Address, public: bool, priority: u8, value: &'static str) -> Entry<&'static str> {
        Entry {
            address,
            public,
            priority,
            value,
        }
    }

    #[test]
    fn known_lookalike_and_new() {
        let mut ix = Index::default();
        ix.insert(entry(parse(BINANCE_14).unwrap(), false, 0, "Binance"));

        let known = parse(BINANCE_14).unwrap();
        assert!(matches!(ix.check(&known), Verdict::Known(e) if e.value == "Binance"));

        let fake = evm("28c6c0", 'a', "1d60");
        let Verdict::Lookalike(m) = ix.check(&fake) else {
            panic!("expected a lookalike");
        };
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].entry.value, "Binance");
        assert_eq!((m[0].similarity.same_prefix, m[0].similarity.same_suffix), (6, 4));

        assert!(matches!(ix.check(&evm("123456", 'b', "9999")), Verdict::New));
    }

    #[test]
    fn stronger_entry_stays() {
        let mut ix = Index::default();
        let a = parse(BINANCE_14).unwrap();
        assert!(ix.insert(entry(a.clone(), true, 3, "public")));
        assert!(ix.insert(entry(a.clone(), false, 0, "mine")));
        assert!(!ix.insert(entry(a.clone(), false, 1, "team")));
        assert_eq!(ix.len(), 1);
        assert_eq!(ix.get(&a.key()).unwrap().value, "mine");
    }

    #[test]
    fn public_entries_need_a_longer_match() {
        // 3 + 4 matching characters: enough against your own address (7),
        // not against a public label (8).
        let fake = evm("28c", '0', "1d60");
        let mut personal = Index::default();
        personal.insert(entry(parse(BINANCE_14).unwrap(), false, 0, "mine"));
        assert!(matches!(personal.check(&fake), Verdict::Lookalike(_)));

        let mut public = Index::default();
        public.insert(entry(parse(BINANCE_14).unwrap(), true, 0, "label"));
        assert!(matches!(public.check(&fake), Verdict::New));
    }

    #[test]
    fn longest_match_first_then_priority() {
        let mut ix = Index::default();
        ix.insert(entry(evm("abcdef", '1', "9876"), false, 2, "6 + 4, priority 2"));
        ix.insert(entry(evm("abcd00", '1', "9876"), false, 0, "4 + 4, priority 0"));
        ix.insert(entry(evm("abcdef", '2', "9876"), false, 1, "6 + 4, priority 1"));
        let Verdict::Lookalike(m) = ix.check(&evm("abcdef", '3', "9876")) else {
            panic!("expected a lookalike");
        };
        let order: Vec<_> = m.iter().map(|m| m.entry.value).collect();
        assert_eq!(order, ["6 + 4, priority 1", "6 + 4, priority 2", "4 + 4, priority 0"]);
    }
}
