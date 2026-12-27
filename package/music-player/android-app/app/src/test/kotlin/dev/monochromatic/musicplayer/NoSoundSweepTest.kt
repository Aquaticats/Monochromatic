package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.SweepLedger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A file with no sound is swept, not failed, not told, and not tried again when the library changes. */
class NoSoundSweepTest {
    @Test
    fun aSilentFileIsSweptNotFailedAndNotRetriedWhenTheLibraryChanges() {
        val silent = "content://media/external/audio/media/5"
        val marks = SweepMarks(listOf(silent)) { 7L }
        marks.note(0, SweepOutcome.NO_SOUND)
        assertTrue(marks.failures().isEmpty())
        assertEquals(listOf(silent to 7L), marks.swept())
        assertTrue(marks.done().isEmpty())
        val record = SweepLedger.EMPTY.record(done = marks.swept(), failures = marks.failures())
        assertTrue(record.newFailures.isEmpty())
        assertEquals(0, record.ledger.failedCount)
        val grown = listOf(silent, "content://media/external/audio/media/6")
        val plan = record.ledger.plan(grown, { 7L }, retryFailed = false)
        assertEquals(listOf("content://media/external/audio/media/6"), plan.todo)
    }
}
