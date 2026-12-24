// Which cards and drives are on their way out, and what is done about each.
//
// Android ends a process that still holds a file on a volume when its volume service takes the volume away, and
// about two thirds of a second lie between the announcement and that. This file holds the rules; it has no Android
// types, so a JVM test drives it. `LeavingVolumeWatch` is the part that hears the system.

package dev.monochromatic.musicplayer

// What:     brings in Java's map that several threads may read and change at once.
// Why:      the watch's thread and the main thread both ask which volumes are leaving.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a Map (one thread, so nothing to import)
// ```
import java.util.concurrent.ConcurrentHashMap
// What:     brings in a list that copies itself on every change.
// Why:      a listener may be removed while the list is being walked.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: [...listeners].forEach(...)
// ```
import java.util.concurrent.CopyOnWriteArrayList
// What:     brings in a counter one thread waits on until another counts it down to zero.
// Why:      the watch's thread waits, for a bounded time, until the main thread has paused.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: await Promise.race([done, sleep(ms)])
// ```
import java.util.concurrent.CountDownLatch
// What:     brings in the list of time units; here `MILLISECONDS`.
// Why:      the wait names the unit of its bound.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: setTimeout takes milliseconds
// ```
import java.util.concurrent.TimeUnit

/**
 * Longest wait, in milliseconds, for the thread that pauses the player before a leaving volume's files are closed.
 * Android leaves about two thirds of a second from the announcement until it ends a process that still holds a file
 * (measured; see the top of this file), so this takes less than a third of it and closing keeps the rest.
 */
internal const val PAUSE_BEFORE_CLOSE_MS: Long = 200L

// What:     `fun runAndWait(post: (() -> Unit) -> Unit, work: () -> Unit): Boolean` takes a function that queues an
//           arrow function somewhere, and the work to queue; `Boolean` says whether it ran in time.
// Why:      what a leaving listener does on another thread has to be over before the files are closed, and a busy
//           thread must not keep them open until Android ends the process.
//
// In TS you'd write (pseudocode):
// ```ts
// const runAndWait = (post, work) => Promise.race([new Promise(done => post(() => { work(); done(); })), sleep(200)]);
// ```
/**
 * Queues [work] through [post] and waits for it, at most [PAUSE_BEFORE_CLOSE_MS].
 *
 * @return whether it was over in time; when not, it still runs later
 */
internal fun runAndWait(post: (() -> Unit) -> Unit, work: () -> Unit): Boolean {
    /** Counted down once when the work is over. */
    val done = CountDownLatch(1)
    post {
        work()
        done.countDown()
    }
    return done.await(PAUSE_BEFORE_CLOSE_MS, TimeUnit.MILLISECONDS)
}

// What:     `internal interface` declares a set of methods, visible inside this app only.
// Why:      the playback service implements it and a test stands in for it.
//
// In TS you'd write (pseudocode):
// ```ts
// interface LeavingVolumeListener { leaving(f: string): void; returned(f: string, ejected: boolean): void }
// ```
/**
 * Is told when a volume leaves and returns.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type LeavingVolumeListener = { leaving(folder: string): void; returned(folder: string, ejected: boolean): void };
 * ```
 */
internal interface LeavingVolumeListener {
    /**
     * The volume mounted at [folder] was announced as leaving. Its files are closed once this returns, so work
     * handed to another thread is waited for, with a bound.
     */
    fun leaving(folder: String)

    /** The volume at [folder] is mounted: [ejected] says whether it was gone, or the eject did not happen. */
    fun returned(folder: String, ejected: Boolean)
}

// What:     `object` declares a class with exactly one instance, made on first use.
// Why:      all parts of the process must agree on which volumes are leaving.
//
// In TS you'd write (pseudocode):
// ```ts
// export const LeavingVolumes = { /* the members below */ };
// ```
/**
 * The volumes that are leaving or gone. Safe to call from any thread.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const leavingVolumes = new LeavingVolumes();
 * ```
 */
internal object LeavingVolumes {
    /** Mount folders announced as leaving, each with whether the volume has really gone. */
    private val away: MutableMap<String, Boolean> = ConcurrentHashMap()

    /** How often each volume, by the last part of its mount folder, was announced as leaving. */
    private val departures: MutableMap<String, Long> = ConcurrentHashMap()

    /** Who is told; a list that may change while it is walked. */
    private val listeners: CopyOnWriteArrayList<LeavingVolumeListener> = CopyOnWriteArrayList()

