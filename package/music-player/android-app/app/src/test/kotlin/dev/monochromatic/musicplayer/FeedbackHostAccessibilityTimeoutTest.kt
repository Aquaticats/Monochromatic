// What:     `package dev.monochromatic.musicplayer` places this test beside the platform call it checks.
// Why:      `accessibilityRecommendedTimeoutMs` is internal to this package, and the platform service it reads comes
//           from the app context the host itself uses, so no stand-in separates the test from the real call.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` names the context type the platform service is asked through.
// Why:      `getSystemService` hangs off a context, and the test needs the same context the activity holds.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.os.Build` brings the release constants the seeded device level is derived from.
// Why:      The case that pins the API 29 guard derives its level from `Build.VERSION_CODES.Q` rather than typing 28.
//
// In TS you'd write (pseudocode):
// ```ts
// import { VERSION_CODES } from "android/os/Build";
// ```
import android.os.Build

// What:     `import android.view.accessibility.AccessibilityManager` names the platform service whose recommended
//           timeout the pill follows.
// Why:      The cases hand the real service, drawn from the app context, to the function the app calls on a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AccessibilityManager } from "android/view/accessibility";
// ```
import android.view.accessibility.AccessibilityManager

// What:     `import androidx.test.core.app.ApplicationProvider` hands out the Robolectric app context.
// Why:      The service must come from an app context, which is what the activity asks for its own service.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.core.FEEDBACK_UNDO_DURATION_MS` is the pill's own visible time.
// Why:      Each case passes the production default as the original time instead of repeating its number here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FEEDBACK_UNDO_DURATION_MS } from "./core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FEEDBACK_UNDO_DURATION_MS

// What:     `import org.junit.After` marks the method that runs after each case.
// Why:      The case that pins the API 29 guard moves the device's release level, and every other case needs it back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from "test";
// ```
import org.junit.After

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      Every case compares one visible time by value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Test` marks the methods JUnit runs.
// Why:      The Gradle unit-test task discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { it } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` names the runner this class runs under.
// Why:      The platform service exists only under Robolectric's Android framework jar.
//
// In TS you'd write (pseudocode):
// ```ts
// // The test runner is configured by the annotation below.
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is the runner that loads the Android framework.
// Why:      `AccessibilityManager` is a platform class, so the cases need the framework jar Robolectric supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.Shadows.shadowOf` reaches the shadow that sets the platform's two timeouts.
// Why:      Robolectric's shadow is how a test stands in for the user's `Time to take action` setting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shadowOf } from "robolectric/shadows";
// ```
import org.robolectric.Shadows.shadowOf

// What:     `import org.robolectric.util.ReflectionHelpers` writes a static field of an Android class.
// Why:      `Build.VERSION.SDK_INT` is the field the guard reads, and it is the only way one test run reaches a release
//           level the loaded framework jar does not have.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReflectionHelpers } from "robolectric/util";
// ```
import org.robolectric.util.ReflectionHelpers

// What:     `private const val TEN_SECONDS_MS: Int = 10_000` is one value the platform setting offers.
// Why:      It is the non-interactive answer below, so a message with no control reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEN_SECONDS_MS = 10000;
// ```
/** Non-interactive timeout in milliseconds, one of the values Android's `Time to take action` setting offers. */
private const val TEN_SECONDS_MS: Int = 10_000

// What:     `private const val THIRTY_SECONDS_MS: Int = 30_000` is another value the same setting offers.
// Why:      It is the interactive answer below, so a message carrying a control reads it and a notice does not.
//
// In TS you'd write (pseudocode):
// ```ts
// const THIRTY_SECONDS_MS = 30000;
// ```
/** Interactive timeout in milliseconds, another value Android's `Time to take action` setting offers. */
private const val THIRTY_SECONDS_MS: Int = 30_000

// What:     `private val API_BEFORE_THE_PLATFORM_CALL: Int = Build.VERSION_CODES.Q - 1` is the newest release without
//           `getRecommendedTimeoutMillis`.
// Why:      The guard's boundary is derived from the release that introduced the call, so a change to the boundary
//           fails the case rather than needing the number 28 typed twice.
//
// In TS you'd write (pseudocode):
// ```ts
// const API_BEFORE_THE_PLATFORM_CALL = 28;
// ```
private val API_BEFORE_THE_PLATFORM_CALL: Int = Build.VERSION_CODES.Q - 1

