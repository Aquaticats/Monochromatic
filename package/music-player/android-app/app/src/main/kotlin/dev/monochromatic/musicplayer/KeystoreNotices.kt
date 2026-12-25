// What:     `package dev.monochromatic.musicplayer` places the process-wide notice owner
//           beside the Android context, clock, and handler it needs.
// Why:      Events arrive from cache threads while Compose reads one observable decision
//           on the main thread, so this object is the single main-thread owner of the
//           native decider.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Android imports bring in the main looper, the monotonic clock, and the
//           handler that posts events onto the main thread.
// Why:      One main-thread owner feeds the stateful Rust decider with no mutex, and the
//           timer uses the same monotonic clock as the feedback queue.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Handler, Looper } from "android/os";
// import { uptimeMillis } from "android/os/SystemClock";
// ```
import android.os.Handler
import android.os.Looper
import android.os.SystemClock

// What:     Compose imports make the current decision observable by the player and
//           Settings screens.
// Why:      The notice state changes from the handler after events, and composition
//           redraws the notices that show or go.
//
// In TS you'd write (pseudocode):
// ```ts
// import { observable } from "mobx";
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     Imports from `core` bring in the event, decision, and controller types plus
//           the answer kind this file maps from `PeakKeystoreAnswer`.
// Why:      The app-facing model and controller stay in the pure package while this
//           object only posts Android-thread events and owns the runtime timer.
//
// In TS you'd write (pseudocode):
// ```ts
// import {
//   KeystoreAnswerKind,
//   KeystoreNoticeController,
//   KeystoreNoticeDecision,
//   KeystoreNoticeEvent,
//   KeystoreScreenRows,
// } from "./core/KeystoreNotices";
// ```
import dev.monochromatic.musicplayer.core.KeystoreAnswerKind
import dev.monochromatic.musicplayer.core.KeystoreNoticeController
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.KeystoreNoticeEvent
import dev.monochromatic.musicplayer.core.KeystoreScreenRows

// What:     `object KeystoreNotices` is the process-wide entry point for every broken-
//           keystore notice event.
// Why:      The cache service, library loads, controller, and player host all report
//           facts here, and the player and Settings screens read the latest decision from
//           [decision].
//
// In TS you'd write (pseudocode):
// ```ts
// const KeystoreNotices = {
//   decision: observable<KeystoreNoticeDecision>(HIDDEN),
//   reportKeystoreAnswer(answer) { /* post event */ },
//   /* other event methods */
// };
// ```
/** Process-wide owner of the main-thread keystore notice decider and its observable decision. */
object KeystoreNotices {
    /** Main-thread queue that owns every call into the stateful decider. */
    private val handler: Handler = Handler(Looper.getMainLooper())

    /** One launch's notice controller over the shared Rust decider and the uptime clock. */
    private val controller: KeystoreNoticeController = KeystoreNoticeController(
        decider = NativeKeystoreNoticeDecider(),
        clockMs = { SystemClock.uptimeMillis() },
    )

    /** Told the decision before and after each change, so notices follow it with no screen on show. */
    var onDecisionChanged: ((KeystoreNoticeDecision, KeystoreNoticeDecision) -> Unit)? = null

    /** Latest decision returned by the shared decider, read by composition. */
    var decision: KeystoreNoticeDecision by mutableStateOf(KeystoreNoticeDecision.HIDDEN)
        private set

    /** Reports the platform keystore's normalized answer for this launch's open. */
    fun reportKeystoreAnswer(answer: PeakKeystoreAnswer) {
        /** Answer kind the shared decider reads for [answer]. */
        val kind: KeystoreAnswerKind = when (answer) {
            is PeakKeystoreAnswer.Opened -> KeystoreAnswerKind.OPENED
            PeakKeystoreAnswer.Unreachable -> KeystoreAnswerKind.UNREACHABLE
            PeakKeystoreAnswer.Lost -> KeystoreAnswerKind.LOST
        }
        postEvent(KeystoreNoticeEvent.KeystoreAnswered(answer = kind))
    }

    /** Reports that a folder lock opened the library secret. */
    fun lockOpened() {
        postEvent(KeystoreNoticeEvent.LockOpened)
    }

    /** Reports that a folder opened or another folder replaced the one on screen. */
    fun folderOpened() {
        postEvent(KeystoreNoticeEvent.FolderOpened)
    }

    /** Reports that the launch reopened the saved folder. */
    fun launchFolderReopened() {
        postEvent(KeystoreNoticeEvent.LaunchFolderReopened)
    }

    /** Reports that the launch's last track, whose name is kept sealed, did not come back. */
    fun lastTrackStayedSealed() {
        postEvent(KeystoreNoticeEvent.LastTrackStayedSealed)
    }

    /** Reports the folder now listed, `null` for the library with no chosen folder. */
    fun folderListed(folder: String?) {
        handler.post { adopt(controller.folderListed(folder)) }
    }

    /** Reports the state of the rows currently on screen. */
    fun rowsChanged(rows: KeystoreScreenRows) {
        postEvent(KeystoreNoticeEvent.RowsChanged(rows = rows))
    }

    /** Reports that a new store generation started with or without an older one beside it. */
    fun newGenerationStarted(olderExists: Boolean) {
        postEvent(KeystoreNoticeEvent.NewGenerationStarted(olderExists = olderExists))
    }

    /** Reports that the library secret opened by a route other than a lock or keystore answer. */
    fun secretOpened() {
        postEvent(KeystoreNoticeEvent.SecretOpened)
    }

    /** Reports that the person dismissed the system keystore prompt. */
    fun promptDismissed() {
        postEvent(KeystoreNoticeEvent.PromptDismissed)
    }

    /** Reports that the person picked a track. */
    fun trackPicked() {
        postEvent(KeystoreNoticeEvent.TrackPicked)
    }

    /** Posts one event onto the main-thread owner and schedules its timed re-evaluation. */
    private fun postEvent(event: KeystoreNoticeEvent) {
        handler.post {
            adopt(controller.observe(event))
            if (
                event is KeystoreNoticeEvent.FolderOpened ||
                event is KeystoreNoticeEvent.LaunchFolderReopened ||
                event is KeystoreNoticeEvent.NewGenerationStarted
            ) {
                /** Shared delay before this event's timed notice may show. */
                val delayMs: Long = controller.delayMs
                handler.postDelayed({ adopt(controller.decide()) }, delayMs)
            }
        }
    }

    /** Stores [next] and tells the follower. Main thread only. */
    private fun adopt(next: KeystoreNoticeDecision) {
        /** Decision being replaced. */
        val previous: KeystoreNoticeDecision = decision
        decision = next
        onDecisionChanged?.invoke(previous, next)
    }
}
