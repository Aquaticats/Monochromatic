// Answers, for a track's URI, the cache metadata a library scan read, so later page reads and swipes reuse the scan's
// own size, time, parent folder name and unit instead of querying the provider again. The media library and the
// folder picker record different units for the same files: the volume name and the picked folder's tree URI.

package dev.monochromatic.musicplayer

// What:     `object` is the one instance of a class. It stores nothing: each answer is made from the row of a packed
//           list the process holds.
// Why:      A map with a record for every song was a second copy of what the list's columns say.
//
// In TS you'd write (pseudocode):
// ```ts
// export const TrackCacheMetadata = { of(uri) {}, clear() {} };
// ```
/** Cache metadata of the tracks of the lists held now, asked by URI. */
object TrackCacheMetadata {
    /** Returns the cache metadata for one track URI, or null when no held list has it from a listing. */
    fun of(uri: String): TrackFingerprint.CacheMeta? = HeldTrackFacts.factsOf(uri)?.cacheMeta()

    /** Forgets every held list and every metadata read for a track no list held; tests use this between cases. */
    fun clear() {
        HeldTrackFacts.clear()
        TrackFingerprint.clearRemembered()
        OpenedSongCacheMeta.clear()
    }
}
