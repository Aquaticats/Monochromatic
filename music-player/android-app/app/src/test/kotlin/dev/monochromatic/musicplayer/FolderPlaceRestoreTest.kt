// What:     `package ...musicplayer` places these tests beside the code they check.
// Why:      The tests use the app's internal classes, which only this package sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `FolderPlace` is the last track and position the music folder holds.
// Why:      The invented answers are built from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

// What:     The keeper of the last place.
// Why:      The restore tells it what it restored and that an answer is awaited.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LastPlaceKeeper } from "./core/LastPlaceKeeper";
// ```
import dev.monochromatic.musicplayer.core.LastPlaceKeeper

// What:     `Session` is the record of one save.
// Why:      The app's own place is one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     The one-way digest of a library.
// Why:      The app's place names its folder by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { libraryMark } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.libraryMark

// What:     A promise that the test settles by hand, or leaves unsettled.
// Why:      It stands for the folder's answer, which may be late or never come.
//
// In TS you'd write (pseudocode):
// ```ts
// const answer = Promise.withResolvers<FolderPlace | null>();
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     Runs a suspending body to its end on the test thread.
// Why:      The restore suspends.
//
// In TS you'd write (pseudocode):
// ```ts
// await body();
// ```
import kotlinx.coroutines.runBlocking

// What:     Equality assertion.
// Why:      Loads and seeks are compared as values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     Falsehood assertion.
// Why:      The wait must be over.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertFalse

// What:     Truth assertion.
// Why:      A locked selection stays stored.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     Marker of one test case.
// Why:      The runner finds the cases by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** Address of the track the folder names. */
private const val IN_FOLDER: String = "$FOLDER/document/folder-one"

/** Address of the track the app's own storage names. */
private const val IN_APP: String = "$FOLDER/document/app-one"

/** Patience with a folder that never answers, short so the test is quick. */
private const val SHORT_GRACE_MILLIS: Long = 20L

/** Which place a start takes, and what a late answer may change. */
class FolderPlaceRestoreTest {
    /** Records loads and seeks. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** The controller with both tracks listed and none selected. */
    private val controller: PlayerController = PlayerController(engine).apply {
        beginLoad()
        finishLoad(listOf(Track(IN_FOLDER, "Folder.flac"), Track(IN_APP, "App.flac")), playSession())
    }

    /** The keeper, writing nowhere. */
    private val keeper: LastPlaceKeeper = LastPlaceKeeper({ _, _, _, _ -> }, { 0L }, { _, _ -> }, {})

    /** How often the key store was asked. */
    private var keyStoreAsked: Int = 0

    /** What the key store answers; null stands for a selection that stays locked. */
    private var opens: Boolean = true

    private var toldStayedSealed: Int = 0

    /** The folder's place, written at time 10. */
    private val folderPlace: FolderPlace = FolderPlace(null, "Folder.flac", positionSecs = 30.0, writtenAtNanos = 10L)

    /** The app's own place, sealed, of the given library and time. */
    private fun appPlace(writtenAt: Long, folder: String = FOLDER): StoredSessionRead = StoredSessionRead(
        session = playSession(positionSecs = 70.0, placeLibrary = libraryMark("$folder/document/any"), placeWrittenAtNanos = writtenAt),
        sealedSelection = byteArrayOf(1),
    )

