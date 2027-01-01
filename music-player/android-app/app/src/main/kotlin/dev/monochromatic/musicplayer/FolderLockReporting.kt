// Reports each finished folder's own files while Android lists the library,
// so the native cache actor can try that folder's time locks during the listing
// instead of waiting for the whole library scan to finish.
//
// Only file names, sizes and times cross this seam; no music file is opened here,
// and nothing waits for a reply. Once a lock opens the cache, later reports are skipped.

// What:     `package dev.monochromatic.musicplayer` places these types beside the library
//           sources and `TruePeakGain` that call them.
// Why:      They share the app's main package, so callers use short names without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.util.concurrent.atomic.AtomicBoolean` imports a thread-safe boolean
//           that compares and swaps in one step (sibling: `AtomicLong` for numbers).
// Why:      The listing runs on the IO thread while another scan can start beside it, so the
//           "cache is open" flag is shared across threads.
//
// In TS you'd write (pseudocode):
// ```ts
// // JS main thread has no shared atomics; use a simple boolean or SharedArrayBuffer.
// ```
import java.util.concurrent.atomic.AtomicBoolean

// What:     `import java.util.concurrent.atomic.AtomicLong` imports a thread-safe 64-bit
//           counter (sibling: `AtomicInteger` for 32-bit counts).
// Why:      Each library scan needs its own increasing number so a superseded scan's reports
//           can be told apart from the newer scan's.
//
// In TS you'd write (pseudocode):
// ```ts
// let nextScanId = 1n;
// ```
import java.util.concurrent.atomic.AtomicLong

// What:     `import kotlinx.coroutines.currentCoroutineContext` pulls in the accessor for the
//           running coroutine context, so a report can check whether its scan was cancelled.
// Why:      A superseded scan must stop asking for folder locks at its next folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { currentCoroutineContext } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.currentCoroutineContext

// What:     `import kotlinx.coroutines.ensureActive` pulls in the extension that throws a
//           `CancellationException` when the coroutine's Job was cancelled.
// Why:      It stops a superseded scan from sending another folder's files.
//
// In TS you'd write (pseudocode):
// ```ts
// if (signal.aborted) throw new CancellationError();
// ```
import kotlinx.coroutines.ensureActive

// What:     `data class FolderLockFile(name, size, mtimeNs)` is one audio file of a folder as
//           its listing reported it: name, byte size and modification time in nanoseconds.
//           Siblings a reader might expect are `String` vs `Long` for each field, and a full
//           `Track` which also carries the playable content URI (not needed by a time lock).
// Why:      The native time-lock check needs exactly these three values; a lock hides the cache
//           secret behind files' sizes and times and opens no music file.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderLockFile = { name: string; size: bigint; mtimeNs: bigint };
// ```
/**
 * One audio file's name, byte size and modification time reported by a finished folder listing.
 */
internal data class FolderLockFile(
    /** File name inside its folder, used as part of the lock digest. */
    val name: String,
    /** File size in bytes, used to rank and digest the file. */
    val size: Long,
    /** Modification time in nanoseconds since the Unix epoch. */
    val mtimeNs: Long,
) {
    /**
     * Returns this file with its modification time cut down to its whole second, the time the media index and the
     * updated library listing use.
     */
    fun wholeSecond(): FolderLockFile = FolderLockFile(
        name = name,
        size = size,
        mtimeNs = Math.floorDiv(mtimeNs, NANOS_PER_WHOLE_SECOND) * NANOS_PER_WHOLE_SECOND,
    )
}

/** Nanoseconds in one whole second, used to cut a file modification time to its whole second. */
private const val NANOS_PER_WHOLE_SECOND: Long = 1_000_000_000L

// What:     `fun interface FolderLockSink` is a single-method callback receiving one folder's
//           name and files. `fun interface` is Kotlin's SAM (single abstract method) shape,
//           so a lambda can implement it; a sibling is an ordinary `interface` with several methods.
// Why:      The production sink sends the files to native code, while host tests swap in a
//           recording sink to observe the reports without loading the native library.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderLockSink = (folder: string, files: FolderLockFile[]) => boolean;
// ```
/** Receives one finished folder's files and reports whether the cache is already open. */
internal fun interface FolderLockSink {
    /**
     * Takes one finished folder's files; returns true when the cache is open and later reports
     * need not be sent.
     */
    fun reportFolder(folder: String, files: List<FolderLockFile>): Boolean
}

