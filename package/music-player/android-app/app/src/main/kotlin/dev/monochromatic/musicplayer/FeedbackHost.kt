// What:     `package dev.monochromatic.musicplayer` places the feedback host beside the player host it feeds.
// Why:      The host state is created by the activity and drawn by the player host, both in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.os.SystemClock` reads the monotonic clock that times each message.
// Why:      Show and expiry use one clock that does not jump when the wall clock changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { now } from "performance";
// ```
import android.os.Build
import android.os.SystemClock

// What:     `import android.view.accessibility.AccessibilityManager` asks the platform for the timeout the user set.
// Why:      D8 as amended on 2026-12-04 makes the pill follow the system accessibility timeout, which the platform
//           answers through `getRecommendedTimeoutMillis`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AccessibilityManager } from "android/view/accessibility";
// ```
import android.view.accessibility.AccessibilityManager

// What:     `import androidx.compose.runtime.getValue` and `setValue` let the delegated queue be read and written.
// Why:      The queue is a Compose state, so the player host redraws the overlay when a message appears or leaves.
//
// In TS you'd write (pseudocode):
// ```ts
// // A delegated property backed by an observable value.
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.runtime.mutableStateOf` creates the observable queue.
// Why:      The queue must notify composition when a message is shown, dismissed, or expired.
//
// In TS you'd write (pseudocode):
// ```ts
// import { observable } from "mobx";
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import dev.monochromatic.musicplayer.core.FeedbackKind` and the queue types the host stores and shows.
// Why:      The pure queue rules live in core and are shared with the tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FeedbackKind, FeedbackMessage, FeedbackQueue } from "./core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.FeedbackQueue
// What:     `import kotlinx.coroutines.delay` suspends the expiry loop until a message is due.
// Why:      Expiry waits without blocking the main thread, and the loop rechecks the clock after each wait.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setTimeout } from "node:timers/promises";
// ```
import kotlinx.coroutines.delay

// What:     `private const val FEEDBACK_HOST_FOLDER_ERROR_ID: String` is the id of the folder error message.
// Why:      A fixed id lets a later message with the same id replace this one instead of stacking.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_HOST_FOLDER_ERROR_ID = "folder-open-failed";
// ```
/** Id of the message that reports a chosen folder that could not be kept for later launches. */
private const val FEEDBACK_HOST_FOLDER_ERROR_ID: String = "folder-open-failed"

// What:     `interface FeedbackHost` is the producer-facing entry point for transient messages.
// Why:      Producers that run outside composition, such as the activity's folder result, need one method to call
//           without knowing how the queue is drawn or expired.
//
// In TS you'd write (pseudocode):
// ```ts
// interface FeedbackHost { showFeedback(message: FeedbackMessage): void }
// ```
/** Producer-facing entry point: any code holding the host can show one transient message above the player. */
interface FeedbackHost {
    // What:     `fun showFeedback(message: FeedbackMessage)` shows one message above the player.
    // Why:      The queue replaces any visible message of the same kind or id, so producers never stack duplicates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showFeedback(message: FeedbackMessage): void;
    // ```
    /** Shows one message above the player, replacing the visible message of its kind or of its id. */
    fun showFeedback(message: FeedbackMessage)
}

// What:     `class FeedbackHostState` owns the visible queue, shows and dismisses messages, and expires them on time.
// Why:      The activity creates it so non-composable producers can reach it, and the player host draws it; the clock
//           is injected so the queue rules can be tested on the JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// class FeedbackHostState implements FeedbackHost { queue: FeedbackQueue; ... }
// ```
/**
 * Holds the visible feedback queue. The activity creates it, the player host draws it and schedules expiry,
 * and producers outside composition call [showFeedback] through the [FeedbackHost] interface.
 *
 * @param clockMs monotonic clock in milliseconds that times each message, injected so tests control time
 * @param recommendedTimeoutMs the visible time the platform recommends for a message with the given original time and
 *     whether it carries a control, injected so tests control the accessibility timeout
 */
