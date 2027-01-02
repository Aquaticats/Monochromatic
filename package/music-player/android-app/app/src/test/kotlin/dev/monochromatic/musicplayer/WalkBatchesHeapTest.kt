// The heap a hundred thousand songs take through the first list of a folder: the walk's batches while the folder's
// file has not answered, and the same for a rescan without a change and with one song added.
//
// What:     `package dev.monochromatic.musicplayer` places these cases beside the app's own classes.
// Why:      they read the internal list, walk and first-list functions.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `CompletableDeferred<T>` is a promise one side of a case completes and another awaits.
// Why:      the file's list and the walk's pause are controlled by the case.
//
// In TS you'd write (pseudocode):
// ```ts
// const fed = Promise.withResolvers<void>();
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `Deferred<T>` is a promise somebody may await or cancel, held in a variable the case can let go.
// Why:      the scan is let go before the heap is counted without it, so what the scan's own frame held is not
//           charged to the list it answered.
//
// In TS you'd write (pseudocode):
// ```ts
// type Scan = Promise<FirstListOfFolder> & { cancel(): void };
// ```
import kotlinx.coroutines.Deferred

// What:     `Dispatchers.Default` is the thread pool for calculations.
// Why:      the walk and the file's list run beside each other as in the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // a worker pool
// ```
import kotlinx.coroutines.Dispatchers

// What:     `GlobalScope` is a coroutine scope that no caller's failure cancels.
// Why:      the case cancels and joins the scan itself.
//
// In TS you'd write (pseudocode):
// ```ts
// // an independent async task
// ```
import kotlinx.coroutines.GlobalScope

// What:     `DelicateCoroutinesApi` is the opt-in that `GlobalScope` asks for.
// Why:      the scan is started outside `runBlocking`, so the case can measure it while it waits.
//
// In TS you'd write (pseudocode):
// ```ts
// // @ts-expect-error: intentional detached task
// ```
import kotlinx.coroutines.DelicateCoroutinesApi

// What:     `async` starts a task and gives its promise.
// Why:      the first list of the folder is suspend code.
//
// In TS you'd write (pseudocode):
// ```ts
// const scanning = async () => { ... };
// ```
import kotlinx.coroutines.async

// What:     `awaitCancellation` suspends until the task is cancelled.
// Why:      a walk that has fed all its songs stands still while the file's list is still unanswered.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise(() => {});
// ```
import kotlinx.coroutines.awaitCancellation

// What:     `runBlocking` runs a coroutine on this thread and waits for it.
// Why:      a JUnit case is not asynchronous.
//
// In TS you'd write (pseudocode):
// ```ts
// // await at the top level
// ```
import kotlinx.coroutines.runBlocking

// What:     `assertEquals` compares expected and actual.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(actual).toBe(expected);
// ```
import org.junit.Assert.assertEquals

// What:     `assertSame` checks that two names point at one object.
// Why:      an unchanged rescan keeps the very list it compared with.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(actual).toBe(expected);
// ```
import org.junit.Assert.assertSame

// What:     `assertTrue` checks that something holds.
// Why:      each case states its memory bar.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(condition).toBe(true);
// ```
import org.junit.Assert.assertTrue

// What:     `Test` marks each method as a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

/** Songs of the library. */
private const val SONGS: Int = 100_000

/** Storage unit the walk files its rows under. */
private const val UNIT: String = "unit:invented"

/** Bytes a song more than one list that a start's shown batches may hold. */
private const val SHOWN_OVER_ONE_LIST_BYTES_PER_SONG: Long = 16L

/** Classes printed for each state. */
private const val CLASSES_PRINTED: Int = 8

/** Bytes a song more than two lists that a rescan may hold while the kept list and the walk stand beside each other. */
private const val SHOWN_OVER_TWO_LISTS_BYTES_PER_SONG: Long = 16L

/** Bytes a song more than the one list that the list at its end may hold. */
private const val END_OVER_ONE_LIST_BYTES_PER_SONG: Long = 16L

/** Number of the song after which the added song stands in path order. */
private const val ADDED_AFTER: Int = 12

