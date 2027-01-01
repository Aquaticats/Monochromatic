// Runs one library scan through the ingest: the scan's batches are published to the player and to Search while it runs,
// and the finished library comes back ready to install. The source (MediaStore or a picked folder) and the way a
// published library is applied are parameters, so the load, the picked-folder reload and the tests share one path.

// What:     `package dev.monochromatic.musicplayer` places the scanner beside the service that owns it.
// Why:      It ties the pure ingest to the controller, the Search host and the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.util.Log
import dev.monochromatic.musicplayer.core.AppendedPathsAndAddresses
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.FinalLibrary
import dev.monochromatic.musicplayer.core.LibraryFeed
import dev.monochromatic.musicplayer.core.LibraryIngest
import java.util.concurrent.Executors
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext

/** Log tag of the scanner. */
private const val SCANNER_LOG_TAG: String = "MusicPlayerScan"

// What:     `class ScanOutcome(...)` is what a finished scan hands back.
// Why:      Normally the ingest has the whole library built; if a source reported fewer tracks than it returned, the
//           returned list is the truth and the caller installs it the plain way.
//
// In TS you'd write (pseudocode):
// ```ts
// type ScanOutcome = { ingest: LibraryIngest; final: FinalLibrary | null; returned: Track[] };
// ```
/**
 * The result of one scan: the ingest and its complete library, or the source's own list when they disagreed.
 *
 * The caller installs [final] and then calls [complete], or closes the outcome, which cancels the ingest. Use it with
 * `use` or in a `finally` so a throw or cancellation between the hand-over and completion cannot leave the ingest's
 * worker thread alive.
 */
class ScanOutcome(
    /** The ingest whose worker thread this outcome releases. */
    private val ingest: LibraryIngest,
    /** The complete built library, or null when the ingest did not carry every track the source returned. */
    val final: FinalLibrary?,
    /** The sorted list: the one [final] was built from, or the source's own when [final] is null. */
    val returned: List<Track>,
    /** Whether the walk or listing that supplied the tracks was whole; a plain list defaults to whole. */
    val complete: Boolean = true,
) : AutoCloseable {
    /** Whether [complete] or [close] has already released the ingest. */
    private val released = java.util.concurrent.atomic.AtomicBoolean(false)

    /** Gives Search the tracks no publication carried and shuts the ingest's worker thread down, off the caller. */
    suspend fun complete() {
        /** The complete library to hand to Search, or return when the scan disagreed. */
        val built = final ?: return
        if (released.get()) {
            return
        }
        withContext(Dispatchers.Default) {
            ingest.complete(built)
            released.set(true)
        }
    }

    /** Cancels the ingest's worker thread when [complete] did not run. */
    override fun close() {
        if (released.compareAndSet(false, true)) {
            ingest.cancel()
        }
    }
}

