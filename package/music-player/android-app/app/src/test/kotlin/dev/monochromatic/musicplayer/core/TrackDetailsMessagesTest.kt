package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LoadFailure
import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/** M5, M6 and D188 wording: File details shows ordered groups, app-known values, and failed opens say what happened. */
class TrackDetailsMessagesTest {
    /** Keep deep folders and the root label, including names with non-ASCII characters. */
    @Test
    fun detailsKeepTheWholeFolder() {
        assertEquals("Library root", fileDetailsFolder("song.mp3"))
        assertEquals("音楽/Artist/Album/Disc 1", fileDetailsFolder("音楽/Artist/Album/Disc 1/song.mp3"))
    }

    /** The decoder and the Rust encoder share one pinned byte-length form, including a value below its label. */
    @Test
    fun encodedGroupsDecodeToRowsAndLongTexts() {
        val encoded = "1:5:Sound2:5:Title4:Song06:Lyrics17:line one\nline two1"
        assertEquals(
            listOf(
                FileFactGroup(
                    heading = "Sound",
                    rows = listOf(
                        FileFactRow(label = "Title", value = "Song", standsBelowItsLabel = false),
                        FileFactRow(label = "Lyrics", value = "line one\nline two", standsBelowItsLabel = true),
                    ),
                ),
            ),
            decodeFileFactGroups(encoded),
        )
    }

    /** Byte lengths count UTF-8 bytes so a two-byte letter decodes whole. */
    @Test
    fun encodedGroupsCountUtf8Bytes() {
        assertEquals(
            listOf(
                FileFactGroup(
                    heading = "Other",
                    rows = listOf(FileFactRow(label = "Größe", value = "é", standsBelowItsLabel = false)),
                ),
            ),
            decodeFileFactGroups("1:5:Other1:7:Größe2:é0"),
        )
    }

    /** Malformed or trailing bytes are refused instead of producing a half dialog. */
    @Test
    fun encodedGroupsRefuseMalformedText() {
        assertThrows(IllegalArgumentException::class.java) { decodeFileFactGroups("1:5:Sound0:0") }
        assertThrows(IllegalArgumentException::class.java) { decodeFileFactGroups("0:x") }
    }

    /** Dates show day first with an abbreviated month and a 24-hour clock in the person's time zone. */
    @Test
    fun datesUseThePersonsZoneAndOneUnambiguousForm() {
        val instant = Instant.parse("2024-03-17T18:05:00Z").toEpochMilli()
        assertEquals(
            "17 Mar 2024, 14:05",
            fileDateText(instant, ZoneId.of("America/New_York"), Locale.ENGLISH),
        )
    }

    /** Playback level is the reduction the player's own rule applies, and zero when it leaves the song alone. */
    @Test
    fun playbackLevelFollowsTheEngineGainDecision() {
        assertEquals("Not measured yet", playbackLevelText(null))
        assertEquals("Not measured yet", playbackLevelText(TrackMeasure(durationSec = 84.0)))
        assertEquals("−0.6 dB", playbackLevelText(TrackMeasure(durationSec = 84.0, peakDbtp = -0.4, peakExact = true)))
        assertEquals("0 dB", playbackLevelText(TrackMeasure(durationSec = 84.0, peakDbtp = -1.0, peakExact = true)))
        assertEquals("0 dB", playbackLevelText(TrackMeasure(durationSec = 84.0, peakDbtp = -8.0, peakExact = true)))
        assertEquals(
            "0 dB",
            playbackLevelText(TrackMeasure(durationSec = 84.0, peakDbtp = Double.NEGATIVE_INFINITY, peakExact = true)),
        )
    }

    /** True peak is finished words for the Sound row, keeping the sampled marker. */
    @Test
    fun truePeakUsesFinishedWords() {
        assertEquals("Not measured yet", fileDetailsTruePeakText(null))
        assertEquals("Not measured yet", fileDetailsTruePeakText(TrackMeasure(durationSec = 84.0)))
        assertEquals(
            "−1.5 dBTP",
            fileDetailsTruePeakText(TrackMeasure(durationSec = 84.0, peakDbtp = -1.5, peakExact = true)),
        )
        assertEquals(
            "−1.5 dBTP (sampled)",
            fileDetailsTruePeakText(TrackMeasure(durationSec = 84.0, peakDbtp = -1.5, peakExact = false)),
        )
    }

    /** An unreadable file keeps the Sound and File groups with Unknown values and the app-known fields. */
    @Test
    fun unreadableFileKeepsSoundAndFileGroupsInOrder() {
        val modified = Instant.parse("2024-03-17T18:05:00Z").toEpochMilli()
        val info = TrackFileInfo(handle = 0L, sizeBytes = 1536L, modifiedMillis = modified, createdMillis = null)
        val groups = fileDetailRows(
            info,
            TrackMeasure(durationSec = 84.0, peakDbtp = -0.4, peakExact = true),
            ZoneId.of("America/New_York"),
            Locale.ENGLISH,
        )
        assertEquals(listOf("Sound", "File"), groups.map { group -> group.heading })
        assertEquals(
            listOf("Format", "Bit rate", "Sample rate", "Channels", "Duration", "True peak", "Playback level"),
            groups[0].rows.map { row -> row.label },
        )
        assertEquals(
            listOf("Unknown", "Unknown", "Unknown", "Unknown", "Unknown", "−0.4 dBTP", "−0.6 dB"),
            groups[0].rows.map { row -> row.value },
        )
        assertEquals(
            listOf("File size", "Modified", "Created"),
            groups[1].rows.map { row -> row.label },
        )
        assertEquals(
            listOf("1.5 KB", "17 Mar 2024, 14:05", "Unknown"),
            groups[1].rows.map { row -> row.value },
        )
    }

    /** No rows are produced before the read answers, so the dialog can say it is reading instead. */
    @Test
    fun pendingReadHasNoGroups() {
        assertTrue(fileDetailRows(null, TrackMeasure(durationSec = 84.0)).isEmpty())
    }

    @Test
    fun anUnreadableTrackAndAStalledProviderGetDifferentAdvice() {
        val unreadable = trackLoadFailureMessage(LoadFailure.UNREADABLE, "song.mp3")
        val stalled = trackLoadFailureMessage(LoadFailure.TIMED_OUT, "song.mp3")
        assertTrue(unreadable.text.contains("song.mp3"))
        assertTrue(stalled.text.contains("did not answer"))
        assertEquals(FeedbackKind.ERROR, stalled.kind)
        assertEquals(TRACK_LOAD_ERROR_ID, stalled.id)
    }

    @Test
    fun aTrackOfAFolderThatIsNotThereNamesTheFolderAndNotTheFile() {
        val away = trackLoadFailureMessage(LoadFailure.UNREADABLE, "song.mp3", folderNotThere = "Card Album")
        assertEquals("Could not play song.mp3.\nThe folder “Card Album” couldn't be read.", away.text)
        val stalled = trackLoadFailureMessage(LoadFailure.TIMED_OUT, "song.mp3", folderNotThere = "Card Album")
        assertTrue("a slow library is still said to be slow", stalled.text.contains("did not answer"))
    }
}
