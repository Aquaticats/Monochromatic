// Measures what the kept list of a million rows costs in time and heap, split into digest, clear write, sealed
// write, clear read and sealed read. It runs only when MUSIC_PLAYER_HELD_LIST_PROBE names a results file.

// What:     `package dev.monochromatic.musicplayer` places the probe beside the kept list it measures.
// Why:      the list's file class and its helpers are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `File` names a path on disk.
// Why:      the probe writes its results line and temporary list files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from 'node:fs';
// ```
import java.io.File

// What:     `DataInputStream` reads the little fields of one piece back.
// Why:      the read-step timing walks the same framed pieces the app reads.
//
// In TS you'd write (pseudocode):
// ```ts
// // DataView over a byte array
// ```
import java.io.DataInputStream

// What:     `FileInputStream` reads the list file itself for the read-step timing.
// Why:      the timing reads the real written file, not a copy in memory.
//
// In TS you'd write (pseudocode):
// ```ts
// import { open } from 'node:fs/promises';
// ```
import java.io.FileInputStream

// What:     `Uri` parses the folder's tree address.
// Why:      the read-step timing builds track addresses from it as the app does.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `DocumentsContract` builds a track address from a tree and document id.
// Why:      this is the address step the read split measures.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract

// What:     `ByteBuffer` reads big-endian lengths and headers from bytes.
// Why:      the probe's own framing walk reads the four-byte piece lengths.
//
// In TS you'd write (pseudocode):
// ```ts
// const view = new DataView(bytes.buffer);
// ```
import java.nio.ByteBuffer

// What:     `MessageDigest` computes the SHA-256 digest.
// Why:      the read-step timing times feeding each row's id and path into it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from 'node:crypto';
// ```
import java.security.MessageDigest

// What:     `InputStream` is a source of bytes the probe times.
// Why:      the read-side seam wraps one to measure time inside the file stream.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Readable {}
// ```
import java.io.InputStream

// What:     `OutputStream` is a sink for bytes the probe times.
// Why:      the write-side seam wraps one to measure time inside the file stream.
//
// In TS you'd write (pseudocode):
// ```ts
// interface Writable {}
// ```
import java.io.OutputStream

// What:     `Cipher` is the JVM's implementation of a named encryption transformation.
// Why:      a sealed piece is imitated with AES-256-GCM, the cipher the phone's private cache uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createCipheriv } from 'node:crypto';
// ```
import javax.crypto.Cipher

// What:     `GCMParameterSpec` carries a GCM nonce and tag length to a cipher.
// Why:      the seal writes a random 12-byte nonce before the ciphertext and a 16-byte tag after it.
//
// In TS you'd write (pseudocode):
// ```ts
// // { iv: nonce, authTagLength: 16 }
// ```
import javax.crypto.spec.GCMParameterSpec

// What:     `SecretKeySpec` turns raw bytes into an AES key.
// Why:      the probe has a fixed 32-byte key, not the phone's key store.
//
// In TS you'd write (pseudocode):
// ```ts
// // crypto.createSecretKey(bytes)
// ```
import javax.crypto.spec.SecretKeySpec

// What:     `SecureRandom` draws the random nonce of each piece.
// Why:      every piece needs a fresh nonce, as the real seal gives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { randomBytes } from 'node:crypto';
// ```
import java.security.SecureRandom

// What:     `assertEquals` compares the row count written with the row count read.
// Why:      the probe must not report a list that came back short.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` checks that the list was written.
// Why:      a failed write would make the later steps measure nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `assumeTrue` skips the probe when no results file is named.
// Why:      the probe takes time and runs only when asked.
//
// In TS you'd write (pseudocode):
// ```ts
// test.skipIf(condition)
// ```
import org.junit.Assume.assumeTrue

// What:     `Test` marks the measured case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `RunWith` picks the test runner.
// Why:      document addresses need Android classes under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs Android classes on the JVM.
// Why:      `Uri` and `DocumentsContract` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** Rows the warm-up uses before the measured million. */
private const val WARM_ROWS: Int = 10_000

/** Rows the measured list holds. */
private const val MILLION: Int = 1_000_000

/** Folder address the invented rows belong to. */
private const val PROBE_FOLDER: String = "content://dev.probe.files.docs/tree/probe"

/** Bytes of one AES-256-GCM nonce. */
private const val NONCE_BYTES: Int = 12

/** Bits of one AES-256-GCM authentication tag. */
private const val TAG_BITS: Int = 128

/** Bytes in one AES-256 key. */
private const val KEY_BYTES: Int = 32

/** Bytes of the heap in one MiB. */
private const val MIB: Long = 1024L * 1024L

