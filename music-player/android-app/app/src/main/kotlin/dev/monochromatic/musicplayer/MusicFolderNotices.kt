// What a person is told about writing into the music folder: the notification and the line in Settings.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the owner reports writes here.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives preferences and the notification service.
// Why:      the notification and the remembered situation need it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `ActivityNotFoundException` is thrown when no app can open a request.
// Why:      a phone without a browser must not end the player.
//
// In TS you'd write (pseudocode):
// ```ts
// catch (error) { /* no handler */ }
// ```
import android.content.ActivityNotFoundException

// What:     `Intent` asks Android to do something.
// Why:      opening the help page is such a request.
//
// In TS you'd write (pseudocode):
// ```ts
// window.open(url);
// ```
import android.content.Intent

// What:     `toUri` parses a text into an address.
// Why:      the request takes an address.
//
// In TS you'd write (pseudocode):
// ```ts
// new URL(url);
// ```
import androidx.core.net.toUri

// What:     `Log` writes to the system log.
// Why:      a decision that failed must not vanish.
//
// In TS you'd write (pseudocode):
// ```ts
// console.warn(tag, message);
// ```
import android.util.Log

// What:     `MutableState<T>` is a value whose readers redraw when it changes.
// Why:      the Settings page follows the line while it is open.
//
// In TS you'd write (pseudocode):
// ```ts
// const [value, setValue] = useState<T>();
// ```
import androidx.compose.runtime.MutableState

// What:     `mutableStateOf` makes such a value.
// Why:      the line starts empty.
//
// In TS you'd write (pseudocode):
// ```ts
// useState(null);
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `ReadOnlyFolderNotice` is one decided text.
// Why:      Settings draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderNotice } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice

// What:     `ReadOnlyFolderSituation` names why a folder cannot be written.
// Why:      the media library is one of them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ReadOnlyFolderSituation } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation

// What:     `ReadOnlyFolderWriteFailure` is what a failed write means.
// Why:      a gone folder posts nothing and the rest post their situation.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderWriteFailure } from "./core/ReadOnlyFolderWriteFailure";
// ```
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailure

// What:     `readOnlyFolderFingerprint` hashes a folder's address.
// Why:      the remembered situation is stored without a readable folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// const fingerprint = sha256(folder);
// ```
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint

// What:     `readOnlyFolderNotice` builds the text of a situation.
// Why:      the line shows the same text as the notification.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readOnlyFolderNotice } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice

// What:     `Executor` runs tasks handed to it.
// Why:      deciding what a failure means asks the provider, off every other thread.
//
// In TS you'd write (pseudocode):
// ```ts
// type Executor = (task: () => void) => void;
// ```
import java.util.concurrent.Executor

// What:     `Executors` makes thread pools.
// Why:      one thread keeps failures and successes in the order they came.
//
// In TS you'd write (pseudocode):
// ```ts
// // a serial task queue
// ```
import java.util.concurrent.Executors

/** Folder identity of Android's media library, which is told about once. */
private const val MEDIA_LIBRARY_IDENTITY: String = "android-media-library"

/** Log source of these notices. */
private const val NOTICES_LOG_TAG: String = "MusicFolderNotices"

/** Whether Android's media library is what was chosen: no folder is remembered, and none has gone. */
internal fun mediaLibraryIsToBeTold(context: Context): Boolean =
    LibraryRoot.rememberedRoot(context) == null && !LibraryRoot.chosenFolderWasLost(context)

/** Opens the help page of the Settings line in the phone's browser. */
internal fun openReadOnlyFolderHelp(context: Context, url: String) {
    /** Request to show the page. */
    val request: Intent = Intent(Intent.ACTION_VIEW, url.toUri())
    try {
        context.startActivity(request)
    } catch (expectedFailure: ActivityNotFoundException) {
        Log.w(NOTICES_LOG_TAG, "no app opens the help page", expectedFailure)
    }
}

/** The line Settings shows while the open library cannot be written, or null. */
internal object MusicFolderSettingsLine {
    /** The shown notice; safe to set from any thread. */
    val notice: MutableState<ReadOnlyFolderNotice?> = mutableStateOf(null)
}

/**
 * What:
 * `class` telling a person about writing; every call returns at once.
 * Why:
 * deciding what a failure means can wait on the provider.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderNotices implements MusicFolderWrites {}
 * ```
 */
