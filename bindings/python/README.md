# kenning-engine

[Kenning](https://github.com/getkenning/kenning)'s recognition engine for
Python: it parses crypto addresses and tells whether an address is one you
know, a lookalike of one you know (the trick behind address poisoning), or
new. It is the Rust engine with generated bindings, so it runs offline and
gives the same results as the Kenning app.

```sh
pip install kenning-engine
```

Wheels for Linux (x86-64, arm64), macOS (Intel, Apple silicon) and Windows
(x86-64), Python 3.9 or newer. The import name is `kenning_engine`.

## Check an address before it is used

```python
from kenning_engine import KnownAddresses, VerdictState

known = KnownAddresses()
known.add("0x28C6c06298d514Db089934071355E5743bf21d60", "Binance 14", False)
known.add_public_labels()  # exchanges, tokens and contracts, built in

verdict = known.check("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60")
if verdict.state == VerdictState.LOOKALIKE:
    best = verdict.matches[0]
    # "Looks like Binance 14: first 6 and last 4 characters match"
    print(
        f"Looks like {best.known.label}: first {best.similarity.same_prefix} "
        f"and last {best.similarity.same_suffix} characters match"
    )
```

Add the addresses the user already trusts: their address book, the
addresses they have paid before (`public=False`). A verdict's `state` is one
of:

| `state` | Meaning |
|---|---|
| `VerdictState.KNOWN` | The address itself is known; `known` says what it is. |
| `VerdictState.LOOKALIKE` | Not known, but it resembles known addresses: `matches`, best first, with the runs of characters that match and differ (`candidate_spans`, `known_spans`). Warn before anyone pays it. |
| `VerdictState.NEW` | Neither. |

## The rest

```python
from kenning_engine import (
    compare_addresses, detect_secret, extract_addresses, parse_address, public_labels,
)

parse_address(" 0x28c6c06298d514db089934071355e5743bf21d60 ")
# Address(chain=Chain.EVM, text="0x28C6c0…" (checksummed), short, grouped)

for f in extract_addresses(text):
    text[f.char_start:f.char_end]  # the address as it appears

compare_addresses(candidate, known, False)
# similarity, spans, and whether it counts as a lookalike

detect_secret(clipboard_text)
# Secret.RECOVERY_PHRASE(words=12), Secret.BITCOIN_KEY, Secret.SOLANA_KEY or None

public_labels()
# the built-in labels, each with the page that shows who owns the address
```

Functions that take an address raise a subclass of `KenningError`:
`KenningError.NotAnAddress`, `KenningError.BadChecksum` (the message names
the chain) or `KenningError.DifferentChains`.

Supported: EVM chains (EIP-55 checksums), Solana, Bitcoin (Base58Check,
bech32, bech32m) and Tron.

## The rules

What counts as a lookalike, and the cases every implementation has to pass,
are in [getkenning/spec](https://github.com/getkenning/spec); this package
runs that corpus in its tests. The same engine is available for
[Rust](https://crates.io/crates/kenning-engine), JavaScript, Kotlin and
Swift; see [Use Kenning in your app](https://github.com/getkenning/kenning#use-kenning-in-your-app).

## Building

From this folder, with Rust and Python 3.11 or newer:

```sh
python -m venv .venv && . .venv/bin/activate   # .venv\Scripts\activate on Windows
pip install maturin pytest
maturin develop --release
pytest                  # needs the spec submodule: git submodule update --init
```

## Licence

MIT
