// Cost and answers of asking a packed list about a row by its place instead of by its address.
//
// In TS you'd write (pseudocode):
// ```ts
// // the tests share the player module's namespace
// ```
package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.SweepPlan
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the small cost cases: enough for an address a song to rise above the test's own work. */
private const val SONGS: Int = 20_000

/** Short and long library sizes of the growth case. */
private const val SMALL_SONGS: Int = 10_000
private const val LARGE_SONGS: Int = 100_000

/** How much cheaper a by-place route must be than the by-address route it replaces. */
private const val LEAST_ADVANTAGE: Long = 4L

/** Most bytes a song may grow by from the short to the long library in the growth case. */
private const val GROWTH_MARGIN_BYTES_PER_SONG: Long = 1L

/** The chosen folder, of a provider whose document ids follow its paths. */
private const val FOLDER: String = "content://com.android.externalstorage.documents/tree/primary%3AMusic"

/** Tree URI whose documents are addressed by path. */
private const val TREE: String = "content://com.android.externalstorage.documents/tree/primary%3AMusic"

/** A whole measurement. */
private val WHOLE: KnownTrack = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 60.0)

/** An estimate, which the sweep measures again. */
private val ESTIMATE: KnownTrack = KnownTrack(gain = 0.25f, kind = ESTIMATE_KIND)

/** The paths of the cases that must keep their answers: encoded names and equal leaf names in two folders. */
private val ANSWER_PATHS: List<String> = listOf(
    "A/Song.flac",
    "B/Song.flac",
    "A/Mix 50%: live/é.flac",
    "B/Mix 50%: live/é.flac",
    "A/Track 1.flac",
    "B/Track 2.flac",
)

/** Tree URI parsed once for building path-shaped addresses. */
private val TREE_URI: Uri by lazy { Uri.parse(TREE) }

/** Address of [path] under the chosen folder. */
private fun pathUri(path: String): String =
    DocumentsContract.buildDocumentUriUsingTree(TREE_URI, "primary:Music/$path").toString()

/** A path-ordered list of [songs] songs, each with its path-dependent address. */
private fun listOfSongs(songs: Int, pathOf: (Int) -> String = { number -> "%07d.flac".format(number) }): PackedTracks {
    /** The list being built. */
    val builder = PackedTracksBuilder()
    for (number in 0 until songs) {
        /** The song's path. */
        val path: String = pathOf(number)
        builder.add(
            uri = pathUri(path),
            displayPath = path,
            sizeBytes = 100L + number,
            modifiedMs = 1_000_000L + number * 1_000L,
            name = path.substringAfterLast('/'),
            unit = FOLDER,
        )
    }
    return builder.snapshot()
}

/** Bytes allocated while planning [list] with [byPlace] or by address. */
private fun planCostOf(list: PackedTracks, known: MusicFolderKnownLevels, byPlace: Boolean): Long {
    /** Every address of the list, as a view. */
    val uris = PackedUris(list)
    /** Measured check by place. */
    val measuredAt: (Int) -> Boolean = { at -> known.measuredWhole(list, at) }
    /** Measured check by address. */
    val measured: (String) -> Boolean = { uri -> known.measuredWhole(uri) }
    // Warm the classes and the iterators outside the counted call.
    if (byPlace) {
        SweepLedger.EMPTY.planOver(uris, list, retryFailed = false, measuredAt = measuredAt)
    } else {
        SweepLedger.EMPTY.planOver(uris, list, retryFailed = false, measured = measured)
    }
    return allocatedBytes {
        if (byPlace) {
            SweepLedger.EMPTY.planOver(uris, list, retryFailed = false, measuredAt = measuredAt)
        } else {
            SweepLedger.EMPTY.planOver(uris, list, retryFailed = false, measured = measured)
        }
    }
}

/** A list whose every row is measured, adopted so that its columns are the ones levels are kept in. */
private fun allMeasuredList(songs: Int): Pair<PackedTracks, MusicFolderKnownLevels> {
    /** The rows. */
    val list: PackedTracks = listOfSongs(songs)
    /** Facts keeping the rows' levels. */
    val known = MusicFolderKnownLevels { action -> action() }
    known.switched(FOLDER)
    known.adopt(list)
    for (position in list.indices) {
        list.setKnown(position, WHOLE)
    }
    return list to known
}

/** The bytes [known] allocates while taking [tracks] into [list] with or without their places. */
private fun takeOverCost(list: PackedTracks, known: MusicFolderKnownLevels, tracks: Map<String, KnownTrack>,
    placed: Map<String, Int>?, foundIn: PackedTracks?): Long {
    // Warm the classes and the maps outside the counted call.
    known.opened(FOLDER, emptyMap(), failed = false, placed = null, placedIn = null)
    return allocatedBytes {
        known.opened(FOLDER, tracks, failed = false, placed = placed, placedIn = foundIn)
    }
}

