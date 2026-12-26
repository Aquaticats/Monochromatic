// Whether two packed lists name the same files, so that one of them can be let go of.
//
// What:     `package ...` is this folder's namespace.
// Why:      The folder's owner and the background sweep compare the list they read with the one the app holds.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

/** Whether [other] holds the same addresses at the same paths, in the same order. */
internal fun PackedTracks.holdsTheSameFiles(other: PackedTracks): Boolean {
    if (size != other.size) {
        return false
    }
    if (sameBlocks(other)) {
        return true
    }
    for (at in indices) {
        /** The row's place. */
        val place: Int = order[at]
        /** The other row's place. */
        val otherPlace: Int = other.order[at]
        if (!rows.pathEquals(other.rows, place, otherPlace) ||
            !rows.addressEquals(other.rows, place, otherPlace)
        ) {
            return false
        }
    }
    return true
}

/** Whether [other] holds the same files as this list with the same sizes and times, as a sweep's marks read them. */
internal fun PackedTracks.holdsTheSameSignedFiles(other: PackedTracks): Boolean {
    if (!holdsTheSameFiles(other)) {
        return false
    }
    if (sameBlocks(other)) {
        return true
    }
    for (at in indices) {
        if (signatureAt(at) != other.signatureAt(at)) {
            return false
        }
    }
    return true
}

/**
 * Whether [other] has the very row blocks and the very path order, so that both lists hold the same rows with no
 * comparing of each.
 */
private fun PackedTracks.sameBlocks(other: PackedTracks): Boolean {
    if (rows.blocks.size != other.rows.blocks.size) {
        return false
    }
    for (number in rows.blocks.indices) {
        if (rows.blocks[number] !== other.rows.blocks[number]) {
            return false
        }
    }
    return order.contentEquals(other.order)
}
