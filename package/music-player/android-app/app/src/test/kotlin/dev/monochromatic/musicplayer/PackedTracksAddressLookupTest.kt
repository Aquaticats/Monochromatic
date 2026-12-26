// A tap, a saved session and the media session's state find the loaded song without comparing the list's rows, and a
// missing address or one of another form is answered as the row-by-row walk answered it.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.buildLibrary
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the shorter list whose lookups are counted. */
private const val SMALL: Int = 1_000

/** Songs of the longer list whose lookups are counted. */
private const val LARGE: Int = 100_000

/** Digits of the invented file names. */
private const val NAME_DIGITS: Int = 7

/** First number of the invented provider ids. */
private const val FIRST_NUMBER: Int = 1_000_000

/** Kinds of address a row may have. */
private const val FORMS: Int = 4

/**
 * Rows one path search of [LARGE] songs compares: one for each halving and one for the row found or met. A lookup
 * that stays within this does not walk the list.
 */
private val PATH_SEARCH_ROWS: Int = Int.SIZE_BITS - LARGE.countLeadingZeroBits() + 1

/** Rows one controller action during an opening may compare, less than one path search. */
private val FEW_ROWS: Int = PATH_SEARCH_ROWS / 2

/** Rows compared by a tap, by saving the session and by the media session's state during the opening. */
private data class ActionCounts(val tap: Int, val session: Int, val media: Int)

/** Rows compared by a lookup of an address in a list of numbered, path, document or whole addresses. */
@RunWith(RobolectricTestRunner::class)
class PackedTracksAddressLookupTest {
    /** The granted tree of a phone's own storage, whose addresses follow from the paths. */
    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    /** The granted root of another provider, whose ids are no paths. */
    private val otherTree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.example.cloud.documents", "root #1/é%")

    /** Display path of song [index]; paths follow the index so the built order follows the source order. */
    private fun pathOf(index: Int): String = "%0${NAME_DIGITS}d.flac".format(index)

    /** The address of a phone storage file, made from [path]. */
    private fun pathUri(path: String): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString()

    /** The address of a provider whose document ids are numbers behind one beginning. */
    private fun numberedUri(index: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "msf:${FIRST_NUMBER + index}").toString()

