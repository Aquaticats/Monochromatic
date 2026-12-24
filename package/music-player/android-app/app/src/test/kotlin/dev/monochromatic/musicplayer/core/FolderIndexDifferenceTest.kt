// Cases of the remembered difference between the media index listing and the last finished folder walk: what only
// the walk found stays in every later index listing, what only the index listed stays out, until a newer walk says
// otherwise, and a track the index later lists is never added twice.

// What:     `package dev.monochromatic.musicplayer.core` places these pure cases beside the difference class.
// Why:      the difference has no Android types and is tested on the host JVM without Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.Track` brings the one track value the listings hold.
// Why:      every listing is a list of tracks keyed by URI and ordered by display path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
import dev.monochromatic.musicplayer.Track

// What:     `import org.junit.Assert.assertEquals` compares two values in a case.
// Why:      each case checks the exact order and identity of the listed tracks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
// What:     `import kotlinx.coroutines.runBlocking` runs a block that may wait and returns when it is done.
// Why:      recording and laying the difference over a listing wait for a computing thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the cases would be async functions
// ```
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` checks a boolean precondition or result.
// Why:      one case proves a walk is not needed for an unchanged index.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertTrue` checks a boolean result.
// Why:      the walk-needed cases assert the decision directly.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks each method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `private const val INDEX_ONLY_URI` names a track only the media index lists.
// Why:      the cases reuse the same invented address instead of a magic string.
//
// In TS you'd write (pseudocode):
// ```ts
// const INDEX_ONLY_URI = "u-index";
// ```
private const val INDEX_ONLY_URI: String = "u-index-only"

// What:     `private const val SHARED_URI` names a track both sources list.
// Why:      the shared row must survive the overlay in its own position.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHARED_URI = "u-shared";
// ```
private const val SHARED_URI: String = "u-shared"

// What:     `private const val WALK_ONLY_URI` names a track only the folder walk finds.
// Why:      this is the track the owner's phone loses on every return to the front.
//
// In TS you'd write (pseudocode):
// ```ts
// const WALK_ONLY_URI = "u-walk";
// ```
private const val WALK_ONLY_URI: String = "u-walk-only"

// What:     `private const val LATER_WALK_ONLY_URI` names a second track only a newer walk finds.
// Why:      it proves a newer walk replaces the remembered difference.
//
// In TS you'd write (pseudocode):
// ```ts
// const LATER_WALK_ONLY_URI = "u-later";
// ```
private const val LATER_WALK_ONLY_URI: String = "u-later-only"

/** Verifies the remembered index-versus-walk difference and its per-folder overlay. */
class FolderIndexDifferenceTest {
    /** A shared track in the invented library. */
    private val shared: Track = Track(uri = SHARED_URI, displayPath = "Album/Shared.flac")

    /** The track only the media index lists. */
    private val indexOnly: Track = Track(uri = INDEX_ONLY_URI, displayPath = "Album/Index.flac")

    /** The track only the folder walk found. */
    private val walkOnly: Track = Track(uri = WALK_ONLY_URI, displayPath = "Album/Walk.flac")

