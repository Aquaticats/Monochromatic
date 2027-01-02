package dev.monochromatic.musicplayer

// What:     the imports bring in Kotlin's coroutine "promise" type and a helper to make one.
// Why:      measuring waits for the folder's answer without holding a thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Promise.
// ```
import kotlinx.coroutines.CompletableDeferred
// What:     Java's set of small whole numbers, kept as one bit each.
// Why:      which rows a list names, without an object for each.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: new Set<number>()
// ```
import java.util.BitSet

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

/**
 * What can be left to run at a folder's first answer.
 *
 * The keeper of the list and the measuring both wait for that answer. A large folder answers so late that both
 * are waiting at once, so each has a place of its own.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type AtFirstAnswer = 'keepTheList' | 'startMeasuring';
 * ```
 */
internal enum class AtFirstAnswer {
    /** The folder's list is written down for the next start. */
    KEEP_THE_LIST,

    /** Measuring asks again whether there is work. */
    START_MEASURING,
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

    /** Whether nothing at all is known about the track. */
    val isEmpty: Boolean get() = gainHeld.isNaN() && kind.toInt() == 0 && peakHeld.isNaN() && secondsHeld.isNaN()

    /** Names every value, for a failed assertion to show. */
    override fun toString(): String = "KnownTrack(gain=$gain, kind=$kind, peak=$peak, seconds=$seconds)"
}

/** Kind byte of an estimate, which the measuring service replaces with a whole measurement. */
internal const val ESTIMATE_KIND: Byte = 0

/** One shared record that knows nothing, compared against so no record is made for a row without facts. */
private val EMPTY_KNOWN_TRACK: KnownTrack = KnownTrack()

/**
 * How many tracks of an answer are applied while the lock is held once. An answer can name every track of the
 * library, as the first look at a new one does, and the main thread takes the lock for each screen of rows.
 */
private const val APPLIED_AT_ONCE: Int = 256