/** What the direct string comparison answers, used as the oracle beside the byte comparison. */
private fun sameFilesByStrings(left: PackedTracks, right: PackedTracks): Boolean =
    left.size == right.size && left.indices.all { at ->
        left.pathAt(at) == right.pathAt(at) && left.uriAt(at) == right.uriAt(at)
    }

/** What the signed comparison answers by strings, the oracle beside the byte comparison. */
private fun sameSignedByStrings(left: PackedTracks, right: PackedTracks): Boolean =
    sameFilesByStrings(left, right) && left.indices.all { at -> left.signatureAt(at) == right.signatureAt(at) }

/** Stand-in library handing out one opening answer and then ending. */
private class OneAnswerFacade(
    private val answer: MusicFolderAnswer,
    private val uris: Map<String, String>,
) : MusicFolderFacade {
    /** Answers still to hand out. */
    private val answers: ArrayDeque<MusicFolderAnswer> = ArrayDeque(listOf(answer))

    /** How often the facade was asked for a path's address. */
    var named: Int = 0

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.removeFirstOrNull()

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String? {
        named += 1
        return uris[path]
    }

    override fun close() = Unit
}

/** A row is asked by its place, and the answers do not change. */
@RunWith(RobolectricTestRunner::class)
class RowsAskedByPlaceTest {
    /** Planning a list already held builds no address for a song it leaves out. */
    @Test
    fun planningAMeasuredHeldListBuildsNoAddressPerSong() {
        /** Rows and their columns. */
        val (list, known) = allMeasuredList(SONGS)
        /** Bytes the by-place route allocates. */
        val byPlace: Long = planCostOf(list, known, byPlace = true)
        /** Bytes the by-address route allocates, the control. */
        val byAddress: Long = planCostOf(list, known, byPlace = false)
        println("planning $SONGS measured songs: by place $byPlace bytes, by address $byAddress bytes")
        assertEquals(
            0,
            SweepLedger.EMPTY.planOver(
                uris = PackedUris(list),
                list = list,
                retryFailed = false,
                measuredAt = { at -> known.measuredWhole(list, at) },
            ).todo.size,
        )
        assertTrue("by place $byPlace, by address $byAddress", byPlace * LEAST_ADVANTAGE <= byAddress)
    }

    /** Comparing two lists that share their row blocks builds no address for a song. */
    @Test
    fun comparingListsThatShareTheirBlocksBuildsNoAddressPerSong() {
        /** The list. */
        val list: PackedTracks = listOfSongs(SONGS)
        /** A second list over the very same row blocks and order. */
        val same = PackedTracks(list.rows, list.order.copyOf())
        // Warm the classes and the fast path on a short pair.
        val small: PackedTracks = listOfSongs(8)
        assertTrue(small.holdsTheSameFiles(PackedTracks(small.rows, small.order.copyOf())))
        /** Bytes the byte comparison allocates. */
        val byBytes: Long = allocatedBytes {
            assertTrue(list.holdsTheSameFiles(same))
            assertTrue(list.holdsTheSameSignedFiles(same))
        }
        /** Bytes the string comparison allocates, the control. */
        val byStrings: Long = allocatedBytes {
            assertTrue(sameFilesByStrings(list, same))
            assertTrue(sameSignedByStrings(list, same))
        }
        println("comparing $SONGS shared songs: by bytes $byBytes bytes, by strings $byStrings bytes")
        assertTrue("by bytes $byBytes, by strings $byStrings", byBytes * LEAST_ADVANTAGE <= byStrings)
    }

    /** Taking over runs in the list's own order builds no address for a song. */
    @Test
    fun takingOverRunsInTheListsOwnOrderBuildsNoAddressPerRow() {
        /** Rows whose levels are taken over. */
        val list: PackedTracks = listOfSongs(SONGS)
        /** Levels by address. */
        val tracks: Map<String, KnownTrack> = buildMap {
            for (position in list.indices) {
                put(list.uriAt(position), WHOLE)
            }
        }
        /** The row each address stands in. */
        val placed: Map<String, Int> = buildMap {
            for (position in list.indices) {
                put(list.uriAt(position), position)
            }
        }
        /** A fresh facts holder whose columns are those of [list]. */
        fun holder(): MusicFolderKnownLevels {
            /** The holder. */
            val known = MusicFolderKnownLevels { action -> action() }
            known.switched(FOLDER)
            known.adopt(list)
            return known
        }
        /** Bytes with the matched rows passed in. */
        val byPlace: Long = takeOverCost(list, holder(), tracks, placed, list)
        /** Bytes by address, the control. */
        val byAddress: Long = takeOverCost(list, holder(), tracks, null, null)
        println("taking over $SONGS opening songs: by place $byPlace bytes, by address $byAddress bytes")
        assertTrue("by place $byPlace, by address $byAddress", byPlace * LEAST_ADVANTAGE <= byAddress)
    }