// What:     `class FolderLockSession` carries the scan number of one library scan, so each
//           report can say which scan it belongs to. It is a plain class rather than an object
//           so two scans each hold their own number.
// Why:      A newer scan supersedes an older one; the old session checks the current number and
//           stops asking for locks without needing a cancellation at every folder.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderLockSession {
//   constructor(private readonly scanId: number) {}
//   recordFolder(folder: string, files: FolderLockFile[]): void {
//     FolderLockReporter.report(this.scanId, folder, files);
//   }
// }
// ```
/** One library scan's handle for reporting its finished folders' time-lock files. */
internal class FolderLockSession internal constructor(
    /** Increasing number identifying the library scan that owns this session. */
    private val scanId: Long,
) {
    /**
     * Reports one finished folder's files to the native cache actor without waiting for a reply.
     *
     * @param folder parent folder name shared by the listed files
     * @param files files of the folder in listing order
     */
    suspend fun recordFolder(folder: String, files: List<FolderLockFile>) {
        currentCoroutineContext().ensureActive()
        FolderLockReporter.report(scanId, folder, files)
    }
}

// What:     `object FolderLockReporter` is the process-wide coordinator: it hands out scan
//           numbers, remembers the newest scan, holds the cache-open flag and the sink.
//           A sibling `class` would need an instance passed through every source; a singleton
//           is right because all library scans share one native cache.
// Why:      Both the SAF walk and the MediaStore query report through it, and a new scan must
//           be able to supersede an older scan's reports.
//
// In TS you'd write (pseudocode):
// ```ts
// const FolderLockReporter = { startSession, report, setSinkForTests, isCacheOpen, resetForTests };
// ```
/** Process-wide owner of folder lock reporting while the library is listed. */
internal object FolderLockReporter {
    /** Source of increasing scan numbers, starting at one so zero means no scan yet. */
    private val nextScanId: AtomicLong = AtomicLong(1L)

    /** Number of the newest library scan whose folder reports are still wanted. */
    @Volatile
    private var currentScanId: Long = 0L

    /** Whether a sink already reported the cache open; later reports are then skipped. */
    private val cacheOpen: AtomicBoolean = AtomicBoolean(false)

    /** Sink that receives reports, or null for the production native route. */
    @Volatile
    private var sink: FolderLockSink? = null

    /**
     * Starts a new library scan and returns its session. Any older session then stops asking.
     */
    fun startSession(): FolderLockSession {
        /** Newest scan number, which supersedes every older session. */
        val scanId: Long = nextScanId.getAndIncrement()
        currentScanId = scanId
        return FolderLockSession(scanId)
    }

    /**
     * Reports one finished folder's files if [scanId] is still the newest scan and the cache
     * is not known open. Never waits for a reply.
     */
    fun report(scanId: Long, folder: String, files: List<FolderLockFile>) {
        if (scanId != currentScanId || cacheOpen.get()) {
            return
        }
        if (folder.isEmpty() || files.isEmpty()) {
            return
        }
        /** Installed test sink, or null when reports go to the native cache. */
        val installed: FolderLockSink? = sink
        /** Whether the cache is already open after this report. */
        val opened: Boolean = if (installed == null) {
            TruePeakGain.reportFolderFiles(scanId, folder, files)
        } else {
            installed.reportFolder(folder, files)
        }
        if (opened) {
            cacheOpen.set(true)
        }
    }

    /** Whether a report already found the cache open. */
    fun isCacheOpen(): Boolean = cacheOpen.get()

    /** Marks the cache open so later lists skip collecting and sending folder files. */
    fun markCacheOpen() {
        cacheOpen.set(true)
    }

    /** Installs [replacement] as the report sink for host tests, or null for production. */
    fun setSinkForTests(replacement: FolderLockSink?) {
        sink = replacement
    }

    /** Clears all process-wide state; host tests call it between cases. */
    fun resetForTests() {
        sink = null
        cacheOpen.set(false)
        currentScanId = 0L
        nextScanId.set(1L)
    }
}
