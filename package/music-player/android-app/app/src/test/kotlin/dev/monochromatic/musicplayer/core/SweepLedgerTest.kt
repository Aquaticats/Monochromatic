package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** M9 and D113: new, replaced, edited and failed files decide what the analysis does and when it starts. */
class SweepLedgerTest {
    /** Content URIs of [count] tracks. */
    private fun uris(count: Int): List<String> =
        (0 until count).map { index -> "content://media/external/audio/media/$index" }

    /** Signature function for libraries whose scan reported nothing. */
    private val noSignature: (String) -> Long = { 0L }

    /** Pairs each URI with signature [signature], the shape [SweepLedger.record] takes. */
    private fun pairs(list: List<String>, signature: Long = 0L): List<Pair<String, Long>> =
        list.map { uri -> uri to signature }

    @Test
    fun anEmptyLedgerHasEveryTrackToAnalyze() {
        val library = uris(5)
        val plan = SweepLedger.EMPTY.plan(library, noSignature, retryFailed = false)
        assertEquals(library, plan.todo)
        assertEquals(5, plan.fresh)
        assertTrue(shouldStartAnalysis(sourceReadable = true, plan = plan))
    }

    @Test
    fun aLibraryThatGainedTracksAfterTheFirstSweepStartsAgainForTheNewOnesOnly() {
        val first = uris(150)
        val afterFirstSweep = SweepLedger.EMPTY.record(pairs(first), emptyList()).ledger
        assertFalse(shouldStartAnalysis(true, afterFirstSweep.plan(first, noSignature, retryFailed = false)))
        val grown = first + uris(153).drop(150)
        val plan = afterFirstSweep.plan(grown, noSignature, retryFailed = false)
        assertEquals(uris(153).drop(150), plan.todo)
        assertTrue(shouldStartAnalysis(sourceReadable = true, plan = plan))
    }

    @Test
    fun aReplacedOrEditedFileKeepsItsUriButIsNewWorkBecauseItsSignatureChanged() {
        val library = uris(3)
        val ledger = SweepLedger.EMPTY.record(pairs(library, signature = 111L), emptyList()).ledger
        assertTrue(ledger.plan(library, { 111L }, retryFailed = false).todo.isEmpty())
        val edited = ledger.plan(library, { uri -> if (uri == library[1]) 222L else 111L }, retryFailed = false)
        assertEquals(listOf(library[1]), edited.todo)
        assertEquals(1, edited.fresh)
    }

    @Test
    fun aRemovedTrackNeverStartsASweep() {
        val ledger = SweepLedger.EMPTY.record(pairs(uris(10)), emptyList()).ledger
        assertTrue(ledger.plan(uris(9), noSignature, retryFailed = true).todo.isEmpty())
    }

    @Test
    fun nothingStartsWithoutAReadableSourceOrWithoutWork() {
        val work = SweepLedger.EMPTY.plan(uris(3), noSignature, retryFailed = false)
        assertFalse(shouldStartAnalysis(sourceReadable = false, plan = work))
        val none = SweepLedger.EMPTY.record(pairs(uris(3)), emptyList()).ledger.plan(uris(3), noSignature, true)
        assertFalse(shouldStartAnalysis(sourceReadable = true, plan = none))
    }

    @Test
    fun aFailedFileIsReportedOnceAndRetriedOnlyAtStartOrWhenTheLibraryChanges() {
        val library = uris(4)
        val bad = library[2]
        val good = library - bad
        val first = SweepLedger.EMPTY.record(pairs(good), listOf(bad to 0L))
        assertEquals(listOf(bad), first.newFailures)
        // The library did not change: no start, however often it is rescanned.
        assertTrue(first.ledger.plan(library, noSignature, retryFailed = false).todo.isEmpty())
        // The app starts again: the failure is tried again.
        val atStart = first.ledger.plan(library, noSignature, retryFailed = true)
        assertEquals(listOf(bad), atStart.todo)
        assertEquals(1, atStart.retried)
        // It fails again: it is not reported a second time.
        val second = first.ledger.record(emptyList(), listOf(bad to 0L))
        assertTrue(second.newFailures.isEmpty())
        // The library gains a file: the failure rides along with the new work.
        val grown = library + "content://media/external/audio/media/99"
        val whenChanged = second.ledger.plan(grown, noSignature, retryFailed = false)
        assertEquals(listOf("content://media/external/audio/media/99", bad), whenChanged.todo)
        assertEquals(1, whenChanged.fresh)
        assertEquals(1, whenChanged.retried)
    }

    @Test
    fun aFileThatDecodesOnRetryLeavesTheFailedSet() {
        val bad = "content://media/external/audio/media/7"
        val failed = SweepLedger.EMPTY.record(emptyList(), listOf(bad to 5L)).ledger
        val healed = failed.record(listOf(bad to 5L), emptyList()).ledger
        assertEquals(0, healed.failedCount)
        assertEquals(1, healed.sweptCount)
        assertTrue(healed.plan(listOf(bad), { 5L }, retryFailed = true).todo.isEmpty())
    }

