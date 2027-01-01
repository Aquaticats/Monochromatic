// What:     `package dev.monochromatic.musicplayer` places these tests beside the settings mirror in `SessionStore`.
// Why:      The tests drive the store's preference files and the released store's copied settings code directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `android.content.Context` resolves both app-private preference files.
// Why:      `SessionStore` and the copied 0.2.1-alpha.6 code open their files from a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `android.content.ContextWrapper` lets a test hand the store a fresh process identity around one storage.
// Why:      The store reconciles the two files once per application context, so each simulated start needs a new one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextWrapper } from "android/content";
// ```
import android.content.ContextWrapper

// What:     `android.content.SharedPreferences` is the key/value store both preference files use.
// Why:      The tests read raw values and wrap editors to observe write order and simulate a process dying.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SharedPreferences } from "android/content";
// ```
import android.content.SharedPreferences

// What:     `androidx.core.content.edit` opens an editor, runs one lambda, and applies or commits it.
// Why:      The copied 0.2.1-alpha.6 writers use this same form.
//
// In TS you'd write (pseudocode):
// ```ts
// import { edit } from "@androidx/core/content";
// ```
import androidx.core.content.edit

// What:     `androidx.test.core.app.ApplicationProvider` returns the Robolectric application context.
// Why:      Its private storage is the real preference storage the store uses off a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `TemplateKind` names the two stored template keys.
// Why:      One test changes the track-rows template in 0.2.1-alpha.6 and checks it returns on update.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateKind } from "./core/TemplateBridge";
// ```
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `TrackLevelMemoryLimit` is the Automatic or chosen memory-limit setting.
// Why:      The memory test changes the setting to Automatic and back through the released store.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `org.junit.Assert.assertEquals` compares stored and loaded values.
// Why:      Each case names the setting that did not come back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `org.junit.Assert.assertFalse` checks a setting that must be off or a key that must be absent.
// Why:      Switch changes and the Automatic memory limit are negative assertions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `org.junit.Assert.assertTrue` checks a setting that must be on or a key that must be present.
// Why:      Switch changes and the mirror marker are positive assertions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `org.junit.Before` clears both preference files before each case.
// Why:      A value left by an earlier case would hide whether this case's setting survived.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `org.junit.Test` marks each JUnit case.
// Why:      Gradle discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `org.junit.runner.RunWith` attaches the Robolectric runner to the class.
// Why:      `SharedPreferences` exists only through Robolectric on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // test runner annotation
// ```
import org.junit.runner.RunWith

// What:     `org.robolectric.RobolectricTestRunner` fakes Android's framework on the host JVM.
// Why:      The preference files and their disk writes run without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Name of the released 0.2.1-alpha.6 preference file, which holds both session and settings. */
private const val SESSION_PREFS_NAME: String = "session"

/** Name of the settings preference file Android backup copies to a new phone. */
private const val SETTINGS_PREFS_NAME: String = "settings"

/** Preference key marking that the update split the settings out of the session file, written by main. */
private const val KEY_SETTINGS_SPLIT_MIGRATED: String = "settings_split_migrated"

/** Preference key of the Auto-play on select switch. */
private const val KEY_AUTO_PLAY_ON_SELECT: String = "auto_play_on_select"

/** Preference key of the inverted-theme switch. */
private const val KEY_INVERT_THEME: String = "invert_theme"

/** Preference key of the whole-percent app volume. */
private const val KEY_APP_VOLUME_PERCENT: String = "app_volume_percent"

/** Preference key of the chosen track-level memory limit. */
private const val KEY_TRACK_LEVEL_MEMORY_LIMIT: String = "track_level_memory_limit"

/** Prefix of each stored template key. */
private const val KEY_TEMPLATE_PREFIX: String = "template_"

/** Preference key of the playback mode, a session value rather than a setting. */
private const val KEY_PLAYBACK_MODE: String = "playback_mode"

// What:     `ALPHA6_FULL_APP_VOLUME_PERCENT` copies the released store's default and clamp value.
// Why:      The copied 0.2.1-alpha.6 volume reader uses the constant from its `core/AppVolume.kt:30`.
//
// In TS you'd write (pseudocode):
// ```ts
// const ALPHA6_FULL_APP_VOLUME_PERCENT = 100;
// ```
private const val ALPHA6_FULL_APP_VOLUME_PERCENT: Int = 100

