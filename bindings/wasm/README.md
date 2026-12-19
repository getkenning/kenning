# @getkenning/engine

[Kenning](https://github.com/getkenning/kenning)'s recognition engine for
JavaScript and TypeScript: it parses crypto addresses and tells whether an
address is one you know, a lookalike of one you know (the trick behind
address poisoning), or new. It is the Rust engine compiled to WebAssembly,
so it runs offline, in the browser and in Node, with the same results as the
Kenning app.

```sh
npm install @getkenning/engine
```

## Check an address before it is used

```ts
import { KnownAddresses } from "@getkenning/engine";

const known = new KnownAddresses();
known.add("0x28C6c06298d514Db089934071355E5743bf21d60", "Binance 14");
known.addPublicLabels(); // exchanges, tokens and contracts, built in

const verdict = known.check("0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60");
if (verdict.state === "lookalike") {
  const best = verdict.matches[0];
  // "Looks like Binance 14: first 6 and last 4 characters match"
  console.warn(
    `Looks like ${best.known.label}: first ${best.similarity.samePrefix} ` +
      `and last ${best.similarity.sameSuffix} characters match`,
  );
}
```

Add the addresses the user already trusts: their address book, the
addresses they have paid before. A verdict is one of:

| `state` | Meaning |
|---|---|
| `"known"` | The address itself is known; `known` says what it is. |
| `"lookalike"` | Not known, but it resembles known addresses: `matches`, best first, with the runs of characters that match and differ (`candidateSpans`, `knownSpans`) for showing them side by side. Warn before anyone pays it. |
| `"new"` | Neither. |

## The rest

```ts
import {
  compareAddresses,
  detectSecret,
  extractAddresses,
  parseAddress,
  publicLabels,
} from "@getkenning/engine";

parseAddress(" 0x28c6c06298d514db089934071355e5743bf21d60 ");
// { chain: "evm", text: "0x28C6c0…" (checksummed), short, grouped }

extractAddresses(text);
// every valid address in a text, with start and end: text.slice(start, end)

compareAddresses(candidate, known);
// similarity, spans, and whether it counts as a lookalike

detectSecret(clipboardText);
// { kind: "recoveryPhrase", words: 12 } | { kind: "bitcoinKey" } | ... | null

publicLabels();
// the built-in labels, each with the page that shows who owns the address
```

Functions that take an address throw a `KenningError` (an `Error` with
`name === "KenningError"`) whose `code` is `"notAnAddress"`, `"badChecksum"`
(with the `chain`) or `"differentChains"`.

Supported: EVM chains (EIP-55 checksums), Solana, Bitcoin (Base58Check,
bech32, bech32m) and Tron.

## Where it runs

| Import | For |
|---|---|
| `@getkenning/engine` in Node | Node 20 or newer; loads synchronously. |
| `@getkenning/engine` in a bundler | Vite (with `vite-plugin-wasm`), webpack 5 (`experiments.asyncWebAssembly`), Rollup and others that load `.wasm` imports. |
| `@getkenning/engine/web` | A browser without a bundler: `await init()` once, then call the functions. |

```ts
import init, { KnownAddresses } from "@getkenning/engine/web";
await init();
```

`KnownAddresses` holds WebAssembly memory: call `free()` on one you are done
with, or let the garbage collector do it.

## The rules

What counts as a lookalike, and the cases every implementation has to pass,
are in [getkenning/spec](https://github.com/getkenning/spec); this package
runs that corpus in its tests. The same engine is available for
[Rust](https://crates.io/crates/kenning-engine), Python, Kotlin and Swift;
see [Use Kenning in your app](https://github.com/getkenning/kenning#use-kenning-in-your-app).

## Building

From this folder, with [wasm-pack](https://rustwasm.github.io/wasm-pack/)
and the `wasm32-unknown-unknown` target:

```sh
npm install
npm run build   # dist/bundler, dist/node, dist/web
npm test        # needs the spec submodule: git submodule update --init
```

## Licence

MIT
