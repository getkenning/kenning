# Kenning engine for Kotlin (JVM and Android)

[Kenning](https://github.com/getkenning/kenning)'s recognition engine for
Kotlin and Java: it parses crypto addresses and tells whether an address is
one you know, a lookalike of one you know (the trick behind address
poisoning), or new. It is the Rust engine with generated bindings (UniFFI,
over JNA), so it runs offline and gives the same results as the Kenning app.

| Artifact | For |
|---|---|
| `io.github.getkenning:kenning-engine-android` | Android 7.0 (API 24) and newer: arm64-v8a, armeabi-v7a, x86_64, x86 |
| `io.github.getkenning:kenning-engine-jvm` | The JVM (Java 11 or newer) on Linux (x86-64, arm64), macOS (Intel, Apple silicon) and Windows (x86-64) |

```kotlin
dependencies {
    implementation("io.github.getkenning:kenning-engine-android:0.2.0")
    // or, on a server or desktop:
    implementation("io.github.getkenning:kenning-engine-jvm:0.2.0")
}
```

The Android library ships its ProGuard/R8 rules.

## Check an address before it is used

```kotlin
import io.github.getkenning.engine.KnownAddresses
import io.github.getkenning.engine.VerdictState

KnownAddresses().use { known ->
    known.add("0x28C6c06298d514Db089934071355E5743bf21d60", "Binance 14", false)
    known.addPublicLabels() // exchanges, tokens and contracts, built in

    val verdict = known.check("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60")
    if (verdict.state == VerdictState.LOOKALIKE) {
        val best = verdict.matches.first()
        // "Looks like Binance 14: first 6 and last 4 characters match"
        println(
            "Looks like ${best.known.label}: first ${best.similarity.samePrefix} " +
                "and last ${best.similarity.sameSuffix} characters match",
        )
    }
}
```

Add the addresses the user already trusts: their address book, the
addresses they have paid before (`public = false`). A verdict's `state` is
one of:

| `state` | Meaning |
|---|---|
| `KNOWN` | The address itself is known; `known` says what it is. |
| `LOOKALIKE` | Not known, but it resembles known addresses: `matches`, best first, with the runs of characters that match and differ (`candidateSpans`, `knownSpans`). Warn before anyone pays it. |
| `NEW` | Neither. |

`KnownAddresses` holds native memory: keep one for as long as you need it
and close it (`use`, or `close()`) when you are done. It is safe to share
between threads.

## The rest

```kotlin
parseAddress(" 0x28c6c06298d514db089934071355e5743bf21d60 ")
// Address(chain = EVM, text = "0x28C6c0…" (checksummed), short, grouped)

for (f in extractAddresses(text)) {
    text.substring(f.utf16Start.toInt(), f.utf16End.toInt()) // the address as it appears
}

compareAddresses(candidate, known, false)
// similarity, spans, and whether it counts as a lookalike

detectSecret(clipboardText)
// Secret.RecoveryPhrase(words), Secret.BitcoinKey, Secret.SolanaKey or null

publicLabels()
// the built-in labels, each with the page that shows who owns the address
```

Functions that take an address throw a `KenningException`:
`KenningException.NotAnAddress`, `KenningException.BadChecksum` (the
message names the chain) or `KenningException.DifferentChains`. Numbers are
unsigned (`UInt`).

Supported: EVM chains (EIP-55 checksums), Solana, Bitcoin (Base58Check,
bech32, bech32m) and Tron.

## The rules

What counts as a lookalike, and the cases every implementation has to pass,
are in [getkenning/spec](https://github.com/getkenning/spec); the JVM tests
run that corpus. The same engine is available for
[Rust](https://crates.io/crates/kenning-engine), JavaScript, Python and
Swift; see [Use Kenning in your app](https://github.com/getkenning/kenning#use-kenning-in-your-app).

## Building

From this folder, with Rust and JDK 17 or newer:

```sh
./gradlew :jvm:test          # builds kenning-ffi for this machine; needs the spec submodule
```

The Android library is built when the Android SDK is found (`ANDROID_HOME`
or `local.properties`), and also needs the NDK, cargo-ndk and the Android
Rust targets:

```sh
cargo install cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
./gradlew :android:assembleRelease
```

## Licence

MIT
