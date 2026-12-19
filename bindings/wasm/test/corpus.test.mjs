// The spec corpus (getkenning/spec, the spec submodule), run through the
// package exactly as an app would use it.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parse } from "smol-toml";
import { KnownAddresses } from "@getkenning/engine";

const corpus = new URL("../../../spec/corpus/lookalikes.toml", import.meta.url);

// The corpus names what the app shows; an SDK only tells known from
// lookalike from new.
const VERDICT = { mine: "known", team: "known", contact: "known", public: "known", lookalike: "lookalike", new: "new" };

test("spec corpus", () => {
  let text;
  try {
    text = readFileSync(corpus, "utf8");
  } catch (e) {
    throw new Error(`spec/corpus: ${e.message}. The corpus is the spec submodule: git submodule update --init`);
  }
  const cases = parse(text).case;
  assert.ok(cases.length > 10, "corpus looks empty");
  const failures = [];
  for (const c of cases) {
    const known = new KnownAddresses();
    for (const e of c.book ?? []) known.add(e.address, e.label, false);
    known.addPublicLabels();
    const v = known.check(c.copied);
    const want = VERDICT[c.state];
    if (v.state !== want) {
      failures.push(`${c.name}: expected ${want}, got ${v.state}`);
      continue;
    }
    if (want === "known" && v.known.public !== (c.state === "public")) {
      failures.push(`${c.name}: expected public = ${c.state === "public"}`);
    }
    if (want === "lookalike") {
      const { samePrefix, sameSuffix } = v.matches[0].similarity;
      if ((c.same_prefix ?? samePrefix) !== samePrefix || (c.same_suffix ?? sameSuffix) !== sameSuffix) {
        failures.push(`${c.name}: expected ${c.same_prefix} + ${c.same_suffix}, got ${samePrefix} + ${sameSuffix}`);
      }
    }
    known.free();
  }
  assert.deepEqual(failures, [], `${failures.length} of ${cases.length} cases failed`);
});
