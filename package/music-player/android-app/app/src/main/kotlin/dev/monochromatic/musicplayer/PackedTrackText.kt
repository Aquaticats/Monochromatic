// Text of a packed track list: many short byte strings in a few large blocks, and the encoding that keeps any
// Kotlin string whole. Not used by the app yet (step 2 of
// package/music-player/design/plan-a-million-tracks-on-android.md).
// In the order files use each other: PackedTrackText, PackedTrackAddressMatch, PackedTrackRows,
// PackedTrackOrder, PackedTracks, PackedTracksBuilder.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * What:     `const val` is a constant fixed when the program is built; `Int` is a 32-bit whole number
 *           (`Long`, `Short` and `Byte` are the other sizes). `shl` shifts bits left.
 * Why:      one block holds 64 KiB, so a place inside it fits in 16 bits of an entry's handle.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const TEXT_BLOCK_BYTES = 1 << 16;
 * ```
 */
private const val TEXT_BLOCK_BYTES: Int = 1 shl 16

/** How many low bits of a handle are the place inside a block. */
private const val OFFSET_BITS: Int = 16

/** Length written for an entry too long for two bytes; four more bytes then hold the real length. */
private const val LONG_ENTRY: Int = 0xFFFF

/** Bytes of a short entry's length. */
private const val SHORT_HEADER: Int = 2

/** Bytes of a long entry's length: the mark and four more. */
private const val LONG_HEADER: Int = 6

/** Bits one byte holds. */
private const val BYTE_BITS: Int = 8

/** All bits of one byte, to read a `Byte` (-128 to 127 in Kotlin) as 0 to 255. */
private const val BYTE_MASK: Int = 0xFF

/**
 * What:     a `class` with one value: the blocks. `Array<ByteArray>` is a fixed-length list of byte blocks
 *           (`ByteArray` is `Uint8Array`; a `List<Byte>` would hold an object per byte). `internal`
 *           keeps it inside the app.
 *           `private val` in the parentheses makes the constructor argument a read-only member.
 * Why:      reads entries written by [PackedTextWriter]. A handle is one `Int`: the block and the place in it,
 *           four bytes where a `String` object costs forty or more.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedText { constructor(private readonly blocks: Uint8Array[]) {} }
 * ```
 */
internal class PackedText(
    /** The blocks of entries. */
    val blocks: Array<ByteArray>,
    /** Bytes of the last block already taken, where a writer goes on. */
    val used: Int,
) {
    /**
     * What:     `fun name(arg: Type): Return` declares a method. `ushr` shifts bits right, filling with zeros.
     * Why:      the block an entry lies in.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * block(handle: number): Uint8Array { return this.blocks[handle >>> 16]; }
     * ```
     */
    fun block(handle: Int): ByteArray = blocks[handle ushr OFFSET_BITS]

    /** Where the entry's bytes begin inside its block, after its length. */
    fun start(handle: Int): Int {
        // What:     `and` keeps the low bits.
        // Why:      they are the place where the entry's length is written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = handle & 0xffff;
        // ```
        /** Where the length is written inside the block. */
        val at: Int = handle and LONG_ENTRY
        // What:     `if (...) a else b` is an expression here, like `cond ? a : b`.
        // Why:      a long entry has a longer length in front.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return short(handle) === 0xffff ? at + 6 : at + 2;
        // ```
        return if (short(block(handle), at) == LONG_ENTRY) at + LONG_HEADER else at + SHORT_HEADER
    }

    /** How many bytes the entry has. */
    fun length(handle: Int): Int {
        /** The entry's block. */
        val block: ByteArray = block(handle)
        /** Where the length is written. */
        val at: Int = handle and LONG_ENTRY
        /** The two-byte length, or the mark of a long one. */
        val first: Int = short(block, at)
        if (first != LONG_ENTRY) {
            return first
        }
        return (short(block, at + SHORT_HEADER) shl (BYTE_BITS + BYTE_BITS)) or short(block, at + SHORT_HEADER * 2)
    }

    /** A copy of the entry's bytes. */
    fun bytes(handle: Int): ByteArray {
        /** First byte of the entry. */
        val start: Int = start(handle)
        // What:     `copyOfRange(from, to)` is `slice`, the end not included.
        // Why:      the caller gets the entry alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return block.slice(start, start + length);
        // ```
        return block(handle).copyOfRange(start, start + length(handle))
    }

    /** Two bytes read as one number, the higher first. `or` joins bits, like `|`. */
    private fun short(block: ByteArray, at: Int): Int =
        ((block[at].toInt() and BYTE_MASK) shl BYTE_BITS) or (block[at + 1].toInt() and BYTE_MASK)
}

/**
 * Appends entries to blocks. One thread writes; an entry never moves once written, so a [PackedText] taken
 * earlier stays right while later entries are added.
 */
internal class PackedTextWriter {
    // What:     `ArrayList<ByteArray>()` is a growable list, a JS array.
    // Why:      a new block is added when one is full; no old bytes are copied, as one growing block would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private blocks: Uint8Array[] = [];
    // ```
    /** Every block written so far; the last one is being filled. */
    private val blocks = ArrayList<ByteArray>()

