// Tests of what happens when a card is mounted again, or never leaves after all: the place of the waiting track, the
// provider that answers late, and the measuring and writing that are asked for again.

package dev.monochromatic.musicplayer

import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Mount folder of the card. */
private const val VOLUME: String = "/storage/CEAD-B0B7"

/** A track of a chosen folder on the card. */
private const val TRACK: String =
    "content://com.android.externalstorage.documents/tree/CEAD-B0B7%3AMusic/document/CEAD-B0B7%3AMusic%2Fa.flac"

/** Place of the last sound heard. */
private const val PLACE: Double = 41.5

/** A number of unanswered questions that outlasts no wait. */
private const val LATE_BY: Int = 3

/** Tests of [ReturnOfVolume] with the controller it drives. */
@RunWith(RobolectricTestRunner::class)
class ReturnOfVolumeTest {
    /** Stand-in for the native engine. */
    private val engine = FakeAudioEngine()

    /** The controller under test. */
    private val controller = PlayerController(engine)

    /** Questions the provider still leaves unanswered. */
    private var silentFor: Int = 0

    /** Times the facts were written again. */
    private var writes: Int = 0

    /** Times the measuring was asked for again. */
    private var measurings: Int = 0

    /** What brings the track back, with no real waiting. */
    private val back = ReturnOfVolume(
        controller = controller,
        answers = { _, _ -> silentFor-- <= 0 },
        writeFacts = { writes += 1 },
        measureAgain = { measurings += 1 },
        pause = {},
    )

    /** A playing track on the card, with the volume's news wired as the service wires it. */
    @Before
    fun play() {
        LeavingVolumes.resetForTests()
        LeavingVolumes.closeFiles = { 0 }
        LeavingVolumes.add(
            object : LeavingVolumeListener {
                /** Hands the leaving on. */
                override fun leaving(folder: String) {
                    controller.volumeLeaving(folder)
                }

                /** Hands the return on. */
                override fun returned(folder: String, ejected: Boolean) {
                    runBlocking { back.returned(folder, ejected) }
                }
            },
        )
        controller.onHeldTrackWanted = { folder -> runBlocking { back.returned(folder, ejected = false) } }
        controller.openLibrary(listOf(Track(uri = TRACK, displayPath = "a.flac")))
        controller.playIndex(0)
        engine.positionValue = PLACE
    }

    /** Leaves no volume or listener behind. */
    @After
    fun forget() {
        LeavingVolumes.resetForTests()
    }

    /** The card is pulled and put back. */
    private fun pull() {
        LeavingVolumes.gone(VOLUME)
        // The engine of a dropped load knows no place any more.
        engine.positionValue = 0.0
    }

    @Test
    fun aProviderThatAnswersLateStillGetsTheTrackAtItsPlace() {
        pull()
        silentFor = LATE_BY
        LeavingVolumes.mounted(VOLUME)
        assertEquals("loaded once more, after the answer", 2, engine.loadCount)
        assertEquals(PLACE, engine.lastSeek)
        assertEquals(false, engine.playWhenReadyValue)
        assertEquals(1, writes)
        assertEquals(1, measurings)
    }

    @Test
    fun aProviderThatNeverAnswersLosesNothingAndPlayAsksAgain() {
        pull()
        silentFor = Int.MAX_VALUE
        LeavingVolumes.mounted(VOLUME)
        assertEquals("nothing is loaded", 1, engine.loadCount)
        assertEquals("the place stays", PLACE, controller.currentSession().positionSecs, 0.0)
        assertNull("nobody pressed anything", controller.loadFailure)

        controller.setPlayWhenReady(true)
        assertEquals("a press is answered", TRACK, controller.loadFailure?.uri)

        silentFor = 0
        controller.setPlayWhenReady(true)
        assertEquals(2, engine.loadCount)
        assertEquals(PLACE, engine.lastSeek)
        assertTrue(engine.playWhenReadyValue)
    }

    @Test
    fun aLoadThatFailsAfterAllKeepsTheTrackWaitingAtItsPlace() {
        pull()
        LeavingVolumes.mounted(VOLUME)
        engine.failLoad(TRACK, LoadFailure.UNREADABLE)
        assertEquals(TRACK, controller.trackHeldFor(VOLUME))
        assertEquals(PLACE, controller.positionSec(), 0.0)
        assertNull(controller.loadFailure)
    }

    @Test
    fun anEjectThatDoesNotHappenOpensTheTrackAgainAndMeasuresAndWrites() {
        LeavingVolumes.leaving(VOLUME)
        LeavingVolumes.mounted(VOLUME)
        assertEquals(2, engine.loadCount)
        assertEquals(PLACE, engine.lastSeek)
        assertTrue("it had been playing", engine.playWhenReadyValue)
        assertEquals(1, writes)
        assertEquals(1, measurings)
    }
}
