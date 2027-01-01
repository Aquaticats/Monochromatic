// A kept list that arrives after the walk showed rows takes their place in the player.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the classes under test are internal to it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `Looper` is a thread's queue of work; the main one belongs to the screen's thread.
// Why:      the test runs the screen thread's work itself.
//
// In TS you'd write (pseudocode):
// ```ts
// // the event loop
// ```
import android.os.Looper
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.Session
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Drives the scan, the choice of the first list and the controller as a launch of a chosen folder does. */
@RunWith(RobolectricTestRunner::class)
class ListTakesPlaceTest {
    /** What the walk reads first: the second folder of the library. */
    private val walkRows: List<Track> =
        listOf(Track("uri:b1", "b/1.flac"), Track("uri:b2", "b/2.flac"), Track("uri:b3", "b/3.flac"))

    /** The folder's kept list, which holds a folder before the walked one. */
    private val kept: List<Pair<String, String>> =
        listOf("uri:a1" to "a/1.flac", "uri:a2" to "a/2.flac") + walkRows.map { it.uri to it.displayPath }

    /**
     * Loads the folder as a launch does, with the kept list arriving after the walk's rows are shown. [person] acts
     * between the two, on the screen's thread. The caller closes [search].
     */
    @OptIn(DelicateCoroutinesApi::class)
    private fun loadWhere(controller: PlayerController, search: SearchHost, person: () -> Unit) {
        val list: CompletableDeferred<List<Pair<String, String>>> = CompletableDeferred()
        var took = false
        val scanning = GlobalScope.async(Dispatchers.Default) {
            LibraryScanner(controller, search).scan(
                source = { onBatch ->
                    val first: FirstListOfFolder = firstListOfFolder(
                        walkScope = this,
                        fileList = list,
                        walk = { show ->
                            show(walkRows)
                            while (controller.urisSnapshot().size < walkRows.size) {
                                delay(5L)
                            }
                            withContext(Dispatchers.Main) {
                                person()
                            }
                            list.complete(kept)
                            awaitCancellation()
                        },
                        onBatch = onBatch,
                    )
                    took = first.takesPlace
                    first.listing
                },
                publish = { built ->
                    if (!took) {
                        controller.reconcileBuilt(built, feedSearch = false)
                    }
                },
                replacesBatches = { took },
            )
        }
        while (!scanning.isCompleted) {
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(5L)
        }
        runBlocking { scanning.await() }.use { outcome ->
            controller.keepingTheLookedAtRow {
                controller.finishBuilt(outcome.final!!.built, playSession(), feedSearch = false)
            }
            runBlocking { outcome.complete() }
        }
    }

    @Test(timeout = 30_000L)
    fun theSongPlaysOnTheLookedAtRowIsNamedAndNothingIsShownTwice() {
        val search = SearchHost()
        val engine = FakeAudioEngine()
        val controller = PlayerController(engine)
        var loadsBefore = -1
        // The person starts the third song and looks at the second one.
        loadWhere(controller, search) {
            controller.playIndex(2)
            controller.lookedAtRow = { 1 }
            loadsBefore = engine.loadCount
        }
        assertEquals(kept.map { it.first }, controller.urisSnapshot())
        assertEquals("uri:b3", engine.loadedUri)
        assertEquals("the playing song is not loaded again", loadsBefore, engine.loadCount)
        assertEquals("uri:b3", controller.uriAt(controller.uiState.currentIndex!!))
        assertEquals("uri:b2", controller.uriAt(controller.uiState.keptInView!!.row))
        search.close()
    }

    @Test(timeout = 30_000L)
    fun thePageOfTheLookedAtRowStaysShownAndNothingIsChosen() {
        val search = SearchHost()
        val controller = PlayerController(FakeAudioEngine())
        loadWhere(controller, search) { controller.lookedAtRow = { 1 } }
        // The walk's rows were one page; the whole list has a page for each folder, the other folder first.
        assertEquals("b", controller.uiState.pageLabels[controller.uiState.selectedPage])
        assertEquals("uri:b2", controller.uriAt(controller.uiState.keptInView!!.row))
        // Nothing was chosen by the replacement, so the restore of the last place after the load is the only one.
        assertEquals(null, controller.uiState.currentIndex)
        search.close()
    }
}
