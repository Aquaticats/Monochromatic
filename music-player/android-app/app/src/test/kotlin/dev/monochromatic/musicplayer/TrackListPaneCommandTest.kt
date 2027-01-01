package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.KeyOpenRowMenu
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The menu command consumes its key only when the ringed row's menu can open. */
class TrackListPaneCommandTest {
    private val entries: List<TrackListEntry> = listOf(
        TrackListEntry.RowEntry(
            TrackRowModel(
                indexInLibrary = 7,
                title = "Song",
                supportingLine = null,
                isCurrent = false,
            ),
        ),
    )

    private fun menuCommand(openMenuAt: (Int) -> Boolean): Boolean = trackListCommand(
        command = KeyOpenRowMenu,
        entries = entries,
        selectable = listOf(true),
        ringPosition = 0,
        page = 1,
        onRing = {},
        onPlay = {},
        refocus = {},
        openMenuAt = openMenuAt,
        runRowAction = null,
    )

    @Test
    fun menuCommandIsConsumedWhenItsAnchorOpensTheMenu() {
        var openedAt: Int? = null
        val consumed: Boolean = menuCommand { at ->
            openedAt = at
            true
        }
        assertTrue(consumed)
        assertEquals(0, openedAt)
    }

    @Test
    fun menuCommandIsNotConsumedWhenTheRingedRowHasNoLaidOutAnchor() {
        var asked: Boolean = false
        val consumed: Boolean = menuCommand { _ ->
            asked = true
            false
        }
        assertTrue(asked)
        assertFalse("an unopened menu must leave the key for the next handler", consumed)
    }
}
