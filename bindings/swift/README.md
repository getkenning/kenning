# KenningEngine for Swift

[Kenning](https://github.com/getkenning/kenning)'s recognition engine for
Swift: it parses crypto addresses and tells whether an address is one you
know, a lookalike of one you know (the trick behind address poisoning), or
new. It is the Rust engine with generated bindings (UniFFI), as an
XCFramework, so it runs offline and gives the same results as the Kenning
app. iOS 13 and macOS 11 or newer.

In Xcode, **File › Add Package Dependencies…** and enter
`https://github.com/getkenning/kenning-swift`; or in `Package.swift`:

```swift
dependencies: [
    .package(url: "https://github.com/getkenning/kenning-swift", from: "0.1.0"),
],
targets: [
    .target(name: "MyWallet", dependencies: [
        .product(name: "KenningEngine", package: "kenning-swift"),
    ]),
]
```

## Check an address before it is used

```swift
import KenningEngine

let known = KnownAddresses()
try known.add(address: "0x28C6c06298d514Db089934071355E5743bf21d60", label: "Binance 14", public: false)
known.addPublicLabels() // exchanges, tokens and contracts, built in

let verdict = try known.check(address: "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60")
if verdict.state == .lookalike, let best = verdict.matches.first {
    // "Looks like Binance 14: first 6 and last 4 characters match"
    print("Looks like \(best.known.label): first \(best.similarity.samePrefix) and last \(best.similarity.sameSuffix) characters match")
}
```

Add the addresses the user already trusts: their address book, the
addresses they have paid before (`public: false`). A verdict's `state` is
one of:

| `state` | Meaning |
|---|---|
| `.known` | The address itself is known; `known` says what it is. |
| `.lookalike` | Not known, but it resembles known addresses: `matches`, best first, with the runs of characters that match and differ (`candidateSpans`, `knownSpans`). Warn before anyone pays it. |
| `.new` | Neither. |

`KnownAddresses` is safe to share between threads.

## The rest

```swift
try parseAddress(input: " 0x28c6c06298d514db089934071355e5743bf21d60 ")
// Address(chain: .evm, text: "0x28C6c0…" (checksummed), short, grouped)

for f in extractAddresses(text: text) {
    let start = String.Index(utf16Offset: Int(f.utf16Start), in: text)
    let end = String.Index(utf16Offset: Int(f.utf16End), in: text)
    text[start..<end] // the address as it appears
}

try compareAddresses(candidate: candidate, known: known, public: false)
// similarity, spans, and whether it counts as a lookalike

detectSecret(text: clipboardText)
// .recoveryPhrase(words:), .bitcoinKey, .solanaKey or nil

publicLabels()
// the built-in labels, each with the page that shows who owns the address
```

Functions that take an address throw a `KenningError`: `.NotAnAddress`,
`.BadChecksum` (the message names the chain) or `.DifferentChains`.

Supported: EVM chains (EIP-55 checksums), Solana, Bitcoin (Base58Check,
bech32, bech32m) and Tron.

## The rules

What counts as a lookalike, and the cases every implementation has to pass,
are in [getkenning/spec](https://github.com/getkenning/spec); the tests run
that corpus. The same engine is available for
[Rust](https://crates.io/crates/kenning-engine), JavaScript, Python and
Kotlin; see [Use Kenning in your app](https://github.com/getkenning/kenning#use-kenning-in-your-app).

## Where it comes from

The package lives in
[getkenning/kenning-swift](https://github.com/getkenning/kenning-swift) so
that Swift Package Manager finds `Package.swift` at the top of a
repository. Its contents are written by each release of
[getkenning/kenning](https://github.com/getkenning/kenning) from
`bindings/swift`: change them there. The XCFramework is attached to that
release, with its checksum in `Package.swift`.

To build and test it from `bindings/swift` in a clone of
getkenning/kenning, on macOS with Xcode and Rust:

```sh
./build-xcframework.sh
swift test
```

## Licence

MIT
