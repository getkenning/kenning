// The library's API: shapes, errors, and positions in Kotlin strings. The
// addresses are well-known public contracts and exchange wallets.

import io.github.getkenning.engine.Chain
import io.github.getkenning.engine.KenningException
import io.github.getkenning.engine.KnownAddresses
import io.github.getkenning.engine.Secret
import io.github.getkenning.engine.VerdictState
import io.github.getkenning.engine.compareAddresses
import io.github.getkenning.engine.defaultRules
import io.github.getkenning.engine.detectSecret
import io.github.getkenning.engine.extractAddresses
import io.github.getkenning.engine.parseAddress
import io.github.getkenning.engine.publicLabels
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNull
import kotlin.test.assertTrue

private const val BINANCE_14 = "0x28C6c06298d514Db089934071355E5743bf21d60"
private const val LOOKALIKE = "0x28c6c0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1d60"

class ApiTest {
    @Test
    fun parseAddressReturnsTheCanonicalForm() {
        val a = parseAddress("  ${BINANCE_14.lowercase()}\n")
        assertEquals(Chain.EVM, a.chain)
        assertEquals(BINANCE_14, a.text)
        assertEquals("0x28C6c0…1d60", a.short)
    }

    @Test
    fun errors() {
        assertFailsWith<KenningException.NotAnAddress> { parseAddress("hello") }
        val e = assertFailsWith<KenningException.BadChecksum> {
            parseAddress("0x28c6c06298d514db089934071355e5743bf21D60")
        }
        assertTrue("evm" in e.message.orEmpty())
        assertFailsWith<KenningException.DifferentChains> {
            compareAddresses(BINANCE_14, "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", false)
        }
    }

    @Test
    fun extractAddressesGivesKotlinStringPositions() {
        val text = "pay é 😀 $BINANCE_14 now"
        val found = extractAddresses(text)
        assertEquals(1, found.size)
        val f = found[0]
        assertEquals(BINANCE_14, text.substring(f.utf16Start.toInt(), f.utf16End.toInt()))
        assertEquals(Chain.EVM, f.address.chain)
    }

    @Test
    fun compareAddressesMarksWhatDiffers() {
        val c = compareAddresses(LOOKALIKE, BINANCE_14, false)
        assertTrue(c.lookalike)
        assertEquals(6u, c.similarity.samePrefix)
        // Spans spell the canonical (checksummed) form.
        assertEquals(parseAddress(LOOKALIKE).text, c.candidateSpans.joinToString("") { it.text })
        assertTrue(c.candidateSpans.any { !it.same })
    }

    @Test
    fun detectSecretReportsTheKindOnly() {
        assertNull(detectSecret("just a sentence"))
        val phrase = (List(11) { "abandon" } + "about").joinToString(" ")
        assertEquals(Secret.RecoveryPhrase(12u), detectSecret(phrase))
    }

    @Test
    fun knownAddresses() {
        KnownAddresses().use { known ->
            assertTrue(known.add(BINANCE_14, "Binance 14", false))
            assertTrue(known.addPublicLabels() > 20u)
            assertTrue(known.len() > 20u)

            val k = known.check(BINANCE_14.lowercase())
            assertEquals(VerdictState.KNOWN, k.state)
            assertEquals("Binance 14", k.known!!.label)
            assertEquals(false, k.known!!.public)
            assertTrue(k.matches.isEmpty())

            val m = known.check(LOOKALIKE)
            assertEquals(VerdictState.LOOKALIKE, m.state)
            assertNull(m.known)
            assertEquals("Binance 14", m.matches[0].known.label)

            assertEquals(VerdictState.NEW, known.check("0x1111111111111111111111111111111111111111").state)
            assertFailsWith<KenningException.NotAnAddress> { known.check("nope") }
        }
    }

    @Test
    fun rulesCanBePassedIn() {
        val rules = defaultRules()
        assertEquals(7u, rules.minTotalPersonal)
        KnownAddresses(rules.copy(minTotalPersonal = 12u)).use { strict ->
            strict.add(BINANCE_14, "Binance 14", false)
            assertEquals(VerdictState.NEW, strict.check(LOOKALIKE).state)
        }
    }

    @Test
    fun publicLabelsHaveSources() {
        val labels = publicLabels()
        assertTrue(labels.size > 20)
        assertTrue(labels.all { it.source.startsWith("https://") })
    }
}
