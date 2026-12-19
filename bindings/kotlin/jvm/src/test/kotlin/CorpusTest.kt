// The spec corpus (getkenning/spec, the spec submodule), run through the
// library exactly as an app would use it.

import io.github.getkenning.engine.KnownAddresses
import io.github.getkenning.engine.VerdictState
import java.io.File
import kotlin.test.Test
import kotlin.test.assertTrue
import kotlin.test.fail
import org.tomlj.Toml

class CorpusTest {
    // The corpus names what the app shows; an SDK only tells known from
    // lookalike from new.
    private val verdict = mapOf(
        "mine" to VerdictState.KNOWN,
        "team" to VerdictState.KNOWN,
        "contact" to VerdictState.KNOWN,
        "public" to VerdictState.KNOWN,
        "lookalike" to VerdictState.LOOKALIKE,
        "new" to VerdictState.NEW,
    )

    @Test
    fun specCorpus() {
        val file = File(System.getProperty("kenning.corpus"))
        if (!file.exists()) {
            fail("spec/corpus: $file is missing. The corpus is the spec submodule: git submodule update --init")
        }
        val toml = Toml.parse(file.toPath())
        assertTrue(toml.errors().isEmpty(), toml.errors().toString())
        val cases = toml.getArray("case")!!
        assertTrue(cases.size() > 10, "corpus looks empty")

        val failures = mutableListOf<String>()
        for (i in 0 until cases.size()) {
            val c = cases.getTable(i)
            val name = c.getString("name")
            val state = c.getString("state")!!
            KnownAddresses().use { known ->
                val book = c.getArray("book")
                for (j in 0 until (book?.size() ?: 0)) {
                    val e = book!!.getTable(j)
                    known.add(e.getString("address")!!, e.getString("label")!!, false)
                }
                known.addPublicLabels()
                val v = known.check(c.getString("copied")!!)
                val want = verdict.getValue(state)
                if (v.state != want) {
                    failures += "$name: expected $want, got ${v.state}"
                    return@use
                }
                if (want == VerdictState.KNOWN && v.known!!.public != (state == "public")) {
                    failures += "$name: expected public = ${state == "public"}"
                }
                if (want == VerdictState.LOOKALIKE) {
                    val s = v.matches.first().similarity
                    val prefix = c.getLong("same_prefix")?.toUInt() ?: s.samePrefix
                    val suffix = c.getLong("same_suffix")?.toUInt() ?: s.sameSuffix
                    if (prefix != s.samePrefix || suffix != s.sameSuffix) {
                        failures += "$name: expected $prefix + $suffix, got ${s.samePrefix} + ${s.sameSuffix}"
                    }
                }
            }
        }
        assertTrue(failures.isEmpty(), "${failures.size} of ${cases.size()} cases failed:\n" + failures.joinToString("\n"))
    }
}
