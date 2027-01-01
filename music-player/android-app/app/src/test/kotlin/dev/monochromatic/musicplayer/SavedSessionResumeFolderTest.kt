// What:     `package ...musicplayer` places these tests beside the code they check.
// Why:      The tests use the app's internal classes, which only this package sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     The record of one save.
// Why:      The chosen place is one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     The unit of a bounded wait.
// Why:      The answer is awaited for a few seconds at most.
//
// In TS you'd write (pseudocode):
// ```ts
// const seconds = 5;
// ```
import java.util.concurrent.TimeUnit

// What:     Equality assertion.
// Why:      The resumption is compared.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     Marker of one case.
// Why:      The runner finds the cases by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     The music folder's last track and position.
// Why:      The stand-in source answers with one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

// What:     Names the runner of a test class.
// Why:      Delivering writes log lines, which need a stand-in Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment comment
// ```
import org.junit.runner.RunWith

// What:     Runs JVM tests with a stand-in Android.
// Why:      `android.util.Log` works under it.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment: "jsdom"
// ```
import org.robolectric.RobolectricTestRunner

// What:     The answer of a play request.
// Why:      The resumed track and position are read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Resumption } from "./core/Resumption";
// ```
import dev.monochromatic.musicplayer.core.Resumption

/** A headset or notification play request starts with the folder's place. */
@RunWith(RobolectricTestRunner::class)
class SavedSessionResumeFolderTest {
    /** A folder source whose answer makes the controller take a newer request first when asked to. */
    private fun source(beforeAnswer: () -> Unit): SavedSessionSource = object : SavedSessionSource {
        override fun read(): StoredSessionRead = StoredSessionRead(playSession(), sealedSelection = null)

        override fun openNow(sealed: ByteArray): SelectionOpen = SelectionOpen.Unusable

        override suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen = SelectionOpen.Unusable

        override fun hasChosenFolder(): Boolean = true

        override suspend fun chooseOfFolder(read: StoredSessionRead): RestoreOutcome {
            beforeAnswer()
            return RestoreOutcome(
                session = playSession(selected = "content://invented/folder", positionSecs = 8.0),
                keepStoredSelection = false,
                folderPlace = FolderPlace(null, "Folder.flac", positionSecs = 8.0, writtenAtNanos = 3L),
            )
        }
    }

    @Test(timeout = 10_000L)
    fun aNewerRequestWinsOverTheFoldersLateAnswer() {
        val controller = PlayerController(ReportingAudioEngine()).apply {
            beginLoad()
            finishLoad(listOf(Track("content://invented/other", "Other.flac")), playSession())
        }
        val resume = SavedSessionResume(
            controller = controller,
            source = source { controller.selectIndex(0) },
            onMain = { it.run() },
        )
        val answer: Resumption = resume.answerAsync(startPlayback = true).get(5L, TimeUnit.SECONDS)
        assertEquals(Resumption.NothingSaved, answer)
    }

    @Test(timeout = 10_000L)
    fun theKeeperHearsOfTheFoldersPlaceBeforeItIsPlayed() {
        val heard: MutableList<Long> = mutableListOf()
        val controller = PlayerController(ReportingAudioEngine()).apply {
            beginLoad()
            finishLoad(listOf(Track("content://invented/folder", "Folder.flac")), playSession())
        }
        val resume = SavedSessionResume(
            controller = controller,
            source = source { },
            onMain = { it.run() },
            onFolderPlace = { _, _, atNanos -> heard.add(atNanos) },
        )
        resume.answerAsync(startPlayback = true).get(5L, TimeUnit.SECONDS)
        assertEquals(listOf(3L), heard)
    }

    @Test(timeout = 10_000L)
    fun aPlayRequestResumesThePlaceOfTheChosenFolder() {
        val controller = PlayerController(ReportingAudioEngine()).apply {
            beginLoad()
            finishLoad(listOf(Track("content://invented/folder", "Folder.flac")), playSession())
        }
        val source = object : SavedSessionSource {
            override fun read(): StoredSessionRead = StoredSessionRead(playSession(), sealedSelection = byteArrayOf(1))

            override fun openNow(sealed: ByteArray): SelectionOpen = error("the key store is not to be asked")

            override suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen = openNow(sealed)

            override fun hasChosenFolder(): Boolean = true

            override suspend fun chooseOfFolder(read: StoredSessionRead): RestoreOutcome = RestoreOutcome(
                session = playSession(selected = "content://invented/folder", positionSecs = 8.0),
                keepStoredSelection = false,
            )
        }
        val resume = SavedSessionResume(controller = controller, source = source, onMain = { it.run() })
        val answer: Resumption = resume.answerAsync(startPlayback = false).get(5L, TimeUnit.SECONDS)
        assertEquals("content://invented/folder", (answer as Resumption.Resume).uri)
        assertEquals(8.0, answer.positionSecs, 0.0)
    }
}
