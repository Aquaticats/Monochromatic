package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LoadFailure
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** M5 and M6 wording: File details shows name, size and folder; a failed open says what happened. */
class TrackDetailsMessagesTest {
    @Test
    fun sizesUseTheDesktopUnitsAndOneDecimal() {
        assertEquals("0.5 KB", humanFileSize(512))
        assertEquals("1.5 KB", humanFileSize(1536))
        assertEquals("2.0 MB", humanFileSize(2L * 1024 * 1024))
        assertEquals("1.0 GB", humanFileSize(1024L * 1024 * 1024))
    }

    /** Keep deep folders and the root label, including names with non-ASCII characters. */
    @Test
    fun detailsKeepTheWholeFolder() {
        assertEquals("Library root", fileDetailsFolder("song.mp3"))
        assertEquals("音楽/Artist/Album/Disc 1", fileDetailsFolder("音楽/Artist/Album/Disc 1/song.mp3"))
    }

    /** Preserve the header length until a measured length arrives. */
    @Test
    fun detailsUseTheInspectedTracksAudioFacts() {
        val info = TrackFileInfo(sizeBytes = 1536, durationSec = 84.0, sampleRate = 48000, channels = 2)
        assertEquals(
            listOf(
                "File size" to "1.5 KB",
                "Duration" to "1:24",
                "Sample rate" to "48000 Hz",
                "Channels" to "2",
                "True peak" to MEASURE_NOT_MEASURED_TEXT,
            ),
            fileDetailRows(info, null),
        )
        // A more accurate analysis can finish while the popup is open.
        val measure = TrackMeasure(durationSec = 85.0, peakDbtp = -1.5, peakExact = false)
        val rows = fileDetailRows(info, measure).toMap()
        assertEquals("1:25", rows["Duration"])
        assertEquals("−1.5 dBTP (sampled)", rows["True peak"])
    }

    /** An inaccessible file must keep its available analysis, without inventing a size or a sample rate. */
    @Test
    fun detailsDistinguishPendingFromUnavailableFields() {
        val measure = TrackMeasure(durationSec = null, peakDbtp = -1.5, peakExact = true)
        val pending = fileDetailRows(null, measure).toMap()
        assertEquals("Reading…", pending["File size"])
        val rows = fileDetailRows(TrackFileInfo(sizeBytes = null), measure).toMap()
        for (label in listOf("File size", "Duration", "Sample rate", "Channels")) {
            assertEquals(label, "Unknown", rows[label])
        }
        assertEquals("−1.5 dBTP", rows["True peak"])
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
