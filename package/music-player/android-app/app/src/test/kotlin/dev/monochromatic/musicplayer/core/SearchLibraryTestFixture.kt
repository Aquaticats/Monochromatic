// One-shot Search query over a plain track list for the host JVM tests that compare Search answers.

// What:     `package dev.monochromatic.musicplayer.core` places this fixture beside the test cases that call it.
// Why:      The tests compare Search states against the same shared index conversion the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.Track` brings in the library track type.
// Why:      Every case passes a list of tracks to search.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "dev.monochromatic.musicplayer/Track";
// ```
import dev.monochromatic.musicplayer.Track

// What:     `import dev.monochromatic.musicplayer.search.SharedSearchIndex` brings in the shared index object.
// Why:      The fixture answers through the same index and conversion as the running Search service.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SharedSearchIndex } from "dev.monochromatic.musicplayer.search";
// ```
import dev.monochromatic.musicplayer.search.SharedSearchIndex

// What:     `fun searchLibrary(query, tracks, available)` evaluates one query against a plain track list.
// Why:      Test suites that hold a list rather than the Search service get the same five page states.
//
// In TS you'd write (pseudocode):
// ```ts
// function searchLibrary(query: string, tracks: Track[], available: boolean): SearchState { /* index, then search */ }
// ```
/**
 * Evaluates one query against the library and reports the page state.
 *
 * An unavailable source wins over a blank query, so a known failure is never hidden behind the search prompt (D69).
 * A blank query, or one that normalizes to no terms, returns `EmptyQuery`. A usable source with no tracks returns
 * `EmptyInventory`, which is not a finished no-match (D69). A complete evaluation with no hit returns `NoMatch`.
 * Otherwise the results are ordered and cut at `SEARCH_RESULT_LIMIT`.
 */
internal fun searchLibrary(query: String, tracks: List<Track>, available: Boolean): SearchState {
    if (!available) {
        return SearchState.Unavailable
    }
    /** Shared index of the given tracks, in list order so a track's number is its position in the list. */
    val index = SharedSearchIndex(0UL)
    try {
        if (tracks.isNotEmpty()) {
            /** Whether the generated paths landed in the fresh index. */
            val accepted: Boolean = index.append(0UL, tracks.map { track -> track.displayPath })
            check(accepted) { "the fresh shared index refused its first append" }
        }
        return sharedAnswerState(index.search(query)) { position -> tracks.getOrNull(position)?.uri }
    } finally {
        index.close()
    }
}
