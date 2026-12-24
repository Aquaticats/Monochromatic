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
import java.util.concurrent.CopyOnWriteArrayList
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

/** Tracks of a list long enough that answers arrive while it is being taken up. */
private const val LONG_LIST: Int = 20_000

/** How often the long list is made anew. */
private const val ROUNDS: Int = 5

/** Tracks of the shorter of the two lists whose lookups are timed. */
private const val SHORT_LIST: Int = 1_000

/** Lookups in one timed round. */
private const val LOOKUPS: Int = 1_000

/** Tracks of a list that reaches just into its second block of rows. */
private const val PAST_A_BLOCK: Int = ROWS_PER_BLOCK + 6

/** The path of the one song whose time is compared. */
private const val SONG: String = "Song.flac"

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

    /** An opening's answer is the whole of what the file holds, so nothing from before it stays. */
    @Test
    fun theOpeningsAnswerLeavesNothingFromBeforeIt() {
        /** The app's list. */
        val list: PackedTracks = listOfTracks(*everyForm())
        known.adopt(list)
        answer(mapOf(numbered(7) to loud, uriOf("Elsewhere.flac") to loud))
        known.opened(CHOSEN, emptyMap(), failed = false)
        assertNull(known.trackOf(numbered(7)))
        assertNull(known.trackOf(uriOf("Elsewhere.flac")))
    }

    /**
     * While a long list is taken up on its own thread, every track keeps being answered, and what arrives meanwhile
     * is what stays.
     */
    @Test(timeout = 60_000L)
    fun whatArrivesWhileAListIsTakenUpStays() {
        /** Threads the facts started. */
        val started: MutableList<Thread> = CopyOnWriteArrayList()
        /** Facts carrying over on a thread of their own, as the app's do. */
        val busy = MusicFolderKnownLevels { action -> started.add(thread { action() }) }
            .also { made -> made.switched(CHOSEN) }
        /** Every track, by address and path. */
        val tracks: Array<Pair<String, String>> =
            Array(LONG_LIST) { number -> numbered(number) to "%06d.flac".format(number) }
        busy.adopt(listOfTracks(*tracks))
        busy.opened(CHOSEN, tracks.associate { (uri, _) -> uri to loud }, failed = false)
        for (round in 0 until ROUNDS) {
            started.forEach { it.join() }
            /** The next list. */
            val next: PackedTracks = listOfTracks(*tracks)
            busy.adopt(next)
            // Read from the far end while the carrying over goes from the near one.
            for ((uri, _) in tracks.reversed()) {
                assertTrue("$uri lost its level", busy.trackOf(uri) != null)
            }
            started.forEach { it.join() }
            /** A list after that, during whose taking up every second track changes and the rest are forgotten. */
            val after: PackedTracks = listOfTracks(*tracks)
            busy.adopt(after)
            /** What this round's answer says. */
            val answered: Map<String, KnownTrack> = tracks.indices.associate { number ->
                tracks[number].first to if (number % 2 == 0) quiet else KnownTrack()
            }
            busy.answered(CHOSEN, answered, emptyList(), looked = true, failed = false, worked = false)
            started.forEach { it.join() }
            for (number in tracks.indices) {
                /** What stands now. */
                val expected: KnownTrack? = if (number % 2 == 0) quiet else null
                assertEquals("round $round track $number", expected, busy.trackOf(tracks[number].first))
            }
            busy.answered(
                CHOSEN, tracks.associate { (uri, _) -> uri to loud }, emptyList(), looked = true, failed = false,
                worked = false,
            )
        }
    }

    /**
     * Asking about a track the list does not hold does not go through the list: it costs about as much with a
     * hundred times the tracks. Comparing every row, as [PackedTracks.positionOfUri] does, would cost a hundred
     * times as much.
     */
    @Test(timeout = 60_000L)
    fun aMissingTrackIsNotSearchedRowByRow() {
        /** Facts over a short list and over a long one, taking turns below. */
        val (short, long) = listOf(SHORT_LIST, SHORT_LIST * 100).map { length ->
            MusicFolderKnownLevels { action -> action() }.also { made ->
                made.switched(CHOSEN)
                made.adopt(
                    listOfTracks(*Array(length) { number -> uriOf("%07d.flac".format(number)) to "%07d.flac".format(number) }),
                )
            }
        }
        /** Addresses neither list holds. */
        val missing: List<String> = List(LOOKUPS) { number -> uriOf("absent %07d.flac".format(number)) }

        /** Nanoseconds one round of lookups takes. */
        fun round(facts: MusicFolderKnownLevels): Long {
            /** When it started. */
            val started: Long = System.nanoTime()
            missing.forEach { uri -> assertNull(facts.trackOf(uri)) }
            return System.nanoTime() - started
        }

        /** The quickest round of each, the two taking turns so that what else runs weighs on both. */
        var shortest = Long.MAX_VALUE
        /** The same for the long list. */
        var longest = Long.MAX_VALUE
        repeat(ROUNDS) {
            shortest = minOf(shortest, round(short))
            longest = minOf(longest, round(long))
        }
        println("$LOOKUPS absent tracks: ${shortest / 1000} us over $SHORT_LIST, ${longest / 1000} us over 100 times that")
        assertTrue("$longest ns against $shortest ns", longest < shortest * 10)
    }

    /** The address and path of song [number] of the rescanned folder. */
    private fun song(number: Int): Pair<String, String> = "%05d.flac".format(number).let { name -> uriOf(name) to name }

    /** A walk of [listed]'s folder that finds the songs [found], those in [changed] with another size. */
    private fun rescan(listed: PackedTracks, found: Iterable<Int>, changed: Set<Int> = emptySet()): PackedTracks {
        /** The comparison, as the walk makes it. */
        val walk = FolderRescanList(listed, "")
        for (number in found) {
            val (uri, path) = song(number)
            walk.add(uri, path, if (number in changed) 2L else 1L, 1L, path)
        }
        return walk.result(complete = true).listed
    }

    /**
     * A rescan that adds a song gives a list that shares the full blocks of rows and holds a copy of the last one.
     * What arrives between that copy and the new list's installing is in the new list, a song that went keeps its
     * level, and a file that changed does not show the level of what it was.
     */
    @Test
    fun aRescansCopiedBlockLosesNoLevel() {
        /** The list before: one full block and a few rows more. */
        val before: PackedTracks = listOfTracks(*Array(PAST_A_BLOCK) { number -> song(number) })
        known.adopt(before)
        /** Songs: of the full block and of the last one. */
        val first = 5
        val last: Int = PAST_A_BLOCK - 1
        known.opened(
            CHOSEN,
            listOf(0, first, first + 1, last - 1, last - 2, last - 3).associate { number -> song(number).first to loud },
            failed = false,
        )
        // One song of the full block went, one of each block changed, and one is new.
        /** The list the walk made; its last block is a copy by now. */
        val after: PackedTracks = rescan(
            before,
            (0..PAST_A_BLOCK).filter { number -> number != first },
            changed = setOf(first + 1, last - 3),
        )
        // Arrives while the old list is still the app's.
        answer(mapOf(song(last).first to quiet, song(last - 2).first to KnownTrack()))
        known.adopt(after)
        assertEquals("a level that arrived after the copy", quiet, inColumns(after, song(last).first))
        assertNull("one forgotten after the copy", known.trackOf(song(last - 2).first))
        assertEquals(loud, inColumns(after, song(last - 1).first))
        assertEquals(loud, inColumns(after, song(0).first))
        assertEquals("the song that went", loud, known.trackOf(song(first).first))
        assertNull("a changed file of a full block", known.trackOf(song(first + 1).first))
        assertNull("a changed file of the copied block", known.trackOf(song(last - 3).first))
        /** And the song comes back with its level. */
        val back: PackedTracks = rescan(after, 0..PAST_A_BLOCK)
        known.adopt(back)
        assertEquals(loud, inColumns(back, song(first).first))
    }

    /** When most of a list went it is written anew, and what arrives meanwhile is in the new rows too. */
    @Test
    fun aListWrittenAnewLosesNoLevel() {
        /** The list before. */
        val before: PackedTracks = listOfTracks(*Array(10) { number -> song(number) })
        known.adopt(before)
        known.opened(CHOSEN, mapOf(song(0).first to loud, song(9).first to loud), failed = false)
        /** What is left, in rows of its own. */
        val after: PackedTracks = rescan(before, 0..2)
        assertEquals("written anew", 3, after.rows.count)
        answer(mapOf(song(1).first to quiet))
        known.adopt(after)
        assertEquals(loud, inColumns(after, song(0).first))
        assertEquals(quiet, inColumns(after, song(1).first))
        assertEquals("a song that went", loud, known.trackOf(song(9).first))
    }

    /** One walk of the list [listed] of the single song [SONG], found with this size and time. */
    private fun walkOfOne(listed: PackedTracks, modifiedMs: Long, sizeBytes: Long = 1L): PackedTracks {
        /** The comparison, as the walk makes it. */
        val walk = FolderRescanList(listed, "")
        walk.add(uriOf(SONG), SONG, sizeBytes, modifiedMs, SONG)
        return walk.result(complete = true).listed
    }

    /** A list of the single song [SONG] with this time, its level known. */
    private fun listedWithItsLevel(modifiedMs: Long): PackedTracks {
        /** The list being made. */
        val builder = PackedTracksBuilder()
        builder.add(uri = uriOf(SONG), displayPath = SONG, sizeBytes = 1L, modifiedMs = modifiedMs)
        /** The list. */
        val list: PackedTracks = builder.snapshot()
        known.adopt(list)
        known.opened(CHOSEN, mapOf(uriOf(SONG) to loud), failed = false)
        return list
    }

    /**
     * The media index gives a file's time in whole seconds and a walk of the folder in milliseconds: the same
     * second is the same time, whichever of the two listed the song first, and the level stays.
     */
    @Test
    fun aTimeInWholeSecondsAndOneInItsMillisecondsAreTheSameTime() {
        /** As the media index listed it. */
        val indexed: PackedTracks = listedWithItsLevel(modifiedMs = 5_000L)
        assertEquals(loud, inColumns(walkOfOne(indexed, modifiedMs = 5_123L), uriOf(SONG)))
        /** As a walk listed it, then compared with the index's whole seconds. */
        val walked: PackedTracks = listedWithItsLevel(modifiedMs = 5_123L)
        walkOfOne(walked, modifiedMs = 5_000L)
        assertEquals(loud, inColumns(walked, uriOf(SONG)))
        assertEquals("the finer time stays", 5_123L, walked.modifiedMsAt(0))
    }

    /** A file that did change is still seen as changed, also after the index rounded its time. */
    @Test
    fun aFileThatChangedStillLosesItsLevel() {
        /** The changes: another second from either kind of time, another millisecond, and another size. */
        val changes: List<Triple<Long, Long, Long>> = listOf(
            Triple(5_000L, 6_123L, 1L),
            Triple(5_123L, 6_000L, 1L),
            Triple(5_123L, 5_456L, 1L),
            Triple(5_000L, 5_123L, 2L),
        )
        for ((before, after, size) in changes) {
            /** The list before. */
            val list: PackedTracks = listedWithItsLevel(modifiedMs = before)
            /** After the walk. */
            val walked: PackedTracks = walkOfOne(list, modifiedMs = after, sizeBytes = size)
            assertNull("$before to $after, size $size", inColumns(walked, uriOf(SONG)))
        }
        // The index's rounding in between does not hide a change within that second.
        /** As a walk listed it. */
        val list: PackedTracks = listedWithItsLevel(modifiedMs = 5_123L)
        walkOfOne(list, modifiedMs = 5_000L)
        assertNull(inColumns(walkOfOne(list, modifiedMs = 5_456L), uriOf(SONG)))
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
