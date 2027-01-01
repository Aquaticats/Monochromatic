// The player over a library that is a view of a packed list: a scan that adds songs keeps the playing song at its new
// place, and a rescan that finds songs gone takes them off the list.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.buildLibrary
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** The playing song of a packed library across new lists. */
@RunWith(RobolectricTestRunner::class)
class PackedLibraryPlayingPlaceTest {
    /** A library over a packed list of the songs named. */
    private fun library(vararg names: String): BuiltLibrary {
        val builder = PackedTracksBuilder()
        for (name in names) {
            builder.add(uri = "u-$name", displayPath = "Music/$name.flac", sizeBytes = 1L, modifiedMs = 1L)
        }
        return buildLibrary(LibraryRows(builder.snapshot()))
    }

    /** Songs added before the playing one move it down the list; songs gone leave the list. */
    @Test
    fun addingAndRemovingSongsKeepsWhatPlays() {
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(library("b", "d"), feedSearch = false)
        controller.playIndex(1)
        controller.reconcileBuilt(library("d", "c", "a", "b"), feedSearch = false)
        assertEquals(3, controller.indexOfUri("u-d"))
        assertEquals("u-d", controller.loadedUriSnapshot())
        assertEquals(3, controller.uiState.currentIndex)
        controller.reconcileBuilt(library("d", "c"), feedSearch = false)
        assertEquals(listOf("u-c", "u-d"), controller.urisSnapshot())
        assertEquals(1, controller.uiState.currentIndex)
        assertEquals(listOf("c.flac", "d.flac"), controller.libraryTracks().map { track -> track.displayPath })
    }
}
