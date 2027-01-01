// The compact startable-tracks message and the pure rules that build it.
// Plain code with no Android types, so the host JVM checks the rules and item counts without a device.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the other pure player rules.
// Why:      Page identity and visible-row selection use no Android type, so the core layer owns them and the host
//           test checks their counts directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `data class StartableTracks(...)` carries the saved track, named pages, and visible rows.
// Why:      The player sends this one compact value to the native actor without copying whole pages.
//
// In TS you'd write (pseudocode):
// ```ts
// type StartableTracks = { saved: string | null; playingPage: string | null; openPage: string | null;
//   visiblePage: string[]; visibleSearch: string[] };
// ```
/**
 * Saved track, named pages, and visible rows sent to the native gain-table actor.
 *
 * @param saved saved or selected track address, or null when none is selected
 * @param playingPage page identity of the folder being played, or null when none
 * @param openPage page identity of the open page, or null when none
 * @param visiblePage track addresses of the visible open-page rows, at most one screenful
 * @param visibleSearch track addresses of the visible Search result rows, at most one screenful
 */
data class StartableTracks(
    val saved: String?,
    val playingPage: String?,
    val openPage: String?,
    val visiblePage: List<String>,
    val visibleSearch: List<String>,
)

// What:     `internal fun pageIdentityForDisplayPath(displayPath: String): String` names the page a track belongs
//           to, matching `pageIdentity(Page)` for folder pages and root letter pages.
// Why:      A startable message names pages instead of sending all their rows.
//
// In TS you'd write (pseudocode):
// ```ts
// function pageIdentityForDisplayPath(displayPath: string): string {
//   const slash = displayPath.indexOf("/");
//   return slash >= 0 ? "folder:" + displayPath.slice(0, slash) : "root:" + looseFolderLabel(displayPath);
// }
// ```
/**
 * Returns the stable page identity of a track with [displayPath], matching [pageIdentity].
 *
 * @param displayPath track display path relative to the library root
 */
internal fun pageIdentityForDisplayPath(displayPath: String): String {
    /**
     * What:     `val slash: Int = displayPath.indexOf('/')` finds the first folder separator or -1.
     * Why:      One slash means the track sits in a top-level folder page; none means a root letter page.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const slash = displayPath.indexOf("/");
     * ```
     */
    val slash: Int = displayPath.indexOf('/')
    // What:     Return the folder or root page identity.
    // Why:      Folder page `A` and root-letter page `A` stay distinct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return slash >= 0 ? "folder:" + displayPath.slice(0, slash) : "root:" + looseFolderLabel(displayPath);
    // ```
    return if (slash >= 0) {
        "folder:${textRustCanHold(displayPath.substring(0, slash))}"
    } else {
        "root:${textRustCanHold(looseFolderLabel(displayPath))}"
    }
}

// What:     `internal fun pageIdentityForItems(label: String?, items: List<PageEntry>): String?` names a controller
//           page from its tab label and its rows, matching `pageIdentity(Page)`.
// Why:      The player holds page labels and rows, not `Page` objects, and a named page costs no row copy.
//
// In TS you'd write (pseudocode):
// ```ts
// function pageIdentityForItems(label: string | null, items: PageEntry[]): string | null {
//   if (label === null) return null;
//   return items.firstOrNull()?.name?.startsWith(label + "/") === true ? "folder:" + label : "root:" + label;
// }
// ```
/**
 * Returns the page identity of a page with [label] and [items], or null when no page exists.
 *
 * @param label displayed tab label of the page, or null when no page is selected
 * @param items rows of that page, whose first row's name distinguishes a folder page from a root page
 */