    /** The cost per song of planning does not grow from ten thousand to a hundred thousand songs. */
    @Test
    fun planningCostPerSongDoesNotGrowFromTenThousandToAHundredThousandSongs() {
        /** Short list and its facts. */
        val (small, smallKnown) = allMeasuredList(SMALL_SONGS)
        /** Long list and its facts. */
        val (large, largeKnown) = allMeasuredList(LARGE_SONGS)
        /** Bytes a song at the short size. */
        val smallPerSong: Double = planCostOf(small, smallKnown, byPlace = true).toDouble() / SMALL_SONGS
        /** Bytes a song at the long size. */
        val largePerSong: Double = planCostOf(large, largeKnown, byPlace = true).toDouble() / LARGE_SONGS
        println("planning per song: $SMALL_SONGS songs $smallPerSong B, $LARGE_SONGS songs $largePerSong B")
        assertTrue(
            "short $smallPerSong B a song, long $largePerSong B a song",
            largePerSong <= smallPerSong + GROWTH_MARGIN_BYTES_PER_SONG,
        )
    }

    /**
     * A row of the list whose columns hold levels gives the answer by address, also on a list that is not those
     * columns'.
     */
    @Test
    fun measuredWholeByRowAgreesWithTheAnswerByAddress() {
        /** Rows with encoded names and equal leaf names in two folders. */
        val list: PackedTracks = listOfSongs(ANSWER_PATHS.size) { number -> ANSWER_PATHS[number] }
        /** Facts keeping the rows' levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched(FOLDER)
        known.adopt(list)
        list.setKnown(0, WHOLE)
        list.setKnown(1, ESTIMATE)
        list.setKnown(3, WHOLE)
        list.setKnown(4, WHOLE)
        for (position in list.indices) {
            assertEquals("position $position", known.measuredWhole(list.uriAt(position)), known.measuredWhole(position))
            assertEquals(
                "by list position $position",
                known.measuredWhole(list.uriAt(position)),
                known.measuredWhole(list, position),
            )
        }
        /** The same rows in another order, not the list the columns belong to. */
        val reordered = PackedTracks(list.rows, list.order.reversedArray())
        for (position in reordered.indices) {
            assertEquals(
                "another order at $position",
                known.measuredWhole(reordered.uriAt(position)),
                known.measuredWhole(reordered, position),
            )
        }
    }

    /** Planning by place gives the same plan as by address for measured, failed, changed and encoded songs. */
    @Test
    fun planningByPlaceAgreesWithPlanningByAddress() {
        /** Rows with encoded names and two folders sharing leaf names. */
        val list: PackedTracks = listOfSongs(ANSWER_PATHS.size) { number -> ANSWER_PATHS[number] }
        /** Facts keeping the rows' levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched(FOLDER)
        known.adopt(list)
        list.setKnown(0, WHOLE)
        list.setKnown(1, ESTIMATE)
        list.setKnown(3, WHOLE)
        list.setKnown(4, WHOLE)
        /** Addresses of the rows. */
        val uris: List<String> = list.indices.map { position -> list.uriAt(position) }
        /** Ledger with a swept song changed since and two failed songs, one changed since. */
        val ledger: SweepLedger = SweepLedger.EMPTY.record(
            done = listOf(uris[0] to list.signatureAt(0), uris[2] to list.signatureAt(2) + 1L),
            failures = listOf(uris[1] to list.signatureAt(1), uris[3] to list.signatureAt(3) + 1L),
            noteSwept = true,
        ).ledger
        /** The plan read by address. */
        val byAddress: SweepPlan = ledger.planOver(
            uris = PackedUris(list),
            list = list,
            retryFailed = false,
            measured = { uri -> known.measuredWhole(uri) },
        )
        /** The plan read by place. */
        val byPlace: SweepPlan = ledger.planOver(
            uris = PackedUris(list),
            list = list,
            retryFailed = false,
            measuredAt = { position -> known.measuredWhole(list, position) },
        )
        assertEquals(byAddress.fresh, byPlace.fresh)
        assertEquals(byAddress.retried, byPlace.retried)
        assertEquals(byAddress.todo.toList(), byPlace.todo.toList())
        assertTrue("the plan has fresh and retried work", byPlace.fresh > 0 && byPlace.retried > 0)
        /** The same rows in another order, not the columns' list. */
        val reordered = PackedTracks(list.rows, list.order.reversedArray())
        /** The plan over the other order by address. */
        val otherAddress: SweepPlan = ledger.planOver(
            uris = PackedUris(reordered),
            list = reordered,
            retryFailed = false,
            measured = { uri -> known.measuredWhole(uri) },
        )
        /** The plan over the other order by its rows. */
        val otherPlace: SweepPlan = ledger.planOver(
            uris = PackedUris(reordered),
            list = reordered,
            retryFailed = false,
            measuredAt = { position -> known.measuredWhole(reordered, position) },
        )
        assertEquals(otherAddress.todo.toList(), otherPlace.todo.toList())
        assertEquals(otherAddress.fresh, otherPlace.fresh)
        assertEquals(otherAddress.retried, otherPlace.retried)
    }