// What:     `ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB` copies the released store's smallest chosen size.
// Why:      The copied 0.2.1-alpha.6 memory reader rejects values below the constant from
//           `core/TrackLevelMemoryLimit.kt:22` in the tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB = 1;
// ```
private const val ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB: Int = 1

/** Device memory the tests hand the memory-limit readers, in whole megabytes. */
private const val DEVICE_MEMORY_MB: Int = 2048

/** Initial app volume an update starts from. */
private const val INITIAL_VOLUME: Int = 60

/** App volume changed in 0.2.1-alpha.6, distinct from the initial value. */
private const val CHANGED_VOLUME: Int = 25

/** App volume a restored backup settings file carries. */
private const val RESTORED_VOLUME: Int = 40

/** Initial chosen memory limit an update starts from, in whole megabytes. */
private const val INITIAL_MEMORY_MB: Int = 64

/** Chosen memory limit set after returning to Automatic, in whole megabytes. */
private const val CHANGED_MEMORY_MB: Int = 128

/** Initial track-rows template an update starts from. */
private const val INITIAL_TRACK_ROWS: String = "\$mi(title)\$"

/** Track-rows template changed in 0.2.1-alpha.6. */
private const val CHANGED_TRACK_ROWS: String = "\$mi(title)\$ by \$mi(folder)\$"

/** Playback mode saved in the session file to show session values stay beside the settings. */
private const val SAVED_PLAYBACK_MODE: String = "repeat"

// What:     `OpenedFiles` counts how many times a context opens each preference file.
// Why:      The start test pins that one process opens each of the two files once.
//
// In TS you'd write (pseudocode):
// ```ts
// type OpenedFiles = Map<string, number>;
// ```
private class OpenedFiles {
    /** Number of open calls by preference file name. */
    val counts: MutableMap<String, Int> = mutableMapOf()

    /** Records one open of [name]. */
    fun record(name: String) {
        counts[name] = (counts[name] ?: 0) + 1
    }

    /** Number of opens recorded for [name]. */
    fun countOf(name: String): Int = counts[name] ?: 0
}

// What:     `EditLog` records editor apply and commit calls and can fail settings writes.
// Why:      One test proves the session write lands first;
//           another lets the settings write fail as a dead process would.
//
// In TS you'd write (pseudocode):
// ```ts
// type EditLog = { names: string[]; failSettingsApply: boolean };
// ```
private class EditLog {
    /** Preference file names in the order their edits were applied or committed. */
    val names: MutableList<String> = mutableListOf()

    /** Whether a settings editor apply or commit throws before writing. */
    var failSettingsApply: Boolean = false
}

// What:     `LoggingEditor` wraps a real editor to record or refuse its apply and commit.
// Why:      The wrapper sits between the store and the preference file without changing stored values.
//
// In TS you'd write (pseudocode):
// ```ts
// class LoggingEditor implements SharedPreferences.Editor { apply() { ... } commit() { ... } }
// ```
private class LoggingEditor(
    /** Real editor every other method delegates to. */
    private val delegate: SharedPreferences.Editor,
    /** Preference file name this editor writes. */
    private val name: String,
    /** Shared log of write order and failure setting. */
    private val log: EditLog,
) : SharedPreferences.Editor by delegate {
    /** Records the apply, or throws when the settings write is told to fail first. */
    override fun apply() {
        if (log.failSettingsApply && name == SETTINGS_PREFS_NAME) {
            throw IllegalStateException("invented process death before the settings write")
        }
        log.names += name
        delegate.apply()
    }

    /** Records the commit, or throws when the settings write is told to fail first. */
    override fun commit(): Boolean {
        if (log.failSettingsApply && name == SETTINGS_PREFS_NAME) {
            throw IllegalStateException("invented process death before the settings write")
        }
        log.names += name
        return delegate.commit()
    }
}

