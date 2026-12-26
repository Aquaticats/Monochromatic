// Cases of `pageMeasurePasses` and `startPositionFor`: where a pass starts, what each pass reads, and that a sweep
// step never cancels a pass that is reading.

// What:     `package ...core` places the test beside `PageMeasureRefresh.kt`, which declares the functions.
// Why:      The test reaches the internal `pageMeasurePasses` and `startPositionFor` without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Job
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class PageMeasureRefreshTest` groups the cases of the page measure refresh.
// Why:      The host passes the sweep steps, the visible track, the visible count and the read, and every decision
//           between them is in `pageMeasurePasses`.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("pageMeasurePasses", () => { /* cases */ });
// ```
/** Verifies the page measure refresh with fake reads, so no device, context, or Compose runtime is involved. */
class PageMeasureRefreshTest {
    /** Longest wait for a case, so a refresh that never ends fails the case instead of hanging it. */
    private val waitLimitMs: Long = 5_000

    /** Most reads one pass may issue, so a refresh that never ends fails the case at once. */
    private val readLimit: Int = 20

    /** Five tracks of one page, in page order. */
    private val page: List<Track> = listOf("a", "b", "c", "d", "e").map { uri -> Track(uri = uri, displayPath = uri) }

    /** A measure with a known peak, which a track needs no further read after. */
    private val measured: TrackMeasure = TrackMeasure(durationSec = 1.0, peakDbtp = -3.0, peakExact = true)

    /** One read of a page as the callback saw it. */
    private data class PageRead(
        /** URIs of the page tracks in page order. */
        val uris: List<String>,
        /** Position in the page of the first visible track. */
        val start: Int,
        /** Visible track row count passed to the read. */
        val visibleCount: Int,
    )

    /** Reads and publishes one pass the way the host does, recording what each pass of it saw. */
    private class Recorder(val startUri: String? = null) {
        /** Measures published so far, which the next read decision reads as the known measures. */
        val known: java.util.concurrent.atomic.AtomicReference<Map<String, TrackMeasure>> =
            java.util.concurrent.atomic.AtomicReference(emptyMap())

        /** Page reads made so far. */
        val reads: MutableList<PageRead> = CopyOnWriteArrayList()

        /** Lines the refresh logged. */
        val lines: MutableList<String> = CopyOnWriteArrayList()
    }

    /** Runs one pass over [page] with [recorder] and returns when it ends. */
    private fun runOnePass(
        recorder: Recorder,
        peak: Boolean = true,
        visibleCount: Int = 3,
        afterRead: (PageRead) -> Unit = {},
    ) = runBlocking {
        withTimeout(waitLimitMs) {
            pageMeasurePasses(
                steps = flowOf(0),
                tracks = page,
                known = { recorder.known.get() },
                firstVisibleUri = { recorder.startUri },
                visibleCount = { visibleCount },
                read = { tracks, start, count ->
                    /** The page read this pass made. */
                    val call: PageRead = PageRead(
                        uris = tracks.map { track -> track.uri },
                        start = start,
                        visibleCount = count,
                    )
                    recorder.reads += call
                    check(recorder.reads.size <= readLimit) { "The pass read $readLimit pages without ending." }
                    afterRead(call)
                    tracks.associate { track -> track.uri to if (peak) measured else TrackMeasure(durationSec = 1.0) }
                },
                publish = { updates -> recorder.known.updateAndGet { current -> current + updates } },
                log = { line -> recorder.lines += line },
            )
        }
    }

    // What:     `@Test fun aTrackUriNamesItsPositionInThePage()` checks `startPositionFor` on a present URI.
    // Why:      A start position of zero for every URI would read the page from the top and ignore the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("position of a uri", () => expect(startPositionFor(page, "c")).toBe(2));
    // ```
    /** The position of "c" among a to e is two, and the first track is zero. */
    @Test
    fun aTrackUriNamesItsPositionInThePage() {
        assertEquals(2, startPositionFor(page, "c"))
        assertEquals(0, startPositionFor(page, "a"))
        assertEquals(4, startPositionFor(page, "e"))
    }

