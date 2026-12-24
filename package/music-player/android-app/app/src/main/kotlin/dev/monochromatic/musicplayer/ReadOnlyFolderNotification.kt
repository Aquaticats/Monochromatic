// The Android side of the read-only folder notification (decision D147): channels, builder and the background post.

// What:     `package dev.monochromatic.musicplayer` places the poster beside the other notification posters.
// Why:      It reuses the analysis notification's permission check, open-app intent and logging pattern instead of
//           building a second notification mechanism.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.Manifest` names `POST_NOTIFICATIONS`, the runtime permission Android 13 and later need.
// Why:      Reading the permission is part of deciding whether a notification may be posted.
//
// In TS you'd write (pseudocode):
// ```ts
// // Permission name string from the Android platform.
// ```
import android.Manifest
// What:     `import android.app.Notification` is the built notification object the builder returns.
// Why:      The poster hands it to the system notification service.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Notification } from "android/app";
// ```
import android.app.Notification
// What:     `import android.app.NotificationChannel` creates the two switchable channels.
// Why:      Channel importance is fixed at creation, so the low and default messages need separate channels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationChannel } from "android/app";
// ```
import android.app.NotificationChannel
// What:     `import android.app.NotificationManager` is the system service that owns channels and notifications.
// Why:      The poster creates channels, reads their switches and posts the notification through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { NotificationManager } from "android/app";
// ```
import android.app.NotificationManager
// What:     `import android.content.Context` gives access to the notification service, package manager and resources.
// Why:      The public function takes any context and the worker keeps its application context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context
// What:     `import android.content.Intent` describes the Learn more view intent and the open-app target.
// Why:      Both notification actions are pending intents built from explicit actions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent
// What:     `import android.content.pm.PackageManager` provides the permission-granted constant.
// Why:      The verdict compares the permission result against `PERMISSION_GRANTED`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PackageManager } from "android/content/pm";
// ```
import android.content.pm.PackageManager
// What:     `import android.net.Uri` parses the help page address for the Learn more intent.
// Why:      Android view intents carry their web address as a `Uri`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri
// What:     `import android.os.Build` reports the device API level.
// Why:      The runtime notification permission only applies from Android 13 (API 33).
//
// In TS you'd write (pseudocode):
// ```ts
// import { Build } from "android/os";
// ```
import android.os.Build
// What:     `import android.util.Log` writes the one warning line and the success line.
// Why:      D147 log lines never hold a track, file or folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log
// What:     `import androidx.core.app.NotificationCompat` builds the notification across Android versions.
// Why:      It carries the title, expanded text, small icon, auto-cancel and actions in one builder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationCompat } from "androidx/core/app";
// ```
import androidx.core.app.NotificationCompat
// What:     `import androidx.core.content.ContextCompat` reads a runtime permission safely on every API level.
// Why:      `checkSelfPermission` on the context wrapper handles older Android versions too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextCompat } from "androidx/core/content";
// ```
import androidx.core.content.ContextCompat
// What:     `import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice` is the decided wording and help address.
// Why:      The builder maps that notice onto Android notification fields.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadOnlyFolderNotice } from "./core/ReadOnlyFolderNotice";
// ```
import dev.monochromatic.musicplayer.core.NotificationPostVerdict
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.deliverReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.isReadOnlyFolderChangeSituation
import dev.monochromatic.musicplayer.core.notificationPostVerdict
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice
// What:     `import java.util.concurrent.CountDownLatch` waits for the worker's queued tasks in host tests.
// Why:      A single-thread executor can be drained with a barrier task, so tests do not race its thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "node:worker_threads"; // no direct TS equivalent; use a promise barrier
// ```
import java.util.concurrent.CountDownLatch
// What:     `import java.util.concurrent.Executor` is the interface the worker submits tasks to.
// Why:      The worker's executor is replaceable in tests to prove the caller returns before posting.
//
// In TS you'd write (pseudocode):
// ```ts
// type Executor = (task: () => void) => void;
// ```
import java.util.concurrent.Executor
// What:     `import java.util.concurrent.Executors` creates the one daemon worker thread.
// Why:      Posting runs off the window, playback and measuring threads on its own serial worker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Executors } from "node:worker_threads";
// ```
import java.util.concurrent.Executors
// What:     `import java.util.concurrent.ExecutorService` is the single-thread executor type.
// Why:      The default executor keeps one daemon thread and runs queued posts in order.
//
// In TS you'd write (pseudocode):
// ```ts
// // Executor service handle with submit/execute.
// ```
import java.util.concurrent.ExecutorService
// What:     `import java.util.concurrent.TimeUnit` converts the test barrier's limit from milliseconds.
// Why:      `CountDownLatch.await` takes a value and a time unit.
//
// In TS you'd write (pseudocode):
// ```ts
// // Milliseconds converted to seconds or nanoseconds.
// ```
import java.util.concurrent.TimeUnit

