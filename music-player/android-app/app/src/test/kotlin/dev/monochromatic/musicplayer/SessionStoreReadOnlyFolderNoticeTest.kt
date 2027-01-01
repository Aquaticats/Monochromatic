// Host tests of the remembered read-only folder situation in the session preferences.

// What:     `package dev.monochromatic.musicplayer` places these tests beside SessionStore.
// Why:      The memory uses SharedPreferences, so Robolectric reaches the real store functions.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` gives the preference file and mode.
// Why:      Each case clears the same preference file the store uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import androidx.test.core.app.ApplicationProvider` supplies the Robolectric application.
// Why:      Its context reaches the session preference file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import ...ReadOnlyFolderSituation` names the stored situation values.
// Why:      The round trip and clearing cases compare exact stored enum values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation

// What:     `import org.junit.Assert` supplies equality and null assertions.
// Why:      Each case checks the stored value before and after clearing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric runner.
// Why:      SharedPreferences needs the Android framework runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to selecting the jsdom test environment
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` runs the case with Android shadows.
// Why:      Context and SharedPreferences are available on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom-like environment annotation
// ```
import org.robolectric.RobolectricTestRunner

/** Preferences file name the remembered state lives in. */
private const val SESSION_PREFS_NAME: String = "session"

/** First invented folder fingerprint the memory cases use. */
private const val FIRST_FINGERPRINT: String = "first-folder-fingerprint"

/** Second invented folder fingerprint the memory cases use. */
private const val SECOND_FINGERPRINT: String = "second-folder-fingerprint"

/** Pins the clearing of one folder's remembered read-only situation. */
@RunWith(RobolectricTestRunner::class)
class SessionStoreReadOnlyFolderNoticeTest {
    /** Application context whose preference file the cases use. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Clearing one folder forgets its remembered situation and leaves another folder's in place. */
    @Test(timeout = 30_000L)
    fun clearingOneFoldersSituationForgetsItAndKeepsAnother() {
        context.getSharedPreferences(SESSION_PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        SessionStore.saveReadOnlyFolderNoticeSituation(context, FIRST_FINGERPRINT, ReadOnlyFolderSituation.FULL_DRIVE)
        SessionStore.saveReadOnlyFolderNoticeSituation(context, SECOND_FINGERPRINT, ReadOnlyFolderSituation.SHARED_FOLDER)
        assertEquals(
            ReadOnlyFolderSituation.FULL_DRIVE,
            SessionStore.loadReadOnlyFolderNoticeSituation(context, FIRST_FINGERPRINT),
        )
        SessionStore.clearReadOnlyFolderNoticeSituation(context, FIRST_FINGERPRINT)
        assertNull(SessionStore.loadReadOnlyFolderNoticeSituation(context, FIRST_FINGERPRINT))
        assertEquals(
            "clearing one folder leaves the other folder's memory",
            ReadOnlyFolderSituation.SHARED_FOLDER,
            SessionStore.loadReadOnlyFolderNoticeSituation(context, SECOND_FINGERPRINT),
        )
    }
}