/** Path of song [song] below the folder, shaped as an artist, an album and a title; index order is path order. */
private fun pathOf(song: Int): String {
    /** Path being built without a format string's temporary objects. */
    val path = StringBuilder("Artist ")
    appendPadded(path, song / 120, 4)
    path.append("/Album ")
    appendPadded(path, song / 12 % 10, 2)
    path.append('/')
    appendPadded(path, song % 12 + 1, 2)
    path.append(" - A Track Title ")
    appendPadded(path, song, 7)
    path.append(".flac")
    return path.toString()
}

/** Address of song [song], ending in no number so plain Java can hold it whole. */
private fun uriOf(song: Int): String = "u-$song-x"

/** Size the walk gives song [song]. */
private fun sizeOf(song: Int): Long = 1_000L + song

/** Time the walk gives song [song], in milliseconds. */
private fun millisOf(song: Int): Long = 1_700_000_000_000L + song

/** Path of the one added song, after the songs of the first album. */
private fun addedPath(): String = "Artist 0000/Album 00/13 - A Track Title 9999999.flac"

/** Address of the one added song. */
private fun addedUri(): String = "u-added-x"

/** Builds the whole list at once, in the order added; the answer is the list the app packs from a listing. */
private fun builtAtOnce(songs: Int, added: Boolean): PackedTracks {
    /** Columns being filled with every song. */
    val builder = PackedTracksBuilder()
    for (song in 0 until songs) {
        if (added && song == ADDED_AFTER) {
            /** The added song's path. */
            val path: String = addedPath()
            builder.add(
                uri = addedUri(),
                displayPath = path,
                sizeBytes = 5_000L,
                modifiedMs = millisOf(song),
                name = path.substringAfterLast('/'),
                unit = UNIT,
            )
        }
        /** The song's path. */
        val path: String = pathOf(song)
        builder.add(
            uri = uriOf(song),
            displayPath = path,
            sizeBytes = sizeOf(song),
            modifiedMs = millisOf(song),
            name = path.substringAfterLast('/'),
            unit = UNIT,
        )
    }
    return builder.snapshot()
}

/** Live bytes a whole list of [SONGS] songs takes, counted as what letting it go frees. */
private fun listAloneBytes(): Long {
    /** Holds the list until it is let go. */
    val hold = arrayOfNulls<PackedTracks>(1)
    hold[0] = builtAtOnce(SONGS, added = false)
    /** Heap with the list held. */
    val with: Long = liveHeapBytes()
    hold[0] = null
    /** Heap once the list is let go. */
    val without: Long = liveHeapBytes()
    return with - without
}

/** One whole list's bytes, measured once for the three cases of this class. */
private val aloneBytes: Long by lazy { listAloneBytes() }

/** Fails unless both lists hold the same addresses at the same paths in the same order. */
private fun assertSameTracks(got: PackedTracks, expected: PackedTracks, what: String) {
    assertEquals("$what: size", expected.size, got.size)
    assertTrue("$what: addresses and paths differ", got.holdsTheSameFiles(expected))
}

/**
 * Bytes a song the state at [snapshot] held over what stayed live after the flow was let go, printed with
 * the classes that make it up. Counting what letting go frees, not the growth since the case began, keeps
 * things earlier cases of the same JVM leave that are collected, or loaded for the first time, while this
 * case runs out of the count, as `TrackHeapTest` counts.
 */
private fun heldASong(
    way: String,
    name: String,
    snapshot: Pair<Long, Map<String, Long>>,
    without: Pair<Long, Map<String, Long>>,
): Long {
    /** Bytes a song of the state over what stayed. */
    val held: Long = (snapshot.first - without.first) / SONGS
    /** Classes holding more at the state than after the flow was let go, by bytes a song. */
    val classes: String = snapshot.second
        .map { (type, bytes) -> type to (bytes - (without.second[type] ?: 0L)) / SONGS }
        .filter { (_, bytes) -> bytes > 0L }
        .sortedByDescending { (_, bytes) -> bytes }
        .take(CLASSES_PRINTED)
        .joinToString { (type, bytes) -> "$type $bytes" }
    println("$way, $name: $held bytes a song ($classes)")
    return held
}

/** Fails unless [held] bytes per song stays under [bar] bytes, naming both and what the list alone needed. */
private fun assertUnderBar(held: Long, bar: Long, alone: Long, what: String) {
    /** Bytes the flow held. */
    val heldBytes: Long = held * SONGS
    assertTrue(
        "$what held $heldBytes bytes ($held a song); the list alone needs $alone bytes, the bar is $bar bytes",
        heldBytes <= bar,
    )
}

