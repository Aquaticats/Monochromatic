// When either measuring job may measure with several threads (D173): while nobody uses the phone, while the player
// is in front and the only app visible, and while the phone is not hot. Everything else is one thread.

// What:     `package` places this beside the run that asks and the activity that reports.
// Why:      both use the package's internal names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Activity` is one screen of an app.
// Why:      it says whether it shares the screen with another app.
//
// In TS you'd write (pseudocode):
// ```ts
// // The browser's nearest thing is `window`.
// ```
import android.app.Activity

// What:     `KeyguardManager` is Android's service for the lock screen.
// Why:      a locked phone is not in use, though its screen may be lit.
//
// In TS you'd write (pseudocode):
// ```ts
// // The browser has no lock screen to ask about.
// ```
import android.app.KeyguardManager

// What:     `Context` is Android's handle to the running app.
// Why:      the three services are asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `DisplayManager` lists the screens the app can see.
// Why:      with a second screen the player cannot tell what else is shown.
//
// In TS you'd write (pseudocode):
// ```ts
// const screens = await window.getScreenDetails();
// ```
import android.hardware.display.DisplayManager

// What:     `Build` says which Android release this phone runs.
// Why:      `PowerManager.getCurrentThermalStatus` exists only on Android 10 and newer.
//
// In TS you'd write (pseudocode):
// ```ts
// // The browser's nearest thing is `navigator.userAgentData.platform`.
// ```
import android.os.Build

// What:     `PowerManager` is Android's service for sleep, wake and the phone's heat.
// Why:      it says whether the phone is awake for a person and how hot it is.
//
// In TS you'd write (pseudocode):
// ```ts
// // The browser's nearest thing is `document.visibilityState`.
// ```
import android.os.PowerManager
import android.os.Process

// What:     `object` is a class with exactly one instance, named by the class itself.
// Why:      the activity writes and the worker reads, in one process, with no handle to pass between them.
//
// In TS you'd write (pseudocode):
// ```ts
// export const playerInFront = { shown: undefined, onTop: true };
// ```
/** What the player's screen last told about being in front. */
internal object PlayerInFront {
    // What:     `Activity?` is an activity or null; `@Volatile` makes a write seen at once by other threads.
    // Why:      the worker reads this on a thread of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shown: Activity | null = null;
    // ```
    /** The player's screen while it is resumed, which is while it takes input or shares the screen. */
    @Volatile
    private var shown: Activity? = null

    /** False while another app's screen beside it is the one in use; only Android 10 and newer says so. */
    @Volatile
    private var onTop: Boolean = true

    /** The screen came to the front. */
    fun resumed(activity: Activity) {
        shown = activity
    }

    /** The screen left the front. */
    fun paused(activity: Activity) {
        // `===` asks whether it is the very same object, as in TS.
        if (shown === activity) {
            shown = null
        }
    }

    /** Android says whether this screen is the topmost resumed one. */
    fun topChanged(top: Boolean) {
        onTop = top
    }

    /** Forgets what a test's screens told. */
    internal fun resetForTests() {
        shown = null
        onTop = true
    }

    /** Whether the player is in front and has the screen to itself, as far as Android tells it. */
    fun alone(): Boolean {
        // What:     `?: return false` gives up with false when there is no screen.
        // Why:      a player that is not in front is not the only app visible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (shown === null) return false;
        // ```
        /** The player's screen. */
        val activity: Activity = shown ?: return false
        return onTop && !activity.isInMultiWindowMode
    }
}

/**
 * Whether either measuring job may measure with several threads now, and the priority of a measuring thread from
 * the same answer: a [MeasuringSweepThread] is set to nice [SEVERAL_MEASURE_PRIORITY] (9) when this answers true
 * and to `Process.THREAD_PRIORITY_LOWEST` when it answers false. Both jobs ask it before each song, where they decide
 * the number of threads and again on the thread that measures.
 *
 * A phone at Android's thermal status `THERMAL_STATUS_MODERATE` or above measures with one thread, whatever else the
 * phone is doing; Android before 10 reports no thermal status and is not held back by heat.
 *
 * "Nobody uses the phone" is what Android tells without a permission: the device is not interactive (its screen is
 * off or dozing), or the lock screen is up. An unlocked phone left lit counts as used.
 *
 * "The only app visible" is: the player's screen is resumed, topmost, not in split screen or a window of its own, and
 * the app sees one screen. Android does not tell an app that another app's small video window lies over it.
 */
internal fun severalMayMeasure(context: Context): Boolean {
    // What:     `getSystemService(PowerManager::class.java)` asks Android for one of its services by its class.
    // Why:      the three questions belong to three services.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const power = context.getSystemService(PowerManager);
    // ```
    /** Android's service for sleep, wake and the phone's heat. */
    val power: PowerManager = context.getSystemService(PowerManager::class.java)
    // What:     `if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && power.currentThermalStatus >=
    //           PowerManager.THERMAL_STATUS_MODERATE) return false` stops several threads measuring on a hot phone.
    // Why:      a hot phone throttles itself anyway, and several decoders add heat for little gain; one thread measures
    //           then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (android10OrNewer && power.thermalStatus >= PowerManager.THERMAL_STATUS_MODERATE) return false;
    // ```
    /** Whether the phone's heat alone lets one thread measure. */
    val hot: Boolean = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q &&
        power.currentThermalStatus >= PowerManager.THERMAL_STATUS_MODERATE
    /** Whether the device is awake for a person. */
    val awake: Boolean = power.isInteractive
    /** Whether the lock screen is up. */
    val locked: Boolean = context.getSystemService(KeyguardManager::class.java).isKeyguardLocked
    /** Screens this app can see. */
    val screens: Int = context.getSystemService(DisplayManager::class.java).displays.size
    /** Whether several threads may measure now: not hot, and nobody uses the phone or only the player is in front. */
    val several: Boolean = !hot && (!awake || locked || (screens == 1 && PlayerInFront.alone()))
    if (Thread.currentThread() is MeasuringSweepThread) {
        Process.setThreadPriority(
            if (several) SEVERAL_MEASURE_PRIORITY else Process.THREAD_PRIORITY_LOWEST,
        )
    }
    return several
}
