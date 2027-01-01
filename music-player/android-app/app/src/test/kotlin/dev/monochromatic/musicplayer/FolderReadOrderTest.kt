// Two folder reads can overlap without the app changing the folder itself. The list must grow while a changing
// folder keeps starting reads, and a newer read that fails must leave the older read's answer standing.

// What:     `package dev.monochromatic.musicplayer` places this test beside the folder walk and the controller.
// Why:      `relistVisit`, `ChosenFolderWalks` and the controller are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the running app whose resolver reaches the invented provider.
// Why:      `relistVisit` reads the folder through that resolver.
//
// In TS you'd write (pseudocode):
// ```ts
// // the process
// ```
import android.app.Application

// What:     `Intent` carries the read grant the chosen folder needs.
// Why:      a folder visit is read under a persisted read grant.
//
// In TS you'd write (pseudocode):
// ```ts
// // const READ = 1;
// ```
import android.content.Intent

// What:     `ProviderInfo` describes one provider to Android's package manager.
// Why:      the invented provider is made known as a documents provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // type ProviderInfo = { authority: string };
// ```
import android.content.pm.ProviderInfo

// What:     `ResolveInfo` is one answer to which provider handles documents.
// Why:      `DocumentsContract` addresses ask the package manager for it.
//
// In TS you'd write (pseudocode):
// ```ts
// // type ResolveInfo = { providerInfo: ProviderInfo };
// ```
import android.content.pm.ResolveInfo

// What:     `Uri` is a parsed address.
// Why:      tree addresses name the visited folder.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri

// What:     `DocumentsContract` builds document tree addresses.
// Why:      the visit names its folder by a tree address.
//
// In TS you'd write (pseudocode):
// ```ts
// // const url = build(authority, id);
// ```
import android.provider.DocumentsContract

// What:     `ApplicationProvider` gives a test the running app.
// Why:      the folder walk takes the app as its context.
//
// In TS you'd write (pseudocode):
// ```ts
// // const app = getApp();
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `FolderWalkResult` is what one finished walk of a folder answers.
// Why:      the stand-in receiver's signature names it.
//
// In TS you'd write (pseudocode):
// ```ts
// // import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult
// What:     `FolderIndexWalkOverlay` remembers each folder's last index-versus-walk difference.
// Why:      clearing it between cases keeps one case's remembered walk out of the next.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { FolderIndexWalkOverlay } from "./core/FolderIndexWalkDifference";
// ```
import dev.monochromatic.musicplayer.core.FolderIndexWalkOverlay
// What:     `TrackSignatures` answers a track's size and time signature by its address.
// Why:      it keeps process-wide rows that one case must not leave for the next.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures

// What:     `CoroutineScope` starts work that runs off the test's thread.
// Why:      ten reads must overlap, each held while the earlier ones run.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a worker pool.
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `CoroutineStart` chooses whether a launched coroutine starts at once.
// Why:      an undispatched launch captures the read's snapshot before the next read begins.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: Promise construction runs its body synchronously.
// ```
import kotlinx.coroutines.CoroutineStart

// What:     `Dispatchers` names the thread pools a coroutine runs on.
// Why:      the overlapping reads run on the worker pool while the test holds them.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a worker pool.
// ```
import kotlinx.coroutines.Dispatchers

// What:     `Job` is the handle of one launched read.
// Why:      the case joins each read after releasing its held walk.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a Promise.
// ```
import kotlinx.coroutines.Job

// What:     `launch` starts a coroutine without waiting for it.
// Why:      the reads run while the test starts the next one.
//
// In TS you'd write (pseudocode):
// ```ts
// // void someAsync();
// ```
import kotlinx.coroutines.launch

// What:     `runBlocking` waits for async code in a test.
// Why:      joining a read waits for its answer before the next assertion.
//
// In TS you'd write (pseudocode):
// ```ts
// // await job.join();
// ```
import kotlinx.coroutines.runBlocking

// What:     `IOException` is the failure the provider throws for a failed read.
// Why:      the newer read fails inside its folder walk.
//
// In TS you'd write (pseudocode):
// ```ts
// // class IOException extends Error {}
// ```
import java.io.IOException

// What:     `CountDownLatch` is a one-shot gate a thread waits on until another thread counts it down.
// Why:      each walk is held until the case releases it, with no sleep.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a Promise resolved elsewhere.
// ```
import java.util.concurrent.CountDownLatch

// What:     `TimeUnit` names the unit of a bounded latch wait.
// Why:      every wait has a deadline so a missing walk fails the case rather than hangs Gradle.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: milliseconds.
// ```
import java.util.concurrent.TimeUnit

// What:     `AtomicInteger` counts walks across the threads that hand them over.
// Why:      the receiver runs on each read's own worker thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: `let count = 0;` guarded, as JS runs one thread.
// ```
import java.util.concurrent.atomic.AtomicInteger

// What:     `After` marks cleanup after a test.
// Why:      the process-wide receiver and provider state are put back after each case.
//
// In TS you'd write (pseudocode):
// ```ts
// // afterEach(() => {});
// ```
import org.junit.After

