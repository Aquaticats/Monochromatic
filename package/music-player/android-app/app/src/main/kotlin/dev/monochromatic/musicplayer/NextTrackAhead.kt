// The state of the next track read ahead:
// which address waits, whether its file is being opened or is held, and which answers are stale.
// It has no Android types, so a JVM test drives every branch.

package dev.monochromatic.musicplayer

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
