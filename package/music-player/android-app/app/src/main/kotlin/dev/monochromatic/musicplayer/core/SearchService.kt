// The Search service: the shared index, a worker thread that answers queries, and the refresh signal. A scan that
// adds tracks appends batches while the open Search page keeps answering keystrokes (D111, D112). The shared index
// publishes immutable snapshots itself, so the service holds no lock around it: searches read one snapshot while
// writers publish new ones atomically. Queries are coalesced so a burst of keystrokes costs one ranking. The service
// has no Android types, so the JVM tests run it with real threads.

// What:     `package dev.monochromatic.musicplayer.core` places the service beside the Search types it wraps.
// Why:      The tests drive it with plain threads and latches, and the app wraps it for the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.search.SearchAnswer as SharedSearchAnswer` aliases the generated
//           answer type, which the service converts into today's `core.SearchState`.
// Why:      This file already defines `SearchAnswer` as the answer delivered to the page, so the generated name needs
//           an alias to stay distinct.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SearchAnswer as SharedSearchAnswer } from "dev.monochromatic.musicplayer.search";
// ```
import dev.monochromatic.musicplayer.search.SearchAnswer as SharedSearchAnswer
// What:     `import dev.monochromatic.musicplayer.search.SharedSearchIndex` brings in the UniFFI-backed index object.
// Why:      The service keeps the shared index across threads without a lock of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SharedSearchIndex } from "dev.monochromatic.musicplayer.search";
// ```
import dev.monochromatic.musicplayer.search.SharedSearchIndex
// What:     `import java.util.concurrent.LinkedBlockingQueue` carries worker requests and answers between threads.
// Why:      It is the one queue the worker blocks on, so the worker needs no polling loop of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Channel } from "node:worker_threads";
// ```
import java.util.concurrent.LinkedBlockingQueue
// What:     `import java.util.concurrent.TimeUnit` names the unit of the worker's timed poll.
// Why:      The worker's idle wait and refresh deadline are expressed in nanoseconds and converted through a unit.
//
// In TS you'd write (pseudocode):
// ```ts
// // A millisecond count is passed directly in Node.
// ```
import java.util.concurrent.TimeUnit
// What:     `import java.util.concurrent.atomic.AtomicBoolean` holds the scan's complete flag without a lock.
// Why:      The worker reads it while the scan thread writes it, and a single boolean needs no mutex.
//
// In TS you'd write (pseudocode):
// ```ts
// let complete = false;
// ```
import java.util.concurrent.atomic.AtomicBoolean
// What:     `import java.util.concurrent.atomic.AtomicLong` holds counters and sequence numbers without a lock.
// Why:      Sequence numbers, generations, timings and library numbers change from several threads.
//
// In TS you'd write (pseudocode):
// ```ts
// let sequence = 0;
// ```
import java.util.concurrent.atomic.AtomicLong
// What:     `import java.util.concurrent.atomic.AtomicReference` swaps the held list in one step.
// Why:      The shared index holds display paths only, so the service publishes the matching list beside its writes.
//
// In TS you'd write (pseudocode):
// ```ts
// let fed: { generation: number; tracks: PathsAndAddresses };
// ```
import java.util.concurrent.atomic.AtomicReference

/** The fewest time between two refresh answers: a scan appends many batches a second and one repaint is enough. */
const val SEARCH_REFRESH_INTERVAL_MILLIS: Long = 120L

/** Nanoseconds in a millisecond, for reporting latencies. */
private const val NANOS_PER_MILLI: Double = 1_000_000.0

/** Wait of an idle worker with no refresh due, which is effectively forever. */
private const val IDLE_WAIT_NANOS: Long = 3_600L * 1_000_000_000L

/**
 * Paths handed to the index in one call. The size the desktop feeds (`FEED_BATCH` of
 * `desktop-app/src/search_feed.rs`), and the size from which the index no longer merges a part with its neighbours
 * (`MERGE_SET_SIZE` of `search-core/src/search_index_parts_merging.rs`), so a batch is not copied again.
 */
const val SEARCH_INTAKE_BATCH: Int = 10_000

/** Boundary calls above this many nanoseconds are logged as slow. */
private const val SLOW_PUSH_NANOS: Long = 5_000_000L

