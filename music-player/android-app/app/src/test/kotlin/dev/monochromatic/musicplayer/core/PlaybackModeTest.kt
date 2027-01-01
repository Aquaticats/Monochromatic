// Decoding of the persisted Android playback-mode names.

// What:     This package matches PlaybackMode's package.
// Why:      Tests exercise its storage-boundary helpers directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.core

// What:     the shared queue crate's generated mode enum and stored-name functions.
// Why:      Android stores and reads the crate's one set of names instead of keeping its own copy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode, playbackModeFromStoredName, playbackModeStoredName } from "dev.monochromatic.musicplayer.queue";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.queue.playbackModeFromStoredName
import dev.monochromatic.musicplayer.queue.playbackModeStoredName
// What:     JUnit's value assertion and test annotation register the decoding checks.
// Why:      Every explicit stored name needs an expected mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Test

/** Verifies decoding of every explicit stored playback-mode name through the shared crate. */
class PlaybackModeTest {
    /** Decodes all explicit current wire values and rejects unknown text safely. */
    @Test
    fun decodesCurrentStoredNames() {
        PlaybackMode.entries.forEach { mode ->
            assertEquals(mode, playbackModeFromStoredName(playbackModeStoredName(mode)))
        }
        assertEquals(PlaybackMode.IN_ORDER, playbackModeFromStoredName("future_mode"))
    }
}
