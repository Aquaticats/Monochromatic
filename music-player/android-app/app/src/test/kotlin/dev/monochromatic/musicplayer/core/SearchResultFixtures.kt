// Shared invented Search results for the core page-model and player-host-model tests.

// What:     `package dev.monochromatic.musicplayer.core` places this fixture beside the models that read it.
// Why:      Both test classes build folder and track results of the SearchResult type declared in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal fun folderResult(name: String)` builds a folder result for the cases.
// Why:      Each case needs only the fields the models read, and both test classes need the same folder shape.
//
// In TS you'd write (pseudocode):
// ```ts
// const folderResult = (name: string): SearchResult => ({ kind: "folder", name, folderName: name, ... });
// ```
/**
 * Builds a folder result whose own name is the given text.
 *
 * @param name folder name shown on the row and carried as its folder name
 * @return a folder SearchResult with no highlights or tier
 */
internal fun folderResult(name: String): SearchResult = SearchResult(
    kind = SearchResultKind.FOLDER,
    name = name,
    parentContext = null,
    indexInLibrary = null,
    folderName = name,
    tier = 0,
    nameHighlights = emptyList(),
    parentHighlights = emptyList(),
)

// What:     `internal fun trackResult(...)` builds a track result for the cases.
// Why:      Track cases vary by title, parent and library index while both test classes need the same shape.
//
// In TS you'd write (pseudocode):
// ```ts
// const trackResult = (name = "Track", parent = "Album", indexInLibrary = 0): SearchResult =>
//   ({ kind: "track", name, parentContext: parent, indexInLibrary, folderName: parent, ... });
// ```
/**
 * Builds a track result with the given title, parent context and library position.
 *
 * @param name title shown on the row
 * @param parent folder context shown as the second line, or null
 * @param indexInLibrary load-order position of the track
 * @return a track SearchResult with no highlights or tier
 */
internal fun trackResult(
    name: String = "Track",
    parent: String? = "Album",
    indexInLibrary: Int = 0,
): SearchResult = SearchResult(
    kind = SearchResultKind.TRACK,
    name = name,
    parentContext = parent,
    indexInLibrary = indexInLibrary,
    folderName = parent,
    tier = 0,
    nameHighlights = emptyList(),
    parentHighlights = emptyList(),
)
