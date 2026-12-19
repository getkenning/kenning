# kenning-engine

The recognition engine of [Kenning](https://github.com/getkenning/kenning):
it parses crypto addresses and tells whether a new one is a lookalike of an
address you already know, the trick behind address poisoning.

It keeps no state and touches neither files nor the network. You bring the
addresses you know (a wallet's address book, its send history); the engine
compares.

```rust
use kenning_engine::{Rules, lookalike, parse};

let known = parse("0x28C6c06298d514Db089934071355E5743bf21d60").unwrap();
let copied = parse("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60").unwrap();

let sim = lookalike::compare(&copied, &known);
assert_eq!((sim.same_prefix, sim.same_suffix), (6, 4));
assert!(lookalike::is_lookalike(&sim, &Rules::default(), false));
```

To check against everything you know at once, put it in an `Index`, with a
payload of your choosing; public labels need a longer match than your own
addresses:

```rust
use kenning_engine::{Entry, Index, Verdict, labels, parse};

let mut known = Index::default();
known.insert(Entry {
    address: parse("0x28C6c06298d514Db089934071355E5743bf21d60").unwrap(),
    public: false,
    priority: 0,
    value: "Binance 14",
});
for l in labels::builtin() {
    known.insert(Entry { address: l.address, public: true, priority: 1, value: "public label" });
}

let copied = parse("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60").unwrap();
match known.check(&copied) {
    Verdict::Lookalike(m) => assert_eq!(m[0].entry.value, "Binance 14"),
    other => panic!("{other:?}"),
}
```

The same engine is packaged for JavaScript, Python, Kotlin and Swift; see
[Use Kenning in your app](https://github.com/getkenning/kenning#use-kenning-in-your-app).

Supported: EVM (EIP-55 checksums), Solana, Bitcoin (Base58Check, bech32,
bech32m) and Tron. The rules, and the cases every implementation has to
pass, are in [getkenning/spec](https://github.com/getkenning/spec).

## Licence

MIT
