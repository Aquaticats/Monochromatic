package dev.monochromatic.musicplayer

// What:     `import` makes a name of another package usable here without its full path.
// Why:      the addresses kept here are the one string held for each track.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures
// What:     the imports bring in Kotlin's coroutine "promise" type and a helper to make one.
// Why:      measuring waits for the folder's answer without holding a thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Promise.
// ```
import kotlinx.coroutines.CompletableDeferred

/**
 * Where the levels of a folder belong right now.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type MusicFolderPlace = 'asking' | 'file' | 'private' | 'gone';
 * ```
 */
internal enum class MusicFolderPlace {
    /** The first look at the folder is not answered yet, so nothing is measured. */
    ASKING,

    /** The folder's file is the only place for levels. */
    FILE,

    /** The folder cannot be opened or written, so the private cache is the place. */
    PRIVATE,

    /** Another folder was chosen meanwhile, so what waited is no longer wanted. */
    GONE,
}

// What:     `internal class KnownTrack(...)` declares a class. Its parameters may be null (`?`) and
//           are not fields themselves: the two `private val ...Held` lines store them as plain
//           numbers, `Float` (32-bit) and `Double` (64-bit), with `NaN` standing for none. A
//           `Float?` field would be a reference to a separate object for every value.
// Why:      one of these is held for every track of the library, up to three such objects each.
//           `equals` and `hashCode` are written out because a plain class compares identity only.
//
// In TS you'd write (pseudocode):
// ```ts
// type KnownTrack = {
//   readonly gain?: number; readonly kind: number; readonly peak?: number; readonly seconds?: number;
// };
// ```
/**
 * What the folder's file holds about one track.
 *
 * @param gain level to play at, or null while unmeasured
 * @param kind how the level was found: 0 is an estimate, others a whole measurement
 * @param peak measured true peak as a linear amplitude
 * @param seconds length of the track
 */
internal class KnownTrack(
    gain: Float? = null,
    val kind: Byte = 0,
    peak: Float? = null,
    seconds: Double? = null,
) {
    // What:     `?:` supplies the right side when the left is null; `Float.NaN` is "not a number".
    // Why:      store "none" without an object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gainHeld = gain ?? NaN;
    // ```
    /** Level to play at, or NaN for none. */
    private val gainHeld: Float = gain ?: Float.NaN

    /** Peak, or NaN for none. */
    private val peakHeld: Float = peak ?: Float.NaN

    /** Length, or NaN for none. */
    private val secondsHeld: Double = seconds ?: Double.NaN

    // What:     `val name: Float? get() = ...` is a read-only property computed at every read;
    //           `takeUnless { it.isNaN() }` answers null when the number is NaN.
    // Why:      callers keep seeing a value that may be missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get gain() { return Number.isNaN(this.gainHeld) ? undefined : this.gainHeld; }
    // ```
    /** Level to play at, or null while unmeasured. */
    val gain: Float? get() = gainHeld.takeUnless { it.isNaN() }

    /** Measured true peak as a linear amplitude, or null. */
    val peak: Float? get() = peakHeld.takeUnless { it.isNaN() }

    /** Length of the track, or null. */
    val seconds: Double? get() = secondsHeld.takeUnless { it.isNaN() }

    // What:     `override fun equals(other: Any?)` decides what `==` answers. `Any?` is TS's
    //           `unknown`, `is` checks the type. `.equals` on two numbers holds NaN equal to NaN.
    // Why:      an answer is compared with what was known, to tell which rows changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // equals(other: unknown): boolean { return other instanceof KnownTrack && sameFields(this, other); }
    // ```
    /** Equal when every value is. */
    override fun equals(other: Any?): Boolean =
        other is KnownTrack && kind == other.kind && gainHeld.equals(other.gainHeld) &&
            peakHeld.equals(other.peakHeld) && secondsHeld.equals(other.secondsHeld)

    // What:     `hashCode` is the number maps file a value under; equal values must answer the same.
    // Why:      required beside `equals`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS maps have no user-defined hashing.
    // ```
    /** Agrees with [equals]. */
    override fun hashCode(): Int = listOf(gainHeld, kind, peakHeld, secondsHeld).hashCode()

    /** Names every value, for a failed assertion to show. */
    override fun toString(): String = "KnownTrack(gain=$gain, kind=$kind, peak=$peak, seconds=$seconds)"
}

