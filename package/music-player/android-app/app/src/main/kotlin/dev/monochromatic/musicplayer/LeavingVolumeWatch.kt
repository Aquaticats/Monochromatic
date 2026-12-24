// Hears the system announce that a card or drive is leaving, on a thread of its own.
//
// Both ways the system has of saying it are listened to, and whichever comes first counts: the media broadcasts, and
// from Android 11 `StorageManager`'s volume callback. Neither runs on the main thread, which may be busy, and both
// are registered for the life of the process, so they work with the app in the background.

package dev.monochromatic.musicplayer

// The Android types: the broadcast and its filter, the receiver, a thread with a queue of its own, and the list of
// volumes. In TS terms these are the platform's event emitter and a worker.
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import android.os.Environment
import android.os.Handler
import android.os.HandlerThread
import android.os.storage.StorageManager
import android.os.storage.StorageVolume
import android.util.Log
import androidx.core.content.ContextCompat

/** Log tag of the watch. */
private const val WATCH_TAG: String = "LeavingVolume"

/** Folder under which Android mounts each removable volume for apps. */
private const val MOUNT_PARENT: String = "/storage"

/**
 * Milliseconds after an announcement at which the files are closed again: a measuring that was just opening its
 * file gets it after the first pass. All lie within the time the system leaves.
 */
private val CLOSE_AGAIN_MS: LongArray = longArrayOf(100L, 200L, 350L, 500L)

/** Milliseconds after an announcement at which a volume that is still mounted counts as not ejected after all. */
private val STILL_THERE_MS: LongArray = longArrayOf(3_000L, 10_000L)

/**
 * Starts hearing the announcements and feeds them to [LeavingVolumes].
 *
 * @return what to call when the volume service interrupts the process, from any thread
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function startLeavingVolumeWatch(app: App): () => void
 * ```
 */
internal fun startLeavingVolumeWatch(context: Context): () -> Unit {
    // What:     a thread with its own queue of work; `apply { start() }` starts it and answers the thread itself.
    // Why:      announcements are handled while the main thread is busy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worker = new Worker(...);
    // ```
    /** The thread every announcement is handled on. */
    val thread = HandlerThread("leaving-volumes").apply { start() }
    // What:     `Handler` posts work onto that thread's queue, now or later.
    // Why:      the repeated closing and the later check are timed with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const post = (fn, ms) => setTimeout(fn, ms); // on the worker
    // ```
    /** Runs work on that thread. */
    val handler = Handler(thread.looper)
    /** The system's list of volumes. */
    val storage: StorageManager = context.getSystemService(StorageManager::class.java)
    // `object : X() { ... }` is a one-off instance of a class, like an object literal with a method.
    // What:     a one-off object that receives system-wide events.
    // Why:      the media broadcasts are one of the two announcements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const receiver = { onReceive(intent) {} };
    // ```
    /** Hears the media broadcasts. */
    val receiver: BroadcastReceiver = object : BroadcastReceiver() {
        /** Handles one broadcast about a volume. */
        override fun onReceive(received: Context?, intent: Intent?) {
            /** Mount folder the broadcast is about, sent as a file address. */
            val folder: String = intent?.data?.path ?: return
            when (intent.action) {
                Intent.ACTION_MEDIA_MOUNTED -> LeavingVolumes.mounted(folder)
                Intent.ACTION_MEDIA_EJECT -> announced(handler, storage, folder)
                else -> LeavingVolumes.gone(folder)
            }
        }
    }
    // What:     `apply { ... }` runs the block on the new object and answers that object.
    // Why:      the receiver is told only these events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = new Set(["eject", "unmounted", "mounted"]);
    // ```
    /** The broadcasts listened to. */
    val filter = IntentFilter().apply {
        addAction(Intent.ACTION_MEDIA_EJECT)
        addAction(Intent.ACTION_MEDIA_UNMOUNTED)
        addAction(Intent.ACTION_MEDIA_BAD_REMOVAL)
        addAction(Intent.ACTION_MEDIA_REMOVED)
        addAction(Intent.ACTION_MEDIA_MOUNTED)
        // These broadcasts carry a file address, and a filter without the scheme never matches them.
        addDataScheme("file")
    }
    // What:     subscribes the receiver on the given thread; `RECEIVER_NOT_EXPORTED` refuses events from other apps.
    // Why:      the system's own broadcasts still arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // emitter.on("media", receiver.onReceive);
    // ```
    ContextCompat.registerReceiver(context, receiver, filter, null, handler, ContextCompat.RECEIVER_NOT_EXPORTED)
    // What:     asks for the Android version (R is 11).
    // Why:      the volume callback does not exist before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (androidVersion >= 11) {
    // ```
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        storage.registerStorageVolumeCallback(
            { work -> handler.post(work) },
            object : StorageManager.StorageVolumeCallback() {
                /** Handles one change of a volume's state. */
                override fun onStateChanged(volume: StorageVolume) {
                    /** The volume's mount folder, or nothing for the phone's own storage. */
                    val folder: String = mountFolderOf(volume) ?: return
                    when (volume.state) {
                        Environment.MEDIA_MOUNTED, Environment.MEDIA_MOUNTED_READ_ONLY ->
                            LeavingVolumes.mounted(folder)
                        Environment.MEDIA_CHECKING -> Unit
                        Environment.MEDIA_EJECTING -> announced(handler, storage, folder)
                        else -> LeavingVolumes.gone(folder)
                    }
                }
            },
        )
    }
    // What:     `{ ... }` as the last line is the function's answer: an arrow function, which hands the work to the
    //           watch's thread.
    // Why:      an interrupt is handled in the same place as an announcement, one after the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return () => worker.postMessage(() => interrupted(handler, storage));
    // ```
    return { handler.post { interrupted(handler, storage) } }
}