internal class MusicFolderNotices(
    /** Application context. */
    private val context: Context,
    /** Thread deciding what a failure means; it may wait on the provider. */
    private val decider: Executor = Executors.newSingleThreadExecutor { task ->
        Thread(task, "music-folder-notices").also { thread -> thread.isDaemon = true }
    },
    /** What a failed write means. */
    private val decide: (Context, MusicFolderWriteFailureReport) -> ReadOnlyFolderWriteFailure = { app, report ->
        readOnlyFolderWriteFailure(
            context = app,
            errorCode = report.errorCode,
            failure = report.failure,
            bytesNeeded = report.bytesNeeded,
            earlierWriteWorked = report.earlierWriteWorked,
        )
    },
) : MusicFolderWrites {
    /** Counts folder switches, so a late decision about an earlier folder shows nothing. */
    private var switches: Long = 0L

    /** Hides the line, and takes out of the shade what was said about any other folder than [folder]. */
    @Synchronized
    override fun switched(folder: String?) {
        switches += 1
        MusicFolderSettingsLine.notice.value = null
        // By what is shown, not by what this process posted: a message may be left from an earlier process.
        // The folder now open keeps its own, which is not posted a second time.
        ReadOnlyFolderNotificationWorker.submit { withdrawReadOnlyFolderNotificationsExcept(context, folder) }
    }

    /** Decides what the failure means and tells it. */
    override fun failed(folder: String, report: MusicFolderWriteFailureReport) {
        /** Switch count the failure belongs to. */
        val at: Long = synchronized(this) { switches }
        decider.execute {
            /** What the failure means. */
            val meaning: ReadOnlyFolderWriteFailure = try {
                decide(context, report)
            } catch (expectedFailure: RuntimeException) {
                Log.w(NOTICES_LOG_TAG, "a failed write could not be explained", expectedFailure)
                return@execute
            }
            when (meaning) {
                is ReadOnlyFolderWriteFailure.ChosenFolderGone -> if (show(at, null)) {
                    // Nothing that was said about the folder holds once it is gone.
                    ReadOnlyFolderNotificationWorker.submit {
                        withdrawReadOnlyFolderNotifications(context, folder, MEDIA_LIBRARY_IDENTITY)
                    }
                }
                // What was said about the folder before stays as it was.
                is ReadOnlyFolderWriteFailure.FolderNotThere ->
                    Log.i(NOTICES_LOG_TAG, "a failed write says nothing: the chosen folder is not there")
                is ReadOnlyFolderWriteFailure.Situation -> tell(
                    at = at,
                    folder = folder,
                    situation = meaning.situation,
                    appName = meaning.appName,
                    systemReason = meaning.systemReason,
                )
            }
        }
    }

    /** Clears the line and the remembered situation. */
    override fun worked(folder: String) {
        /** Switch count the success belongs to. */
        val at: Long = synchronized(this) { switches }
        decider.execute {
            show(at, null)
            // On the notification thread, so it cannot overtake a post that is still to be remembered.
            ReadOnlyFolderNotificationWorker.submit {
                SessionStore.clearReadOnlyFolderNoticeSituation(context, readOnlyFolderFingerprint(folder))
                // The state the message told of has ended, so the message leaves the shade.
                withdrawReadOnlyFolderNotifications(context, folder, MEDIA_LIBRARY_IDENTITY)
            }
        }
    }

    /** Tells once about Android's media library. */
    fun mediaLibraryOpened() {
        /** Switch count the media library belongs to. */
        val at: Long = synchronized(this) { switches }
        decider.execute {
            tell(at = at, folder = MEDIA_LIBRARY_IDENTITY, situation = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        }
    }

    /** Shows the line and posts the notification, which posts once for a folder and situation. */
    private fun tell(
        at: Long,
        folder: String,
        situation: ReadOnlyFolderSituation,
        appName: String = "",
        systemReason: String = "",
    ) {
        /** Text of the situation. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = situation,
            versionName = appVersionName(context),
            appName = appName,
            systemReason = systemReason,
        )
        if (show(at, notice)) {
            // Asked again on the notification thread: the folder can change while the post waits there.
            postReadOnlyFolderNotification(context, folder, situation, appName, systemReason) { isCurrent(at) }
        }
    }

    /** Whether no folder switch happened since [at]. */
    @Synchronized
    private fun isCurrent(at: Long): Boolean = at == switches

    /** Sets the Settings line when no folder switch happened since [at]; answers whether it did. */
    @Synchronized
    private fun show(at: Long, notice: ReadOnlyFolderNotice?): Boolean {
        if (at != switches) {
            return false
        }
        MusicFolderSettingsLine.notice.value = notice
        return true
    }
}