/** Kind byte of an estimate, which the measuring service replaces with a whole measurement. */
internal const val ESTIMATE_KIND: Byte = 0

/**
 * How many tracks of an answer are applied while the lock is held once. An answer can name every track of the
 * library, as the first look at a new one does, and the main thread takes the lock for each screen of rows.
 */
private const val APPLIED_AT_ONCE: Int = 256

/**
 * What one process knows about the chosen folder's file, and who waits for it.
 *
 * Every function only takes a short lock and returns, so the main thread and the cache's actor never wait for the
 * folder. No lock is held while a whole library is gone through. Only [await] waits, and it suspends a coroutine
 * instead of holding a thread.
 *
 * @param later runs a callback away from the caller's thread and lock
 */
internal class MusicFolderKnownLevels(
    private val later: (() -> Unit) -> Unit = { action -> Thread(action, "music-folder-known").start() },
) {
    /** One caller of [await]. */
    private class Waiter(
        val folder: String,
        val uri: String?,
        val answer: CompletableDeferred<MusicFolderPlace> = CompletableDeferred(),
    )

    /** Guards every field below. */
    private val lock: Any = Any()

    /** Folder the owner holds, or null. */
    private var folder: String? = null

    /** Where [folder]'s levels belong. */
    private var place: MusicFolderPlace = MusicFolderPlace.ASKING

    /** Whether the folder's file was read. */
    private var read: Boolean = false

    /** Looks sent to the folder's library. */
    private var looksSent: Int = 0

    /** Looks it answered. */
    private var looksAnswered: Int = 0

    /** What the library's answers said so far, by track address: the opening's list, changed by each later one. */
    private var reported: MutableMap<String, KnownTrack> = HashMap()

    /** How often a folder was switched, which tells an answer of an earlier opening from one of this opening. */
    private var switches: Int = 0

    /** Levels measured here that no report has shown yet. */
    private val local: MutableMap<String, KnownTrack> = HashMap()

    /** Rows that asked before the file was read, to be read again once it is. */
    private val askedEarly: MutableSet<String> = HashSet()

    /** Callers of [await] still waiting. */
    private val waiters: MutableList<Waiter> = ArrayList()

    /** Actions to run at the first answer, one for each folder. */
    private val atAnswer: MutableMap<String, () -> Unit> = HashMap()

    /** Told the folder whose levels now belong in the private cache. */
    var becamePrivate: (String) -> Unit = {}

    /** Told the tracks whose level or length changed. */
    var changed: (List<String>) -> Unit = {}

    /** Forgets everything about the earlier folder; [next] is null without a chosen folder. */
    fun switched(next: String?) {
        synchronized(lock) {
            /** Folder held until now. */
            val previous: String? = folder
            folder = next
            place = MusicFolderPlace.ASKING
            read = false
            looksSent = 0
            looksAnswered = 0
            switches += 1
            // A new map instead of emptying the old one, which would go through the whole library.
            reported = HashMap()
            local.clear()
            askedEarly.clear()
            if (previous != null) {
                atAnswer.remove(previous)
                // `filter` and `forEach` are TS's array methods; `it` is the one argument.
                waiters.filter { it.folder == previous }.forEach { it.answer.complete(MusicFolderPlace.GONE) }
                waiters.removeAll { it.folder == previous }
            }
        }
    }

    /** Notes that a look was sent to [looked]'s library. */
    fun lookSent(looked: String) {
        synchronized(lock) {
            if (looked == folder) {
                looksSent += 1
            }
        }
    }

    /** Notes rows of [uris] that got no answer because the file was not read yet. */
    fun readAgain(asked: String, uris: List<String>) {
        synchronized(lock) {
            if (asked == folder && !read) {
                askedEarly.addAll(uris)
            }
        }
    }

    /** How often a folder was switched so far. */
    fun switches(): Int = synchronized(lock) { switches }

    /** Whether an answer of [from], read at [ticket] switches, is still wanted. Called with [lock] held. */
    private fun wanted(from: String, ticket: Int?): Boolean =
        from == folder && (ticket == null || ticket == switches)

    /**
     * Takes the answer of opening [opened], the one answer that holds the whole list; a library that could not be
     * opened leaves the private cache.
     *
     * @param ticket what [switches] answered when the answer was read, or null when the caller cannot be late
     */
    fun opened(opened: String, tracks: Map<String, KnownTrack>, failed: Boolean, ticket: Int? = null) {
        if (failed) {
            ended(opened)
            return
        }
        // Both copies go through the whole list, so they are made before the lock is taken.
        /** The map the later answers change. */
        val opening: MutableMap<String, KnownTrack> = HashMap()
        // What:     `for ((uri, track) in tracks)` walks the map's entries, naming each key and value.
        // Why:      the caller built these addresses anew; the map keeps the string already held for
        //           each track. Before the lock, so the main thread does not wait for the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [uri, track] of tracks) opening.set(sharedUri(uri), track);
        // ```
        for ((uri, track) in tracks) {
            opening[TrackSignatures.sharedUri(uri)] = track
        }
        /** Rows to read again. */
        val rows: List<String> = ArrayList(opening.keys)
        synchronized(lock) {
            if (!wanted(opened, ticket)) {
                return
            }
            read = true
            reported = opening
            local.keys.removeAll { uri -> opening[uri]?.gain != null }
            tellChanged(rows)
            wake()
        }
    }

    /**
     * Takes the answer to a look or a write, which holds changes only.
     *
     * @param tracks what is known now of each track the answer names; an empty [KnownTrack] says nothing is
     * @param gone tracks whose level no longer counts
     * @param looked whether it answers a look
     * @param failed whether a write failed
     * @param worked whether records were written
     * @param ticket what [switches] answered when the answer was read, or null when the caller cannot be late
     */
    fun answered(
        answered: String,
        tracks: Map<String, KnownTrack>,
        gone: List<String>,
        looked: Boolean,
        failed: Boolean,
        worked: Boolean,
        ticket: Int? = null,
    ) {
        /** Rows whose facts differ from before. */
        val differing: MutableList<String> = ArrayList(gone)
        // `chunked` cuts the list into pieces; the lock is taken anew for each.
        for (part in gone.chunked(APPLIED_AT_ONCE)) {
            synchronized(lock) {
                if (!wanted(answered, ticket)) {
                    return
                }
                for (uri in part) {
                    local.remove(uri)
                }
            }
        }
        for (part in tracks.entries.chunked(APPLIED_AT_ONCE)) {
            synchronized(lock) {
                if (!wanted(answered, ticket)) {
                    return
                }
                for ((uri, track) in part) {
                    /** What was known of the track, nothing being an empty record. */
                    val before: KnownTrack = reported[uri] ?: KnownTrack()
                    if (track == KnownTrack()) {
                        reported.remove(uri)
                    } else {
                        // A key already there stays; a new one is the string already held for the track.
                        reported[TrackSignatures.sharedUri(uri)] = track
                    }
                    if (track.gain != null) {
                        local.remove(uri)
                    }
                    if (track != before) {
                        differing.add(uri)
                    }
                }
            }
        }
        synchronized(lock) {
            if (!wanted(answered, ticket)) {
                return
            }
            read = true
            if (looked) {
                looksAnswered += 1
            }
            if (failed) {
                if (place != MusicFolderPlace.PRIVATE) {
                    place = MusicFolderPlace.PRIVATE
                    later { becamePrivate(answered) }
                }
            } else if (worked && place == MusicFolderPlace.PRIVATE) {
                place = MusicFolderPlace.FILE
            } else if (looked && place == MusicFolderPlace.ASKING) {
                place = MusicFolderPlace.FILE
            }
            tellChanged(differing)
            wake()
        }
    }

    /** Takes the end of [ended]'s library: no answer will come, so measuring goes to the private cache. */
    fun ended(ended: String) {
        synchronized(lock) {
            if (ended != folder) {
                return
            }
            if (place != MusicFolderPlace.PRIVATE) {
                place = MusicFolderPlace.PRIVATE
                later { becamePrivate(ended) }
            }
            tellChanged(emptyList())
            wake()
        }
    }

    /** Tells which rows to read again, with those that asked too early. Called with [lock] held. */
    private fun tellChanged(differing: List<String>) {
        /** Rows that asked too early. */
        val early: List<String> = ArrayList(askedEarly)
        askedEarly.clear()
        if (differing.isNotEmpty() || early.isNotEmpty()) {
            // Each row once; joining them goes through them all, so it happens without the lock.
            later { changed((differing + early).distinct()) }
        }
    }

    /** Completes every waiter and action whose answer is there. Called with [lock] held. */
    private fun wake() {
        /** Folder held now. */
        val current: String = folder ?: return
        for (waiter in waiters.filter { it.folder == current && ready(it.uri) }) {
            waiter.answer.complete(place)
            waiters.remove(waiter)
        }
        if (ready(null)) {
            atAnswer.remove(current)?.let { action -> later(action) }
        }
    }

    /** Whether a caller asking about [uri] can go on. Called with [lock] held. */
    private fun ready(uri: String?): Boolean =
        place == MusicFolderPlace.PRIVATE ||
            (place == MusicFolderPlace.FILE && looksAnswered >= looksSent) ||
            (uri != null && trackLocked(uri)?.gain != null)

    /** The facts of [uri]; called with [lock] held. */
    private fun trackLocked(uri: String): KnownTrack? = local[uri] ?: reported[uri]

    /** What the file holds about [uri], or null. */
    fun trackOf(uri: String): KnownTrack? = synchronized(lock) { trackLocked(uri) }

    /** Whether [uri] needs no whole measurement. */
    fun measuredWhole(uri: String): Boolean {
        /** Facts of the track, when there are any. */
        val track: KnownTrack = trackOf(uri) ?: return false
        return track.gain != null && track.kind != ESTIMATE_KIND
    }

    /** Notes a level measured here, so that it is known before its write. */
    fun measured(uri: String, track: KnownTrack) {
        synchronized(lock) { local[uri] = track }
    }

    /** Where [asked]'s levels belong; a folder the owner has not opened yet is still asking. */
    fun placeOf(asked: String): MusicFolderPlace =
        synchronized(lock) { if (asked == folder) place else MusicFolderPlace.ASKING }

    /** Whether [asked]'s file was read, or never will be. */
    fun wasRead(asked: String): Boolean =
        synchronized(lock) { asked == folder && (read || place == MusicFolderPlace.PRIVATE) }

    /**
     * Waits until [asked]'s first and latest look are answered, or until [uri] has a level.
     *
     * `suspend` marks an async function; `await()` is TS's `await`.
     */
    suspend fun await(asked: String, uri: String? = null): MusicFolderPlace {
        /** This call's place in the waiting list. */
        val waiter = Waiter(asked, uri)
        synchronized(lock) {
            if (asked == folder && ready(uri)) {
                return place
            }
            waiters.add(waiter)
        }
        try {
            return waiter.answer.await()
        } finally {
            synchronized(lock) { waiters.remove(waiter) }
        }
    }

    /** Runs [action] once [asked]'s looks are answered; a later call for the same folder replaces it. */
    fun atFirstAnswer(asked: String, action: () -> Unit) {
        synchronized(lock) {
            if (asked == folder && ready(null)) {
                later(action)
            } else {
                atAnswer[asked] = action
            }
        }
    }
}
