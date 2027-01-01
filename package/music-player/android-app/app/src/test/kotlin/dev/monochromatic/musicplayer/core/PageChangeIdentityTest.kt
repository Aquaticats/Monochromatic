// Another folder is another page, even when its titles contain the titles of the folder shown before.
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class PageChangeIdentityTest {
    private fun rowsOf(folder: String, count: Int): List<TrackListEntry> = PlayerHostModel.rowEntriesFor(
        folderTitle = folder,
        pageItems = paginate(List(count) { index -> "$folder/Track $index.flac" }).single().entries,
        currentIndex = null,
        trackRowsTemplate = "",
        withSupportingLines = false,
    )

    @Test
    fun anotherFolderWithTheSameTitlesIsAPageChange() {
        assertFalse(isSamePageUpdate(pageIdentityOf(rowsOf("One", 2)), pageIdentityOf(rowsOf("Two", 3))))
    }

    @Test
    fun aFolderNameBeginningWithHalfACharacterHasAnIdentityRustCanHold() {
        val page = paginate(listOf("\uD83D mix/song.flac")).single()
        val identity = pageIdentity(page)
        assertEquals("folder:\uFFFD mix", identity)
        assertFalse(identity.any { character -> character.isSurrogate() })
    }
}
