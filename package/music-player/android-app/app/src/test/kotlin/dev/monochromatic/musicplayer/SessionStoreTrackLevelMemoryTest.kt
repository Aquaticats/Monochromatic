// Host tests of how the Memory for track levels setting is stored in the settings preferences (D144): absent or
// unreadable means Automatic, a chosen size round-trips, a reset removes the key, and unrelated saves keep it.

package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Pins the storage of the memory limit in the settings preference file. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreTrackLevelMemoryTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from empty session and settings preference files. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** Raw value under the setting's key, or null when the key is absent. */
    private fun rawValue(): Any? {
        /** Settings preference file as the store opens it. */
        val preferences = context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE)
        return if (preferences.contains(KEY)) preferences.all[KEY] else null
    }

    /** A first run, with no key at all, reads Automatic and writes nothing. */
    @Test
    fun aMissingValueReadsAutomatic() {
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
        assertEquals("reading never writes the key", null, rawValue())
    }

    /** A wrong-typed or non-positive stored value is unreadable and reads Automatic. */
    @Test
    fun anUnreadableStoredValueReadsAutomatic() {
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY, "not a number")
            .commit()
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putBoolean(KEY, true)
            .commit()
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putInt(KEY, 0)
            .commit()
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putInt(KEY, -8)
            .commit()
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
    }

    /** A saved chosen size round-trips as an integer under its key, and a reset removes the key. */
    @Test
    fun theChosenSizeRoundTripsAndResetRemovesTheKey() {
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 64))
        assertEquals(64, rawValue())
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 64),
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 2048))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 2048),
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
        SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Automatic)
        assertEquals("reset removes the stored key", null, rawValue())
        assertEquals(TrackLevelMemoryLimit.Automatic, SessionStore.loadTrackLevelMemoryLimit(context, 2048))
    }

    /** A readable size above this device's memory is clamped to the device's own memory. */
    @Test
    fun aStoredSizeAboveTheDeviceMemoryIsClampedToTheDevice() {
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putInt(KEY, 8192)
            .commit()
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = 2048),
            SessionStore.loadTrackLevelMemoryLimit(context, 2048),
        )
    }

    /** Saving the playback session or another setting leaves the memory limit as it was. */
    @Test
    fun otherSavesKeepTheMemoryLimit() {
        /** Saved sealing hook restored after the case. */
        val prevSeal = SessionStore.sealBytes
        /** Saved opening hook restored after the case. */
        val prevOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = 32))
            SessionStore.saveAutoPlayOnSelect(context, enabled = false)
            SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(title)\$")
            SessionStore.save(context, dev.monochromatic.musicplayer.core.playSession(selected = "content://invented/a/1"))
            SessionStore.awaitPendingSaves()
            assertEquals(
                TrackLevelMemoryLimit.Chosen(megabytes = 32),
                SessionStore.loadTrackLevelMemoryLimit(context, 2048),
            )
            assertEquals(false, SessionStore.loadAutoPlayOnSelect(context))
            assertEquals("\$mi(title)\$", SessionStore.loadTemplate(context, TemplateKind.TRACK_ROWS))
            assertEquals(
                "content://invented/a/1",
                SessionStore.load(context).selected,
            )
        } finally {
            SessionStore.sealBytes = prevSeal
            SessionStore.openBytes = prevOpen
        }
    }

    /** Names of the preference file and key, spelled out so a rename in the store fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"

        /** Name of the preference file of the settings. */
        const val SETTINGS_PREFS_NAME: String = "settings"

        /** Key of the memory limit setting. */
        const val KEY: String = "track_level_memory_limit"
    }
}
