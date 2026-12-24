// Cases of a notification about a folder leaving the shade with its folder.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the teller and the owner are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Manifest` names the permission to notify.
// Why:      without it nothing is posted and the cases would pass empty.
//
// In TS you'd write (pseudocode):
// ```ts
// // "android.permission.POST_NOTIFICATIONS"
// ```
import android.Manifest
// What:     `Application` is the app's context.
// Why:      the notification service needs one.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = {};
// ```
import android.app.Application
// What:     `NotificationManager` is the system's notification service.
// Why:      the cases count what is in the shade.
//
// In TS you'd write (pseudocode):
// ```ts
// const shade = registration.getNotifications();
// ```
import android.app.NotificationManager
// What:     `ApplicationProvider` hands out the test application.
// Why:      the cases need a context.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = testApplication();
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `ReadOnlyFolderSituation` names why a folder cannot be written.
// Why:      the cases decide one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
// What:     `ReadOnlyFolderWriteFailure` is what a failed write means.
// Why:      the cases decide it in place of the provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderWriteFailure } from "./core/ReadOnlyFolderWriteFailure";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailure
// What:     `readOnlyFolderFingerprint` hashes a folder's address.
// Why:      a notification is tagged with it.
//
// In TS you'd write (pseudocode):
// ```ts
// const fingerprint = sha256(folder);
// ```
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint
// What:     `Executor` runs tasks handed to it.
// Why:      the cases hold the notification thread back.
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
// What:     `assertEquals` compares what was expected with what came.
// Why:      each case states what is in the shade.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
// What:     `Before` runs before each case.
// Why:      each case starts with an empty shade.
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
// What:     `RunWith` picks what runs the class.
// Why:      Android classes need the simulated Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith
// What:     `RobolectricTestRunner` simulates Android on this machine.
// Why:      notifications work without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment
// ```
import org.robolectric.RobolectricTestRunner
// What:     `shadowOf` reaches the simulated side of an Android object.
// Why:      the permission is granted through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // a test double of the permission API
// ```
import org.robolectric.Shadows.shadowOf

/** Folder that cannot be written. */
private const val FIRST_FOLDER: String = "content://example/tree/first"

/** Folder chosen after it. */
private const val SECOND_FOLDER: String = "content://example/tree/second"

/** Longest wait of one case. */
private const val LEAVES_CASE_MS: Long = 10_000L

/** Pins that what the shade says about a folder is about a folder that is still open. */
@RunWith(RobolectricTestRunner::class)
class ReadOnlyFolderNoticeLeavesTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    // What:     `MutableList<Runnable>` is a growable array of tasks not yet run.
    // Why:      it stands for a notification thread that has not got to its work yet.
    private val queued: MutableList<Runnable> = mutableListOf()

    private var meaning: ReadOnlyFolderWriteFailure =
        ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE)

    private val notices: MusicFolderNotices = MusicFolderNotices(
        context = app,
        decider = Executor { task -> task.run() },
        decide = { _, _ -> meaning },
    )

    private val report: MusicFolderWriteFailureReport = MusicFolderWriteFailureReport(4, null, false, null)

    private var earlierWorker: Executor? = null

    private fun shown(): List<String?> =
        app.getSystemService(NotificationManager::class.java).activeNotifications.map { one -> one.tag }

    private fun runQueued() {
        while (queued.isNotEmpty()) {
            queued.removeAt(0).run()
        }
    }

    @Before
    fun prepare() {
        shadowOf(app).grantPermissions(Manifest.permission.POST_NOTIFICATIONS)
        earlierWorker = ReadOnlyFolderNotificationWorker.executor
        ReadOnlyFolderNotificationWorker.executor = Executor { task -> queued.add(task) }
        app.getSystemService(NotificationManager::class.java).cancelAll()
        SessionStore.clearReadOnlyFolderNoticeSituation(app, readOnlyFolderFingerprint(FIRST_FOLDER))
    }

    @After
    fun putBack() {
        earlierWorker?.let { worker -> ReadOnlyFolderNotificationWorker.executor = worker }
    }

    @Test(timeout = LEAVES_CASE_MS)
    fun theMessageLeavesWhenAnotherFolderIsChosen() {
        notices.failed(FIRST_FOLDER, report)
        runQueued()
        assertEquals(listOf<String?>(readOnlyFolderFingerprint(FIRST_FOLDER)), shown())
        notices.switched(SECOND_FOLDER)
        runQueued()
        assertEquals(emptyList<String?>(), shown())
    }

    @Test(timeout = LEAVES_CASE_MS)
    fun aMessageStillWaitingIsNotPostedAfterAnotherFolderIsChosen() {
        notices.failed(FIRST_FOLDER, report)
        notices.switched(SECOND_FOLDER)
        runQueued()
        assertEquals(emptyList<String?>(), shown())
    }

    @Test(timeout = LEAVES_CASE_MS)
    fun theMessageLeavesWhenTheFolderIsGone() {
        notices.failed(FIRST_FOLDER, report)
        runQueued()
        meaning = ReadOnlyFolderWriteFailure.ChosenFolderGone
        notices.failed(FIRST_FOLDER, report)
        runQueued()
        assertEquals(emptyList<String?>(), shown())
    }

    @Test(timeout = LEAVES_CASE_MS)
    fun theMessageStaysWhenItsOwnFolderIsOpenedAgain() {
        notices.failed(FIRST_FOLDER, report)
        runQueued()
        notices.switched(FIRST_FOLDER)
        runQueued()
        assertEquals(listOf<String?>(readOnlyFolderFingerprint(FIRST_FOLDER)), shown())
    }

    @Test(timeout = LEAVES_CASE_MS)
    fun theMessageLeftFromAnEarlierRunLeavesWhenItsFolderHasLostItsAccess() {
        notices.failed(FIRST_FOLDER, report)
        runQueued()
        // What:     `object : MusicFolderGains { ... }` makes a one-off value that fulfils an interface.
        // Why:      the owner needs a table of gains and this case puts nothing into it.
        val owner = MusicFolderOwner(
            facadeFor = { _ -> error("no folder is opened") },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = notices,
            control = Executor { task -> task.run() },
        )
        owner.follow(kept = { FIRST_FOLDER }) { null }
        runQueued()
        assertEquals(emptyList<String?>(), shown())
    }
}
