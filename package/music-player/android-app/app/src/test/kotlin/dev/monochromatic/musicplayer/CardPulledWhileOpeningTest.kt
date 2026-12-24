// Tests of a card pulled while a new track is still opening behind the one that plays.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.UnplayableReport
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Mount folder of the card. */
private const val CARD_FOLDER: String = "/storage/CEAD-B0B7"

/** A first track of the card. */
private const val CARD_TRACK: String =
    "content://com.android.externalstorage.documents/tree/CEAD-B0B7%3AMusic/document/CEAD-B0B7%3AMusic%2Fa.flac"

/** A second track of the card. */
private const val CARD_NEXT: String =
    "content://com.android.externalstorage.documents/tree/CEAD-B0B7%3AMusic/document/CEAD-B0B7%3AMusic%2Fb.flac"

/** A track of the phone's own storage. */
private const val PHONE_TRACK: String =
    "content://com.android.externalstorage.documents/tree/primary%3AMusic/document/primary%3AMusic%2Fc.flac"

/** Place the playing track has reached. */
private const val HEARD: Double = 41.5

/** Tests of the controller with an engine that opens a track behind the playing one. */
@RunWith(RobolectricTestRunner::class)
class CardPulledWhileOpeningTest {
    /** Stand-in whose opens finish when the test says so. */
    private val engine = HeldOpenEngine()

    /** The controller under test. */
    private val controller = PlayerController(engine)

    /** A library of two card tracks and one of the phone. */
    @Before
    fun open() {
        LeavingVolumes.resetForTests()
        LeavingVolumes.closeFiles = { 0 }
        LeavingVolumes.add(
            object : LeavingVolumeListener {
                /** Hands the leaving on. */
                override fun leaving(folder: String) {
                    controller.volumeLeaving(folder)
                }

                /** Nothing returns in these tests. */
                override fun returned(folder: String, ejected: Boolean) = Unit
            },
        )
        controller.openLibrary(
            listOf(Track(CARD_TRACK, "a.flac"), Track(CARD_NEXT, "b.flac"), Track(PHONE_TRACK, "c.flac")),
        )
    }

    /** Leaves no volume or listener behind. */
    @After
    fun forget() {
        LeavingVolumes.resetForTests()
    }

    /** Plays the track at [first] to [HEARD] and asks for the one at [next], which stays opening. */
    private fun playingAndOpening(first: Int, next: Int) {
        controller.playIndex(first)
        engine.position = HEARD
        controller.playIndex(next)
    }

    @Test
    fun aCardTrackOpeningWhenTheCardLeavesDoesNotStopThePhonesTrack() {
        playingAndOpening(first = 2, next = 0)
        LeavingVolumes.leaving(CARD_FOLDER)
        assertNull("the phone's track is held for no card", controller.trackHeldFor(CARD_FOLDER))
        engine.fail(LoadFailure.UNREADABLE)
        assertEquals(PHONE_TRACK, controller.loadedUriSnapshot())
        assertEquals(HEARD, controller.positionSec(), 0.0)
        assertEquals("the failed open is told", CARD_TRACK, controller.loadFailure?.uri)
    }

    @Test
    fun theCardsPlayingTrackKeepsItsPlaceWhenItsNeighbourFailsToOpen() {
        playingAndOpening(first = 0, next = 1)
        LeavingVolumes.leaving(CARD_FOLDER)
        engine.fail(LoadFailure.UNREADABLE)
        assertEquals(CARD_TRACK, controller.loadedUriSnapshot())
        assertEquals(CARD_TRACK, controller.trackHeldFor(CARD_FOLDER))
        assertEquals(HEARD, controller.positionSec(), 0.0)
    }

    @Test
    fun aPhoneTrackThatTakesOverEndsTheWaitForTheCard() {
        playingAndOpening(first = 0, next = 2)
        LeavingVolumes.leaving(CARD_FOLDER)
        engine.open()
        assertNull(controller.trackHeldFor(CARD_FOLDER))
        assertEquals(PHONE_TRACK, controller.loadedUriSnapshot())
    }

    @Test
    fun aNextTrackOfTheCardThatTheCardTookIsNotPassedOverOrReported() {
        /** Reports of passed files. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        controller.playIndex(0)
        engine.position = HEARD
        controller.next()
        LeavingVolumes.leaving(CARD_FOLDER)
        engine.fail(LoadFailure.UNREADABLE)
        assertEquals(emptyList<UnplayableReport>(), reports)
        assertEquals(CARD_TRACK, controller.loadedUriSnapshot())
        assertEquals(HEARD, controller.positionSec(), 0.0)
    }
}
