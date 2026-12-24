// Pure scroll rules for the track list pane: what identifies a page, which playing row position is current, and
// which item a page change scrolls to. This file has no Compose imports, so it is unit-tested on the JVM.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the entries they read.
// Why:      The rules take `TrackListEntry` values only, so they share its package and need no import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal fun entryKeyOf(entry: TrackListEntry): String` gives each entry a stable list key.
// Why:      Keys keep row state with its track as the list changes, and the prefixes keep rows and headers apart.
//
// In TS you'd write (pseudocode):
// ```ts
// const entryKeyOf = (entry: TrackListEntry): string =>
//   entry.kind === "row" ? `row-${entry.row.indexInLibrary}` : `header-${entry.name}`;
// ```
/** Stable key for one entry, built from the library index for rows and the subfolder name for headers. */
internal fun entryKeyOf(entry: TrackListEntry): String = when (entry) {
    is TrackListEntry.RowEntry -> "row-" + entry.row.indexInLibrary
    is TrackListEntry.HeaderEntry -> "header-" + entry.name
}

// What:     `private fun pageTokenOf(entry: TrackListEntry): String` gives one entry its index-free page token.
// Why:      A row is identified by its title and a header by its name, so a library scan that shifts library indexes
//           leaves the token unchanged. The prefixes keep a row and a header with one text apart.
//
// In TS you'd write (pseudocode):
// ```ts
// const pageTokenOf = (entry: TrackListEntry): string =>
//   entry.kind === "row" ? `row:${entry.row.title}` : `header:${entry.name}`;
// ```
/** Index-free token for one entry, built from the track title for rows and the subfolder name for headers. */
private fun pageTokenOf(entry: TrackListEntry): String = when (entry) {
    is TrackListEntry.RowEntry -> "row:" + entry.row.title
    is TrackListEntry.HeaderEntry -> "header:" + entry.name
}

// What:     `internal fun pageIdentityOf(entries: List<TrackListEntry>): List<String>` lists the page tokens in order.
// Why:      The tokens follow the shown folder's tracks, and stay the same when the playing row, a measure, or a
//           library index changes. A track added to or removed from the folder changes the list, which
//           isSamePageUpdate reads.
//
// In TS you'd write (pseudocode):
// ```ts
// const pageIdentityOf = (entries: TrackListEntry[]): string[] => entries.map(pageTokenOf);
// ```
/** Ordered tokens of the entries on one page, which identify the page while its tracks and headers stay the same. */
internal fun pageIdentityOf(entries: List<TrackListEntry>): List<String> = PageTokens(entries)

/** The tokens of one page's entries, each made when it is compared, and which page it is when that is known. */
internal class PageTokens(private val entries: List<TrackListEntry>) : AbstractList<String>(), RandomAccess {
    /** Which page the entries are of, or null for a plain list. */
    val page: String? = (entries as? PageRows)?.page

    /** As many tokens as entries. */
    override val size: Int get() = entries.size

    /** The token of the entry at this position, made now. */
    override fun get(index: Int): String = pageTokenOf(entries[index])
}

/** Whether both token lists name their page and the two pages differ. */
private fun areOfTwoPages(previous: List<String>, next: List<String>): Boolean {
    /** Page of the older tokens. */
    val before: String = (previous as? PageTokens)?.page ?: return false
    /** Page of the newer tokens. */
    val after: String = (next as? PageTokens)?.page ?: return false
    return before != after
}

/**
 * Follows the pages one list shows and numbers them: the number changes when the tokens do, and a page asked about
 * after a change is compared with the one last asked about.
 *
 * It holds the newest tokens only when they are equal to the ones before, so an older library is not kept alive.
 */
internal class PageFollower {
    /** Tokens of the page shown now, or null before the first. */
    private var current: List<String>? = null
    /** Tokens of the page last asked about, or null before that. */
    private var handled: List<String>? = null
    /** Number of the page shown now. */
    private var number: Int = 0

