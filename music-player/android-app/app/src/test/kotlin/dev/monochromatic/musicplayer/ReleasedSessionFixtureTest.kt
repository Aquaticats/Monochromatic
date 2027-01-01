// Reads a real 0.2.1-alpha.6 session preference file, with invented names, through the current store.

package dev.monochromatic.musicplayer

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.queue.PlaybackMode
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Pins that the released 0.2.1-alpha.6 preference file loads every value with nothing lost. */
@RunWith(RobolectricTestRunner::class)
class ReleasedSessionFixtureTest {
    /** Robolectric application context whose storage receives the fixture file. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    @Test
    fun theReleasedPreferenceFileLoadsEveryValueAndSetting() {
        /** Static template cache field, cleared so this test reads the fixture as a new process does. */
        val templateField = SessionStore::class.java.getDeclaredField("templateCache")
        templateField.isAccessible = true
        @Suppress("UNCHECKED_CAST")
        val templateCache: MutableMap<dev.monochromatic.musicplayer.core.TemplateKind, String> =
            templateField.get(SessionStore) as MutableMap<dev.monochromatic.musicplayer.core.TemplateKind, String>
        templateCache.clear()
        /** Static audio-access flag field, cleared so this test reads the fixture as a new process does. */
        val audioField = SessionStore::class.java.getDeclaredField("audioAccessRequestedCache")
        audioField.isAccessible = true
        audioField.set(SessionStore, null)

        /** Fixture text captured from the 0.2.1-alpha.6 preference shape with invented names. */
        val fixture: String = javaClass.classLoader!!
            .getResourceAsStream("session-preferences-v0.2.1-alpha.6.xml")!!
            .bufferedReader()
            .use { reader -> reader.readText() }
        /** Shared-preferences folder under the test app's data folder. */
        val prefsFolder: File = File(File(context.applicationInfo.dataDir), "shared_prefs")
        prefsFolder.mkdirs()
        File(prefsFolder, "session.xml").writeText(fixture)

        /** Session values the released store wrote, read through the new store. */
        val read: StoredSessionRead = SessionStore.read(context)
        assertTrue("the sealed bytes are kept", read.sealedSelection!!.contentEquals(byteArrayOf(1, 2, 3, 4)))
        assertEquals(12.5, read.session.positionSecs, 0.0)
        assertEquals(PlaybackMode.SHUFFLE_PAGE, read.session.playbackMode)
        assertEquals("invented-library-mark", read.session.placeLibrary)
        assertEquals(1_700_000_000_000_000_000L, read.session.placeWrittenAtNanos)

        assertEquals(false, SessionStore.loadAutoPlayOnSelect(context))
        assertEquals(40, SessionStore.loadAppVolumePercent(context))
        assertEquals(true, SessionStore.loadInvertTheme(context))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 64),
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
        assertEquals(
            "\$mi(title)\$ by \$mi(folder)\$",
            SessionStore.loadTemplate(context, TemplateKind.TRACK_ROWS),
        )
        assertEquals(
            "\$mi(track)\$ of \$mi(total)\$",
            SessionStore.loadTemplate(context, TemplateKind.PLAYING_TRACK),
        )
        assertTrue(SessionStore.loadAudioAccessRequested(context))
    }
}
