// Cases of a folder walk's result: the tracks, the file entries a later task writes into the music folder, whether
// every folder was listed, and how an incomplete walk keeps the tracks of folders it could not list while adding the
// ones it did list.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Verifies the folder walk result value and the tracks kept from an incomplete walk. */
class FolderWalkResultTest {
    /** The track both the previous library and the walk know. */
    private val shared = Track(uri = "content://invented/shared", displayPath = "Album/Shared.flac")

    /** A track of a folder the incomplete walk could not list. */
    private val unlisted = Track(uri = "content://invented/unlisted", displayPath = "Lost/Kept.flac")

    /** A track the incomplete walk newly found. */
    private val added = Track(uri = "content://invented/added", displayPath = "Album/Added.flac")

    /** The playing or selected track that the incomplete walk did not reach. */
    private val playing = Track(uri = "content://invented/playing", displayPath = "Now/Playing.opcode")

    /** A complete walk returns its own tracks, dropping tracks the previous library had. */
    @Test
    fun aCompleteWalkReturnsItsOwnTracksOnly() {
        /** Result of a walk that listed every folder. */
        val result = FolderWalkResult(
            tracks = listOf(shared, added),
            files = listOf(WalkedFile(pathBelowFolder = "Album/Shared.flac", sizeBytes = 10L, modifiedMs = 20L)),
            complete = true,
        )
        assertEquals(listOf(shared, added), result.tracksKeepingMissing(listOf(unlisted, shared)))
    }

    /** An incomplete walk keeps the tracks of unlisted folders, adds its own and sorts by display path. */
    @Test
    fun anIncompleteWalkKeepsMissingTracksAndAddsWhatItFound() {
        /** Result of a walk that left one folder unlisted. */
        val result = FolderWalkResult(
            tracks = listOf(shared, added),
            files = listOf(
                WalkedFile(pathBelowFolder = "Album/Shared.flac", sizeBytes = 10L, modifiedMs = 20L),
                WalkedFile(pathBelowFolder = "Album/Added.flac", sizeBytes = 30L, modifiedMs = 40L),
            ),
            complete = false,
        )
        assertEquals(
            listOf(added, shared, unlisted, playing).sortedBy { track -> track.displayPath },
            result.tracksKeepingMissing(listOf(shared, unlisted, playing)),
        )
        assertFalse("the walk is marked incomplete", result.complete)
        assertTrue("the files carry their provider times", result.files[1].modifiedMs == 40L)
    }

    /** A track the walk listed replaces the previous row of the same URI rather than appearing twice. */
    @Test
    fun anIncompleteWalkReplacesARowByUriWithoutDuplicatingIt() {
        /** Updated shared row from the walk. */
        val sharedNow = Track(uri = shared.uri, displayPath = "Album/Shared Renamed.flac")
        /** Result carrying the renamed row. */
        val result = FolderWalkResult(tracks = listOf(sharedNow), files = emptyList(), complete = false)
        assertEquals(listOf(sharedNow, unlisted), result.tracksKeepingMissing(listOf(shared, unlisted)))
    }
}
