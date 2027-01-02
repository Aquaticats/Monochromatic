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
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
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
        /** URIs of the page tracks asked for, in the order asked. */
        val uris: List<String>,
        /** Page positions asked for, in the order asked. */
        val positions: List<Int>,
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
                read = { tracks, positions ->
                    /** The page read this pass made. */
                    val call: PageRead = PageRead(
                        uris = positions.map { at -> tracks[at].uri },
                        positions = positions,
                    )
                    recorder.reads += call
                    check(recorder.reads.size <= readLimit) { "The pass read $readLimit pages without ending." }
                    afterRead(call)
                    positions.associate { at ->
                        tracks[at].uri to if (peak) measured else TrackMeasure(durationSec = 1.0)
                    }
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
    /** With "c" on screen, one page read asks for all five tracks starting at two. */
    @Test
    fun thePageIsReadOnceStartingAtTheFirstVisibleTrack() {
        /** Recorder of the pass. */
        val recorder: Recorder = Recorder(startUri = "c")
        runOnePass(recorder, visibleCount = 3)
        assertEquals(
            listOf(
                PageRead(
                    uris = page.drop(2).map { track -> track.uri } + page.take(2).map { track -> track.uri },
                    positions = listOf(2, 3, 4, 0, 1),
                ),
            ),
            recorder.reads.toList(),
        )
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
        assertEquals(0, nothing.reads.first().positions.first())
        /** Recorder whose visible track is not on the page. */
        val unknown: Recorder = Recorder(startUri = "z")
        runOnePass(unknown)
        assertEquals(0, unknown.reads.first().positions.first())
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
            read = { _, _ ->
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
                read = { tracks, positions ->
                    check(started.incrementAndGet() <= readLimit) { "The refresh read $readLimit pages, endlessly." }
                    try {
                        release.await()
                    } catch (cancellation: CancellationException) {
                        cancelled.incrementAndGet()
                        throw cancellation
                    }
                    positions.associate { at -> tracks[at].uri to measured }
                },
                publish = { published.incrementAndGet() },
                log = {},
            )
        }
        steps.send(1)
        waitUntil("the first read to start") { started.get() == 1 }
        steps.send(2)
        delay(150)
        assertEquals("the step restarted the read", 1, started.get())
        assertEquals("the step cancelled the read", 0, cancelled.get())
        release.complete(Unit)
        waitUntil("the first read to be published") { published.get() >= 1 }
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
                read = { _, _ -> emptyMap() },
                publish = {},
                log = { line -> lines += line },
            )
        }
        steps.send(1)
        waitUntil("the first pass to end") { lines.size == 1 }
        steps.send(2)
        waitUntil("the second pass to end") { lines.size == 2 }
        steps.close()
        refresh.join()
        assertEquals(2, lines.size)
    }

    /** Reports of measured songs as the sweep makes them: each wakes the refresh, and the songs wait to be taken. */
    private class Reports {
        /** Songs nobody has taken yet. */
        private val waiting: MutableList<String> = mutableListOf()

        /** One value for each report. */
        val steps: Channel<Int> = Channel(Channel.UNLIMITED)

        /** Reports [song] as measured. */
        fun measured(song: String) {
            synchronized(waiting) { waiting += song }
            steps.trySend(1)
        }

        /** Takes the songs that wait, or null when none does. */
        fun take(): MeasureStep? = synchronized(waiting) {
            if (waiting.isEmpty()) null else MeasureStep(waiting.toList()).also { waiting.clear() }
        }
    }

    /** Runs the refresh over [page] for [reports], after its first pass, and answers what [recorder] saw since. */
    private suspend fun refreshAfterTheFirstPass(
        reports: Reports,
        recorder: Recorder,
        tracks: List<Track> = page,
        firstVisible: String = "a",
        report: suspend () -> Unit,
    ) = coroutineScope {
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = reports.steps.receiveAsFlow(),
                changed = reports::take,
                tracks = tracks,
                known = { recorder.known.get() },
                firstVisibleUri = { firstVisible },
                visibleCount = { 2 },
                read = { asked, positions ->
                    recorder.reads += PageRead(uris = positions.map { at -> asked[at].uri }, positions = positions)
                    if (recorder.reads.size == 1) emptyMap() else positions.associate { at -> asked[at].uri to measured }
                },
                publish = { updates -> recorder.known.updateAndGet { current -> current + updates } },
                log = { line -> recorder.lines += line },
            )
        }
        reports.steps.send(0)
        waitUntil("the first pass") { recorder.lines.size == 1 }
        report()
        reports.steps.close()
        refresh.join()
    }

    /** Confirms that a thousand measured songs of other pages read nothing and leave the page's rows alone. */
    @Test
    fun aThousandMeasuredSongsOfOtherPagesCauseNoRead() = runBlocking {
        /** Thread of the caller, which is the main thread in the app. */
        val caller: Thread = Thread.currentThread()
        /** Rows of the page made on the caller's thread. */
        val rowsOnTheCaller = AtomicInteger(0)
        /** The page, counting where its rows are made. */
        val counted: List<Track> = object : AbstractList<Track>() {
            override val size: Int get() = page.size

            override fun get(index: Int): Track {
                if (Thread.currentThread() == caller) {
                    rowsOnTheCaller.incrementAndGet()
                }
                return page[index]
            }
        }
        /** What the refresh did. */
        val recorder = Recorder()
        /** The sweep's reports. */
        val reports = Reports()
        refreshAfterTheFirstPass(reports, recorder, tracks = counted) {
            rowsOnTheCaller.set(0)
            for (song in 0 until 1_000) {
                reports.measured("other-$song")
            }
        }
        assertEquals("only the first pass read", 1, recorder.reads.size)
        assertEquals("only the first pass logged", 1, recorder.lines.size)
        assertEquals("rows made on the caller's thread", 0, rowsOnTheCaller.get())
    }

    /** Confirms that one measured song on the screen reads the page once and is published. */
    @Test
    fun aMeasuredSongOnTheScreenReadsOnceAndIsPublished() = runBlocking {
        /** What the refresh did. */
        val recorder = Recorder()
        /** The sweep's reports. */
        val reports = Reports()
        refreshAfterTheFirstPass(reports, recorder) { reports.measured("b") }
        assertEquals("the first pass and one more", 2, recorder.reads.size)
        assertEquals(measured, recorder.known.get()["b"])
    }

    /** Confirms that a measured song of the page below the screen reads the page too, as it did before. */
    @Test
    fun aMeasuredSongOfThePageBelowTheScreenReadsThePage() = runBlocking {
        /** What the refresh did. */
        val recorder = Recorder()
        /** The sweep's reports. */
        val reports = Reports()
        refreshAfterTheFirstPass(reports, recorder) { reports.measured("e") }
        assertEquals("the first pass and one more", 2, recorder.reads.size)
        assertEquals(measured, recorder.known.get()["e"])
    }

    /** Confirms that a song measured while a pass reads is read by the next pass and not lost. */
    @Test
    fun aSongMeasuredWhileAPassReadsArrivesWithTheNext() = runBlocking {
        /** Measures published so far. */
        val known: java.util.concurrent.atomic.AtomicReference<Map<String, TrackMeasure>> =
            java.util.concurrent.atomic.AtomicReference(emptyMap())
        /** The sweep's reports. */
        val reports = Reports()
        /** Completes when the pass for the first song reads. */
        val reading = CompletableDeferred<Unit>()
        /** Lets that pass go on. */
        val goOn = CompletableDeferred<Unit>()
        /** Reads made so far. */
        val reads = AtomicInteger(0)
        /** The refresh under test. */
        val refresh: Job = launch {
            pageMeasurePasses(
                steps = reports.steps.receiveAsFlow(),
                changed = reports::take,
                tracks = page,
                known = { known.get() },
                firstVisibleUri = { "a" },
                read = { _, _ ->
                    when (reads.incrementAndGet()) {
                        1 -> emptyMap()
                        2 -> {
                            reading.complete(Unit)
                            goOn.await()
                            mapOf("b" to measured)
                        }
                        else -> mapOf("d" to measured)
                    }
                },
                publish = { updates -> known.updateAndGet { current -> current + updates } },
                log = {},
            )
        }
        reports.steps.send(0)
        waitUntil("the first pass") { reads.get() == 1 }
        reports.measured("b")
        withTimeout(waitLimitMs) { reading.await() }
        reports.measured("d")
        goOn.complete(Unit)
        reports.steps.close()
        withTimeout(waitLimitMs) { refresh.join() }
        assertEquals(setOf("b", "d"), known.get().keys)
    }

    /** Confirms that a page pass asks only for the row that still lacks a measure, not for the rows already read. */
    @Test
    fun aPassReadsOnlyTheRowThatStillLacksAMeasure() = runBlocking {
        /** Page positions the pass asked to read. */
        val asked: MutableList<Int> = CopyOnWriteArrayList()
        /** Measures published so far. */
        val known: java.util.concurrent.atomic.AtomicReference<Map<String, TrackMeasure>> =
            java.util.concurrent.atomic.AtomicReference(
                page.indices.filter { at -> at != 1 }.associate { at -> page[at].uri to measured },
            )
        pageMeasurePasses(
            steps = flowOf(0),
            tracks = page,
            known = { known.get() },
            firstVisibleUri = { "a" },
            visibleCount = { 2 },
            read = { tracks, positions ->
                asked.addAll(positions)
                positions.associate { at -> tracks[at].uri to measured }
            },
            publish = { updates -> known.updateAndGet { current -> current + updates } },
            log = {},
        )
        assertEquals(listOf(1), asked)
        assertEquals(setOf("a", "b", "c", "d", "e"), known.get().keys)
    }

}
