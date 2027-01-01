// Host-JVM cases of the compact startable message's rules and item counts.
// Every URI and folder name here is invented.

// What:     `package dev.monochromatic.musicplayer.core` places this test beside the rules it checks.
// Why:      The rules are `internal` in the same package and need no Android runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import org.junit.Assert.assertEquals` brings in JUnit's equality assertion.
// Why:      Each case compares the decided identities and counts against expected values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Test` marks a method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

/// Number of invented visible rows on screen.
private const val VISIBLE_ROWS: Int = 5
/// Index of the first visible track in the large page.
private const val FIRST_VISIBLE: Int = 4_000
/// Number of invented Search results in the large answer.
private const val LARGE_SEARCH_RESULTS: Int = 500
/// Number of invented visible Search rows on screen.
private const val VISIBLE_SEARCH_ROWS: Int = 4

/// Cases of the compact startable message rules.
class StartableTracksTest {
    /** A folder display path and a root display path get the page identities `pageIdentity` gives their pages. */
    @Test
    fun displayPathsGetTheSamePageIdentitiesAsTheirPages() {
        /** Folder page built from one track under Album. */
        val folderPage: Page = Page(
            label = "Album",
            entries = listOf(PageEntry(index = 0, name = "Album/Song.flac")),
        )
        /** Root letter page built from one root track named Apple.flac. */
        val rootPage: Page = Page(
            label = "A",
            entries = listOf(PageEntry(index = 1, name = "Apple.flac")),
        )
        assertEquals(pageIdentity(folderPage), pageIdentityForDisplayPath("Album/Song.flac"))
        assertEquals(pageIdentity(rootPage), pageIdentityForDisplayPath("Apple.flac"))
    }

    /** A page's controller value names its folder page or root page from its tab label and first row. */
    @Test
    fun controllerPagesGetTheirPageIdentityFromLabelAndFirstRow() {
        assertEquals(
            "folder:Album",
            pageIdentityForItems(label = "Album", items = listOf(PageEntry(index = 0, name = "Album/Song.flac"))),
        )
        assertEquals(
            "root:A",
            pageIdentityForItems(label = "A", items = listOf(PageEntry(index = 1, name = "Apple.flac"))),
        )
        assertEquals(null, pageIdentityForItems(label = null, items = emptyList()))
    }

    /** The visible open-page rows carry one screenful of addresses, not the whole large page. */
    @Test
    fun theVisiblePageRowsCarryOneScreenfulOfAddresses() {
        // What:     A page of 10,000 tracks is sliced to the 5 visible rows starting at the first visible track.
        // Why:      The message's size must not grow with the page size.
        /** Library indices the list reported for the visible rows of the large open page. */
        val pageIndices: List<Int> = (FIRST_VISIBLE until FIRST_VISIBLE + VISIBLE_ROWS).toList()
        /** Invoked index count the rule reads, which stays the bounded visible count. */
        var lookups: Int = 0
        /** Addresses sent for the visible open page rows. */
        val visible: List<String> = visiblePageTrackUris(pageIndices = pageIndices, uriAt = { index ->
            lookups += 1
            "content://invented/page-$index"
        })
        assertEquals(VISIBLE_ROWS, visible.size)
        assertEquals(VISIBLE_ROWS, lookups)
        assertEquals("content://invented/page-$FIRST_VISIBLE", visible.first())
        assertEquals("content://invented/page-${FIRST_VISIBLE + VISIBLE_ROWS - 1}", visible.last())
        assertEquals(emptyList<String>(), visiblePageTrackUris(pageIndices = emptyList(), uriAt = { null }))
        assertEquals(
            listOf("content://invented/page-0"),
            visiblePageTrackUris(pageIndices = listOf(0, 1), uriAt = { index ->
                if (index == 0) "content://invented/page-0" else null
            }),
        )
    }

    /** The visible Search rows carry only the laid-out track rows, not every result in the answer. */
    @Test
    fun theVisibleSearchRowsCarryOnlyTheLaidOutTrackRows() {
        // What:     A 500-row answer with 4 laid-out indices sends 4 addresses and drops folder rows.
        // Why:      The message's size must not grow with the Search answer size.
        /** Large result list where every fifth row is a folder and the rest are tracks. */
        val results: SearchState = SearchState.Results(
            items = (0 until LARGE_SEARCH_RESULTS).map { index ->
                if (index % 5 == 0) {
                    SearchResult(
                        kind = SearchResultKind.FOLDER,
                        name = "Folder $index",
                        parentContext = null,
                        indexInLibrary = null,
                        folderName = "Folder $index",
                        tier = 0,
                        nameHighlights = emptyList(),
                        parentHighlights = emptyList(),
                        trackUri = null,
                    )
                } else {
                    SearchResult(
                        kind = SearchResultKind.TRACK,
                        name = "Song $index",
                        parentContext = "Album",
                        indexInLibrary = index,
                        folderName = "Album",
                        tier = 0,
                        nameHighlights = emptyList(),
                        parentHighlights = emptyList(),
                        trackUri = "content://invented/search-$index",
                    )
                }
            },
            truncated = false,
        )
        /** Four laid-out result indices, one of them a folder row. */
        val visibleIndices: List<Int> = listOf(11, 12, 13, 15)
        /** Addresses sent for the visible Search rows. */
        val visible: List<String> = visibleSearchResultUris(state = results, visibleIndices = visibleIndices)
        assertEquals(
            listOf(
                "content://invented/search-11",
                "content://invented/search-12",
                "content://invented/search-13",
            ),
            visible,
        )
        assertEquals(VISIBLE_SEARCH_ROWS - 1, visible.size)
        assertEquals(emptyList<String>(), visibleSearchResultUris(SearchState.EmptyQuery, visibleIndices))
        assertEquals(emptyList<String>(), visibleSearchResultUris(null, visibleIndices))
    }

    /** The message carries only page identities, one saved address, and the visible rows. */
    @Test
    fun theMessageCarriesPageNamesAndOnlyTheVisibleRows() {
        // What:     A message built from large pages has 2 named pages and lists bounded by visible rows.
        // Why:      The actor's sender cost stays the same whatever the page or library size.
        /** Visible page addresses for the message. */
        val visiblePage: List<String> = visiblePageTrackUris(
            pageIndices = (FIRST_VISIBLE until FIRST_VISIBLE + VISIBLE_ROWS).toList(),
            uriAt = { index -> "content://invented/page-$index" },
        )
        /** Compact startable message under test. */
        val message: StartableTracks = StartableTracks(
            saved = "content://invented/saved",
            playingPage = "folder:Playing",
            openPage = "folder:Album",
            visiblePage = visiblePage,
            visibleSearch = listOf("content://invented/search-1"),
        )
        assertEquals(1, listOfNotNull(message.saved).size)
        assertEquals(2, listOfNotNull(message.playingPage, message.openPage).size)
        assertEquals(VISIBLE_ROWS, message.visiblePage.size)
        assertEquals(1, message.visibleSearch.size)
    }
}
