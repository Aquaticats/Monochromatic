// The packed list takes short ways when a row is much like the one before it, and puts rows out of order into path
// order folder by folder. Neither may change an address or a place: rows that look alike and are not, and folders
// whose files and subfolders stand between one another.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.compareByCodePoint
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.random.Random

/** Characters a name is put together from: ones encoding keeps, ones it escapes, and ones beside the slash. */
private val PIECES: List<String> = listOf(
    "a", "A", "z", "0", "7", " ", "!", "(", "-", ".", "_", "~", "'", "*", "%", "%2F", "#", "?", "&", ":", "é", "周",
    "∕", "\uFFFD", "😀", "\uD800", "\uDC00", "\u0000",
)

/** Rows like their neighbours. */
@RunWith(RobolectricTestRunner::class)
class PackedTracksNeighbourRowsTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun addressOf(id: String): String = DocumentsContract.buildDocumentUriUsingTree(tree, id).toString()

    /** Every address and path comes back as added, in the order of today's stable sort, batch after batch. */
    private fun check(rows: List<Track>, batches: List<Int> = listOf(rows.size)) {
        val builder = PackedTracksBuilder()
        var added = 0
        batches.forEach { batch ->
            rows.subList(added, added + batch).forEach { row ->
                builder.add(uri = row.uri, displayPath = row.displayPath, sizeBytes = 1L, modifiedMs = 1L)
            }
            added += batch
            val wanted: List<Track> = rows.subList(0, added)
                .sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
            val list: PackedTracks = builder.snapshot()
            assertEquals(wanted, list.toList())
            // A lookup by address searches the order by halves, so a row out of its place is not found.
            // Which of several rows with one address is answered is not asked here.
            wanted.forEach { row -> assertEquals(row.uri, list.uriAt(list.positionOfUri(row.uri))) }
        }
        assertEquals(rows.size, added)
    }

    /** After a row made from its path, addresses that begin the same way and go on differently. */
    @Test
    fun anAddressThatOnlyLooksLikeTheOneBeforeItIsKeptAsGiven() {
        val plain: String = addressOf("primary:Music/a/b c.mp3")
        val rows: List<Track> = listOf(
            plain to "a/b c.mp3",
            plain.replace("%20", " ") to "a/b c.mp3",
            plain.replace("%2F", "%2f") to "a/b c.mp3",
            plain.replace("b%20c", "%62%20c") to "a/b c.mp3",
            plain + "x" to "a/b c.mp3",
            plain.dropLast(1) to "a/b c.mp3",
            "$plain/more" to "a/b c.mp3",
            "$plain/" to "a/b c.mp3",
            addressOf("primary:Music/a/other.mp3") to "a/b c.mp3",
            addressOf("primary:Video/a/b c.mp3") to "a/b c.mp3",
            addressOf("primary:Music/a/?.mp3") to "a/\uD800.mp3",
            addressOf("primary:Music/a/\uD800.mp3") to "a/\uD800.mp3",
            plain to "a/b c.mp3",
        ).map { (uri, path) -> Track(uri = uri, displayPath = path) }
        check(rows)
    }

    /** After a row made from a number, ids that only look like numbers behind the same beginning. */
    @Test
    fun anIdThatOnlyLooksLikeTheNumberBeforeItIsKeptAsGiven() {
        val numbers: List<String> = listOf("5", "0", "007", "00", "-1", "+7", "2147483647", "2147483648",
            "99999999999999999999", "٧", "", "1 ", "a", "1/2", "12")
        val media: List<Track> = numbers.mapIndexed { index, number ->
            Track(uri = "content://media/external/audio/media/$number", displayPath = "m$index.mp3")
        }
        val documents: List<Track> = numbers.mapIndexed { index, number ->
            Track(uri = addressOf("msf:$number"), displayPath = "d$index.mp3")
        }
        /** Ids that are numbers and end in the display path too, which is made from the path. */
        val both: List<Track> = listOf(
            Track(uri = addressOf("msf:12"), displayPath = "d.mp3"),
            Track(uri = addressOf("msf:12"), displayPath = "12"),
            Track(uri = addressOf("msf:12"), displayPath = ""),
            Track(uri = "content://media/external/audio/media/x:5", displayPath = "x.mp3"),
            Track(uri = "content://media/external/audio/media/x%3A5", displayPath = "y.mp3"),
        )
        check(media + documents + media.reversed() + both)
    }

    /** Names made at random, with every kind of character, under one folder's addresses. */
    @Test
    fun rowsOfRandomNamesKeepTheirAddresses() {
        val random = Random(11)
        val rows: List<Track> = List(3000) {
            val path: String = List(random.nextInt(1, 4)) {
                List(random.nextInt(0, 3)) { PIECES[random.nextInt(PIECES.size)] }.joinToString("")
            }.joinToString("/")
            Track(uri = addressOf("primary:Music/$path"), displayPath = path)
        }
        check(rows)
    }

    /** Files and subfolders of one folder stand between one another, at several depths, with repeats. */
    @Test
    fun rowsOutOfOrderAreInTodaysOrder() {
        val random = Random(5)
        val parts: List<String> = listOf("", "a", "a ", "a!", "a-", "a.", "a0", "ab", "b", "é", "😀", "\uFFFD", "\uD800")
        repeat(40) {
            val rows: List<Track> = List(random.nextInt(1, 600)) { index ->
                val path: String = List(random.nextInt(1, 5)) { parts[random.nextInt(parts.size)] }.joinToString("/")
                Track(uri = "content://media/external/audio/media/$index", displayPath = path)
            }
            val first: Int = random.nextInt(rows.size + 1)
            val second: Int = random.nextInt(rows.size - first + 1)
            check(rows, listOf(first, second, rows.size - first - second))
        }
    }
}
