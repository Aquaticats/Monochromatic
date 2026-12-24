// What a sweep keeps of the library to name the songs it measures.

package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Test

/** The songs looked up by address. */
class TracksByAddressTest {
    /** Only the wanted songs are kept, and an address the library lacks has none. */
    @Test
    fun onlyTheWantedSongsAreKept() {
        val library: List<Track> = (0 until 100).map { number -> Track(uri = "invented:$number", displayPath = "$number") }
        val found: Map<String, Track> = tracksByAddress(library, listOf("invented:7", "invented:3", "invented:200"))
        assertEquals(mapOf("invented:3" to library[3], "invented:7" to library[7]), found)
    }
}
