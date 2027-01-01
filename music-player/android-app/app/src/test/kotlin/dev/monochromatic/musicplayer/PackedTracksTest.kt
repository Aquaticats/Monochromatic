// The packed track list gives back exactly the tracks it was built from, in the app's path order, whatever the
// names and addresses are, and finds them again.

package dev.monochromatic.musicplayer

import android.content.ContentUris
import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.compareByCodePoint
import dev.monochromatic.musicplayer.core.joinDisplayPath
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.random.Random

/** One row as a listing hands it over. */
private class Listed(
    val track: Track,
    val name: String = track.displayPath.substringAfterLast('/'),
    val unit: String = "",
)

/** The three kinds of addresses the app lists tracks under, and what the tests need of a packed list. */
@RunWith(RobolectricTestRunner::class)
class PackedTracksTest {
    /** A granted folder of the phone's own storage. */
    private val phoneTree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    /** The granted root of a card, whose document ids have nothing between the colon and the path. */
    private val cardTree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "1A2B-3C4D:")

    /** A granted folder of some other provider, whose document ids say nothing about names. */
    private val otherTree: Uri = DocumentsContract.buildTreeDocumentUri("com.example.cloud.documents", "root #1/é%")

    /** Paths with the characters addresses and orders get wrong. */
    private val awkwardPaths: List<String> = listOf(
        "Artist/Album é/01 - Café #1 100%.flac",
        "Artist/Album é/02 - a?b&c=d+e f;g.mp3",
        "Artist/Album é/%2F is not a slash.mp3",
        "root é.mp3",
        "#root.mp3",
        "%.mp3",
        "Zulu.mp3",
        "a.mp3",
        "a/b.mp3",
        "a b/c.mp3",
        "a-b/c.mp3",
        "a/b/c/d/e/f.mp3",
        // A folder or file name that only looks like it holds a slash: U+2215.
        "AC∕DC/T∕N∕T.mp3",
        // Folders with empty names, which must not be read as no folder.
        "/in a folder with no name.mp3",
        "a//below a folder with no name.mp3",
        "(unnamed)/x.mp3",
        // What bytes that are no UTF-8 can arrive as: halves of pairs alone, and the replacement character.
        "broken/\uD800.mp3",
        "broken/\uDCE9t\uDCE9.mp3",
        "broken/a\uDFFF",
        "broken/\uFFFD.mp3",
        // Above the first 65,536 characters, which UTF-16 order puts before U+FFFD and code point order after.
        "broken/😀.mp3",
        "\uD800/tail \uD800",
        "nul\u0000and newline\n.mp3",
        "long " + "é".repeat(40_000) + ".mp3",
        "Artist/same.mp3",
        // What percent-encoding leaves alone, what it escapes, a name that already looks encoded, and Chinese.
        "marks/!'()*~ +&=?,:@$[].mp3",
        "marks/a%20b.mp3",
        "周杰倫/范特西/01 愛在西元前.flac",
    )

    /** The address the folder walk builds for a path below a tree of the phone's own storage. */
    private fun storageRow(tree: Uri, path: String): Listed {
        /** The id the storage provider gives the file. */
        val top: String = DocumentsContract.getTreeDocumentId(tree)
        /** The separator a volume's root needs none of. */
        val joint: String = if (top.endsWith(':')) "" else "/"
        return Listed(
            Track(uri = DocumentsContract.buildDocumentUriUsingTree(tree, top + joint + path).toString(), displayPath = path),
            unit = tree.toString(),
        )
    }

    /** The address the media library source builds: the collection and the row id. */
    private fun mediaRow(path: String, id: Long, unit: String = "external_primary"): Listed = Listed(
        // Built as the media library source builds it.
        Track(
            uri = ContentUris.withAppendedId(Uri.parse("content://media/external/audio/media"), id).toString(),
            displayPath = path,
        ),
        unit = unit,
    )

    /** A row of another provider, under an id of its own. */
    private fun otherRow(path: String, id: String, name: String = path.substringAfterLast('/')): Listed = Listed(
        Track(uri = DocumentsContract.buildDocumentUriUsingTree(otherTree, id).toString(), displayPath = path),
        name = name,
        unit = otherTree.toString(),
    )

    private fun add(builder: PackedTracksBuilder, row: Listed, index: Int = 0) {
        builder.add(
            uri = row.track.uri,
            displayPath = row.track.displayPath,
            sizeBytes = index * 1_000_003L,
            modifiedMs = 1_700_000_000_000L + index,
            name = row.name,
            unit = row.unit,
        )
    }

    private fun packed(rows: List<Listed>): PackedTracks {
        val builder = PackedTracksBuilder()
        rows.forEachIndexed { index, row -> add(builder, row, index) }
        return builder.snapshot()
    }

    /** Today's order: a stable sort by display path, code point by code point. */
    private fun sorted(rows: List<Listed>): List<Listed> =
        rows.sortedWith { left, right -> compareByCodePoint(left.track.displayPath, right.track.displayPath) }

    /** Every row equals its track, keeps its facts, and is found again by its address. */
    private fun check(rows: List<Listed>, list: PackedTracks) {
        val wanted: List<Listed> = sorted(rows)
        assertEquals(wanted.size, list.size)
        val addresses: List<String> = wanted.map { row -> row.track.uri }
        wanted.forEachIndexed { position, row ->
            assertEquals(row.track, list[position])
            assertEquals(row.track.displayPath, list.pathAt(position))
            assertEquals(row.track.uri, list.uriAt(position))
            assertEquals(row.name, list.nameAt(position))
            assertEquals(row.unit, list.unitAt(position))
            assertEquals(addresses.indexOf(row.track.uri), list.positionOfUri(row.track.uri))
        }
        val index: Map<Track, Int> = rows.withIndex().associate { (index, row) -> row.track to index }
        list.forEachIndexed { position, track ->
            assertEquals(index.getValue(track) * 1_000_003L, list.sizeBytesAt(position))
            assertEquals(1_700_000_000_000L + index.getValue(track), list.modifiedMsAt(position))
        }
    }

    @Test
    fun phoneStorageRowsEqualTheirTracks() {
        val rows: List<Listed> = awkwardPaths.map { path -> storageRow(phoneTree, path) }
        check(rows, packed(rows))
    }

    @Test
    fun rowsBelowTheRootOfACardEqualTheirTracks() {
        val rows: List<Listed> = awkwardPaths.map { path -> storageRow(cardTree, path) }
        check(rows, packed(rows))
    }

    @Test
    fun mediaLibraryRowsEqualTheirTracks() {
        val rows: List<Listed> = awkwardPaths.mapIndexed { index, path ->
            mediaRow(path, index + 7L, if (index % 2 == 0) "external_primary" else "1a2b-3c4d")
        } + mediaRow("big id.mp3", Int.MAX_VALUE + 5L) + mediaRow("zero.mp3", 0L)
        check(rows, packed(rows))
    }

    @Test
    fun otherProvidersRowsEqualTheirTracks() {
        val opaque: List<Listed> = awkwardPaths.mapIndexed { index, path -> otherRow(path, "msf:${1_000_000 + index}") }
        /** A name holding a real slash, shown with its look-alike, and other names changed for display. */
        val renamed: List<Listed> = listOf("AC/DC", "tab\there", "", "a/b/c").mapIndexed { index, raw ->
            otherRow(joinDisplayPath("folder", raw), "doc=$index;é%/+ #?", name = raw)
        }
        /** Ids that hold halves of pairs, which no address can carry. */
        val broken: List<Listed> = listOf(otherRow("half/x.mp3", "id\uD800"), otherRow("half/y.mp3", "half/y\uDC00.mp3"))
        /** Ids that are paths, and end in the display path or in something like it. */
        val pathLike: List<Listed> = listOf(
            otherRow("A/b.mp3", "disk:Stuff/A/b.mp3"),
            otherRow("b.mp3", "disk:Stuff/Ab.mp3"),
            otherRow("A/c.mp3", "A/c.mp3"),
        )
        /** Ids that are numbers behind a beginning, and ones that only look like it. */
        val numbered: List<Listed> = listOf("msf:12", "audio:12", "12", "a:b:12", "msf:012", "msf:-1", "msf:99999999999", "msf:")
            .mapIndexed { index, id -> otherRow("n$index.mp3", id) }
        val rows: List<Listed> = opaque + renamed + broken + pathLike + numbered
        check(rows, packed(rows))
    }

    /** A storage row whose document id is not its path: a composed letter against a decomposed one, another name. */
    @Test
    fun storageRowsWhoseIdIsNotTheirPathKeepTheirAddress() {
        val rows: List<Listed> = listOf(
            "caf\u00e9.mp3" to "cafe\u0301.mp3",
            "shown.mp3" to ".trashed-1-real.mp3",
            "a/b.mp3" to "A/b.mp3",
        ).map { (shown, real) ->
            Listed(Track(uri = storageRow(phoneTree, real).track.uri, displayPath = shown), name = shown)
        }
        check(rows, packed(rows))
    }

    /** Addresses of none of the shapes, and ones that only look like them, are held whole. */
    @Test
    fun addressesOfNoKnownShapeAreKeptAsGiven() {
        val rows: List<Listed> = listOf(
            "file:///storage/emulated/0/Music/é %.mp3",
            "content://media/external/audio/media/007",
            "content://media/external/audio/media/7",
            "content://media/external/audio/media/+7",
            "content://media/external/audio/media/-7",
            "content://media/external/audio/media/",
            "content://com.example/document/lower%2fcase",
            "content://com.example/document/not%20encoded é",
            "content://com.example/document/",
            "no slash at all",
            "",
        ).mapIndexed { index, uri -> Listed(Track(uri = uri, displayPath = "row $index")) }
        check(rows, packed(rows))
    }

    /** More stems than can be numbered: the rows past the last number hold their addresses whole. */
    @Test
    fun manyDifferentBeginningsAreAllKept() {
        val rows: List<Listed> = (0 until 600).map { index -> otherRow("t$index.mp3", "d$index:t$index.mp3") } +
            (0 until 600).map { index ->
                Listed(Track(uri = "content://p$index/audio/${index % 3}", displayPath = "u$index.mp3"))
            }
        check(rows, packed(rows))
    }

    @Test
    fun anAddressThatIsNotListedIsNotFound() {
        val rows: List<Listed> = listOf(
            storageRow(phoneTree, "a/b.mp3"),
            mediaRow("m.mp3", 12L),
            otherRow("o.mp3", "msf:12"),
        )
        val list: PackedTracks = packed(rows)
        listOf(
            storageRow(phoneTree, "a/c.mp3").track.uri,
            storageRow(cardTree, "a/b.mp3").track.uri,
            "content://media/external/audio/media/13",
            "content://media/internal/audio/media/12",
            otherRow("o.mp3", "msf:13").track.uri,
            otherRow("o.mp3", "audio:12").track.uri,
            otherRow("o.mp3", "12").track.uri,
            "content://elsewhere/document/msf%3A12",
            "",
        ).forEach { uri -> assertEquals(uri, -1, list.positionOfUri(uri)) }
        assertEquals(-1, PackedTracksBuilder().snapshot().positionOfUri("content://media/external/audio/media/1"))
    }

    /** Batches merged one after another give the order one sort gives, and earlier lists stay as they were. */
    @Test
    fun batchesMergeIntoTheOrderOfOneSort() {
        val random = Random(7)
        val builder = PackedTracksBuilder()
        val rows = ArrayList<Listed>()
        val earlier = ArrayList<Pair<PackedTracks, List<Track>>>()
        // Few different names, so equal paths are common and their order of arrival shows.
        listOf(1, 0, 3, 1500, 2, 900, 1, 2500).forEach { batch ->
            repeat(batch) {
                val path = "f${random.nextInt(40)}/é${random.nextInt(60)}.mp3"
                val row: Listed = mediaRow(path, rows.size.toLong())
                add(builder, row, rows.size)
                rows.add(row)
            }
            val list: PackedTracks = builder.snapshot()
            assertEquals(sorted(rows).map { row -> row.track }, list.toList())
            earlier.add(list to list.toList())
        }
        earlier.forEach { (list, tracks) -> assertEquals(tracks, list.toList()) }
    }

    /** Measured levels stay with their track when more tracks are added, and are seen by every list. */
    @Test
    fun levelsStayWithTheirTrackAcrossBatches() {
        val builder = PackedTracksBuilder()
        add(builder, mediaRow("m.mp3", 1L))
        val first: PackedTracks = builder.snapshot()
        assertNull(first.knownAt(0))
        val level = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.123456789)
        first.setKnown(0, level)
        repeat(2000) { index -> add(builder, mediaRow("a $index.mp3", index + 2L)) }
        val second: PackedTracks = builder.snapshot()
        val position: Int = second.positionOfUri(first.uriAt(0))
        assertEquals(level, second.knownAt(position))
        assertNull(second.knownAt(0))
        second.setKnown(position, KnownTrack())
        assertEquals(KnownTrack(), first.knownAt(0))
        second.setKnown(position, null)
        assertNull(first.knownAt(0))
    }
}
