// Folder queries asked ahead of the walk, keeping the walk's folder order and every side effect unchanged.

package dev.monochromatic.musicplayer

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.FolderWalkAskerSearch
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive

/** One pending directory in the depth-first walk: the document to list and the path its children hang under. */
internal data class Frame(
    /** Document id of the folder to list. */
    val documentId: String,
    /** Display path prefix its children hang under. */
    val prefix: String,
)

/** Outcome of one folder query asked ahead of the walk. */
internal sealed class FolderQueryOutcome {
    /** Provider answered this cursor, which may be null. */
    class Answered(
        /** Cursor the provider answered, or null when it answered none. */
        val cursor: android.database.Cursor?,
    ) : FolderQueryOutcome()

    /** Provider threw this failure while the query ran. */
    class Failed(
        /** The failure the provider threw. */
        val failure: Exception,
    ) : FolderQueryOutcome()
}

/** One query asked ahead of the walk and whether the walk has taken its answer. */
private class AskedQuery {
    /** Job asking this folder's query; assigned before it starts. */
    lateinit var job: Deferred<FolderQueryOutcome>

    /** Whether the walk has taken the answer, so its cursor already belongs to the walk. */
    var taken: Boolean = false

    /** Whether the query finished and its answer waits for the walk. */
    var answered: Boolean = false
}

/**
 * Queries folders ahead of the walk on the walk's coroutine scope.
 * The walk still pops and processes every folder in the same order, so its list, batches, folder lock reports,
 * completeness and comparison with the held list stay as they were.
 */
