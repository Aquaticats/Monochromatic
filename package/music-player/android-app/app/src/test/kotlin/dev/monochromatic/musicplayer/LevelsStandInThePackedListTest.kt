// What is known of a track's level stands in the columns of the app's packed list, and stays there over new lists.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the classes under test are used without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     each `import` makes one name of another package usable here without its full path.
// Why:      addresses are built with Android's own class, under Robolectric (Android's classes on the host), and
//           checked with JUnit's assertions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildDocumentUriUsingTree, assertEquals } from "./test-tools";
// ```
import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** The invented chosen folder. */
private const val CHOSEN: String = "chosen"

/** How often the writing thread swaps a track's facts while another reads them. */
private const val SWAPS: Int = 20_000

/** Where known levels stand, and that they follow the app's list. */
@RunWith(RobolectricTestRunner::class)
class LevelsStandInThePackedListTest {
    /** The granted tree of a phone's own storage, whose addresses follow from the paths. */
    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    /** The facts under test, running their callbacks and their carrying over at once. */
    private val known = MusicFolderKnownLevels { action -> action() }.also { made -> made.switched(CHOSEN) }

    /** A whole measurement. */
    private val loud = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5)

    /** Another one, different in every value. */
    private val quiet = KnownTrack(gain = 0.25f, kind = 3, peak = 0.4f, seconds = 100.0)

    /** Puts the process's own owner back after the case that replaced it. */
    @After
    fun forgetTheOwner() {
        MusicFolderProcessOwner.replaceForTests(null)
    }

    /** The address a phone's storage gives the file at [path]. */
    private fun uriOf(path: String): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString()

    /** An address of another provider, which no path gives: a document id that is a number. */
    private fun numbered(number: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "msf:$number").toString()

    /** A list of its own builder holding each address under its path. */
    private fun listOfTracks(vararg tracks: Pair<String, String>): PackedTracks {
        /** The list being made. */
        val builder = PackedTracksBuilder()
        for ((uri, path) in tracks) {
            builder.add(uri = uri, displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
        }
        return builder.snapshot()
    }

    /** What the columns of [list] hold about [uri]. */
    private fun inColumns(list: PackedTracks, uri: String): KnownTrack? = list.knownAt(list.positionOfUri(uri))

    /** Answers one look with [tracks]. */
    private fun answer(tracks: Map<String, KnownTrack>) {
        known.answered(CHOSEN, tracks, emptyList(), looked = true, failed = false, worked = false)
    }

    /** A list of one track per form of address: from the path, a number, an id as text and a whole address. */
    private fun everyForm(): Array<Pair<String, String>> = arrayOf(
        uriOf("Mix/é % #.flac") to "Mix/é % #.flac",
        numbered(7) to "Seven.flac",
        DocumentsContract.buildDocumentUriUsingTree(tree, "opaque-id").toString() to "Opaque.flac",
        "content://invented/whole?id=1" to "Whole.flac",
    )

    /** An answer for tracks of the app's list goes into its columns, whatever form their address has. */
    @Test
    fun anAnswerForATrackOfTheListStandsInItsColumns() {
        /** The app's list. */
        val list: PackedTracks = listOfTracks(*everyForm())
        known.adopt(list)
        known.opened(CHOSEN, everyForm().associate { (uri, _) -> uri to loud }, failed = false)
        for ((uri, _) in everyForm()) {
            assertEquals(uri, loud, inColumns(list, uri))
            assertEquals(uri, loud, known.trackOf(uri))
        }
    }

    /** A level known before there is a list, or before its song is in it, is kept and then stands in the columns. */
    @Test
    fun aLevelKnownBeforeItsSongIsInTheListIsKept() {
        /** A scan's rows, added one batch after another. */
        val builder = PackedTracksBuilder()
        known.opened(CHOSEN, everyForm().associate { (uri, _) -> uri to loud }, failed = false)
        for ((uri, path) in everyForm()) {
            assertEquals("kept without a list", loud, known.trackOf(uri))
            builder.add(uri = uri, displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
            /** The list with this batch. */
            val list: PackedTracks = builder.snapshot()
            known.adopt(list)
            assertEquals(uri, loud, inColumns(list, uri))
        }
    }

    /** A song keeps its level when the list is made anew, by a rescan's own rows. */
    @Test
    fun aNewListGetsWhatTheOneBeforeHeld() {
        /** The list before the rescan. */
        val before: PackedTracks = listOfTracks(*everyForm())
        known.adopt(before)
        known.opened(CHOSEN, everyForm().associate { (uri, _) -> uri to loud }, failed = false)
        /** The rescan found the same songs and one more, which sorts before them. */
        val after: PackedTracks = listOfTracks(uriOf("A.flac") to "A.flac", *everyForm())
        known.adopt(after)
        for ((uri, _) in everyForm()) {
            assertEquals(uri, loud, inColumns(after, uri))
        }
        assertNull("nothing is known of the new one", known.trackOf(uriOf("A.flac")))
    }

    /** A level of a song that left the list is kept, changes with later answers, and returns with the song. */
    @Test
    fun aLevelOfASongThatLeftTheListIsKept() {
        /** The song that leaves. */
        val gone: Pair<String, String> = numbered(7) to "Seven.flac"
        known.adopt(listOfTracks(*everyForm()))
        known.opened(CHOSEN, mapOf(gone.first to loud), failed = false)
        known.adopt(listOfTracks(uriOf("A.flac") to "A.flac"))
        assertEquals(loud, known.trackOf(gone.first))
        answer(mapOf(gone.first to quiet))
        assertEquals("a later answer changes it", quiet, known.trackOf(gone.first))
        /** A list that holds it again. */
        val back: PackedTracks = listOfTracks(gone)
        known.adopt(back)
        assertEquals(quiet, inColumns(back, gone.first))
    }

    /** A smaller view of the same rows leaves nothing behind. */
    @Test
    fun aSmallerListOfTheSameRowsLosesNoLevel() {
        /** One scan's rows. */
        val builder = PackedTracksBuilder()
        builder.add(uri = uriOf("B.flac"), displayPath = "B.flac", sizeBytes = 1L, modifiedMs = 1L)
        /** The rows as of the first batch. */
        val small: PackedTracks = builder.snapshot()
        builder.add(uri = uriOf("A.flac"), displayPath = "A.flac", sizeBytes = 1L, modifiedMs = 1L)
        /** The rows as of the second. */
        val large: PackedTracks = builder.snapshot()
        known.adopt(large)
        known.opened(CHOSEN, mapOf(uriOf("A.flac") to loud, uriOf("B.flac") to quiet), failed = false)
        known.adopt(small)
        assertEquals(loud, known.trackOf(uriOf("A.flac")))
        assertEquals(quiet, known.trackOf(uriOf("B.flac")))
        known.adopt(large)
        assertEquals(loud, inColumns(large, uriOf("A.flac")))
        assertEquals(quiet, inColumns(large, uriOf("B.flac")))
    }

    /** An app list that is not packed leaves what was known to be found by address. */
    @Test
    fun aListThatIsNotPackedKeepsWhatWasKnown() {
        /** The app's list. */
        val list: PackedTracks = listOfTracks(*everyForm())
        known.adopt(list)
        known.opened(CHOSEN, mapOf(numbered(7) to loud), failed = false)
        known.adopt(null)
        assertEquals(loud, known.trackOf(numbered(7)))
        assertNull("the list that was let go holds nothing", inColumns(list, numbered(7)))
    }

    /** A file that holds nothing about a track any longer is not answered by an older list. */
    @Test
    fun aForgottenLevelDoesNotComeBackFromTheListBefore() {
        known.adopt(listOfTracks(*everyForm()))
        known.opened(CHOSEN, mapOf(numbered(7) to loud), failed = false)
        known.adopt(listOfTracks(*everyForm()))
        answer(mapOf(numbered(7) to KnownTrack()))
        assertNull(known.trackOf(numbered(7)))
    }

    /** Another folder forgets everything; the same folder opened again keeps the list and fills it anew. */
    @Test
    fun aFolderSwitchForgetsTheLevels() {
        /** The app's list. */
        val list: PackedTracks = listOfTracks(*everyForm())
        known.adopt(list)
        known.opened(CHOSEN, mapOf(numbered(7) to loud), failed = false)
        known.switched(CHOSEN)
        assertNull(known.trackOf(numbered(7)))
        known.opened(CHOSEN, mapOf(numbered(7) to quiet), failed = false)
        assertEquals("the same list takes the new opening's", quiet, inColumns(list, numbered(7)))
        known.switched("other")
        assertNull(known.trackOf(numbered(7)))
    }

    /** A list the app held before the folder was first followed is kept, so the answers go into it. */
    @Test
    fun aListHeldBeforeTheFirstFollowIsFilled() {
        /** Facts not yet following any folder. */
        val fresh = MusicFolderKnownLevels { action -> action() }
        /** The app's list. */
        val list: PackedTracks = listOfTracks(*everyForm())
        fresh.adopt(list)
        fresh.switched(CHOSEN)
        fresh.opened(CHOSEN, mapOf(numbered(7) to loud), failed = false)
        assertEquals(loud, inColumns(list, numbered(7)))
    }

    /** A new list is taken up later, and until then the one before answers and takes the newer answers. */
    @Test
    fun untilANewListIsTakenUpTheOneBeforeAnswers() {
        /** Work waiting to run. */
        val waiting: MutableList<() -> Unit> = ArrayList()
        /** Facts whose carrying over waits. */
        val slow = MusicFolderKnownLevels { action -> waiting.add(action) }.also { made -> made.switched(CHOSEN) }
        slow.adopt(listOfTracks(*everyForm()))
        waiting.removeAt(0).invoke()
        slow.opened(CHOSEN, mapOf(numbered(7) to loud), failed = false)
        /** The next list. */
        val next: PackedTracks = listOfTracks(*everyForm())
        slow.adopt(next)
        assertEquals(loud, slow.trackOf(numbered(7)))
        slow.answered(CHOSEN, mapOf(numbered(7) to quiet), emptyList(), looked = true, failed = false, worked = false)
        while (waiting.isNotEmpty()) {
            waiting.removeAt(0).invoke()
        }
        assertEquals("the newer answer was carried over", quiet, inColumns(next, numbered(7)))
    }

    /** A library the controller installs is where the levels of its tracks are kept. */
    @Test
    fun theControllersListIsWhereLevelsAreKept() {
        /** The app's context. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** The owner standing in for the process's. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> error("no folder is opened here") },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) {}
                override fun forget(uris: List<String>) {}
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) {}
                override fun failed(folder: String, report: MusicFolderWriteFailureReport) {}
                override fun worked(folder: String) {}
            },
            control = { task -> task.run() },
            known = known,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        /** The controller, wired as the service wires it. */
        val controller = PlayerController(FakeAudioEngine())
        MusicFolderProcessOwner.keepLevelsInTheList(context, controller)
        known.opened(CHOSEN, mapOf(uriOf("A.flac") to loud), failed = false)
        /** The list the library is built over. */
        val list: PackedTracks = listOfTracks(uriOf("A.flac") to "A.flac")
        controller.openLibrary(LibraryRows(list))
        assertEquals(loud, inColumns(list, uriOf("A.flac")))
    }

    /** A thread that reads while another writes sees one answer's facts or the other's, never a mix. */
    @Test(timeout = 60_000L)
    fun aReaderOnAnotherThreadSeesWholeFacts() {
        /** The track both use. */
        val uri: String = uriOf("A.flac")
        known.adopt(listOfTracks(uri to "A.flac"))
        answer(mapOf(uri to loud))
        /** Set when the writer is through. */
        val done = AtomicBoolean(false)
        /** Reads that saw neither of the two answers whole. */
        val mixed = AtomicInteger(0)
        /** The reading thread. */
        val reader: Thread = thread {
            while (!done.get()) {
                /** What it sees. */
                val seen: KnownTrack? = known.trackOf(uri)
                if (seen != loud && seen != quiet) {
                    mixed.incrementAndGet()
                }
            }
        }
        repeat(SWAPS) { swap ->
            answer(mapOf(uri to if (swap % 2 == 0) quiet else loud))
        }
        done.set(true)
        reader.join()
        assertTrue("${mixed.get()} reads saw a mix", mixed.get() == 0)
    }
}
