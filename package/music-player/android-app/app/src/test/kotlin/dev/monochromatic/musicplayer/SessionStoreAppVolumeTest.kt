package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.TemplateKind
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Pins how the app-volume percentage is stored (D194): 100 by default, whole percent, unreadable as 100. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreAppVolumeTest {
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

    /** A first run, with no file at all, reads 100 and writes nothing. */
    @Test
    fun theSettingIsFullByDefault() {
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
        assertEquals("reading never writes the key", null, rawValue())
    }

    /** A saved value round-trips for zero, forty and full. */
    @Test
    fun theSettingRoundTrips() {
        for (percent in listOf(0, 40, 100)) {
            SessionStore.saveAppVolumePercent(context, percent = percent)
            assertEquals(percent, SessionStore.loadAppVolumePercent(context))
            assertEquals(percent, rawValue())
        }
    }

    /** An unreadable stored value counts as 100%, whether it is text or a negative number. */
    @Test
    fun anUnreadableValueCountsAsFull() {
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString(KEY, "loud")
            .commit()
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putInt(KEY, -5)
            .commit()
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
    }

    /** A kept value over 100 counts as 100. */
    @Test
    fun aKeptValueOverFullCountsAsFull() {
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putInt(KEY, 150)
            .commit()
        assertEquals(100, SessionStore.loadAppVolumePercent(context))
    }

    /** Saving the playback session leaves the app volume as it was. */
    @Test
    fun savingTheSessionKeepsTheSetting() {
        val prevSeal = SessionStore.sealBytes
        val prevOpen = SessionStore.openBytes
        SessionStore.sealBytes = { _, plain -> plain.reversedArray() }
        SessionStore.openBytes = { _, sealed -> sealed.reversedArray() }
        try {
            SessionStore.saveAppVolumePercent(context, percent = 40)
            SessionStore.save(context, playSession(selected = "content://invented/alpha/1", positionSecs = 3.0))
            SessionStore.awaitPendingSaves()
            assertEquals(40, SessionStore.loadAppVolumePercent(context))
        } finally {
            SessionStore.sealBytes = prevSeal
            SessionStore.openBytes = prevOpen
        }
    }

    /** Saving the app volume leaves the templates and the session values alone. */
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
            SessionStore.saveAppVolumePercent(context, percent = 40)
            assertEquals("\$mi(title)\$", SessionStore.loadTemplate(context, TemplateKind.TRACK_ROWS))
            assertEquals("content://invented/alpha/2", SessionStore.load(context).selected)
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

        /** Key of the app-volume percentage. */
        const val KEY: String = "app_volume_percent"
    }
}
