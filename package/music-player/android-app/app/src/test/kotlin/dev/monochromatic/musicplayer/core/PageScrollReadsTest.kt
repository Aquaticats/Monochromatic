// Cases of pageScrollPasses and mergeMeasureUpdates: the screen rows are read before any read ahead, a newer visible
// window replaces a read ahead not yet started, and a merge keeps known peaks and durations when an update has none.

// What:     `package ...core` places the test beside `PageScrollReads.kt`, which declares the functions.
// Why:      The test reaches the internal scheduler and merge helper without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class PageScrollReadsTest` groups the scroll read-ahead scheduling cases.
// Why:      The host test uses fake reads, so no device, context, or Compose runtime is involved.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("pageScrollPasses", () => { /* cases */ });
// ```
/** Verifies the scroll read-ahead scheduling and the measure merge with fake reads. */
class PageScrollReadsTest {
    /** Longest wait for a case, so a scheduler that never ends fails the case instead of hanging it. */
    private val waitLimitMs: Long = 5_000

    /** Visible track row count used by the cases. */
    private val visibleCount: Int = 2

    /** First visible position used by the cases, two screens down the page. */
    private val screenStart: Int = 2 * visibleCount

    /** Next visible position one screen on from [screenStart]. */
    private val nextStart: Int = screenStart + visibleCount

    /** Rows on the test page, four screens tall. */
    private val pageTrackCount: Int = 4 * visibleCount

    /** A page of tracks in page order. */
    private val page: List<Track> = (0 until pageTrackCount).map { index ->
        val uri: String = "track-$index"
        Track(uri = uri, displayPath = uri)
    }

    /** Duration a measured track reports. */
    private val measuredDurationSec: Double = 1.0

    /** Peak a measured track reports. */
    private val measuredPeakDbtp: Double = -3.0

    /** Peak a read-ahead track reports. */
    private val aheadPeakDbtp: Double = -2.0

    /** A measure whose peak is already known. */
    private val measured: TrackMeasure = TrackMeasure(
        durationSec = measuredDurationSec,
        peakDbtp = measuredPeakDbtp,
        peakExact = true,
    )

    /** One read the scheduler asked for. */
    private data class ReadCall(
        /** Whether the read asked for the screen rows or the rows around them. */
        val kind: String,
        /** Page positions read for the screen rows, or empty for a read ahead. */
        val positions: List<Int> = emptyList(),
        /** First visible position passed to a read ahead, or -1 for a screen read. */
        val start: Int = -1,
        /** Visible track row count passed to a read ahead, or -1 for a screen read. */
        val count: Int = -1,
    )

    // What:     `@Test fun theScreenRowsAreReadBeforeAnyReadAhead()` checks the call order of one window.
    // Why:      The rows on screen always go first, so the read ahead must not be asked for before the screen read
    //           returns and publishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("screen before ahead", () => expect(calls).toEqual([screen, ahead]));
    // ```
    /** One window asks for its screen rows before it asks for any read ahead. */
    @Test
    fun theScreenRowsAreReadBeforeAnyReadAhead() = runBlocking {
        withTimeout(waitLimitMs) {
            /** Reads the scheduler asked for, in order. */
            val calls: CopyOnWriteArrayList<ReadCall> = CopyOnWriteArrayList()
            pageScrollPasses(
                windows = flowOf(screenStart to visibleCount),
                tracks = page,
                known = { emptyMap() },
                read = { _, positions ->
                    calls += ReadCall(kind = "screen", positions = positions)
                    page.associate { track -> track.uri to measured }
                },
                readAhead = { _, start, count ->
                    calls += ReadCall(kind = "ahead", start = start, count = count)
                    mapOf(page.first().uri to TrackMeasure(durationSec = null, peakDbtp = aheadPeakDbtp, peakExact = true))
                },
                publish = {},
                log = {},
            )
            assertEquals(
                listOf(
                    ReadCall(kind = "screen", positions = (screenStart until screenStart + visibleCount).toList()),
                    ReadCall(kind = "ahead", start = screenStart, count = visibleCount),
                ),
                calls.toList(),
            )
        }
    }