    /** The number of the page [next] shows. */
    fun numberOf(next: List<String>): Int {
        /** Tokens shown before these. */
        val before: List<String>? = current
        current = next
        if (before == null || areOfTwoPages(before, next) || before != next) {
            number += 1
        } else if (handled === before) {
            handled = next
        }
        return number
    }

    /** Whether the page shown now is the one shown at the last call, by [isSamePageUpdate]. */
    fun staysOnThePage(): Boolean {
        /** Tokens shown now. */
        val next: List<String> = current ?: return false
        /** Whether they are the page last asked about. */
        val same: Boolean = isSamePageUpdate(previous = handled, next = next)
        handled = next
        return same
    }
}

// What:     `private fun isSubsequence(shorter: List<String>, longer: List<String>): Boolean` tells whether the
//           tokens of `shorter` appear in `longer` in the same order.
// Why:      A scan inserts tracks between existing ones and a rescan drops some, so the old page stays an ordered
//           subsequence of the new one. Tokens of other tracks may sit between the matched ones.
//
// In TS you'd write (pseudocode):
// ```ts
// const isSubsequence = (shorter: string[], longer: string[]): boolean => {
//   let matched = 0;
//   for (const token of longer) if (matched < shorter.length && shorter[matched] === token) matched++;
//   return matched === shorter.length;
// };
// ```
/** Whether every token of [shorter] appears in [longer] in the same order, with other tokens allowed between them. */
private fun isSubsequence(shorter: List<String>, longer: List<String>): Boolean {
    /** Count of leading tokens of [shorter] already matched while walking [longer]. */
    var matched: Int = 0
    if (shorter.size > longer.size) {
        return false
    }
    for (token in longer) {
        if (matched < shorter.size && shorter[matched] == token) {
            matched += 1
        }
    }
    return matched == shorter.size
}

// What:     `internal fun isSamePageUpdate(previous: List<String>?, next: List<String>): Boolean` tells whether a new
//           identity is the page that was already shown.
// Why:      A library scan that adds or drops tracks in the shown folder keeps the page, so the list must not scroll.
//           A first population, an emptied page, or a different folder is a page change.
//
// In TS you'd write (pseudocode):
// ```ts
// const isSamePageUpdate = (previous: string[] | null, next: string[]): boolean =>
//   previous !== null && previous.length > 0 && next.length > 0 &&
//   (isSubsequence(previous, next) || isSubsequence(next, previous));
// ```
/** Whether [next] is the page shown in [previous], which holds when one token list is an ordered subsequence of it. */
internal fun isSamePageUpdate(previous: List<String>?, next: List<String>): Boolean {
    if (previous == null || previous.isEmpty() || next.isEmpty() || areOfTwoPages(previous, next)) {
        return false
    }
    return isSubsequence(previous, next) || isSubsequence(next, previous)
}

// What:     `internal fun currentPositionOf(entries: List<TrackListEntry>, playingIndex: Int?): Int?` finds the playing
//           row's position.
// Why:      The reveal and page scrolls need the list position of the playing row, and a list without one has none.
//           The playing row is named by its library index, so the entries stay the same list while the playing track
//           changes (rebuilding thousands of rows for each track change cost a visible stall).
//
// In TS you'd write (pseudocode):
// ```ts
// const currentPositionOf = (entries: TrackListEntry[], playingIndex: number | null): number | null => {
//   if (playingIndex === null) return null;
//   const position = entries.findIndex((e) => e.kind === "row" && e.row.indexInLibrary === playingIndex);
//   return position < 0 ? null : position;
// };
// ```
/** Position among the entries of the row whose library index is [playingIndex], or null when none is. */
internal fun currentPositionOf(entries: List<TrackListEntry>, playingIndex: Int?): Int? {
    if (playingIndex == null) {
        return null
    }
    /** Index of the first row with the playing library index, or a negative value when no row has it. */
    val position: Int = if (entries is PageRows) {
        // Found by its number, without making the entries before it.
        entries.positionOfTrack(playingIndex)
    } else {
        entries.indexOfFirst { entry ->
            entry is TrackListEntry.RowEntry && entry.row.indexInLibrary == playingIndex
        }
    }
    if (position < 0) {
        return null
    }
    return position
}

