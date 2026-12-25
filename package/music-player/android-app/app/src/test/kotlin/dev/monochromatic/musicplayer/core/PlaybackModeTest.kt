// Decoding of the persisted Android playback-mode names.

// What:     This package matches PlaybackMode's package.
// Why:      Tests exercise its storage-boundary helpers directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.core

// What:     JUnit's value assertion and test annotation register the decoding checks.
// Why:      Every explicit stored name needs an expected mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Test

/** Verifies decoding of every explicit stored playback-mode name. */
class PlaybackModeTest {
    /** Decodes all explicit current wire values and rejects unknown text safely. */
    @Test
    fun decodesCurrentStoredNames() {
        PlaybackMode.entries.forEach { mode ->
            assertEquals(mode, PlaybackMode.fromStoredName(mode.storedName))
        }
        assertEquals(PlaybackMode.IN_ORDER, PlaybackMode.fromStoredName("future_mode"))
    }
}
