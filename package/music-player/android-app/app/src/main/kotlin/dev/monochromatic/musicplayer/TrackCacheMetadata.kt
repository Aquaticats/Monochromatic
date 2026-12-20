// Stores the cache metadata a library scan read for each track URI, so later page reads and
// swipes reuse the scan's own size, time, parent folder name and unit instead of querying the
// provider again. The media library and the folder picker record different units for the same
// files: the volume name and the picked folder's tree URI.

package dev.monochromatic.musicplayer

import java.util.concurrent.ConcurrentHashMap

/**
 * Process-wide metadata map filled by the library sources as they read each row.
 */
object TrackCacheMetadata {
    /** Metadata of each scanned track, keyed by its content URI. */
    private val entries: ConcurrentHashMap<String, TrackFingerprint.CacheMeta> = ConcurrentHashMap()

    /** Remembers the cache metadata read for one track URI. */
    fun record(uri: String, meta: TrackFingerprint.CacheMeta) {
        entries[uri] = meta
    }

    /** Returns the recorded cache metadata for one track URI, or null when no scan has seen it. */
    fun of(uri: String): TrackFingerprint.CacheMeta? = entries[uri]

    /** Forgets every recorded entry; tests use this between cases. */
    fun clear() {
        entries.clear()
    }
}
