// A list joined from a walk's answer and the player's list, when a song is deleted while the join's caller waits.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

/** The wait is the real one of the remembered difference, which reads both listings on another thread. */
class JoinedAroundAWaitTest {
    /** Forgets what other cases remembered. */
    @Before
    fun forget() {
        FolderIndexWalkOverlay.clear()
    }

    /** A song of an unlisted folder, deleted while the difference is recorded, does not come back. */
    @Test
    fun aSongDeletedDuringTheRecordStaysDeleted() {
        val listed = Track(uri = "invented:listed", displayPath = "A/listed")
        val unlisted = Track(uri = "invented:unlisted", displayPath = "B/unlisted")
        var held: List<Track> = listOf(listed, unlisted)
        // Reading the index listing is part of the record, so the deletion lands while the record runs.
        val indexed: List<Track> = object : AbstractList<Track>() {
            override val size: Int get() = 1

            override fun get(index: Int): Track {
                held = listOf(listed)
                return listed
            }
        }
        val walk = FolderWalkResult(tracks = listOf(listed), files = emptyList(), complete = false)
        val joined: List<Track> = runBlocking {
            joinedAround(installed = { held }, join = { walk.tracksKeepingMissing(held) }) {
                FolderIndexWalkOverlay.record(folderKey = "key", indexed = indexed, walk = walk)
            }
        }
        assertEquals(listOf(listed), joined)
    }

    /** A wait during which the player's list stayed makes no second join. */
    @Test
    fun aListThatStayedIsJoinedOnce() {
        val held: List<Track> = listOf(Track(uri = "invented:one", displayPath = "A/one"))
        var joins = 0
        runBlocking {
            joinedAround(
                installed = { held },
                join = {
                    joins += 1
                    held
                },
            ) {}
        }
        assertEquals(1, joins)
    }
}