// What:     `internal const val READ_ONLY_FOLDER_CHANNEL_ID` is the channel id for the steady-state messages.
// Why:      D147 gives the notification a channel of its own, so a person can switch it off without the analysis
//           channels.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_CHANNEL_ID = "read-only-folder";
// ```
/** Id of the low-importance channel for steady-state read-only folder messages. */
internal const val READ_ONLY_FOLDER_CHANNEL_ID: String = "read-only-folder"

// What:     `internal const val READ_ONLY_FOLDER_CHANNEL_NAME` is the setting name of the low-importance channel.
// Why:      The system notification settings show this name to the person switching it off.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_CHANNEL_NAME = "Read-only folders";
// ```
/** Channel name of the low-importance read-only folder channel. */
internal const val READ_ONLY_FOLDER_CHANNEL_NAME: String = "Read-only folders"

// What:     `internal const val READ_ONLY_FOLDER_CHANGE_CHANNEL_ID` is the channel id for the three change messages.
// Why:      Android fixes channel importance at creation, so the normal-weight change messages need a second channel.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_CHANGE_CHANNEL_ID = "read-only-folder-change";
// ```
/** Id of the default-importance channel for the three read-only folder change messages. */
internal const val READ_ONLY_FOLDER_CHANGE_CHANNEL_ID: String = "read-only-folder-change"

// What:     `internal const val READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME` is the setting name of the change channel.
// Why:      The person can switch the change messages off apart from the steady-state messages.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME = "Read-only folder changes";
// ```
/** Channel name of the default-importance read-only folder change channel. */
internal const val READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME: String = "Read-only folder changes"

// What:     `internal const val READ_ONLY_FOLDER_NOTIFICATION_ID` is the fixed id shared with the per-folder tag.
// Why:      Each folder posts under its own fingerprint tag, while this id stays apart from the analysis ids.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_NOTIFICATION_ID = 4204;
// ```
/** Fixed id of one read-only folder notification, different from the analysis notifications' ids. */
internal const val READ_ONLY_FOLDER_NOTIFICATION_ID: Int = 4204

// What:     `internal const val READ_ONLY_FOLDER_LOG_TAG` is the logcat tag of this notification.
// Why:      Host tests filter warnings and success lines by this tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_LOG_TAG = "ReadOnlyFolder";
// ```
/** Logcat tag of the read-only folder notification. */
internal const val READ_ONLY_FOLDER_LOG_TAG: String = "ReadOnlyFolder"

// What:     `private const val READ_ONLY_FOLDER_LEARN_MORE_LABEL` is the single action's label.
// Why:      D147 names the action **Learn more**.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_LEARN_MORE_LABEL = "Learn more";
// ```
/** Label of the notification's single action. */
private const val READ_ONLY_FOLDER_LEARN_MORE_LABEL: String = "Learn more"

// What:     `private const val READ_ONLY_FOLDER_WORKER_THREAD` names the one background worker thread.
// Why:      Thread dumps and logcat show which thread posts the notification off the window and playback threads.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_WORKER_THREAD = "read-only-folder-notification";
// ```
/** Name of the daemon thread that posts read-only folder notifications. */
private const val READ_ONLY_FOLDER_WORKER_THREAD: String = "read-only-folder-notification"

// What:     `private const val READ_ONLY_FOLDER_ACTION_REQUEST_CODE` separates the Learn more pending intent.
// Why:      Its view intent must not share identity with the open-app intent's request code.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_ACTION_REQUEST_CODE = 1;
// ```
/** Request code of the Learn more pending intent. */
private const val READ_ONLY_FOLDER_ACTION_REQUEST_CODE: Int = 1

