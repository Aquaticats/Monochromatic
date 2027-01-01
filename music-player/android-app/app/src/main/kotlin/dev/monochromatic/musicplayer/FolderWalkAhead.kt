// Folder queries asked ahead of the walk, keeping the walk's folder order and every side effect unchanged.

package dev.monochromatic.musicplayer

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import android.util.Log
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive

/**
 * How many folder queries the walk asks ahead at once.
 * Measured over a provider serving many calls at once, 3 rounds in turns: on 400 folders at 30 ms four askers
 * took 0.255 (0.249 to 0.256) of one asker's time; on 10,000 flat folders at 1 ms, 0.264 (0.263 to 0.267).
 * Round 1 at 5 ms had eight take 0.130; four bounds the answered cursors held to four.
 */
internal const val FOLDER_ASKERS: Int = 4

/**
 * How many folders below [treeUri] are asked at once: one of the device's own storage, several of any other provider,
 * as a cloud drive's, whose answers take their time on the way.
 *
 * On a Pixel 6 with 4,423 songs on its own storage, walks of a fresh start took 9.0 to 16.6 s with four askers
 * (six walks, 2026-12-26) and 8.5 to 10.8 s with one the day before: several gain nothing there and only work beside
 * the music.
 */
internal fun folderAskersOf(treeUri: Uri): Int =
    if (treeUri.authority == EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) 1 else FOLDER_ASKERS

/** Log tag for a dropped folder query whose answer could not be read. */
private const val FOLDER_WALK_AHEAD_TAG: String = "FolderWalkAhead"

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

/** One folder query asked ahead and the walk's deferred answer; held until the walk takes it or closes. */
private class AskedAhead(
    /** Document id of the folder asked. */
    val documentId: String,
    /** Job of the query, answering with its cursor or failure. */
    val job: Deferred<FolderQueryOutcome>,
) {
    /** Whether the walk has taken the answer, so its cursor is no longer ours to close. */
    var taken: Boolean = false
}

/**
 * Queries folders ahead of the walk on the walk's coroutine scope, at most [FOLDER_ASKERS] at once.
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
) {
    /** Queries asked ahead and not yet taken by the walk; at most [FOLDER_ASKERS] entries. */
    private val asked: MutableList<AskedAhead> = mutableListOf()

    /** Starts queries for pending folders, next to be walked first, while fewer than [askers] are asked. */
    fun fill(pending: ArrayDeque<Frame>, visited: Set<String>, askers: Int = FOLDER_ASKERS) {
        if (askers <= 1) {
            return
        }
        /** Index in the pending deque, starting at the stack top the walk takes next. */
        var index: Int = pending.size - 1
        while (index >= 0 && asked.size < askers) {
            /** Folder frame the walk would take at this place. */
            val frame: Frame = pending[index]
            index -= 1
            // A folder already listed, or already asked by another frame of a loop, is not asked again.
            if (frame.documentId !in visited && asked.none { entry -> entry.documentId == frame.documentId }) {
                /** Query of this folder, run on the walk's scope. */
                val job: Deferred<FolderQueryOutcome> = scope.async(start = CoroutineStart.DEFAULT) {
                    ask(documentId = frame.documentId)
                }
                asked.add(AskedAhead(documentId = frame.documentId, job = job))
            }
        }
    }

    /** Whether [documentId] has a query already asked. */
    fun has(documentId: String): Boolean = asked.any { entry -> entry.documentId == documentId }

    /** Waits for the already asked query of [documentId], or null when none was asked. */
    suspend fun take(documentId: String): FolderQueryOutcome? {
        /** The asked query being taken, or null when none was asked. */
        val query: AskedAhead = asked.firstOrNull { entry -> entry.documentId == documentId } ?: return null
        try {
            /** Answer of the query. */
            val answer: FolderQueryOutcome = query.job.await()
            query.taken = true
            return answer
        } catch (cancellation: CancellationException) {
            discard(query = query)
            throw cancellation
        } finally {
            asked.remove(query)
        }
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
        } catch (expectedFailure: Exception) {
            // Another app's provider can fail in any way, a database error for one, and only its folder is lost:
            // what escapes here would end the whole walk. The walk throws it again where it reads this folder.
            return FolderQueryOutcome.Failed(failure = expectedFailure)
        }
    }

    /** Drops an asked query and closes its cursor if that already arrived. */
    private fun discard(query: AskedAhead) {
        if (query.taken) {
            return
        }
        query.taken = true
        /** Job of the dropped query. */
        val job: Deferred<FolderQueryOutcome> = query.job
        if (job.isCompleted) {
            if (!job.isCancelled) {
                closeCompleted(job = job)
            }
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
            Log.w(FOLDER_WALK_AHEAD_TAG, "a closed query has no completed answer", cancelled)
        } catch (cancelled: CancellationException) {
            Log.w(FOLDER_WALK_AHEAD_TAG, "a closed query was cancelled", cancelled)
        }
    }

    /** Cancels every query still held and closes any cursor the walk will not take. */
    fun close() {
        /** Entries to discard before the list is cleared. */
        val entries: List<AskedAhead> = asked.toList()
        asked.clear()
        for (entry in entries) {
            discard(query = entry)
        }
    }
}
