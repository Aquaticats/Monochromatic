package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** No line of the message may end in a word of one or two letters. */
class ShortWordsTest {
    /** Stands for the unbreaking space in the expected texts, so it is visible. */
    private fun tied(marked: String): String = marked.replace('~', '\u00A0')

    @Test
    fun aShortWordIsBoundToTheNextOne() {
        assertEquals(
            tied("needs your permission; a~folder needs none."),
            tieShortWords("needs your permission; a folder needs none."),
        )
        assertEquals(tied("It~is~open as~your library"), tieShortWords("It is open as your library"))
    }

    @Test
    fun onlyLettersCount() {
        assertEquals(tied("“Or~this” and the rest"), tieShortWords("“Or this” and the rest"))
        assertEquals("1990 - now", tieShortWords("1990 - now"))
    }

    /** Every state's sentence and headline leave no short word before a breaking space. */
    @Test
    fun noSentenceOfAnyStateCanEndALineInAShortWord() {
        for (state in FirstRunState.entries) {
            val copy: FirstRunCopy = firstRunCopy(state = state, folderName = "Albums")
            for (text in listOf(copy.title, copy.body)) {
                val ends: List<String> = tieShortWords(text).split(' ').dropLast(1).map { piece ->
                    piece.substringAfterLast('\u00A0')
                }
                for (end in ends) {
                    val letters: Int = end.count { one -> one.isLetter() }
                    assert(letters == 0 || letters > 2) { "$state can end a line in $end: $text" }
                }
            }
        }
    }
}