// What:     `class FeedbackHostAccessibilityTimeoutTest` checks the platform call `accessibilityRecommendedTimeoutMs`
//           makes and what its answer becomes.
// Why:      This is the whole Android platform contract of the pill's visible time: the null service, the API 29 guard,
//           the three content flags and the indefinite answer, and no other test reaches it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("accessibilityRecommendedTimeoutMs", () => { ... });
// ```
/** Verifies the platform timeout call of the pill against the framework's own `AccessibilityManager`. */
@RunWith(RobolectricTestRunner::class)
class FeedbackHostAccessibilityTimeoutTest {
    // What:     `private val deviceSdkInt: Int` is the release level the loaded framework jar reports.
    // Why:      The API 29 case moves the level and this field puts it back, so no other case inherits the move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deviceSdkInt = Build.VERSION.SDK_INT;
    // ```
    /** Release level of the loaded framework jar, restored after each case. */
    private val deviceSdkInt: Int = Build.VERSION.SDK_INT

    // What:     `private val context: Context` is the app context Robolectric builds for this class.
    // Why:      The service must be the app's own, as the activity's `getSystemService` call gets it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = ApplicationProvider.getApplicationContext();
    // ```
    /** App context of the Robolectric application. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    // What:     `private val manager: AccessibilityManager` is the context's real accessibility service.
    // Why:      Robolectric answers its timeout call with the two values set below, so the function under test makes
    //           the platform call it makes on a device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = context.getSystemService("accessibility");
    // ```
    /** The app context's platform accessibility service, whose timeout answers the cases set. */
    private val manager: AccessibilityManager = context.getSystemService(AccessibilityManager::class.java)

    // What:     `private fun setTimeoutAnswers(interactiveMs, nonInteractiveMs)` sets both answers the platform gives.
    // Why:      The platform returns the larger of the original time and the timeout for the content asked about, so
    //           two different values tell a message with a control apart from one without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setTimeoutAnswers(interactiveMs: number, nonInteractiveMs: number): void { ... }
    // ```
    /** Sets the platform's interactive and non-interactive timeout answers, in milliseconds. */
    private fun setTimeoutAnswers(interactiveMs: Int, nonInteractiveMs: Int) {
        // What:     `shadowOf(manager).setInteractiveUiTimeout(...)` sets the answer for content with a control.
        // Why:      A pill offering `Undo` asks about its control, so this value is the one such a pill must read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shadowOf(manager).setInteractiveUiTimeout(interactiveMs);
        // ```
        shadowOf(manager).setInteractiveUiTimeout(interactiveMs)
        // What:     `shadowOf(manager).setNonInteractiveUiTimeout(...)` sets the answer for content with no control.
        // Why:      A notice carries text and a glyph only, so this value is the one it must read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shadowOf(manager).setNonInteractiveUiTimeout(nonInteractiveMs);
        // ```
        shadowOf(manager).setNonInteractiveUiTimeout(nonInteractiveMs)
    }

    // What:     `private fun setPlatformSdkInt(level)` writes the release level the guard reads.
    // Why:      One test run loads one framework jar, so `@Config(sdk = [28])` would need a second jar; the guard reads
    //           this field, so writing it is the whole distance between the harness and an older device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setPlatformSdkInt(level: number): void { Build.VERSION.SDK_INT = level; }
    // ```
    /** Sets the release level `Build.VERSION.SDK_INT` reports, in the way Robolectric's own tests do. */
    private fun setPlatformSdkInt(level: Int) {
        // What:     `ReflectionHelpers.setStaticField` writes the static field from the outside.
        // Why:      The field is final to Kotlin, and only a test needs to move it; the guard reads it unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ReflectionHelpers.setStaticField(Build.VERSION, "SDK_INT", level);
        // ```
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", level)
    }

    // What:     `fun putTheDeviceLevelBack` restores the loaded jar's release level after each case.
    // Why:      Robolectric shares the field between cases of one class, so a case that left 28 behind would make the
    //           others read an older device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // afterEach(() => { ReflectionHelpers.setStaticField(Build.VERSION, "SDK_INT", deviceSdkInt); });
    // ```
    /** Restores the release level the loaded framework jar reports. */
    @After
    fun putTheDeviceLevelBack() {
        setPlatformSdkInt(deviceSdkInt)
    }

