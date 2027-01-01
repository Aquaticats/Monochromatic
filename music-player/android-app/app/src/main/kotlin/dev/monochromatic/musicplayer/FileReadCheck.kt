// What: the package line; see any file of this folder.
// Why:  the sweep calls this without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword: the folder and the module system do this.
// ```
package dev.monochromatic.musicplayer

// What: `Context` is the app's handle to the system.
// Why:  opening a content address goes through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: node:fs needs no handle.
// ```
import android.content.Context

// What: Android's parsed content address.
// Why:  the file is named by one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: URL
// ```
import android.net.Uri

// What: an open file descriptor as Android hands it out.
// Why:  the file is read through the same kind of handle the decoder gets.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FileHandle } from 'node:fs/promises';
// ```
import android.os.ParcelFileDescriptor

// What: Android's system log.
// Why:  a file that could not be read through says why here.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: console.warn
// ```
import android.util.Log

// What: a byte stream over a descriptor.
// Why:  reading it to its end is the check.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createReadStream } from 'node:fs';
// ```
import java.io.FileInputStream

// What: the JDK type of any stream of bytes.
// Why:  the reading is tried with streams that stall or are slow.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Readable } from 'node:stream';
// ```
import java.io.InputStream

// What: work whose result can be waited for, run on a thread of choice.
// Why:  the wait for it has a limit.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Promise
// ```
import java.util.concurrent.FutureTask

// What: the unit a JDK wait is given in.
// Why:  the limit is in milliseconds.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: timeouts are milliseconds
// ```
import java.util.concurrent.TimeUnit

// What: a whole number that several threads may read and add to safely.
// Why:  the waiting thread watches how far the reading thread has come.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a number; one thread needs nothing more.
// ```
import java.util.concurrent.atomic.AtomicLong

// What: a yes or no that several threads may read and set safely.
// Why:  the waiting thread tells the reading thread to stop.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a boolean.
// ```
import java.util.concurrent.atomic.AtomicBoolean

// What: the JDK exception a limited wait throws when the time is up.
// Why:  each time it comes, the check looks whether bytes still arrive.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: AbortSignal.timeout rejects with a TimeoutError.
// ```
import java.util.concurrent.TimeoutException

/** How many bytes one read asks for. */
private const val READ_BYTES: Int = 64 * 1024

/**
 * Whether the file at [uri] can be read to its end now. Asked only after its measuring failed: a file that
 * can be was read and could not be decoded, and any other failure (access taken away, a provider that does not
 * answer, a drive that gives read errors) says nothing about the file.
 *
 * A slow file that still delivers is read to its end: the limit is on the time without a byte, not on the whole.
 */
internal fun fileWasReadWhole(context: Context, uri: Uri): Boolean =
    try {
        /** The file, opened within the limit of any opening. */
        val descriptor: ParcelFileDescriptor = LimitedProviderCalls.call(
            uri = uri.toString(),
            discard = { late: ParcelFileDescriptor? -> late?.close() },
        ) { context.contentResolver.openFileDescriptor(uri, "r") }
            ?: throw FileNotReached("$uri was not handed out")
        // What: `use` closes the descriptor when the block ends, like `finally`.
        descriptor.use { open -> readsToItsEnd(open) }
    } catch (expectedFailure: Exception) {
        Log.w("FileReadCheck", "$uri could not be read through", expectedFailure)
        false
    }

/** Reads [descriptor] to its end and says whether all of the file came. */
private fun readsToItsEnd(descriptor: ParcelFileDescriptor): Boolean {
    /** Bytes the stream gave, or null when it stopped giving any. */
    val whole: Long = bytesUntilTheEnd(FileInputStream(descriptor.fileDescriptor)) ?: return false
    // A provider that stopped half way ends the stream early; a pipe has no size to compare.
    if (descriptor.statSize >= 0 && whole < descriptor.statSize) {
        return false
    }
    // What: a pipe whose other end failed says so only when asked.
    if (descriptor.canDetectErrors()) {
        descriptor.checkError()
    }
    return true
}

/**
 * Reads [input] to its end on a thread of its own and returns how many bytes came, or null when
 * [LimitedProviderCalls.limitMs] passed without a byte. A read error is thrown.
 */
internal fun bytesUntilTheEnd(input: InputStream): Long? {
    /** Bytes read so far. */
    val delivered = AtomicLong(0)
    /** Set once the wait is over, so the reader asks for no further byte: its descriptor is closed then. */
    val givenUp = AtomicBoolean(false)
    // What: `FutureTask` is work with a waitable result; the thread below runs it.
    // Why:  the reading thread may block for good, and this one must not.
    /** The reading, with the number of bytes as its result. */
    val reading = FutureTask<Long> {
        /** Where each read puts its bytes, which are looked at by nobody. */
        val buffer = ByteArray(READ_BYTES)
        while (!givenUp.get()) {
            /** Bytes of this read, or a negative number at the end. */
            val count: Int = input.read(buffer)
            if (count < 0) {
                break
            }
            delivered.addAndGet(count.toLong())
        }
        delivered.get()
    }
    Thread(reading, "file-read-check").apply { isDaemon = true }.start()
    /** Bytes that had arrived when the last wait ended. */
    var seen = 0L
    while (true) {
        try {
            return reading.get(LimitedProviderCalls.limitMs, TimeUnit.MILLISECONDS)
        } catch (late: TimeoutException) {
            if (delivered.get() == seen) {
                Log.w("FileReadCheck", "no byte for ${LimitedProviderCalls.limitMs} ms; the read is given up", late)
                givenUp.set(true)
                return null
            }
            seen = delivered.get()
        }
    }
}
