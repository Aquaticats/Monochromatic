// What:     `package dev.monochromatic.musicplayer.core` places this file beside the other platform-independent logic.
// Why:      The rule is pure text work that a plain JVM test checks.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/** The space at which no line may break. */
private const val NO_BREAK_SPACE: Char = '\u00A0'

/** Longest word, counted in letters, that must not end a line. */
private const val SHORT_WORD_LETTERS: Int = 2

// What:     `fun tieShortWords(text: String): String` returns [text] with some spaces swapped for spaces that do not
//           break. `StringBuilder` collects the result piece by piece, unlike `String`, which cannot change.
// Why:      No line of the message then ends in a lone "a" or "is", the rule the desktop's headline keeps
//           (`desktop-app/src/even_line_break.rs`). Android's own line breaker honours the unbreaking space.
//
// In TS you'd write (pseudocode):
// ```ts
// const tieShortWords = (text: string) => text.replace(/(?<=(^| )\P{L}*(\p{L}\P{L}*){1,2}) /gu, '\u00A0');
// ```
/**
 * Binds each word of one or two letters to the word after it.
 *
 * Only letters count, so quotes and full stops do not lengthen a word.
 *
 * @param text sentence as written
 * @return the same sentence, with an unbreaking space after each short word
 */
fun tieShortWords(text: String): String {
    /** Result so far. */
    val tied = StringBuilder(text.length)
    /** Letters of the word being read. */
    var letters = 0
    for (one: Char in text) {
        if (one == ' ') {
            tied.append(if (letters in 1..SHORT_WORD_LETTERS) NO_BREAK_SPACE else ' ')
            letters = 0
        } else {
            tied.append(one)
            if (one.isLetter()) {
                letters += 1
            }
        }
    }
    return tied.toString()
}