/**
 * Android's volume service interrupted the process: it is taking a volume away whose files the process holds, which
 * can come before the announcement. Which volume is not said, so every removable one that is mounted or being
 * ejected is treated as announced; one that stays is found still mounted later and everything on it goes on.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function interrupted(handler: Handler, storage: StorageManager): void
 * ```
 */
internal fun interrupted(handler: Handler, storage: StorageManager) {
    // What:     `filter` keeps the volumes the test holds for, `mapNotNull` turns each into its folder and drops the
    //           ones without; `::mountFolderOf` names the function without calling it.
    // Why:      the phone's own storage is never taken away, and a volume that has left holds no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = storage.volumes.filter(isThere).map(mountFolderOf).filter(Boolean);
    // ```
    /** Mount folders of the removable volumes that are there. */
    val folders: List<String> = storage.storageVolumes
        .filter { volume -> isMounted(volume) || volume.state == Environment.MEDIA_EJECTING }
        .mapNotNull(::mountFolderOf)
    Log.i(WATCH_TAG, "interrupted by the volume service; volumes taken as leaving=${folders.size}")
    for (folder in folders) {
        announced(handler, storage, folder)
    }
}

/**
 * Takes the interrupt of the volume service and calls [heard] on a thread of its own for each one. Nothing is
 * started where the signal cannot be taken.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function startInterruptWatch(heard: () => void, take = native.take, next = native.next): void
 * ```
 */
internal fun startInterruptWatch(
    heard: () -> Unit,
    take: () -> Boolean = NativeBridge::nativeTakeInterrupts,
    next: () -> Boolean = NativeBridge::nativeWaitForInterrupt,
) {
    if (!take()) {
        return
    }
    // What:     a thread running the arrow function; `isDaemon` lets the process end while it waits.
    // Why:      waiting for the signal blocks, so it needs a thread that does nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (async () => { while (await next()) heard(); })();
    // ```
    Thread(
        {
            while (next()) {
                heard()
            }
        },
        "volume-interrupt",
    ).apply { isDaemon = true }.start()
}

/** Where a removable volume is mounted for apps, or null for the phone's own storage and a volume without a name. */
private fun mountFolderOf(volume: StorageVolume): String? {
    if (volume.isPrimary) {
        return null
    }
    // What:     `?.let { }` runs the block only when the value is there, else answers null; `"$a/$b"` is a template
    //           string.
    // Why:      a volume without a name has no mount folder to match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return volume.uuid ? `${MOUNT_PARENT}/${volume.uuid}` : null;
    // ```
    return volume.uuid?.let { name -> "$MOUNT_PARENT/$name" }
}

/** Closes the files at once, again shortly, and later asks whether the volume left at all. */
private fun announced(handler: Handler, storage: StorageManager, folder: String) {
    /** Whether this announcement is the first one for the volume. */
    val first: Boolean = !LeavingVolumes.isLeaving(folder)
    if (!first) {
        LeavingVolumes.leaving(folder)
        return
    }
    // The later passes are queued before the first one, so their delays run from the announcement and not from the
    // end of its wait for the main thread.
    // What:     a loop over the delays; each posts an arrow function to run later.
    // Why:      a file opened just after the first pass is closed by a later one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ms of CLOSE_AGAIN_MS) setTimeout(() => closeAgain(folder), ms);
    // ```
    for (delay in CLOSE_AGAIN_MS) {
        handler.postDelayed({
            if (LeavingVolumes.isLeaving(folder)) {
                LeavingVolumes.closeFiles(folder)
            }
        }, delay)
    }
    Log.i(WATCH_TAG, "a volume is leaving; files being closed=${LeavingVolumes.leaving(folder)}")
    for (delay in STILL_THERE_MS) {
        handler.postDelayed({
            if (LeavingVolumes.isLeaving(folder) && stillMounted(storage, folder)) {
                Log.i(WATCH_TAG, "the volume is still mounted; everything goes on")
                LeavingVolumes.mounted(folder)
            }
        }, delay)
    }
}

/** Whether the system lists the volume mounted at [folder] as mounted. */
private fun stillMounted(storage: StorageManager, folder: String): Boolean =
    // What:     `any` is `Array.some`.
    // Why:      a volume still mounted seconds later was never ejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // volumes.some(v => mountFolderOf(v) === folder && v.state === "mounted")
    // ```
    storage.storageVolumes.any { volume ->
        mountFolderOf(volume) == folder && isMounted(volume)
    }

/** Whether [volume] is mounted, for writing or for reading alone. */
private fun isMounted(volume: StorageVolume): Boolean =
    volume.state == Environment.MEDIA_MOUNTED || volume.state == Environment.MEDIA_MOUNTED_READ_ONLY