// What:     `LoggingPreferences` wraps a real preference file to hand out a `LoggingEditor`.
// Why:      The context returns it so the test sees the store's writes without replacing the storage.
//
// In TS you'd write (pseudocode):
// ```ts
// class LoggingPreferences implements SharedPreferences { edit() { return new LoggingEditor(...); } }
// ```
private class LoggingPreferences(
    /** Real preference file every read and editor delegates to. */
    private val delegate: SharedPreferences,
    /** Preference file name reported to the log. */
    private val name: String,
    /** Shared log of write order and failure setting. */
    private val log: EditLog,
) : SharedPreferences by delegate {
    /** Returns an editor that records or refuses writes to this file. */
    override fun edit(): SharedPreferences.Editor = LoggingEditor(delegate = delegate.edit(), name = name, log = log)
}

// What:     `ProcessContext` gives each simulated process its own application-context identity around one storage.
// Why:      `SessionStore` reconciles the two files once per application context, as a real Android process does.
//
// In TS you'd write (pseudocode):
// ```ts
// class ProcessContext extends ContextWrapper {
//   getApplicationContext() { return this; }
//   getSharedPreferences(name, mode) { /* count and optionally wrap */ }
// }
// ```
private class ProcessContext(
    /** Real Robolectric application context whose storage the process uses. */
    base: Context,
    /** Optional open counter; null when the case does not count opens. */
    private val opened: OpenedFiles? = null,
    /** Optional write log; null when the case does not observe writes. */
    private val log: EditLog? = null,
) : ContextWrapper(base) {
    /** Returns this wrapper so `SessionStore` sees a new application context for each simulated process. */
    override fun getApplicationContext(): Context = this

    /** Counts and optionally wraps one preference file open, then delegates to the real storage. */
    override fun getSharedPreferences(name: String, mode: Int): SharedPreferences {
        opened?.record(name = name)
        /** Real preference file from the shared storage. */
        val delegate: SharedPreferences = super.getSharedPreferences(name, mode)
        /** Write log to wrap around this file, or null when the case observes no writes. */
        val logger: EditLog? = log
        if (logger == null) {
            return delegate
        }
        return LoggingPreferences(delegate = delegate, name = name, log = logger)
    }
}

