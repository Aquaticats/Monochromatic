// The in-app media controls and the system notification name "Opened songs" as their folder line in a virtual
// folder (decision D160 and D171).
package dev.monochromatic.musicplayer

import android.os.Looper
import dev.monochromatic.musicplayer.core.buildLibrary
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Cases of the folder line of the media controls and the notification. */
@RunWith(RobolectricTestRunner::class)
class VirtualFolderControlsTest {
    @Test
    fun theMediaControlsNameOpenedSongsAsTheFolderOfAVirtualFolder() {
        val controller = PlayerController(FakeAudioEngine())
        controller.beginLoad()
        val tracks = listOf(Track(uri = "content://invented/one", displayPath = "Opened songs/one.flac"))
        controller.openBuilt(buildLibrary(tracks, keepFolders = true), feedSearch = true)
        controller.playIndex(0)
        val item = controller.snapshot().items.single()
        assertEquals("Opened songs", item.folder)
        val player = BrainPlayer(controller, Looper.getMainLooper())
        assertEquals(1, player.mediaItemCount)
        val metadata = requireNotNull(player.currentMediaItem?.mediaMetadata)
        assertEquals("Opened songs", metadata.artist)
        assertEquals("Opened songs", metadata.albumTitle)
    }
}