    /** Clears the process-wide overlay before each case. */
    @Test
    fun theWalkOnlyTrackStaysInEveryLaterIndexListing() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared, walkOnly),
        )
        /** Tracks the later index listing overlays to. */
        val listed: List<Track> = FolderIndexWalkOverlay.apply(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
        )
        assertEquals(listOf(shared, walkOnly), listed)
        assertEquals(
            "a second later listing keeps the same track in",
            listOf(shared, walkOnly),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(indexOnly, shared)),
        )
    }

    /** A track only the index listed stays out of later listings until a walk lists it. */
    @Test
    fun theIndexOnlyTrackStaysOut() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared),
        )
        assertEquals(
            listOf(shared),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(indexOnly, shared)),
        )
    }

    /** A newer walk replaces the remembered difference. */
    @Test
    fun aNewerWalkReplacesTheDifference() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared, walkOnly),
        )
        /** A newer walk that found another extra track and both shared rows. */
        val laterWalkOnly: Track = Track(uri = LATER_WALK_ONLY_URI, displayPath = "Album/Later.flac")
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared, laterWalkOnly),
        )
        assertEquals(
            listOf(laterWalkOnly, shared),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(indexOnly, shared)),
        )
    }

    /** A walk-only track the index later lists is not added twice. */
    @Test
    fun aTrackTheIndexLaterListsIsNotAddedTwice() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(shared),
            walked = listOf(shared, walkOnly),
        )
        assertEquals(
            listOf(shared, walkOnly),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(walkOnly, shared)),
        )
    }

    /** Each folder keeps its own difference, so one folder's extra track never enters another folder. */
    @Test
    fun eachFolderKeepsItsOwnDifference() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "first",
            indexed = listOf(shared),
            walked = listOf(shared, walkOnly),
        )
        assertEquals(
            listOf(shared),
            FolderIndexWalkOverlay.apply(folderKey = "second", indexed = listOf(shared)),
        )
    }

    /** An unchanged listing comes back identical without a remembered difference. */
    @Test
    fun anUnchangedListingComesBackIdentical() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        /** The raw index listing of one call. */
        val indexed: List<Track> = listOf(shared, indexOnly)
        assertTrue(FolderIndexWalkOverlay.apply(folderKey = "fresh", indexed = indexed) === indexed)
    }

    /** The gate asks for a walk until one finished, then only when the index or the observer moved. */
    @Test(timeout = 10_000L)
    fun theGateNeedsAWalkOnlyWhenTheMarkOrTheObserverMoved() = runBlocking<Unit> {
        FolderWalkGate.clear()
        /** The media index mark of the first finished walk. */
        val mark: MediaStoreMark = MediaStoreMark(version = "v1", generation = 7L)
        assertTrue("no finished walk needs a walk", FolderWalkGate.needsWalk("tree", mark, 3L))
        FolderWalkGate.recordFinishedWalk("tree", mark, 3L)
        assertFalse(
            "the same mark and observer count need no walk",
            FolderWalkGate.needsWalk("tree", mark, 3L),
        )
        assertTrue(
            "a changed index version needs a walk",
            FolderWalkGate.needsWalk("tree", MediaStoreMark(version = "v2", generation = 7L), 3L),
        )
        assertTrue(
            "a changed index generation needs a walk",
            FolderWalkGate.needsWalk("tree", MediaStoreMark(version = "v1", generation = 8L), 3L),
        )
        assertTrue(
            "a folder observer report needs a walk",
            FolderWalkGate.needsWalk("tree", mark, 4L),
        )
        assertTrue(
            "another folder has no finished walk yet",
            FolderWalkGate.needsWalk("other", mark, 3L),
        )
    }

    /** An incomplete walk adds the tracks it found without dropping tracks only the index listed. */
    @Test(timeout = 10_000L)
    fun anIncompleteWalkAddsItsTracksWithoutDroppingIndexRows() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared, walkOnly),
            complete = false,
        )
        assertEquals(
            listOf(indexOnly, shared, walkOnly),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(indexOnly, shared)),
        )
    }

    /** An incomplete walk keeps an earlier complete walk's removals and still adds its own tracks. */
    @Test(timeout = 10_000L)
    fun anIncompleteWalkKeepsEarlierRemovalsAndAddsItsOwnTracks() = runBlocking<Unit> {
        FolderIndexWalkOverlay.clear()
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared),
        )
        FolderIndexWalkOverlay.record(
            folderKey = "tree",
            indexed = listOf(indexOnly, shared),
            walked = listOf(shared, walkOnly),
            complete = false,
        )
        assertEquals(
            listOf(shared, walkOnly),
            FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = listOf(indexOnly, shared)),
        )
    }

    /** Forgetting a finished walk makes the gate ask for a walk again. */
    @Test(timeout = 10_000L)
    fun forgettingAFinishedWalkMakesTheGateAskAgain() = runBlocking<Unit> {
        FolderWalkGate.clear()
        /** The media index mark of the forgotten walk. */
        val mark: MediaStoreMark = MediaStoreMark(version = "v1", generation = 7L)
        FolderWalkGate.recordFinishedWalk("tree", mark, 3L)
        assertFalse("the recorded walk needs no new walk", FolderWalkGate.needsWalk("tree", mark, 3L))
        FolderWalkGate.forgetFinishedWalk("tree")
        assertTrue("after an incomplete walk a walk is needed again", FolderWalkGate.needsWalk("tree", mark, 3L))
    }
}