// What:     `internal object ReadOnlyFolderNotificationWorker` owns the single daemon executor.
// Why:      One serial worker keeps posting off the caller's thread and makes two posts for one folder run in order.
//
// In TS you'd write (pseudocode):
// ```ts
// const ReadOnlyFolderNotificationWorker = { executor, submit(task), awaitIdle(limitMs) };
// ```
/** Serial daemon executor that runs every read-only folder notification post. */
internal object ReadOnlyFolderNotificationWorker {
    // What:     `private val defaultExecutor` builds the production single-thread daemon executor.
    // Why:      A daemon thread never keeps the process alive, and one thread serializes channel creation and posts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultExecutor = newSingleThreadExecutor(() => daemonThread("read-only-folder-notification"));
    // ```
    /** The production single-thread daemon executor. */
    private val defaultExecutor: ExecutorService = Executors.newSingleThreadExecutor { task ->
        // What:     `Thread(task, name)` wraps the submitted task in a daemon thread.
        // Why:      The thread must not keep the app process alive after its work is done.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const thread = new Thread(task, READ_ONLY_FOLDER_WORKER_THREAD);
        // thread.daemon = true;
        // return thread;
        // ```
        Thread(task, READ_ONLY_FOLDER_WORKER_THREAD).also { thread -> thread.isDaemon = true }
    }

    // What:     `internal var executor: Executor` is the executor tasks go to, swappable by host tests.
    // Why:      A capturing executor proves the public call returns before the task runs; production keeps the
    //           default daemon executor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let executor: Executor = defaultExecutor;
    // ```
    /** Executor that receives every background post task. */
    @Volatile
    internal var executor: Executor = defaultExecutor

    // What:     `internal fun submit(task: () -> Unit)` queues one posting task on [executor].
    // Why:      The public function returns after this enqueue and never waits for notification service work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function submit(task: () => void): void { executor.execute(task); }
    // ```
    /** Queues [task] on the worker executor and returns at once. */
    internal fun submit(task: () -> Unit) {
        executor.execute(task)
    }

    // What:     `internal fun awaitIdle(limitMs: Long): Boolean` queues a barrier task and waits for it.
    // Why:      Host tests synchronize with the single-thread worker without polling or sleeping; production never
    //           calls it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function awaitIdle(limitMs: number): boolean {
    //   const done = new CountDownLatch(1);
    //   executor.execute(() => done.countDown());
    //   return done.await(limitMs, MILLISECONDS);
    // }
    // ```
    /**
     * Waits until every task queued before this call has run on [executor].
     *
     * @param limitMs longest wait in milliseconds
     * @return true when the barrier ran before the limit passed
     */
    internal fun awaitIdle(limitMs: Long = 1_000L): Boolean {
        // What:     `val done` is a one-shot latch the barrier task opens on the worker thread.
        // Why:      Awaiting on the latch wakes the test only after the queued post has finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const done = new CountDownLatch(1);
        // ```
        /** Latch opened by the barrier task after earlier queued tasks finish. */
        val done: CountDownLatch = CountDownLatch(1)
        // What:     `executor.execute { done.countDown() }` queues the barrier behind the earlier task.
        // Why:      The single-thread executor runs tasks in order, so reaching the barrier means the post finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // executor.execute(() => done.countDown());
        // ```
        executor.execute { done.countDown() }
        // What:     `done.await(limitMs, TimeUnit.MILLISECONDS)` waits bounded for the barrier task.
        // Why:      A broken worker fails a test in finite time instead of hanging it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return done.await(limitMs, TimeUnit.MILLISECONDS);
        // ```
        return done.await(limitMs, TimeUnit.MILLISECONDS)
    }
}

// What:     `fun postReadOnlyFolderNotification(context, folder, situation, appName, systemReason)` queues one post.
// Why:      D147 posts the message for a folder and a situation as a system notification and never holds up the
//           window, the playing or the measuring; the caller gets no result and may call from any thread.
//
// In TS you'd write (pseudocode):
// ```ts
// function postReadOnlyFolderNotification(context, folder, situation, { appName = "", systemReason = "" }): void {
//   const appContext = context.applicationContext;
//   ReadOnlyFolderNotificationWorker.submit(() => postOnWorker(appContext, folder, situation, appName, systemReason));
// }
// ```
/**
 * Posts the read-only folder notification for [folder] and [situation], or logs one warning and posts nothing when
 * it cannot be posted or was already posted for that folder and situation.
 *
 * The call returns at once and does the work on a serial daemon worker, so no window, playback or measurement waits
 * on the notification service. It posts once for a folder and a situation and again only when that folder's
 * situation changes; only a fingerprint of [folder] is remembered, never a readable path. Nothing is shown in the
 * app when posting fails, and no log line carries a folder, file or track name.
 *
 * @param context any context of this app; its application context is kept for the background work
 * @param folder stable identifier of the folder, such as its tree URI or path; hashed before it is remembered
 * @param situation the recognized situation that decides the text and the channel
 * @param appName name of the other app for [ReadOnlyFolderSituation.APP_TAKES_NO_FILES]
 * @param systemReason the system's own message for [ReadOnlyFolderSituation.ANYTHING_ELSE]
 * @param stillTrue asked on the worker just before the post; false posts and remembers nothing
 */