    // What:     `@Test fun anUnknownOrAbsentUriHasNoPosition()` checks `startPositionFor` on a URI the page lacks.
    // Why:      The list may not have reported yet, or the page may have changed; the read treats the negative value
    //           as the start of the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no position", () => {
    //   expect(startPositionFor(page, "z")).toBe(-1);
    //   expect(startPositionFor(page, null)).toBe(-1);
    // });
    // ```
    /** A URI outside the page and a null URI both give the negative value. */
    @Test
    fun anUnknownOrAbsentUriHasNoPosition() {
        assertEquals(-1, startPositionFor(page, "z"))
        assertEquals(-1, startPositionFor(page, null))
    }

    // What:     `@Test fun thePageIsReadOnceStartingAtTheFirstVisibleTrack()` checks one page call starts on screen.
    // Why:      The screen's rows come from the page read, so the read starts at the first visible track and carries
    //           every track of the page in one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one page read from the visible track", () => {
    //   expect(reads({visible: "c"})).toEqual([{uris: ["a","b","c","d","e"], start: 2, visibleCount: 3}]);
    // });
    // ```
    /** With "c" on screen, one page read carries all five tracks with start two and the visible count. */
    @Test
    fun thePageIsReadOnceStartingAtTheFirstVisibleTrack() {
        /** Recorder of the pass. */
        val recorder: Recorder = Recorder(startUri = "c")
        runOnePass(recorder, visibleCount = 3)
        assertEquals(listOf(PageRead(page.map { track -> track.uri }, start = 2, visibleCount = 3)), recorder.reads.toList())
    }

    // What:     `@Test fun noVisibleTrackStartsAtTheTopOfThePage()` checks the start without a reported track.
    // Why:      Before the list reports, and for a track the page lacks, the read starts at the page's first track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("starts at the top", () => expect(reads({visible: null})[0].start).toBe(0));
    // ```
    /** A null visible URI and an unknown one both begin at "a". */
    @Test
    fun noVisibleTrackStartsAtTheTopOfThePage() {
        /** Recorder with no visible track. */
        val nothing: Recorder = Recorder(startUri = null)
        runOnePass(nothing)
        assertEquals(0, nothing.reads.first().start)
        /** Recorder whose visible track is not on the page. */
        val unknown: Recorder = Recorder(startUri = "z")
        runOnePass(unknown)
        assertEquals(0, unknown.reads.first().start)
    }

    // What:     `@Test fun everyBatchIsPublishedAndTheEndOfThePassIsLogged()` checks the outputs of a pass.
    // Why:      A read must land on screen as soon as it returns, and the log line is the only trace of a finished
    //           pass in logcat.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("publishes and logs", () => { /* known holds all five; log says attempted=5 */ });
    // ```
    /** After one pass the published measures hold all five tracks and the log holds one completion line. */
    @Test
    fun everyBatchIsPublishedAndTheEndOfThePassIsLogged() {
        /** Recorder of the pass. */
        val recorder: Recorder = Recorder(startUri = null)
        runOnePass(recorder)
        assertEquals(setOf("a", "b", "c", "d", "e"), recorder.known.get().keys)
        assertEquals(listOf("page measures are complete attempted=5"), recorder.lines.toList())
    }

    // What:     `@Test fun aPageWithEveryPeakSkipsTheRead()` checks the read is not called when every row is measured.
    // Why:      Opening a page already filled by the cache must not issue another page lookup or store read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("all measured skips read", () => expect(readsWhenAllMeasured()).toBe(0));
    // ```
    /** A page whose every row already has a peak makes no read and logs attempted=0. */
    @Test
    fun aPageWithEveryPeakSkipsTheRead() = runBlocking {
        /** Lines the refresh logged. */
        val lines: MutableList<String> = CopyOnWriteArrayList()
        /** Count of reads made. */
        val reads: AtomicInteger = AtomicInteger(0)
        pageMeasurePasses(
            steps = flowOf(0),
            tracks = page,
            known = { page.associate { track -> track.uri to measured } },
            firstVisibleUri = { null },
            visibleCount = { 3 },
            read = { _, _, _ ->
                reads.incrementAndGet()
                emptyMap()
            },
            publish = {},
            log = { line -> lines += line },
        )
        assertEquals(0, reads.get())
        assertEquals(listOf("page measures are complete attempted=0"), lines.toList())
    }

