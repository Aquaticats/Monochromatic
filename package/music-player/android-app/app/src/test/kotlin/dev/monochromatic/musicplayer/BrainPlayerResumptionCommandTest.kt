// Cases of the media session player's command set and item handling: the player must offer the single-item command,
// because media3 only asks for playback resumption when it can give the player an item, and it must accept that item
// without taking over the playlist the brain owns (D86 keeps resume always on).

// What:     `package dev.monochromatic.musicplayer` places this test beside `BrainPlayer`, which it drives.
// Why:      The command set comes from media3's `Player` type, which needs an Android runtime, so the cases run under
//           Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.os.Looper
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `class BrainPlayerResumptionCommandTest` groups the cases of the command set and the offered item.
// Why:      A player that drops the command silently turns every media Play key into nothing, and a player that throws
//           on an offered item crashes the resumption path.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("BrainPlayer resumption", () => { /* cases */ });
// ```
/** Verifies the player offers the command playback resumption needs, and takes an offered item without storing it. */
@RunWith(RobolectricTestRunner::class)
class BrainPlayerResumptionCommandTest {
    /** Player under test, projecting an empty brain on the main looper, which Robolectric provides. */
    private val player: BrainPlayer = BrainPlayer(PlayerController(FakeAudioEngine()), Looper.getMainLooper())

    /** URI of an invented track a controller offers. */
    private val offeredUri: String = "content://invented/beta/3"

    /** media3 asks for resumption only when the player can read the current item and take a single one. */
    @Test
    fun thePlayerOffersTheCommandsResumptionNeeds() {
        assertTrue(
            "COMMAND_GET_CURRENT_MEDIA_ITEM",
            player.availableCommands.contains(Player.COMMAND_GET_CURRENT_MEDIA_ITEM),
        )
        assertTrue("COMMAND_SET_MEDIA_ITEM", player.availableCommands.contains(Player.COMMAND_SET_MEDIA_ITEM))
    }

    /** The whole-playlist command stays off, because this player never takes a list of its own. */
    @Test
    fun thePlayerDoesNotOfferTheWholePlaylistCommand() {
        assertFalse(player.availableCommands.contains(Player.COMMAND_CHANGE_MEDIA_ITEMS))
    }

    /** An offered item is accepted and plays nothing, because the brain's own playlist decides what is current. */
    @Test
    fun anOfferedItemLeavesTheBrainPlaylistInPlace() {
        player.setMediaItem(MediaItem.fromUri(offeredUri))
        assertEquals("the brain's playlist is empty", 0, player.mediaItemCount)
        assertFalse(player.playWhenReady)
    }
}