fun postReadOnlyFolderNotification(
    context: Context,
    folder: String,
    situation: ReadOnlyFolderSituation,
    appName: String = "",
    systemReason: String = "",
    stillTrue: () -> Boolean = { true },
) {
    // What:     `val appContext` keeps the application context so the queued task cannot hold an activity.
    // Why:      The post runs after this call returns, so a shorter-lived activity context must not be retained.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const appContext = context.applicationContext;
    // ```
    /** Application context the background task uses. */
    val appContext: Context = context.applicationContext
    // What:     `ReadOnlyFolderNotificationWorker.submit { ... }` queues the whole post and returns immediately.
    // Why:      No notification service, preference or package-manager work runs on the caller's thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ReadOnlyFolderNotificationWorker.submit(() => {
    //   postReadOnlyFolderNotificationOnWorker(appContext, folder, situation, appName, systemReason);
    // });
    // ```
    ReadOnlyFolderNotificationWorker.submit {
        // What:     `return@submit` leaves only this queued block, like `return` inside an arrow function.
        // Why:      a message about a folder that is no longer open must not reach the shade.
        if (!stillTrue()) {
            return@submit
        }
        postReadOnlyFolderNotificationOnWorker(
            context = appContext,
            folder = folder,
            situation = situation,
            appName = appName,
            systemReason = systemReason,
        )
    }
}

// What:     `private fun postReadOnlyFolderNotificationOnWorker(...)` performs the hash, delivery, post and memory.
// Why:      It runs only on the daemon worker, so reading preferences, package metadata and posting never touch the
//           window, playback or measuring threads.
//
// In TS you'd write (pseudocode):
// ```ts
// function postReadOnlyFolderNotificationOnWorker(context, folder, situation, appName, systemReason): void {
//   const fingerprint = readOnlyFolderFingerprint(folder);
//   const posted = deliverReadOnlyFolderNotice({ ... });
//   if (posted) Log.i(TAG, `read-only folder notification posted situation=${situation.name}`);
// }
// ```
/**
 * Takes the notifications about [folders] out of the shade; one that is not there is left alone.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function withdrawReadOnlyFolderNotifications(app: App, ...folders: string[]): void
 * ```
 */
internal fun withdrawReadOnlyFolderNotifications(context: Context, vararg folders: String) {
    // What:     `vararg` takes any number of values, like `...folders`.
    // Why:      A written folder ends its own message and the one about the media library, whose place it took.
    /** The system's notification service. */
    val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
    for (folder in folders) {
        // Each notification is tagged with the fingerprint of its folder, as it was posted.
        manager.cancel(readOnlyFolderFingerprint(folder), READ_ONLY_FOLDER_NOTIFICATION_ID)
    }
}


/**
 * Takes every read-only folder notification out of the shade but the one about [kept]; null keeps none.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function withdrawReadOnlyFolderNotificationsExcept(app: App, kept: string | null): void
 * ```
 */
internal fun withdrawReadOnlyFolderNotificationsExcept(context: Context, kept: String?) {
    /** The system's notification service. */
    val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
    // What:     `kept?.let(::readOnlyFolderFingerprint)` hashes `kept` unless it is null; `::name` passes a function.
    // Why:      a posted notification carries only the fingerprint of its folder, as its tag.
    /** Tag of the notification that stays. */
    val keptTag: String? = kept?.let(::readOnlyFolderFingerprint)
    // The shade is asked, so a message posted by an earlier run of the app is found too.
    for (shown in manager.activeNotifications) {
        if (shown.id == READ_ONLY_FOLDER_NOTIFICATION_ID && shown.tag != keptTag) {
            manager.cancel(shown.tag, shown.id)
        }
    }
}