// What:     `internal fun pageEntryScrollTarget(entries: List<TrackListEntry>, playingIndex: Int?): Int` gives the item
//           a page scrolls to.
// Why:      A page that holds the playing row starts at that row, and any other page starts at its top.
//
// In TS you'd write (pseudocode):
// ```ts
// const pageEntryScrollTarget = (entries: TrackListEntry[], playingIndex: number | null): number =>
//   currentPositionOf(entries, playingIndex) ?? 0;
// ```
/** Item the list scrolls to when a page appears or changes: the playing row, or the top when no row is playing. */
internal fun pageEntryScrollTarget(entries: List<TrackListEntry>, playingIndex: Int?): Int =
    currentPositionOf(entries, playingIndex) ?: 0

/**
 * Load-order index of the track row at this position, or null at a heading or outside the list. Read from the layout
 * of a [PageRows], so that asking which track stands somewhere makes no entry and reads no path.
 */
internal fun rowIndexAt(entries: List<TrackListEntry>, position: Int): Int? =
    if (entries is PageRows) {
        entries.trackIndexAt(position)
    } else {
        (entries.getOrNull(position) as? TrackListEntry.RowEntry)?.row?.indexInLibrary
    }

/** The key [entryKeyOf] gives the entry at this position, without reading the path of a row. */
internal fun entryKeyAt(entries: List<TrackListEntry>, position: Int): String =
    rowIndexAt(entries, position)?.let { index -> "row-" + index } ?: entryKeyOf(entries[position])

/** One flag per entry, true for the track rows, each read when asked for. */
internal fun selectableRowsOf(entries: List<TrackListEntry>): List<Boolean> = object : AbstractList<Boolean>() {
    /** As many flags as entries. */
    override val size: Int get() = entries.size

    /** Whether the entry at this position is a track row. */
    override fun get(index: Int): Boolean =
        if (entries is PageRows) !entries.isHeading(index) else entries[index] is TrackListEntry.RowEntry
}

/** Entry position of the nearest heading at or before [position], or -1 when none comes before it. */
internal fun headingAtOrBefore(entries: List<TrackListEntry>, position: Int): Int {
    if (entries is PageRows) {
        return entries.headingPositionAtOrBefore(position)
    }
    return (position downTo 0).firstOrNull { index -> entries[index] is TrackListEntry.HeaderEntry } ?: -1
}

// What:     `internal fun libraryIndexNear(entries: List<TrackListEntry>, position: Int): Int?` names the track that a
//           list position shows, or the closest track when the position holds a subfolder header.
// Why:      The measure refresh starts reading at the first visible track, and the list reports its first visible
//           position, which can be a header with no library index of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const libraryIndexNear = (entries: TrackListEntry[], position: number): number | null => {
//   const at = Math.max(0, position);
//   const after = entries.slice(at).find((e) => e.kind === "row");
//   if (after) return after.row.indexInLibrary;
//   const before = entries.slice(0, at).reverse().find((e) => e.kind === "row");
//   return before ? before.row.indexInLibrary : null;
// };
// ```
/** Library index of the first row at or after [position], else of the last row before it, or null without rows. */
internal fun libraryIndexNear(entries: List<TrackListEntry>, position: Int): Int? {
    /** First position to look at, kept inside the list. */
    val from: Int = position.coerceIn(0, entries.size)
    for (at in from until entries.size) {
        /** Track at this position, when a row stands there. */
        val index: Int? = rowIndexAt(entries, at)
        if (index != null) {
            return index
        }
    }
    for (at in from - 1 downTo 0) {
        /** Track at this position, looked at from the position backwards. */
        val index: Int? = rowIndexAt(entries, at)
        if (index != null) {
            return index
        }
    }
    return null
}