/** Feeds [songs] songs through the walk's batches to [show], with the added song when [added]. */
private suspend fun feedWalk(
    show: suspend (List<Track>) -> Unit,
    songs: Int,
    added: Boolean,
): FolderWalkList {
    /** The walk's rows, handing a batch over as it fills. */
    val walk = FolderWalkList(unit = UNIT, onBatch = { batch -> show(batch) })
    for (song in 0 until songs) {
        if (added && song == ADDED_AFTER) {
            /** The added song's path. */
            val path: String = addedPath()
            walk.add(addedUri(), path, 5_000L, millisOf(song), path.substringAfterLast('/'))
        }
        /** The song's path. */
        val path: String = pathOf(song)
        walk.add(uriOf(song), path, sizeOf(song), millisOf(song), path.substringAfterLast('/'))
    }
    walk.handOverRest()
    return walk
}

/** The heap the first list of a folder holds while its batches are fed and once it answers. */
class WalkBatchesHeapTest {
    /** A start at a hundred thousand songs: the walk's batches are fed while the file's list has not answered. */
    @OptIn(DelicateCoroutinesApi::class)
    @Test(timeout = 600_000L)
    fun aStartWithAHundredThousandSongsFedInBatchesHoldsTheListAlone() {
        /** What one whole list of the same songs needs, measured on this runtime. */
        val alone: Long = aloneBytes
        /** Completed once the walk fed every song and its last batch is shown; let go before the last count. */
        var fed: CompletableDeferred<Unit>? = CompletableDeferred()
        /** Completed to let the walk return its answer; let go before the last count. */
        var resume: CompletableDeferred<Unit>? = CompletableDeferred()
        /** A file's list that never answers, as a folder whose file holds no list; let go before the last count. */
        var fileList: CompletableDeferred<List<Pair<String, String>>>? = CompletableDeferred()
        /** The first list, built off this thread as the service builds it; let go before the last count. */
        var scanning: Deferred<FirstListOfFolder>? = GlobalScope.async(Dispatchers.Default) {
            firstListOfFolder(
                walkScope = this,
                fileList = requireNotNull(fileList),
                walk = { show ->
                    /** The walk, feeding its batches to the first list. */
                    val walk = FolderWalkList(unit = UNIT, onBatch = { batch -> show(batch) })
                    for (song in 0 until SONGS) {
                        /** The song's path. */
                        val path: String = pathOf(song)
                        walk.add(uriOf(song), path, sizeOf(song), millisOf(song), path.substringAfterLast('/'))
                    }
                    walk.handOverRest()
                    requireNotNull(fed).complete(Unit)
                    requireNotNull(resume).await()
                    walk.result(true)
                },
                unit = UNIT,
                onBatch = { _ -> },
            )
        }
        /** What the first list answered; let go before the last count. */
        var answer: FirstListOfFolder? = null
        /** The walk's own sorted answer, its rows packed and ordered; let go before the last count. */
        var got: PackedTracks? = null
        /** The same songs built into one list at once; let go before the last count. */
        var expected: PackedTracks? = null
        /** Heap with every batch shown and the file's list still unanswered. */
        var between: Pair<Long, Map<String, Long>>? = null
        /** Heap with the walk's answer held. */
        var settled: Pair<Long, Map<String, Long>>? = null
        try {
            runBlocking { requireNotNull(fed).await() }
            between = liveHeapSnapshot()
            requireNotNull(resume).complete(Unit)
            answer = runBlocking { requireNotNull(scanning).await() }
            got = requireNotNull(requireNotNull(answer).listing.tracks.packedRows())
            settled = liveHeapSnapshot()
            expected = builtAtOnce(SONGS, added = false)
            assertSameTracks(requireNotNull(got), requireNotNull(expected), "the start's list")
            // Ends the scan and lets go of everything it held, so the last count is what stays without the flow.
            requireNotNull(scanning).cancel()
            runBlocking { runCatching { requireNotNull(scanning).join() } }
            scanning = null
            answer = null
            got = null
            expected = null
            resume = null
            fed = null
            fileList = null
            /** Heap once the flow is let go. */
            val without: Pair<Long, Map<String, Long>> = liveHeapSnapshot()
            /** Bytes a song with every batch shown and the file's list still unanswered. */
            val highest: Long = heldASong(
                "start, batches at a hundred thousand",
                "between, all batches shown, the file's list not answered",
                requireNotNull(between),
                without,
            )
            assertUnderBar(
                highest,
                alone + SHOWN_OVER_ONE_LIST_BYTES_PER_SONG * SONGS,
                alone,
                "the start's shown batches",
            )
            /** Bytes a song with the walk's answer held. */
            val end: Long = heldASong(
                "start, batches at a hundred thousand",
                "the walk's answer held",
                requireNotNull(settled),
                without,
            )
            assertUnderBar(end, alone + END_OVER_ONE_LIST_BYTES_PER_SONG * SONGS, alone, "the start's answer")
        } finally {
            scanning?.cancel()
            runBlocking { runCatching { scanning?.join() } }
        }
    }