    // What:     `@Test fun aStepArrivingDuringAReadDoesNotCancelIt()` checks the property the sweep fix rests on.
    // Why:      The sweep reports every few tracks. A refresh that restarted at each step cancelled the read in flight
    //           and began again at the top, so a large page got its measures only after the sweep ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a step does not cancel a read", async () => { /* start read, send step, expect 1 start and 0 cancels */ });
    // ```
    /** A second step while the first read waits leaves that read running, and its result is published once released. */
    @Test
    fun aStepArrivingDuringAReadDoesNotCancelIt() = runBlocking {
        /** Steps the refresh collects. */
        val steps = Channel<Int>(Channel.UNLIMITED)
        /** Opens when the first read may finish. */
        val release = CompletableDeferred<Unit>()
        /** Count of reads that started. */
        val started = AtomicInteger(0)
        /** Count of reads that were cancelled. */
        val cancelled = AtomicInteger(0)
        /** Count of reads published. */
        val published = AtomicInteger(0)
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = steps.receiveAsFlow(),
                tracks = page,
                known = { emptyMap() },
                firstVisibleUri = { null },
                visibleCount = { 3 },
                read = { tracks, _, _ ->
                    check(started.incrementAndGet() <= readLimit) { "The refresh read $readLimit pages, endlessly." }
                    try {
                        release.await()
                    } catch (cancellation: CancellationException) {
                        cancelled.incrementAndGet()
                        throw cancellation
                    }
                    tracks.associate { track -> track.uri to measured }
                },
                publish = { published.incrementAndGet() },
                log = {},
            )
        }
        steps.send(1)
        awaitCount("the first read to start") { started.get() == 1 }
        steps.send(2)
        delay(150)
        assertEquals("the step restarted the read", 1, started.get())
        assertEquals("the step cancelled the read", 0, cancelled.get())
        release.complete(Unit)
        awaitCount("the first read to be published") { published.get() >= 1 }
        steps.close()
        refresh.join()
        assertEquals("the read in flight must have been published, not discarded", 0, cancelled.get())
    }

    // What:     `@Test fun everySweepStepAfterAFinishedPassStartsAnotherPass()` checks the steps drive the passes.
    // Why:      The sweep may fill peaks after a pass ended, so each later step must check the page again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a step per pass", async () => { /* send 1, wait for its log line, send 2, expect two lines */ });
    // ```
    /** Two steps, the second sent after the first pass ended, give two completed passes. */
    @Test
    fun everySweepStepAfterAFinishedPassStartsAnotherPass() = runBlocking {
        /** Steps the refresh collects. */
        val steps = Channel<Int>(Channel.UNLIMITED)
        /** Lines the refresh logged, one per finished pass. */
        val lines: MutableList<String> = CopyOnWriteArrayList()
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = steps.receiveAsFlow(),
                tracks = page,
                known = { page.associate { track -> track.uri to measured } },
                firstVisibleUri = { null },
                visibleCount = { 3 },
                read = { _, _, _ -> emptyMap() },
                publish = {},
                log = { line -> lines += line },
            )
        }
        steps.send(1)
        awaitCount("the first pass to end") { lines.size == 1 }
        steps.send(2)
        awaitCount("the second pass to end") { lines.size == 2 }
        steps.close()
        refresh.join()
        assertEquals(2, lines.size)
    }

    // What:     `@Test fun aThousandStepsForSongsOfAnotherPageCauseNoRead()` checks the off-page skip.
    // Why:      While a million songs are measured, almost every report names a song of another page; reading the
    //           shown page for each spent battery and main-thread time although no visible row changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("other page costs nothing", async () => { /* send 1000 off-page steps; expect 0 reads and 0 main work */ });
    // ```
    /** A thousand steps naming songs of another page cause no read, no publish and no work on the caller's thread. */
    @Test
    fun aThousandStepsForSongsOfAnotherPageCauseNoRead() = runBlocking {
        /** Thread the case runs on, whose callbacks and page reads must stay at zero. */
        val caller: Thread = Thread.currentThread()
        /** Work of the page callbacks or page list that ran on the caller's thread. */
        val mainWork: AtomicInteger = AtomicInteger(0)
        /** The page, counting any callback and any row read on the caller's thread. */
        val countedPage: List<Track> = object : AbstractList<Track>() {
            override val size: Int get() = page.size
            override fun get(index: Int): Track {
                if (Thread.currentThread() == caller) {
                    mainWork.incrementAndGet()
                }
                return page[index]
            }
        }
        /** Page reads made. */
        val reads: AtomicInteger = AtomicInteger(0)
        /** Publishes made. */
        val published: AtomicInteger = AtomicInteger(0)
        /** Lines the refresh logged. */
        val lines: MutableList<String> = CopyOnWriteArrayList()
        /** Steps the refresh collects. */
        val steps = Channel<MeasureStep>(Channel.UNLIMITED)
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = steps.receiveAsFlow(),
                tracks = countedPage,
                known = {
                    if (Thread.currentThread() == caller) mainWork.incrementAndGet()
                    emptyMap()
                },
                firstVisibleUri = {
                    if (Thread.currentThread() == caller) mainWork.incrementAndGet()
                    "c"
                },
                visibleCount = { 3 },
                read = { _, _, _ ->
                    if (Thread.currentThread() == caller) mainWork.incrementAndGet()
                    reads.incrementAndGet()
                    emptyMap()
                },
                publish = {
                    if (Thread.currentThread() == caller) mainWork.incrementAndGet()
                    published.incrementAndGet()
                },
                log = { line ->
                    if (Thread.currentThread() == caller) mainWork.incrementAndGet()
                    lines += line
                },
            )
        }
        for (song in 0 until 1_000) {
            steps.send(MeasureStep(listOf("other-$song")))
        }
        steps.close()
        refresh.join()
        assertEquals("page reads", 0, reads.get())
        assertEquals("page publishes", 0, published.get())
        assertEquals("work on the caller's thread", 0, mainWork.get())
        assertEquals("log lines", emptyList<String>(), lines.toList())
    }

    // What:     `@Test fun oneStepForAVisibleSongReadsOnceAndPublishesIt()` checks a visible song refreshes the row.
    // Why:      The visible row's length and loudness must appear as soon as its own song is measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("visible song reads once", async () => { /* send step for "c"; expect one read and publish */ });
    // ```
    /** One step naming a visible song reads the page once and publishes its measure. */
    @Test
    fun oneStepForAVisibleSongReadsOnceAndPublishesIt() = runBlocking {
        /** Count of page reads. */
        val reads: AtomicInteger = AtomicInteger(0)
        /** Measures each publish received. */
        val published: MutableList<Map<String, TrackMeasure>> = CopyOnWriteArrayList()
        pageMeasurePasses(
            steps = flowOf(MeasureStep(listOf("c"))),
            tracks = page,
            known = { emptyMap() },
            firstVisibleUri = { "c" },
            visibleCount = { 3 },
            read = { _, _, _ ->
                reads.incrementAndGet()
                mapOf("c" to measured)
            },
            publish = { updates -> published += updates },
            log = {},
        )
        assertEquals(1, reads.get())
        assertEquals(listOf(mapOf("c" to measured)), published.toList())
    }

    // What:     `@Test fun oneStepForASongOfThePageThatIsNotVisibleDoesWhatItDoesToday()` checks page membership.
    // Why:      A measured song elsewhere on the shown page still refreshes the page, not only a row on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("page song off screen reads", async () => {
    //   /* send step for "e" while "a" is visible; expect one read */
    // });
    // ```
    /** One step naming a song of the page that is not visible reads and publishes the page as before. */
    @Test
    fun oneStepForASongOfThePageThatIsNotVisibleDoesWhatItDoesToday() = runBlocking {
        /** Count of page reads. */
        val reads: AtomicInteger = AtomicInteger(0)
        /** Measures each publish received. */
        val published: MutableList<Map<String, TrackMeasure>> = CopyOnWriteArrayList()
        pageMeasurePasses(
            steps = flowOf(MeasureStep(listOf("e"))),
            tracks = page,
            known = { emptyMap() },
            firstVisibleUri = { "a" },
            visibleCount = { 1 },
            read = { _, _, _ ->
                reads.incrementAndGet()
                page.associate { track -> track.uri to measured }
            },
            publish = { updates -> published += updates },
            log = {},
        )
        assertEquals(1, reads.get())
        assertEquals(setOf("a", "b", "c", "d", "e"), published.single().keys)
    }

    // What:     `@Test fun anUnnamedStepReads()` checks a step that names no song counts as any page.
    // Why:      The sweep's initial and final reports and older count-only steps must still refresh the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("unnamed step reads", async () => { /* send empty step; expect one read */ });
    // ```
    /** A step naming no song reads the page once. */
    @Test
    fun anUnnamedStepReads() = runBlocking {
        /** Count of page reads. */
        val reads: AtomicInteger = AtomicInteger(0)
        pageMeasurePasses(
            steps = flowOf(MeasureStep()),
            tracks = page,
            known = { emptyMap() },
            firstVisibleUri = { "c" },
            visibleCount = { 3 },
            read = { _, _, _ ->
                reads.incrementAndGet()
                emptyMap()
            },
            publish = {},
            log = {},
        )
        assertEquals(1, reads.get())
    }

    // What:     `@Test fun twoSongsOfThePageInQuickSuccessionBothArrive()` checks reports that arrive during a read.
    // Why:      Two page songs measured one after the other must both reach the screen, even when the first read was
    //           already in flight before the second song was measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("two quick page songs both arrive", async () => { /* hold first read, send second step, expect both */ });
    // ```
    /** Two page songs reported in quick succession both end up published. */
    @Test
    fun twoSongsOfThePageInQuickSuccessionBothArrive() = runBlocking {
        /** Steps the refresh collects. */
        val steps = Channel<MeasureStep>(Channel.UNLIMITED)
        /** Opens when the first read has begun. */
        val firstStarted = CompletableDeferred<Unit>()
        /** Opens when the first read may return. */
        val releaseFirst = CompletableDeferred<Unit>()
        /** Songs measured so far. */
        val measuredSongs: MutableList<String> = mutableListOf()
        /** The songs a read saw when it began. */
        val seenByRead: MutableList<List<String>> = CopyOnWriteArrayList()
        /** Measures published so far. */
        val known: java.util.concurrent.atomic.AtomicReference<Map<String, TrackMeasure>> =
            java.util.concurrent.atomic.AtomicReference<Map<String, TrackMeasure>>(emptyMap())
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = steps.receiveAsFlow(),
                tracks = page,
                known = { known.get() },
                firstVisibleUri = { "a" },
                visibleCount = { 3 },
                read = { _, _, _ ->
                    /** Songs measured before this read began. */
                    val seen: List<String> = synchronized(measuredSongs) { measuredSongs.toList() }
                    seenByRead += seen
                    if (seenByRead.size == 1) {
                        firstStarted.complete(Unit)
                        releaseFirst.await()
                    }
                    seen.associateWith { measured }
                },
                publish = { updates -> known.updateAndGet { current -> current + updates } },
                log = {},
            )
        }
        synchronized(measuredSongs) { measuredSongs += "b" }
        steps.send(MeasureStep(listOf("b")))
        firstStarted.await()
        synchronized(measuredSongs) { measuredSongs += "d" }
        steps.send(MeasureStep(listOf("d")))
        releaseFirst.complete(Unit)
        awaitCount("both page songs to be published") { "b" in known.get() && "d" in known.get() }
        steps.close()
        refresh.join()
        assertTrue("the first song must arrive", "b" in known.get())
        assertTrue("the second song must arrive", "d" in known.get())
    }

    /** Waits until [condition] holds, polling in short sleeps, and fails the case when the limit passes first. */
    private suspend fun awaitCount(what: String, condition: () -> Boolean) {
        try {
            withTimeout(waitLimitMs) {
                while (!condition()) {
                    delay(5)
                }
            }
        } catch (timeout: TimeoutCancellationException) {
            throw AssertionError("Timed out waiting for $what.", timeout)
        }
    }
}