    // What:     `@Test fun aNewerWindowReplacesAReadAheadNotYetStarted()` checks the replacement rule.
    // Why:      A read ahead that has not started when a newer position arrives must never run; the newer window's
    //           screen rows are asked for first and its own read ahead follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("newer window replaces ahead", () => {
    //   startReadFor(A, blocked); send(B); releaseA();
    //   expect(calls).toEqual([screen(A), screen(B), ahead(B)]);
    // });
    // ```
    /** A newer visible window arriving during the screen read replaces the read ahead of the older window. */
    @Test
    fun aNewerWindowReplacesAReadAheadNotYetStarted() = runBlocking {
        withTimeout(waitLimitMs) {
            /** Window stream the test feeds while the first screen read is blocked. */
            val windows = Channel<Pair<Int, Int>>(Channel.UNLIMITED)
            /** Opens when the first screen read starts. */
            val firstStarted = CompletableDeferred<Unit>()
            /** Opens when the test lets the first screen read finish. */
            val releaseFirst = CompletableDeferred<Unit>()
            /** Reads the scheduler asked for, in order. */
            val calls: CopyOnWriteArrayList<ReadCall> = CopyOnWriteArrayList()
            /** Scheduler under test. */
            val refresh = launch {
                pageScrollPasses(
                    windows = windows.receiveAsFlow(),
                    tracks = page,
                    known = { emptyMap() },
                    read = { _, positions ->
                        calls += ReadCall(kind = "screen", positions = positions)
                        if (screenStart in positions) {
                            firstStarted.complete(Unit)
                            releaseFirst.await()
                        }
                        page.associate { track -> track.uri to measured }
                    },
                    readAhead = { _, start, count ->
                        calls += ReadCall(kind = "ahead", start = start, count = count)
                        emptyMap()
                    },
                    publish = {},
                    log = {},
                )
            }
            windows.send(screenStart to visibleCount)
            firstStarted.await()
            windows.send(nextStart to visibleCount)
            windows.close()
            releaseFirst.complete(Unit)
            refresh.join()
            assertEquals(
                listOf(
                    ReadCall(kind = "screen", positions = (screenStart until screenStart + visibleCount).toList()),
                    ReadCall(kind = "screen", positions = (nextStart until nextStart + visibleCount).toList()),
                    ReadCall(kind = "ahead", start = nextStart, count = visibleCount),
                ),
                calls.toList(),
            )
            assertTrue(calls.none { call -> call.kind == "ahead" && call.start == screenStart })
        }
    }

    // What:     `@Test fun aReadAheadRefusesAPageSpanningTwoUnits()` checks the unit refusal rule.
    // Why:      The page request carries one unit, so a read ahead must refuse rather than read rows of another
    //           unit's page under the first row's unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one unit or refuse", () => {
    //   expect(readAheadUnitFor(["volume"])).toBe("volume");
    //   expect(readAheadUnitFor(["volume", "tree"])).toBeNull();
    // });
    // ```
    /** A single unit is returned, and rows spanning another unit refuse the read ahead. */
    @Test
    fun aReadAheadRefusesAPageSpanningTwoUnits() {
        /** Unit of the media library's volume, used by every row of a one-unit page. */
        val volume: String = "external_primary"
        /** Unit of a picked folder tree, which differs from the volume. */
        val tree: String = "tree-picked"
        assertEquals(volume, readAheadUnitFor(listOf(volume, volume)))
        assertNull(readAheadUnitFor(listOf(volume, tree)))
        assertNull(readAheadUnitFor(emptyList()))
    }

    // What:     `@Test fun anUpdateWithoutAPeakKeepsTheKnownPeakAndDuration()` checks the merge rule.
    // Why:      A screen read carries no peak for rows outside the screen and a read ahead carries no duration, so
    //           publishing one must not erase what the other published.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("merge keeps values", () => expect(merge(prev, update)).toEqual({ uri: { 1.0, -3.0, true } }));
    // ```
    /** Merging a peak-only update keeps the known duration, and merging a duration-only update keeps the peak. */
    @Test
    fun anUpdateWithoutAPeakKeepsTheKnownPeakAndDuration() {
        /** URI of the merged track. */
        val uri: String = page.first().uri
        /** Measure published by a screen read for a row outside the screen: duration only. */
        val durationOnly: TrackMeasure = TrackMeasure(durationSec = measuredDurationSec, peakDbtp = null, peakExact = false)
        /** Measure published by a read ahead: peak only. */
        val peakOnly: TrackMeasure = TrackMeasure(durationSec = null, peakDbtp = aheadPeakDbtp, peakExact = true)
        /** After merging the peak only, the duration is kept. */
        val afterPeak: Map<String, TrackMeasure> = mergeMeasureUpdates(mapOf(uri to durationOnly), mapOf(uri to peakOnly))
        assertEquals(TrackMeasure(durationSec = measuredDurationSec, peakDbtp = aheadPeakDbtp, peakExact = true), afterPeak[uri])
        /** After merging the duration only, the peak is kept. */
        val afterDuration: Map<String, TrackMeasure> = mergeMeasureUpdates(mapOf(uri to measured), mapOf(uri to durationOnly))
        assertEquals(measured, afterDuration[uri])
        /** A row with no previous measure is unchanged by the merge. */
        val fresh: Map<String, TrackMeasure> = mergeMeasureUpdates(emptyMap(), mapOf(uri to durationOnly))
        assertNull(fresh[uri]?.peakDbtp)
    }
}