// What:     `class LibraryScanner(...)` publishes a scan to the player and to Search while it runs.
// Why:      The player must not wait for a scan batch, and Search must see every track once the player shows it (D111).
//
// In TS you'd write (pseudocode):
// ```ts
// const outcome = await scanner.scan(source, (built) => controller.reconcileBuilt(built, false));
// ```
/** Runs scans through [LibraryIngest] for one controller and one Search host. */
class LibraryScanner(
    /** The controller whose library the scan fills; read for the playing URI. */
    private val controller: PlayerController,
    /** The Search host that the scan feeds. */
    private val searchHost: SearchHost,
) {
    /** Marks the scan that may still install; a newer scan replaces it, which drops the older one's installs. */
    @Volatile
    private var current: Any? = null

    /** Drops the installs of the running scan, because the service is going away. */
    fun supersede() {
        current = null
    }

    /**
     * Runs [source] and publishes what it finds through [publish] on the main thread, at most as often as the ingest
     * allows, then returns the complete library off the main thread.
     *
     * [source] receives the callback to report each batch to and returns its sorted list at the end. A folder walk's
     * list makes its rows when asked (see [FolderWalkList]), so the outcome hands on the list the ingest built from the
     * batches, and keeps the source's only when the two disagree.
     */
    suspend fun scan(
        source: suspend (suspend (List<Track>) -> Unit) -> FolderWalkResult,
        publish: (BuiltLibrary) -> Unit,
        // What:     `() -> Boolean = { false }` is a function that answers yes or no, which is "no" when left out.
        // Why:      only the source that returned knows whether its list replaces the batches it reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replacesBatches: () => boolean = () => false
        // ```
        replacesBatches: () -> Boolean = { false },
    ): ScanOutcome {
        /** Identity of this scan, which only the newest scan holds. */
        val token = Any()
        current = token
        // What:     `fun startIngest()` is a function inside this function, which sees its variables.
        // Why:      a source whose list replaces its batches needs a second, empty ingest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startIngest = (): LibraryIngest => new LibraryIngest(...);
        // ```
        /** A new ingest over an empty library of the Search service. */
        fun startIngest(): LibraryIngest {
            /** Number of the empty library in the Search service that this scan fills. */
            val generation: Long = searchHost.service.replaceLibrary(AppendedPathsAndAddresses())
            /** Feed that appends the published tracks to that library. */
            val feed = LibraryFeed(searchHost.service, generation)
            /** The single thread on which the ingest sorts, builds and publishes. */
            val executor = Executors.newSingleThreadScheduledExecutor { task ->
                Thread(task, "library-ingest").also { thread -> thread.isDaemon = true }
            }
            return LibraryIngest(
                feed = feed,
                install = { built -> installOnMain(token, built, publish) },
                executor = executor,
                playingUri = { controller.loadedUriSnapshot() },
                logger = { line -> Log.i(SCANNER_LOG_TAG, line) },
            )
        }
        /** Ingest that turns the scan's batches into published libraries. */
        var ingest: LibraryIngest = startIngest()
        /** Whether the ingest was handed to the caller, which then owns ending it. */
        var handedOver = false
        try {
            /** The source's result, whose tracks are the source's sorted list. */
            val loaded: FolderWalkResult = source { added -> ingest.accept(added) }
            ensureCurrent(token)
            if (replacesBatches()) {
                ingest.cancel()
                ingest = startIngest()
                ingest.accept(loaded.tracks)
            } else if (ingest.found != loaded.tracks.size) {
                Log.w(SCANNER_LOG_TAG, "scan reported ${ingest.found} tracks but returned ${loaded.tracks.size}")
                /** The source's sorted list; a view of packed rows stays one. */
                val returned: List<Track> = loaded.tracks
                // A streaming walk sorts its answer at the first read, and this one is read on the main thread.
                withContext(Dispatchers.Default) { (returned as? PackedBacked)?.packed }
                ensureCurrent(token)
                handedOver = true
                ingest.cancel()
                return ScanOutcome(ingest, null, returned, loaded.complete)
            }
            /** The complete library, built off the main thread. */
            val final: FinalLibrary = withContext(Dispatchers.Default) { ingest.finish() }
            ensureCurrent(token)
            handedOver = true
            return ScanOutcome(ingest, final, final.built.tracks, loaded.complete)
        } finally {
            if (!handedOver) {
                ingest.cancel()
            }
        }
    }

    /** Throws when a newer scan replaced the scan that holds [token], which ends the older one. */
    private fun ensureCurrent(token: Any) {
        if (current !== token) {
            throw CancellationException("The scan was superseded by a newer one.")
        }
    }

    /** Applies a published library on the main thread and waits for it; false when the scan was superseded. */
    private fun installOnMain(token: Any, built: BuiltLibrary, publish: (BuiltLibrary) -> Unit): Boolean =
        runBlocking(Dispatchers.Main) {
            if (current === token) {
                publish(built)
                true
            } else {
                false
            }
        }
}
