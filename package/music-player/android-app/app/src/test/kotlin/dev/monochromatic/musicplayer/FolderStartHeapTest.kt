// The heap the app holds, on the whole way of a start with a folder that holds its cache: the folder's file read by the
// folder's owner, the walk, the levels known, a measuring begun.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import androidx.compose.runtime.snapshots.Snapshot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Songs of the library. */
private const val SONGS: Int = 100_000

/** Bytes a song the app may rest in with a listed folder; a second list is about 110 on top, a map of facts more. */
private const val INDEX_RESTING_CEILING: Long = 135L

/** The same for a provider whose addresses no path gives: a pair or a map entry of strings is over 100 on top. */
private const val PROVIDER_RESTING_CEILING: Long = 165L

/** Bytes a song at the most: the list, and what one run of the kept list's rows takes while it is read. */
private const val INDEX_PEAK_CEILING: Long = 140L

/** Bytes a song while the sweep's listing of the index is in hand: a second packed list is over 90 on top. */
private const val SWEEP_LISTING_CEILING: Long = 135L

/** Bytes a song with the kept list read before any list is installed: its rows with the levels in them. */
private const val EARLY_KEPT_CEILING: Long = 120L

/** Bytes a song more that a begun measuring may hold: its plan; a second listing is over 90 on top. */
private const val MEASURING_MORE_CEILING: Long = 40L

/** Bytes a song while the walk's list takes the first one's place: two packed lists and one run's objects. */
private const val PROVIDER_PEAK_CEILING: Long = 170L

/** Bytes a song while the index is listed beside a kept list read before it: the only two lists of a start. */
private const val TWO_LISTS_CEILING: Long = 210L

/** Bytes a song of a kept list no path of which has an address yet: its levels and lengths, by path. */
private const val UNNAMED_CEILING: Long = 130L

/** A provider whose addresses are not made from paths. */
private const val OPAQUE_AUTHORITY: String = "invented.documents"

/** No state of a start with a kept folder holds an object for every song. */
@RunWith(RobolectricTestRunner::class)
class FolderStartHeapTest {
    private val application: Application = ApplicationProvider.getApplicationContext()