    // What:     `var` may be assigned again, like `let`.
    // Why:      the bytes of the last block already taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private used = 0;
    // ```
    /** Bytes of the last block already taken. */
    private var used: Int = 0

    /** Writes one entry and returns its handle. */
    fun add(entry: ByteArray): Int {
        /** Where the entry's bytes go. */
        val handle: Int = reserve(entry.size)
        // What:     `copyInto(target, at)` writes this array into another, like `target.set(entry, at)`.
        // Why:      the entry's bytes follow its length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // block.set(entry, start);
        // ```
        entry.copyInto(blocks.last(), reservedAt)
        return handle
    }

    /**
     * Writes `text` from `from` up to `to` as one entry, the bytes [packText] would make of that part, and returns
     * its handle. No part of the string is copied out first: a listing writes a name for each of its rows.
     */
    fun addText(text: String, from: Int, to: Int): Int {
        /** Room the longest outcome needs. */
        val most: Int = (to - from) * MOST_BYTES_PER_CHAR
        if (written.size < most) {
            written = ByteArray(most)
        }
        /** Bytes of the entry. */
        val size: Int = packInto(text, from, to, written, 0)
        /** Where they go. */
        val handle: Int = reserve(size)
        written.copyInto(blocks.last(), reservedAt, 0, size)
        return handle
    }

    /** Room [addText] encodes into before it knows the length, kept from one entry to the next. */
    private var written: ByteArray = ByteArray(0)

    /** Where in the last block the bytes of the entry reserved last begin. */
    private var reservedAt: Int = 0

    /**
     * Takes room for an entry of `size` bytes, writes its length, and returns its handle; [reservedAt] then says
     * where its bytes go.
     */
    private fun reserve(size: Int): Int {
        /** Bytes the length needs. */
        val header: Int = if (size < LONG_ENTRY) SHORT_HEADER else LONG_HEADER
        /** Bytes the entry takes with its length. */
        val needed: Int = header + size
        // What:     `isEmpty()` and `last()` ask the list; `||` is as in TS.
        // Why:      an entry lies in one block. One longer than a block gets a block of its own, at place 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!blocks.length || used + needed > blocks.at(-1).length) blocks.push(new Uint8Array(size));
        // ```
        if (blocks.isEmpty() || used + needed > blocks.last().size) {
            blocks.add(ByteArray(maxOf(TEXT_BLOCK_BYTES, needed)))
            used = 0
        }
        /** The block written to. */
        val block: ByteArray = blocks.last()
        /** Handle: the block's number above the place in it. */
        val handle: Int = ((blocks.size - 1) shl OFFSET_BITS) or used
        if (header == SHORT_HEADER) {
            putShort(block, used, size)
        } else {
            putShort(block, used, LONG_ENTRY)
            putShort(block, used + SHORT_HEADER, size ushr (BYTE_BITS + BYTE_BITS))
            putShort(block, used + SHORT_HEADER * 2, size)
        }
        reservedAt = used + header
        used += needed
        return handle
    }

    // What:     `toTypedArray()` copies the list into a fixed array; the blocks themselves are not copied.
    // Why:      a reader on another thread never sees the list grow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text(): PackedText { return new PackedText([...this.blocks]); }
    // ```
    /** What has been written so far, for reading. */
    fun text(): PackedText = PackedText(blocks.toTypedArray(), used)

    /**
     * Makes this unused writer go on where [written] ends. The full blocks are shared and the last is copied, so
     * the text [written] reads is never written again.
     */
    fun continueFrom(written: PackedText) {
        check(blocks.isEmpty()) { "a writer that holds text already cannot go on from another" }
        blocks.addAll(written.blocks)
        if (blocks.isNotEmpty()) {
            blocks[blocks.size - 1] = blocks.last().copyOf()
        }
        used = written.used
    }

    /** Writes a number's low two bytes, the higher first. `.toByte()` keeps the low eight bits. */
    private fun putShort(block: ByteArray, at: Int, value: Int) {
        block[at] = (value ushr BYTE_BITS).toByte()
        block[at + 1] = value.toByte()
    }
}

/** First code point that takes two bytes. */
private const val TWO_BYTES_FROM: Int = 0x80

/** First code point that takes three bytes. */
private const val THREE_BYTES_FROM: Int = 0x800

/** First code point that takes four bytes. */
private const val FOUR_BYTES_FROM: Int = 0x10000

/** Bits of a code point each following byte holds. */
private const val SIXBITS: Int = 6

/** The six low bits. */
private const val SIX_MASK: Int = 0x3F

/** Top bits of a following byte. */
private const val FOLLOWING: Int = 0x80

/** Top bits of the first byte of two. */
private const val LEAD_TWO: Int = 0xC0

/** Top bits of the first byte of three. */
private const val LEAD_THREE: Int = 0xE0

/** Top bits of the first byte of four. */
private const val LEAD_FOUR: Int = 0xF0

/** Most bytes one `Char` of a string can need. */
internal const val MOST_BYTES_PER_CHAR: Int = 3