    /** A rescan of an unchanged hundred thousand songs: the walk's batches are fed before the kept list answers. */
    @OptIn(DelicateCoroutinesApi::class)
    @Test(timeout = 600_000L)
    fun aRescanOfAnUnchangedHundredThousandSongsFedInBatchesHoldsTheListAlone() {
        /** What one whole list of the same songs needs, measured on this runtime. */
        val alone: Long = aloneBytes
        /** The list the folder already has, built at once; let go before the last count. */
        var listed: PackedTracks? = builtAtOnce(SONGS, added = false)
        /** Completed once the walk fed every song and its last batch is shown; let go before the last count. */
        var fed: CompletableDeferred<Unit>? = CompletableDeferred()
        /** The kept list, answered once the walk has shown its batches; let go before the last count. */
        var fileList: CompletableDeferred<List<Pair<String, String>>>? = CompletableDeferred()
        /** The first list, built off this thread as the service builds it; let go before the last count. */
        var scanning: Deferred<FirstListOfFolder>? = GlobalScope.async(Dispatchers.Default) {
            firstListOfFolder(
                walkScope = this,
                fileList = requireNotNull(fileList),
                walk = { show ->
                    /** The walk that fed every song and stopped for the case to measure. */
                    val walk: FolderWalkList = feedWalk(show, SONGS, added = false)
                    requireNotNull(fed).complete(Unit)
                    awaitCancellation()
                    walk.result(true)
                },
                unit = UNIT,
                onBatch = { _ -> },
            )
        }
        /** What the first list answered; let go before the last count. */
        var answer: FirstListOfFolder? = null
        /** The list the answer holds; let go before the last count. */
        var got: PackedTracks? = null
        /** Heap with kept list and walk beside each other. */
        var between: Pair<Long, Map<String, Long>>? = null
        /** Heap with the kept list taken as the answer. */
        var settled: Pair<Long, Map<String, Long>>? = null
        try {
            runBlocking { requireNotNull(fed).await() }
            between = liveHeapSnapshot()
            requireNotNull(fileList).complete(PackedFileList(requireNotNull(listed)))
            answer = runBlocking { requireNotNull(scanning).await() }
            got = requireNotNull(requireNotNull(answer).listing.tracks.packedRows())
            settled = liveHeapSnapshot()
            assertTrue("the answer came from the kept list", requireNotNull(answer).fromFile)
            assertTrue("the answer takes the walk's place", requireNotNull(answer).takesPlace)
            assertSame("the unchanged list is the one built at once", listed, got)
            // Ends the scan and lets go of everything it held, so the last count is what stays without the flow.
            requireNotNull(scanning).cancel()
            runBlocking { runCatching { requireNotNull(scanning).join() } }
            scanning = null
            answer = null
            got = null
            listed = null
            fed = null
            fileList = null
            /** Heap once the flow is let go. */
            val without: Pair<Long, Map<String, Long>> = liveHeapSnapshot()
            /** Bytes a song with kept list and walk beside each other. */
            val highest: Long = heldASong(
                "unchanged rescan, batches at a hundred thousand",
                "between, all batches shown, the kept list not answered",
                requireNotNull(between),
                without,
            )
            assertUnderBar(
                highest,
                2 * alone + SHOWN_OVER_TWO_LISTS_BYTES_PER_SONG * SONGS,
                alone,
                "the unchanged rescan's shown batches",
            )
            /** Bytes a song with the kept list taken as the answer. */
            val end: Long = heldASong(
                "unchanged rescan, batches at a hundred thousand",
                "the kept list took the walk's place",
                requireNotNull(settled),
                without,
            )
            assertUnderBar(
                end,
                alone + END_OVER_ONE_LIST_BYTES_PER_SONG * SONGS,
                alone,
                "the unchanged rescan's answer",
            )
        } finally {
            scanning?.cancel()
            runBlocking { runCatching { scanning?.join() } }
        }
    }

