// Cases of the one owner of the music folder's library, with a stand-in for the facade.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the owner is internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `CountDownLatch` lets threads wait until another counts it down.
// Why:      the stand-in hangs in a call until the case ends.
//
// In TS you'd write (pseudocode):
// ```ts
// const gate = Promise.withResolvers<void>();
// ```
import java.util.concurrent.CountDownLatch

// What:     `Executors` makes thread pools.
// Why:      the hang case runs the owner on a real thread of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// // a serial task queue
// ```
import java.util.concurrent.Executors

// What:     `LinkedBlockingQueue` is a queue whose `take` waits for an element.
// Why:      the answer thread waits there as it would in the native library.
//
// In TS you'd write (pseudocode):
// ```ts
// // an async queue
// ```
import java.util.concurrent.LinkedBlockingQueue

// What:     `TimeUnit` names the unit of a waiting limit.
// Why:      a broken owner fails the case instead of hanging it.
//
// In TS you'd write (pseudocode):
// ```ts
// // milliseconds
// ```
import java.util.concurrent.TimeUnit

// What:     `Test` marks each method as a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `FolderPlace` is the last track and position of a folder.
// Why:      The invented answers carry one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

// What:     Runs a suspending body to its end on the test thread.
// Why:      The answers are deferred values.
//
// In TS you'd write (pseudocode):
// ```ts
// await body();
// ```
import kotlinx.coroutines.runBlocking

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

/** Longest a case waits for the answer thread, in seconds. */
private const val PATIENCE_SECONDS: Long = 5L

/** Stand-in facade: answers what the case puts into [answers], and hangs where the case asks for it. */
private class StandInFacade(val hang: Boolean = false, val hangInCalls: Boolean = false) : MusicFolderFacade {
    // Every place the owner asked to have written.
    val places: MutableList<Triple<String, Double, Long>> = mutableListOf()

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) {
        places.add(Triple(trackUri, positionSecs, writtenAtNanos))
    }

    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()
    val looks: MutableList<FolderWalkResult> = mutableListOf()
    val release: CountDownLatch = CountDownLatch(1)
    val applied: LinkedBlockingQueue<Unit> = LinkedBlockingQueue()

    @Volatile
    var closed: Boolean = false

    override fun start() {
        if (hang) {
            release.await()
        }
    }

    override fun nextEvent(): MusicFolderAnswer? {
        applied.put(Unit)
        /** Next answer or the end marker. */
        val next: Any = answers.take()
        return next as? MusicFolderAnswer
    }

    override fun look(walk: FolderWalkResult) {
        looks.add(walk)
        hangWhenAsked()
    }

    override fun trackUriOf(path: String): String {
        hangWhenAsked()
        return "uri:$path"
    }

    override fun close() {
        closed = true
        hangWhenAsked()
    }

    /** Stays in the call until the case lets go. */
    private fun hangWhenAsked() {
        if (hangInCalls) {
            release.await()
        }
    }

    /** Sends one answer and waits until the owner asks for the next. */
    fun answer(answer: MusicFolderAnswer) {
        applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        answers.put(answer)
        applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        applied.put(Unit)
    }
}

/** Stand-in for a provider whose addresses no path gives: only a held list or a walk names a track. */
private class OpaqueFacade(private val inner: StandInFacade = StandInFacade()) : MusicFolderFacade by inner {
    private val addresses: MutableMap<String, String> = java.util.concurrent.ConcurrentHashMap()

    override fun remember(tracks: List<Pair<String, String>>) {
        for ((uri, path) in tracks) {
            addresses.putIfAbsent(path, uri)
        }
    }

    override fun look(walk: FolderWalkResult) {
        for (track in walk.tracks) {
            addresses[track.displayPath] = track.uri
        }
    }

    override fun trackUriOf(path: String): String? = addresses[path]

    fun answer(answer: MusicFolderAnswer) = inner.answer(answer)
}

/** Records what reaches the table of gains and the teller of writes. */
private class Recorder : MusicFolderGains, MusicFolderWrites {
    val calls: MutableList<String> = mutableListOf()

    override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
        calls.add("set " + levels.joinToString { (uri, level) -> "$uri=${level.gain}" })
    }

    override fun forget(uris: List<String>) {
        calls.add("forget " + uris.joinToString())
    }

    override fun switched(folder: String?) = Unit

    override fun failed(folder: String, report: MusicFolderWriteFailureReport) {
        calls.add("failed $folder ${report.errorCode}")
    }

    override fun worked(folder: String) {
        calls.add("worked $folder")
    }
}

/** Pins which folder the owner holds and what its answers change. */
class MusicFolderOwnerTest {
    private val facades: MutableList<StandInFacade> = mutableListOf()
    private val recorder: Recorder = Recorder()

