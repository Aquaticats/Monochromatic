// Tests that a native answer reaches the folder's owner with everything the messages need.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the tested file.
// Why:      the tested function is internal to it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.IOException` is the failure of a stream
// Why:      The answer about a failed write carries the exception itself
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException


// What:     `import org.junit.Assert.assertEquals` fails the test when two values differ
// Why:      The answers are plain values
//
// In TS you'd write (pseudocode):
// ```ts
// import { equal as assertEquals } from "node:assert/strict";
// ```
import org.junit.Assert.assertEquals


// What:     `import org.junit.Test` marks a function as a test
// Why:      The runner finds the tests by it
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `FolderPlace` is the last track and position of a folder.
// Why:      The opened answer carries one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace


/** Code of an answer to a look or a write. */
private const val REPORT_EVENT_KIND: Int = 2

/** Code of the answer about an opened folder. */
private const val OPENED_KIND: Int = 1

/**
 * What:
 * `class MusicFolderCacheFacadeTest` checks how native answers are turned into the owner's.
 * Why:
 * a message about a full drive or a drive that became read-only needs what the native side says about the failure.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("answerOf", () => {});
 * ```
 */
class MusicFolderCacheFacadeTest {
    /** The exception, the earlier write and the bytes reach the message's decision. */
    @Test
    fun aFailedWriteCarriesWhatTheMessageNeeds() {
        /** The exception of the failed write. */
        val cause = IOException("sync failed")
        /** Native answer about it. */
        val event = MusicFolderEventResult().apply {
            kind = REPORT_EVENT_KIND
            errorCode = MUSIC_FOLDER_ERROR_FULL_CARD
            failure = cause
            earlierWriteWorked = true
            bytesNeeded = 4_096L
            changedPaths = arrayOf("A/1.flac")
        }
        assertEquals(
            MusicFolderAnswer.Written(
                levels = emptyList(),
                noLongerCounting = listOf("A/1.flac"),
                recordsWritten = 0,
                failure = MusicFolderWriteFailureReport(
                    errorCode = MUSIC_FOLDER_ERROR_FULL_CARD,
                    failure = cause,
                    earlierWriteWorked = true,
                    bytesNeeded = 4_096L,
                ),
            ),
            answerOf(event),
        )
    }

    /** The list names every track, and only those that were measured have a level. */
    @Test
    fun anOpenedFolderListsAllTracksAndTheLevelsThereAre() {
        /** Native answer about an opened folder with one track that was not measured yet. */
        val event = MusicFolderEventResult().apply {
            kind = OPENED_KIND
            paths = arrayOf("A/1.flac", "A/2.flac")
            sizes = longArrayOf(10L, 20L)
            // The second time is not a whole millisecond; a walk gives whole ones.
            timesNanos = longArrayOf(5_000_000L, 7_999_999L)
            gains = floatArrayOf(Float.NaN, 0.5f)
            kinds = byteArrayOf(0, 2)
        }
        assertEquals(
            MusicFolderAnswer.Opened(
                paths = listOf("A/1.flac", "A/2.flac"),
                levels = listOf(MusicFolderLevel(path = "A/2.flac", gain = 0.5f, kind = 2)),
                facts = mapOf("A/1.flac" to FileFacts(10L, 5L), "A/2.flac" to FileFacts(20L, 7L)),
            ),
            answerOf(event),
        )
    }

    /** A later answer names the tracks it has rows for, also one with nothing in its row. */
    @Test
    fun aReportCarriesItsRowsWithTheirLengths() {
        /** Native answer with a measured track and one that left the list. */
        val event = MusicFolderEventResult().apply {
            kind = REPORT_EVENT_KIND
            paths = arrayOf("A/1.flac", "A/2.flac")
            durations = doubleArrayOf(3.0, Double.NaN)
            gains = floatArrayOf(0.5f, Float.NaN)
            kinds = byteArrayOf(2, 0)
        }
        val written = answerOf(event) as MusicFolderAnswer.Written
        assertEquals(listOf("A/1.flac", "A/2.flac"), written.paths)
        assertEquals(mapOf("A/1.flac" to 3.0), written.seconds)
        assertEquals(listOf("A/1.flac"), written.levels.map { level -> level.path })
    }

    @Test
    fun anOpenedFolderCarriesItsLastPlace() {
        val event = MusicFolderEventResult().apply {
            kind = OPENED_KIND
            lastPath = "A/1.flac"
            lastPositionSeconds = 61.0
            lastWrittenAtNanos = 12L
        }
        val opened = answerOf(event) as MusicFolderAnswer.Opened
        assertEquals(FolderPlace(null, "A/1.flac", 61.0, 12L), opened.lastPlace)
    }
}