    /** One song added to a hundred thousand: the walk's batches show it before the kept list answers without it. */
    @OptIn(DelicateCoroutinesApi::class)
    @Test(timeout = 600_000L)
    fun aRescanWithOneAddedSongFedInBatchesHoldsTheListAlone() {
        /** What one whole list of the same songs needs, measured on this runtime. */
        val alone: Long = aloneBytes
        /** The list the folder already has, built at once; let go before the last count. */
        var listed: PackedTracks? = builtAtOnce(SONGS, added = false)
        /** Completed once the walk fed every song and its last batch is shown; let go before the last count. */
        var fed: CompletableDeferred<Unit>? = CompletableDeferred()
        /** The kept list, answered once the walk has shown the added song; let go before the last count. */
        var fileList: CompletableDeferred<List<Pair<String, String>>>? = CompletableDeferred()
        /** The first list, built off this thread as the service builds it; let go before the last count. */
        var scanning: Deferred<FirstListOfFolder>? = GlobalScope.async(Dispatchers.Default) {
            firstListOfFolder(
                walkScope = this,
                fileList = requireNotNull(fileList),
                walk = { show ->
                    /** The walk that fed every song and stopped for the case to measure. */
                    val walk: FolderWalkList = feedWalk(show, SONGS, added = true)
                    requireNotNull(fed).complete(Unit)
                    awaitCancellation()
                    walk.result(true)
                },
                unit = UNIT,
                onBatch = { _ -> },
            )
        }
        /** What the first list answered; let go before the last count. */
        var answer: FirstListOfFolder? = null
        /** The list the answer holds, with the added song put in; let go before the last count. */
        var got: PackedTracks? = null
        /** The same songs built into one list at once; let go before the last count. */
        var expected: PackedTracks? = null
        /** Heap with kept list and walk beside each other. */
        var between: Pair<Long, Map<String, Long>>? = null
        /** Heap with the kept rows and the added song's order held. */
        var settled: Pair<Long, Map<String, Long>>? = null
        try {
            runBlocking { requireNotNull(fed).await() }
            between = liveHeapSnapshot()
            requireNotNull(fileList).complete(PackedFileList(requireNotNull(listed)))
            answer = runBlocking { requireNotNull(scanning).await() }
            got = requireNotNull(requireNotNull(answer).listing.tracks.packedRows())
            settled = liveHeapSnapshot()
            assertTrue("the answer came from the kept list", requireNotNull(answer).fromFile)
            assertTrue("the answer takes the walk's place", requireNotNull(answer).takesPlace)
            assertEquals("one more song than before", SONGS + 1, requireNotNull(got).size)
            expected = builtAtOnce(SONGS, added = true)
            assertSameTracks(requireNotNull(got), requireNotNull(expected), "the added song's list")
            // Ends the scan and lets go of everything it held, so the last count is what stays without the flow.
            requireNotNull(scanning).cancel()
            runBlocking { runCatching { requireNotNull(scanning).join() } }
            scanning = null
            answer = null
            got = null
            expected = null
            listed = null
            fed = null
            fileList = null
            /** Heap once the flow is let go. */
            val without: Pair<Long, Map<String, Long>> = liveHeapSnapshot()
            /** Bytes a song with kept list and walk beside each other. */
            val highest: Long = heldASong(
                "one added song, batches at a hundred thousand",
                "between, all batches shown, the kept list not answered",
                requireNotNull(between),
                without,
            )
            assertUnderBar(
                highest,
                2 * alone + SHOWN_OVER_TWO_LISTS_BYTES_PER_SONG * SONGS,
                alone,
                "the added song's shown batches",
            )
            /** Bytes a song with the kept rows and the added song's order held. */
            val end: Long = heldASong(
                "one added song, batches at a hundred thousand",
                "the kept list with the added song held",
                requireNotNull(settled),
                without,
            )
            assertUnderBar(end, alone + END_OVER_ONE_LIST_BYTES_PER_SONG * SONGS, alone, "the added song's answer")
        } finally {
            scanning?.cancel()
            runBlocking { runCatching { scanning?.join() } }
        }
    }
}
