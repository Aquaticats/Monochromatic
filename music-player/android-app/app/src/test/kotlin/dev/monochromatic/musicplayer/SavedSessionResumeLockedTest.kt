// Cases of `SavedSessionResume` when the saved selection is sealed behind a cache that is locked, unlocks later, stays
// locked, or is superseded by a newer Play, tap or pause.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SavedSessionResume`, which it drives.
// Why:      the answer reads `android.util.Log` and posts onto the main looper, which Robolectric provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import android.os.Looper
import com.google.common.util.concurrent.ListenableFuture
import dev.monochromatic.musicplayer.core.Resumption
import dev.monochromatic.musicplayer.core.Session
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CompletableDeferred
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows
import org.robolectric.shadows.ShadowLog

/** Longest wait of one case in milliseconds, so a hung future fails instead of stalling the suite. */
private const val CASE_LIMIT_MS: Long = 10_000L

/** Bounded time one case waits for the waiting coroutine to enter its await call. */
private const val LATCH_LIMIT_SECONDS: Long = 5L

/** Nanoseconds in a millisecond for the deadline arithmetic. */
private const val NANOS_PER_MILLI: Long = 1_000_000L

/** Pause between main-looper idles while a case waits for its future. */
private const val POLL_MS: Long = 5L

// What:     `private class ScriptedSavedSessionSource` answers reads and opening with scripted functions.
// Why:      a host test has no cache service and moves the locked-to-unlocked transition by hand.
//
// In TS you'd write (pseudocode):
// ```ts
// class ScriptedSavedSessionSource { constructor(read, openNow, awaitOpen) {} }
// ```
private class ScriptedSavedSessionSource(
    /** Plain session values and sealed bytes every read returns. */
    private val stored: StoredSessionRead,
    /** Opening answers the immediate call gives, one per call. */
    private val immediate: List<SelectionOpen>,
    /** Optional suspension the waiting call awaits, given its zero-based call number; null answers locked. */
    private val awaiting: (suspend (Int) -> SelectionOpen)? = null,
) : SavedSessionSource {
    /** Number of immediate open calls made so far. */
    private val immediateCalls: AtomicInteger = AtomicInteger(0)

    /** Number of waiting open calls made so far. */
    private val awaitingCalls: AtomicInteger = AtomicInteger(0)

    /** Returns the stored session values and sealed bytes on every read. */
    override fun read(): StoredSessionRead = stored

    /** Returns the next scripted immediate answer, or the last one when the list ends. */
    override fun openNow(sealed: ByteArray): SelectionOpen {
        /** Zero-based index of this immediate open call. */
        val index: Int = immediateCalls.getAndIncrement()
        return immediate.getOrElse(index) { immediate.last() }
    }

    /** Waits through the scripted suspension when one exists, otherwise answers locked. */
    override suspend fun openAwaitingUnlock(sealed: ByteArray): SelectionOpen {
        /** Zero-based index of this waiting open call. */
        val call: Int = awaitingCalls.getAndIncrement()
        return awaiting?.invoke(call) ?: SelectionOpen.Locked
    }
}

/** Verifies the locked-selection wait, its ended reasons, and that a newer request wins over it. */
@RunWith(RobolectricTestRunner::class)
class SavedSessionResumeLockedTest {
    /** Engine double that records loads and seeks. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller: PlayerController = PlayerController(engine)

    /** URI of the saved track. */
    private val savedUri: String = "content://invented/beta/3"

    /** Display path the saved session stored beside [savedUri]. */
    private val savedDisplay: String = "Beta/Three.mp3"

    /** The saved track as the library lists it. */
    private val savedTrack: Track = Track(uri = savedUri, displayPath = savedDisplay)

    /** A second library track for a tap that must win over the waiting resume. */
    private val otherTrack: Track = Track(uri = "content://invented/beta/4", displayPath = "Beta/Four.mp3")

    /** The saved session's plain values: saved second with no selection yet. */
    private val plainSession: Session = playSession(positionSecs = 7.25)

    /** Plaintext bytes the sealed selection carries. */
    private val openedBytes: ByteArray = "$savedUri\n$savedDisplay".toByteArray(Charsets.UTF_8)

    /** Forgets the log lines of earlier cases. */
    @Before
    fun forgetEarlierLogLines() {
        ShadowLog.clear()
    }

    /** Every message logged so far, joined, so one case can look for its own line. */
    private fun logged(): String = ShadowLog.getLogs().joinToString(separator = "\n") { line -> line.msg }

    /** Idles the main looper until [future] completes or the case limit passes. */
    private fun awaitDone(future: ListenableFuture<*>) {
        /** Deadline after which the test fails instead of hanging. */
        val deadline: Long = System.nanoTime() + CASE_LIMIT_MS * NANOS_PER_MILLI
        while (!future.isDone && System.nanoTime() < deadline) {
            Shadows.shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(POLL_MS)
        }
        Shadows.shadowOf(Looper.getMainLooper()).idle()
        assertTrue("the answer future did not complete", future.isDone)
    }

