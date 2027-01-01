// What a page is made of: the pages a plain grouping gives, and an entry made only when somebody asks for a row.
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.FakeAudioEngine
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedTracksBuilder
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.Track
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import kotlin.random.Random

/** Folder and file names that pages and orders get wrong: accents, case, symbols, CJK and both halves of code points. */
private val AWKWARD_NAMES: List<String> = listOf(
    "a", "A", "b", "é", "É", "e", "Éa", "ea", "Zulu", "zulu", "#", "7", "(x)", "周", "ß", "ø", "Ω",
    "😀", "\uFF21", "\uD800", "a b", "a-b", "Artist", "artist", "ARTIST",
)

/** How many random names one seed makes. */
private const val NAMES: Int = 2_000

/** How many different libraries are tried. */
private const val SEEDS: Int = 5

/** A name list that counts how often a name is read from it. */
private class CountedNames(private val names: List<String>) : AbstractList<String>() {
    var reads: Int = 0

    override val size: Int get() = names.size

    override fun get(index: Int): String {
        reads += 1
        return names[index]
    }
}

/** Pages of positions, checked against a grouping written the plain way. */
@RunWith(RobolectricTestRunner::class)
class PageEntriesTest {
    /** Display paths, some at the root and some folders deep; repeats happen. */
    private fun randomPaths(random: Random, count: Int): List<String> = List(count) {
        List(random.nextInt(1, 4)) {
            AWKWARD_NAMES.random(random) + if (random.nextBoolean()) "" else AWKWARD_NAMES.random(random)
        }.joinToString("/")
    }

    /** What orders one page among the others: folders, then the letters, then `#`. */
    private data class Key(val group: Int, val label: String)

    private fun keyOf(name: String): Key {
        if ('/' in name) {
            return Key(0, name.substringBefore('/'))
        }
        val label: String = looseFolderLabel(name)
        return Key(if (label == CATCH_ALL_LABEL) 2 else 1, label)
    }

    /** The pages of [names], by a grouping and a sort written apart from [paginate]. */
    private fun plainPages(names: List<String>): List<Page> {
        val order = Comparator<Key> { left, right ->
            compareValuesBy(left, right, { it.group }).takeIf { it != 0 }
                ?: compareByCodePoint(left.label.uppercase(), right.label.uppercase()).takeIf { it != 0 }
                ?: compareByCodePoint(left.label, right.label)
        }
        return names.withIndex().groupBy { (_, name) -> keyOf(name) }.toSortedMap(order).map { (key, held) ->
            Page(label = key.label, entries = held.map { (index, name) -> PageEntry(index = index, name = name) })
        }
    }

    @Test
    fun pagesAreThoseAPlainGroupingGives() {
        repeat(SEEDS) { seed ->
            val names: List<String> = randomPaths(Random(seed), NAMES)
            val expected: List<Page> = plainPages(names)
            val pages: List<Page> = paginate(names)
            assertEquals(expected, pages)
            assertEquals(pages, expected)
            assertEquals(expected.hashCode(), pages.hashCode())
            assertEquals(expected, paginate(names.toList()))
            assertNotEquals(pages, paginate(names.dropLast(1)))
            val lookup: IntArray = pageLookupOf(pages, names.size)
            for (index in listOf(0, 1, NAMES / 2, NAMES - 1)) {
                val page: Int = expected.indexOfFirst { page -> page.entries.any { it.index == index } }
                assertEquals(page, pageOfIndex(pages, index))
                assertEquals(page, lookup[index])
            }
            assertNull(pageOfIndex(pages, NAMES))
        }
    }

    @Test
    fun oneTopFolderGivesOnePageOfEveryTrack() {
        val names: List<String> = List(NAMES) { index -> "Music/Artist ${index % 7}/$index.flac" }
        val pages: List<Page> = paginate(names)
        assertEquals(listOf("Music"), pages.map { it.label })
        assertEquals(List(NAMES) { index -> PageEntry(index = index, name = names[index]) }, pages.single().entries)
    }

