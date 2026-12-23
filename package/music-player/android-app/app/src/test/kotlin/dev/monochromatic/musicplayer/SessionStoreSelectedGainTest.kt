// The saved session keeps the selected track's known gain sealed with the track's address, opens an older store
// without one, and saves none for an unmeasured track that played at the ceiling.

// What:     `package dev.monochromatic.musicplayer` places this test beside `SessionStore`, which it drives.
// Why:      the store opens an Android preference file, so the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` brings the context type the store takes.
// Why:      `SessionStore` resolves its preference file from a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.util.Base64` decodes the stored sealed text the older-store case writes by hand.
// Why:      the older store holds Base64 text, as Android's preference file does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Base64 } from "android/util";
// ```
import android.util.Base64

// What:     `import androidx.test.core.app.ApplicationProvider` hands out the test application context.
// Why:      Robolectric's application is the store's real context, so the preference file is the real one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure session value.
// Why:      the cases save one and read it back.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      the saved gain and its absence are compared by value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` brings the boolean false assertion.
// Why:      the cases check no plaintext preference value carries the track or gain.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertNull` brings the null assertion.
// Why:      an older store and an unmeasured track must read a null gain.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertNull

// What:     `import org.junit.Before` marks the method that runs before each case.
// Why:      every case starts from an empty preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Before