/**
 * What:     turns a string into bytes like UTF-8, except that half of a surrogate pair standing alone is written
 *           as three bytes of its own instead of being replaced. A Kotlin `Char` is a 16-bit unit like a JS string's.
 * Why:      a provider may give a name that is no valid text. `encodeToByteArray()` turns such a half into `?`,
 *           and the row would then differ from its track. Byte order stays code point order, which is the order
 *           the app sorts paths by.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function packText(text: string): Uint8Array // "WTF-8"
 * ```
 */
internal fun packText(text: String): ByteArray {
    /** Room for the longest outcome. */
    val out = ByteArray(text.length * MOST_BYTES_PER_CHAR)
    /** Bytes written. */
    val size: Int = packInto(text, 0, text.length, out, 0)
    // What:     `copyOf(size)` is a copy cut to `size`.
    // Why:      drop the unused room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out.slice(0, size);
    // ```
    return out.copyOf(size)
}

/**
 * Writes the bytes of the part of `text` from `from` up to `to` into `out`, beginning at `start`. The part must not
 * cut a surrogate pair in two; a path cut at a slash never does. Answers where the next byte goes.
 */
internal fun packInto(text: String, from: Int, to: Int, out: ByteArray, start: Int): Int {
    /** Next byte to write. */
    var size: Int = start
    /** Next `Char` to read. */
    var at: Int = from
    while (at < to) {
        /** The unit at [at]. */
        val unit: Int = text[at].code
        // Most characters of a path are one byte, and need no look at what follows them.
        if (unit < TWO_BYTES_FROM) {
            out[size++] = unit.toByte()
            at += 1
            continue
        }
        // What:     `codePointAt` reads a whole character: a surrogate pair as one number, a lone half as itself.
        // Why:      a pair must become the four bytes of its character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = text.codePointAt(at)!;
        // ```
        /** The whole character at [at]. */
        val point: Int = text.codePointAt(at)
        at += Character.charCount(point)
        if (point < THREE_BYTES_FROM) {
            out[size++] = (LEAD_TWO or (point shr SIXBITS)).toByte()
            out[size++] = (FOLLOWING or (point and SIX_MASK)).toByte()
        } else if (point < FOUR_BYTES_FROM) {
            out[size++] = (LEAD_THREE or (point shr (SIXBITS * 2))).toByte()
            out[size++] = (FOLLOWING or ((point shr SIXBITS) and SIX_MASK)).toByte()
            out[size++] = (FOLLOWING or (point and SIX_MASK)).toByte()
        } else {
            out[size++] = (LEAD_FOUR or (point shr (SIXBITS * MOST_BYTES_PER_CHAR))).toByte()
            out[size++] = (FOLLOWING or ((point shr (SIXBITS * 2)) and SIX_MASK)).toByte()
            out[size++] = (FOLLOWING or ((point shr SIXBITS) and SIX_MASK)).toByte()
            out[size++] = (FOLLOWING or (point and SIX_MASK)).toByte()
        }
    }
    return size
}

/** The string [packText] made the bytes between [from] and [to] of. */
internal fun unpackText(bytes: ByteArray, from: Int, to: Int): String {
    // What:     `CharArray` is a block of 16-bit units; a string is made from it at the end.
    // Why:      no more units than bytes can come out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: string[] = [];
    // ```
    /** The units of the string being read back. */
    val out = CharArray(to - from)
    /** Units written. */
    val size: Int = unpackInto(bytes, from, to, out, 0)
    // What:     `String(chars, start, length)` builds a string from part of the block.
    // Why:      the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out.join("");
    // ```
    return String(out, 0, size)
}

/**
 * Reads the bytes between `from` and `to` back into `out`, beginning at `start`, and returns where the next unit
 * goes. A path is two pieces and is made into one string from one block of units.
 */
internal fun unpackInto(bytes: ByteArray, from: Int, to: Int, out: CharArray, start: Int): Int {
    /** Next unit to write. */
    var size: Int = start
    /** Next byte to read. */
    var at: Int = from
    while (at < to) {
        /** First byte of the character, 0 to 255. */
        val lead: Int = bytes[at].toInt() and BYTE_MASK
        if (lead < TWO_BYTES_FROM) {
            out[size++] = lead.toChar()
            at += 1
            continue
        }
        /** Bytes of the character. */
        val count: Int = if (lead < LEAD_THREE) {
            2
        } else if (lead < LEAD_FOUR) {
            MOST_BYTES_PER_CHAR
        } else {
            MOST_BYTES_PER_CHAR + 1
        }
        /** The code point, begun with the first byte's own bits. */
        var point: Int = lead and (SIX_MASK shr (count - 1))
        for (next in at + 1 until at + count) {
            point = (point shl SIXBITS) or (bytes[next].toInt() and SIX_MASK)
        }
        at += count
        // What:     `Character.toChars(point, out, size)` writes the one or two units of a code point
        //           and returns how many.
        // Why:      a character above the first 65,536 is a surrogate pair again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push(String.fromCodePoint(point));
        // ```
        size += Character.toChars(point, out, size)
    }
    return size
}
