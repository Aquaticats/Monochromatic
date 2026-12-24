package dev.monochromatic.musicplayer

// Which track the engine answers for while another file is still opening: the one that goes on, or the one opening.
// Plain functions over PendingLoad, so the host JVM checks them without the native engine.

/** The load whose values stand in for the engine's: one with no loaded track to go on behind it. */
private fun standingIn(pending: PendingLoad?): PendingLoad? = pending?.takeUnless { load -> load.keepsCurrent }

/**
 * What:
 *     `opensFromSilence` answers whether a load with no loaded track behind it is still opening its file.
 *     `PendingLoad?` is a load or `null`, and `!= null` turns "which load stands in" into yes or no.
 * Why:
 *     Nothing sounds during such an open, so the screen has no other sign that the track was asked for.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const opensFromSilence = (pending?: PendingLoad): boolean => standingIn(pending) !== null;
 * ```
 *
 * @param pending load still opening, if any
 */
internal fun opensFromSilence(pending: PendingLoad?): Boolean = standingIn(pending) != null

/**
 * Second of the track that is shown.
 *
 * @param unloaded whether no track is loaded at all
 * @param pending load still opening, if any
 * @param engine reads the loaded track's second
 */
internal fun shownPositionSec(unloaded: Boolean, pending: PendingLoad?, engine: () -> Double): Double = when {
    unloaded -> 0.0
    else -> standingIn(pending)?.let { load -> load.seekSec ?: 0.0 } ?: engine()
}

/**
 * Length of the track that is shown, zero while nothing of it is known.
 *
 * @param unloaded whether no track is loaded at all
 * @param pending load still opening, if any
 * @param engine reads the loaded track's length
 */
internal fun shownDurationSec(unloaded: Boolean, pending: PendingLoad?, engine: () -> Double): Double =
    if (unloaded || standingIn(pending) != null) 0.0 else engine()

/**
 * Whether the shown track is wanted playing.
 *
 * @param pending load still opening, if any
 * @param engine reads the loaded track's wish
 */
internal fun shownPlayWhenReady(pending: PendingLoad?, engine: () -> Boolean): Boolean =
    standingIn(pending)?.play ?: engine()

/**
 * Moves the shown track, which is the opening one only when no loaded track goes on behind it.
 *
 * @param pending load still opening, if any
 * @param positionSec second to move to
 * @param engine moves the loaded track
 */
internal fun seekShown(pending: PendingLoad?, positionSec: Double, engine: (Double) -> Unit) {
    /** Load that stands in for the engine, or null when the loaded track is the one to move. */
    val opening: PendingLoad? = standingIn(pending)
    if (opening == null) {
        engine(positionSec)
    } else {
        opening.seekSec = positionSec
    }
}