    /** The address of a provider whose document ids are opaque text. */
    private fun documentUri(index: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(otherTree, "doc-$index-é").toString()

    /** An address of no shape the packed list derives, held whole. */
    private fun wholeUri(index: Int): String = "file:///storage/emulated/0/Music/track $index é.mp3"

    /** A list of [count] songs whose addresses all have one form. */
    private fun packed(count: Int, uriOf: (Int) -> String, comparisons: RowCompareCounter? = null): PackedTracks {
        val builder = PackedTracksBuilder()
        for (index in 0 until count) {
            builder.add(uri = uriOf(index), displayPath = pathOf(index), sizeBytes = 1L, modifiedMs = 1L)
        }
        return builder.snapshot(comparisons)
    }

    /** Where the old row-by-row walk answers an address: the path search first, then every row in path order. */
    private fun walkPosition(list: PackedTracks, uri: String): Int {
        val byPath: Int = list.positionOfPathUri(uri)
        if (byPath >= 0) {
            return byPath
        }
        for (position in 0 until list.size) {
            if (list.uriAt(position) == uri) {
                return position
            }
        }
        return -1
    }

    /** The address of song [index] when the list holds one row of each form in turn. */
    private fun mixedUri(index: Int): String = when (index % FORMS) {
        0 -> pathUri(pathOf(index))
        1 -> numberedUri(index)
        2 -> documentUri(index)
        else -> wholeUri(index)
    }

    /**
     * Counts the rows compared by a tap while song 0 plays, then by saving the session and by the media session's
     * state while the tapped song opens behind it.
     */
    private fun actionCounts(count: Int, uriOf: (Int) -> String): ActionCounts {
        val comparisons = RowCompareCounter()
        val list: PackedTracks = packed(count, uriOf, comparisons)
        val engine = HeldOpenEngine()
        val controller = PlayerController(engine)
        controller.openBuilt(buildLibrary(LibraryRows(list)), feedSearch = false)
        controller.playIndex(0)
        val loaded: String = list.uriAt(0)
        assertEquals(loaded, controller.loadedUriSnapshot())
        val tapped: Int = count / 2
        comparisons.clear()
        controller.activateRow(tapped, autoPlayOnSelect = true)
        val tap: Int = comparisons.count
        assertEquals(tapped, controller.uiState.openingIndex)
        comparisons.clear()
        val session = controller.currentSession()
        val saving: Int = comparisons.count
        assertEquals(loaded, session.selected)
        comparisons.clear()
        val snapshot = controller.snapshot()
        val media: Int = comparisons.count
        val current: Int = snapshot.currentIndex ?: error("no current timeline row")
        assertEquals(loaded, snapshot.items[current].uri)
        return ActionCounts(tap = tap, session = saving, media = media)
    }

    /** The built library hands the address index over ready, so the first tap builds nothing on the main thread. */
    @Test
    fun aBuiltLibraryArrivesWithItsAddressIndexReady() {
        val forms: List<Pair<String, (Int) -> String>> =
            listOf("numbered" to ::numberedUri, "path" to { index: Int -> pathUri(pathOf(index)) })
        for (form in forms) {
            val list: PackedTracks = packed(SMALL, form.second)
            buildLibrary(LibraryRows(list))
            assertTrue("${form.first}: buildLibrary built the address index", list.hasAddressIndex())
        }
    }

    /** A tap, the saved session and the media session's state compare a few rows on a numbered list at either size. */
    @Test
    fun numberedListActionsCompareAFewRowsAtEitherSize() {
        val counts: List<Pair<Int, ActionCounts>> =
            listOf(SMALL, LARGE).map { count -> count to actionCounts(count, ::numberedUri) }
        for ((count, result) in counts) {
            println("compared rows, numbered list tap/session/media at $count songs: ${result.tap} ${result.session} ${result.media}")
        }
        for ((count, result) in counts) {
            assertTrue(
                "numbered list at $count songs: tap ${result.tap}, session ${result.session}, media ${result.media}",
                result.tap <= FEW_ROWS && result.session <= FEW_ROWS && result.media <= FEW_ROWS,
            )
        }
    }

    /** A tap, the saved session and the media session's state compare a few rows on a path list at either size. */
    @Test
    fun pathListActionsCompareAFewRowsAtEitherSize() {
        val pathUriOf: (Int) -> String = { index -> pathUri(pathOf(index)) }
        val counts: List<Pair<Int, ActionCounts>> =
            listOf(SMALL, LARGE).map { count -> count to actionCounts(count, pathUriOf) }
        for ((count, result) in counts) {
            println("compared rows, path list tap/session/media at $count songs: ${result.tap} ${result.session} ${result.media}")
        }
        for ((count, result) in counts) {
            assertTrue(
                "path list at $count songs: tap ${result.tap}, session ${result.session}, media ${result.media}",
                result.tap <= FEW_ROWS && result.session <= FEW_ROWS && result.media <= FEW_ROWS,
            )
        }
    }

    /** A missing address of any form is answered without comparing every row, at either size. */
    @Test
    fun aMissingAddressIsAnsweredWithoutAWalkForEveryForm() {
        for (count in listOf(SMALL, LARGE)) {
            val comparisons = RowCompareCounter()
            val list: PackedTracks = packed(count, ::mixedUri, comparisons)
            val missing: List<Pair<String, String>> = listOf(
                "path" to pathUri("missing/absent.flac"),
                "number" to numberedUri(FIRST_NUMBER + count + 1),
                "document id" to documentUri(count + 1),
                "whole" to wholeUri(count + 1),
            )
            for ((form, uri) in missing) {
                comparisons.clear()
                val position: Int = list.positionOfUri(uri)
                val compared: Int = comparisons.count
                println("compared rows, missing $form address at $count songs: $compared")
                assertEquals(-1, position)
                assertTrue(
                    "missing $form address at $count songs compared $compared rows",
                    compared <= PATH_SEARCH_ROWS,
                )
            }
        }
    }

    /** Every form of address is found where the list's order puts it, duplicates and near matches included. */
    @Test
    fun everyFormOfAddressIsFoundAsTheWalkFindsIt() {
        val builder = PackedTracksBuilder()
        for (index in 0 until SMALL) {
            builder.add(uri = mixedUri(index), displayPath = pathOf(index), sizeBytes = 1L, modifiedMs = 1L)
        }
        val duplicateNumber: String = numberedUri(5)
        val derivedPathNumber: String = duplicateNumber
        val duplicateDocument: String = documentUri(6)
        val duplicateWhole: String = wholeUri(7)
        val duplicatePath: String = pathUri(pathOf(4))
        val duplicates: List<Pair<String, String>> = listOf(
            duplicateNumber to "dup/a.mp3",
            derivedPathNumber to "${FIRST_NUMBER + 5}",
            duplicateNumber to "dup/b.mp3",
            duplicateDocument to "dup/c.mp3",
            duplicateDocument to "dup/d.mp3",
            duplicateWhole to "dup/e.mp3",
            duplicateWhole to "dup/f.mp3",
            duplicatePath to "dup/g.mp3",
            duplicatePath to "dup/g.mp3",
        )
        for ((uri, path) in duplicates) {
            builder.add(uri = uri, displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
        }
        val mixedPath: String = pathUri("MixedCase/A Letter.mp3")
        builder.add(uri = mixedPath, displayPath = "variant/base.mp3", sizeBytes = 1L, modifiedMs = 1L)
        val comparisons = RowCompareCounter()
        val list: PackedTracks = builder.snapshot(comparisons)
        val addresses: List<String> = (0 until list.size).map { position -> list.uriAt(position) }
        val queries: List<String> = addresses +
            listOf(
                mixedPath.replace("MixedCase", "mixedcase"),
                mixedPath.replace("%2F", "%2f"),
                mixedPath.replace("A%20Letter", "%41%20Letter"),
                pathUri("missing/absent.flac"),
                numberedUri(FIRST_NUMBER + SMALL + 1),
                documentUri(SMALL + 1),
                wholeUri(SMALL + 1),
            )
        var most: Int = 0
        for (query in queries) {
            comparisons.clear()
            val found: Int = list.positionOfUri(query)
            val compared: Int = comparisons.count
            most = maxOf(most, compared)
            assertEquals("position of ${query.take(80)}", walkPosition(list, query), found)
            assertTrue(
                "lookup of ${query.take(80)} compared $compared rows",
                compared <= PATH_SEARCH_ROWS * 2 + 2,
            )
        }
        println("compared rows, largest lookup among every form and near match: $most")
    }

    /** Prints what making the address index costs a song, for a numbered list and for a path list. */
    @Test
    fun addressIndexBuildCostIsPrinted() {
        val forms: List<Pair<String, (Int) -> String>> =
            listOf("numbered" to ::numberedUri, "path" to { index: Int -> pathUri(pathOf(index)) })
        for (form in forms) {
            val list: PackedTracks = packed(LARGE, form.second)
            val before: Long = liveHeapBytes()
            val started: Long = System.nanoTime()
            list.prepareAddressIndex()
            val elapsed: Long = System.nanoTime() - started
            val after: Long = liveHeapBytes()
            val bytesPerSong: Long = (after - before) / LARGE
            println(
                "address index build, ${form.first}, $LARGE songs: ${elapsed / LARGE} ns a song, " +
                    "${elapsed / 1_000_000} ms in all, $bytesPerSong bytes a song",
            )
            assertTrue("${form.first}: the address index stands", list.hasAddressIndex())
            val expected: Long = (Long.SIZE_BITS / Byte.SIZE_BITS).toLong()
            assertTrue("${form.first}: address index took $bytesPerSong bytes a song", bytesPerSong <= expected)
        }
    }
}
