package dev.monochromatic.musicplayer

import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/Music"

/** An invented track of it. */
private const val TRACK: String = "$FOLDER/document/One.flac"

/** Limit of one case, so a wait that never ends fails instead of hanging. */
private const val LIMIT_MS: Long = 10_000L

/** What the process knows about the folder's file, and when measuring may start. */
class MusicFolderKnownLevelsTest {
    /** Folders told to use the private cache. */
    private val private: MutableList<String> = mutableListOf()

    /** The object under test, running its callbacks at once. */
    private val known = MusicFolderKnownLevels { action -> action() }.also { made ->
        made.becamePrivate = { folder -> private.add(folder) }
        made.switched(FOLDER)
    }

    /** Answers one look of the folder. */
    private fun answerLook(failed: Boolean = false, worked: Boolean = false, tracks: Map<String, KnownTrack> = emptyMap()) {
        known.answered(FOLDER, tracks, emptyList(), looked = true, failed = failed, worked = worked)
    }

    /** Reading the file is not enough: another device's levels come with the first look. */
    @Test(timeout = LIMIT_MS)
    fun measuringWaitsForTheFirstLookToBeAnswered() {
        runBlocking {
            known.lookSent(FOLDER)
            /** A measurer waiting for the answer. */
            val waiting: Deferred<MusicFolderPlace> = async(start = CoroutineStart.UNDISPATCHED) { known.await(FOLDER) }
            known.opened(FOLDER, emptyMap(), failed = false)
            // Lets a resumed waiter finish, so that a wrong early answer shows.
            yield()
            assertFalse("opening is not the look's answer", waiting.isCompleted)
            answerLook()
            assertEquals(MusicFolderPlace.FILE, waiting.await())
        }
    }

    /** A hanging folder holds no start of a track: what is asked without waiting answers at once. */
    @Test(timeout = LIMIT_MS)
    fun aHangingFolderAnswersWithoutWaiting() {
        known.lookSent(FOLDER)
        assertEquals(MusicFolderPlace.ASKING, known.placeOf(FOLDER))
        assertNull(known.trackOf(TRACK))
        assertFalse(known.wasRead(FOLDER))
    }

    /** A level the file already holds ends a track's wait before the look is answered. */
    @Test(timeout = LIMIT_MS)
    fun aKnownLevelEndsTheWaitOfItsTrack() {
        runBlocking {
            known.lookSent(FOLDER)
            /** The playing track waiting for its level. */
            val waiting: Deferred<MusicFolderPlace> =
                async(start = CoroutineStart.UNDISPATCHED) { known.await(FOLDER, TRACK) }
            known.opened(FOLDER, mapOf(TRACK to KnownTrack(gain = 0.5f, kind = 2)), failed = false)
            assertEquals(MusicFolderPlace.ASKING, waiting.await())
            assertEquals(0.5f, known.trackOf(TRACK)?.gain)
        }
    }

    /** A folder that cannot be opened never answers a look, so measuring goes to the private cache. */
    @Test(timeout = LIMIT_MS)
    fun aFolderThatCannotBeOpenedStartsMeasuringPrivately() {
        runBlocking {
            /** A measurer waiting for the answer. */
            val waiting: Deferred<MusicFolderPlace> = async(start = CoroutineStart.UNDISPATCHED) { known.await(FOLDER) }
            known.opened(FOLDER, emptyMap(), failed = true)
            assertEquals(MusicFolderPlace.PRIVATE, waiting.await())
            assertEquals(listOf(FOLDER), private)
        }
    }

    /** A library that ends without an answer is the same. */
    @Test(timeout = LIMIT_MS)
    fun anOwnerThatEndsStartsMeasuringPrivately() {
        runBlocking {
            known.lookSent(FOLDER)
            /** A measurer waiting for the answer. */
            val waiting: Deferred<MusicFolderPlace> = async(start = CoroutineStart.UNDISPATCHED) { known.await(FOLDER) }
            known.ended(FOLDER)
            assertEquals(MusicFolderPlace.PRIVATE, waiting.await())
        }
    }

    /** A failed write moves to the private cache, and a write that works moves back. */
    @Test(timeout = LIMIT_MS)
    fun aFailedWriteUsesThePrivateCacheUntilAWriteWorks() {
        known.lookSent(FOLDER)
        answerLook(failed = true)
        assertEquals(MusicFolderPlace.PRIVATE, known.placeOf(FOLDER))
        assertEquals(listOf(FOLDER), private)
        known.lookSent(FOLDER)
        answerLook()
        assertEquals("nothing written proves nothing", MusicFolderPlace.PRIVATE, known.placeOf(FOLDER))
        known.lookSent(FOLDER)
        answerLook(worked = true)
        assertEquals(MusicFolderPlace.FILE, known.placeOf(FOLDER))
    }

    /** A whole measurement counts for the service; an estimate is measured again. */
    @Test(timeout = LIMIT_MS)
    fun onlyAWholeMeasurementIsLeftAlone() {
        known.measured(TRACK, KnownTrack(gain = 0.5f, kind = ESTIMATE_KIND))
        assertFalse(known.measuredWhole(TRACK))
        known.measured(TRACK, KnownTrack(gain = 0.5f, kind = 2))
        assertTrue(known.measuredWhole(TRACK))
        answerLook(tracks = emptyMap())
        assertTrue("a level not yet in a report stays known", known.measuredWhole(TRACK))
        known.answered(FOLDER, emptyMap(), listOf(TRACK), looked = true, failed = false, worked = false)
        assertFalse("a changed file is unmeasured", known.measuredWhole(TRACK))
    }

    /** Whoever waited for a folder that is no longer chosen measures nothing. */
    @Test(timeout = LIMIT_MS)
    fun anotherChosenFolderEndsTheWait() {
        runBlocking {
            /** A measurer of the first folder. */
            val waiting: Deferred<MusicFolderPlace> = async(start = CoroutineStart.UNDISPATCHED) { known.await(FOLDER) }
            known.switched("content://invented/tree/Other")
            assertEquals(MusicFolderPlace.GONE, waiting.await())
        }
    }

    /** A row read before the file was is read again, also when the file holds nothing about it. */
    @Test(timeout = LIMIT_MS)
    fun aRowThatAskedTooEarlyIsReadAgain() {
        /** Rows told to read again. */
        val again: MutableList<String> = mutableListOf()
        known.changed = { uris -> again.addAll(uris) }
        known.readAgain(FOLDER, listOf(TRACK))
        known.opened(FOLDER, emptyMap(), failed = false)
        assertEquals(listOf(TRACK), again)
    }

    /** The action left for the first answer runs once, at that answer. */
    @Test(timeout = LIMIT_MS)
    fun theActionForTheFirstAnswerRunsThen() {
        /** Times it ran. */
        var runs = 0
        known.atFirstAnswer(FOLDER) { runs += 1 }
        known.lookSent(FOLDER)
        known.opened(FOLDER, emptyMap(), failed = false)
        assertEquals(0, runs)
        answerLook()
        answerLook()
        assertEquals(1, runs)
    }
}