    /** Comparing two lists gives the same answer as comparing their addresses and paths as text. */
    @Test
    fun comparingListsAgreesWithAddressesAndPathsAsText() {
        /** The first list. */
        val list: PackedTracks = listOfSongs(ANSWER_PATHS.size) { number -> ANSWER_PATHS[number] }
        /** Same rows, another list object. */
        val same: PackedTracks = listOfSongs(ANSWER_PATHS.size) { number -> ANSWER_PATHS[number] }
        /** Same row blocks and order. */
        val shared = PackedTracks(list.rows, list.order.copyOf())
        /** Same rows in another order. */
        val reordered = PackedTracks(list.rows, list.order.reversedArray())
        /** One path in another folder with the same leaf name. */
        val otherPath: PackedTracks = PackedTracksBuilder().also { builder ->
            for (number in ANSWER_PATHS.indices) {
                /** The path at this position, one folder moved. */
                val path: String = if (number == 0) "C/Song.flac" else ANSWER_PATHS[number]
                builder.add(
                    uri = pathUri(path),
                    displayPath = path,
                    sizeBytes = 100L + number,
                    modifiedMs = 1_000_000L + number * 1_000L,
                    name = path.substringAfterLast('/'),
                    unit = FOLDER,
                )
            }
        }.snapshot()
        /** Same paths, one address of another shape. */
        val otherAddress: PackedTracks = PackedTracksBuilder().also { builder ->
            for (number in ANSWER_PATHS.indices) {
                /** The path at this position. */
                val path: String = ANSWER_PATHS[number]
                /** The address at this position, the first of another provider. */
                val uri: String = if (number == 0) "content://invented/whole?id=1" else pathUri(path)
                builder.add(
                    uri = uri,
                    displayPath = path,
                    sizeBytes = 100L + number,
                    modifiedMs = 1_000_000L + number * 1_000L,
                    name = path.substringAfterLast('/'),
                    unit = FOLDER,
                )
            }
        }.snapshot()
        for ((label, other) in listOf(
            "same" to same,
            "shared" to shared,
            "reordered" to reordered,
            "other path" to otherPath,
            "other address" to otherAddress,
        )) {
            assertEquals(label, sameFilesByStrings(list, other), list.holdsTheSameFiles(other))
            assertEquals(label + " signed", sameSignedByStrings(list, other), list.holdsTheSameSignedFiles(other))
        }
        assertTrue("shared blocks answer at once", list.holdsTheSameFiles(shared))
        assertFalse("another order is not the same order", list.holdsTheSameFiles(reordered))
    }

    /** The owner takes the opening's rows in the list's order into the held rows without building an address twice. */
    @Test
    fun anOpeningInTheListsOrderTakesTheRowsFound() {
        /** The list the app holds. */
        val list: PackedTracks = listOfSongs(ANSWER_PATHS.size) { number -> ANSWER_PATHS[number] }
        /** Facts keeping the rows' levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched(FOLDER)
        known.adopt(list)
        /** Address of every path. */
        val addresses: Map<String, String> = ANSWER_PATHS.indices.associate { position ->
            ANSWER_PATHS[position] to list.uriAt(position)
        }
        /** The opening's answer in the list's order, every song measured. */
        val answer = MusicFolderAnswer.Opened(
            paths = ANSWER_PATHS,
            levels = ANSWER_PATHS.map { path -> MusicFolderLevel(path = path, gain = 0.5f, kind = 2) },
            facts = ANSWER_PATHS.indices.associate { position ->
                ANSWER_PATHS[position] to FileFacts(100L + position, 1_000_000L + position * 1_000L)
            },
            first = true,
            last = true,
        )
        /** Stand-in library naming paths from the list, counting its calls. */
        val facade = OneAnswerFacade(answer, addresses)
        /** The owner applying the answer on this thread. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
            known = known,
            startAnswerThread = { task -> task.run() },
        )
        owner.follow { FOLDER }
        for (position in list.indices) {
            assertEquals("position $position", 0.5f, list.knownAt(position)?.gain)
        }
        assertTrue("the facade named each path at least once", facade.named >= ANSWER_PATHS.size)
        owner.follow { null }
    }
}