// What:     `class SearchAnswer(...)` is one answer delivered to the page.
// Why:      The page needs the sequence to drop answers to an older query, the refresh flag to update in place
//           instead of scrolling to the top, and the completeness flag because a partial scan cannot establish
//           "no match" (D69).
//
// In TS you'd write (pseudocode):
// ```ts
// type SearchAnswer = { sequence: number; query: string; state: SearchState; knownTracks: number;
//   complete: boolean; refresh: boolean };
// ```
/** One answer to a query, with what the page needs to show it truthfully. */
class SearchAnswer(
    /** Sequence number [SearchService.query] returned for the query this answers. */
    val sequence: Long,
    /** The query text. */
    val query: String,
    /** The ranked state. */
    val state: SearchState,
    /** How many tracks the index held when it answered. */
    val knownTracks: Int,
    /** Whether the scan that feeds the index has finished. */
    val complete: Boolean,
    /** True when this re-answers the same query because tracks were appended. */
    val refresh: Boolean,
    /** Number of the library the index described when it answered. */
    val generation: Long,
    /** Time the ranking took, in milliseconds. */
    val elapsedMillis: Double,
)

// What:     `private sealed interface Request` lists the messages the query worker receives.
// Why:      The worker coalesces queued queries, refreshes after writes and stops on a stop message.
//
// In TS you'd write (pseudocode):
// ```ts
// type Request = { kind: "query"; sequence: number; text: string } | { kind: "refresh" } | { kind: "stop" };
// ```
/** A message to the query worker. */
private sealed interface Request {
    /** A new query with its sequence number. */
    class Query(val sequence: Long, val text: String) : Request

    /** Tracks were appended, paths were replaced, or the scan finished. */
    data object Refresh : Request

    /** Stop the worker. */
    data object Stop : Request
}

// What:     `private class FedTracks(...)` pairs one library generation with the list it was fed from.
// Why:      The shared index holds display paths only, and a hit is a position: the address is read from the list
//           that position came from, never from a list the app holds now.
//
// In TS you'd write (pseudocode):
// ```ts
// type FedTracks = { generation: number; tracks: PathsAndAddresses };
// ```
/** One library generation and the list whose positions it numbers. */
private class FedTracks(
    /** Library generation the positions belong to. */
    val generation: Long,
    /** What stands at each position; it may already hold tracks that the index is still being given. */
    val tracks: PathsAndAddresses,
)

// What:     `class SearchService(...)` owns the shared index and the threads that read and extend it.
// Why:      The window thread must not wait for ranking, and a scan that adds tracks must not make a keystroke wait.
//
// In TS you'd write (pseudocode):
// ```ts
// const search = new SearchService((answer) => render(answer));
// search.query("cam");                  // answered on a worker, delivered to the callback
// search.append(generation, batch)     // publish an immutable snapshot, then re-answer the latest query
// ```
/**
 * The shared index, its worker thread and the refresh signal.
 *
 * @param deliver Receives each answer on the worker thread; the app forwards it to the main thread.
 * @param logger Receives one line per answer, per slow push and per failure.
 */