/**
 * What one process knows about the chosen folder's file, and who waits for it.
 *
 * What the file holds about a track of the app's list stands in that list's columns (see [adopt]); only a track the
 * list does not hold is in a map by address. The levels in the columns are set and read with [lock] held and
 * nowhere else, by whichever thread brings an answer or takes up a list, so a reader never sees half of a track's
 * facts. One other thread writes there: a folder's walk clears a row's "known" mark when the file's size or time
 * changed (see PackedRowBlock.setFacts). It writes that one byte and no value, so a reader sees the level as it was
 * or none; the folder's look at that walk then says what counts.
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

    /**
     * What the library's answers said so far about tracks the app's list does not hold, by track address: the
     * opening's answer, changed by each later one. An address is here or in [current]'s columns, never both.
     */
    private var reported: MutableMap<String, KnownTrack> = HashMap()

    // What:     `LevelsOfPackedList?` is such an object or `null`.
    // Why:      none until the app has a list, as in a process that only measures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private current: LevelsOfPackedList | null = null;
    // ```
    /** The app's list, whose columns hold what is known of its tracks. */
    private var current: LevelsOfPackedList? = null

    /** The list before [current], read until what it holds has been carried over. */
    private var former: LevelsOfPackedList? = null

    /** The newest list given to [adopt] that is not taken up yet. */
    private var offered: PackedTracks? = null

    /**
     * What:     the list the app holds now, adopted whether or not its columns have been taken up yet.
     * Why:      everyone asking for the app's list gets it at once, without waiting for the address index to be built.
     */
    private var adopted: PackedTracks? = null

    /**
     * What:     whether [adopt] with null let the list go.
     * Why:      a plain list that is not packed leaves no packed list for the service to measure.
     */
    private var listReleased: Boolean = false

    /** Whether the newest [adopt] asked to let the list go. */
    private var releaseOffered: Boolean = false

    // What:     `Boolean` is true or false.
    // Why:      the opening compares with the whole list the app shows, never with a part of a list still arriving.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let adoptedWhole = false;
    // ```
    /** Whether [adopted] is the whole list the app shows, not a part of a list still arriving. */
    private var adoptedWhole: Boolean = false

    /** Whether a thread is taking up lists, so that only one does. */
    private var carrying: Boolean = false

    /** How often a folder was switched, which tells an answer of an earlier opening from one of this opening. */
    private var switches: Int = 0

    /** Levels measured here that no report has shown yet. */
    private val local: MutableMap<String, KnownTrack> = HashMap()

    /** Rows that asked before the file was read, to be read again once it is. */
    private val askedEarly: MutableSet<String> = HashSet()

    /** Callers of [await] still waiting. */
    private val waiters: MutableList<Waiter> = ArrayList()

    /** Actions to run at the first answer, one for each folder and purpose. */
    private val atAnswer: MutableMap<Pair<String, AtFirstAnswer>, () -> Unit> = HashMap()

    /** Told the folder whose levels now belong in the private cache. */
    var becamePrivate: (String) -> Unit = {}

    /** Told the tracks whose level or length changed. */
    var changed: (List<String>) -> Unit = {}

    /** Told each list the app holds once its columns have the levels, on the thread that took it up. */
    var tookUp: (PackedTracks) -> Unit = {}

    /**
     * What:     the list the app holds, as last adopted, or null while none is.
     * Why:      the opening and the measuring service ask the list in memory without reading the file or waiting.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * listHeld(): PackedTracks | null { return this.released ? null : (this.adopted ?? this.current?.list ?? null); }
     * ```
     */
    fun listHeld(): PackedTracks? = synchronized(lock) {
        if (listReleased) {
            null
        } else {
            adopted ?: current?.list
        }
    }

    /** The whole list the app shows, or null while only a part of a list still arriving stands or none does. */
    fun listHeldWhole(): PackedTracks? = synchronized(lock) {
        if (listReleased || !adoptedWhole) {
            null
        } else {
            adopted
        }
    }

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
            former = null
            // What:     `?.` calls only when there is something left of it, as in TS.
            // Why:      a list of another folder goes; the same folder opened again, or the first one followed,
            //           keeps the app's list, without its levels.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (previous !== null && previous !== next) { this.current = null; } else { this.current?.forget(); }
            // ```
            if (previous != null && previous != next) {
                current = null
                offered = null
                releaseOffered = false
                adopted = null
                adoptedWhole = false
                listReleased = false
            } else {
                current?.list?.forgetAllKnown()
            }
            local.clear()
            askedEarly.clear()
            if (previous != null) {
                takeWaiting(previous)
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

    /** Whether no list holds levels in its columns, so that a level would go into the map by address. */
    fun holdsNoList(): Boolean = synchronized(lock) { current == null && former == null }

    /**
     * Takes over the levels standing in [kept], the rows of an opening of [opened] read while no list was installed.
     * With still none installed, [kept] holds them until one is; else each goes into the list installed meanwhile.
     * Nothing is written over what was learned since.
     */
    fun holdOpening(opened: String, kept: PackedTracks, ticket: Int) {
        // Made outside the lock: it reads every row.
        /** The kept rows, found by address. */
        val levels: LevelsOfPackedList = kept.byAddress
        synchronized(lock) {
            if (!wanted(opened, ticket)) {
                return
            }
            if (current == null && former == null) {
                current = levels
                return
            }
        }
        for (from in 0 until kept.size step APPLIED_AT_ONCE) {
            synchronized(lock) {
                if (!wanted(opened, ticket)) {
                    return
                }
                for (position in from until minOf(from + APPLIED_AT_ONCE, kept.size)) {
                    /** What the row holds. */
                    val track: KnownTrack = kept.knownAt(position) ?: continue
                    /** Address of the row carrying it. */
                    val uri: String = kept.uriAt(position)
                    if (fromFile(uri) == null) {
                        hold(uri, track)
                    }
                }
            }
        }
    }

    /** Whether an answer of [from], read at [ticket] switches, is still wanted. Called with [lock] held. */
    private fun wanted(from: String, ticket: Int?): Boolean =
        from == folder && (ticket == null || ticket == switches)

    /**
     * Takes the answer of opening [opened], the one answer that holds the whole list; a library that could not be
     * opened leaves the private cache.
     *
     * @param ticket what [switches] answered when the answer was read, or null when the caller cannot be late
     */
    fun opened(
        opened: String,
        tracks: Map<String, KnownTrack>,
        failed: Boolean,
        ticket: Int? = null,
        /** Whether these are the first tracks of the opening, which forgets what was known before. */
        first: Boolean = true,
        /** Whether no more follow, so that the folder's file has been read. */
        last: Boolean = true,
        /**
         * Whether the levels of [tracks] stand in the rows of the reading, which [holdOpening] takes over, so that
         * they are only told of here.
         */
        inRows: Boolean = false,
        /** Where each address level stands in [placedIn], for rows the opening matched in that list. */
        placed: Map<String, Int>? = null,
        /** The list [placed]'s positions belong to. */
        placedIn: PackedTracks? = null,
    ) {
        if (failed) {
            ended(opened)
            return
        }
        // This goes through the whole list, so it is done before the lock is taken.
        /** Rows to read again. */
        val rows: List<String> = ArrayList(tracks.keys)
        synchronized(lock) {
            if (!wanted(opened, ticket)) {
                return
            }
            // The opening's answer is the whole of what the file holds, so nothing from before it stays.
            if (first && !inRows) {
                reported = HashMap()
                current?.list?.forgetAllKnown()
                former?.list?.forgetAllKnown()
            }
        }
        // `chunked` cuts the list into pieces; the lock is taken anew for each, so the main thread waits for one.
        for (part in (if (inRows) emptyMap() else tracks).entries.chunked(APPLIED_AT_ONCE)) {
            synchronized(lock) {
                if (!wanted(opened, ticket)) {
                    return
                }
                // What:     `for ((uri, track) in part)` walks the entries, naming each key and value.
                // Why:      each goes into the list's columns, or into the map when the list does not hold it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const [uri, track] of part) this.hold(uri, track);
                // ```
                for ((uri, track) in part) {
                    hold(uri, track, placed?.get(uri) ?: -1, placedIn)
                    if (track.gain != null) {
                        local.remove(uri)
                    }
                }
            }
        }
        synchronized(lock) {
            if (!wanted(opened, ticket)) {
                return
            }
            if (inRows) {
                for ((uri, track) in tracks) {
                    if (track.gain != null) {
                        local.remove(uri)
                    }
                }
            }
            if (!last) {
                // The addresses asked about early wait for the last run, which may be the one that holds them.
                if (rows.isNotEmpty()) {
                    later { changed(rows) }
                }
                return
            }
            read = true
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
     * @param last whether no more runs of the same answer follow
     */
    fun answered(
        answered: String,
        tracks: Map<String, KnownTrack>,
        gone: List<String>,
        looked: Boolean,
        failed: Boolean,
        worked: Boolean,
        ticket: Int? = null,
        /** Whether no more runs of the same answer follow. */
        last: Boolean = true,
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
                    val before: KnownTrack = fromFile(uri) ?: EMPTY_KNOWN_TRACK
                    hold(uri, track)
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
            if (last) {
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
            }
            tellChanged(differing)
            if (last) {
                wake()
            }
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

    /** Takes out every action that waits for [asked]'s answer. Called with [lock] held. */
    private fun takeWaiting(asked: String): List<() -> Unit> =
        // `entries` lists the purposes in order; `mapNotNull` is TS's `map` that leaves out what is null.
        AtFirstAnswer.entries.mapNotNull { what -> atAnswer.remove(asked to what) }

    /** Completes every waiter and action whose answer is there. Called with [lock] held. */
    private fun wake() {
        /** Folder held now. */
        val current: String = folder ?: return
        for (waiter in waiters.filter { it.folder == current && ready(it.uri) }) {
            waiter.answer.complete(place)
            waiters.remove(waiter)
        }
        if (ready(null)) {
            takeWaiting(current).forEach { action -> later(action) }
        }
    }

    /** Whether a caller asking about [uri] can go on. Called with [lock] held. */
    private fun ready(uri: String?): Boolean =
        place == MusicFolderPlace.PRIVATE ||
            (place == MusicFolderPlace.FILE && looksAnswered >= looksSent) ||
            (uri != null && trackLocked(uri)?.gain != null)

    /** The facts of [uri]; called with [lock] held. */
    private fun trackLocked(uri: String): KnownTrack? = local[uri] ?: fromFile(uri)

    /** What the file's answers said about [uri]; called with [lock] held. */
    private fun fromFile(uri: String): KnownTrack? =
        inColumns(current, uri) ?: inColumns(former, uri) ?: reported[uri]

    // What:     `levels?.let { ... }` runs the block only when there is a list; `it` is that list.
    // Why:      the facts in its columns, or null when it does not hold the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const position = levels?.positionOf(uri) ?? -1; return position < 0 ? null : levels.list.knownAt(position);
    // ```
    /** What the columns of [levels] hold about [uri]; called with [lock] held. */
    private fun inColumns(levels: LevelsOfPackedList?, uri: String): KnownTrack? = levels?.let {
        /** Where the list holds the track. */
        val position: Int = it.positionOf(uri)
        if (position < 0) null else it.list.knownAt(position)
    }

    /**
     * Keeps what the file holds about [uri]: in the columns of the app's list when it holds the track, else in
     * [reported]. An empty [track] says nothing is known. Called with [lock] held.
     */
    private fun hold(uri: String, track: KnownTrack, placedAt: Int = -1, placedIn: PackedTracks? = null) {
        /** The app's list, when there is one. */
        val levels: LevelsOfPackedList? = current
        /** Where it holds the track, or -1. */
        val position: Int = if (placedAt >= 0 && placedIn != null && levels?.list === placedIn) {
            placedAt
        } else {
            levels?.positionOf(uri) ?: -1
        }
        /** The list still being carried over, when there is one. */
        val older: LevelsOfPackedList? = former
        // What:     `older != null` narrows the type, so its members are reached without `?.`.
        // Why:      what is left in the older list would answer again after the track was forgotten, or be carried
        //           over the newer value. Where both lists share their rows the newer position's cell is that cell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (older !== null) older.list.setKnown(older.positionOf(uri), null);
        // ```
        if (older != null) {
            /** Where the older list holds the track, or -1. */
            val before: Int = if (placedAt >= 0 && placedIn != null && older.list === placedIn) {
                placedAt
            } else {
                older.positionOf(uri)
            }
            if (before >= 0) {
                older.list.setKnown(before, null)
            }
        }
        // `!!` says "not null here": a position of 0 or more came from that list.
        if (position >= 0) {
            levels!!.list.setKnown(position, track.takeUnless { it.isEmpty })
            reported.remove(uri)
        } else if (track.isEmpty) {
            reported.remove(uri)
        } else {
            reported[uri] = track
        }
    }

    /**
     * What:     takes [list] as the app's list, whose columns are to hold what is known of its tracks from now on, or
     *           with null lets the list go and keeps what it held. Returns at once; the work runs through [later].
     * Why:      [whole] says whether the list is the whole list the app shows or a part of a list still arriving.
     *
     * Call it with the list the app holds, and with no other: the list given stays in memory until the next one.
     */
    fun adopt(list: PackedTracks?, whole: Boolean = true) {
        synchronized(lock) {
            offered = list
            // The list is the app's from now on, so an asker needs neither the file nor the columns' index.
            adopted = list
            // What:     `list != null && whole` says the adopted list is whole, and false when null let it go.
            // Why:      the opening asks for the whole list the app shows and ignores a part that arrived before it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // adoptedWhole = list !== null && whole;
            // ```
            adoptedWhole = list != null && whole
            listReleased = list == null
            releaseOffered = list == null
            if (carrying) {
                return
            }
            carrying = true
        }
        later { takeUpOffered() }
    }

    /**
     * What:     makes [list] the list whose columns hold levels from now on.
     * Why:      the opened folder's levels then stand in the rows of the list the app shows instead of a map by
     *           address.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * appointColumns(opened: string, list: PackedTracks) {
     *   const levels = list.byAddress;
     *   if (this.folder === opened) this.current = levels;
     * }
     * ```
     */
    fun appointColumns(opened: String, list: PackedTracks) {
        // Built outside the lock: the index reads every row.
        /** [list] with its index of addresses. */
        val levels: LevelsOfPackedList = list.byAddress
        synchronized(lock) {
            if (opened != folder) {
                return
            }
            current = levels
        }
    }

    /** Takes up the offered lists one after another, until none is left. */
    private fun takeUpOffered() {
        while (true) {
            /** The newest list offered. */
            val next: PackedTracks?
            synchronized(lock) {
                if (offered == null && !releaseOffered) {
                    carrying = false
                    return
                }
                next = offered
                offered = null
                releaseOffered = false
            }
            takeUp(next)
            if (next != null) {
                tookUp(next)
            }
        }
    }

    /** Makes [next] the list whose columns are read and set, and carries over what is known of its tracks. */
    private fun takeUp(next: PackedTracks?) {
        // Making its index and the set of its rows reads every row, so both happen without the lock.
        /** The new list with its index. */
        val levels: LevelsOfPackedList? = next?.byAddress
        /** The rows the new list names. */
        val listedNext: BitSet = placesListedBy(next)
        /** The list in place until now. */
        val older: LevelsOfPackedList?
        /** How often a folder was switched, to stop when it happens again. */
        val ticket: Int
        synchronized(lock) {
            older = current
            if (next != null && older != null && next === older.list) {
                return
            }
            // A block only the new list holds is new, or a copy a rescan took of the older one's: what the copy
            // holds is as old as the copy, so it is emptied and filled from the older list.
            next?.forgetKnownNotSharedWith(older?.list)
            current = levels
            former = older
            ticket = switches
        }
        /** The rows the list before named. */
        val listedOlder: BitSet = placesListedBy(older?.list)
        carryFrom(listedNext, ticket)
        if (levels != null) {
            moveFromMap(levels, older?.list, listedOlder, ticket)
        }
    }

    // What:     `BitSet` is a set of small whole numbers, one bit each, unlike `Set<Int>` with an object for each.
    // Why:      a list a rescan made shares rows with the one before and no longer names those of songs that went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = new Set<number>(list?.order);
    // ```
    /** The rows [list] names, by the number each was added under; none without a list. */
    private fun placesListedBy(list: PackedTracks?): BitSet {
        /** The set being filled. */
        val places = BitSet()
        if (list != null) {
            for (position in 0 until list.size) {
                places.set(list.placeAt(position))
            }
        }
        return places
    }

    /**
     * Carries what [former] holds into [current], or into the map for a track [current] does not hold, and lets
     * [former] go. Stops when a folder was switched since [ticket].
     */
    private fun carryFrom(listedNext: BitSet, ticket: Int) {
        /** The list to carry from. */
        val older: LevelsOfPackedList = synchronized(lock) { former } ?: return
        /** First position of the piece done under one lock. */
        var from = 0
        while (from < older.list.size) {
            synchronized(lock) {
                if (switches != ticket) {
                    return
                }
                for (position in from until minOf(from + APPLIED_AT_ONCE, older.list.size)) {
                    carryRow(older, position, listedNext)
                }
            }
            from += APPLIED_AT_ONCE
        }
        synchronized(lock) { former = null }
    }

    /** Carries what [older] holds at [position] to where the track is kept now; called with [lock] held. */
    private fun carryRow(older: LevelsOfPackedList, position: Int, listedNext: BitSet) {
        /** The row's number. */
        val place: Int = older.list.placeAt(position)
        /** The list in place now. */
        val levels: LevelsOfPackedList? = current
        // A row both lists name in a block both hold is one cell, which stays as it is.
        if (levels != null && listedNext.get(place) && older.list.sharesBlockAt(levels.list, place)) {
            return
        }
        /** What the older list holds there; a row without anything is passed. */
        val track: KnownTrack = older.list.knownAt(position) ?: return
        /** The track's address. */
        val uri: String = older.list.uriAt(position)
        /** Where the list in place holds it, or -1. */
        val at: Int = levels?.positionOf(uri) ?: -1
        older.list.setKnown(position, null)
        // `!!` says "not null here": a position of 0 or more came from that list.
        if (at < 0) {
            reported[uri] = track
        } else {
            levels!!.list.setKnown(at, track)
        }
    }

    /**
     * Moves what the map holds about rows of [levels] into its columns: every row but those [older] named in a
     * block both hold, whose values were never in the map.
     */
    private fun moveFromMap(levels: LevelsOfPackedList, older: PackedTracks?, listedOlder: BitSet, ticket: Int) {
        /** Entries in the map before, to see whether most left. */
        val before: Int = synchronized(lock) { reported.size }
        if (before == 0) {
            return
        }
        /** The new list. */
        val list: PackedTracks = levels.list
        /** First position of the piece done under one lock. */
        var from = 0
        while (from < list.size) {
            synchronized(lock) {
                if (switches != ticket || current !== levels) {
                    return
                }
                for (position in from until minOf(from + APPLIED_AT_ONCE, list.size)) {
                    /** The row's number. */
                    val place: Int = list.placeAt(position)
                    if (older != null && listedOlder.get(place) && list.sharesBlockAt(older, place)) {
                        continue
                    }
                    /** The row's address. */
                    val uri: String = list.uriAt(position)
                    /** What the map holds about it; nothing for most rows of a later list. */
                    val track: KnownTrack? = reported.remove(uri)
                    if (track != null) {
                        list.setKnown(position, track)
                    }
                }
            }
            from += APPLIED_AT_ONCE
        }
        synchronized(lock) {
            // A map keeps its size after entries leave, so a much emptied one is made anew.
            if (reported.size < before / 2) {
                reported = HashMap(reported)
            }
        }
    }

    /** What the file holds about [uri], or null. */
    fun trackOf(uri: String): KnownTrack? = synchronized(lock) { trackLocked(uri) }

    // What:     `trackAt(list, position)` reads the known facts of a row of [list] by its place, not its address.
    // Why:      a page read already holds the packed row and its place; looking an address up would decode and search
    //           for every row the screen scrolls past.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // trackAt(list: PackedTracks, position: number): KnownTrack | undefined {
    //   if (current?.list.rows !== list.rows) return this.trackLocked(list.uriAt(position));
    //   if (local.size === 0 && reported.size === 0 && former === null) return list.knownAt(position);
    //   const uri = list.uriAt(position);
    //   return local.get(uri) ?? list.knownAt(position) ?? reported.get(uri) ?? formerLookup(uri);
    // }
    // ```
    /**
     * What the file holds about the row at [position] of [list], or null. [list] may be a slice of the app's list
     * that shares its rows, whose place is the app's place.
     */
    fun trackAt(list: PackedTracks, position: Int): KnownTrack? = synchronized(lock) {
        /** The list whose columns hold the app's levels, or null. */
        val levels: LevelsOfPackedList? = current
        if (levels == null || levels.list.rows !== list.rows) {
            return trackLocked(list.uriAt(position))
        }
        if (local.isEmpty() && reported.isEmpty() && former == null) {
            return list.knownAt(position)
        }
        /** Address of the row, needed only where a map by address overrides or reports for it. */
        val uri: String = list.uriAt(position)
        local[uri]?.let { known -> return known }
        /** What the shared columns hold at the row's place. */
        val fromColumns: KnownTrack? = list.knownAt(position)
        if (fromColumns != null) {
            return fromColumns
        }
        reported[uri]?.let { known -> return known }
        return former?.let { older -> inColumns(older, uri) }
    }

    /** Whether [uri] needs no whole measurement. */
    fun measuredWhole(uri: String): Boolean {
        /** Facts of the track, when there are any. */
        val track: KnownTrack = trackOf(uri) ?: return false
        return track.gain != null && track.kind != ESTIMATE_KIND
    }

    /**
     * Whether the row at [row] of the list whose columns hold levels needs no whole measurement. No address is made
     * while no level waits outside those columns.
     */
    fun measuredWhole(row: Int): Boolean = synchronized(lock) { measuredWholeRowLocked(row) }

    /**
     * Whether [list]'s row at [row] needs no whole measurement, asking by its address when [list] is not the columns'.
     */
    fun measuredWhole(list: PackedTracks, row: Int): Boolean = synchronized(lock) {
        if (current?.list === list) {
            return measuredWholeRowLocked(row)
        }
        /** Facts of the track, when there are any. */
        val track: KnownTrack = trackLocked(list.uriAt(row)) ?: return false
        track.gain != null && track.kind != ESTIMATE_KIND
    }

    /** Whether the row at [row] of [current] needs no whole measurement; called with [lock] held. */
    private fun measuredWholeRowLocked(row: Int): Boolean {
        /** The list whose columns hold levels, or null. */
        val levels: LevelsOfPackedList = current ?: return false
        if (row < 0 || row >= levels.list.size) {
            return false
        }
        /** Facts of the row, from the columns or a map that may override them. */
        val track: KnownTrack = if (local.isEmpty() && reported.isEmpty() && former == null) {
            levels.list.knownAt(row)
        } else {
            trackLocked(levels.list.uriAt(row))
        } ?: return false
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

    /** Runs [action] once [asked]'s looks are answered; a later call for the same [what] and folder replaces it. */
    fun atFirstAnswer(asked: String, what: AtFirstAnswer, action: () -> Unit) {
        synchronized(lock) {
            if (asked == folder && ready(null)) {
                later(action)
            } else {
                atAnswer[asked to what] = action
            }
        }
    }
}