/** Runs one read-only folder notification task on the worker thread. */
private fun postReadOnlyFolderNotificationOnWorker(
    context: Context,
    folder: String,
    situation: ReadOnlyFolderSituation,
    appName: String,
    systemReason: String,
) {
    // What:     `val fingerprint` hashes the folder identity before any preference key is built.
    // Why:      The remembered state must hold no readable path; a blank folder is caught and logged here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fingerprint: string;
    // try { fingerprint = readOnlyFolderFingerprint(folder); }
    // catch (failure) { Log.w(TAG, "...", failure); return; }
    // ```
    /** Fingerprint used as the notification tag and the preference-key suffix. */
    val fingerprint: String = try {
        readOnlyFolderFingerprint(folder)
    } catch (expectedFailure: RuntimeException) {
        // What:     A refused folder identity becomes one warning with its cause and ends the task.
        // Why:      No caller waits on this worker, so an exception must not escape and be lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Log.w(TAG, "read-only folder notification not posted: the folder could not be identified", failure);
        // return;
        // ```
        Log.w(
            READ_ONLY_FOLDER_LOG_TAG,
            "read-only folder notification not posted: the folder could not be identified",
            expectedFailure,
        )
        return
    }
    // What:     `val posted` runs the shared delivery decision with Android's memory, verdict, poster and logger.
    // Why:      The pure decision checks the remembered situation, the platform verdict and both successes, so this
    //           Android layer only maps types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const posted = deliverReadOnlyFolderNotice({
    //   situation,
    //   remembered: () => SessionStore.loadReadOnlyFolderNoticeSituation(context, fingerprint),
    //   verdict: () => currentReadOnlyFolderVerdict(context, situation),
    //   noticeFor: (next) => readOnlyFolderNotice(next, appVersionName(context), appName, systemReason),
    //   post: (notice) => manager.notify(fingerprint, ID, buildReadOnlyFolderNotification(context, notice)),
    //   remember: (next) => SessionStore.saveReadOnlyFolderNoticeSituation(context, fingerprint, next),
    //   warn: (message, cause) => Log.w(TAG, message, cause),
    // });
    // ```
    /** Whether the notification was posted and its situation remembered. */
    val posted: Boolean = deliverReadOnlyFolderNotice(
        situation = situation,
        remembered = { SessionStore.loadReadOnlyFolderNoticeSituation(context, fingerprint) },
        verdict = { currentReadOnlyFolderVerdict(context, situation) },
        noticeFor = { next ->
            readOnlyFolderNotice(
                situation = next,
                versionName = appVersionName(context),
                appName = appName,
                systemReason = systemReason,
            )
        },
        post = { notice ->
            /** The system notification service that receives the notification. */
            val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
            manager.notify(
                fingerprint,
                READ_ONLY_FOLDER_NOTIFICATION_ID,
                buildReadOnlyFolderNotification(context, notice),
            )
        },
        remember = { next -> SessionStore.saveReadOnlyFolderNoticeSituation(context, fingerprint, next) },
        warn = { message, cause -> Log.w(READ_ONLY_FOLDER_LOG_TAG, message, cause) },
    )
    // What:     `if (posted) Log.i(...)` writes one success line naming only the situation.
    // Why:      A successful post leaves a trace without any folder, file or track name; a refusal already logged
    //           its one warning line inside the delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (posted) Log.i(TAG, `read-only folder notification posted situation=${situation.name}`);
    // ```
    if (posted) {
        Log.i(READ_ONLY_FOLDER_LOG_TAG, "read-only folder notification posted situation=${situation.name}")
    }
}

// What:     `internal fun ensureReadOnlyFolderChannels(context)` creates both channels when they are missing.
// Why:      Android fixes a channel's importance at creation, so the low and default messages need separate
//           channels; an existing channel keeps whatever the person set in the system settings.
//
// In TS you'd write (pseudocode):
// ```ts
// function ensureReadOnlyFolderChannels(context) {
//   const manager = context.getSystemService(NotificationManager);
//   ensure(manager, READ_ONLY_FOLDER_CHANNEL_ID, READ_ONLY_FOLDER_CHANNEL_NAME, IMPORTANCE_LOW);
//   ensure(manager, READ_ONLY_FOLDER_CHANGE_CHANNEL_ID, READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME, IMPORTANCE_DEFAULT);
// }
// ```
/**
 * Creates the steady-state low channel and the change default channel when they are missing.
 *
 * @param context any context of this app
 */
