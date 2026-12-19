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

Supported: EVM (EIP-55 checksums), Solana, Bitcoin (Base58Check, bech32,
bech32m) and Tron. The rules, and the cases every implementation has to
pass, are in [docs/detection-rules.md](https://github.com/getkenning/kenning/blob/main/docs/detection-rules.md)
and [tests/lookalikes/](https://github.com/getkenning/kenning/tree/main/tests/lookalikes).

## Licence

MIT