    /** A locked selection waits off the main thread, then resumes the saved track when the cache unlocks. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLockedSelectionWaitsOffTheMainThreadAndThenResumesTheSavedTrack() {
        controller.openLibrary(listOf(savedTrack))
        /** Suspension the waiting open completes when the test unlocks the cache. */
        val gate = CompletableDeferred<SelectionOpen>()
        /** Latched when the waiting call is reached. */
        val waiting = CountDownLatch(1)
        /** Source whose immediate open is locked and whose waiting open resumes on [gate]. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked),
            awaiting = { _ ->
                waiting.countDown()
                gate.await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Future media3 waits on for this Play request. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the waiting call started", waiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        Shadows.shadowOf(Looper.getMainLooper()).idle()
        assertFalse("the answer waits while the cache is locked", future.isDone)
        assertTrue("the locked wait does not load the saved track yet", engine.loads.isEmpty())
        gate.complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(future)
        assertEquals(Resumption.Resume(uri = savedUri, positionSecs = 7.25), future.get())
        assertFalse("a resumed track keeps the waiting notice for media3's playback", noticeRemoved)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf(7.25), engine.seeks)
        assertFalse("the resumed load stays paused until media3 plays", engine.playing)
        assertTrue(logged(), logged().contains("play request waits for the cached selection to unlock"))
        assertTrue(logged(), logged().contains("play request resumes uri=$savedUri position=7.25 playback=true"))
    }

    /** A cache that stays locked ends the request with nothing resumed and a log line naming the lock. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aCacheThatStaysLockedResumesNothingAndNamesTheReason() {
        controller.openLibrary(listOf(savedTrack))
        /** Source whose immediate and waiting opens both report the cache locked. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked),
            awaiting = { _ -> SelectionOpen.Locked },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Future media3 waits on. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        awaitDone(future)
        assertEquals(Resumption.NothingSaved, future.get())
        assertTrue("nothing loads for a cache that stayed locked", engine.loads.isEmpty())
        assertTrue("a request that resumes nothing removes the waiting notice", noticeRemoved)
        assertTrue(logged(), logged().contains("play request resumes nothing: the cache stayed locked"))
    }

    /** A store that saved no selection answers asynchronously with nothing saved and waits for no unlock. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aStoreWithNothingSavedResumesNothingWithoutWaiting() {
        controller.openLibrary(listOf(savedTrack))
        /** Source whose read holds no sealed selection. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = playSession(), sealedSelection = null),
            immediate = listOf(SelectionOpen.Unusable),
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Future media3 waits on. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("nothing saved answers at once", future.isDone)
        assertEquals(Resumption.NothingSaved, future.get())
        assertTrue("nothing saved removes any waiting notice", noticeRemoved)
        assertTrue(engine.loads.isEmpty())
        assertTrue(logged(), logged().contains("play request resumes nothing: no session is saved"))
    }

    /** An unlocked cache with no secret opening the sealed bytes resumes nothing and says so. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anUnusableSelectionResumesNothingAndNamesTheReason() {
        controller.openLibrary(listOf(savedTrack))
        /** Source whose immediate open finds the cache unlocked with no secret opening the bytes. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Unusable),
        )
        /** Answer under test. */
        val resume = SavedSessionResume(controller = controller, source = source)
        /** Future media3 waits on. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        awaitDone(future)
        assertEquals(Resumption.NothingSaved, future.get())
        assertTrue(engine.loads.isEmpty())
        assertTrue(
            logged(),
            logged().contains("play request resumes nothing: no unlocked cache opens the saved selection"),
        )
    }

    /** Another Play request while one waits wins: only the newer request resumes the saved track. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anotherPlayWhileWaitingWinsOverTheEarlierRequest() {
        controller.openLibrary(listOf(savedTrack))
        /** Suspension the first request's wait completes on. */
        val gate = CompletableDeferred<SelectionOpen>()
        /** Latched when the first request enters its wait. */
        val waiting = CountDownLatch(1)
        /** Source whose first immediate open is locked and whose second is already opened. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked, SelectionOpen.Opened(plaintext = openedBytes)),
            awaiting = { _ ->
                waiting.countDown()
                gate.await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Earlier request that waits for the cache. */
        val first: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the first request waits", waiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        /** Newer Play request that finds the cache unlocked. */
        val second: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        awaitDone(second)
        assertEquals(Resumption.Resume(uri = savedUri, positionSecs = 7.25), second.get())
        gate.complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(first)
        assertEquals(Resumption.NothingSaved, first.get())
        assertFalse("a newer Play keeps the waiting notice with it", noticeRemoved)
        assertEquals("only the newer request loaded the saved track", 1, engine.loads.size)
        assertTrue(logged(), logged().contains("play request superseded while waiting for the cached selection"))
    }

    /** A tap on another row while a resume waits wins: the tapped track is the only load. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapWhileWaitingWinsOverTheSavedTrack() {
        controller.openLibrary(listOf(savedTrack, otherTrack))
        /** Suspension the waiting open completes on. */
        val gate = CompletableDeferred<SelectionOpen>()
        /** Latched when the resume enters its wait. */
        val waiting = CountDownLatch(1)
        /** Source whose immediate open is locked and whose wait resumes on [gate]. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked),
            awaiting = { _ ->
                waiting.countDown()
                gate.await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Play request that waits for the cache. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the resume waits", waiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        controller.playIndex(index = 1)
        assertEquals(listOf(otherTrack.uri to true), engine.loads)
        gate.complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(future)
        assertEquals(Resumption.NothingSaved, future.get())
        assertFalse("a tap about to play keeps the waiting notice in the foreground", noticeRemoved)
        assertEquals("the tap's load is not replaced by the saved track", listOf(otherTrack.uri to true), engine.loads)
        assertTrue(logged(), logged().contains("play request superseded while waiting for the cached selection"))
    }

    /** A pause while a resume waits wins: the saved track is not loaded and the waiting notice goes. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPauseWhileWaitingWinsOverTheSavedTrack() {
        controller.openLibrary(listOf(savedTrack))
        /** Suspension the waiting open completes on. */
        val gate = CompletableDeferred<SelectionOpen>()
        /** Latched when the resume enters its wait. */
        val waiting = CountDownLatch(1)
        /** Source whose immediate open is locked and whose wait resumes on [gate]. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked),
            awaiting = { _ ->
                waiting.countDown()
                gate.await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Play request that waits for the cache. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the resume waits", waiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        controller.setPlayWhenReady(play = false)
        gate.complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(future)
        assertEquals(Resumption.NothingSaved, future.get())
        assertTrue("the pause removes the waiting foreground notice", noticeRemoved)
        assertTrue("the pause stops the saved track from loading", engine.loads.isEmpty())
        assertTrue(logged(), logged().contains("play request superseded while waiting for the cached selection"))
    }

    /** A paused selection while a resume waits wins and removes the waiting foreground notice. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPausedSelectionWhileWaitingRemovesTheWaitingNotice() {
        controller.openLibrary(listOf(savedTrack, otherTrack))
        /** Suspension the waiting open completes on. */
        val gate = CompletableDeferred<SelectionOpen>()
        /** Latched when the resume enters its wait. */
        val waiting = CountDownLatch(1)
        /** Source whose immediate open is locked and whose wait resumes on [gate]. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked),
            awaiting = { _ ->
                waiting.countDown()
                gate.await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Play request that waits for the cache. */
        val future: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the resume waits", waiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        controller.selectIndex(index = 1)
        gate.complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(future)
        assertEquals(Resumption.NothingSaved, future.get())
        assertTrue("a paused selection removes the waiting foreground notice", noticeRemoved)
        assertEquals("the paused selection is not replaced by the saved track", listOf(otherTrack.uri to false), engine.loads)
    }

    /** A newer Play still waiting keeps the waiting notice instead of removing it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun anotherPlayStillWaitingKeepsTheWaitingNotice() {
        controller.openLibrary(listOf(savedTrack))
        /** One gate per waiting Play request. */
        val gates: List<CompletableDeferred<SelectionOpen>> = listOf(
            CompletableDeferred(),
            CompletableDeferred(),
        )
        /** Latched when the first request enters its wait. */
        val firstWaiting = CountDownLatch(1)
        /** Latched when the second request enters its wait. */
        val secondWaiting = CountDownLatch(1)
        /** Source whose immediate opens are locked and whose waits block on their own gate. */
        val source = ScriptedSavedSessionSource(
            stored = StoredSessionRead(session = plainSession, sealedSelection = byteArrayOf(1)),
            immediate = listOf(SelectionOpen.Locked, SelectionOpen.Locked),
            awaiting = { call ->
                if (call == 0) firstWaiting.countDown() else secondWaiting.countDown()
                gates[call].await()
            },
        )
        /** Whether the waiting foreground notice was removed. */
        var noticeRemoved: Boolean = false
        /** Answer under test. */
        val resume = SavedSessionResume(
            controller = controller,
            source = source,
            onNothingResumed = { noticeRemoved = true },
        )
        /** Earlier Play request that waits for the cache. */
        val first: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the first request waits", firstWaiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        /** Newer Play request that is still waiting for the cache. */
        val second: ListenableFuture<Resumption> = resume.answerAsync(startPlayback = true)
        assertTrue("the second request waits", secondWaiting.await(LATCH_LIMIT_SECONDS, TimeUnit.SECONDS))
        gates[0].complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(first)
        assertEquals(Resumption.NothingSaved, first.get())
        assertFalse("a newer waiting Play keeps the waiting notice", noticeRemoved)
        assertFalse("the newer Play still waits", second.isDone)
        gates[1].complete(SelectionOpen.Opened(plaintext = openedBytes))
        awaitDone(second)
        assertEquals(Resumption.Resume(uri = savedUri, positionSecs = 7.25), second.get())
        assertFalse("the newer Play that resumes keeps the waiting notice", noticeRemoved)
    }
}