internal class FolderWalkAhead(
    /** Resolver whose provider answers the folder queries. */
    private val resolver: ContentResolver,
    /** Granted tree the queried folders belong to. */
    private val treeUri: Uri,
    /** Columns the walk asks for. */
    private val projection: Array<String>,
    /** Coroutine scope the askers run in. */
    private val scope: CoroutineScope,
    /** Fixed number of askers for a measurement, or null to search for the number. */
    private val fixedAskers: Int?,
    /** Whether a song file is open on the drive now. */
    private val songFileOpen: () -> Boolean,
) {
    /** Search for the asker count, or null when [fixedAskers] is given. */
    private val search: FolderWalkAskerSearch? =
        if (fixedAskers == null) FolderWalkAskerSearch.forRatesThatJump(MAX_UNANSWERED_CALLS) else null

    /** Guards the counters, window and query map shared by the walk and the asker threads. */
    private val lock: Any = Any()

    /** Queries in flight or waiting to be taken, keyed by folder document id. */
    private val asked: MutableMap<String, AskedQuery> = HashMap()

    /** Queries started and not yet answered. */
    private var inFlight: Int = 0

    /** Answered queries the walk has not taken yet. */
    private var waitingAnswers: Int = 0

    /** When the running rate window began, in nanoseconds. */
    private var windowStartNanos: Long = System.nanoTime()

    /** Answers counted in the running window. */
    private var answersInWindow: Int = 0

    /** Number of folder queries allowed at once now. */
    fun allowed(): Int = synchronized(lock) { allowedLocked() }

    /** Number the search or fixed setting wants now, under the lock. */
    private fun wantedLocked(): Int = fixedAskers ?: search!!.allowed()

    /** Number allowed under the lock, with the song-file guard of the desktop walk. */
    private fun allowedLocked(): Int {
        /** Number the search or fixed setting wants now. */
        val wanted: Int = wantedLocked()
        // While a song file is open on the drive, the desktop walk asks only the folder it waits for when the
        // search would try more than two; that keeps a trial of four from delaying the song read.
        if (wanted > 2 && songFileOpen()) {
            return 1
        }
        return wanted
    }

    /** Starts queries for pending folders, next to be walked first, while askers and buffer have room. */
    fun fill(pending: ArrayDeque<Frame>, visited: Set<String>) {
        /** Jobs created under the lock and started after it is released. */
        val starting: MutableList<Deferred<FolderQueryOutcome>> = mutableListOf()
        synchronized(lock) {
            /** Askers still allowed in this turn. */
            var room: Int = minOf(allowedLocked() - inFlight, allowedLocked() - waitingAnswers)
            /** Index in the pending deque, starting at the stack top the walk takes next. */
            var index: Int = pending.size - 1
            while (index >= 0 && room > 0) {
                /** Folder frame the walk would take at this place. */
                val frame: Frame = pending[index]
                index -= 1
                if (frame.documentId !in visited && !asked.containsKey(frame.documentId)) {
                    /** Entry of this folder's query. */
                    val entry: AskedQuery = AskedQuery()
                    /** Query of this folder, started after the lock is released. */
                    val job: Deferred<FolderQueryOutcome> = scope.async(start = CoroutineStart.LAZY) {
                        askAndNote(documentId = frame.documentId, entry = entry)
                    }
                    entry.job = job
                    asked[frame.documentId] = entry
                    inFlight += 1
                    starting.add(job)
                    room -= 1
                }
            }
        }
        for (job in starting) {
            job.start()
        }
    }

    /** Whether [documentId] has a query already asked. */
    fun has(documentId: String): Boolean = synchronized(lock) { asked.containsKey(documentId) }

    /** Waits for the already asked query of [documentId], or null when none was asked. */
    suspend fun take(documentId: String): FolderQueryOutcome? {
        /** The asked query being taken, or null when none was asked. */
        val query: AskedQuery = synchronized(lock) { asked[documentId] } ?: return null
        try {
            /** Answer of the query. */
            val answer: FolderQueryOutcome = query.job.await()
            query.taken = true
            return answer
        } catch (cancellation: CancellationException) {
            discard(query = query)
            throw cancellation
        } finally {
            synchronized(lock) {
                if (asked.remove(documentId) === query && query.answered) {
                    waitingAnswers -= 1
                }
            }
        }
    }

    /** Asks one folder's children query, notes its answer for the rate window, and keeps its cursor or failure. */
    private suspend fun askAndNote(documentId: String, entry: AskedQuery): FolderQueryOutcome {
        /** What the provider answered or threw. */
        val answer: FolderQueryOutcome = ask(documentId = documentId)
        synchronized(lock) {
            /** Allowed askers when this answer arrived. */
            val allowedNow: Int = wantedLocked()
            /** Whether every asker slot was busy when this answer arrived. */
            val wasFull: Boolean = inFlight >= allowedNow
            inFlight -= 1
            entry.answered = true
            waitingAnswers += 1
            if (search != null) {
                judgeRateLocked(wasFull = wasFull)
            }
        }
        return answer
    }

    /** Counts one answer and lets the search take the rate when enough came with all askers busy. */
    private fun judgeRateLocked(wasFull: Boolean) {
        /** Now in nanoseconds. */
        val now: Long = System.nanoTime()
        if (!wasFull) {
            resetWindowLocked(now = now)
            return
        }
        answersInWindow += 1
        /** How long the running window has run, in nanoseconds. */
        val elapsed: Long = now - windowStartNanos
        /** Answers needed before the rate says anything. */
        val needed: Int = search!!.allowed() * ANSWERS_FOR_A_RATE
        if (elapsed < WINDOW_NANOS || answersInWindow < needed) {
            return
        }
        /** Answers per second in this window. */
        val rate: Double = answersInWindow.toDouble() / (elapsed.toDouble() / 1_000_000_000.0)
        search.next(rate = rate)
        resetWindowLocked(now = now)
    }

    /** Starts a new window at [now]. */
    private fun resetWindowLocked(now: Long) {
        windowStartNanos = now
        answersInWindow = 0
    }

    /** Asks one folder's children query and keeps its cursor or failure for the walk. */
    private suspend fun ask(documentId: String): FolderQueryOutcome {
        /** Cursor the provider answered, closed if this query is cancelled after it returns. */
        var cursor: android.database.Cursor? = null
        try {
            currentCoroutineContext().ensureActive()
            /** Uri listing this folder's children within the granted tree. */
            val childrenUri: Uri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, documentId)
            cursor = resolver.query(childrenUri, projection, null, null, null)
            currentCoroutineContext().ensureActive()
            return FolderQueryOutcome.Answered(cursor = cursor)
        } catch (cancellation: CancellationException) {
            cursor?.close()
            throw cancellation
        } catch (failure: Exception) {
            return FolderQueryOutcome.Failed(failure = failure)
        }
    }

    /** Drops an asked query and closes its cursor if that already arrived. */
    private fun discard(query: AskedQuery) {
        if (query.taken) {
            return
        }
        query.taken = true
        /** Job of the dropped query. */
        val job: Deferred<FolderQueryOutcome> = query.job
        if (job.isCompleted) {
            closeCompleted(job = job)
        } else {
            job.invokeOnCompletion { cause ->
                if (cause == null) {
                    closeCompleted(job = job)
                }
            }
            job.cancel()
        }
    }

    /** Closes the cursor of a completed query nobody took. */
    @OptIn(ExperimentalCoroutinesApi::class)
    private fun closeCompleted(job: Deferred<FolderQueryOutcome>) {
        try {
            /** Completed answer of the job. */
            val answer: FolderQueryOutcome = job.getCompleted()
            if (answer is FolderQueryOutcome.Answered) {
                answer.cursor?.close()
            }
        } catch (cancelled: IllegalStateException) {
            // A cancelled job has no completed answer to read.
        } catch (cancelled: CancellationException) {
            // A cancelled job has no completed answer to read.
        }
    }

    /** Cancels every query still held and closes any cursor the walk will not take. */
    fun close() {
        /** Entries to discard after the map is cleared. */
        val entries: List<AskedQuery> = synchronized(lock) {
            /** Every entry held now. */
            val held: List<AskedQuery> = asked.values.toList()
            asked.clear()
            inFlight = 0
            waitingAnswers = 0
            held
        }
        for (entry in entries) {
            discard(query = entry)
        }
    }

    private companion object {
        /** Rate windows last at least this long. */
        const val WINDOW_NANOS: Long = 200_000_000L

        /** Answers for each allowed asker a window needs before its rate says anything. */
        const val ANSWERS_FOR_A_RATE: Int = 2
    }
}
