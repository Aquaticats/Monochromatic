// Cases of what a person is told about writing into the music folder.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the teller is internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the app's context.
// Why:      the preferences and the notification service need one.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = {};
// ```
import android.app.Application

// What:     `ApplicationProvider` hands out the test application.
// Why:      the case needs a context.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = testApplication();
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `ReadOnlyFolderSituation` names why a folder cannot be written.
// Why:      the cases name the situations they decide.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation

// What:     `ReadOnlyFolderWriteFailure` is what a failed write means.
// Why:      the case decides it in place of the provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderWriteFailure } from "./core/ReadOnlyFolderWriteFailure";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailure

// What:     `readOnlyFolderFingerprint` hashes a folder's address.
// Why:      the remembered situation is read by it.
//
// In TS you'd write (pseudocode):
// ```ts
// const fingerprint = sha256(folder);
// ```
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint

// What:     `Executor` runs tasks handed to it.
// Why:      the case holds the decision back to switch folders first.
//
// In TS you'd write (pseudocode):
// ```ts
// type Executor = (task: () => void) => void;
// ```
import java.util.concurrent.Executor

// What:     `After` runs after each case.
// Why:      the replaced worker thread is put back.
//
// In TS you'd write (pseudocode):
// ```ts
// afterEach(() => {});
// ```
import org.junit.After

// What:     `assertNull` checks that there is nothing.
// Why:      no line is shown.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(value).toBeNull();
// ```
import org.junit.Assert.assertNull

// What:     `Before` runs before each case.
// Why:      each case starts without a line or a remembered situation.
//
// In TS you'd write (pseudocode):
// ```ts
// beforeEach(() => {});
// ```
import org.junit.Before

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
// What:     `RunWith` picks what runs the class.
// Why:      Android classes need the simulated Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` simulates Android on this machine.
// Why:      preferences work without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment
// ```
import org.robolectric.RobolectricTestRunner

/** Folder of the cases. */
private const val NOTICE_FOLDER: String = "content://example/tree/music"

/** Pins the line in Settings and the remembered situation through failures, successes and switches. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderNoticesTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val waiting: MutableList<Runnable> = mutableListOf()

    private val fingerprint: String = readOnlyFolderFingerprint(NOTICE_FOLDER)

    private var meaning: ReadOnlyFolderWriteFailure =
        ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE)

    private val notices: MusicFolderNotices = MusicFolderNotices(
        context = app,
        decider = Executor { task -> waiting.add(task) },
        decide = { _, _ -> meaning },
    )

    private val report: MusicFolderWriteFailureReport = MusicFolderWriteFailureReport(4, null, false, null)

    private var earlierWorker: Executor? = null

    private fun runWaiting() {
        waiting.toList().also { waiting.clear() }.forEach { task -> task.run() }
    }

    @Before
    fun prepare() {
        earlierWorker = ReadOnlyFolderNotificationWorker.executor
        ReadOnlyFolderNotificationWorker.executor = Executor { task -> task.run() }
        MusicFolderSettingsLine.notice.value = null
        SessionStore.clearReadOnlyFolderNoticeSituation(app, fingerprint)
    }

    @After
    fun restore() {
        earlierWorker?.let { worker -> ReadOnlyFolderNotificationWorker.executor = worker }
    }

    @Test(timeout = 10_000L)
    fun aFailureShowsTheLineOnlyOnTheDecidingThread() {
        notices.failed(NOTICE_FOLDER, report)
        assertNull(MusicFolderSettingsLine.notice.value)
        runWaiting()
        assertTrue(MusicFolderSettingsLine.notice.value?.title.orEmpty().contains("full"))
    }

    @Test(timeout = 10_000L)
    fun aWorkingWriteClearsTheLineAndTheRememberedSituation() {
        SessionStore.saveReadOnlyFolderNoticeSituation(app, fingerprint, ReadOnlyFolderSituation.FULL_DRIVE)
        notices.failed(NOTICE_FOLDER, report)
        notices.worked(NOTICE_FOLDER)
        runWaiting()
        assertNull(MusicFolderSettingsLine.notice.value)
        assertNull(SessionStore.loadReadOnlyFolderNoticeSituation(app, fingerprint))
    }

    @Test(timeout = 10_000L)
    fun aGoneFolderShowsNothing() {
        meaning = ReadOnlyFolderWriteFailure.ChosenFolderGone
        notices.failed(NOTICE_FOLDER, report)
        runWaiting()
        assertNull(MusicFolderSettingsLine.notice.value)
    }

    @Test(timeout = 10_000L)
    fun aFolderThatIsNotThereChangesNothingSaidBefore() {
        notices.failed(NOTICE_FOLDER, report)
        runWaiting()
        val said = MusicFolderSettingsLine.notice.value
        meaning = ReadOnlyFolderWriteFailure.FolderNotThere
        notices.failed(NOTICE_FOLDER, report)
        runWaiting()
        assertEquals(said, MusicFolderSettingsLine.notice.value)
    }

    @Test(timeout = 10_000L)
    fun aLateDecisionAboutAnotherFolderShowsNothing() {
        notices.failed(NOTICE_FOLDER, report)
        notices.switched(null)
        runWaiting()
        assertNull(MusicFolderSettingsLine.notice.value)
    }

    @Test(timeout = 10_000L)
    fun theMediaLibraryIsToldAbout() {
        notices.mediaLibraryOpened()
        runWaiting()
        assertEquals("Playing from Android's media library.", MusicFolderSettingsLine.notice.value?.title)
    }

    @Test(timeout = 10_000L)
    fun aLostChosenFolderIsNotTheMediaLibrary() {
        LibraryRoot.save(app, android.net.Uri.parse(NOTICE_FOLDER))
        assertEquals(false, LibraryRoot.chosenFolderWasLost(app))
        assertEquals("a folder is chosen", false, mediaLibraryIsToBeTold(app))
        assertNull(LibraryRoot.heldRoot(app))
        assertEquals("the folder whose access is gone stays chosen", false, mediaLibraryIsToBeTold(app))
        LibraryRoot.clear(app)
        assertTrue(LibraryRoot.chosenFolderWasLost(app))
        assertEquals("the chosen folder has gone", false, mediaLibraryIsToBeTold(app))
        LibraryRoot.save(app, android.net.Uri.parse(NOTICE_FOLDER))
        assertEquals(false, LibraryRoot.chosenFolderWasLost(app))
        LibraryRoot.clear(app)
    }
}
