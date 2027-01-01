// The library changes while a rescan is taken in: another install comes between the start and the end of the work.
// No case waits on a clock; the change is made from inside the work, by the list that is being read.

package dev.monochromatic.musicplayer

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** What left the library stays gone, and what joined it stays. */
@RunWith(RobolectricTestRunner::class)
class SongDeletedDuringARescanTest {
    /** One invented song. */
    private fun song(name: String): Track = Track(uri = "invented:$name-x", displayPath = "A/$name")

    /** The songs as a packed list. */
    private fun packed(vararg names: String): List<Track> {
        val builder = PackedTracksBuilder()
        for (name in names) {
            builder.add(uri = song(name).uri, displayPath = song(name).displayPath, sizeBytes = 1L, modifiedMs = 1L)
        }
        return LibraryRows(builder.snapshot())
    }

    /** [listed], which runs [meanwhile] the first time a song of it is read: on the thread that builds from it. */
    private fun during(listed: List<Track>, meanwhile: () -> Unit): List<Track> = object : AbstractList<Track>() {
        private var ran = false

        override val size: Int get() = listed.size

        override fun get(index: Int): Track {
            if (!ran) {
                ran = true
                meanwhile()
            }
            return listed[index]
        }
    }

    /** A controller holding [tracks]. */
    private fun holding(tracks: List<Track>): PlayerController =
        PlayerController(FakeAudioEngine()).also { controller -> controller.openLibrary(tracks) }

    /** The addresses the controller lists. */
    private fun listed(controller: PlayerController): List<String> = controller.urisSnapshot().toList()

    /** The addresses of the songs of [names]. */
    private fun uris(vararg names: String): List<String> = names.map { name -> song(name).uri }

    /** A song deleted while the pages are built does not come back. */
    @Test
    fun aSongDeletedDuringTheBuildStaysDeleted() {
        val controller: PlayerController = holding(packed("a", "b"))
        val scanned: List<Track> = during(listOf(song("a"), song("b"), song("c"))) {
            controller.reconcileLibrary(packed("a"))
        }
        runBlocking { controller.reconcileFromScan(scanned) }
        assertEquals(uris("a", "c"), listed(controller))
    }

    /** A song another reload added while the pages are built is kept. */
    @Test
    fun aSongAddedDuringTheBuildIsKept() {
        val controller: PlayerController = holding(packed("a"))
        val scanned: List<Track> = during(listOf(song("a"), song("c"))) {
            controller.reconcileLibrary(packed("a", "b"))
        }
        runBlocking { controller.reconcileFromScan(scanned) }
        assertEquals(uris("a", "b", "c"), listed(controller))
    }

    /** A folder left while the pages are built stays left. */
    @Test
    fun aLibraryClosedDuringTheBuildStaysClosed() {
        val controller: PlayerController = holding(packed("a"))
        val scanned: List<Track> = during(listOf(song("a"), song("c"))) { controller.closeLibrary() }
        runBlocking { controller.reconcileFromScan(scanned) }
        assertEquals(emptyList<String>(), listed(controller))
    }

    /** A song deleted while the folder was still walked does not come back, and the packed list stays packed. */
    @Test
    fun aSongDeletedDuringTheWalkStaysDeleted() {
        val controller: PlayerController = holding(packed("a", "b"))
        val since: LibraryAsItWas = controller.libraryNow()
        controller.reconcileLibrary(packed("a", "d"))
        runBlocking { controller.reconcileFromScan(packed("a", "b", "c"), since = since) }
        assertEquals(uris("a", "c", "d"), listed(controller))
        assertEquals(3, controller.listedRows()!!.size)
    }

    /** A list without changes made meanwhile is handed back as it is. */
    @Test
    fun nothingChangedAnswersTheSameList() {
        val controller: PlayerController = holding(packed("a"))
        val tracks: List<Track> = packed("a", "b")
        val now: LibraryAsItWas = controller.libraryNow()
        assertSame(tracks, withChangesSince(tracks, now, now))
    }

    /** A first load whose batches show: a song deleted between two of them stays gone, to the end of the load. */
    @Test
    fun aSongDeletedDuringALoadStaysDeleted() {
        val controller: PlayerController = holding(emptyList())
        val installs = ScanInstalls(controller)
        installs.part { controller.openLibrary(listOf(song("a"), song("b"))) }
        controller.reconcileLibrary(listOf(song("a")))
        installs.part { controller.openLibrary(listOf(song("a"), song("b"), song("c"))) }
        assertEquals(uris("a"), listed(controller))
        val ran: Boolean = runBlocking {
            installs.whole(packed("a", "b", "c")) { controller.openLibrary(packed("a", "b", "c")) }
        }
        assertEquals(false, ran)
        assertEquals(uris("a", "c"), listed(controller))
    }

    /** A load nobody else touched installs what it has, part and whole. */
    @Test
    fun aLoadNobodyElseTouchedInstallsItsOwn() {
        val controller: PlayerController = holding(emptyList())
        val installs = ScanInstalls(controller)
        installs.part { controller.openLibrary(listOf(song("a"))) }
        val ran: Boolean = runBlocking {
            installs.whole(packed("a", "b")) { controller.openLibrary(packed("a", "b")) }
        }
        assertEquals(true, ran)
        assertEquals(uris("a", "b"), listed(controller))
    }
}
