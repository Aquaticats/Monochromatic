// JVM cases of the pure rules of the Licenses page: the notice text is cut into the source lines the shared page lists,
// keeping blank lines as paragraph gaps and stripping carriage returns.

package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Checks how the notice text becomes the lines the shared Licenses page lists. */
class LicensesModelTest {
    /** Lines split at newlines, blank lines stay, and a final newline adds no empty row. */
    @Test
    fun splitsAtNewlinesAndKeepsBlankLines() {
        assertEquals(listOf("a", "", "b"), licenseNoticeLines("a\n\nb\n"))
        assertEquals(listOf("a", "b"), licenseNoticeLines("a\nb"))
        assertEquals(listOf("single"), licenseNoticeLines("single"))
    }

    /** Windows line endings leave no carriage return in a row. */
    @Test
    fun stripsCarriageReturns() {
        assertEquals(listOf("a", "b"), licenseNoticeLines("a\r\nb\r\n"))
    }

    /** Notice lines keep every word and blank line of the file in order. */
    @Test
    fun keepsEveryWordAndBlankLine() {
        /** An invented notice file with a heading, a gap and a paragraph. */
        val notices: String = "First line\n\nSecond line\nThird line\n"
        assertEquals(listOf("First line", "", "Second line", "Third line"), licenseNoticeLines(notices))
    }
}
