// The state of the next track read ahead:
// which address waits, whether its file is being opened or is held, and which answers are stale.
// It has no Android types, so a JVM test drives every branch.

package dev.monochromatic.musicplayer

/** What of a track the engine has in memory when the track is to start. */
internal enum class TrackInMemory {
    /** It is the next track and its file was read ahead whole. */
    NEXT_WHOLE,

    /** It is the track that plays or played last, whose file the engine may still hold. */
    PLAYING,

    /** Nothing that a start could use. */
    NO,
}

/** The next track's address and the state of its file, kept on the main thread. */
internal class NextTrackAhead {
    /** Address of the track the controller says follows the playing one, or null when none does. */
    var desiredUri: String? = null
        private set

    /** Token the next track's held file is known by, or 0 when none is held or being opened. */
    var token: Long = 0L
        private set

    /** Whether the native engine holds the next track's file. */
    var held: Boolean = false
        private set

    /** Count of changes to the desired address, so a late descriptor open is told stale. */
    var generation: Int = 0
        private set

    /** Whether a descriptor open is in flight now. */
    var opening: Boolean = false
        private set

    /** Whether the last attempt failed or was refused, so the same address is not tried again. */
    private var refused: Boolean = false

    /** Address the controller last said follows; the engine takes it up once no track is being loaded. */
    private var following: String? = null

    /** Keeps [uri] as the track that follows, or that none does; what is held stays until [takeUp]. */
    fun follow(uri: String?) {
        following = uri
    }

    /**
     * Takes up the last [follow] once no load is under way. The queue moves before its new track is loaded, so until
     * then the track held ahead is the very one that is about to start. [playingUri] is never read ahead a second time.
     *
     * @return whether a next track was held and must be let go in the engine
     */
    fun takeUp(loading: Boolean, playingUri: String?): Boolean =
        !loading && want(following.takeUnless { uri -> uri == playingUri })

    /**
     * Remembers [uri] as the next track.
     *
     * @return whether a next track was held and must be let go in the engine
     */
    fun want(uri: String?): Boolean {
        if (uri == desiredUri) {
            return false
        }
        /** Whether the engine held the earlier next track. */
        val hadHeld: Boolean = held
        desiredUri = uri
        token = 0L
        opening = false
        held = false
        refused = false
        generation += 1
        return hadHeld
    }

    /** Whether [uri] is the next track and the engine holds its file, whole or not. */
    fun holds(uri: String): Boolean = held && token != 0L && uri == desiredUri

    /**
     * What of [uri] a start can take from memory, whoever asks for the start: a tap, a skip or the end of the song
     * before. [playingUri] is the track the engine has, and [nextIsWhole] asks the engine about a held next track.
     */
    fun inMemory(
        uri: String,
        playingUri: String?,
        nextIsWhole: (Long) -> Boolean,
    ): TrackInMemory =
        when {
            holds(uri) && nextIsWhole(token) -> TrackInMemory.NEXT_WHOLE
            uri == playingUri -> TrackInMemory.PLAYING
            else -> TrackInMemory.NO
        }

    /** Whether the poller should open the next track's descriptor now. */
    fun shouldOpen(
        playingWhole: Boolean,
        loading: Boolean,
        away: Boolean,
    ): Boolean {
        if (desiredUri == null || !playingWhole || loading || away) {
            return false
        }
        return !opening && !held && !refused
    }

    /** Notes that an open started with [newToken]. */
    fun startedOpening(newToken: Long) {
        token = newToken
        opening = true
    }

    /** Whether an answer belongs to the open now wanted; a stale answer's descriptor must be closed. */
    fun acceptOpen(
        generation: Int,
        uri: String,
        token: Long,
    ): Boolean {
        if (generation != this.generation || uri != desiredUri || token != this.token || !opening) {
            return false
        }
        opening = false
        return true
    }

    /** Notes that the engine now holds the next track. */
    fun noteHeld() {
        held = true
    }

    /** Notes that the next track was refused or could not be opened, so the same address is not tried again. */
    fun noteRefused() {
        opening = false
        refused = true
    }

    /** Forgets the next track when a load took over or the engine was unloaded. */
    fun reset() {
        generation += 1
        desiredUri = null
        token = 0L
        opening = false
        held = false
        refused = false
    }

    /**
     * The volume of the next track is leaving: cancels an open and forgets a refused attempt.
     *
     * @param away whether an address lies on the leaving volume
     * @return whether the poller must ask the engine to let go an unfinished held file
     */
    fun leaving(away: (String) -> Boolean): Boolean {
        /** Address of the next track, or null when none waits. */
        val uri: String = desiredUri ?: return false
        if (!away(uri)) {
            return false
        }
        generation += 1
        opening = false
        refused = false
        if (held) {
            return true
        }
        token = 0L
        return false
    }

    /** After the engine was asked to let go: keeps a whole next held, and clears one that was let go. */
    fun afterLetGo(wholeRemains: Boolean) {
        if (!wholeRemains) {
            held = false
            token = 0L
        }
    }
}
