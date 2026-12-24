// Cases of the first list of a folder the media index has nothing for.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the function is internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `CompletableDeferred<T>` is a promise the case resolves itself.
// Why:      a hanging folder is one that is never resolved.
//
// In TS you'd write (pseudocode):
// ```ts
// Promise.withResolvers();
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `awaitCancellation` waits until the task is cancelled.
// Why:      a walk that hangs is stood in for by it.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise(() => {});
// ```
import kotlinx.coroutines.awaitCancellation

// What:     `launch` starts a task beside the running one.
// Why:      a file's answer that comes after the walk's first folder is stood in for by it.
//
// In TS you'd write (pseudocode):
// ```ts
// queueMicrotask(answer);
// ```
import kotlinx.coroutines.launch

// What:     `runBlocking` runs tasks on this thread until they are done.
// Why:      a JUnit case is not asynchronous.
//
// In TS you'd write (pseudocode):
// ```ts
// await run();
// ```
import kotlinx.coroutines.runBlocking

// What:     `Test` marks each method as a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `assertEquals` compares what was expected with what came.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` checks that something holds.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

/** A wait short enough for a test to sit out. */
private const val SHORT_WAIT_MILLIS: Long = 200L

/** Nanoseconds in a millisecond. */
private const val NANOS_PER_MILLI: Long = 1_000_000L

/** Size of the folder whose start was seen slow. */
private const val KEPT_TRACKS: Int = 20_000

/** Pins which of the file's list and the walk is listed first. */
class FirstListOfFolderTest {
    private val walked: Track = Track(uri = "uri:walked", displayPath = "walked.flac")

    private val walk: FolderWalkResult = FolderWalkResult(tracks = listOf(walked), files = emptyList(), complete = true)

    private val shown: MutableList<String> = mutableListOf()

    private fun first(
        fileList: CompletableDeferred<List<Pair<String, String>>>,
        walking: suspend (suspend (List<Track>) -> Unit) -> FolderWalkResult,
    ): FirstListOfFolder = runBlocking {
        firstListOfFolder(this, fileList, walking, SHORT_WAIT_MILLIS) { batch ->
            shown.addAll(batch.map { track -> track.uri })
        }
    }

    @Test(timeout = 10_000L)
    fun theFilesListStandsInWhileTheWalkHasShownNothing() {
        val answer = first(CompletableDeferred(listOf("uri:b" to "b", "uri:a" to "a"))) { awaitCancellation() }
        assertTrue(answer.fromFile)
        assertEquals(listOf("uri:a", "uri:b"), answer.listing.tracks.map { track -> track.uri })
        assertEquals(listOf("uri:a", "uri:b"), shown)
    }

    @Test(timeout = 10_000L)
    fun aFileThatHangsLeavesTheWalkTheFirstList() {
        /** How long the walk's offer of its first tracks took. */
        var offered = 0L
        val answer = first(CompletableDeferred()) { show ->
            val before: Long = System.nanoTime()
            show(walk.tracks)
            offered = (System.nanoTime() - before) / NANOS_PER_MILLI
            walk
        }
        // Held back for the whole wait and then shown, not held until the walk ends.
        assertTrue("offered after $offered ms", offered in SHORT_WAIT_MILLIS..<FILE_ANSWER_LIMIT_MS)
        assertEquals(false, answer.fromFile)
        assertEquals(walk, answer.listing)
        assertEquals(listOf("uri:walked"), shown)
    }

    // The start that was seen on an emulator: the walk's first folder is read before a large file's list is, so the
    // whole folder was shown as it came although the file holds the list.
    @Test(timeout = 10_000L)
    fun aKeptListOfTwentyThousandIsShownWholeBeforeTheFirstFolderRead() {
        /** As many tracks as the start that was seen slow. */
        val kept: List<Pair<String, String>> =
            List(KEPT_TRACKS) { index -> "uri:${1_000_000 + index}" to "${1_000_000 + index}.flac" }
        val list: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()
        val answer = runBlocking {
            firstListOfFolder(this, list, walk = { show ->
                // The file answers only after the walk has read its first folder and offers it.
                this@runBlocking.launch { list.complete(kept) }
                show(walk.tracks)
                walk
            }) { batch -> shown.addAll(batch.map { track -> track.uri }) }
        }
        assertTrue(answer.fromFile)
        assertEquals(kept.map { pair -> pair.first }, shown)
    }

    // Size, time and unit are what says which file a row is: a row without them is asked of its folder again and, in
    // the sweep's eyes, is another file than the one that was measured.
    @Test(timeout = 10_000L)
    fun aKeptListCarriesSizeTimeAndUnitSoNothingIsAskedForOrMeasuredAgain() {
        /** What a walk of the same folder says of the file. */
        val walkedRows = PackedTracksBuilder()
        walkedRows.add(uri = "uri:a", displayPath = "album/a.flac", sizeBytes = 123L, modifiedMs = 45_678L, unit = "folder")
        val byWalk: PackedTracks = walkedRows.snapshot()
        val answer = runBlocking {
            firstListOfFolder(
                walkScope = this,
                fileList = CompletableDeferred(listOf("uri:a" to "album/a.flac")),
                walk = { awaitCancellation() },
                factsOfFile = { mapOf("album/a.flac" to FileFacts(123L, 45_678L)) },
                unit = "folder",
            ) { batch -> shown.addAll(batch.map { track -> track.uri }) }
        }
        val kept: PackedTracks = requireNotNull(answer.listing.tracks.packedRows())
        assertEquals(false, kept.isNotKnownYet(0))
        // Without this the row's page asks the folder's provider about the file.
        val meta = requireNotNull(cacheMetasOf(answer.listing.tracks)(0))
        assertEquals(123L, meta.size)
        assertEquals("folder", meta.unit)
        // Without this the sweep takes the file for a changed one and measures it again.
        assertEquals(byWalk.signatureAt(0), kept.signatureAt(0))
        assertEquals(byWalk.exactSignatureAt(0), kept.exactSignatureAt(0))
    }

    @Test(timeout = 10_000L)
    fun aWalkThatShowedTracksKeepsItsPlace() {
        val list: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()
        val answer = first(list) { show ->
            show(walk.tracks)
            list.complete(listOf("uri:a" to "a"))
            walk
        }
        assertEquals(false, answer.fromFile)
        assertEquals(listOf("uri:walked"), shown)
    }

    @Test(timeout = 10_000L)
    fun anEmptyListWaitsForTheWalk() {
        val answer = first(CompletableDeferred(emptyList())) { walk }
        assertEquals(walk, answer.listing)
        assertEquals(false, answer.fromFile)
    }
}