    // What:     a changeable field holding a function from a folder to a count; `@Volatile` makes a change visible to
    //           other threads.
    // Why:      a test counts the calls instead of running native code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeFiles: (folder: string) => number = nativeCloseFilesUnder;
    // ```
    /** Closes this process's files under a folder; the native call unless a test watches it. */
    @Volatile
    var closeFiles: (String) -> Int = { folder -> NativeBridge.nativeCloseFilesUnder(folder) }

    /** Starts telling [listener]. */
    fun add(listener: LeavingVolumeListener) {
        listeners.add(listener)
    }

    /** Stops telling [listener]. */
    fun remove(listener: LeavingVolumeListener) {
        listeners.remove(listener)
    }

    // What:     `fun` is a function; `: Int` is a 32-bit whole number it answers (not `Long`, which the native side
    //           does not return).
    // Why:      one entry both announcements go through, so the listeners hear it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // leaving(folder: string): number
    // ```
    /**
     * The volume at [folder] is leaving: the listeners are told once, and its files are closed. A second
     * announcement only closes again, which takes what was opened meanwhile.
     *
     * @return how many files were being closed
     */
    fun leaving(folder: String): Int {
        // `putIfAbsent` stores only when nothing is there and answers what was there, so two threads cannot both
        // be first.
        if (away.putIfAbsent(folder, false) == null) {
            // What:     `merge` adds 1 to the stored count, or stores 1; `Long::plus` names the adding function, `1L`
            //           is a 64-bit 1.
            // Why:      the count is compared around a measuring.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // departures.set(name, (departures.get(name) ?? 0) + 1);
            // ```
            departures.merge(nameOf(folder), 1L, Long::plus)
            // What:     `{ x -> ... }` is an arrow function.
            // Why:      everyone is told before any file is closed, so the player can read its place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // listeners.forEach(l => l.leaving(folder));
            // ```
            listeners.forEach { listener -> listener.leaving(folder) }
        }
        return closeFiles(folder)
    }

    /** The volume at [folder] is no longer mounted. */
    fun gone(folder: String) {
        leaving(folder)
        away[folder] = true
    }

    /** The volume at [folder] is mounted; nothing happens unless it had been announced as leaving. */
    fun mounted(folder: String) {
        // What:     `remove` answers the old value or null; `?: return` leaves the function on null.
        // Why:      only a volume that was announced has something to bring back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ejected = away.get(folder); if (ejected === undefined) return; away.delete(folder);
        // ```
        /** Whether it had really gone, or null when it was never announced. */
        val ejected: Boolean = away.remove(folder) ?: return
        listeners.forEach { listener -> listener.returned(folder, ejected) }
    }

    /** Whether the volume at [folder] is announced as leaving or gone. */
    fun isLeaving(folder: String): Boolean = away.containsKey(folder)

    /** Whether the track at [uri] lies on a volume that is leaving or gone. */
    fun isAway(uri: String): Boolean = away.keys.any { folder -> liesOn(uri, folder) }

    /**
     * How often the volume of [uri] has been announced as leaving. Two equal answers around a piece of work say
     * that no announcement fell into it.
     */
    fun departuresOf(uri: String): Long =
        // What:     `sumOf` adds up what the arrow function answers for each entry; `0L` is a 64-bit zero.
        // Why:      an address may be matched by the volume's name in either form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...departures].reduce((n, [name, count]) => n + (names(uri, name) ? count : 0), 0)
        // ```
        departures.entries.sumOf { (name, count) -> if (names(uri, name)) count else 0L }

    /** Whether the track address [uri] names the volume mounted at [folder]. */
    fun liesOn(uri: String, folder: String): Boolean = uri.startsWith("$folder/") || names(uri, nameOf(folder))

    /** The last part of a mount folder, which is the name the providers give the volume. */
    private fun nameOf(folder: String): String = folder.substringAfterLast('/')

    /** Whether a chosen-folder or media-library address is of the volume [name]. */
    private fun names(uri: String, name: String): Boolean =
        // A folder's document address holds the volume before an encoded colon; the media library names it first.
        uri.contains("/document/$name%3A", ignoreCase = true) ||
            uri.startsWith("content://media/$name/", ignoreCase = true)

    /** Forgets every volume and listener, so a test starts from nothing. */
    fun resetForTests() {
        away.clear()
        departures.clear()
        listeners.clear()
        closeFiles = { folder -> NativeBridge.nativeCloseFilesUnder(folder) }
    }
}