internal fun ensureReadOnlyFolderChannels(context: Context) {
    // What:     `val manager` is the system notification service that owns both channels.
    // Why:      Channel lookups and creation go through the same service instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = context.getSystemService(NotificationManager);
    // ```
    /** System notification service that owns the read-only folder channels. */
    val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
    // What:     `if (manager.getNotificationChannel(id) == null)` checks the low channel before creating it.
    // Why:      Recreating an existing channel would not change its importance and could reset a user's settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager.getNotificationChannel(READ_ONLY_FOLDER_CHANNEL_ID) == null) {
    //   manager.createNotificationChannel(new NotificationChannel(id, name, IMPORTANCE_LOW));
    // }
    // ```
    if (manager.getNotificationChannel(READ_ONLY_FOLDER_CHANNEL_ID) == null) {
        manager.createNotificationChannel(
            NotificationChannel(
                READ_ONLY_FOLDER_CHANNEL_ID,
                READ_ONLY_FOLDER_CHANNEL_NAME,
                NotificationManager.IMPORTANCE_LOW,
            ),
        )
    }
    // What:     `if (manager.getNotificationChannel(changeId) == null)` checks the change channel separately.
    // Why:      The three change messages have default importance on their own switchable channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager.getNotificationChannel(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID) == null) {
    //   manager.createNotificationChannel(new NotificationChannel(changeId, changeName, IMPORTANCE_DEFAULT));
    // }
    // ```
    if (manager.getNotificationChannel(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID) == null) {
        manager.createNotificationChannel(
            NotificationChannel(
                READ_ONLY_FOLDER_CHANGE_CHANNEL_ID,
                READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME,
                NotificationManager.IMPORTANCE_DEFAULT,
            ),
        )
    }
}

// What:     `private fun readOnlyFolderChannelId(situation)` picks the channel a situation posts on.
// Why:      One rule maps the three changes to the default channel and every steady situation to the low channel.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderChannelId(situation) {
//   return isReadOnlyFolderChangeSituation(situation)
//     ? READ_ONLY_FOLDER_CHANGE_CHANNEL_ID
//     : READ_ONLY_FOLDER_CHANNEL_ID;
// }
// ```
/** Returns the channel id that [situation] posts on. */
private fun readOnlyFolderChannelId(situation: ReadOnlyFolderSituation): String =
    if (isReadOnlyFolderChangeSituation(situation)) {
        READ_ONLY_FOLDER_CHANGE_CHANNEL_ID
    } else {
        READ_ONLY_FOLDER_CHANNEL_ID
    }

// What:     `private fun currentReadOnlyFolderVerdict(context, situation)` reads the platform switches.
// Why:      The decision itself is pure; this reads the permission, the app-wide switch and the selected channel's
//           importance after making sure both channels exist.
//
// In TS you'd write (pseudocode):
// ```ts
// function currentReadOnlyFolderVerdict(context, situation): NotificationPostVerdict {
//   ensureReadOnlyFolderChannels(context);
//   const manager = context.getSystemService(NotificationManager);
//   const channel = manager.getNotificationChannel(readOnlyFolderChannelId(situation));
//   return notificationPostVerdict(
//     SDK_INT, permission, manager.areNotificationsEnabled(), channel?.importance === IMPORTANCE_NONE);
// }
// ```
/** Returns whether the notification for [situation] can be posted right now, or the first condition that stops it. */
private fun currentReadOnlyFolderVerdict(
    context: Context,
    situation: ReadOnlyFolderSituation,
): NotificationPostVerdict {
    // What:     `ensureReadOnlyFolderChannels(context)` makes sure the selected channel exists before reading it.
    // Why:      A channel that was never created cannot be switched off, and its lookup would return null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureReadOnlyFolderChannels(context);
    // ```
    ensureReadOnlyFolderChannels(context)
    // What:     `val manager` is the system notification service that knows the switches.
    // Why:      Both the app-wide switch and the channel importance come from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = context.getSystemService(NotificationManager);
    // ```
    /** System notification service that knows the permission switches. */
    val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
    // What:     `val channel` is the selected channel as the person left it, or null when it vanished.
    // Why:      Its importance tells whether the person switched that one channel off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channel = manager.getNotificationChannel(readOnlyFolderChannelId(situation));
    // ```
    /** The selected channel, or null when the system does not return it. */
    val channel: NotificationChannel? = manager.getNotificationChannel(readOnlyFolderChannelId(situation))
    // What:     The tail expression calls the shared pure verdict with the four platform facts.
    // Why:      Permission, app switch and channel switch follow the same rules as the analysis-failure report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return notificationPostVerdict({
    //   sdkInt: Build.VERSION.SDK_INT, permissionGranted, notificationsEnabled, channelDisabled });
    // ```
    return notificationPostVerdict(
        sdkInt = Build.VERSION.SDK_INT,
        permissionGranted = ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED,
        notificationsEnabled = manager.areNotificationsEnabled(),
        channelDisabled = channel?.importance == NotificationManager.IMPORTANCE_NONE,
    )
}

