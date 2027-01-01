// The ingest of a library scan into the player (D111). A scan reports the tracks it finds in small batches in the
// order found. The player shows the library sorted, and sorting and deriving the pages of a million tracks takes
// seconds, so the ingest does that work on its own thread, at most as often as it can afford, and hands the main
// thread a finished library to swap in. The screen never waits for a scan batch, and Search receives every track
// once the player shows it.

// What:     `package dev.monochromatic.musicplayer.core` places the ingest beside the feed and the build it drives.
// Why:      It has no Android types: the caller supplies how a built library reaches the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LibraryRows
// What:     `import ...PackedBacked` brings in the mark of a list that is a view of one packed list.
// Why:      [accept] takes such a list's rows as they are.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PackedBacked } from "../PackedRowViews";
// ```
import dev.monochromatic.musicplayer.PackedBacked
import dev.monochromatic.musicplayer.PackedRows
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedTracksBuilder
import dev.monochromatic.musicplayer.RowBatch
import dev.monochromatic.musicplayer.FoundPaths
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.orderWith
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit

/** The fewest time between two publications of a growing library: a quarter of a second. */
const val INGEST_MIN_INTERVAL_NANOS: Long = 250_000_000L

/** How many times the cost of the last publication the ingest waits before the next, so it never runs flat out. */
const val INGEST_COST_FACTOR: Long = 4L

// What:     `class FinalLibrary(...)` is the whole library of a finished scan, built and ready to install.
// Why:      The last install happens on the main thread with the session restore, so it is prepared here, and the
//           tracks that no install carried yet are kept for the Search feed.
//
// In TS you'd write (pseudocode):
// ```ts
// type FinalLibrary = { built: BuiltLibrary; unfed: PathsAndAddresses; inFoundOrder: PathsAndAddresses };
// ```
/** The complete sorted library of a finished scan and the tracks that Search has not been given. */
class FinalLibrary(
    /** The whole library, built. */
    val built: BuiltLibrary,
    /** Paths and addresses of the tracks found since the last publication, in the order found. */
    val unfed: PathsAndAddresses,
    /** [built]'s paths and addresses read in the order the tracks were found, which is the Search index's order. */
    val inFoundOrder: PathsAndAddresses,
)

// What:     `class LibraryIngest(...)` keeps a scan's songs as one packed list and publishes sorted views of it.
// Why:      Sorting everything at every batch made a scan quadratic. Here a batch costs no more than itself, a
//           publication costs one merge of the new rows into the path order plus one build, and publications are spaced
//           by their own cost. The rows of a batch are never copied out as records: the folder walk's batch is a range
//           of its own list, and a batch that arrives as records is appended to a list kept here.
//
// In TS you'd write (pseudocode):
// ```ts
// const ingest = new LibraryIngest(feed, install, executor);
// ingest.accept(batch);              // scan thread, per batch
// const final = ingest.finish();     // after the scan, off the main thread
// ```
/**
 * Turns the batches of one scan into published libraries.
 *
 * [accept] may be called from any thread. Publications run one at a time on [executor], which must be a single
 * thread; [install] is called on that thread and returns once the main thread holds the library, or false when the
 * library was dropped because the scan was superseded. [finish] and [cancel] end the ingest.
 */