// What:     `import org.junit.Test` marks the methods JUnit runs.
// Why:      the Gradle unit-test task discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches a runner to the class.
// Why:      the store reads `SharedPreferences`, which only Robolectric provides off a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // (a test harness decorator)
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` brings the runner that fakes the Android framework.
// Why:      without it the preference file cannot be opened on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Selected track URI the invented sealed selection names. */
private const val SELECTED_URI: String = "content://invented/beta/3"

/** Display path the invented sealed selection carries beside its URI. */
private const val SELECTED_DISPLAY: String = "Beta/Three.mp3"

/** Gain the invented selected track is known to have. */
private const val SELECTED_GAIN: Float = 0.625f

/** Bytes a stand-in sealing hook returns, holding no plaintext of the track or gain. */
private val SEALED_PLACEHOLDER: ByteArray = byteArrayOf(7, 7, 7)

/** Verifies the selected track's gain survives a save sealed with its address and older stores still open. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreSelectedGainTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Starts every case from an empty preference file. */
    @Before
    fun emptyThePreferenceFile() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
    }

    /** The saved gain round-trips inside the sealed selection, with nothing of the track in plaintext. */
    @Test
    fun theSavedGainRoundTripsSealedWithTheAddress() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        /** Plaintext bytes the seal hook received, or null before the save. */
        var sealedPlaintext: ByteArray? = null
        SessionStore.sealBytes = { _, plain ->
            sealedPlaintext = plain.copyOf()
            SEALED_PLACEHOLDER
        }
        SessionStore.openBytes = { _, _ -> sealedPlaintext }
        try {
            SessionStore.save(
                context,
                Session(
                    selected = SELECTED_URI,
                    selectedDisplay = SELECTED_DISPLAY,
                    selectedGain = SELECTED_GAIN,
                ),
            )
            SessionStore.awaitPendingSaves()
            /** Plaintext the sealing hook received for the selected track. */
            val plain: String = String(sealedPlaintext ?: ByteArray(0), Charsets.UTF_8)
            assertEquals(
                "$SELECTED_URI\n$SELECTED_DISPLAY\ngain=${SELECTED_GAIN.toRawBits()}",
                plain,
            )
            /** Every stored preference value. */
            val storedValues: Collection<Any?> =
                context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).all.values
            for (value in storedValues) {
                if (value !is String) {
                    continue
                }
                assertFalse("no plaintext track address is stored", value.contains(SELECTED_URI))
                assertFalse("no plaintext track name is stored", value.contains(SELECTED_DISPLAY))
                assertFalse("no plaintext gain is stored", value.contains(SELECTED_GAIN.toRawBits().toString()))
            }
            /** Session read back through the opening hook. */
            val loaded: Session = SessionStore.load(context)
            assertEquals(SELECTED_URI, loaded.selected)
            assertEquals(SELECTED_DISPLAY, loaded.selectedDisplay)
            assertEquals(SELECTED_GAIN.toRawBits(), loaded.selectedGain?.toRawBits())
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
    }

    /** A display path with line breaks of its own comes back whole, with its gain and without one. */
    @Test
    fun aNameWithLineBreaksComesBackWholeWithItsGain() {
        /** Display path of a file whose name holds two line breaks. */
        val display = "Folder/first\nsecond\nthird.flac"
        for (gain in listOf(SELECTED_GAIN, null)) {
            /** Plaintext the store seals for the track. */
            val payload: String = SessionStore.selectionPayload(
                selected = SELECTED_URI,
                selectedDisplay = display,
                selectedGain = gain,
            )
            /** Selection read back from that plaintext. */
            val opened = SessionStore.parseSelection(payload.toByteArray(Charsets.UTF_8))
            assertEquals(SELECTED_URI, opened.selected)
            assertEquals(display, opened.selectedDisplay)
            assertEquals(gain?.toRawBits(), opened.selectedGain?.toRawBits())
        }
    }

    /** A store whose sealed selection has the older two-line payload opens with no saved gain. */
    @Test
    fun anOlderStoreWithoutAGainStillOpens() {
        /** Plaintext the older version sealed: URI and display path, two lines and no gain. */
        val olderPlaintext: ByteArray = "$SELECTED_URI\n$SELECTED_DISPLAY".toByteArray(Charsets.UTF_8)
        /** Sealed text the older version stored for [olderPlaintext]. */
        val olderSealed: String = Base64.encodeToString(olderPlaintext, Base64.NO_WRAP)
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("selected_sealed", olderSealed)
            .commit()
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        SessionStore.openBytes = { _, sealed -> sealed }
        try {
            /** Session read from the older store. */
            val loaded: Session = SessionStore.load(context)
            assertEquals(SELECTED_URI, loaded.selected)
            assertEquals(SELECTED_DISPLAY, loaded.selectedDisplay)
            assertNull("an older store carries no saved gain", loaded.selectedGain)
        } finally {
            SessionStore.openBytes = previousOpen
        }
    }

    /** A track that started at the ceiling because it was unmeasured saves no gain line and opens without one. */
    @Test
    fun anUnmeasuredTrackSavesNoGain() {
        /** Sealing hook before the case swapped it. */
        val previousSeal = SessionStore.sealBytes
        /** Opening hook before the case swapped it. */
        val previousOpen = SessionStore.openBytes
        /** Plaintext bytes the seal hook received, or null before the save. */
        var sealedPlaintext: ByteArray? = null
        SessionStore.sealBytes = { _, plain ->
            sealedPlaintext = plain.copyOf()
            SEALED_PLACEHOLDER
        }
        SessionStore.openBytes = { _, _ -> sealedPlaintext }
        try {
            SessionStore.save(
                context,
                Session(
                    selected = SELECTED_URI,
                    selectedDisplay = SELECTED_DISPLAY,
                    selectedGain = null,
                ),
            )
            SessionStore.awaitPendingSaves()
            /** Plaintext the sealing hook received for the unmeasured track. */
            val plain: String = String(sealedPlaintext ?: ByteArray(0), Charsets.UTF_8)
            assertEquals("$SELECTED_URI\n$SELECTED_DISPLAY", plain)
            /** Session read back through the opening hook. */
            val loaded: Session = SessionStore.load(context)
            assertEquals(SELECTED_URI, loaded.selected)
            assertNull("an unmeasured track saves no gain", loaded.selectedGain)
        } finally {
            SessionStore.sealBytes = previousSeal
            SessionStore.openBytes = previousOpen
        }
    }

    /** Names of the preference file and keys, spelled out so a rename in the store fails here. */
    private companion object {
        /** Name of the preference file of the session. */
        const val PREFS_NAME: String = "session"
    }
}
