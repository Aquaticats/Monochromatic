// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`.
// Why:      The store is the object whose start must open the two preference files once.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `android.content.Context` resolves both app-private preference files.
// Why:      The counting context is handed to the store in place of the application.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `android.content.ContextWrapper` delegates storage while overriding the application context identity.
// Why:      One simulated start gets its own application context so `SessionStore` reconciles once for it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextWrapper } from "android/content";
// ```
import android.content.ContextWrapper

// What:     `android.content.SharedPreferences` is the type returned by the counting open.
// Why:      The wrapper delegates every read to the real preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SharedPreferences } from "android/content";
// ```
import android.content.SharedPreferences

// What:     `androidx.test.core.app.ApplicationProvider` returns the Robolectric application context.
// Why:      Its private storage holds the two preference files the start reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `TemplateKind` names the templates the warm-up reads.
// Why:      The start warm-up reads both templates through the settings file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TemplateKind } from "./core/TemplateBridge";
// ```
import dev.monochromatic.musicplayer.core.TemplateKind

// What:     `org.junit.Assert.assertEquals` compares the recorded open count with one.
// Why:      The assertion names the preference file opened more than once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `org.junit.Before` empties both preference files before each case.
// Why:      A leftover value would make the warm-up read a different stored setting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `org.junit.Test` marks the JUnit case.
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
// Why:      The preference files open without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Name of the preference file holding the playback session and the settings mirror. */
private const val SESSION_PREFS_NAME: String = "session"

/** Name of the preference file holding the settings Android backup copies. */
private const val SETTINGS_PREFS_NAME: String = "settings"

/** Device memory handed to the memory-limit read, in whole megabytes. */
private const val DEVICE_MEMORY_MB: Int = 2048

// What:     `CountingProcessContext` counts every preference file open for one simulated process.
// Why:      A start must read the session and settings files once each, not once per setting read.
//
// In TS you'd write (pseudocode):
// ```ts
// class CountingProcessContext extends ContextWrapper {
//   getApplicationContext() { return this; }
//   getSharedPreferences(name, mode) { counts[name]++; return super.getSharedPreferences(name, mode); }
// }
// ```
private class CountingProcessContext(
    /** Real Robolectric application context whose storage the start uses. */
    base: Context,
) : ContextWrapper(base) {
    /** Number of open calls recorded for each preference file name. */
    val opens: MutableMap<String, Int> = mutableMapOf()

    /** Returns this wrapper so the store reconciles once for this simulated start. */
    override fun getApplicationContext(): Context = this

    /** Records one open of [name] and delegates to the real preference file. */
    override fun getSharedPreferences(name: String, mode: Int): SharedPreferences {
        opens[name] = (opens[name] ?: 0) + 1
        return super.getSharedPreferences(name, mode)
    }
}

// What:     `SessionStoreSettingsMirrorStartTest` pins that one process start opens the two preference files once each.
// Why:      Repeated opens would put extra work on the start path and repeat the mirror check on every read.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("SessionStore settings files at start", () => { /* cases below */ });
// ```
@RunWith(RobolectricTestRunner::class)
class SessionStoreSettingsMirrorStartTest {
    /** Robolectric application context whose storage the simulated start uses. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from empty session and settings preference files. */
    @Before
    fun emptyThePreferenceFiles() {
        context.getSharedPreferences(SESSION_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        context.getSharedPreferences(SETTINGS_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        /** Field holding the process-wide template text cache. */
        val templateField = SessionStore::class.java.getDeclaredField("templateCache")
        templateField.isAccessible = true
        // Template map stored on SessionStore, cast after reflection erased it to Any.
        @Suppress("UNCHECKED_CAST")
        val templateCache: MutableMap<TemplateKind, String> =
            templateField.get(SessionStore) as MutableMap<TemplateKind, String>
        templateCache.clear()
    }

    /** A start and all the settings reads it feeds open each of the two preference files once. */
    @Test
    fun aStartAndItsSettingsReadsOpenEachPreferenceFileOnce() {
        /** Simulated process whose preference file opens are counted. */
        val process = CountingProcessContext(base = context)
        SessionStore.startReading(process)
        SessionStore.warmUp(process)
        SessionStore.loadAutoPlayOnSelect(process)
        SessionStore.loadInvertTheme(process)
        SessionStore.loadAppVolumePercent(process)
        SessionStore.loadTrackLevelMemoryLimit(process, DEVICE_MEMORY_MB)
        SessionStore.loadTemplate(process, TemplateKind.TRACK_ROWS)
        SessionStore.loadTemplate(process, TemplateKind.PLAYING_TRACK)
        SessionStore.read(process)
        SessionStore.load(process)
        SessionStore.saveAutoPlayOnSelect(process, enabled = false)
        assertEquals("session file opens at one start", 1, process.opens[SESSION_PREFS_NAME])
        assertEquals("settings file opens at one start", 1, process.opens[SETTINGS_PREFS_NAME])
    }
}
