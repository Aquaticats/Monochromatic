// The Android session record, shared from the play-session crate through UniFFI.
// The record fields and defaults live in package/music-player/play-session; this file keeps the
// Kotlin constructor with its default arguments used across the app and tests.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.session.Session as SharedSession
import dev.monochromatic.musicplayer.session.defaultPlaybackMode

/** The session record shared from `play-session`. */
typealias Session = SharedSession

/** Builds one session record with the shared first-run defaults for omitted fields. */
fun playSession(
    selected: String? = null,
    selectedDisplay: String? = null,
    positionSecs: Double = 0.0,
    playbackMode: PlaybackMode = defaultPlaybackMode(),
    selectedGain: Float? = null,
    placeLibrary: String? = null,
    placeWrittenAtNanos: Long? = null,
): Session = SharedSession(
    selected,
    selectedDisplay,
    positionSecs,
    playbackMode,
    selectedGain,
    placeLibrary,
    placeWrittenAtNanos,
)
