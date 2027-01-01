// What:     `package ...wiring` places this Robolectric Compose test beside the other wiring tests.
// Why:      It composes the app's own `internal` code on a real activity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.Manifest` holds the names of Android's permissions.
// Why:      The test compares what was asked for with the music permission.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Manifest } from "android";
// ```
import android.Manifest

// What:     `import androidx.activity.ComponentActivity` is the plain activity the screen is composed on.
// Why:      The access code needs an activity to ask on.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from "androidx/activity";
// ```
import androidx.activity.ComponentActivity

// What:     `import ...createAndroidComposeRule` makes a test fixture that composes UI on a real activity.
// Why:      Effects run as on a phone, so a prompt opened by composing would be seen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render } from "@testing-library/react";
// ```
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule

// What:     `import ...ApplicationProvider` gives the test the app's context.
// Why:      The saved question flag is written through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getContext } from "test";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import android.content.Context` is the type of that context.
// Why:      The setup helper names it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import dev.monochromatic.musicplayer.AudioAccess` is what the screen knows about music access.
// Why:      The test presses its action.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { AudioAccess } from "../FirstRunAccess";
// ```
import dev.monochromatic.musicplayer.AudioAccess

// What:     `import dev.monochromatic.musicplayer.SessionStore` is the app's saved state.
// Why:      The test sets up a phone that was asked before, and one that was not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SessionStore } from "../SessionStore";
// ```
import dev.monochromatic.musicplayer.SessionStore

// What:     `import dev.monochromatic.musicplayer.core.AllowAccessAction` is what the button performs.
// Why:      The test performs the one that asks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AllowAccessAction } from "../core/FirstRunDecision";
// ```
import dev.monochromatic.musicplayer.core.AllowAccessAction

// What:     `import dev.monochromatic.musicplayer.rememberAudioAccess` is the code under test.
// Why:      It is what the player's screen uses for music access.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useAudioAccess } from "../FirstRunAccess";
// ```
import dev.monochromatic.musicplayer.rememberAudioAccess

// What:     `import org.junit.Assert.assertArrayEquals` compares two arrays element by element.
// Why:      The permissions asked for arrive as an array.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertArrayEquals

// What:     `import org.junit.Assert.assertNull` checks for no value.
// Why:      "Nothing was asked" is the absence of a recorded request.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertNull

// What:     `import org.junit.Rule` marks a fixture that runs around each test.
// Why:      The compose fixture is one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "test";
// ```
import org.junit.Rule

// What:     `import org.junit.Test` marks a test method.
// Why:      JUnit runs the marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` chooses who runs the class.
// Why:      Robolectric must run it to provide Android on the computer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { environment } from "test";
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is that runner.
// Why:      It stands in for Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import "jsdom";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.Shadows.shadowOf` reaches what Robolectric recorded about an Android object.
// Why:      It records the permission requests an activity made.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spyOf } from "test";
// ```
import org.robolectric.Shadows.shadowOf

// What:     `@RunWith(...)` above `class AudioAccessWiringTest` runs the class under Robolectric.
// Why:      D151: the prompt opens on a press and never by itself.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("audio access", () => { ... });
// ```
/** Verifies that composing the access code asks for nothing, and that the button's action asks. */
@RunWith(RobolectricTestRunner::class)
class AudioAccessWiringTest {
    // What:     `@get:Rule val composeTestRule` creates the compose fixture; `get:` puts the mark on the getter.
    // Why:      JUnit finds rules through getters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const screen = setupRender();
    // ```
    /** Composes on a plain activity. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    // What:     `private fun shownWith(askedBefore: Boolean): () -> AudioAccess` composes the access code over a saved
    //           flag and returns a function that reads its latest value. `lateinit var` is a variable assigned
    //           later.
    // Why:      Both tests start this way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function shownWith(askedBefore: boolean): () => AudioAccess { ... }
    // ```
    /** Composes the access code after saving [askedBefore], and returns a reader of it. */
    private fun shownWith(askedBefore: Boolean): () -> AudioAccess {
        SessionStore.saveAudioAccessRequested(
            ApplicationProvider.getApplicationContext<Context>(),
            requested = askedBefore,
        )
        lateinit var latest: AudioAccess
        composeTestRule.setContent { latest = rememberAudioAccess() }
        composeTestRule.waitForIdle()
        return { latest }
    }

    // What:     `@Test fun nothingIsAskedUntilTheButtonAsks()` composes a first start and then presses.
    // Why:      The app asked by itself at the first start until D151.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("only on press", () => { const a = shownWith(false); expect(asked()).toBeUndefined(); a.allowAccess(); });
    // ```
    /** Confirms a first start asks nothing, and the button's action asks for the music of the device. */
    @Test
    fun nothingIsAskedUntilTheButtonAsks() {
        val access: () -> AudioAccess = shownWith(askedBefore = false)
        assertNull(shadowOf(composeTestRule.activity).lastRequestedPermission)
        composeTestRule.runOnUiThread { access().allowAccess(AllowAccessAction.RequestPermission) }
        composeTestRule.waitForIdle()
        assertArrayEquals(
            arrayOf(Manifest.permission.READ_MEDIA_AUDIO),
            shadowOf(composeTestRule.activity).lastRequestedPermission.requestedPermissions,
        )
    }

    // What:     `@Test fun aRefusalIsNotFollowedByAQuestion()` composes a start after one refusal.
    // Why:      The app asked again at the next start until D151. Android still shows the prompt then, which the
    //           shadow's rationale answer stands for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("after a refusal", () => { shownWith(true); expect(asked()).toBeUndefined(); });
    // ```
    /** Confirms a start after a refusal asks nothing although Android would still show its prompt. */
    @Test
    fun aRefusalIsNotFollowedByAQuestion() {
        shadowOf(composeTestRule.activity.packageManager)
            .setShouldShowRequestPermissionRationale(Manifest.permission.READ_MEDIA_AUDIO, true)
        shownWith(askedBefore = true)
        assertNull(shadowOf(composeTestRule.activity).lastRequestedPermission)
    }
}
