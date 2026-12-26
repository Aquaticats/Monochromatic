// Counting and stand-in stream helpers shared by the kept-list probe and the kept-list piece tests.

// What:     `package dev.monochromatic.musicplayer` places these helpers beside the list's tests.
// Why:      the kept list's file class is internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Uri` is Android's parsed address type.
// Why:      the shared synthetic rows build track addresses the way the pieces test does.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `DocumentsContract` builds a document address from a tree and an id.
// Why:      the shared synthetic rows are shaped like a provider's addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract

// What:     `InputStream` is the base type of a byte source the test wraps.
// Why:      the counting input stream passes every read to a real file stream.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Readable {}
// ```
import java.io.InputStream

// What:     `OutputStream` is the base type of a byte sink the test wraps.
// Why:      the counting and cutting output streams pass writes to a real file stream.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Writable {}
// ```
import java.io.OutputStream

/** Nonce bytes a real AES-256-GCM seal puts before a piece's clear bytes. */
private const val STAND_IN_NONCE_BYTES: Int = 12

/** Tag bytes a real AES-256-GCM seal puts after a piece's clear bytes. */
private const val STAND_IN_TAG_BYTES: Int = 16

/** Bytes a real seal adds to one piece. */
internal const val STAND_IN_SEAL_BYTES: Int = STAND_IN_NONCE_BYTES + STAND_IN_TAG_BYTES

/** Opens and reads a stream, counting the opens, writes/reads and bytes that pass through it. */
internal class CountedIo {
    /** Files opened through the measured seam. */
    var opens: Int = 0

    /** Write calls made through the measured seam. */
    var writes: Int = 0

    /** Read calls made through the measured seam. */
    var reads: Int = 0

    /** Bytes written or read through the measured seam. */
    var bytes: Long = 0L
}

/** A stand-in seal with the exact size change of the AES-256-GCM seal the app uses. */
internal fun standInSeal(clear: ByteArray): ByteArray {
    /** Bytes the sealed piece carries: a stand-in nonce, the clear bytes and a stand-in tag. */
    val sealed = ByteArray(clear.size + STAND_IN_SEAL_BYTES)
    clear.copyInto(sealed, STAND_IN_NONCE_BYTES)
    return sealed
}

/** A stand-in open that reverses [standInSeal]. */
internal fun standInUnseal(sealed: ByteArray): ByteArray? {
    if (sealed.size < STAND_IN_SEAL_BYTES) {
        return null
    }
    return sealed.copyOfRange(STAND_IN_NONCE_BYTES, sealed.size - STAND_IN_TAG_BYTES)
}

/** An input stream that counts every read and its bytes before passing it on. */
internal class CountingInput(
    /** Stream that really reads the file. */
    private val inner: InputStream,
    /** Counts shared with the measured call. */
    private val io: CountedIo,
) : InputStream() {
    override fun read(): Int {
        /** One byte's value, or -1 at the end. */
        val value: Int = inner.read()
        if (value >= 0) {
            io.reads += 1
            io.bytes += 1L
        }
        return value
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        /** Bytes the inner stream answered, or -1 at the end. */
        val read: Int = inner.read(buffer, offset, length)
        if (read > 0) {
            io.reads += 1
            io.bytes += read.toLong()
        }
        return read
    }

    override fun close() = inner.close()
}

/** An output stream that counts every write and its bytes before passing it on. */
internal class CountingOutput(
    /** Stream that really writes the file. */
    private val inner: OutputStream,
    /** Counts shared with the measured call. */
    private val io: CountedIo,
) : OutputStream() {
    override fun write(byte: Int) {
        io.writes += 1
        io.bytes += 1L
        inner.write(byte)
    }

    override fun write(buffer: ByteArray, offset: Int, length: Int) {
        if (length > 0) {
            io.writes += 1
            io.bytes += length.toLong()
        }
        inner.write(buffer, offset, length)
    }

    override fun close() = inner.close()
}

/** Appends [value] as [width] decimal digits, padding with zeroes on the left. */
internal fun appendPadded(builder: StringBuilder, value: Int, width: Int) {
    /** Place value of the leftmost digit. */
    var divisor: Int = 1
    /** Digits placed so far. */
    var placed: Int = 1
    while (placed < width) {
        divisor *= 10
        placed += 1
    }
    /** Digits of [value] still to place. */
    var left: Int = value
    while (divisor > 0) {
        // `digit` is this place's decimal digit, from 0 to 9.
        /** This place's decimal digit. */
        val digit: Int = left / divisor
        builder.append(('0' + digit))
        left -= digit * divisor
        divisor /= 10
    }
}

/** A list of a million rows that makes each pair when it is asked, so the test holds no strings of its own. */
internal class SyntheticRows(private val count: Int, private val folder: String) : AbstractList<Pair<String, String>>() {
    /** The folder parsed once for the whole list. */
    private val tree: Uri = Uri.parse(folder)

    override val size: Int get() = count

    override fun get(index: Int): Pair<String, String> {
        /** Builds this row's document id without a formatter's temporary objects. */
        val id = StringBuilder("document-")
        appendPadded(id, index, 8)
        /** Builds this row's display path. */
        val path = StringBuilder("Artist ")
        appendPadded(path, index / 120, 4)
        path.append("/Album ")
        appendPadded(path, index / 12 % 10, 2)
        path.append("/Song ")
        appendPadded(path, index, 8)
        path.append(".flac")
        return DocumentsContract.buildDocumentUriUsingTree(tree, id.toString()).toString() to path.toString()
    }
}