class LibraryIngest(
    /** Receives each published batch of tracks after the player shows it. */
    private val feed: LibraryFeed,
    /** Hands a built library to the main thread and waits for it; returns false when the scan was superseded. */
    private val install: (BuiltLibrary) -> Boolean,
    /** The single thread that publishes. */
    private val executor: ScheduledExecutorService,
    /** The URI of the playing track, so the build can locate it instead of the main thread scanning for it. */
    private val playingUri: () -> String? = { null },
    /** The fewest nanoseconds between two publications. */
    private val minIntervalNanos: Long = INGEST_MIN_INTERVAL_NANOS,
    /** Source of the time, replaced by the tests. */
    private val clock: () -> Long = System::nanoTime,
    /** Receives one line per publication. */
    private val logger: (String) -> Unit = {},
) {
    /** Guards the fields below that the scan thread and the publishing thread share. */
    private val lock = Any()

    /** The list that batches arriving as records are appended to; it stays empty when the batches are rows. */
    private val appended = PackedTracksBuilder()

    /** The scan's rows up to the last batch, in the order found. */
    private var rows: PackedRows = appended.rowsAdded()

    /** Number of rows the scan's list holds. */
    private var arrived: Int = 0

    /** Whether the batches are rows of the source's own list and not records appended here. */
    private var sourceHoldsTheList: Boolean = false

    /** Path order of the last publication's rows; only the publishing thread and [finish] touch it. */
    private var order = IntArray(0)

    /** The last library installed; only the publishing thread and [finish] touch it. */
    private var installedLibrary: BuiltLibrary? = null

    /** Number of rows the last publication carried. */
    private var published: Int = 0

    /** The publication that is scheduled and has not started, or null. */
    private var pending: ScheduledFuture<*>? = null

    /** Whether a publication runs now; what arrives meanwhile is scheduled once it has ended and its cost is known. */
    private var publishing: Boolean = false

    /** When the last publication ended, in clock nanoseconds, or null before the first. */
    private var lastEnd: Long? = null

    /** How long the last publication took, in nanoseconds. */
    private var lastCost: Long = 0L

    /** Whether the ingest ended, after which batches are ignored. */
    private var closed: Boolean = false

    /** Number of tracks found so far. */
    val found: Int get() = synchronized(lock) { arrived }

    /** Number of tracks the player has been given. */
    val shown: Int get() = synchronized(lock) { published }

    // What:     `added is RowBatch` asks whether the list is a range of packed rows; inside the branch Kotlin treats
    //           it as one without a cast.
    // Why:      the folder walk's batch is read where it lies. Other sources hand over records, whose path and address
    //           are appended here; neither size nor time of change is in a record, and nothing reads them yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isRowBatch(added)) rows = added.rows;
    // else { for (const t of added) appended.add(t); rows = appended.rows(); }
    // ```
    /**
     * Records one batch of newly found tracks and makes sure a publication is on the way. One scan hands over either
     * rows of one list, each batch following the one before, or records; never both. A first batch that is a whole
     * packed list is taken as that list's rows, and no other batch may follow it as records.
     */
    fun accept(added: List<Track>) {
        synchronized(lock) {
            if (closed || added.isEmpty()) {
                return
            }
            // What:     `added is PackedBacked` tests whether the batch is a view of a packed list, and inside the
            //           branch Kotlin treats it as one (TS narrows a type the same way).
            // Why:      a listing that was read whole, as the media index's listing of a chosen folder is, is its own
            //           rows: appending its records to a list here would hold every song twice, without the sizes,
            //           times, volumes and names its columns have.
            // Gotcha:   only the first batch can be taken so; a later one would have to follow the rows already held.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (added instanceof PackedBacked && arrived === 0) {
            //   rows = added.packed.rows;
            //   order = added.packed.order;
            // }
            // ```
            // A list that lost songs holds rows its order passes by, and what follows takes the rows from the first
            // to the count as the songs. Such a list is taken record by record, as any other list of songs.
            if (added is PackedBacked && arrived == 0 && added.packed.rows.count == added.packed.size) {
                /** The listing's list, sorted already. */
                val listed: PackedTracks = added.packed
                sourceHoldsTheList = true
                rows = listed.rows
                // No publication has run, and scheduling one orders this write before the publishing thread's read.
                order = listed.order
            } else if (added is RowBatch) {
                check(added.from == arrived && (sourceHoldsTheList || arrived == 0)) {
                    "a batch of rows from ${added.from} does not follow the $arrived already taken"
                }
                sourceHoldsTheList = true
                rows = added.rows
            } else {
                check(!sourceHoldsTheList) { "a scan that hands over rows also handed over records" }
                for (track in added) {
                    appended.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 0L, modifiedMs = 0L)
                }
                rows = appended.rowsAdded()
            }
            arrived += added.size
            scheduleLocked()
        }
    }

    /** Schedules a publication unless one waits or runs, for after the pause that its predecessor's cost earned. */
    private fun scheduleLocked() {
        if (pending != null || publishing || closed) {
            return
        }
        /** When the next publication may start, or null before the first. */
        val earliest: Long? = lastEnd?.let { end -> end + maxOf(minIntervalNanos, lastCost * INGEST_COST_FACTOR) }
        /** Nanoseconds to wait before the publication. */
        val wait: Long = if (earliest == null) 0L else maxOf(0L, earliest - clock())
        pending = executor.schedule({ publish() }, wait, TimeUnit.NANOSECONDS)
    }

    /** Publishes the tracks found since the last publication. */
    private fun publish() {
        /** When this publication started. */
        val started: Long = clock()
        /** The rows this publication reads. */
        val held: PackedRows
        /** Number of rows found when this publication took its snapshot. */
        val count: Int
        /** Number of rows the publication before this one carried. */
        val before: Int
        synchronized(lock) {
            pending = null
            if (closed || arrived == published) {
                return
            }
            publishing = true
            held = rows
            count = arrived
            before = published
        }
        /** The path order with the new rows inserted; a whole listing's is the one it came with. */
        val merged: IntArray = if (order.size == count) order else orderWith(held, order, count)
        /** The rows in path order with every derived list. */
        val built: BuiltLibrary = buildLibrary(LibraryRows(PackedTracks(held, merged)), playingUri())
        /** Whether the main thread applied the library. */
        val installed: Boolean = install(built)
        if (installed) {
            order = merged
            installedLibrary = built
            feed.accept(FoundPaths(held, before, count))
        }
        /** When this publication ended. */
        val ended: Long = clock()
        synchronized(lock) {
            if (installed) {
                published = count
            }
            lastCost = ended - started
            lastEnd = ended
            publishing = false
            if (arrived > count) {
                scheduleLocked()
            }
        }
        logger("library published tracks=$count installed=$installed ms=${(ended - started) / NANOS_PER_MILLISECOND}")
    }

    // What:     `fun finish(): FinalLibrary` ends the ingest and builds the whole library.
    // Why:      The scan returned, so every track was reported. It waits for a publication in progress, then merges
    //           what remains and builds, all off the main thread; the caller installs the result with the session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const final = ingest.finish(); // then: controller.finishBuilt(final.built, session); ingest.complete(final);
    // ```
    /** Ends the ingest, waits for a publication in progress, and returns the complete sorted library. Off-main only. */
    fun finish(): FinalLibrary {
        synchronized(lock) {
            closed = true
            pending?.cancel(false)
            pending = null
        }
        // A publication that already started runs to its end first, because the executor is one thread.
        executor.submit {}.get()
        /** The rows of the whole scan, their number, and how many of them a publication carried. */
        val (held, count, before) = synchronized(lock) { Triple(rows, arrived, published) }
        /** The path order of all rows. */
        val merged: IntArray = if (order.size == count) order else orderWith(held, order, count)
        // The library already installed is handed back when nothing came after it, so the main thread sees the same
        // lists and need not compare them position by position.
        /** The whole library, built. */
        val built: BuiltLibrary = installedLibrary?.takeIf { order.size == count }
            ?: buildLibrary(LibraryRows(PackedTracks(held, merged)), playingUri())
        // What:     setting a field to `null`, or to an array of no numbers, lets the garbage collector take what it
        //           held.
        // Why:      the ingest outlives the scan: the source's own answer and the scan's outcome lead back to it. The
        //           last list shown while the songs still came is of no use beside the whole one, and its order, its
        //           table of addresses and its index of levels are some 20 bytes a song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.installedLibrary = undefined; this.order = new Int32Array(0);
        // ```
        installedLibrary = null
        order = IntArray(0)
        /** Where each row, in the order found, stands in the built library; worked out here, off the main thread. */
        val places = IntArray(count)
        for (position in merged.indices) {
            places[merged[position]] = position
        }
        /** The built library's own two lists. */
        val sorted = SideBySidePathsAndAddresses(built.displayPaths, built.uris)
        return FinalLibrary(built, FoundPaths(held, before, count), ReorderedPathsAndAddresses(sorted, places))
    }

    /** Gives Search the tracks that no publication carried, and tells it the scan is over. Call it after installing. */
    fun complete(final: FinalLibrary) {
        feed.accept(final.unfed)
        feed.finish(final.inFoundOrder)
        executor.shutdown()
    }

    /** Ends the ingest without publishing again, because the scan was superseded or failed. */
    fun cancel() {
        synchronized(lock) {
            closed = true
            pending?.cancel(false)
            pending = null
        }
        executor.shutdownNow()
    }
}

/** Nanoseconds in a millisecond, for the log line. */
private const val NANOS_PER_MILLISECOND: Double = 1_000_000.0
