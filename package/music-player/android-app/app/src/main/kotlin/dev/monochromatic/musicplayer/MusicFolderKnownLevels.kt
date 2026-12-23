package dev.monochromatic.musicplayer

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

/**
 * What the folder's file holds about one track.
 *
 * `data class` is a plain record with equality built in; a `?` type may be missing.
 *
 * @param gain level to play at, or null while unmeasured
 * @param kind how the level was found: 0 is an estimate, others a whole measurement
 * @param peak measured true peak as a linear amplitude
 * @param seconds length of the track
 */
internal data class KnownTrack(
    val gain: Float? = null,
    val kind: Byte = 0,
    val peak: Float? = null,
    val seconds: Double? = null,
)

/** Kind byte of an estimate, which the measuring service replaces with a whole measurement. */
internal const val ESTIMATE_KIND: Byte = 0

/**
 * What one process knows about the chosen folder's file, and who waits for it.
 *
 * Every function only takes a short lock and returns, so the main thread and the cache's actor never wait for the
 * folder. Only [await] waits, and it suspends a coroutine instead of holding a thread.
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

    /** What the library last reported, by track address. */
    private var reported: Map<String, KnownTrack> = emptyMap()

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
            reported = emptyMap()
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

    /** Takes the answer of opening [opened]; a library that could not be opened leaves the private cache. */
    fun opened(opened: String, tracks: Map<String, KnownTrack>, failed: Boolean) {
        if (failed) {
            ended(opened)
            return
        }
        replace(opened, tracks, emptyList())
    }

    /**
     * Takes the answer to a look or a write.
     *
     * @param looked whether it answers a look
     * @param failed whether a write failed
     * @param worked whether records were written
     * @param gone tracks whose level no longer counts
     */
    fun answered(
        answered: String,
        tracks: Map<String, KnownTrack>,
        gone: List<String>,
        looked: Boolean,
        failed: Boolean,
        worked: Boolean,
    ) {
        synchronized(lock) {
            if (answered != folder) {
                return
            }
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
        replace(answered, tracks, gone)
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

    /** Replaces what is known with a report of [from] and wakes who can go on. */
    private fun replace(from: String, tracks: Map<String, KnownTrack>, gone: List<String>) {
        synchronized(lock) {
            if (from != folder) {
                return
            }
            read = true
            for (uri in gone) {
                local.remove(uri)
            }
            /** Tracks whose facts differ from the last report. */
            val differing: List<String> = tracks.keys.filter { uri -> tracks[uri] != reported[uri] } + gone
            reported = tracks
            local.keys.removeAll { uri -> tracks[uri]?.gain != null }
            tellChanged(differing)
            wake()
        }
    }

    /** Tells which rows to read again, with those that asked too early. Called with [lock] held. */
    private fun tellChanged(differing: List<String>) {
        /** Each row once. */
        val again: List<String> = (differing + askedEarly).distinct()
        askedEarly.clear()
        if (again.isNotEmpty()) {
            later { changed(again) }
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