class SearchService(
    private val deliver: (SearchAnswer) -> Unit,
    private val logger: (String) -> Unit = {},
    private val refreshIntervalMillis: Long = SEARCH_REFRESH_INTERVAL_MILLIS,
) : AutoCloseable {
    /** The shared index: it publishes immutable snapshots itself, so no lock guards it here. */
    private val index: SharedSearchIndex = SharedSearchIndex(0UL)

    /** The list the shared index's current generation was fed from, swapped atomically. */
    private val fed = AtomicReference(FedTracks(0L, AppendedPathsAndAddresses()))

    /** Source of library numbers, which increments for each replacement attempt. */
    private val libraryNumber = AtomicLong(0L)

    /** Source of query sequence numbers. */
    private val sequence = AtomicLong(0L)

    /** Whether the scan that feeds the index has finished. */
    private val complete = AtomicBoolean(false)

    /** Longest boundary call in nanoseconds since the service started. */
    private val longestPush = AtomicLong(0L)

    /** Total time boundary calls took, in nanoseconds. */
    private val totalPush = AtomicLong(0L)

    /** Number of boundary calls timed. */
    private val pushCount = AtomicLong(0L)

    /** Queue to the query worker. */
    private val requests = LinkedBlockingQueue<Request>()

    /** The query worker thread. */
    private val worker: Thread = Thread({ work() }, "search-worker").also { thread ->
        thread.isDaemon = true
        thread.start()
    }

    init {
        logger("search service uses the shared index generation=$generation")
    }

    /** Number of the library the shared index describes now; a new library starts a new number. */
    val generation: Long get() = index.generation().toLong()

    /** Longest boundary call in milliseconds, which D111 bounds. */
    val longestPushMillis: Double get() = longestPush.get() / NANOS_PER_MILLI

    /** Sequence number the next query will get. */
    val nextSequence: Long get() = sequence.get() + 1

    /** Mean boundary call time in milliseconds. */
    val meanPushMillis: Double get() = totalPush.get() / NANOS_PER_MILLI / maxOf(1L, pushCount.get())

    /** Number of tracks the index holds now. */
    val trackCount: Int get() = index.trackCount().toInt()

    // What:     `fun query(text: String): Long` asks for an answer to a query on the worker thread.
    // Why:      Ranking never runs on the caller's thread, and only the newest query matters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sequence = search.query("cam");
    // ```
    /** Queues [text] for the worker and returns its sequence number; the answer arrives through the callback. */
    fun query(text: String): Long {
        /** Sequence number of this query. */
        val number: Long = sequence.incrementAndGet()
        requests.put(Request.Query(number, text))
        return number
    }

    // What:     `fun append(expectedGeneration: Long, tracks: PathsAndAddresses): Boolean` adds tracks.
    // Why:      The shared index publishes each batch as one immutable snapshot; a feeder of a replaced library is
    //           refused. Only one thread may feed a generation, which the feed's `@Synchronized` gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.append(generation, batch);
    // ```
    /**
     * Appends [tracks] to library [expectedGeneration], or returns false when that library was replaced. The service
     * keeps [tracks] to answer with, so it must not change afterwards.
     */
    fun append(expectedGeneration: Long, tracks: PathsAndAddresses): Boolean {
        /** Generation the shared index reports before the call. */
        val currentGeneration: Long = index.generation().toLong()
        if (currentGeneration != expectedGeneration) {
            logger("search append refused: library $expectedGeneration was replaced by $currentGeneration")
            return false
        }
        // Held before the index is given the paths, so no answer finds a position that has no address yet.
        fed.updateAndGet { current ->
            /** The batches held so far, when the library is still the one appended to. */
            val held: PathsAndAddresses = current.tracks
            if (current.generation == expectedGeneration && held is AppendedPathsAndAddresses) {
                FedTracks(expectedGeneration, held.followedBy(tracks))
            } else if (current.generation == expectedGeneration) {
                FedTracks(expectedGeneration, AppendedPathsAndAddresses().followedBy(held).followedBy(tracks))
            } else {
                current
            }
        }
        if (!pushBatches(index, expectedGeneration.toULong(), tracks)) {
            logger(
                "search append refused: library $expectedGeneration was replaced by ${index.generation().toLong()}",
            )
            return false
        }
        signalGrew()
        return true
    }

    // What:     `fun replaceLibrary(tracks: PathsAndAddresses): Long` starts a new library.
    // Why:      A second index is filled batch by batch and then swapped in whole, so the old library keeps
    //           answering until the new one is ready and no list of all paths is made; a swap another writer
    //           preceded is retried under the next generation number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const generation = search.replaceLibrary(tracks);
    // ```
    /**
     * Indexes [tracks] as a new library, swaps it in and returns its number. The service keeps [tracks] to answer
     * with, so it must not change afterwards.
     */
    fun replaceLibrary(tracks: PathsAndAddresses): Long {
        /** The index filled beside the live one. */
        val side = SharedSearchIndex(0UL)
        // What:     `try { ... } finally { ... }` is TS's.
        // Why:      the side index's handle is released however this ends; its parts live on in the live index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { ... } finally { side.close(); }
        // ```
        try {
            // `check` throws when false: nothing else writes the side index, so it cannot refuse.
            check(pushBatches(side, 0UL, tracks)) { "the side index refused a batch" }
            while (true) {
                /** Number of the library being published. */
                val number: Long = libraryNumber.incrementAndGet()
                /** Number of the library standing now. */
                val standing: ULong = index.generation()
                /** Whether this publication won against other writers. */
                val published: Boolean = standing.toLong() < number &&
                    timedPush { index.adoptLibrary(standing, number.toULong(), side) }
                if (published) {
                    fed.updateAndGet { current ->
                        if (current.generation > number) current else FedTracks(number, tracks)
                    }
                    complete.set(false)
                    logger("search library replaced generation=$number tracks=${tracks.size}")
                    signalGrew()
                    return number
                }
                logger("search library replacement refused; retrying under a newer generation")
            }
        } finally {
            side.close()
        }
    }

    // What:     `fun restoreLeadingFolders(expectedGeneration: Long, folders: String): Boolean` lengthens every path.
    // Why:      A scan can shrink the prefix every path shares; the index holds the paths, so it puts the folders
    //           back itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.restoreLeadingFolders(generation, "Music");
    // ```
    /** Puts [folders] before every display path of library [expectedGeneration]; false when it was replaced. */
    fun restoreLeadingFolders(expectedGeneration: Long, folders: String): Boolean {
        if (!timedPush { index.prefixPaths(expectedGeneration.toULong(), folders) }) {
            logger("search path lengthening refused: library $expectedGeneration was replaced")
            return false
        }
        signalGrew()
        return true
    }

    // What:     `compareAndSet(old, new)` stores `new` only while the reference still holds `old`.
    // Why:      after a scan the player's own sorted library can answer for the index's positions, so the scan's
    //           batches are let go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.answerFrom(generation, sameTracksInTheIndexOrder);
    // ```
    /**
     * Reads addresses of library [expectedGeneration] from [tracks] from now on, which must hold the same track at
     * each position. False, changing nothing, when the library was replaced or [tracks] has another length.
     */
    fun answerFrom(expectedGeneration: Long, tracks: PathsAndAddresses): Boolean {
        /** What is held now. */
        val current: FedTracks = fed.get()
        /** Whether the replacement is of this library and its whole length. */
        val fits: Boolean = current.generation == expectedGeneration && current.tracks.size == tracks.size
        return fits && fed.compareAndSet(current, FedTracks(expectedGeneration, tracks))
    }

    // What:     `private fun pushBatches(...)` reads paths by position and gives them to [target] in batches.
    // Why:      at most [SEARCH_INTAKE_BATCH] path strings exist at once on the way in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let from = 0; from < tracks.size; from += BATCH) target.append(generation, pathsFrom(from));
    // ```
    /** Appends every path of [tracks] to [target]; false when [target] refused a batch. */
    private fun pushBatches(target: SharedSearchIndex, targetGeneration: ULong, tracks: PathsAndAddresses): Boolean {
        /** Position of the next batch's first track. */
        var from = 0
        while (from < tracks.size) {
            /** One past the batch's last track. */
            val end: Int = minOf(tracks.size, from + SEARCH_INTAKE_BATCH)
            /** The batch's paths, the only ones alive on this side. */
            val paths: List<String> = List(end - from) { offset -> tracks.pathAt(from + offset) }
            if (!timedPush { target.append(targetGeneration, paths) }) {
                return false
            }
            logger("search fed a batch of ${paths.size}")
            from = end
        }
        return true
    }

    /** Records whether the scan that feeds the index has finished, and re-answers the open query. */
    fun setComplete(finished: Boolean) {
        complete.set(finished)
        signalGrew()
    }

    /** Stops the worker and waits for it. */
    override fun close() {
        requests.put(Request.Stop)
        worker.join()
    }

    /** Tells the worker to re-answer the current query after tracks or paths change. */
    private fun signalGrew() {
        requests.put(Request.Refresh)
    }

    // What:     `private fun <T> timedPush(action: () -> T): T` times one boundary call and records it.
    // Why:      The read-write lock is gone, so the slow-push log now times the shared-index call itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = timeBoundary(() => index.append(generation, paths));
    // ```
    /** Runs [action], records how long it took, and logs a call above the slow threshold. */
    private fun <T> timedPush(action: () -> T): T {
        /** When the call began. */
        val held: Long = System.nanoTime()
        try {
            return action()
        } finally {
            /** How long the call took. */
            val holdNanos: Long = System.nanoTime() - held
            longestPush.accumulateAndGet(holdNanos) { current, candidate -> maxOf(current, candidate) }
            totalPush.addAndGet(holdNanos)
            pushCount.incrementAndGet()
            if (holdNanos > SLOW_PUSH_NANOS) {
                logger("search push took ${holdNanos / NANOS_PER_MILLI} ms")
            }
        }
    }

    // What:     `private fun answerFor(...)` ranks one query on the shared index and packages the answer.
    // Why:      The shared index answers from immutable snapshots, so the worker reads one answer without a lock and
    //           retries only when a library replacement changed the generation, or the held list caught up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function answerFor(number, text, refresh) { /* search, convert, measure, log */ }
    // ```
    /** Ranks one query on the shared index and packages the answer. */
    private fun answerFor(number: Long, text: String, refresh: Boolean): SearchAnswer {
        /** When ranking began. */
        val started: Long = System.nanoTime()
        /** Shared answer, fed list and snapshot facts of one consistent read. */
        var shared: SharedSearchAnswer
        /** The list that the snapshot's positions belong to. */
        var tracks: PathsAndAddresses
        /** Number of tracks in the snapshot. */
        var knownTracks: Int
        /** Generation of the snapshot. */
        var currentGeneration: Long
        while (true) {
            /** Generation before searching. */
            val beforeGeneration: Long = index.generation().toLong()
            shared = index.search(text)
            /** The fed list read after the search. */
            val held: FedTracks = fed.get()
            /** Generation after searching. */
            val afterGeneration: Long = index.generation().toLong()
            /** Number of tracks after searching. */
            val afterTracks: Int = index.trackCount().toInt()
            if (beforeGeneration == afterGeneration &&
                held.generation == afterGeneration &&
                held.tracks.size >= afterTracks
            ) {
                tracks = held.tracks
                knownTracks = afterTracks
                currentGeneration = afterGeneration
                break
            }
        }
        /** The ranked state converted to today's core types, its addresses read from the list the index was fed. */
        val state: SearchState = sharedAnswerState(shared) { position -> tracks.uriAt(position) }
        /** The answer with its timing. */
        val answer = SearchAnswer(
            sequence = number,
            query = text,
            state = state,
            knownTracks = knownTracks,
            complete = complete.get(),
            refresh = refresh,
            generation = currentGeneration,
            elapsedMillis = (System.nanoTime() - started) / NANOS_PER_MILLI,
        )
        logger(
            "search answered seq=$number refresh=$refresh known=${answer.knownTracks} " +
                "complete=${answer.complete} ms=${answer.elapsedMillis}",
        )
        return answer
    }

    /** Ranks a query and delivers the answer, delivering the unavailable state when ranking fails. */
    private fun answerAndDeliver(number: Long, text: String, refresh: Boolean) {
        try {
            deliver(answerFor(number, text, refresh))
        } catch (expectedFailure: RuntimeException) {
            logger("search failed seq=$number: $expectedFailure")
            deliver(
                SearchAnswer(number, text, SearchState.Unavailable, 0, complete.get(), refresh, generation, 0.0),
            )
        }
    }

    // What:     `private fun work()` is the query worker's loop.
    // Why:      It coalesces requests, answers the newest query, and spaces refreshes so a scan's many batches cost
    //           one repaint per interval.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { const inbox = await drain(requests); /* newest query wins; refresh at most every interval */ }
    // ```
    /** Answers new queries at once and re-answers the current query after appends, at most once per interval. */
    private fun work() {
        /** The newest query, which refreshes re-answer. */
        var current: Request.Query? = null
        /** When the next refresh is due, or null when none is. */
        var refreshDue: Long? = null
        /** When the last answer was delivered. */
        var lastAnswer: Long = System.nanoTime()
        while (true) {
            /** How long to wait for the next message. */
            val waitNanos: Long = refreshDue?.let { due -> maxOf(0L, due - System.nanoTime()) } ?: IDLE_WAIT_NANOS
            /** Messages received, the first after waiting and the rest already queued. */
            val inbox = ArrayList<Request>()
            requests.poll(waitNanos, TimeUnit.NANOSECONDS)?.let { first ->
                inbox.add(first)
                requests.drainTo(inbox)
            }
            /** The newest query in the inbox, or null. */
            var newest: Request.Query? = null
            for (request in inbox) {
                when (request) {
                    is Request.Query -> newest = request
                    Request.Refresh -> if (refreshDue == null) {
                        refreshDue = lastAnswer + refreshIntervalMillis * NANOS_PER_MILLI.toLong()
                    }
                    Request.Stop -> return
                }
            }
            if (newest != null) {
                answerAndDeliver(newest.sequence, newest.text, refresh = false)
                lastAnswer = System.nanoTime()
                current = newest
                refreshDue = null
            } else if (refreshDue != null && System.nanoTime() >= refreshDue) {
                refreshDue = null
                current?.let { open -> answerAndDeliver(open.sequence, open.text, refresh = true) }
                lastAnswer = System.nanoTime()
            }
        }
    }
}