/** Thread processor time in nanoseconds, reached by name as [liveHeapBytes] is. */
private fun threadNanos(): Long {
    val threads: Any = Class.forName("java.lang.management.ManagementFactory")
        .getMethod("getThreadMXBean")
        .invoke(null)!!
    return Class.forName("java.lang.management.ThreadMXBean")
        .getMethod("getCurrentThreadCpuTime")
        .invoke(threads) as Long
}

/** Bytes the JVM currently has in use, including what a collection has not taken yet. */
private fun usedHeapBytes(): Long {
    val runtime: Runtime = Runtime.getRuntime()
    return runtime.totalMemory() - runtime.freeMemory()
}

/** Watches the heap in use on a side thread so the highest point of a step is seen. */
private class HeapWatch {
    /** Whether the watcher still samples. */
    @Volatile
    private var running: Boolean = false

    /** Highest heap in use seen. */
    @Volatile
    var peak: Long = 0L

    /** The thread that samples every few milliseconds. */
    private val thread: Thread = Thread {
        while (running) {
            val now: Long = usedHeapBytes()
            if (now > peak) {
                peak = now
            }
            try {
                Thread.sleep(5L)
            } catch (ended: InterruptedException) {
                return@Thread
            }
        }
    }.also { it.isDaemon = true }

    /** Starts sampling from the heap's present use. */
    fun start() {
        peak = usedHeapBytes()
        running = true
        thread.start()
    }

    /** Stops sampling and answers the highest use seen. */
    fun stop(): Long {
        running = false
        thread.interrupt()
        thread.join()
        return peak
    }
}

/** Output stream that adds the nanoseconds its writes took to [nanos]. */
private class TimedOutput(
    /** Stream that really writes the file. */
    private val inner: OutputStream,
    /** One place holding the elapsed copy's value for the caller to read. */
    private val nanos: LongArray,
) : OutputStream() {
    override fun write(byte: Int) {
        val began: Long = System.nanoTime()
        inner.write(byte)
        nanos[0] += System.nanoTime() - began
    }

    override fun write(buffer: ByteArray, offset: Int, length: Int) {
        if (length > 0) {
            val began: Long = System.nanoTime()
            inner.write(buffer, offset, length)
            nanos[0] += System.nanoTime() - began
        }
    }

    override fun close() = inner.close()
}

/** Input stream that adds the nanoseconds its reads took to [nanos]. */
private class TimedInput(
    /** Stream that really reads the file. */
    private val inner: InputStream,
    /** One place holding the elapsed copy's value for the caller to read. */
    private val nanos: LongArray,
) : InputStream() {
    override fun read(): Int {
        val began: Long = System.nanoTime()
        val value: Int = inner.read()
        nanos[0] += System.nanoTime() - began
        return value
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        val began: Long = System.nanoTime()
        val read: Int = inner.read(buffer, offset, length)
        nanos[0] += System.nanoTime() - began
        return read
    }

    override fun close() = inner.close()
}

/** AES-256-GCM sealing with the same 12-byte nonce and 16-byte tag layout as the app's private cache. */
private class SealingCipher {
    /** Fixed 32-byte key standing for the private cache's key. */
    private val key: SecretKeySpec = SecretKeySpec(ByteArray(KEY_BYTES) { index -> (index * 7 + 3).toByte() }, "AES")

    /** Draws each piece's nonce. */
    private val random: SecureRandom = SecureRandom()

    /** One cipher instance, initialized again for every piece. */
    private val cipher: Cipher = Cipher.getInstance("AES/GCM/NoPadding")

    /** Seals [clear] as nonce followed by ciphertext and tag. */
    fun seal(clear: ByteArray): ByteArray {
        val nonce = ByteArray(NONCE_BYTES)
        random.nextBytes(nonce)
        cipher.init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(TAG_BITS, nonce))
        val body: ByteArray = cipher.doFinal(clear)
        val out = ByteArray(NONCE_BYTES + body.size)
        nonce.copyInto(out, 0)
        body.copyInto(out, NONCE_BYTES)
        return out
    }

    /** Opens [sealed] back to its clear bytes, or null when its tag does not check. */
    fun unseal(sealed: ByteArray): ByteArray? {
        if (sealed.size < NONCE_BYTES + TAG_BITS / 8) {
            return null
        }
        return try {
            val nonce = sealed.copyOfRange(0, NONCE_BYTES)
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(TAG_BITS, nonce))
            cipher.doFinal(sealed, NONCE_BYTES, sealed.size - NONCE_BYTES)
        } catch (refused: java.security.GeneralSecurityException) {
            null
        }
    }
}