    @Before
    fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
    }

    @Test
    fun aStartWithAKeptFolderOfTheIndex() {
        probeTime("folder index start")
        val tree: Uri = listedTree()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val states = States("index", SONGS)
        val scanned: ListedScan = scanTheIndexedFolder()
        probeTime("folder index scanned")
        scanned.answer = null
        scanned.library = null
        val listed: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        states.settled("listed")

        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        var lookSampled = false
        val native = AnsweringNative(beforeAdding = {
            if (!lookSampled) {
                lookSampled = true
                states.between("the walk is sent to the folder's file")
            }
        })
        val owner: MusicFolderOwner = heapTestOwner(application, native, known, states, NoHeldLists)
        owner.follow { tree.toString() }
        known.adopt(listed)
        // Opened paths are below the chosen folder.
        native.opens(SONGS, listed::pathAt, listed::sizeBytesAt, listed::modifiedMsAt) { run ->
            if (run == keptListRunCount(SONGS) - 2) {
                states.between("all runs of the kept list but the last are in")
            }
        }
        states.settled("kept list read")
        probeTime("folder index kept read")

        var walk: FolderWalkResult? = walkOver(listed, tree)
        states.between("the walk's answer is held")
        owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
        walk = null
        states.settled("walked")

        native.answer(::lookedAnswer)
        val levelled: Long = states.settled("levels known")
        assertEquals(0.5f, known.trackOf(listed.uriAt(0))?.gain)

        var sweepListing = 0L
        var measuring = 0L
        measureTheFirst(
            application,
            known,
            atListed = { sweepListing = states.between("the sweep has listed the index") },
        ) { measuring = states.settled("measuring") }
        probeTime("folder index measured")
        println("index: highest ${states.peak}, levelled $levelled, measuring $measuring")
        assertTrue("a listed folder rests in $levelled bytes a song", levelled <= INDEX_RESTING_CEILING)
        assertTrue("a measuring holds $measuring bytes a song", measuring <= INDEX_RESTING_CEILING + MEASURING_MORE_CEILING)
        assertTrue("a start held ${states.peak} bytes a song at once", states.peak <= INDEX_PEAK_CEILING)
        assertTrue("the sweep's listing made $sweepListing bytes a song", sweepListing <= SWEEP_LISTING_CEILING)
        scanned.search.close()
        owner.follow { null }
    }

    @Test
    fun aKeptListNoAddressIsKnownForKeepsOnlyItsLevels() {
        val tree: Uri = DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "root")
        val pathOf: (Int) -> String = { song -> listedFolderOf(song).removePrefix("Music/") + listedNameOf(song) }
        val states = States("provider, no address known", SONGS)
        val native = AnsweringNative()
        val owner: MusicFolderOwner =
            heapTestOwner(application, native, MusicFolderKnownLevels(later = { it() }), states, NoHeldLists)
        owner.follow { tree.toString() }
        native.opens(SONGS, pathOf)
        val kept: Long = states.settled("kept list read, no address known")
        assertTrue("runs no listing has named hold $kept bytes a song", kept <= UNNAMED_CEILING)
        owner.follow { null }
    }

    @Test
    fun aKeptListReadBeforeAnyListIsInstalledKeepsNoMapByAddress() {
        probeTime("folder kept-first start")
        val tree: Uri = listedTree()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        // The same songs listed once before the counting starts give the paths the kept list names.
        val paths: List<String> = List(SONGS) { song -> listedFolderOf(song).removePrefix("Music/") + listedNameOf(song) }
        val states = States("index, kept list first", SONGS)
        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        val native = AnsweringNative()
        val owner: MusicFolderOwner = heapTestOwner(application, native, known, states, NoHeldLists)
        owner.follow { tree.toString() }
        native.opens(SONGS, paths::get)
        val early: Long = states.settled("kept list read, nothing installed")
        var listing = 0L
        val scanned: ListedScan = scanListing { onBatch ->
            val indexed: List<Track> =
                FolderIndexSource.query(ApplicationProvider.getApplicationContext<Application>(), tree)!!
            listing = states.between("the index is listed beside the kept list")
            onBatch(indexed)
            indexed
        }
        scanned.answer = null
        scanned.library = null
        val listed: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(listed)
        states.settled("installed")
        // Every level the file held is found under the installed list.
        for (song in 0 until SONGS step 997) {
            val at: Int = listed.positionOfPath(paths[song])
            assertEquals(if (song % 2 == 0) 0.5f else null, known.trackOf(listed.uriAt(at))?.gain)
        }
        assertTrue("a kept list read first holds $early bytes a song", early <= EARLY_KEPT_CEILING)
        assertTrue("the listing beside it makes $listing bytes a song", listing <= TWO_LISTS_CEILING)
        scanned.search.close()
        owner.follow { null }
    }

    @Test
    fun aStartWithAKeptFolderOfAProviderWithOpaqueAddresses() {
        startWithOpaqueHeldList(sealed = true, way = "provider")
    }

    @Test
    fun aStartWithAClearKeptFolderOfAProviderWithOpaqueAddresses() {
        startWithOpaqueHeldList(sealed = false, way = "provider clear")
    }

    /** Starts a provider folder from a held list, sealed or clear, and counts the heap at each step. */
    private fun startWithOpaqueHeldList(sealed: Boolean, way: String) {
        probeTime("folder $way start")
        val tree: Uri = DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "root")
        val directory = File(application.noBackupFilesDir, "held-heap")
        val heldLists = MusicFolderHeldListFiles(directory, seal = { it }, unseal = { it })
        val pathOf: (Int) -> String = { song -> listedFolderOf(song).removePrefix("Music/") + listedNameOf(song) }
        assertTrue(
            heldLists.write(
                tree.toString(),
                List(SONGS) { song ->
                    DocumentsContract.buildDocumentUriUsingTree(tree, "opaque-document-$song").toString() to pathOf(song)
                },
                sealed = sealed,
            ),
        )
        probeTime("folder $way held list written")
        LibraryRoot.save(application, tree)
        val states = States(way, SONGS)
        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        var lookSampled = false
        val native = AnsweringNative(beforeAdding = {
            if (!lookSampled) {
                lookSampled = true
                states.between("the walk is sent to the folder's file")
            }
        })
        val owner: MusicFolderOwner = heapTestOwner(application, native, known, states, heldLists)
        // The way of the player's first list: the owner's list, then the rows the player installs.
        /** Start of reading the held list, in nanoseconds. */
        val readStarted: Long = System.nanoTime()
        var pairs: List<Pair<String, String>>? = runBlocking { owner.listOf(tree.toString()).await() }
        /** Time reading the held list took, in milliseconds. */
        val readMs: Long = (System.nanoTime() - readStarted) / 1_000_000L
        states.between("the held list is read")
        var rows: List<Track>? = rowsOfFileList(pairs!!, owner.takeFileFacts(tree.toString()), tree.toString())
        probeTime("folder $way rows of file list done")
        var scanned: ListedScan = scanListing { onBatch -> rows!!.also { onBatch(it) } }
        pairs = null
        rows = null
        scanned.answer = null
        scanned.library = null
        shadowOf(Looper.getMainLooper()).idle()
        var listed: PackedTracks? = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(listed)
        states.settled("first list shown")

        native.opens(SONGS, pathOf) { run ->
            if (run == keptListRunCount(SONGS) - 2) {
                states.between("all runs of the kept list but the last are in")
            }
        }
        states.settled("kept list read")

        var walk: FolderWalkResult? = walkOver(listed!!, tree)
        // The test keeps no hold of the first list: whoever still has it is the app.
        listed = null
        states.between("the walk's answer is held")
        owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
        // The walk has sizes and times the held list lacked, so the player installs its list in place of the first.
        var walked: List<Track>? = walk!!.tracks
        walk = null
        scanned = scanListing(into = scanned) { onBatch -> walked!!.also { onBatch(it) } }
        walked = null
        scanned.answer = null
        scanned.library = null
        shadowOf(Looper.getMainLooper()).idle()
        known.adopt(scanned.controller.listedRows()!!.packedRows()!!)
        // Compose keeps the screen's state before the last write, and with it the first list, until later writes.
        // The running app writes it all the time; here a few writes stand for that.
        for (mode in listOf(PlaybackMode.SHUFFLE_ALL, PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_ALL)) {
            scanned.controller.setPlaybackMode(mode)
            Snapshot.sendApplyNotifications()
        }
        states.settled("walked")
        native.answer(::lookedAnswer)
        val levelled: Long = states.settled("levels known")
        assertEquals(0.5f, known.trackOf(scanned.controller.listedRows()!![0].uri)?.gain)
        println("$way: highest ${states.peak}, levelled $levelled, readMs=$readMs")
        assertTrue("a provider's folder rests in $levelled bytes a song", levelled <= PROVIDER_RESTING_CEILING)
        assertTrue("a start held ${states.peak} bytes a song at once", states.peak <= PROVIDER_PEAK_CEILING)
        scanned.search.close()
        owner.follow { null }
    }
}
