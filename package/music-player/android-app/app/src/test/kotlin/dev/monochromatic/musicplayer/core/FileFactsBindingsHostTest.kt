package dev.monochromatic.musicplayer.core

import android.os.ParcelFileDescriptor
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.loadPlayerLibrary
import dev.monochromatic.musicplayer.facts.AudioFileFactsHandle
import java.io.File
import java.time.Instant
import java.time.ZoneId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Host JVM test of the UniFFI file-facts bindings: unreadable files keep D188's groups without Created. */
@RunWith(RobolectricTestRunner::class)
class FileFactsBindingsHostTest {
    @Test
    fun unreadableFileKeepsSoundAndFileGroupsInOrder() {
        loadPlayerLibrary()
        val context = ApplicationProvider.getApplicationContext<android.app.Application>()
        val file = File(context.cacheDir, "file-facts-bindings.bin")
        file.writeText("not an audio file")
        val handle = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { open ->
            AudioFileFactsHandle(open.fd, null)
        }
        val modified = Instant.parse("2024-03-17T18:05:00Z").toEpochMilli()
        val info = TrackFileInfo(facts = handle, sizeBytes = 1536L, modifiedMillis = modified)
        val groups = fileDetailRows(
            info,
            TrackMeasure(durationSec = 84.0, peakDbtp = -0.4, peakExact = true),
            ZoneId.of("America/New_York"),
        )
        assertEquals(listOf("Sound", "File"), groups.map { group -> group.heading })
        assertEquals(
            listOf("Format", "Bit rate", "Sample rate", "Channels", "Duration", "True peak", "Playback level"),
            groups[0].rows.map { row -> row.label },
        )
        assertEquals(
            listOf("Unknown", "0 kbps", "Unknown", "Unknown", "1:24", "−0.4 dBTP", "−0.6 dB"),
            groups[0].rows.map { row -> row.value },
        )
        assertEquals(
            listOf("File size", "Modified"),
            groups[1].rows.map { row -> row.label },
        )
        assertEquals(
            listOf("1.5 KB", "17 Mar 2024, 14:05"),
            groups[1].rows.map { row -> row.value },
        )
        info.close()
        file.delete()
    }

    @Test
    fun aHandleUsedAfterCloseThrowsInsteadOfReadingFreedMemory() {
        loadPlayerLibrary()
        val context = ApplicationProvider.getApplicationContext<android.app.Application>()
        val file = File(context.cacheDir, "file-facts-closed.bin")
        file.writeText("not an audio file")
        val handle = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY).use { open ->
            AudioFileFactsHandle(open.fd, null)
        }
        handle.close()
        val info = TrackFileInfo(facts = handle, sizeBytes = 1536L, modifiedMillis = null)
        assertThrows(Exception::class.java) {
            fileDetailRows(info, measure = null)
        }
        file.delete()
    }
}
