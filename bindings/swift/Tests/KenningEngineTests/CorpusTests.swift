// The spec corpus (getkenning/spec, the spec submodule), run through the
// package exactly as an app would use it. build-xcframework.sh writes the
// corpus as build/corpus.json, since Swift has no TOML parser.

import Foundation
import KenningEngine
import XCTest

private struct Corpus: Decodable {
    struct Entry: Decodable {
        let address: String
        let label: String
    }

    struct Case: Decodable {
        let name: String
        let book: [Entry]?
        let copied: String
        let state: String
        let same_prefix: UInt32?
        let same_suffix: UInt32?
    }

    let `case`: [Case]
}

final class CorpusTests: XCTestCase {
    // The corpus names what the app shows; an SDK only tells known from
    // lookalike from new.
    private let verdict: [String: VerdictState] = [
        "mine": .known, "team": .known, "contact": .known, "public": .known,
        "lookalike": .lookalike, "new": .new,
    ]

    func testSpecCorpus() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("build/corpus.json")
        guard let data = try? Data(contentsOf: url) else {
            return XCTFail("\(url.path) is missing: run build-xcframework.sh (it needs the spec submodule)")
        }
        let cases = try JSONDecoder().decode(Corpus.self, from: data).case
        XCTAssertGreaterThan(cases.count, 10, "corpus looks empty")

        var failures: [String] = []
        for c in cases {
            let known = KnownAddresses()
            for e in c.book ?? [] {
                _ = try known.add(address: e.address, label: e.label, public: false)
            }
            _ = known.addPublicLabels()
            let v = try known.check(address: c.copied)
            let want = verdict[c.state]!
            guard v.state == want else {
                failures.append("\(c.name): expected \(want), got \(v.state)")
                continue
            }
            if want == .known, v.known?.public != (c.state == "public") {
                failures.append("\(c.name): expected public = \(c.state == "public")")
            }
            if want == .lookalike {
                let s = v.matches[0].similarity
                if (c.same_prefix ?? s.samePrefix) != s.samePrefix || (c.same_suffix ?? s.sameSuffix) != s.sameSuffix {
                    failures.append("\(c.name): expected \(String(describing: c.same_prefix)) + \(String(describing: c.same_suffix)), got \(s.samePrefix) + \(s.sameSuffix)")
                }
            }
        }
        XCTAssert(failures.isEmpty, "\(failures.count) of \(cases.count) cases failed:\n" + failures.joined(separator: "\n"))
    }
}
