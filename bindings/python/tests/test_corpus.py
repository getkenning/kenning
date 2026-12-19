"""The spec corpus (getkenning/spec, the spec submodule), run through the
package exactly as an app would use it."""

import tomllib
from pathlib import Path

from kenning_engine import KnownAddresses, VerdictState

CORPUS = Path(__file__).resolve().parents[3] / "spec" / "corpus" / "lookalikes.toml"

# The corpus names what the app shows; an SDK only tells known from
# lookalike from new.
VERDICT = {
    "mine": VerdictState.KNOWN,
    "team": VerdictState.KNOWN,
    "contact": VerdictState.KNOWN,
    "public": VerdictState.KNOWN,
    "lookalike": VerdictState.LOOKALIKE,
    "new": VerdictState.NEW,
}


def test_spec_corpus():
    try:
        cases = tomllib.loads(CORPUS.read_text(encoding="utf-8"))["case"]
    except FileNotFoundError as e:
        raise AssertionError(
            f"spec/corpus: {e}. The corpus is the spec submodule: git submodule update --init"
        ) from e
    assert len(cases) > 10, "corpus looks empty"
    failures = []
    for c in cases:
        known = KnownAddresses()
        for e in c.get("book", []):
            known.add(e["address"], e["label"], False)
        known.add_public_labels()
        v = known.check(c["copied"])
        want = VERDICT[c["state"]]
        if v.state != want:
            failures.append(f"{c['name']}: expected {want}, got {v.state}")
            continue
        if want == VerdictState.KNOWN and v.known.public != (c["state"] == "public"):
            failures.append(f"{c['name']}: expected public = {c['state'] == 'public'}")
        if want == VerdictState.LOOKALIKE:
            s = v.matches[0].similarity
            if c.get("same_prefix", s.same_prefix) != s.same_prefix or c.get(
                "same_suffix", s.same_suffix
            ) != s.same_suffix:
                failures.append(
                    f"{c['name']}: expected {c.get('same_prefix')} + {c.get('same_suffix')}, "
                    f"got {s.same_prefix} + {s.same_suffix}"
                )
    assert not failures, f"{len(failures)} of {len(cases)} cases failed:\n" + "\n".join(failures)
