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
// Why:      Sequence numbers, generations, track URIs' timings and library numbers change from several threads.
//
// In TS you'd write (pseudocode):
// ```ts
// let sequence = 0;
// ```
import java.util.concurrent.atomic.AtomicLong
// What:     `import java.util.concurrent.atomic.AtomicReference` swaps the immutable URI list in one step.
// Why:      The shared index holds display paths only, so the service publishes its matching URI snapshot after writes.
//
// In TS you'd write (pseudocode):
// ```ts
// let uris: { generation: number; values: (string | null)[] } = { generation: 0, values: [] };
// ```
import java.util.concurrent.atomic.AtomicReference

/** The fewest time between two refresh answers: a scan appends many batches a second and one repaint is enough. */
const val SEARCH_REFRESH_INTERVAL_MILLIS: Long = 120L

/** Nanoseconds in a millisecond, for reporting latencies. */
private const val NANOS_PER_MILLI: Double = 1_000_000.0

/** Wait of an idle worker with no refresh due, which is effectively forever. */
private const val IDLE_WAIT_NANOS: Long = 3_600L * 1_000_000_000L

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

// What:     `private class LibraryUris(...)` pairs one library generation with its track URIs.
// Why:      The shared index holds display paths only, so the service keeps the URIs aligned with the generation
//           whose answer rows use them.
//
// In TS you'd write (pseudocode):
// ```ts
// type LibraryUris = { generation: number; uris: (string | null)[] };
// ```
/** Pairs one library generation with the track URIs whose positions it numbers. */
private class LibraryUris(
    /** Library generation these URIs belong to. */
    val generation: Long,
    /** URI of each track by library index, or null where the caller gave none. */
    val uris: List<String?>,
)

