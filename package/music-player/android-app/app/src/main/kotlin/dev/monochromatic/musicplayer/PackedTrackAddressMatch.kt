// Tells whether an address goes on as a text written percent-encoded, without decoding or encoding anything: a row
// of a listing mostly begins as the row before it did, and decoding its address, then encoding it again to see that
// nothing was lost, took most of the time of adding a row.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/** First code point that takes two bytes in UTF-8. */
private const val TWO_BYTES: Int = 0x80

/** First code point that takes three bytes. */
private const val THREE_BYTES: Int = 0x800

/** First code point that takes four bytes. */
private const val FOUR_BYTES: Int = 0x10000

/** Bits of a code point each following byte holds. */
private const val FOLLOWING_BITS: Int = 6

/** Those bits. */
private const val FOLLOWING_MASK: Int = 0x3F

/** Top bits of a following byte. */
private const val FOLLOWING_MARK: Int = 0x80

/** Top bits of the first byte of two, of three and of four. */
private const val FIRST_OF_TWO: Int = 0xC0

/** See [FIRST_OF_TWO]. */
private const val FIRST_OF_THREE: Int = 0xE0

/** See [FIRST_OF_TWO]. */
private const val FIRST_OF_FOUR: Int = 0xF0

/** Bits of one hexadecimal digit. */
private const val DIGIT_BITS: Int = 4

/** Those bits. */
private const val DIGIT_MASK: Int = 0x0F

/** The digits `Uri.encode` writes, in upper case. */
private const val HEX_DIGITS: String = "0123456789ABCDEF"

/** The signs `Uri.encode` leaves as they are, beside ASCII letters and digits (Android's `Uri.isAllowed`). */
private const val KEPT_SIGNS: String = "_-!.~'()*"

// What:     `BooleanArray(n) { code -> ... }` is a list of yes and no, filled by asking the lambda for each index.
// Why:      one look says whether an ASCII character is kept, instead of several comparisons.
//
// In TS you'd write (pseudocode):
// ```ts
// const KEPT = Array.from({ length: 128 }, (_, code) => /[A-Za-z0-9_\-!.~'()*]/.test(String.fromCharCode(code)));
// ```
/** Which ASCII characters stand in an address as they are. */
private val KEPT: BooleanArray = BooleanArray(TWO_BYTES) { code ->
    /** The character of this code. */
    val unit: Char = code.toChar()
    unit in 'a'..'z' || unit in 'A'..'Z' || unit in '0'..'9' || KEPT_SIGNS.indexOf(unit) >= 0
}

/** Characters of one escaped byte: the sign and two digits. */
private const val ESCAPE_LENGTH: Int = 3

/**
 * What:     `address` read from `from`: when it goes on with exactly what `Uri.encode` makes of `text` from
 *           `textFrom` up to `textTo` (a cut after a slash, never inside a pair), the answer is the place after that;
 *           otherwise -1. Half of a surrogate pair standing alone answers -1 as well,
 *           which `Uri.encode` writes as something else. `Int` is a 32-bit whole number.
 * Why:      "yes" means the address holds `text` there, written the way an address derived from it would be.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function encodedEnd(address: string, from: number, text: string): number
 * ```
 */
internal fun encodedEnd(address: String, from: Int, text: String, textFrom: Int = 0, textTo: Int = text.length): Int {
    /** Next character of the address. */
    var there: Int = from
    /** Next `Char` of the text. */
    var at: Int = textFrom
    while (at < textTo) {
        /** The unit at [at]. */
        val unit: Char = text[at]
        if (unit.code < TWO_BYTES) {
            // Nearly every character of a path: one byte, kept or escaped.
            if (!KEPT[unit.code]) {
                there = escapedEnd(address, there, unit.code)
                if (there < 0) {
                    return -1
                }
            } else {
                if (there >= address.length || address[there] != unit) {
                    return -1
                }
                there += 1
            }
            at += 1
            continue
        }
        // What:     `codePointAt` reads a whole character: a surrogate pair as one number, a lone half as itself.
        // Why:      the address escapes the bytes of the whole character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = text.codePointAt(at)!;
        // ```
        /** The whole character at [at]. */
        val point: Int = text.codePointAt(at)
        // What:     `Character.isSurrogate` is true for either half of a pair.
        // Why:      a half read as a character of its own stands alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (point >= 0xd800 && point <= 0xdfff) return -1;
        // ```
        if (point < FOUR_BYTES && Character.isSurrogate(point.toChar())) {
            return -1
        }
        at += Character.charCount(point)
        there = if (point < THREE_BYTES) {
            escapedEnd(
                address,
                escapedEnd(address, there, FIRST_OF_TWO or (point shr FOLLOWING_BITS)),
                following(point, 0),
            )
        } else if (point < FOUR_BYTES) {
            escapedEnd(
                address,
                escapedEnd(
                    address,
                    escapedEnd(address, there, FIRST_OF_THREE or (point shr (FOLLOWING_BITS * 2))),
                    following(point, 1),
                ),
                following(point, 0),
            )
        } else {
            escapedEnd(
                address,
                escapedEnd(
                    address,
                    escapedEnd(
                        address,
                        escapedEnd(address, there, FIRST_OF_FOUR or (point shr (FOLLOWING_BITS * ESCAPE_LENGTH))),
                        following(point, 2),
                    ),
                    following(point, 1),
                ),
                following(point, 0),
            )
        }
        if (there < 0) {
            return -1
        }
    }
    return there
}

/** A following byte of [point]: the six bits `later` groups from the end. */
private fun following(point: Int, later: Int): Int =
    FOLLOWING_MARK or ((point shr (FOLLOWING_BITS * later)) and FOLLOWING_MASK)

/** The place after the escape of `byte` at `at`, or -1 when something else stands there or `at` is already -1. */
private fun escapedEnd(address: String, at: Int, byte: Int): Int {
    if (at < 0 || at + ESCAPE_LENGTH > address.length || address[at] != '%' ||
        address[at + 1] != HEX_DIGITS[byte shr DIGIT_BITS] || address[at + 2] != HEX_DIGITS[byte and DIGIT_MASK]
    ) {
        return -1
    }
    return at + ESCAPE_LENGTH
}

/**
 * The number that stands from `from` to the end of `address`, written the plain way a 32-bit number is written back
 * (no sign, no leading zero), or -1.
 */
internal fun plainNumberFrom(address: String, from: Int): Int {
    /** Digits there. */
    val length: Int = address.length - from
    if (length < 1 || (length > 1 && address[from] == '0')) {
        return -1
    }
    // What:     `Long` is 64 bits, `Int` 32. `0L` is a `Long` zero.
    // Why:      a number too large for an `Int` must be seen, not wrap around to another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0;
    // ```
    /** The number so far. */
    var value = 0L
    for (at in from until address.length) {
        /** The unit there. */
        val unit: Char = address[at]
        if (unit !in '0'..'9') {
            return -1
        }
        value = value * DECIMAL + (unit - '0')
        if (value > Int.MAX_VALUE) {
            return -1
        }
    }
    return value.toInt()
}

/** The base of the numbers in an address. */
private const val DECIMAL: Int = 10