/** Four bytes of a piece's length prefix. */
private const val PROBE_PIECE_LENGTH_BYTES: Int = 4

/** Four bytes spelling the clear file marker. */
private const val PROBE_CLEAR_FILE_MAGIC: Int = 0x4D48_4C55

/** Reads exactly [size] bytes for the probe's framing walk, or null at the file's end. */
private fun readOrEndProbe(input: InputStream, size: Int): ByteArray? {
    val buffer = ByteArray(size)
    var read = 0
    while (read < size) {
        val got = input.read(buffer, read, size - read)
        if (got < 0) {
            if (read == 0) {
                return null
            }
            throw java.io.EOFException("the probe's read ended inside a piece")
        }
        read += got
    }
    return buffer
}

/** Counts the kept list of a million invented rows written and read back, split by step. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderHeldListProbeTest {
    /** Results file named by the environment, or empty when the probe is not asked for. */
    private val report: String = System.getenv("MUSIC_PLAYER_HELD_LIST_PROBE") ?: ""

    /** Appends one line to the results file. */
    private fun say(line: String) {
        File(report).appendText(line + "\n")
    }

    /** Runs [block] once and reports its time, allocation and heap in use. */
    private inline fun <T> measured(name: String, block: () -> T): T {
        System.gc()
        Thread.sleep(100L)
        /** Live bytes before the step. */
        val liveBefore: Long = liveHeapBytes()
        /** Bytes allocated on this thread before the step. */
        val allocatedBefore: Long = allocatedSoFar()
        /** Watches the heap's highest use during the step. */
        val watch = HeapWatch()
        watch.start()
        /** Wall time when the step began, in nanoseconds. */
        val began: Long = System.nanoTime()
        /** Processor time when the step began, in nanoseconds. */
        val cpuBegan: Long = threadNanos()
        /** What the step answered. */
        val answer: T = block()
        /** Wall time the step took, in milliseconds. */
        val elapsedMs: Long = (System.nanoTime() - began) / 1_000_000L
        /** Processor time the step took, in milliseconds. */
        val cpuMs: Long = (threadNanos() - cpuBegan) / 1_000_000L
        /** Highest heap in use during the step, in bytes. */
        val peak: Long = watch.stop()
        /** Bytes allocated on this thread during the step. */
        val allocated: Long = allocatedSoFar() - allocatedBefore
        System.gc()
        Thread.sleep(100L)
        /** Live bytes after the step. */
        val liveAfter: Long = liveHeapBytes()
        say(
            "step=$name ms=$elapsedMs cpuMs=$cpuMs allocMB=${allocated / MIB} " +
                "peakHeapMB=${(peak - liveBefore) / MIB} liveDeltaKB=${(liveAfter - liveBefore) / 1024L}",
        )
        return answer
    }

    /** Warms the JIT and the file classes over a small list so the million-row figures are not class loading. */
    private fun warmUp() {
        val directory = File(java.nio.file.Files.createTempDirectory("held-probe-warm").toFile().absolutePath)
        val rows = SyntheticRows(WARM_ROWS, PROBE_FOLDER)
        val files = MusicFolderHeldListFiles(directory, seal = { it }, unseal = { it })
        digestOf(rows)
        assertTrue(files.write(PROBE_FOLDER, rows, sealed = true))
        assertEquals(WARM_ROWS, files.read(PROBE_FOLDER).tracks.size)
        directory.deleteRecursively()
    }

    /**
     * Walks one sealed file as the reader does, timing pieces, readUTF, the address, the packed row and the digest.
     * [style] is "uri" for building the address and taking it apart again, or "direct" for the stored row.
     */
    private fun readSplit(size: Int, directory: File, cipher: SealingCipher, style: String) {
        /** The file written in this run. */
        val file: File = directory.listFiles()!!.first { file -> !file.name.endsWith(".next") }
        /** The tree address parsed once. */
        val tree: Uri = Uri.parse(PROBE_FOLDER)
        /** Text every track address begins with. */
        val base: String = DocumentsContract.buildDocumentUriUsingTree(tree, "x").toString().removeSuffix("x")
        /** Packed rows built the way the style builds them. */
        val builder = PackedTracksBuilder()
        builder.knowsUnit(PROBE_FOLDER)
        /** Hash fed with each row as the reader feeds it. */
        val digest: MessageDigest = MessageDigest.getInstance("SHA-256")
        /** Nanoseconds spent reading and opening each framed piece. */
        var piecesNanos = 0L
        /** Nanoseconds spent in the two readUTF calls of each row. */
        var readUtfNanos = 0L
        /** Nanoseconds spent building each full address. */
        var addressNanos = 0L
        /** Nanoseconds spent adding each row to the packed columns. */
        var packNanos = 0L
        /** Nanoseconds spent feeding each row into the digest. */
        var digestNanos = 0L
        /** Rows walked. */
        var rowsRead = 0
        FileInputStream(file).use { input ->
            var prefixBytes: ByteArray = readOrEndProbe(input, PROBE_PIECE_LENGTH_BYTES)!!
            while (true) {
                val pieceBegan: Long = System.nanoTime()
                val length: Int = ByteBuffer.wrap(prefixBytes).getInt()
                val framed: ByteArray = readOrEndProbe(input, length) ?: break
                val clear: ByteArray = cipher.unseal(framed) ?: error("a held list piece did not open")
                piecesNanos += System.nanoTime() - pieceBegan
                DataInputStream(clear.inputStream()).use { data ->
                    data.readInt()
                    data.readLong()
                    data.readInt()
                    data.readInt()
                    val here: Int = data.readInt()
                    data.readByte()
                    repeat(here) {
                        val utfBegan: Long = System.nanoTime()
                        val id: String = data.readUTF()
                        val path: String = data.readUTF()
                        readUtfNanos += System.nanoTime() - utfBegan
                        if (style == "uri") {
                            val addressBegan: Long = System.nanoTime()
                            val uri: String = DocumentsContract.buildDocumentUriUsingTree(tree, id).toString()
                            addressNanos += System.nanoTime() - addressBegan
                            val packBegan: Long = System.nanoTime()
                            builder.add(uri = uri, displayPath = path, sizeBytes = 0L, modifiedMs = 0L)
                            packNanos += System.nanoTime() - packBegan
                        } else {
                            val packBegan: Long = System.nanoTime()
                            builder.addStored(base = base, documentId = id, displayPath = path)
                            packNanos += System.nanoTime() - packBegan
                        }
                        val digestBegan: Long = System.nanoTime()
                        feedDigest(digest = digest, documentId = id, path = path)
                        digestNanos += System.nanoTime() - digestBegan
                        rowsRead += 1
                    }
                }
                val nextBegan: Long = System.nanoTime()
                prefixBytes = readOrEndProbe(input, PROBE_PIECE_LENGTH_BYTES) ?: break
                piecesNanos += System.nanoTime() - nextBegan
            }
        }
        say(
            "read-split-$style size=$size piecesMs=${piecesNanos / 1_000_000L} readUtfMs=${readUtfNanos / 1_000_000L} " +
                "addressMs=${addressNanos / 1_000_000L} packMs=${packNanos / 1_000_000L} " +
                "digestMs=${digestNanos / 1_000_000L} rows=$rowsRead",
        )
    }

    /** Measures the steps at [size] rows. */
    private fun measure(size: Int) {
        val rows = SyntheticRows(size, PROBE_FOLDER)

        digestOf(rows)
        measured("digest") { digestOf(rows) }

        val cipher = SealingCipher()

        for (sealed in listOf(false, true)) {
            val mode = if (sealed) "sealed" else "clear"
            val directory = File(java.nio.file.Files.createTempDirectory("held-probe-$mode").toFile().absolutePath)
            /** Nanoseconds spent in the seal or unseal call. */
            val sealNanos = LongArray(1)
            /** Nanoseconds spent in the file's output or input stream. */
            val ioNanos = LongArray(1)
            /** Opens, writes and bytes of the write side. */
            val writeIo = CountedIo()
            /** Opens, reads and bytes of the read side. */
            val readIo = CountedIo()
            val files = MusicFolderHeldListFiles(
                directory = directory,
                seal = { clear ->
                    val began: Long = System.nanoTime()
                    val piece: ByteArray? = cipher.seal(clear)
                    sealNanos[0] += System.nanoTime() - began
                    piece
                },
                unseal = { sealedBytes ->
                    val began: Long = System.nanoTime()
                    val clear: ByteArray? = cipher.unseal(sealedBytes)
                    sealNanos[0] += System.nanoTime() - began
                    clear
                },
                openOutput = { file ->
                    writeIo.opens += 1
                    TimedOutput(CountingOutput(file.outputStream(), writeIo), ioNanos)
                },
                openInput = { file ->
                    readIo.opens += 1
                    TimedInput(CountingInput(file.inputStream(), readIo), ioNanos)
                },
            )
            /** Whether the list was written. */
            val written: Boolean = measured("write-$mode") { files.write(PROBE_FOLDER, rows, sealed = sealed) }
            assertTrue("the $mode list was written", written)
            say(
                "write-$mode split: sealMs=${sealNanos[0] / 1_000_000L} ioMs=${ioNanos[0] / 1_000_000L} " +
                    "bytes=${writeIo.bytes} writes=${writeIo.writes}",
            )
            sealNanos[0] = 0L
            ioNanos[0] = 0L
            /** The list read back. */
            val held: HeldList = measured("read-$mode") { files.read(PROBE_FOLDER) }
            assertEquals(size, held.tracks.size)
            assertEquals(rows[0], held.tracks[0])
            assertEquals(rows[size - 1], held.tracks[size - 1])
            say(
                "read-$mode split: unsealMs=${sealNanos[0] / 1_000_000L} ioMs=${ioNanos[0] / 1_000_000L} " +
                    "bytes=${readIo.bytes} reads=${readIo.reads}",
            )
            if (sealed) {
                readSplit(size, directory, cipher, "uri")
                readSplit(size, directory, cipher, "direct")
            }
            directory.deleteRecursively()
        }
    }

    /** Builds packed rows from [size] synthetic rows, as a walk hands them to the folder's owner. */
    private fun packedOf(size: Int): PackedTracks {
        val builder = PackedTracksBuilder()
        val rows = SyntheticRows(size, PROBE_FOLDER)
        for (song in 0 until size) {
            val (uri, path) = rows[song]
            builder.add(
                uri = uri,
                displayPath = path,
                sizeBytes = 1_000L + song,
                modifiedMs = 1_700_000_000_000L + song,
                name = path.substringAfterLast('/'),
                unit = PROBE_FOLDER,
            )
        }
        return builder.snapshot()
    }

    /** Measures the steps at [size] packed rows. */
    private fun measurePacked(size: Int, packed: PackedTracks) {
        val rows = PackedFileList(packed)
        measured("packed-digest") { digestOf(rows) }
        val cipher = SealingCipher()
        for (sealed in listOf(false, true)) {
            val mode = if (sealed) "sealed" else "clear"
            val directory = File(java.nio.file.Files.createTempDirectory("held-probe-packed-$mode").toFile().absolutePath)
            val sealNanos = LongArray(1)
            val ioNanos = LongArray(1)
            val writeIo = CountedIo()
            val readIo = CountedIo()
            val files = MusicFolderHeldListFiles(
                directory = directory,
                seal = { clear ->
                    val began: Long = System.nanoTime()
                    val piece: ByteArray? = cipher.seal(clear)
                    sealNanos[0] += System.nanoTime() - began
                    piece
                },
                unseal = { sealedBytes ->
                    val began: Long = System.nanoTime()
                    val clear: ByteArray? = cipher.unseal(sealedBytes)
                    sealNanos[0] += System.nanoTime() - began
                    clear
                },
                openOutput = { file ->
                    writeIo.opens += 1
                    TimedOutput(CountingOutput(file.outputStream(), writeIo), ioNanos)
                },
                openInput = { file ->
                    readIo.opens += 1
                    TimedInput(CountingInput(file.inputStream(), readIo), ioNanos)
                },
            )
            val written: Boolean = measured("packed-write-$mode") { files.write(PROBE_FOLDER, rows, sealed = sealed) }
            assertTrue("the packed $mode list was written", written)
            say(
                "packed-write-$mode split: sealMs=${sealNanos[0] / 1_000_000L} ioMs=${ioNanos[0] / 1_000_000L} " +
                    "bytes=${writeIo.bytes} writes=${writeIo.writes}",
            )
            sealNanos[0] = 0L
            ioNanos[0] = 0L
            val held: HeldList = measured("packed-read-$mode") { files.read(PROBE_FOLDER) }
            assertEquals(size, held.tracks.size)
            assertEquals(rows[0], held.tracks[0])
            assertEquals(rows[size - 1], held.tracks[size - 1])
            say(
                "packed-read-$mode split: unsealMs=${sealNanos[0] / 1_000_000L} ioMs=${ioNanos[0] / 1_000_000L} " +
                    "bytes=${readIo.bytes} reads=${readIo.reads}",
            )
            directory.deleteRecursively()
        }
    }

    /** Measures the three steps at a million rows once. */
    @Test
    fun whatKeptListsCost() {
        assumeTrue(report.isNotEmpty())
        // A prepared machine keeps an earlier run's results file; this run starts it fresh.
        File(report).writeText("")
        warmUp()
        measure(size = MILLION)
        /** The same rows as a walk hands them over, held in packed columns. */
        val packed: PackedTracks = packedOf(MILLION)
        measurePacked(MILLION, packed)
    }
}
