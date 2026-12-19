// The package's API: shapes, errors, and positions in JavaScript strings.
// The addresses are well-known public contracts and exchange wallets.

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  compareAddresses,
  defaultRules,
  detectSecret,
  extractAddresses,
  KnownAddresses,
  parseAddress,
  publicLabels,
} from "@getkenning/engine";

const BINANCE_14 = "0x28C6c06298d514Db089934071355E5743bf21d60";
const LOOKALIKE = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60";

test("parseAddress returns the canonical form", () => {
  const a = parseAddress(`  ${BINANCE_14.toLowerCase()}\n`);
  assert.equal(a.chain, "evm");
  assert.equal(a.text, BINANCE_14);
  assert.equal(a.short, "0x28C6c0…1d60");
});

test("errors are KenningErrors with a code", () => {
  assert.throws(() => parseAddress("hello"), { name: "KenningError", code: "notAnAddress" });
  const bad = "0x28c6c06298d514db089934071355e5743bf21D60";
  assert.throws(() => parseAddress(bad), { name: "KenningError", code: "badChecksum", chain: "evm" });
  assert.throws(
    () => compareAddresses(BINANCE_14, "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
    { code: "differentChains" },
  );
});

test("extractAddresses gives JavaScript string positions", () => {
  const text = `pay é 😀 ${BINANCE_14} now`;
  const [f, ...rest] = extractAddresses(text);
  assert.equal(rest.length, 0);
  assert.equal(text.slice(f.start, f.end), BINANCE_14);
  assert.equal(f.address.chain, "evm");
});

test("compareAddresses marks what differs", () => {
  const c = compareAddresses(LOOKALIKE, BINANCE_14);
  assert.equal(c.lookalike, true);
  assert.equal(c.similarity.samePrefix, 6);
  // Spans spell the canonical (checksummed) form.
  assert.equal(c.candidateSpans.map((s) => s.text).join(""), parseAddress(LOOKALIKE).text);
  assert.ok(c.candidateSpans.some((s) => !s.same));
});

test("detectSecret reports the kind only", () => {
  assert.equal(detectSecret("just a sentence"), null);
  const phrase = Array(12).fill("abandon").join(" ").replace(/abandon$/, "about");
  assert.deepEqual(detectSecret(phrase), { kind: "recoveryPhrase", words: 12 });
});

test("KnownAddresses: known, lookalike, new", () => {
  const known = new KnownAddresses();
  assert.equal(known.add(BINANCE_14, "Binance 14"), true);
  assert.ok(known.addPublicLabels() > 20);
  assert.ok(known.size > 20);

  const k = known.check(BINANCE_14.toLowerCase());
  assert.equal(k.state, "known");
  assert.deepEqual(k.known, { address: parseAddress(BINANCE_14), label: "Binance 14", public: false });
  assert.deepEqual(k.matches, []);

  const l = known.check(LOOKALIKE);
  assert.equal(l.state, "lookalike");
  assert.equal(l.known, null);
  assert.equal(l.matches[0].known.label, "Binance 14");

  assert.equal(known.check("0x1111111111111111111111111111111111111111").state, "new");
  assert.throws(() => known.check("nope"), { code: "notAnAddress" });
});

test("rules can be passed in", () => {
  const rules = defaultRules();
  assert.deepEqual(rules, { minPrefix: 3, minSuffix: 3, minTotalPersonal: 7, minTotalPublic: 8 });
  const strict = new KnownAddresses({ ...rules, minTotalPersonal: 12 });
  strict.add(BINANCE_14, "Binance 14");
  assert.equal(strict.check(LOOKALIKE).state, "new");
});

test("publicLabels have sources", () => {
  const labels = publicLabels();
  assert.ok(labels.length > 20);
  for (const l of labels) assert.match(l.source, /^https:\/\//);
});
