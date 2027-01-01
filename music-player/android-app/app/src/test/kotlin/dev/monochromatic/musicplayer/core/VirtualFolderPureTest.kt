// Pure rules of the virtual folder: the supporting line tells two songs apart by the folder a provider told,
// shows nothing invented when it told none, the menu drops the trash entry where Undo could not restore,
// and a writable tree matches only its own provider and tree id.
package dev.monochromatic.musicplayer.core

// What:     `assertEquals` fails when two values differ.
// Why:      expected lines and trees are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(a).toEqual(b);
// ```
import org.junit.Assert.assertEquals
// What:     `assertFalse` fails when a value is true.
// Why:      the menu without trash is checked not to offer it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBe(false);
// ```
import org.junit.Assert.assertFalse
// What:     `assertNull` fails when a value is not null.
// Why:      an unknown folder and a non-matching tree are checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull
// What:     `assertTrue` fails when a value is false.
// Why:      what must hold is checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBe(true);
// ```
import org.junit.Assert.assertTrue
// What:     `Test` marks a test.
// Why:      the runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// // it("", () => {});
// ```
import org.junit.Test

/** Cases of the virtual folder's pure rules. */
class VirtualFolderPureTest {
    @Test
    fun theSupportingLineNamesTheFolderWhereTheProviderToldItAndNothingInventsOne() {
        val page: List<PageEntry> = listOf(
            PageEntry(index = 0, name = "Opened songs/same.flac"),
            PageEntry(index = 1, name = "Opened songs/same.flac"),
        )
        val named: TrackRowLineSource = TrackRowLineSource.forPage(
            pageItems = page,
            template = DEFAULT_TRACK_TEMPLATE,
            measureOf = { null },
            folderNameAt = { index -> if (index == 0) "A" else "B" },
        )
        assertEquals("A", named.lineOf(0))
        assertEquals("B", named.lineOf(1))

        val unknown: TrackRowLineSource = TrackRowLineSource.forPage(
            pageItems = page,
            template = DEFAULT_TRACK_TEMPLATE,
            measureOf = { null },
            folderNameAt = { "" },
        )
        assertNull(unknown.lineOf(0))
        assertNull(unknown.lineOf(1))
    }

    @Test
    fun theDeckNamesOpenedSongsAsTheFolderOfThePlayingSong() {
        assertEquals("Opened songs", deckFolderLabelFor("Opened songs/one.flac", "Opened songs"))
    }

    @Test
    fun aTemplateThatShowsTheFolderItselfIsNotGivenASecondFolder() {
        val page: List<PageEntry> = listOf(PageEntry(index = 0, name = "Opened songs/same.flac"))
        val source: TrackRowLineSource = TrackRowLineSource.forPage(
            pageItems = page,
            template = "\$mi(folder)\$ / \$mi(file)\$",
            measureOf = { null },
            folderNameAt = { "A" },
        )
        assertEquals("A / same", source.lineOf(0))
    }

    @Test
    fun theMenuWithoutTrashLeavesItsEntryOut() {
        val actions: List<TrackMenuAction> = trackMenuActionsFor(includeTrash = false)
        assertFalse(TrackMenuAction.MOVE_TO_TRASH in actions)
        assertTrue(TrackMenuAction.PLAY in actions)
        assertEquals(5, actions.size)
        assertTrue(TrackMenuAction.MOVE_TO_TRASH in trackMenuActionsFor(includeTrash = true))
    }

    @Test
    fun aWritableTreeMatchesOnlyTheSameProviderAndTreeId() {
        val first: String = "content://com.android.externalstorage.documents/tree/primary%3AMusic"
        val second: String = "content://com.android.externalstorage.documents/tree/primary%3ABooks"
        val song: String = "$first/document/primary%3AMusic%2FA%2Fsame.flac"
        assertEquals(first, writableTreeHolding(song, listOf(second, first)))
        // A song under the second tree.
        val otherSong: String = "$second/document/primary%3ABooks%2FB%2Fsame.flac"
        assertEquals(second, writableTreeHolding(otherSong, listOf(first, second)))
        assertNull(writableTreeHolding("content://other.provider/document/opaque", listOf(first, second)))
        assertNull(writableTreeHolding(song, emptyList()))
    }
}