class FeedbackHostState(
    /** Monotonic clock in milliseconds that times each message. */
    private val clockMs: () -> Long = { SystemClock.uptimeMillis() },
    /**
     * Visible time in milliseconds the platform recommends for one message, given the original visible time and whether
     * the message carries a control. The default keeps the original time, which is what a device without an
     * accessibility timeout set answers.
     */
    private val recommendedTimeoutMs: (originalMs: Long, hasAction: Boolean) -> Long = { originalMs, _ -> originalMs },
) : FeedbackHost {
    // What:     `var queue: FeedbackQueue by mutableStateOf(FeedbackQueue.EMPTY)` is the visible message set.
    // Why:      Composition reads it to draw the overlay and to key the expiry effect, so writes must be observable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queue: FeedbackQueue = FeedbackQueue.EMPTY;
    // ```
    /** Messages currently visible, in the order they were shown. */
    var queue: FeedbackQueue by mutableStateOf(FeedbackQueue.EMPTY)
        private set

    // What:     `override fun showFeedback(message: FeedbackMessage)` shows one message at the current clock time.
    // Why:      The queue applies the replacement rule, and the clock value fixes when the message expires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showFeedback(message) { this.queue = this.queue.show(message, now()); }
    // ```
    /** Shows one message from the current clock time, replacing any visible message of its kind or id. */
    override fun showFeedback(message: FeedbackMessage) {
        // What:     `visibleTimeMs(message)` is the message's own time,
        //           lengthened to the platform's timeout for the pill.
        // Why:      D8 as amended on 2026-12-04 makes the Undo and notice pill follow the system accessibility timeout,
        //           and leaves the error message's timing as it was (D83).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue = this.queue.show(message, now(), this.visibleTimeMs(message));
        // ```
        /** Visible time in milliseconds of this message, which the platform lengthens for the pill. */
        val durationMs: Long = visibleTimeMs(message)
        queue = queue.show(message = message, nowMs = clockMs(), durationMs = durationMs)
    }

    // What:     `fun showFeedbackUntilCleared(message)` shows a message with no expiry, so
    //           only an explicit dismissal removes it.
    // Why:      State-driven keystore notices stay until their condition clears, while
    //           the existing feedback queue keeps their stable id, kind, and drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showFeedbackUntilCleared(message) {
    //   this.queue = this.queue.show(message, this.clockMs(), Number.MAX_SAFE_INTEGER);
    // }
    // ```
    // What:     `Long.MAX_VALUE` is the queue's indefinite visible time, whose expiry
    //           saturates at the largest clock value and never elapses.
    // Why:      The state-driven notice leaves only when the decider clears it, not on a
    //           timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // this.queue = this.queue.show(message, nowMs, Number.MAX_SAFE_INTEGER);
    // ```
    /** Shows one message until [dismiss] or a replacing message removes it. */
    fun showFeedbackUntilCleared(message: FeedbackMessage) {
        queue = queue.show(message = message, nowMs = clockMs(), durationMs = Long.MAX_VALUE)
    }

    // What:     `private fun visibleTimeMs(message)` gives how long one message stays on screen.
    // Why:      Only the pill follows the platform's timeout, and the platform is asked with the content the message
    //           carries: text and an icon always, and a control only when it offers an action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private visibleTimeMs(m) {
    //   const original = m.kind.defaultDurationMs;
    //   return m.kind.isPill ? this.recommendedTimeoutMs(original, m.actionLabel !== null) : original;
    // }
    // ```
    /** Returns the visible time in milliseconds of [message], which the platform lengthens for the pill. */
    private fun visibleTimeMs(message: FeedbackMessage): Long {
        if (!message.kind.isPill) {
            return message.kind.defaultDurationMs
        }
        /** Visible time the platform recommends for this message, which is never shorter than one millisecond. */
        val recommendedMs: Long = recommendedTimeoutMs(message.kind.defaultDurationMs, message.actionLabel != null)
        return maxOf(1L, recommendedMs)
    }

    // What:     `fun hold(id: String)` stops the visible time of the message with that id.
    // Why:      The overlay reports that the pointer is over the pill or that keyboard focus is inside it,
    //           and from then on the pill keeps its place however long the user stays (D8 as amended on 2026-12-04).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hold(id: string): void { this.queue = this.queue.hold(id); }
    // ```
    /** Stops the visible time of the message with the given id, which keeps its place until it is released. */
    fun hold(id: String) {
        queue = queue.hold(id)
    }

    // What:     `fun release(id: String)` starts the message's whole visible time over from the current clock.
    // Why:      The record reads "starts again" as the whole visible time starting over once focus and the pointer have
    //           both left, so a user who leaves near the end still has the whole time to read the pill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(id: string): void { this.queue = this.queue.release(id, this.clockMs()); }
    // ```
    /** Times the message with the given id again from the current clock and stops holding it. */
    fun release(id: String) {
        queue = queue.release(id = id, nowMs = clockMs())
    }

    // What:     `fun dismiss(id: String)` removes the message with that id.
    // Why:      The user dismisses a message from the overlay, and the queue ignores an unknown id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dismiss(id: string): void { this.queue = this.queue.dismiss(id); }
    // ```
    /** Removes the message with the given id, leaving the other visible messages unchanged. */
    fun dismiss(id: String) {
        queue = queue.dismiss(id)
    }

    // What:     `suspend fun expireAt(expiryMs: Long)` waits until the expiry clock value and then drops due messages.
    // Why:      The loop rechecks the clock after each wait, because a delay can end a little early, so no message
    //           stays past its time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async expireAt(expiryMs: number): Promise<void> { /* wait until expiryMs, then expire */ }
    // ```
    /**
     * Suspends until the given clock value, then removes every message whose visible time has elapsed.
     *
     * @param expiryMs clock value at which the earliest visible message expires
     */
    suspend fun expireAt(expiryMs: Long) {
        /** Milliseconds left until the expiry clock value, which is zero or less once the time has passed. */
        var remainingMs: Long = expiryMs - clockMs()
        while (remainingMs > 0L) {
            delay(remainingMs)
            remainingMs = expiryMs - clockMs()
        }
        queue = queue.expire(clockMs())
    }
}