    private fun owner(hang: Boolean = false): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> StandInFacade(hang).also(facades::add) },
        gains = recorder,
        writes = recorder,
        control = { task -> task.run() },
    )

    private val level: MusicFolderLevel = MusicFolderLevel(path = "a.flac", gain = 0.5f, kind = 2)

    private val walk: FolderWalkResult = FolderWalkResult(tracks = emptyList(), files = emptyList(), complete = false)

    @Test(timeout = 10_000L)
    fun oneFacadeServesEveryCallerOfOneFolder() {
        val owner = owner()
        owner.follow { "music" }
        owner.follow { "music" }
        owner.listOf("music")
        assertEquals(1, facades.size)
    }

    @Test(timeout = 10_000L)
    fun anotherFolderOrTheMediaLibraryClosesTheOpenOne() {
        val owner = owner()
        owner.follow { "music" }
        owner.follow { "other" }
        assertTrue(facades[0].closed)
        owner.follow { null }
        assertTrue(facades[1].closed)
    }

    @Test(timeout = 10_000L)
    fun openedLevelsReachTheTableAndTheListResolves() {
        val owner = owner()
        val list = owner.listOf("music")
        facades[0].answer(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = listOf(level)))
        assertEquals(listOf("set uri:a.flac=0.5"), recorder.calls)
        assertEquals(listOf("uri:a.flac" to "a.flac"), list.getCompleted())
    }

    @Test(timeout = 10_000L)
    fun anAnswerForAClosedFolderChangesNothing() {
        val owner = owner()
        owner.follow { "music" }
        facades[0].applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        owner.follow { "other" }
        facades[0].answers.put(MusicFolderAnswer.Opened(paths = emptyList(), levels = listOf(level)))
        facades[0].applied.poll(PATIENCE_SECONDS, TimeUnit.SECONDS)
        assertEquals(emptyList<String>(), recorder.calls)
    }

    /** A row without a level and without a length takes what was known of its track away. */
    @Test(timeout = 10_000L)
    fun aRowWithNothingInItForgetsTheTrack() {
        val owner = owner()
        owner.follow { "music" }
        facades[0].answer(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = listOf(level)))
        assertEquals(0.5f, owner.known.trackOf("uri:a.flac")?.gain)
        facades[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, paths = listOf("a.flac")))
        assertEquals(null, owner.known.trackOf("uri:a.flac"))
    }

    /**
     * Whoever measures or flushes takes the owner's lock, also on the main thread,
     * so the lock is not held while the levels of a whole answer go into the table of gains.
     */
    @Test(timeout = 10_000L)
    fun aFlushIsNotHeldUpWhileAnAnswersLevelsAreApplied() {
        /** Whether a flush from another thread ended while the levels were being put. */
        var flushed = false
        lateinit var owner: MusicFolderOwner
        val gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
                /** Another thread of the app asking for a flush. */
                val other = Thread { owner.flush() }
                other.start()
                other.join(TimeUnit.SECONDS.toMillis(PATIENCE_SECONDS))
                flushed = !other.isAlive
            }

            override fun forget(uris: List<String>) = Unit
        }
        owner = MusicFolderOwner(
            facadeFor = { _ -> StandInFacade().also(facades::add) },
            gains = gains,
            writes = recorder,
            control = { task -> task.run() },
        )
        owner.follow { "music" }
        facades[0].answer(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = listOf(level)))
        assertTrue(flushed)
    }

    @Test(timeout = 10_000L)
    fun aLookAnswerForgetsSetsAndTellsAboutTheWrite() {
        val owner = owner()
        owner.follow { "music" }
        facades[0].answer(MusicFolderAnswer.Written(listOf(level), listOf("b.flac"), 1, null))
        facades[0].answer(
            MusicFolderAnswer.Written(
                emptyList(),
                emptyList(),
                0,
                MusicFolderWriteFailureReport(4, null, false, null),
            ),
        )
        facades[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null))
        assertEquals(
            listOf("forget uri:b.flac", "set uri:a.flac=0.5", "worked music", "failed music 4"),
            recorder.calls,
        )
    }

    @Test(timeout = 10_000L)
    fun walksOfTheChosenFolderAreLookedAtAlsoWhenNotWhole() {
        val owner = owner()
        owner.offerWalk("music", walk) { "music" }
        owner.offerWalk("elsewhere", walk) { "music" }
        assertEquals(1, facades.size)
        assertEquals(listOf(walk), facades[0].looks)
    }

    @Test(timeout = 10_000L)
    fun noCallerWaitsWhenEveryCallOfTheFacadeHangs() {
        /** The control thread of the case, so a hang inside it cannot hold the caller. */
        val control = Executors.newSingleThreadExecutor()
        val facade = StandInFacade(hangInCalls = true)
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
            gains = recorder,
            writes = recorder,
            control = control,
        )
        owner.follow { "music" }
        owner.offerWalk("music", walk) { "music" }
        owner.follow { "other" }
        owner.follow { null }
        owner.afterFollowing { }
        val list = owner.listOf("music")
        assertTrue(!list.isCompleted)
        facade.release.countDown()
        facade.answers.put(Unit)
        control.shutdown()
    }

    @Test(timeout = 10_000L)
    fun aLibraryThatThrowsIsReportedAndItsListIsEmpty() {
        /** Failures reported. */
        val reported: MutableList<Exception> = mutableListOf()
        val owner = MusicFolderOwner(
            facadeFor = { _ ->
                object : MusicFolderFacade by StandInFacade() {
                    override fun start() = throw SecurityException("invented revoked grant")
                }
            },
            gains = recorder,
            writes = recorder,
            control = { task -> task.run() },
            reportFailure = reported::add,
            startAnswerThread = { task -> task.run() },
        )
        val list = owner.listOf("music")
        assertEquals(1, reported.size)
        assertEquals(emptyList<Pair<String, String>>(), list.getCompleted())
    }

    @Test(timeout = 10_000L)
    fun nothingWaitsForAFolderThatHangs() {
        val owner = owner(hang = true)
        owner.follow { "music" }
        owner.offerWalk("music", walk) { "music" }
        val list = owner.listOf("music")
        assertTrue(!list.isCompleted)
        owner.follow { "other" }
        assertTrue(list.isCompleted)
        facades.forEach { facade -> facade.release.countDown() }
        facades.forEach { facade -> facade.answers.put(Unit) }
    }

    @Test(timeout = 10_000L)
    fun aPlaceGoesOnlyIntoTheFolderThatIsOpenAndIsAnsweredFromThenOn() {
        val owner = owner()
        owner.follow { "music" }
        owner.keepPlace(folder = "other", trackUri = "uri:b.flac", positionSecs = 2.0, writtenAtNanos = 5L)
        owner.keepPlace(folder = "music", trackUri = "uri:a.flac", positionSecs = 3.0, writtenAtNanos = 6L)
        assertEquals(listOf(Triple("uri:a.flac", 3.0, 6L)), facades.single().places)
        assertEquals(6L, runBlocking { owner.lastPlaceOf("music").await() }?.writtenAtNanos)
        assertEquals("uri:a.flac", runBlocking { owner.lastPlaceOf("music").await() }?.trackUri)
    }

    @Test(timeout = 10_000L)
    fun theOpenedPlaceIsAnsweredWithItsTrackAddress() {
        val owner = owner()
        val asked = owner.lastPlaceOf("music")
        facades.single().answer(
            MusicFolderAnswer.Opened(
                paths = emptyList(),
                levels = emptyList(),
                lastPlace = FolderPlace(null, "a.flac", positionSecs = 4.0, writtenAtNanos = 9L),
            ),
        )
        assertEquals("uri:a.flac", runBlocking { asked.await() }?.trackUri)
    }

    @Test(timeout = 10_000L)
    fun aFolderThatIsClosedAnswersNoPlace() {
        val owner = owner()
        val asked = owner.lastPlaceOf("music")
        owner.follow { null }
        assertEquals(null, runBlocking { asked.await() })
    }

    /** The file's answer and then a walk, with nothing held: the order of a first start on another device's folder. */
    @Test(timeout = 10_000L)
    fun aWalkNamesTheOpeningsLevelsAndPlaceForAProviderWithOpaqueAddresses() {
        val facade = OpaqueFacade()
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
            gains = recorder,
            writes = recorder,
            control = { task -> task.run() },
        )
        val asked = owner.lastPlaceOf("music")
        facade.answer(
            MusicFolderAnswer.Opened(
                paths = listOf("a.flac"),
                levels = listOf(level),
                seconds = mapOf("a.flac" to 3.0),
                lastPlace = FolderPlace(null, "a.flac", positionSecs = 4.0, writtenAtNanos = 9L),
            ),
        )
        assertTrue("the place waits for its track's address", !asked.isCompleted)
        owner.offerWalk("music", walkOfOpaque(complete = false, tracks = emptyList())) { "music" }
        assertTrue("a walk that is not whole may still be followed by one that names it", !asked.isCompleted)
        owner.offerWalk("music", walkOfOpaque(complete = true, tracks = listOf(Track("opaque-7", "a.flac")))) { "music" }
        assertEquals("opaque-7", runBlocking { asked.await() }?.trackUri)
        assertEquals(0.5f, owner.known.trackOf("opaque-7")?.gain)
        assertEquals(3.0, owner.known.trackOf("opaque-7")?.seconds)
        assertEquals(listOf("set opaque-7=0.5"), recorder.calls)
    }

    /** A whole walk without the place's track ends the wait: the track is gone. */
    @Test(timeout = 10_000L)
    fun aWholeWalkWithoutThePlacesTrackAnswersThePlaceUnnamed() {
        val facade = OpaqueFacade()
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
            gains = recorder,
            writes = recorder,
            control = { task -> task.run() },
        )
        val asked = owner.lastPlaceOf("music")
        owner.offerWalk("music", walkOfOpaque(complete = true, tracks = emptyList())) { "music" }
        facade.answer(
            MusicFolderAnswer.Opened(
                paths = emptyList(),
                levels = emptyList(),
                lastPlace = FolderPlace(null, "gone.flac", positionSecs = 4.0, writtenAtNanos = 9L),
            ),
        )
        assertEquals(null, runBlocking { asked.await() }?.trackUri)
        assertTrue(asked.isCompleted)
    }

    private fun walkOfOpaque(complete: Boolean, tracks: List<Track>): FolderWalkResult =
        FolderWalkResult(tracks = tracks, files = emptyList(), complete = complete)
}