// What:     `ReleasedStore` copies the settings reading and writing code of release 0.2.1-alpha.6.
// Why:      Going back to that release must be played by its real logic from the tag, not by a guess.
//
// In TS you'd write (pseudocode):
// ```ts
// // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt and its core settings files.
// ```
private object ReleasedStore {
    /** Opens the one preference file 0.2.1-alpha.6 reads and writes, named `session`. */
    private fun sessionPrefs(context: Context): SharedPreferences =
        context.applicationContext.getSharedPreferences(SESSION_PREFS_NAME, Context.MODE_PRIVATE)

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1195.
    /** Reads the inverted-theme switch from the session file, off when absent. */
    fun loadInvertTheme(context: Context): Boolean =
        sessionPrefs(context).getBoolean(KEY_INVERT_THEME, false)

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1198-1200.
    /** Writes the inverted-theme switch into the session file alone. */
    fun saveInvertTheme(context: Context, enabled: Boolean) {
        sessionPrefs(context).edit { putBoolean(KEY_INVERT_THEME, enabled) }
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1211-1212.
    /** Reads the Auto-play on select switch from the session file, on when absent. */
    fun loadAutoPlayOnSelect(context: Context): Boolean =
        sessionPrefs(context).getBoolean(KEY_AUTO_PLAY_ON_SELECT, true)

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1223-1227.
    /** Writes the Auto-play on select switch into the session file alone. */
    fun saveAutoPlayOnSelect(context: Context, enabled: Boolean) {
        sessionPrefs(context).edit { putBoolean(KEY_AUTO_PLAY_ON_SELECT, enabled) }
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1243-1258, log warnings omitted.
    /** Reads the app volume from the session file, full on a missing or unreadable value. */
    fun loadAppVolumePercent(context: Context): Int {
        /** Raw value under the app-volume key, or null when absent. */
        val stored: Any? = sessionPrefs(context).all[KEY_APP_VOLUME_PERCENT]
        if (stored == null) {
            return ALPHA6_FULL_APP_VOLUME_PERCENT
        }
        if (stored !is Int) {
            return ALPHA6_FULL_APP_VOLUME_PERCENT
        }
        if (stored < 0) {
            return ALPHA6_FULL_APP_VOLUME_PERCENT
        }
        return stored.coerceAtMost(ALPHA6_FULL_APP_VOLUME_PERCENT)
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1271-1275.
    /** Writes the app volume into the session file alone, held between zero and full. */
    fun saveAppVolumePercent(context: Context, percent: Int) {
        sessionPrefs(context).edit {
            putInt(KEY_APP_VOLUME_PERCENT, percent.coerceIn(0, ALPHA6_FULL_APP_VOLUME_PERCENT))
        }
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1290-1319 and its core/TrackLevelMemoryLimit.kt.
    /** Reads the memory limit from the session file, Automatic on a missing or unreadable value. */
    fun loadTrackLevelMemoryLimit(context: Context, deviceMemoryMb: Int): TrackLevelMemoryLimit {
        /** Raw value under the memory-limit key, or null when absent. */
        val stored: Any? = sessionPrefs(context).all[KEY_TRACK_LEVEL_MEMORY_LIMIT]
        if (stored == null) {
            return TrackLevelMemoryLimit.Automatic
        }
        if (stored !is Int) {
            return TrackLevelMemoryLimit.Automatic
        }
        if (stored < ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB) {
            return TrackLevelMemoryLimit.Automatic
        }
        /** Largest whole-MB value the device allows. */
        val maxMb: Int = deviceMemoryMb.coerceAtLeast(ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB)
        return TrackLevelMemoryLimit.Chosen(megabytes = stored.coerceIn(ALPHA6_TRACK_LEVEL_MEMORY_MIN_MB, maxMb))
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1335-1341.
    /** Writes the memory limit into the session file alone, removing the key for Automatic. */
    fun saveTrackLevelMemoryLimit(context: Context, limit: TrackLevelMemoryLimit) {
        sessionPrefs(context).edit {
            when (limit) {
                TrackLevelMemoryLimit.Automatic -> remove(KEY_TRACK_LEVEL_MEMORY_LIMIT)
                is TrackLevelMemoryLimit.Chosen -> putInt(KEY_TRACK_LEVEL_MEMORY_LIMIT, limit.megabytes)
            }
        }
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1481-1495 and its templateKey at 1572.
    /** Reads one template from the session file through the same application check. */
    fun loadTemplate(context: Context, kind: TemplateKind): String {
        /** Stored text under the template's key, or null when absent. */
        val stored: String? = sessionPrefs(context).getString(KEY_TEMPLATE_PREFIX + kind.name, null)
        return SessionStore.templateOrDefault(stored = stored, kind = kind)
    }

    // Copied from music-player-v0.2.1-alpha.6 SessionStore.kt:1506-1511 and its templateKey at 1572.
    /** Writes one template into the session file alone. */
    fun saveTemplate(context: Context, kind: TemplateKind, text: String) {
        sessionPrefs(context).edit { putString(KEY_TEMPLATE_PREFIX + kind.name, text) }
    }
}

// What:     `SessionStoreSettingsMirrorTest` pins that settings survive an update, a return to 0.2.1-alpha.6 and
//           another update, a restored backup, a crash between the two writes, and a broken stored value.
// Why:      A listener must keep every setting through each of those paths.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("SessionStore settings mirror", () => { /* cases below */ });
// ```
@RunWith(RobolectricTestRunner::class)
class SessionStoreSettingsMirrorTest {
    /** Robolectric application context whose private storage the simulated processes share. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from empty session and settings files with fresh in-memory caches. */
    @Before
    fun emptyThePreferenceFiles() {
        context.getSharedPreferences(SESSION_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        clearProcessCaches()
    }

    /** A switch changed in 0.2.1-alpha.6 comes back at the next update. */
    @Test
    fun switchesChangedInAlpha6SurviveTheNextUpdate() {
        writeReleasedSettings()
        /** First process after the update. */
        val updated = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(updated))
        assertFalse(SessionStore.loadInvertTheme(updated))
        assertEquals(true, ReleasedStore.loadAutoPlayOnSelect(context))
        assertEquals(false, ReleasedStore.loadInvertTheme(context))

        ReleasedStore.saveAutoPlayOnSelect(context, enabled = false)
        ReleasedStore.saveInvertTheme(context, enabled = true)

        /** Process after the next update. */
        val updatedAgain = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(updatedAgain))
        assertTrue(SessionStore.loadInvertTheme(updatedAgain))
        assertFalse(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))
        assertTrue(settingsPrefs().getBoolean(KEY_INVERT_THEME, false))
    }

    /** The app volume changed in 0.2.1-alpha.6 comes back at the next update. */
    @Test
    fun theVolumeChangedInAlpha6SurvivesTheNextUpdate() {
        writeReleasedSettings()
        /** First process after the update. */
        val updated = freshProcess()
        assertEquals(INITIAL_VOLUME, SessionStore.loadAppVolumePercent(updated))
        assertEquals(INITIAL_VOLUME, ReleasedStore.loadAppVolumePercent(context))

        ReleasedStore.saveAppVolumePercent(context, percent = CHANGED_VOLUME)

        /** Process after the next update. */
        val updatedAgain = freshProcess()
        assertEquals(CHANGED_VOLUME, SessionStore.loadAppVolumePercent(updatedAgain))
        assertEquals(CHANGED_VOLUME, settingsPrefs().getInt(KEY_APP_VOLUME_PERCENT, ALPHA6_FULL_APP_VOLUME_PERCENT))
    }

    /** A template changed in 0.2.1-alpha.6 comes back at the next update. */
    @Test
    fun aTemplateChangedInAlpha6SurvivesTheNextUpdate() {
        writeReleasedSettings()
        /** First process after the update. */
        val updated = freshProcess()
        assertEquals(INITIAL_TRACK_ROWS, SessionStore.loadTemplate(updated, TemplateKind.TRACK_ROWS))
        assertEquals(INITIAL_TRACK_ROWS, ReleasedStore.loadTemplate(context, TemplateKind.TRACK_ROWS))

        ReleasedStore.saveTemplate(context, TemplateKind.TRACK_ROWS, CHANGED_TRACK_ROWS)

        /** Process after the next update. */
        val updatedAgain = freshProcess()
        assertEquals(CHANGED_TRACK_ROWS, SessionStore.loadTemplate(updatedAgain, TemplateKind.TRACK_ROWS))
        assertEquals(
            CHANGED_TRACK_ROWS,
            settingsPrefs().getString(KEY_TEMPLATE_PREFIX + TemplateKind.TRACK_ROWS.name, null),
        )
    }

    /** The memory limit changed to Automatic and back in 0.2.1-alpha.6 survives each next update. */
    @Test
    fun theMemoryLimitChangedInAlpha6ToAutomaticAndBackSurvivesEachUpdate() {
        writeReleasedSettings()
        /** First process after the update. */
        val updated = freshProcess()
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(updated, DEVICE_MEMORY_MB),
        )

        ReleasedStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Automatic)

        /** Process after the update that carries Automatic. */
        val automaticUpdated = freshProcess()
        assertEquals(
            TrackLevelMemoryLimit.Automatic,
            SessionStore.loadTrackLevelMemoryLimit(automaticUpdated, DEVICE_MEMORY_MB),
        )
        assertFalse(settingsPrefs().contains(KEY_TRACK_LEVEL_MEMORY_LIMIT))

        ReleasedStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = CHANGED_MEMORY_MB))

        /** Process after the update that carries the chosen size again. */
        val chosenUpdated = freshProcess()
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = CHANGED_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(chosenUpdated, DEVICE_MEMORY_MB),
        )
        assertEquals(CHANGED_MEMORY_MB, settingsPrefs().getInt(KEY_TRACK_LEVEL_MEMORY_LIMIT, 0))
    }

    /** A setting save applies the session file before the settings file. */
    @Test
    fun aSettingSaveWritesTheSessionFileBeforeTheSettingsFile() {
        /** Process that installs the mirror marker. */
        val firstProcess = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(firstProcess))
        /** Log of the setting write in the next process. */
        val log = EditLog()
        /** Process that saves one setting. */
        val savingProcess = freshProcess(log = log)
        SessionStore.saveAutoPlayOnSelect(savingProcess, enabled = false)
        assertEquals(listOf(SESSION_PREFS_NAME, SETTINGS_PREFS_NAME), log.names)
    }

    /** A save that dies before writing the settings file leaves the session value to be copied back next start. */
    @Test
    fun aSaveThatDiesBeforeWritingSettingsKeepsTheNewValue() {
        /** Process that installs the mirror marker. */
        val firstProcess = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(firstProcess))
        /** Log whose settings write fails like a process dying between the two writes. */
        val log = EditLog().apply { failSettingsApply = true }
        /** Process that dies during the setting save. */
        val dyingProcess = freshProcess(log = log)
        var died: Boolean = false
        try {
            SessionStore.saveAutoPlayOnSelect(dyingProcess, enabled = false)
        } catch (expected: IllegalStateException) {
            died = true
        }
        assertTrue("the settings write failed after the session write", died)
        assertFalse(sessionPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))

        /** Process after the restart. */
        val restarted = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(restarted))
        assertFalse(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))
    }

    /** Either differing file state resolves the same way: the session file wins once the mirror is complete. */
    @Test
    fun theSessionFileWinsWhicheverFileHoldsTheNewerValue() {
        /** Process that installs the mirror marker with Auto-play on in both files. */
        val firstProcess = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(firstProcess))

        // The new value reached the session file and the settings write did not happen.
        sessionPrefs().edit().putBoolean(KEY_AUTO_PLAY_ON_SELECT, false).commit()
        /** Process after a crash in the session-first order. */
        val afterSessionWrite = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(afterSessionWrite))
        assertFalse(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))

        // Reset both to on, then let the newer value reach the settings file alone, as the old order could.
        sessionPrefs().edit().putBoolean(KEY_AUTO_PLAY_ON_SELECT, true).commit()
        settingsPrefs().edit().putBoolean(KEY_AUTO_PLAY_ON_SELECT, true).commit()
        /** Process that sees both files on before the old-order crash. */
        val beforeOldOrderCrash = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(beforeOldOrderCrash))
        settingsPrefs().edit().putBoolean(KEY_AUTO_PLAY_ON_SELECT, false).commit()
        /** Process after a crash in the old settings-first order. */
        val afterSettingsWrite = freshProcess()
        assertTrue(
            "the session file wins once the mirror is complete",
            SessionStore.loadAutoPlayOnSelect(afterSettingsWrite),
        )
        assertTrue(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))
    }

    /** A new phone with restored settings and no session file keeps them and fills the session mirror. */
    @Test
    fun aRestoredBackupWithoutASessionFileKeepsItsSettings() {
        writeRestoredSettings()
        /** First process on the new phone. */
        val newPhone = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(newPhone))
        assertTrue(SessionStore.loadInvertTheme(newPhone))
        assertEquals(RESTORED_VOLUME, SessionStore.loadAppVolumePercent(newPhone))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(newPhone, DEVICE_MEMORY_MB),
        )
        assertEquals(CHANGED_TRACK_ROWS, SessionStore.loadTemplate(newPhone, TemplateKind.TRACK_ROWS))
        assertFalse(ReleasedStore.loadAutoPlayOnSelect(context))
        assertTrue(ReleasedStore.loadInvertTheme(context))
        assertEquals(RESTORED_VOLUME, ReleasedStore.loadAppVolumePercent(context))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            ReleasedStore.loadTrackLevelMemoryLimit(context, DEVICE_MEMORY_MB),
        )
        assertEquals(CHANGED_TRACK_ROWS, ReleasedStore.loadTemplate(context, TemplateKind.TRACK_ROWS))
    }

    /** A build from main with the split and no mirror fills the mirror from settings and takes nothing back. */
    @Test
    fun aBuildFromMainWithTheSplitAndNoMirrorKeepsItsSettingsAndFillsTheMirror() {
        sessionPrefs().edit()
            .putBoolean(KEY_SETTINGS_SPLIT_MIGRATED, true)
            .putString(KEY_PLAYBACK_MODE, SAVED_PLAYBACK_MODE)
            .commit()
        writeRestoredSettings()
        /** First process after updating from that main build. */
        val updated = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(updated))
        assertTrue(SessionStore.loadInvertTheme(updated))
        assertEquals(RESTORED_VOLUME, SessionStore.loadAppVolumePercent(updated))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(updated, DEVICE_MEMORY_MB),
        )
        assertEquals(CHANGED_TRACK_ROWS, SessionStore.loadTemplate(updated, TemplateKind.TRACK_ROWS))
        assertEquals(SAVED_PLAYBACK_MODE, sessionPrefs().getString(KEY_PLAYBACK_MODE, null))
        assertFalse(ReleasedStore.loadAutoPlayOnSelect(context))
        assertTrue(ReleasedStore.loadInvertTheme(context))
        assertEquals(RESTORED_VOLUME, ReleasedStore.loadAppVolumePercent(context))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            ReleasedStore.loadTrackLevelMemoryLimit(context, DEVICE_MEMORY_MB),
        )
        assertEquals(CHANGED_TRACK_ROWS, ReleasedStore.loadTemplate(context, TemplateKind.TRACK_ROWS))
    }

    /** Without the mirror marker, a stale setting in the session file does not win over the settings file. */
    @Test
    fun withoutTheMirrorMarkerSettingsWinOverAStaleSessionSetting() {
        sessionPrefs().edit()
            .putBoolean(KEY_SETTINGS_SPLIT_MIGRATED, true)
            .putBoolean(KEY_AUTO_PLAY_ON_SELECT, false)
            .commit()
        settingsPrefs().edit()
            .putBoolean(KEY_AUTO_PLAY_ON_SELECT, true)
            .commit()
        /** First process that sees the split with no mirror marker. */
        val updated = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(updated))
        assertTrue("settings overwrite the stale session value", ReleasedStore.loadAutoPlayOnSelect(context))
    }

    /** A fresh install keeps settings written by a later return to 0.2.1-alpha.6 at the next update. */
    @Test
    fun aFreshInstallMarksItsEmptyMirrorCompleteSoALaterAlpha6ChangeReturns() {
        /** First process of the fresh install. */
        val fresh = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(fresh))
        assertFalse(SessionStore.loadInvertTheme(fresh))
        assertEquals(ALPHA6_FULL_APP_VOLUME_PERCENT, SessionStore.loadAppVolumePercent(fresh))
        assertEquals(
            TrackLevelMemoryLimit.Automatic,
            SessionStore.loadTrackLevelMemoryLimit(fresh, DEVICE_MEMORY_MB),
        )
        assertTrue("a fresh install writes no setting key to the settings file", settingsPrefs().all.isEmpty())

        ReleasedStore.saveAutoPlayOnSelect(context, enabled = false)

        /** Process after the next update. */
        val updated = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(updated))
        assertFalse(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))
    }

    /** A broken value in the settings file falls back alone and the good session mirror repairs it. */
    @Test
    fun aBrokenSettingsValueFallsBackAloneAndTheSessionValueWins() {
        writeReleasedSettings()
        /** Process that fills both files from the update. */
        val updated = freshProcess()
        SessionStore.saveAutoPlayOnSelect(updated, enabled = false)
        assertFalse(SessionStore.loadAutoPlayOnSelect(updated))
        settingsPrefs().edit()
            .putString(KEY_AUTO_PLAY_ON_SELECT, "perhaps")
            .commit()
        /** Process after the settings value broke. */
        val recovered = freshProcess()
        assertFalse(SessionStore.loadAutoPlayOnSelect(recovered))
        assertFalse(settingsPrefs().getBoolean(KEY_AUTO_PLAY_ON_SELECT, true))
        assertEquals(INITIAL_VOLUME, SessionStore.loadAppVolumePercent(recovered))
    }

    /** A broken value in a restored settings file falls back alone while the other settings are kept. */
    @Test
    fun aBrokenRestoredSettingsValueFallsBackAloneAndIsMirrored() {
        writeRestoredSettings()
        settingsPrefs().edit()
            .putString(KEY_AUTO_PLAY_ON_SELECT, "perhaps")
            .commit()
        /** First process on the phone restored from the broken backup. */
        val newPhone = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(newPhone))
        assertTrue(SessionStore.loadInvertTheme(newPhone))
        assertEquals(RESTORED_VOLUME, SessionStore.loadAppVolumePercent(newPhone))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(newPhone, DEVICE_MEMORY_MB),
        )
        assertEquals("perhaps", sessionPrefs().getString(KEY_AUTO_PLAY_ON_SELECT, null))
    }

    /** A broken value in the session mirror falls back alone and leaves the other settings and session values. */
    @Test
    fun aBrokenSessionValueFallsBackAloneAndTheOtherValuesSurvive() {
        writeReleasedSettings()
        /** Process that fills both files from the update. */
        val updated = freshProcess()
        SessionStore.saveAutoPlayOnSelect(updated, enabled = false)
        assertFalse(SessionStore.loadAutoPlayOnSelect(updated))
        sessionPrefs().edit()
            .putString(KEY_AUTO_PLAY_ON_SELECT, "perhaps")
            .commit()
        /** Process after the session mirror value broke. */
        val afterBreak = freshProcess()
        assertTrue(SessionStore.loadAutoPlayOnSelect(afterBreak))
        assertFalse(SessionStore.loadInvertTheme(afterBreak))
        assertEquals(INITIAL_VOLUME, SessionStore.loadAppVolumePercent(afterBreak))
        assertEquals(
            TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB),
            SessionStore.loadTrackLevelMemoryLimit(afterBreak, DEVICE_MEMORY_MB),
        )
        assertEquals(SAVED_PLAYBACK_MODE, sessionPrefs().getString(KEY_PLAYBACK_MODE, null))
    }

    /** Writes the settings and session values a phone has after using 0.2.1-alpha.6. */
    private fun writeReleasedSettings() {
        ReleasedStore.saveAutoPlayOnSelect(context, enabled = true)
        ReleasedStore.saveInvertTheme(context, enabled = false)
        ReleasedStore.saveAppVolumePercent(context, percent = INITIAL_VOLUME)
        ReleasedStore.saveTrackLevelMemoryLimit(context, TrackLevelMemoryLimit.Chosen(megabytes = INITIAL_MEMORY_MB))
        ReleasedStore.saveTemplate(context, TemplateKind.TRACK_ROWS, INITIAL_TRACK_ROWS)
        sessionPrefs().edit().putString(KEY_PLAYBACK_MODE, SAVED_PLAYBACK_MODE).commit()
    }

    /** Writes the settings file a restored backup brings to a new phone. */
    private fun writeRestoredSettings() {
        settingsPrefs().edit()
            .putBoolean(KEY_AUTO_PLAY_ON_SELECT, false)
            .putBoolean(KEY_INVERT_THEME, true)
            .putInt(KEY_APP_VOLUME_PERCENT, RESTORED_VOLUME)
            .putInt(KEY_TRACK_LEVEL_MEMORY_LIMIT, INITIAL_MEMORY_MB)
            .putString(KEY_TEMPLATE_PREFIX + TemplateKind.TRACK_ROWS.name, CHANGED_TRACK_ROWS)
            .commit()
    }

    /** Drops the store's in-memory process caches so the next simulated process starts cold. */
    private fun clearProcessCaches() {
        /** Field holding the process-wide template text cache. */
        val templateField = SessionStore::class.java.getDeclaredField("templateCache")
        templateField.isAccessible = true
        // Template map stored on SessionStore, cast after reflection erased it to Any.
        @Suppress("UNCHECKED_CAST")
        val templateCache: MutableMap<TemplateKind, String> =
            templateField.get(SessionStore) as MutableMap<TemplateKind, String>
        templateCache.clear()
        /** Field holding the cached music-access request flag. */
        val audioAccessField = SessionStore::class.java.getDeclaredField("audioAccessRequestedCache")
        audioAccessField.isAccessible = true
        audioAccessField.set(SessionStore, null)
    }

    /** Starts a simulated process with cold static caches and optional open counter and write log. */
    private fun freshProcess(opened: OpenedFiles? = null, log: EditLog? = null): ProcessContext {
        clearProcessCaches()
        return ProcessContext(base = context, opened = opened, log = log)
    }

    /** Opens the session preference file from the test's shared storage. */
    private fun sessionPrefs(): SharedPreferences =
        context.getSharedPreferences(SESSION_PREFS_NAME, Context.MODE_PRIVATE)

    /** Opens the settings preference file from the test's shared storage. */
    private fun settingsPrefs(): SharedPreferences =
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE)
}
