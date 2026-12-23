// The present facade, MusicFolderCache, behind the interface the folder's owner asks.
// The present facade asks the provider while it is made and polls instead of waking, so this file does the
// making on the answer thread and waits there itself. It goes away once the facade takes the interface on.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      it sits between the owner and the present facade.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives the resolver and the app's files.
// Why:      the present facade needs both.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      the facade is made for the tree address of the folder.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri
// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

/** Longest the answer thread sleeps between two looks for an answer it expects, in milliseconds. */
private const val ANSWER_POLL_CEILING_MS: Long = 1_000L

/** First sleep between two looks for an answer, in milliseconds; each empty look doubles it. */
private const val ANSWER_POLL_FIRST_MS: Long = 20L

/** Code the native answer gives the event of an opened folder. */
private const val OPENED_EVENT_KIND: Int = 1

/** Nanoseconds in one millisecond, to turn the provider's times into the facts file's. */
private const val NANOS_PER_MILLI: Long = 1_000_000L

/**
 * What:
 * `class` implementing the interface over the present `MusicFolderCache`.
 * Why:
 * making it asks nothing; every provider call of the making happens in `start`.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PresentMusicFolderFacade implements MusicFolderFacade {}
 * ```
 */
internal class PresentMusicFolderFacade(
    /** Application context handed to the present facade. */
    private val context: Context,
    /** Tree address of the folder. */
    private val folder: Uri,
) : MusicFolderFacade {
    /** Java monitor guarding every field below; held only across calls that return at once. */
    private val lock: Object = Object()

    /** The present facade once made, and null again once released. */
    private var cache: MusicFolderCache? = null

    /** Whether [close] was called. */
    private var closed: Boolean = false

    /** Walks handed over before the facade was made. */
    private val waitingWalks: MutableList<FolderWalkResult> = mutableListOf()

    /** Answers still to come: one for the opening and one for each look. */
    private var expected: Int = 0

    /** Whether any write of this folder worked in this process. */
    private var wrote: Boolean = false

    /** Makes the present facade and opens it, on the answer thread. */
    override fun start() {
        /** The made facade; making it asks the provider, so it is outside the lock. */
        val made = MusicFolderCache(context = context, openedTreeUri = folder)
        synchronized(lock) {
            if (closed) {
                return
            }
            cache = made
            made.start()
            expected += 1
            waitingWalks.forEach { walk -> send(made, walk) }
            waitingWalks.clear()
        }
    }

    /** Polls until an answer is ready or [close] was called. */
    override fun nextEvent(): MusicFolderAnswer? {
        /** Sleep before the next look for an expected answer. */
        var pause: Long = ANSWER_POLL_FIRST_MS
        synchronized(lock) {
            while (true) {
                if (closed) {
                    cache?.close()
                    cache = null
                    return null
                }
                if (expected == 0) {
                    lock.wait()
                    continue
                }
                /** Answer that is ready, or null. */
                val event: MusicFolderEventResult? = cache?.pollEvent()
                if (event != null) {
                    expected -= 1
                    return answerOf(event)
                }
                lock.wait(pause)
                pause = minOf(pause + pause, ANSWER_POLL_CEILING_MS)
            }
        }
    }

    /** Hands the walk on, or keeps it until the facade is made. */
    override fun look(walk: FolderWalkResult) {
        synchronized(lock) {
            if (closed) {
                return
            }
            /** The present facade, or null while it is being made. */
            val current: MusicFolderCache? = cache
            if (current == null) {
                waitingWalks.add(walk)
            } else {
                send(current, walk)
            }
        }
    }

    /** Asks the present facade, which answers null before it is made. */
    override fun trackUriOf(path: String): String? = synchronized(lock) { cache?.trackUriOf(path) }

    /** Wakes the answer thread, which then releases the facade. */
    override fun close() {
        synchronized(lock) {
            closed = true
            lock.notifyAll()
        }
    }

    /** Hands one walk to the present facade; the caller holds [lock]. */
    private fun send(current: MusicFolderCache, walk: FolderWalkResult) {
        // A provider whose document ids say nothing about paths needs the walk's own pairs.
        walk.tracks.forEach { track -> current.rememberWalkTrack(track.displayPath, track.uri) }
        current.look(
            paths = walk.files.map { file -> file.pathBelowFolder },
            sizes = LongArray(walk.files.size) { index -> walk.files[index].sizeBytes },
            times = LongArray(walk.files.size) { index -> walk.files[index].modifiedMs * NANOS_PER_MILLI },
            ended = walk.complete,
        )
        expected += 1
        lock.notifyAll()
    }

    /** Turns the present facade's answer into the owner's; the caller holds [lock]. */
    private fun answerOf(event: MusicFolderEventResult): MusicFolderAnswer {
        /** Levels of the paths that carry one. */
        val levels: List<MusicFolderLevel> = event.paths.indices.mapNotNull { index ->
            event.gains.getOrNull(index)?.takeUnless { gain -> gain.isNaN() }?.let { gain ->
                MusicFolderLevel(path = event.paths[index], gain = gain, kind = event.kinds[index])
            }
        }
        if (event.kind == OPENED_EVENT_KIND) {
            return MusicFolderAnswer.Opened(paths = event.paths.toList(), levels = levels)
        }
        wrote = wrote || event.written > 0
        /** The failed write; the present answer carries neither the exception nor the bytes needed. */
        val failure: MusicFolderWriteFailureReport? = if (event.errorCode == MUSIC_FOLDER_ERROR_NONE) {
            null
        } else {
            MusicFolderWriteFailureReport(
                errorCode = event.errorCode,
                failure = null,
                earlierWriteWorked = wrote,
                bytesNeeded = null,
            )
        }
        return MusicFolderAnswer.Written(
            levels = levels,
            noLongerCounting = event.changedPaths.toList(),
            recordsWritten = event.written,
            failure = failure,
        )
    }
}