    /** Two pages of separate libraries compare by their own rows and read no name. */
    @Test
    fun twoPagesOfDifferentLibrariesCompareWithoutReadingNames() {
        /** Names of the first library. */
        val firstNames = CountedNames(List(NAMES) { index -> "Music/$index.flac" })
        /** Names of the second library. */
        val secondNames = CountedNames(List(NAMES) { index -> "Music/$index.flac" })
        /** Page of the first library. */
        val first: PageEntries = paginate(firstNames).single().entries as PageEntries
        /** Page of the second library. */
        val second: PageEntries = paginate(secondNames).single().entries as PageEntries
        firstNames.reads = 0
        secondNames.reads = 0
        assertNotEquals(first, second)
        assertEquals("names read by comparing the pages", 0, firstNames.reads + secondNames.reads)
    }

    @Test
    fun anEntryIsMadeOnlyWhenItsRowIsAskedFor() {
        val names = CountedNames(List(NAMES) { index -> "Music/$index.flac" })
        val pages: List<Page> = paginate(names)
        names.reads = 0
        val entries: List<PageEntry> = pages.single().entries
        assertEquals(NAMES, entries.size)
        assertEquals(0, names.reads)
        assertEquals(PageEntry(index = 3, name = "Music/3.flac"), entries[3])
        assertEquals(1, names.reads)
        assertEquals(0, pageOfIndex(pages, NAMES - 1))
        pageLookupOf(pages, NAMES)
        assertEquals("finding a track's page makes no entry", 1, names.reads)
        val place: PlayingPlace = playingPlaceIn(entries, List(NAMES) { it }, NAMES - 1)
        assertEquals(NAMES - 1, place.entry?.index)
        assertEquals("finding the playing row makes one entry", 2, names.reads)
    }

    /** A play takes the other page's numbers without making one entry for each of its tracks. */
    @Test
    fun thePlayerTakesAPagesNumbersWithoutMakingItsEntries() {
        val paths: List<String> = List(NAMES) { index -> "${if (index % 2 == 0) "A" else "B"}/$index.flac" }
        val names = CountedNames(paths)
        val pages: List<Page> = paginate(names)
        val tracks: List<Track> = List(NAMES) { index -> Track(uri = "u$index", displayPath = paths[index]) }
        val built = BuiltLibrary(
            tracks = tracks,
            uris = tracks.map { track -> track.uri },
            rawPaths = paths,
            displayPaths = paths,
            pages = pages,
            pageOfIndex = pageLookupOf(pages, NAMES),
        )
        val controller = PlayerController(FakeAudioEngine())
        controller.openBuilt(built, feedSearch = false)
        controller.playIndex(0)
        names.reads = 0
        controller.playIndex(1)
        assertEquals(1, controller.uiState.currentIndex)
        assertTrue("only the shown page's identity and preview read names, not every entry: ${names.reads}", names.reads <= 4)
    }

    /**
     * The packed list orders by the bytes of the path, the sources by code point. Both give the same rows in the same
     * places, so the pages over either show the same order.
     */
    @Test
    fun aPackedListPagesInTheOrderSeenToday() {
        repeat(SEEDS) { seed ->
            val random = Random(seed)
            val added: List<Track> = randomPaths(random, NAMES).mapIndexed { index, path ->
                Track(uri = "content://media/external/audio/media/$index", displayPath = path)
            }
            val builder = PackedTracksBuilder()
            var today: List<Track> = emptyList()
            var packed: PackedTracks = builder.snapshot()
            for (batch in added.chunked(random.nextInt(1, NAMES))) {
                for (track in batch) {
                    builder.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 1L, modifiedMs = 1L)
                }
                today = mergeSortedTracks(today, batch)
                packed = builder.snapshot()
            }
            assertEquals(today, packed.toList())
            val paths: List<String> = List(packed.size) { packed.pathAt(it) }
            assertEquals(
                paginate(today.map { it.displayPath }).map { page -> page.label to page.entries.toList() },
                paginate(paths).map { page -> page.label to page.entries.toList() },
            )
        }
    }
}