    // What:     `fun aDeviceWithoutAnAccessibilityManagerKeepsTheMessageOwnTime` checks the null-service guard.
    // Why:      A context can answer no accessibility service, and the pill must then keep its own visible time rather
    //           than read a service that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no service keeps the message's own time", () => { ... });
    // ```
    /** Confirms a null manager returns the message's own visible time unchanged. */
    @Test
    fun aDeviceWithoutAnAccessibilityManagerKeepsTheMessageOwnTime() {
        assertEquals(
            FEEDBACK_UNDO_DURATION_MS,
            accessibilityRecommendedTimeoutMs(
                manager = null,
                originalMs = FEEDBACK_UNDO_DURATION_MS,
                hasAction = true,
            ),
        )
    }

    // What:     `fun aNoticeAsksForTextAndItsIconOnly` checks the flags of a pill with no action.
    // Why:      A notice carries an icon and text and no control, so it must not claim a control to the platform and
    //           must not read the interactive timeout the user set for controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a notice asks for text and its icon only", () => { ... });
    // ```
    /** Confirms the platform is asked for icons and text, and not for controls, when the pill offers no action. */
    @Test
    fun aNoticeAsksForTextAndItsIconOnly() {
        setTimeoutAnswers(interactiveMs = THIRTY_SECONDS_MS, nonInteractiveMs = TEN_SECONDS_MS)
        assertEquals(
            TEN_SECONDS_MS.toLong(),
            accessibilityRecommendedTimeoutMs(
                manager = manager,
                originalMs = FEEDBACK_UNDO_DURATION_MS,
                hasAction = false,
            ),
        )
    }

    // What:     `fun anUndoAsksForItsControlToo` checks the flags of a pill that offers `Undo`.
    // Why:      The pill's action is a control, so the platform must be told about it and its interactive timeout must
    //           lengthen the pill, which is what the setting means for a message the user acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("an Undo asks for its control too", () => { ... });
    // ```
    /** Confirms the platform is asked for controls as well when the pill offers an action. */
    @Test
    fun anUndoAsksForItsControlToo() {
        setTimeoutAnswers(interactiveMs = THIRTY_SECONDS_MS, nonInteractiveMs = TEN_SECONDS_MS)
        assertEquals(
            THIRTY_SECONDS_MS.toLong(),
            accessibilityRecommendedTimeoutMs(
                manager = manager,
                originalMs = FEEDBACK_UNDO_DURATION_MS,
                hasAction = true,
            ),
        )
    }

    // What:     `fun aDeviceBeforeApi29KeepsTheMessageOwnTime` checks the API 29 guard.
    // Why:      `getRecommendedTimeoutMillis` and its three flags exist only from API 29, so a device that answers the
    //           setting below that release must keep the message's own time rather than read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a release before API 29 keeps the message's own time", () => { ... });
    // ```
    /** Confirms a release level below API 29 returns the message's own time although the setting is longer. */
    @Test
    fun aDeviceBeforeApi29KeepsTheMessageOwnTime() {
        setTimeoutAnswers(interactiveMs = THIRTY_SECONDS_MS, nonInteractiveMs = THIRTY_SECONDS_MS)
        setPlatformSdkInt(API_BEFORE_THE_PLATFORM_CALL)
        assertEquals(
            FEEDBACK_UNDO_DURATION_MS,
            accessibilityRecommendedTimeoutMs(
                manager = manager,
                originalMs = FEEDBACK_UNDO_DURATION_MS,
                hasAction = true,
            ),
        )
    }

    // What:     `fun anIndefiniteTimeoutIsTheLongMaximum` checks the platform's "no timeout" answer.
    // Why:      The platform answers `Int.MAX_VALUE` when the user asked for an indefinite timeout, and the queue holds
    //           a 64-bit time, so the answer must become `Long.MAX_VALUE` rather than the 32-bit number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("an indefinite timeout is the long maximum", () => { ... });
    // ```
    /** Confirms the platform's indefinite answer of `Int.MAX_VALUE` becomes `Long.MAX_VALUE`. */
    @Test
    fun anIndefiniteTimeoutIsTheLongMaximum() {
        setTimeoutAnswers(interactiveMs = Int.MAX_VALUE, nonInteractiveMs = Int.MAX_VALUE)
        assertEquals(
            Long.MAX_VALUE,
            accessibilityRecommendedTimeoutMs(
                manager = manager,
                originalMs = FEEDBACK_UNDO_DURATION_MS,
                hasAction = false,
            ),
        )
    }
}
