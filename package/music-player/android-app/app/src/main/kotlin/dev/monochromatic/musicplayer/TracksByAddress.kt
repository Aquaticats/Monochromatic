// The songs of a library that have one of some addresses.

package dev.monochromatic.musicplayer

/**
 * The songs of [library] whose address is in [wanted], by address. The map is as large as what is wanted, not as the
 * library: a sweep holds it for as long as it measures, and mostly wants few of the songs.
 */
internal fun tracksByAddress(library: List<Track>, wanted: Collection<String>): Map<String, Track> {
    /** The addresses, to be asked once for each song. */
    val asked: Set<String> = wanted.toHashSet()
    /** The songs found. */
    val found = HashMap<String, Track>()
    for (track in library) {
        if (track.uri in asked) {
            found[track.uri] = track
        }
    }
    return found
}
