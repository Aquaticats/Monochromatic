package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LoadFailure
import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import org.junit.Assert.assertEquals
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

    /** Dates show day first with an abbreviated English month and a 24-hour clock in the person's time zone. */
    @Test
    fun datesUseThePersonsZoneAndOneUnambiguousEnglishForm() {
        val instant = Instant.parse("2024-03-17T18:05:00Z").toEpochMilli()
        val previous = Locale.getDefault()
        try {
            Locale.setDefault(Locale.GERMANY)
            assertEquals(
                "17 Mar 2024, 14:05",
                fileDateText(instant, ZoneId.of("America/New_York")),
            )
        } finally {
            Locale.setDefault(previous)
        }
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

    /** No rows are produced before the read answers, so the dialog can say it is reading instead. */
    @Test
    fun pendingReadHasNoGroups() {
        assertTrue(fileDetailRows(null, TrackMeasure(durationSec = 84.0)).isEmpty())
    }

    /** Long texts become one row per line break, and a line without a break is cut at the chosen length. */
    @Test
    fun longTextChunksCutAtEveryLineBreakAndThenAtTheChosenLength() {
        assertEquals(
            listOf("line one", "line two", "xxxx"),
            longTextChunks("line one\nline two\nxxxx", maxChars = 8),
        )
        assertEquals(
            listOf("line one", "line two"),
            longTextChunks("line one\nline two"),
        )
        assertEquals(
            listOf("abcdefgh", "ij"),
            longTextChunks("abcdefghij", maxChars = 8),
        )
        assertEquals(
            listOf("abc def", "ghijk"),
            longTextChunks("abc def ghijk", maxChars = 8),
        )
        val longLine = "a".repeat(LONG_TEXT_ROW_CHARS + 1)
        assertEquals(
            listOf("a".repeat(LONG_TEXT_ROW_CHARS), "a"),
            longTextChunks(longLine),
        )
    }

    @Test
    fun longTextChunksStopAtThePieceStartWhenThereIsNoSpace() {
        assertEquals(
            listOf("あいう", "えおか", "き"),
            longTextChunks("あいうえおかき", maxChars = 3),
        )
    }

    @Test
    fun longTextChunksNeverSplitASurrogatePair() {
        val emoji = "😀"
        assertEquals(
            listOf("a", emoji, "b"),
            longTextChunks("a${emoji}b", maxChars = 2),
        )
        assertEquals(
            listOf(emoji, emoji),
            longTextChunks("${emoji}${emoji}", maxChars = 1),
        )
    }

    /** Each long-text chunk becomes its own row, with the label kept on the first chunk only. */
    @Test
    fun longTextsBecomeOneRowPerChunk() {
        val firstChunk = "a".repeat(LONG_TEXT_ROW_CHARS)
        val lyrics = "$firstChunk\nsecond line"
        val groups = listOf(
            FileFactGroup(
                heading = "Comments and lyrics",
                rows = listOf(
                    FileFactRow(label = "Title", value = "Song", standsBelowItsLabel = false),
                    FileFactRow(label = "Lyrics", value = lyrics, standsBelowItsLabel = true),
                    FileFactRow(label = "Comment", value = "note", standsBelowItsLabel = false),
                ),
            ),
        )
        val split = splitLongTextRows(groups)
        assertEquals(
            listOf(
                FileFactRow(label = "Title", value = "Song", standsBelowItsLabel = false),
                FileFactRow(label = "Lyrics", value = firstChunk, standsBelowItsLabel = true),
                FileFactRow(label = "", value = "second line", standsBelowItsLabel = true, continuesAbove = true),
                FileFactRow(label = "Comment", value = "note", standsBelowItsLabel = false),
            ),
            split.single().rows,
        )
        val verses = listOf(
            FileFactGroup(
                heading = "Comments and lyrics",
                rows = listOf(
                    FileFactRow(
                        label = "Lyrics",
                        value = "verse one\n\nverse two",
                        standsBelowItsLabel = true,
                    ),
                ),
            ),
        )
        assertEquals(
            listOf("verse one", "", "verse two"),
            splitLongTextRows(verses).single().rows.map { row -> row.value },
        )
    }

    @Test
    fun aFilmWithoutSoundSaysSoInTheSecondSentence() {
        val silent = trackLoadFailureMessage(LoadFailure.NO_SOUND, "Silent Reel.mkv")
        assertEquals("Could not play Silent Reel.mkv.\nIt has no sound.", silent.text)
        assertEquals(FeedbackKind.ERROR, silent.kind)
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