// What:     `class SearchService(...)` owns the shared index and the threads that read and extend it.
// Why:      The window thread must not wait for ranking, and a scan that adds tracks must not make a keystroke wait.
//
// In TS you'd write (pseudocode):
// ```ts
// const search = new SearchService((answer) => render(answer));
// search.query("cam");                  // answered on a worker, delivered to the callback
// search.append(generation, paths, uris) // publish an immutable snapshot, then re-answer the latest query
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

    /** Track URIs aligned with the shared index's current generation, swapped atomically after writes. */
    private val libraryUris = AtomicReference(LibraryUris(0L, emptyList()))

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

    // What:     `fun append(expectedGeneration: Long, paths: List<String>, uris: List<String>?): Boolean` adds tracks.
    // Why:      The shared index prepares and publishes the batch as one immutable snapshot; a feeder of a replaced
    //           library is refused, and the service records the matching URIs only when the batch lands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.append(generation, ["Artist/Song.flac"], ["content://..."]);
    // ```
    /** Appends tracks to library [expectedGeneration], or returns false when that library was replaced. */
    fun append(expectedGeneration: Long, paths: List<String>, uris: List<String>?): Boolean {
        /** Generation the shared index reports before the call. */
        val currentGeneration: Long = index.generation().toLong()
        if (currentGeneration != expectedGeneration) {
            logger("search append refused: library $expectedGeneration was replaced by $currentGeneration")
            return false
        }
        /** Whether the shared index accepted the batch. */
        val accepted: Boolean = timedPush { index.append(expectedGeneration.toULong(), paths) }
        if (!accepted) {
            logger(
                "search append refused: library $expectedGeneration was replaced by ${index.generation().toLong()}",
            )
            return false
        }
        /** URIs to append to the matching generation, with null slots where the caller gave none. */
        val added: List<String?> = List(paths.size) { position -> uris?.getOrNull(position) }
        libraryUris.updateAndGet { current ->
            if (current.generation != expectedGeneration) {
                current
            } else {
                LibraryUris(expectedGeneration, current.uris + added)
            }
        }
        signalGrew()
        return true
    }

    // What:     `fun replaceLibrary(paths: List<String>, uris: List<String>?): Long` starts a new library.
    // Why:      The shared index builds a fresh library beside the old one and swaps it in atomically, so the old
    //           library keeps answering until the new one is ready; a publication another writer preceded is retried
    //           under the next generation number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const generation = search.replaceLibrary(paths, uris);
    // ```
    /** Indexes [paths] as a new library, swaps it in and returns its number. */
    fun replaceLibrary(paths: List<String>, uris: List<String>?): Long {
        while (true) {
            /** Number of the library being published. */
            val number: Long = libraryNumber.incrementAndGet()
            /** Whether this publication won against other writers. */
            val published: Boolean = timedPush { index.replaceLibrary(number.toULong(), paths) }
            if (published) {
                /** URIs of the new library in track order. */
                val freshUris: List<String?> = List(paths.size) { position -> uris?.getOrNull(position) }
                libraryUris.updateAndGet { current ->
                    if (current.generation > number) current else LibraryUris(number, freshUris)
                }
                complete.set(false)
                logger("search library replaced generation=$number tracks=${paths.size}")
                signalGrew()
                return number
            }
            logger("search library replacement refused; retrying under a newer generation")
        }
    }

    // What:     `fun replacePaths(expectedGeneration: Long, newPaths: List<String>): Boolean` swaps display paths.
    // Why:      A scan can shrink the prefix every path shares, which changes the paths the pages show and the folder
    //           table, not the titles; a changed title cannot be swapped, so the service rebuilds the library instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.replacePaths(generation, relativeNames);
    // ```
    /** Replaces the display path of every track in library [expectedGeneration]; false when it was replaced. */
    fun replacePaths(expectedGeneration: Long, newPaths: List<String>): Boolean {
        /** Generation the shared index reports before the swap. */
        val currentGeneration: Long = index.generation().toLong()
        if (currentGeneration != expectedGeneration) {
            return false
        }
        /** Whether the shared index swapped the paths. */
        val swapped: Boolean = timedPush { index.replacePaths(expectedGeneration.toULong(), newPaths) }
        if (swapped) {
            signalGrew()
            return true
        }
        /** Generation after the refused swap. */
        val afterGeneration: Long = index.generation().toLong()
        if (afterGeneration != expectedGeneration) {
            return false
        }
        /** Tracks the shared index holds after the refused swap. */
        val heldTracks: Int = index.trackCount().toInt()
        if (heldTracks != newPaths.size) {
            logger("search path replacement refused: ${newPaths.size} paths for $heldTracks tracks")
            return false
        }
        logger("search paths changed a title; indexing the library again")
        /** URIs of the tracks the index holds, to index them again under the new paths. */
        val held: List<String> = libraryUris.get().uris.take(heldTracks).map { uri -> uri.orEmpty() }
        replaceLibrary(newPaths, held)
        complete.set(false)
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
    //           retries only when a library replacement changed the generation, or the URI snapshot caught up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function answerFor(number, text, refresh) { /* search, convert, measure, log */ }
    // ```
    /** Ranks one query on the shared index and packages the answer. */
    private fun answerFor(number: Long, text: String, refresh: Boolean): SearchAnswer {
        /** When ranking began. */
        val started: Long = System.nanoTime()
        /** Shared answer, track URIs and snapshot facts of one consistent read. */
        var shared: SharedSearchAnswer
        /** URIs that belong to the snapshot's generation. */
        var uris: List<String?>
        /** Number of tracks in the snapshot. */
        var knownTracks: Int
        /** Generation of the snapshot. */
        var currentGeneration: Long
        while (true) {
            /** Generation before searching. */
            val beforeGeneration: Long = index.generation().toLong()
            shared = index.search(text)
            /** URI snapshot read after the search. */
            val uriSnapshot = libraryUris.get()
            /** Generation after searching. */
            val afterGeneration: Long = index.generation().toLong()
            /** Number of tracks after searching. */
            val afterTracks: Int = index.trackCount().toInt()
            if (beforeGeneration == afterGeneration &&
                uriSnapshot.generation == afterGeneration &&
                uriSnapshot.uris.size == afterTracks
            ) {
                uris = uriSnapshot.uris
                knownTracks = afterTracks
                currentGeneration = afterGeneration
                break
            }
        }
        /** The ranked state converted to today's core types. */
        val state: SearchState = sharedAnswerState(shared, uris)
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
