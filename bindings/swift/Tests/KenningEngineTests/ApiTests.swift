// The package's API: shapes, errors, and positions in Swift strings. The
// addresses are well-known public contracts and exchange wallets.

import KenningEngine
import XCTest

private let binance14 = "0x28C6c06298d514Db089934071355E5743bf21d60"
private let lookalike = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60"

final class ApiTests: XCTestCase {
    func testParseAddressReturnsTheCanonicalForm() throws {
        let a = try parseAddress(input: "  \(binance14.lowercased())\n")
        XCTAssertEqual(a.chain, .evm)
        XCTAssertEqual(a.text, binance14)
        XCTAssertEqual(a.short, "0x28C6c0…1d60")
    }

    func testErrors() {
        XCTAssertThrowsError(try parseAddress(input: "hello")) { e in
            guard case KenningError.NotAnAddress = e else { return XCTFail("\(e)") }
        }
        XCTAssertThrowsError(try parseAddress(input: "0x28c6c06298d514db089934071355e5743bf21D60")) { e in
            guard case let KenningError.BadChecksum(message) = e else { return XCTFail("\(e)") }
            XCTAssert(message.contains("evm"), message)
        }
        XCTAssertThrowsError(try compareAddresses(
            candidate: binance14, known: "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", public: false
        )) { e in
            guard case KenningError.DifferentChains = e else { return XCTFail("\(e)") }
        }
    }

    func testExtractAddressesGivesStringPositions() {
        let text = "pay é 😀 \(binance14) now"
        let found = extractAddresses(text: text)
        XCTAssertEqual(found.count, 1)
        let f = found[0]
        let start = String.Index(utf16Offset: Int(f.utf16Start), in: text)
        let end = String.Index(utf16Offset: Int(f.utf16End), in: text)
        XCTAssertEqual(String(text[start ..< end]), binance14)
        XCTAssertEqual(f.address.chain, .evm)
    }

    func testCompareAddressesMarksWhatDiffers() throws {
        let c = try compareAddresses(candidate: lookalike, known: binance14, public: false)
        XCTAssert(c.lookalike)
        XCTAssertEqual(c.similarity.samePrefix, 6)
        // Spans spell the canonical (checksummed) form.
        XCTAssertEqual(c.candidateSpans.map(\.text).joined(), try parseAddress(input: lookalike).text)
        XCTAssert(c.candidateSpans.contains { !$0.same })
    }

    func testDetectSecretReportsTheKindOnly() {
        XCTAssertNil(detectSecret(text: "just a sentence"))
        let phrase = (Array(repeating: "abandon", count: 11) + ["about"]).joined(separator: " ")
        XCTAssertEqual(detectSecret(text: phrase), .recoveryPhrase(words: 12))
    }

    func testKnownAddresses() throws {
        let known = KnownAddresses()
        XCTAssertTrue(try known.add(address: binance14, label: "Binance 14", public: false))
        XCTAssertGreaterThan(known.addPublicLabels(), 20)
        XCTAssertGreaterThan(known.len(), 20)

        let k = try known.check(address: binance14.lowercased())
        XCTAssertEqual(k.state, .known)
        XCTAssertEqual(k.known?.label, "Binance 14")
        XCTAssertEqual(k.known?.public, false)
        XCTAssert(k.matches.isEmpty)

        let m = try known.check(address: lookalike)
        XCTAssertEqual(m.state, .lookalike)
        XCTAssertNil(m.known)
        XCTAssertEqual(m.matches.first?.known.label, "Binance 14")

        XCTAssertEqual(try known.check(address: "0x1111111111111111111111111111111111111111").state, .new)
        XCTAssertThrowsError(try known.check(address: "nope"))
    }

    func testRulesCanBePassedIn() throws {
        var rules = defaultRules()
        XCTAssertEqual(rules.minTotalPersonal, 7)
        rules.minTotalPersonal = 12
        let strict = KnownAddresses(rules: rules)
        _ = try strict.add(address: binance14, label: "Binance 14", public: false)
        XCTAssertEqual(try strict.check(address: lookalike).state, .new)
    }

    func testPublicLabelsHaveSources() {
        let labels = publicLabels()
        XCTAssertGreaterThan(labels.count, 20)
        XCTAssert(labels.allSatisfy { $0.source.hasPrefix("https://") })
    }
}