// What:     `fun accessibilityRecommendedTimeoutMs(manager, originalMs, hasAction)` asks the platform how long a
//           message the user asked for a longer timeout should stay.
// Why:      D8 as amended on 2026-12-04 makes the pill follow the system accessibility timeout, which Material 3's own
//           snackbar host asks for through `AccessibilityManager.calculateRecommendedTimeoutMillis` with
//           `containsIcons = true`, `containsText = true` and `containsControls = hasAction`
//           (`SnackbarHost.kt` line 311 of the material3 1.5.0 sources); the platform call below is the same one, with
//           the same three flags.
//
// In TS you'd write (pseudocode):
// ```ts
// function accessibilityRecommendedTimeoutMs(manager, originalMs, hasAction) {
//   if (manager === undefined) return originalMs;
//   const flags = FLAG_CONTENT_ICONS | FLAG_CONTENT_TEXT | (hasAction ? FLAG_CONTENT_CONTROLS : 0);
//   const recommended = manager.getRecommendedTimeoutMillis(originalMs, flags);
//   return recommended === Number.MAX_SAFE_INTEGER ? Number.POSITIVE_INFINITY : recommended;
// }
// ```
/**
 * Returns the visible time in milliseconds the platform recommends for one message, or [originalMs] when the device
 * answers nothing.
 *
 * @param manager the platform's accessibility manager, or null when the context has none
 * @param originalMs visible time in milliseconds for a user with no accessibility needs
 * @param hasAction whether the message carries a control, which the pill's Undo action is
 */
internal fun accessibilityRecommendedTimeoutMs(
    manager: AccessibilityManager?,
    originalMs: Long,
    hasAction: Boolean,
): Long {
    // What:     `Build.VERSION.SDK_INT < Build.VERSION_CODES.Q` names the releases before API 29.
    // Why:      `getRecommendedTimeoutMillis` and its three content flags exist only from API 29, and the app starts at
    //           API 26, so an older device keeps the message's own time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager === null || platformVersion < 29 || originalMs >= Number.MAX_SAFE_INTEGER) return originalMs;
    // ```
    if (manager == null || originalMs >= Int.MAX_VALUE || Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
        return originalMs
    }
    // What:     `flags` is the content the message carries: an icon and text always, a control only with an action.
    // Why:      The platform lengthens the timeout per content kind, so a notice that carries no control must not claim
    //           one, and the pill's Undo action must.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let flags = FLAG_CONTENT_ICONS | FLAG_CONTENT_TEXT;
    // if (hasAction) flags |= FLAG_CONTENT_CONTROLS;
    // ```
    /** Combination of the platform's three content flags that this message's own content asks for. */
    var flags: Int = AccessibilityManager.FLAG_CONTENT_ICONS or AccessibilityManager.FLAG_CONTENT_TEXT
    if (hasAction) {
        flags = flags or AccessibilityManager.FLAG_CONTENT_CONTROLS
    }
    // What:     `recommended` is the platform's answer, in milliseconds.
    // Why:      The answer is what the user's `Time to take action` setting asks for: ten seconds, thirty seconds, two
    //           minutes, or `Int.MAX_VALUE` when the timeout is indefinite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recommended = manager.getRecommendedTimeoutMillis(originalMs, flags);
    // ```
    /** The platform's answer in milliseconds, which is the original time unless the user set a longer one. */
    val recommended: Int = manager.getRecommendedTimeoutMillis(originalMs.toInt(), flags)
    // What:     `recommended == Int.MAX_VALUE` is the platform's answer for an indefinite timeout.
    // Why:      The queue reads the 64-bit Long, and the largest value it can hold never expires on its own,
    //           which is what `Int.MAX_VALUE` means; Compose's own wrapper maps it the same way
    //           (`AndroidAccessibilityManager.android.kt` line 62 of the compose ui 1.13.1 sources).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recommended === Number.MAX_SAFE_INTEGER ? Number.MAX_SAFE_INTEGER : recommended;
    // ```
    if (recommended == Int.MAX_VALUE) {
        return Long.MAX_VALUE
    }
    return recommended.toLong()
}

// What:     `fun feedbackFolderOpenFailed(): FeedbackMessage` builds the error for a folder that could not be kept.
// Why:      The folder open path reports one plain two-line error, and the text tells the user the two ways forward.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackFolderOpenFailed(): FeedbackMessage { return { id: "folder-open-failed", kind: "ERROR", ... }; }
// ```
/** Returns the error message shown when a chosen folder cannot be kept for later launches. */
fun feedbackFolderOpenFailed(): FeedbackMessage = FeedbackMessage(
    id = FEEDBACK_HOST_FOLDER_ERROR_ID,
    text = "That folder can't be kept open. Choose it again, or pick another folder.",
    kind = FeedbackKind.ERROR,
    actionLabel = null,
)