// What:     `assertEquals` fails when two values differ.
// Why:      the list size after each read is the case's claim.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` fails when a value is false.
// Why:      the case waits on a latch and names the read that did not arrive.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `Before` marks setup before each test.
// Why:      each case starts from a fresh provider and controller.
//
// In TS you'd write (pseudocode):
// ```ts
// // beforeEach(() => {});
// ```
import org.junit.Before

// What:     `Test` marks a test.
// Why:      the runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// // it("...", () => {});
// ```
import org.junit.Test

// What:     `RunWith` names the runner of a test class.
// Why:      Android classes need the Robolectric runner.
//
// In TS you'd write (pseudocode):
// ```ts
// // // vitest environment
// ```
import org.junit.runner.RunWith

// What:     `Robolectric` sets up Android providers on the computer.
// Why:      the invented provider is registered through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // // jsdom, for Android
// ```
import org.robolectric.Robolectric

// What:     `RobolectricTestRunner` runs Android code on the computer that builds.
// Why:      it is named in `@RunWith`.
//
// In TS you'd write (pseudocode):
// ```ts
// // // vitest environment
// ```
import org.robolectric.RobolectricTestRunner

// What:     `Shadows` reaches Robolectric's stand-ins.
// Why:      the provider is made known to the package manager through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // vi.mocked(x)
// ```
import org.robolectric.Shadows

// What:     `AUTHORITY` names the invented documents provider.
// Why:      the tree address and the registered provider must agree.
//
// In TS you'd write (pseudocode):
// ```ts
// // const AUTHORITY = "test.read.order.documents";
// ```
private const val AUTHORITY: String = "test.read.order.documents"

// What:     `PROBE_ID` is the document id of the visited folder.
// Why:      the visit lists that folder below the tree root.
//
// In TS you'd write (pseudocode):
// ```ts
// // const PROBE_ID = "primary:Music/probe";
// ```
private const val PROBE_ID: String = "primary:Music/probe"

// What:     `TEN_READS` is how many reads the changing folder starts.
// Why:      the case states the number the brief asks for once.
//
// In TS you'd write (pseudocode):
// ```ts
// // const TEN_READS = 10;
// ```
private const val TEN_READS: Int = 10

// What:     `WAIT_SECONDS` bounds every wait for a read's walk.
// Why:      a missing walk fails the case rather than hangs the Gradle run.
//
// In TS you'd write (pseudocode):
// ```ts
// // const WAIT_SECONDS = 10;
// ```
private const val WAIT_SECONDS: Long = 10L

// What:     `CASE_LIMIT_MS` is the longest run of one whole test case.
// Why:      a stuck case is interrupted instead of hanging the suite.
//
// In TS you'd write (pseudocode):
// ```ts
// // const CASE_LIMIT_MS = 90_000;
// ```
private const val CASE_LIMIT_MS: Long = 90_000L

