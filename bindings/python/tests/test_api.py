"""The package's API: shapes, errors, and positions in Python strings. The
addresses are well-known public contracts and exchange wallets."""

import pytest

from kenning_engine import (
    Chain,
    KenningError,
    KnownAddresses,
    Rules,
    Secret,
    VerdictState,
    compare_addresses,
    default_rules,
    detect_secret,
    extract_addresses,
    parse_address,
    public_labels,
)

BINANCE_14 = "0x28C6c06298d514Db089934071355E5743bf21d60"
LOOKALIKE = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60"


def test_parse_address_returns_the_canonical_form():
    a = parse_address(f"  {BINANCE_14.lower()}\n")
    assert a.chain == Chain.EVM
    assert a.text == BINANCE_14
    assert a.short == "0x28C6c0…1d60"


def test_errors():
    with pytest.raises(KenningError.NotAnAddress):
        parse_address("hello")
    with pytest.raises(KenningError.BadChecksum, match="evm"):
        parse_address("0x28c6c06298d514db089934071355e5743bf21D60")
    with pytest.raises(KenningError.DifferentChains):
        compare_addresses(BINANCE_14, "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", False)


def test_extract_addresses_gives_python_string_positions():
    text = f"pay é 😀 {BINANCE_14} now"
    [f] = extract_addresses(text)
    assert text[f.char_start : f.char_end] == BINANCE_14
    assert f.text == BINANCE_14
    assert f.address.chain == Chain.EVM


def test_compare_addresses_marks_what_differs():
    c = compare_addresses(LOOKALIKE, BINANCE_14, False)
    assert c.lookalike
    assert c.similarity.same_prefix == 6
    # Spans spell the canonical (checksummed) form.
    assert "".join(s.text for s in c.candidate_spans) == parse_address(LOOKALIKE).text
    assert any(not s.same for s in c.candidate_spans)


def test_detect_secret_reports_the_kind_only():
    assert detect_secret("just a sentence") is None
    phrase = " ".join(["abandon"] * 11 + ["about"])
    assert detect_secret(phrase) == Secret.RECOVERY_PHRASE(words=12)


def test_known_addresses():
    known = KnownAddresses()
    assert known.add(BINANCE_14, "Binance 14", False)
    assert known.add_public_labels() > 20
    assert known.len() > 20

    k = known.check(BINANCE_14.lower())
    assert k.state == VerdictState.KNOWN
    assert (k.known.label, k.known.public) == ("Binance 14", False)
    assert k.matches == []

    m = known.check(LOOKALIKE)
    assert m.state == VerdictState.LOOKALIKE
    assert m.known is None
    assert m.matches[0].known.label == "Binance 14"

    assert known.check("0x1111111111111111111111111111111111111111").state == VerdictState.NEW
    with pytest.raises(KenningError.NotAnAddress):
        known.check("nope")


def test_rules_can_be_passed_in():
    rules = default_rules()
    assert rules == Rules(min_prefix=3, min_suffix=3, min_total_personal=7, min_total_public=8)
    rules.min_total_personal = 12
    strict = KnownAddresses(rules)
    strict.add(BINANCE_14, "Binance 14", False)
    assert strict.check(LOOKALIKE).state == VerdictState.NEW


def test_public_labels_have_sources():
    labels = public_labels()
    assert len(labels) > 20
    assert all(label.source.startswith("https://") for label in labels)
