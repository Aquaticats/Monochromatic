// Which cards and drives are on their way out, and what is done about each.
//
// Android ends a process that still holds a file on a volume when its volume service takes the volume away, and
// about two thirds of a second lie between the announcement and that. This file holds the rules; it has no Android
// types, so a JVM test drives it. `LeavingVolumeWatch` is the part that hears the system.

package dev.monochromatic.musicplayer

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList

/**
 * Is told when a volume leaves and returns.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type LeavingVolumeListener = { leaving(folder: string): void; returned(folder: string, ejected: boolean): void };
 * ```
 */
internal interface LeavingVolumeListener {
    /** The volume mounted at [folder] was announced as leaving. Called before its files are closed. */
    fun leaving(folder: String)

    /** The volume at [folder] is mounted: [ejected] says whether it was gone, or the eject did not happen. */
    fun returned(folder: String, ejected: Boolean)
}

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
            departures.merge(nameOf(folder), 1L, Long::plus)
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
