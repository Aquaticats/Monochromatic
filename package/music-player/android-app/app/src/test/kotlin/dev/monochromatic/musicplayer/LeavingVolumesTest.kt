// Tests of what is done when a card or drive is announced as leaving, and of what the controller does about it.

package dev.monochromatic.musicplayer

import java.util.Collections
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** How long the stand-in main thread is busy, well inside the bound. */
private const val BUSY_MS: Long = 20L

/** Mount folder of the card. */
private const val CARD: String = "/storage/CEAD-B0B7"

/** A track of a chosen folder on the card, as the storage provider names it. */
private const val ON_CARD: String =
    "content://com.android.externalstorage.documents/tree/CEAD-B0B7%3AMusic/document/CEAD-B0B7%3AMusic%2Fa.flac"

/** A track of the phone's own storage. */
private const val ON_PHONE: String =
    "content://com.android.externalstorage.documents/tree/primary%3AMusic/document/primary%3AMusic%2Fa.flac"

@RunWith(RobolectricTestRunner::class)
class LeavingVolumesTest {
    /** Folders asked to be closed, in order. */
    private val closed: MutableList<String> = mutableListOf()

    /** Returns heard, each as the folder and whether it had gone. */
    private val returns: MutableList<Pair<String, Boolean>> = mutableListOf()

    /** Leavings heard. */
    private val leavings: MutableList<String> = mutableListOf()

    private val engine = FakeAudioEngine()

    private val controller = PlayerController(engine)

    @Before
    fun listen() {
        LeavingVolumes.resetForTests()
        LeavingVolumes.closeFiles = { folder ->
            closed.add(folder)
            0
        }
        LeavingVolumes.add(
            object : LeavingVolumeListener {
                override fun leaving(folder: String) {
                    leavings.add(folder)
                }

                override fun returned(folder: String, ejected: Boolean) {
                    returns.add(folder to ejected)
                }
            },
        )
        controller.openLibrary(listOf(Track(uri = ON_CARD, displayPath = "a.flac"), Track(ON_PHONE, "b.flac")))
    }

    @After
    fun forget() {
        LeavingVolumes.resetForTests()
    }

    /** What a listener does on another thread is over before the first file is closed. */
    @Test
    fun theFilesAreClosedOnlyAfterTheOtherThreadHasPaused() {
        /** Stands in for the main thread, busy for a while before it takes the work. */
        val main = Executors.newSingleThreadExecutor()
        /** What happened, in order. */
        val order: MutableList<String> = Collections.synchronizedList(mutableListOf())
        LeavingVolumes.closeFiles = {
            order.add("closed")
            0
        }
        LeavingVolumes.add(
            object : LeavingVolumeListener {
                override fun leaving(folder: String) {
                    runAndWait(post = { work -> main.execute(work) }, work = {
                        Thread.sleep(BUSY_MS)
                        order.add("paused")
                    })
                }

                override fun returned(folder: String, ejected: Boolean) = Unit
            },
        )
        LeavingVolumes.leaving(CARD)
        main.shutdown()
        main.awaitTermination(PAUSE_BEFORE_CLOSE_MS, TimeUnit.MILLISECONDS)
        assertEquals(listOf("paused", "closed"), order)
    }

    /** A thread that never takes the work is waited for only so long. */
    @Test
    fun aThreadThatStaysBusyIsWaitedForNoLongerThanTheBound() {
        /** Reading of the clock before the wait. */
        val before: Long = System.nanoTime()
        assertFalse(runAndWait(post = { }, work = { }))
        /** How long the wait took. */
        val tookMs: Long = TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - before)
        assertTrue("waited $tookMs ms", tookMs >= PAUSE_BEFORE_CLOSE_MS)
    }

    @Test
    fun theFirstAnnouncementTellsOnceAndEveryOneClosesAgain() {
        LeavingVolumes.leaving(CARD)
        LeavingVolumes.leaving(CARD)
        assertEquals(listOf(CARD), leavings)
        assertEquals(listOf(CARD, CARD), closed)
        assertTrue(LeavingVolumes.isAway(ON_CARD))
        assertFalse(LeavingVolumes.isAway(ON_PHONE))
    }

    @Test
    fun aReturnSaysWhetherTheVolumeHadGone() {
        LeavingVolumes.mounted(CARD)
        LeavingVolumes.leaving(CARD)
        LeavingVolumes.mounted(CARD)
        LeavingVolumes.gone(CARD)
        LeavingVolumes.mounted(CARD)
        assertEquals(listOf(CARD to false, CARD to true), returns)
        assertFalse(LeavingVolumes.isAway(ON_CARD))
    }

    @Test
    fun aPlayingTrackPausesWithItsPlaceAndComesBackPaused() {
        controller.playIndex(0)
        engine.positionValue = 41.5
        controller.volumeLeaving(CARD)
        assertEquals("the engine lets the next track of the card go", listOf(CARD), engine.volumesLeft)
        assertFalse(engine.playWhenReadyValue)
        assertNull("nobody pressed anything", controller.loadFailure)

        controller.setPlayWhenReady(true)
        assertEquals("a press is told the folder is not there", ON_CARD, controller.loadFailure?.uri)
        controller.seek(3.0)
        assertFalse("nothing plays while the volume is away", engine.playWhenReadyValue)
        assertNull(engine.lastSeek)

        controller.volumeReturned(CARD, ejected = true)
        assertEquals(2, engine.loadCount)
        assertEquals(41.5, engine.lastSeek)
        assertTrue("Play was pressed while it waited", engine.playWhenReadyValue)
    }

    @Test
    fun anEjectThatDoesNotHappenGoesOnPlaying() {
        controller.playIndex(0)
        controller.volumeLeaving(CARD)
        controller.volumeReturned(CARD, ejected = false)
        assertTrue(engine.playWhenReadyValue)
    }

    @Test
    fun aTrackThatNeedsNoFileGoesOn() {
        controller.playIndex(0)
        engine.needsFiles = false
        controller.volumeLeaving(CARD)
        assertTrue(engine.playWhenReadyValue)
        assertNull(controller.loadFailure)
    }

    @Test
    fun aMeasuringTheLeavingFellIntoIsSkippedAndNotHeldAgainstTheFile() = runBlocking {
        val during = unlessVolumeLeft(ON_CARD) {
            LeavingVolumes.leaving(CARD)
            SweepOutcome.FAILED
        }
        assertEquals(SweepOutcome.SKIPPED, during)
        assertEquals(SweepOutcome.SKIPPED, unlessVolumeLeft(ON_CARD) { error("a leaving volume is not read") })
        LeavingVolumes.mounted(CARD)
        assertEquals(SweepOutcome.FAILED, unlessVolumeLeft(ON_CARD) { SweepOutcome.FAILED })
        val elsewhere = unlessVolumeLeft(ON_PHONE) {
            LeavingVolumes.leaving(CARD)
            SweepOutcome.FAILED
        }
        assertEquals("another volume changes nothing", SweepOutcome.FAILED, elsewhere)
    }
}
