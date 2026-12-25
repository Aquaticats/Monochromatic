package dev.monochromatic.musicplayer

// What:     `android.content.Context` is the handle SessionStore reads its preference file through.
// Why:      The test seeds and inspects the app's own preference file directly.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `ApplicationProvider.getApplicationContext()` builds the Robolectric application context.
// Why:      Robolectric supplies Android's private preference storage on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "@androidx/test/core";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `PlaybackMode` is the four-state playback setting saved beside the other session values.
// Why:      The next save is triggered through a setting change that is still part of the session.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.core.PlaybackMode

// What:     `assertEquals`, `assertFalse` and `assertTrue` are JUnit's value and boolean assertions.
// Why:      The case checks the stored value, the engine gain and the saved keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { deepStrictEqual, strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue

// What:     `Before` clears the preference file before each case.
// Why:      A volume key left by an earlier case must not leak into this one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "node:test";
// ```
import org.junit.Before

// What:     `Test` marks one executable case for JUnit.
// Why:      The runner discovers the method by this annotation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `RunWith(RobolectricTestRunner::class)` runs the case with Android framework classes.
// Why:      SessionStore opens Android SharedPreferences, which Robolectric supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// // test runner configuration
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `private const val SAVED_VOLUME: Float` is the old value written before D43 removed the control.
// Why:      A value below one used to keep the music quiet with no way to raise it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_VOLUME = 0.3;
// ```
private const val SAVED_VOLUME: Float = 0.3f

// What:     `private const val SAVED_URI: String` is the invented track address in the old session.
// Why:      The save must keep a real selection while dropping only the removed volume key.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_URI = "content://invented/old/one";
// ```
private const val SAVED_URI: String = "content://invented/old/one"

/** Verifies a saved session holding the removed volume plays at full gain and drops the old key on its next save. */
@RunWith(RobolectricTestRunner::class)
class OldVolumeSessionTest {
    // What:     `private val context: Context` is the Robolectric application context.
    // Why:      Both the seeded store and the reading store use this app's preference file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = getApplicationContext();
    // ```
    private val context: Context = ApplicationProvider.getApplicationContext()

    // What:     `private val preferences: android.content.SharedPreferences` is the session preference file.
    // Why:      The test writes the old key and later checks that the next save removed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preferences = context.getSharedPreferences("session", MODE_PRIVATE);
    // ```
    private val preferences get() = context.getSharedPreferences("session", Context.MODE_PRIVATE)

    /** Starts every case from an empty preference file. */
    @Before
    fun emptyThePreferenceFile() {
        preferences.edit().clear().commit()
    }

    /** A session file holding `volume = 0.3` is read, plays at full engine gain, and loses the key on its next save. */
    @Test
    fun anOldVolumeIsIgnoredByPlaybackAndDroppedByTheNextSave() {
        // What:     The chained `edit().put...().commit()` writes every old session field in one batch.
        // Why:      This is the file shape a pre-D43 build left behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // preferences.edit()
        //   .putString("selected", SAVED_URI)
        //   .putFloat("volume", SAVED_VOLUME)
        //   .putString("playback_mode", PlaybackMode.SHUFFLE_ALL.storedName)
        //   .commit();
        // ```
        preferences.edit()
            .putString("selected", SAVED_URI)
            .putLong("position_bits", 7.25.toRawBits())
            .putFloat("volume", SAVED_VOLUME)
            .putString("playback_mode", PlaybackMode.SHUFFLE_ALL.storedName)
            .commit()
        // What:     `val engine = FakeAudioEngine()` builds the test double whose `lastVolume` starts at one.
        // Why:      The controller's restore must leave it at that full gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const engine = new FakeAudioEngine();
        // ```
        val engine = FakeAudioEngine()
        // What:     `val controller = PlayerController(engine)` builds the controller over the fake engine.
        // Why:      The test drives the real settings-restore and capture paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controller = new PlayerController(engine);
        // ```
        val controller = PlayerController(engine)
        // What:     `val read = SessionStore.read(context)` reads the stored plain session values.
        // Why:      The old value must be read as if it were not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = SessionStore.read(context);
        // ```
        val read = SessionStore.read(context)
        assertEquals("the old value is in the file", SAVED_VOLUME, preferences.getFloat("volume", 1.0f), 0.0f)
        // What:     `controller.applySettings(read.session)` applies the restored session before playback.
        // Why:      This used to call `engine.setVolume(session.volume)` and make the music quieter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // controller.applySettings(read.session);
        // ```
        controller.applySettings(read.session)
        assertEquals("the engine keeps full gain", 1.0f, engine.lastVolume, 0.0f)
        // What:     `controller.setPlaybackMode(PlaybackMode.REPEAT)` changes a setting the session still keeps.
        // Why:      The controller's next save then writes the captured session as the service does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // controller.setPlaybackMode(PlaybackMode.REPEAT);
        // ```
        controller.setPlaybackMode(PlaybackMode.REPEAT)
        // What:     `SessionStore.save(context, controller.currentSession())` makes the next session save.
        // Why:      The save must drop the removed volume key from the stored file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // SessionStore.save(context, controller.currentSession());
        // ```
        SessionStore.save(context, controller.currentSession())
        assertTrue("the save finished", SessionStore.awaitPendingSaves(limitMs = 5_000L))
        assertFalse("the next save drops the old volume key", preferences.contains("volume"))
    }
}
