package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.TemplateKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/**
 * Pins how the Auto-play on select setting is stored (D129, D133): on by default, kept across a round trip, and never
 * touched by the session save.
 */
@RunWith(RobolectricTestRunner::class)
class SessionStoreAutoPlayTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from empty session and settings preference files. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** Raw boolean under the setting's key, or null when the key is absent. */
    private fun rawValue(): Boolean? {
        /** Settings preference file as the store opens it. */
        val preferences = context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE)
        return if (preferences.contains(KEY)) preferences.getBoolean(KEY, false) else null
    }

    /** A first run, with no file at all, reads on. */
    @Test
    fun theSettingIsOnByDefault() {
        assertTrue(SessionStore.loadAutoPlayOnSelect(context))
        assertEquals("reading never writes the key", null, rawValue())
    }

    /** A file without the setting reads on and still loads its session values. */
    @Test
    fun aFileWithoutTheSettingReadsOnAndStillLoadsItsSession() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putLong("position_bits", 12.5.toRawBits())
            .putString("playback_mode", "shuffle_all")
            .commit()
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("template_TRACK_ROWS", "\$mi(title)\$")
            .commit()
        assertTrue(SessionStore.loadAutoPlayOnSelect(context))
        /** The session read from the file. */
        val session: Session = SessionStore.load(context)
        assertEquals(null, session.selected)
        assertEquals(12.5, session.positionSecs, 0.0)
        assertEquals(PlaybackMode.SHUFFLE_ALL, session.playbackMode)
        assertEquals(null, rawValue())
    }

    /** A saved off survives a read, a saved on replaces it, and the raw file holds the value. */
    @Test
    fun theSettingRoundTrips() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        assertFalse(SessionStore.loadAutoPlayOnSelect(context))
        assertEquals(false, rawValue())
        SessionStore.saveAutoPlayOnSelect(context, enabled = true)
        assertTrue(SessionStore.loadAutoPlayOnSelect(context))
        assertEquals(true, rawValue())
    }

    /** Saving the playback session, which the controller does often, leaves the setting as it was. */
    @Test
    fun savingTheSessionKeepsTheSetting() {
        val prevSeal = SessionStore.sealBytes
        val prevOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.saveAutoPlayOnSelect(context, enabled = false)
            SessionStore.save(context, playSession(selected = "content://invented/alpha/1", positionSecs = 3.0))
            SessionStore.awaitPendingSaves()
            assertFalse(SessionStore.loadAutoPlayOnSelect(context))
            assertEquals(false, rawValue())
            assertEquals("content://invented/alpha/1", SessionStore.load(context).selected)
        } finally {
            SessionStore.sealBytes = prevSeal
            SessionStore.openBytes = prevOpen
        }
    }

    /** Saving the setting leaves the saved templates and the session values alone. */
    @Test
    fun savingTheSettingKeepsTheTemplatesAndTheSession() {
        val prevSeal = SessionStore.sealBytes
        val prevOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(title)\$")
            SessionStore.save(context, playSession(selected = "content://invented/alpha/2"))
            SessionStore.awaitPendingSaves()
            SessionStore.saveAutoPlayOnSelect(context, enabled = false)
            assertEquals("\$mi(title)\$", SessionStore.loadTemplate(context, TemplateKind.TRACK_ROWS))
            /** The session after the setting was saved. */
            val session: Session = SessionStore.load(context)
            assertEquals("content://invented/alpha/2", session.selected)
        } finally {
            SessionStore.sealBytes = prevSeal
            SessionStore.openBytes = prevOpen
        }
    }

    /** A wrong-typed stored switch costs only that setting and never crashes or resets the session. */
    @Test
    fun aBrokenSwitchValueKeepsTheOtherSettingsAndSession() {
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY, "perhaps")
            .putBoolean("invert_theme", true)
            .commit()
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putLong("position_bits", 12.5.toRawBits())
            .putString("playback_mode", "repeat")
            .commit()
        assertTrue(SessionStore.loadAutoPlayOnSelect(context))
        assertTrue(SessionStore.loadInvertTheme(context))
        val session: Session = SessionStore.load(context)
        assertEquals(12.5, session.positionSecs, 0.0)
        assertEquals(PlaybackMode.REPEAT, session.playbackMode)
    }

    /** The released 0.2.1-alpha.6 reads every setting the new build writes, because its store is the session file. */
    @Test
    fun aNewSaveStaysReadableByTheReleasedStore() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SessionStore.saveAppVolumePercent(context, percent = 40)
        SessionStore.saveInvertTheme(context, enabled = true)
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(title)\$")
        val released: android.content.SharedPreferences =
            context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        assertEquals(false, released.getBoolean(KEY, true))
        assertEquals(40, released.getInt("app_volume_percent", 100))
        assertEquals(true, released.getBoolean("invert_theme", false))
        assertEquals("\$mi(title)\$", released.getString("template_TRACK_ROWS", null))
    }

    /** Names of the preference file and key, spelled out so a rename in the store fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"

        /** Name of the preference file of the settings. */
        const val SETTINGS_PREFS_NAME: String = "settings"

        /** Key of the Auto-play on select setting. */
        const val KEY: String = "auto_play_on_select"
    }
}