// What:     `private fun appVersionName(context): String` reads the version the installed app was built as.
// Why:      D147 opens the help page at the release tag of the app's own version (`music-player-v<version>`).
//
// In TS you'd write (pseudocode):
// ```ts
// function appVersionName(context): string {
//   const info = context.packageManager.getPackageInfo(context.packageName, 0);
//   if (!info.versionName) throw new Error("the app version name is missing");
//   return info.versionName;
// }
// ```
/**
 * Returns the version name the installed app was built as.
 *
 * @param context any context of this app
 * @return the non-blank version name, such as `0.1.21`
 * @throws IllegalArgumentException when the package reports no version name
 */
internal fun appVersionName(context: Context): String {
    // What:     `val info` is the package record of this app, read with flags 0 for its version name.
    // Why:      The help URL tag must match the build the person is running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = context.packageManager.getPackageInfo(context.packageName, 0);
    // ```
    /** Package record of this app. */
    val info = context.packageManager.getPackageInfo(context.packageName, 0)
    // What:     `val version` is the reported version name or null when the package carries none.
    // Why:      A null or blank value cannot build a valid release tag, so it is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = info.versionName;
    // ```
    /** Reported version name of this app, or null when absent. */
    val version: String? = info.versionName
    // What:     `require(!version.isNullOrBlank())` throws when no usable version name exists.
    // Why:      The delivery catches this and logs one warning instead of posting a wrong help address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!version || !version.trim()) throw new Error("the app version name is missing");
    // ```
    require(!version.isNullOrBlank()) { "the app version name is missing" }
    // What:     The tail expression returns the non-null version name.
    // Why:      `readOnlyFolderNotice` needs a plain string for the release tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return version;
    // ```
    return version
}

// What:     `private fun learnMoreAction(context, helpPageUrl)` builds the single Learn more action.
// Why:      D147 gives the notification one action that opens the help page of the app's own version.
//
// In TS you'd write (pseudocode):
// ```ts
// function learnMoreAction(context, url): NotificationCompat.Action {
//   const intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
//   const pending = PendingIntent.getActivity(context, 1, intent, IMMUTABLE | UPDATE_CURRENT);
//   return new Action.Builder(icon, "Learn more", pending).build();
// }
// ```
/**
 * Returns the notification action that opens [helpPageUrl] in a browser or other view handler.
 *
 * @param context any context of this app
 * @param helpPageUrl release-pinned address of the help page
 * @return the **Learn more** action with an immutable view pending intent
 */
private fun learnMoreAction(context: Context, helpPageUrl: String): NotificationCompat.Action {
    // What:     `val intent` is an `ACTION_VIEW` intent carrying the help page's web address.
    // Why:      Tapping Learn more asks Android to open that page, not to start an app screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intent = new Intent(Intent.ACTION_VIEW, Uri.parse(helpPageUrl));
    // ```
    /** View intent for the help page address. */
    val intent: Intent = Intent(Intent.ACTION_VIEW, Uri.parse(helpPageUrl))
    // What:     `val pending` wraps the view intent as an immutable pending activity intent.
    // Why:      Notifications need a pending intent, and immutability keeps another app from filling in its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = PendingIntent.getActivity(
    //   context, 1, intent, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    // ```
    /** Immutable pending intent that opens the help page. */
    val pending = android.app.PendingIntent.getActivity(
        context,
        READ_ONLY_FOLDER_ACTION_REQUEST_CODE,
        intent,
        android.app.PendingIntent.FLAG_IMMUTABLE or android.app.PendingIntent.FLAG_UPDATE_CURRENT,
    )
    // What:     The tail expression builds the action with the app's small icon and the Learn more label.
    // Why:      The action carries the pending intent to the system notification shade.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NotificationCompat.Action.Builder(R.drawable.ic_stat_analysis, "Learn more", pending).build();
    // ```
    return NotificationCompat.Action.Builder(
        R.drawable.ic_stat_analysis,
        READ_ONLY_FOLDER_LEARN_MORE_LABEL,
        pending,
    ).build()
}

