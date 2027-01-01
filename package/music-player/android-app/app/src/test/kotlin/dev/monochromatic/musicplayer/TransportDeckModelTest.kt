// What:     `package dev.monochromatic.musicplayer` places this test beside the transport deck's shared label helper.
// Why:      The round button names the mode with the same helper the deck's mode labels follow.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.queue.PlaybackMode
import org.junit.Assert.assertEquals
import org.junit.Test

/** Verifies the visible mode labels the round button and deck share without a Compose runtime. */
class TransportDeckModelTest {
    /** Confirms every playback mode maps to its visible label, with the folder name in shuffle. */
    @Test
    fun visibleLabelsMatchEachMode() {
        assertEquals("Repeat", modeLabelFor(PlaybackMode.REPEAT, "Camellia"))
        assertEquals("In order", modeLabelFor(PlaybackMode.IN_ORDER, "Camellia"))
        assertEquals(SHUFFLE_PREFIX + "Camellia", modeLabelFor(PlaybackMode.SHUFFLE_PAGE, "Camellia"))
        assertEquals("Shuffle all", modeLabelFor(PlaybackMode.SHUFFLE_ALL, "Camellia"))
    }
}