    @Test
    fun aFailedFileThatIsEditedIsReportedAgainBecauseItIsAnotherFile() {
        val bad = "content://media/external/audio/media/7"
        val failed = SweepLedger.EMPTY.record(emptyList(), listOf(bad to 5L)).ledger
        val plan = failed.plan(listOf(bad), { 6L }, retryFailed = false)
        assertEquals(listOf(bad), plan.todo)
        assertEquals(1, plan.fresh)
        assertEquals(listOf(bad), failed.record(emptyList(), listOf(bad to 6L)).newFailures)
    }

    /** After the update from exact to whole-second times, a track that was analyzed or failed is known as before. */
    @Test
    fun aTrackAnEarlierVersionRecordedUnderItsExactTimeIsNotNewWork() {
        /** Track that was analyzed, one that failed and one that changed since. */
        val (done, failed, changed) = uris(3)
        /** Ledger of the earlier version, with signature 7 over the exact time. */
        val earlier = SweepLedger.EMPTY.record(listOf(done to 7L, changed to 7L), listOf(failed to 7L)).ledger
        /** Exact signatures of the walk after the update; the changed track has another. */
        val exact: Map<String, Long> = mapOf(done to 7L, failed to 7L, changed to 8L)
        /** Plan of the first start after the update, whose usual signature 9 the ledger never saw. */
        val plan = earlier.plan(uris(3), { 9L }, retryFailed = false, exactSignatureOf = { uri -> exact.getValue(uri) })
        assertEquals("only the changed track is new", 1, plan.fresh)
        assertEquals("the failure is retried beside new work, as before", listOf(changed, failed), plan.todo)
        assertEquals("without exact times all three are new", 3, earlier.plan(uris(3), { 9L }, false).fresh)
    }

    @Test
    fun aTrackOnlyNotReachedDoesNotHaveTheFailuresTriedAgain() {
        /** One failed file and one the app did not get at. */
        val ledger = SweepLedger.EMPTY.record(emptyList(), listOf("content://bad" to 1L)).ledger
        val plan = ledger.plan(
            listOf("content://bad", "content://unreached"),
            { 1L },
            retryFailed = false,
            unreached = { uri -> uri == "content://unreached" },
        )
        assertEquals(listOf("content://unreached"), plan.todo)
    }

    @Test
    fun theLedgerSurvivesTheRoundTripThroughItsBytes() {
        val ledger = SweepLedger.EMPTY.record(pairs(uris(1000), 9L), listOf("content://bad" to 1L)).ledger
        val restored = SweepLedger.fromBytes(ledger.toBytes())
        assertEquals(1000, restored.sweptCount)
        assertEquals(1, restored.failedCount)
        assertTrue(restored.plan(uris(1000), { 9L }, retryFailed = false).todo.isEmpty())
        assertEquals(listOf("content://other/1"), restored.plan(listOf("content://other/1"), { 9L }, false).todo)
    }

    @Test
    fun aDamagedOrOlderFileGivesAnEmptyLedgerSoEverythingIsAnalyzedAgain() {
        assertEquals(0, SweepLedger.fromBytes(ByteArray(13)).sweptCount)
        assertEquals(0, SweepLedger.fromBytes(ByteArray(16)).sweptCount)
        val good = SweepLedger.EMPTY.record(pairs(uris(5)), emptyList()).ledger.toBytes()
        assertEquals(0, SweepLedger.fromBytes(good.copyOf(good.size - 3)).sweptCount)
    }

    @Test
    fun aDamagedFailedCountCannotWrapOutOfTheShapeCheckAndAllocate() {
        val damaged = java.nio.ByteBuffer.wrap(SweepLedger.EMPTY.toBytes())
            .putInt(OVERFLOWING_FAILED_COUNT_OFFSET, OVERFLOWING_FAILED_COUNT)
            .array()
        val restored = SweepLedger.fromBytes(damaged)
        assertEquals(0, restored.sweptCount)
        assertEquals(0, restored.failedCount)
    }

    @Test
    fun addingTheSameTracksTwiceKeepsOneEntryEach() {
        val once = SweepLedger.EMPTY.record(pairs(uris(20)), emptyList()).ledger
        assertEquals(20, once.record(pairs(uris(20)), emptyList()).ledger.sweptCount)
    }

    private companion object {
        /** Byte offset of the failed count in [SweepLedger.toBytes]: magic, swept count, then the failed count. */
        const val OVERFLOWING_FAILED_COUNT_OFFSET: Int = Int.SIZE_BYTES * 2

        /** Failed count whose Int product with Long.SIZE_BYTES wraps to zero. */
        const val OVERFLOWING_FAILED_COUNT: Int = 1 shl 30
    }
}