// What:     `internal fun buildReadOnlyFolderNotification(context, notice)` maps a decided notice onto Android.
// Why:      D147: the bold line is the title, the paragraph is the text shown whole, one Learn more action opens the
//           help page, tapping opens the app and closes the notification, and change situations use the default
//           channel while the others use the low channel.
//
// In TS you'd write (pseudocode):
// ```ts
// function buildReadOnlyFolderNotification(context, notice): Notification {
//   const builder = new NotificationCompat.Builder(context, channelId)
//     .setContentTitle(notice.title).setContentText(notice.body)
//     .setStyle(new BigTextStyle().bigText(notice.body))
//     .setSmallIcon(R.drawable.ic_stat_analysis)
//     .setCategory(CATEGORY_STATUS)
//     .setPriority(isChange ? PRIORITY_DEFAULT : PRIORITY_LOW)
//     .setAutoCancel(true)
//     .addAction(learnMoreAction(context, notice.helpPageUrl));
//   const openApp = openAppIntent(context);
//   if (openApp) builder.setContentIntent(openApp);
//   return builder.build();
// }
// ```
/**
 * Builds the system notification for a decided read-only folder notice.
 *
 * @param context any context of this app
 * @param notice the bold line, paragraph, change flag and help address to show
 * @return the notification, ready to post
 */
internal fun buildReadOnlyFolderNotification(context: Context, notice: ReadOnlyFolderNotice): Notification {
    // What:     `val channelId` is the channel selected by whether the notice reports one of the three changes.
    // Why:      Android reads importance from the channel, so the default change channel and the low channel are
    //           chosen here and in the verdict from the same notice flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channelId = notice.isChange ? READ_ONLY_FOLDER_CHANGE_CHANNEL_ID : READ_ONLY_FOLDER_CHANNEL_ID;
    // ```
    /** Channel the notification posts on. */
    val channelId: String = if (notice.isChange) {
        READ_ONLY_FOLDER_CHANGE_CHANNEL_ID
    } else {
        READ_ONLY_FOLDER_CHANNEL_ID
    }
    // What:     `val builder` starts on [channelId] and sets the title, text, expanded style, icon, category,
    //           priority and auto-cancel.
    // Why:      BigTextStyle shows the whole paragraph expanded, status category marks information rather than a
    //           fault, auto-cancel closes the notification when tapped, and the priority matches the channel weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = new NotificationCompat.Builder(context, channelId)
    //   .setContentTitle(notice.title)
    //   .setContentText(notice.body)
    //   .setStyle(new NotificationCompat.BigTextStyle().bigText(notice.body))
    //   .setSmallIcon(R.drawable.ic_stat_analysis)
    //   .setCategory(NotificationCompat.CATEGORY_STATUS)
    //   .setPriority(notice.isChange ? NotificationCompat.PRIORITY_DEFAULT : NotificationCompat.PRIORITY_LOW)
    //   .setAutoCancel(true);
    // ```
    /** Builder carrying every part of the read-only folder notification. */
    val builder: NotificationCompat.Builder = NotificationCompat.Builder(context, channelId)
        .setContentTitle(notice.title)
        .setContentText(notice.body)
        .setStyle(NotificationCompat.BigTextStyle().bigText(notice.body))
        .setSmallIcon(R.drawable.ic_stat_analysis)
        .setCategory(NotificationCompat.CATEGORY_STATUS)
        .setPriority(
            if (notice.isChange) {
                NotificationCompat.PRIORITY_DEFAULT
            } else {
                NotificationCompat.PRIORITY_LOW
            },
        )
        .setAutoCancel(true)
    // What:     `openAppIntent(context)?.let { ... }` attaches the app-opening tap target when the launcher exists.
    // Why:      Tapping the notification opens the app and `setAutoCancel(true)` closes the notification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const openApp = openAppIntent(context);
    // if (openApp !== null) builder.setContentIntent(openApp);
    // ```
    openAppIntent(context)?.let { openApp -> builder.setContentIntent(openApp) }
    // What:     `.addAction(learnMoreAction(context, notice.helpPageUrl))` attaches the single Learn more action.
    // Why:      D147 gives the notification exactly that one action.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // builder.addAction(learnMoreAction(context, notice.helpPageUrl));
    // ```
    builder.addAction(learnMoreAction(context, notice.helpPageUrl))
    // What:     The tail expression builds the notification and returns it to the poster.
    // Why:      The system notification service receives a complete notification object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return builder.build();
    // ```
    return builder.build()
}
