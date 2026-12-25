// The in-app media controls and the system notification name "Opened songs" as their folder line in a virtual
// folder (decision D160 and D171).
package dev.monochromatic.musicplayer

// What:     `Looper` is a thread's message loop.
// Why:      `BrainPlayer` is called on the main looper Robolectric provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // the event loop
// ```
import android.os.Looper
// What:     `buildLibrary` derives pages and paths from tracks.
// Why:      the virtual folder case keeps the "Opened songs" folder in its shown path.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { buildLibrary } from "./core/BuiltLibrary";
// ```
import dev.monochromatic.musicplayer.core.buildLibrary
// What:     `assertEquals` fails when two values differ.
// Why:      the folder line and artist are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(a).toEqual(b);
// ```
import org.junit.Assert.assertEquals
// What:     `assertNull` fails when a value is not null.
// Why:      an ordinary library's folder line must stay empty.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull
// What:     `Test` marks a test.
// Why:      the runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// // it("", () => {});
// ```
import org.junit.Test
// What:     `RunWith` names the runner of a test class.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.junit.runner.RunWith
// What:     `RobolectricTestRunner` runs Android code on the computer.
// Why:      named in `@RunWith`.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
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
        controller.setTrackArtist("content://invented/one", "Ada")
        controller.visit = OutsideVisit(name = OPENED_SONGS_NAME)
        val item = controller.snapshot().items.single()
        assertEquals("Opened songs", item.folderLine)
        val player = BrainPlayer(controller, Looper.getMainLooper())
        assertEquals(1, player.mediaItemCount)
        val metadata = requireNotNull(player.currentMediaItem?.mediaMetadata)
        assertEquals("the artist line stays the artist", "Ada", metadata.artist)
        assertEquals("the folder name stands beside the artist", "Opened songs", metadata.subtitle)
    }

    @Test
    fun anOrdinaryLibraryKeepsItsArtistLineAndHasNoFolderLine() {
        val controller = PlayerController(FakeAudioEngine())
        controller.beginLoad()
        controller.openLibrary(listOf(Track(uri = "content://invented/one", displayPath = "Alpha/one.flac")))
        controller.playIndex(0)
        controller.setTrackArtist("content://invented/one", "Ada")
        val item = controller.snapshot().items.single()
        assertNull(item.folderLine)
        val player = BrainPlayer(controller, Looper.getMainLooper())
        val metadata = requireNotNull(player.currentMediaItem?.mediaMetadata)
        assertEquals("Ada", metadata.artist)
        assertNull(metadata.subtitle)
    }
}
