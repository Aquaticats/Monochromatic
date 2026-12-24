// The feed from a library scan to the Search index (D111, D112). A scan reports the tracks it finds in small
// batches, in the order found; the feed appends each batch to the index as soon as the library the player shows
// contains it. It also keeps what the pages show: the paths in the index are the relative display paths of the
// tracks found so far, which lose the segments that all of them share, and that shared run can shrink as the scan
// widens.

// What:     `package dev.monochromatic.musicplayer.core` places the feed beside the service it feeds.
// Why:      The feed has no Android types, so the JVM tests drive it with a real service.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `class LibraryFeed(search: SearchService, generation: Long)` appends scanned tracks to one library.
// Why:      The index keeps a track's number as the order in which it arrived, which never changes while the library is
//           scanned, while the player's list is sorted again at every batch. The feed is where the two meet: it numbers
//           tracks by arrival and gives the index the display paths that the player's pages show.
//
// In TS you'd write (pseudocode):
// ```ts
// const feed = new LibraryFeed(search, generation);
// feed.accept(batch);   // after the player shows the batch
// feed.finish(sameTracksInTheFedOrder);
// ```
/**
 * Feeds the tracks of one scan to the Search index.
 *
 * Call [accept] with each batch after the player's list contains it, from one thread at a time, and [finish] when the
 * scan ends. The batches must not be changed afterwards: the service reads addresses from them until [finish].
 */
class LibraryFeed(
    /** The service whose index receives the tracks. */
    private val search: SearchService,
    /** Number of the library in the service; the service refuses a feed of a replaced library. */
    private val generation: Long,
) {
    /** Path of the first track fed, or null before it; its folders are the ones every path shares. */
    private var first: String? = null

    /** Shared prefix of the raw paths found so far, created with the first track because its URI names the root. */
    private var prefix: CommonPrefix? = null

    /** Number of leading segments that the paths in the index have lost. */
    private var stripped: Int = 0

    /** Whether the service refused this feed because its library was replaced, after which nothing more is sent. */
    private var refused: Boolean = false

    /** Appends one batch to the index, and first lengthens the index's paths when the shared prefix shrank. */
    @Synchronized
    fun accept(added: PathsAndAddresses) {
        if (refused || added.size == 0) {
            return
        }
        /** Shared prefix of this scan, cut at the library root named by the first track's source. */
        val shared: CommonPrefix = prefix ?: CommonPrefix(displayRootOf(added.uriAt(0))).also { prefix = it }
        for (position in 0 until added.size) {
            shared.add(added.pathAt(position))
        }
        /** Segments that every path found so far shares, up to the library root. */
        val strip: Int = shared.count
        /** Path of the track fed first, when one was. */
        val earlier: String? = first
        if (earlier != null && strip != stripped) {
            // A shared prefix only ever gets shorter as paths are added.
            check(strip < stripped) { "the shared prefix grew from $stripped to $strip segments" }
            /** The segments that the paths already in the index must get back. */
            val restored: String = relativeOf(earlier, strip)
                .split('/')
                .take(stripped - strip)
                .joinToString("/")
            if (!search.restoreLeadingFolders(generation, restored)) {
                refused = true
                return
            }
        }
        if (!search.append(generation, CutPathsAndAddresses(added, strip))) {
            refused = true
            return
        }
        first = earlier ?: added.pathAt(0)
        stripped = strip
    }

    /**
     * Tells the service that the scan ended, so an empty or unmatched answer is final. [sameTracks], when given,
     * holds the fed tracks in the order fed, and the service answers from it instead of the batches.
     */
    @Synchronized
    fun finish(sameTracks: PathsAndAddresses? = null) {
        first = null
        if (refused) {
            return
        }
        if (sameTracks != null) {
            search.answerFrom(generation, sameTracks)
        }
        search.setComplete(true)
    }
}