/**
 * What:     `class FolderReadOrderTest` holds the cases of overlapping folder reads of a visit.
 * Why:      the order of two answers decides whether the list keeps growing and whether a failed newer read
 *           discards a good older answer, which only a held walk shows.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("overlapping folder reads", () => { /* rendered cases */ });
 * ```
 */
@RunWith(RobolectricTestRunner::class)
class FolderReadOrderTest {
    /** Running app whose resolver reaches the invented provider. */
    private val app: Application = ApplicationProvider.getApplicationContext()

    /** Stand-in audio engine of this test. */
    private val engine = FakeAudioEngine()

    /** Controller the reads reconcile into. */
    private val controller = PlayerController(engine)

    /** Invented documents provider the visit walks. */
    private lateinit var provider: HandedSongsProvider

    // What:     `private var savedReceiver` keeps the finished-walk receiver that was set before the case.
    // Why:      a case stands in the receiver to hold walks; restoring it leaves the app's own receiver in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let savedReceiver: ((folder: string, walk: FolderWalkResult) => void) | null = null;
    // ```
    /** Finished-walk receiver installed before the case, put back after it. */
    private var savedReceiver: ((String, FolderWalkResult) -> Unit)? = null

    /** Registers the provider and a visit of its `probe` folder with an empty library. */
    @Before
    fun setUp() {
        LimitedProviderCalls.resetForTests()
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        FolderIndexWalkOverlay.clear()
        savedReceiver = ChosenFolderWalks.receiver
        provider = Robolectric.setupContentProvider(HandedSongsProvider::class.java, AUTHORITY)
        // What:     `val info` describes the invented provider as a documents provider of another package.
        // Why:      the folder address resolution asks the package manager for a provider that answers documents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = { authority: AUTHORITY, packageName: "other.app", name: "HandedSongsProvider" };
        // ```
        val info = ProviderInfo().apply {
            authority = AUTHORITY
            packageName = "other.app"
            name = HandedSongsProvider::class.java.name
        }
        Shadows.shadowOf(app.packageManager).addResolveInfoForIntent(
            Intent(DocumentsContract.PROVIDER_INTERFACE),
            ResolveInfo().apply { providerInfo = info },
        )
        app.contentResolver.takePersistableUriPermission(tree(), Intent.FLAG_GRANT_READ_URI_PERMISSION)
        LibraryRoot.clear(app)
        controller.visit = OutsideVisit(
            name = "probe",
            folder = OutsideFolder(
                tree = tree(),
                documentId = PROBE_ID,
                key = DocumentsContract.buildDocumentUriUsingTree(tree(), PROBE_ID).toString(),
                name = "probe",
            ),
        )
    }

    /** Puts back the receiver and clears the process-wide state the walk uses. */
    @After
    fun tearDown() {
        ChosenFolderWalks.receiver = savedReceiver
        LimitedProviderCalls.resetForTests()
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        FolderIndexWalkOverlay.clear()
        LibraryRoot.clear(app)
    }

    /** Tree address of the invented chosen folder. */
    private fun tree(): Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, "primary:Music")

    /** Starts one read of the visited folder, capturing its snapshot before this call returns. */
    private fun startRead(scope: CoroutineScope): Job =
        scope.launch(start = CoroutineStart.UNDISPATCHED) {
            relistVisit(app, controller) {}
        }

    /**
     * Ten reads of a folder that gains one song before each read grows the list while those reads run.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun tenReadsOfAChangingFolderGrowTheListWhileTheyRun() {
        // What:     `arrived` and `release` are the two gates of each read's finished walk.
        // Why:      each walk is held after it read the folder, so the next read can begin while it still runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const arrived = Array.from({ length: TEN_READS }, () => makeLatch());
        // const release = Array.from({ length: TEN_READS }, () => makeLatch());
        // ```
        val arrived: Array<CountDownLatch> = Array(TEN_READS) { CountDownLatch(1) }
        val release: Array<CountDownLatch> = Array(TEN_READS) { CountDownLatch(1) }
        /** Number of walks the receiver has seen so far. */
        val walksSeen = AtomicInteger(0)
        ChosenFolderWalks.receiver = { _, _ ->
            // What:     `val index: Int = walksSeen.getAndIncrement()` takes this walk's own place.
            // Why:      each read answers in the order it began, so its walk is held on its own gate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = walksSeen++;
            // ```
            val index: Int = walksSeen.getAndIncrement()
            arrived[index].countDown()
            release[index].await(WAIT_SECONDS, TimeUnit.SECONDS)
        }
        /** Scope that runs the ten overlapping reads. */
        val scope = CoroutineScope(Dispatchers.Default)
        /** Handles of the reads in the order they began. */
        val reads = ArrayList<Job>()
        for (read in 0 until TEN_READS) {
            provider.files["$PROBE_ID/song%02d.flac".format(read + 1)] = "audio/flac"
            reads.add(startRead(scope))
            assertTrue("read ${read + 1} walked the folder", arrived[read].await(WAIT_SECONDS, TimeUnit.SECONDS))
        }
        for (read in 0 until TEN_READS) {
            release[read].countDown()
            runBlocking { reads[read].join() }
            assertEquals("the list after read ${read + 1}", read + 1, controller.urisSnapshot().size)
        }
    }

    /**
     * A newer read whose folder walk fails installs nothing and leaves the older read's answer standing.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aNewerReadThatFailsLeavesTheOlderReadsAnswerStanding() {
        provider.files["$PROBE_ID/one.flac"] = "audio/flac"
        provider.files["$PROBE_ID/two.flac"] = "audio/flac"
        /** Gate signalled when the older read's walk has read the folder. */
        val olderWalkRead = CountDownLatch(1)
        /** Gate that lets the older read's walk hand its answer to the controller. */
        val releaseOlderWalk = CountDownLatch(1)
        /** Number of walks the receiver has seen so far. */
        val walksSeen = AtomicInteger(0)
        ChosenFolderWalks.receiver = { _, _ ->
            // What:     `if (walksSeen.getAndIncrement() == 0)` holds only the first walk, the older read's.
            // Why:      the newer read's failed walk must pass through and finish while the older read is held.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (walksSeen++ === 0) { olderWalkRead.countDown(); releaseOlderWalk.await(); }
            // ```
            if (walksSeen.getAndIncrement() == 0) {
                olderWalkRead.countDown()
                releaseOlderWalk.await(WAIT_SECONDS, TimeUnit.SECONDS)
            }
        }
        /** Scope that runs both reads. */
        val scope = CoroutineScope(Dispatchers.Default)
        /** Handle of the older read, which holds the two songs. */
        val older: Job = startRead(scope)
        assertTrue("the older read walked the folder", olderWalkRead.await(WAIT_SECONDS, TimeUnit.SECONDS))
        // The newer read's provider answers fail, so its walk comes back incomplete and installs nothing.
        provider.queryFailure = IOException("invented folder read failure")
        /** Handle of the newer read, which fails. */
        val newer: Job = startRead(scope)
        runBlocking { newer.join() }
        provider.queryFailure = null
        assertEquals("the failed read installed nothing", 0, controller.urisSnapshot().size)
        releaseOlderWalk.countDown()
        runBlocking { older.join() }
        assertEquals("the older read's list stands", 2, controller.urisSnapshot().size)
    }
}