internal fun pageIdentityForItems(
    label: String?,
    items: List<PageEntry>,
): String? {
    /**
     * What:     `if (label == null) return null` keeps "no page" distinct from any named page.
     * Why:      A null page identity sends an empty string to the actor.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * if (label === null) return null;
     * ```
     */
    if (label == null) {
        return null
    }
    /**
     * What:     `val folderPage: Boolean = items.firstOrNull()?.name?.startsWith("$label/") == true` tests the
     *           folder-page marker.
     * Why:      It matches `pageIdentity(Page)` exactly, including a root page whose label equals a folder name.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const folderPage = items.firstOrNull()?.name?.startsWith(label + "/") === true;
     * ```
     */
    val folderPage: Boolean = items.firstOrNull()?.name?.startsWith("$label/") == true
    // What:     Prefix the label with its page kind.
    // Why:      Folder page `A` and root page `A` have distinct identities.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folderPage ? "folder:" + label : "root:" + label;
    // ```
    /** Label made of whole characters only, so the identity stays well formed wherever it is sent. */
    val wellFormed: String = textRustCanHold(label)
    return if (folderPage) {
        "folder:$wellFormed"
    } else {
        "root:$wellFormed"
    }
}

// What:     `internal fun visiblePageTrackUris(pageIndices, uriAt)` turns the list's laid-out row indices into
//           track addresses.
// Why:      The message sends only the visible rows, and mapping a bounded screenful costs the same whatever the page
//           size.
//
// In TS you'd write (pseudocode):
// ```ts
// function visiblePageTrackUris(pageIndices: number[], uriAt: (index: number) => string | null): string[] {
//   return pageIndices.mapNotNull((index) => uriAt(index));
// }
// ```
/**
 * Returns the track addresses of the laid-out open-page rows.
 *
 * @param pageIndices library indices of the visible track rows, at most one screenful
 * @param uriAt returns the track address at a library index, or null when absent
 */
internal fun visiblePageTrackUris(
    pageIndices: List<Int>,
    uriAt: (Int) -> String?,
): List<String> {
    // What:     Map each visible row's library index to its address, dropping absent indices.
    // Why:      The list reports only laid-out rows, so no page-sized scan happens here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pageIndices.mapNotNull((index) => uriAt(index));
    // ```
    return pageIndices.mapNotNull { index -> uriAt(index) }
}

// What:     `internal fun visibleSearchResultUris(state, visibleIndices)` returns the track addresses of the Search
//           rows laid out on screen.
// Why:      Search can hold many results, but only the visible rows can be tapped to start next.
//
// In TS you'd write (pseudocode):
// ```ts
// function visibleSearchResultUris(state: SearchState | null, visibleIndices: number[]): string[] {
//   if (!(state instanceof Results)) return [];
//   return visibleIndices.flatMap((index) => {
//     const result = state.items[index];
//     return result?.kind === TRACK && result.trackUri !== null ? [result.trackUri] : [];
//   });
// }
// ```
/**
 * Returns the track addresses shown in the laid-out Search result rows.
 *
 * @param state visible Search state, or null before any answer arrived
 * @param visibleIndices indices of the result rows the Search list laid out on screen
 */
internal fun visibleSearchResultUris(
    state: SearchState?,
    visibleIndices: List<Int>,
): List<String> {
    // What:     Keep only a results state; other states carry no result rows.
    // Why:      Empty, unavailable and no-match states have no track addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(state instanceof Results)) return [];
    // ```
    if (state !is SearchState.Results) {
        return emptyList()
    }
    // What:     Map each laid-out index to its track result's address, skipping folders and missing rows.
    // Why:      The message carries only visible rows that can start playing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return visibleIndices.map((index) => state.items[index]).filter((r) => r?.kind === TRACK)
    //   .map((r) => r.trackUri).filter((uri) => uri !== null);
    // ```
    return visibleIndices.mapNotNull { index ->
        /** Result row at this visible index, or null when the list reported an index past the end. */
        val result: SearchResult? = state.items.getOrNull(index)
        if (result != null && result.kind == SearchResultKind.TRACK) {
            result.trackUri
        } else {
            null
        }
    }
}