    /** Runs one restore with the given answer of the folder. */
    private fun restore(
        read: StoredSessionRead,
        answer: CompletableDeferred<FolderPlace?>,
        requestsAtStart: Int = controller.requestNumber,
    ) = runBlocking {
        val open: (ByteArray) -> SelectionOpen = {
            keyStoreAsked += 1
            if (opens) SelectionOpen.Opened("$IN_APP\nApp.flac".toByteArray()) else SelectionOpen.Locked
        }
        keeper.awaiting = true
        FolderPlaceRestore(
            controller,
            keeper,
            walkEnded = { true },
            graceMillis = SHORT_GRACE_MILLIS,
            tellStayedSealed = { toldStayedSealed += 1 },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = read,
                answer = answer,
                openNow = open,
                awaitOpen = { open(it) },
                requestNumber = requestsAtStart,
            ),
        )
    }

    /** An answer already there. */
    private fun answered(place: FolderPlace?): CompletableDeferred<FolderPlace?> = CompletableDeferred(place)

    @Test(timeout = 10_000L)
    fun afterANormalEndTheFoldersPlaceIsTakenAndTheKeyStoreIsNotAsked() {
        restore(appPlace(writtenAt = 10L), answered(folderPlace))
        assertEquals(listOf(IN_FOLDER to false), engine.loads)
        assertEquals(listOf(30.0), engine.seeks)
        assertEquals(0, keyStoreAsked)
        assertFalse(keeper.awaiting)
    }

    @Test(timeout = 10_000L)
    fun aNewerPlaceOfTheAppCounts() {
        restore(appPlace(writtenAt = 11L), answered(folderPlace))
        assertEquals(listOf(IN_APP to false), engine.loads)
        assertEquals(listOf(70.0), engine.seeks)
        assertEquals(1, keyStoreAsked)
    }

    @Test(timeout = 10_000L)
    fun aNewerSealedPlaceThatStaysLockedIsNeverReplacedByTheOlderOne() {
        opens = false
        val outcome: RestoreOutcome = restore(appPlace(writtenAt = 11L), answered(folderPlace))
        assertEquals(emptyList<Pair<String, Boolean>>(), engine.loads)
        assertTrue(outcome.keepStoredSelection)
    }

    @Test(timeout = 10_000L)
    fun theLineIsToldOnlyWhenTheSealedPlaceStaysShut() {
        opens = false
        restore(appPlace(writtenAt = 11L), answered(folderPlace))
        assertEquals(1, toldStayedSealed)
    }

    @Test(timeout = 10_000L)
    fun aTrackTheFoldersRecordBringsBackWithoutTheKeyIsNotToldAsLost() {
        opens = false
        restore(appPlace(writtenAt = 10L), answered(folderPlace))
        assertEquals(listOf(IN_FOLDER to false), engine.loads)
        assertEquals(0, toldStayedSealed)
    }

    @Test(timeout = 10_000L)
    fun aTrackChosenMeanwhileIsNotFollowedByTheLine() {
        opens = false
        val requestsAtStart: Int = controller.requestNumber
        controller.selectIndex(1)
        restore(appPlace(writtenAt = 11L), answered(folderPlace), requestsAtStart)
        assertEquals(0, toldStayedSealed)
    }

    @Test(timeout = 10_000L)
    fun anotherFoldersPlaceOfTheAppDoesNotCount() {
        restore(appPlace(writtenAt = 99L, folder = "content://invented/tree/other"), answered(folderPlace))
        assertEquals(listOf(IN_FOLDER to false), engine.loads)
        assertEquals(0, keyStoreAsked)
    }

    @Test(timeout = 10_000L)
    fun aFolderThatNeverAnswersLeavesTheAppsPlaceInUse() {
        restore(appPlace(writtenAt = 10L), CompletableDeferred())
        assertEquals(listOf(IN_APP to false), engine.loads)
    }

    /** A press of Play with no place of the app's own must end, so that its waiting notice goes. */
    @Test(timeout = 10_000L)
    fun aPlayRequestWithoutAPlaceOfItsOwnGivesUpOnAHangingFolder() {
        LimitedProviderCalls.limitMs = SHORT_GRACE_MILLIS
        try {
            val outcome: RestoreOutcome = runBlocking {
                chooseRestore(
                    question = FolderPlaceQuestion(
                        folder = FOLDER,
                        read = StoredSessionRead(session = playSession(), sealedSelection = null),
                        answer = CompletableDeferred(),
                        openNow = { SelectionOpen.Unusable },
                        awaitOpen = { SelectionOpen.Unusable },
                    ),
                    uriOfPath = { null },
                )
            }
            assertEquals(null, outcome.session)
        } finally {
            LimitedProviderCalls.resetForTests()
        }
    }

    /** The launch's own restore goes on waiting, so a slow folder's place still shows. */
    @Test(timeout = 10_000L)
    fun aSlowFolderIsStillRestoredAtALaunchWithoutAPlaceOfItsOwn() {
        LimitedProviderCalls.limitMs = SHORT_GRACE_MILLIS
        try {
            val answer: CompletableDeferred<FolderPlace?> = CompletableDeferred()
            Thread {
                Thread.sleep(SHORT_GRACE_MILLIS * 5)
                answer.complete(folderPlace)
            }.start()
            restore(StoredSessionRead(session = playSession(), sealedSelection = null), answer)
            assertEquals(listOf(IN_FOLDER to false), engine.loads)
        } finally {
            LimitedProviderCalls.resetForTests()
        }
    }

    @Test(timeout = 10_000L)
    fun aChoiceMadeMeanwhileWins() {
        controller.selectIndex(1)
        restore(appPlace(writtenAt = 10L), answered(folderPlace))
        assertEquals(listOf(IN_APP to false), engine.loads)
    }

    @Test(timeout = 10_000L)
    fun aChoiceThatAReopenedLibraryClearedStillWins() {
        val requestsAtStart: Int = controller.requestNumber
        controller.selectIndex(1)
        controller.openLibrary(listOf(Track(IN_FOLDER, "Folder.flac"), Track(IN_APP, "App.flac")))
        val loadsBefore: Int = engine.loads.size
        restore(appPlace(writtenAt = 10L), answered(folderPlace), requestsAtStart)
        assertEquals("nothing is loaded over the choice", loadsBefore, engine.loads.size)
    }

    @Test(timeout = 10_000L)
    fun aTrackTheWalkHasNotListedYetWaitsForIt() {
        runBlocking {
            keeper.awaiting = true
            FolderPlaceRestore(controller, keeper, walkEnded = { false }).apply(
                FolderPlaceQuestion(
                    folder = FOLDER,
                    read = appPlace(writtenAt = 10L),
                    answer = answered(folderPlace.copy(trackUri = "$FOLDER/document/later", path = "Later.flac")),
                    openNow = { SelectionOpen.Unusable },
                    awaitOpen = { SelectionOpen.Unusable },
                ),
            )
        }
        assertTrue(controller.hasPendingSavedSelection())
    }

    @Test(timeout = 10_000L)
    fun aWalkThatEndedEndsTheWaitForATrackItNeverListed() {
        restore(appPlace(writtenAt = 10L), answered(folderPlace.copy(trackUri = "$FOLDER/document/gone", path = "G.flac")))
        assertFalse(controller.hasPendingSavedSelection())
    }

    @Test(timeout = 10_000L)
    fun aSaveAfterTheRestoreIsStampedAfterTheStoredTime() {
        restore(appPlace(writtenAt = 11L), answered(folderPlace))
        val stamped: Session = keeper.stamp(playSession(selected = IN_FOLDER), playing = false, leavingFront = false)
        assertTrue((stamped.placeWrittenAtNanos ?: 0L) > 11L)
    }

    @Test(timeout = 10_000L)
    fun aTrackThatIsGoneIsNotRestoredAndNothingElseIs() {
        restore(appPlace(writtenAt = 10L), answered(folderPlace.copy(path = "Gone.flac")))
        assertEquals(emptyList<Pair<String, Boolean>>(), engine.loads)
        assertFalse(controller.hasPendingSavedSelection())
    }
}
