// Stores the cache metadata a library scan read for each track URI, so later page reads and
// swipes reuse the scan's own size, time, parent folder name and unit instead of querying the
// provider again. The media library and the folder picker record different units for the same
// files: the volume name and the picked folder's tree URI.

package dev.monochromatic.musicplayer

// What:     `import` makes a name of another package usable here without its full path.
// Why:      entries are keyed by the one string held for each track's address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.util.concurrent.ConcurrentHashMap

/**
 * Process-wide metadata map filled by the library sources as they read each row.
 */
object TrackCacheMetadata {
    /** Metadata of each scanned track, keyed by its content URI. */
    private val entries: ConcurrentHashMap<String, TrackFingerprint.CacheMeta> = ConcurrentHashMap()

    // What:     a second thread-safe map from a string to the one copy of it that is kept.
    // Why:      every file of a folder names the same folder, and every file of a tree the same
    //           tree; each scan row builds those strings anew.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // JS engines cannot tell two equal strings apart, so there is nothing to do in TS.
    // ```
    /** One copy of each folder name and unit, keyed by itself. */
    private val names: ConcurrentHashMap<String, String> = ConcurrentHashMap()

    // What:     `putIfAbsent(name, name)` stores the string under itself unless an equal one is
    //           there, and returns that earlier one (null when there was none); `?:` then picks ours.
    // Why:      hand back the one copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = (name: string): string => name;
    // ```
    /** Returns the one copy held of [name]. */
    private fun shared(name: String): String = names.putIfAbsent(name, name) ?: name

    /** Remembers the cache metadata read for one track URI. */
    fun record(uri: String, meta: TrackFingerprint.CacheMeta) {
        // What:     `meta.copy(folder = ..., unit = ...)` is a new record with two fields replaced.
        // Why:      the record kept points at the shared strings, and its key is the shared address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.set(uri, { ...meta, folder: shared(meta.folder), unit: shared(meta.unit) });
        // ```
        entries[TrackSignatures.sharedUri(uri)] = meta.copy(folder = shared(meta.folder), unit = shared(meta.unit))
    }

    /** Returns the recorded cache metadata for one track URI, or null when no scan has seen it. */
    fun of(uri: String): TrackFingerprint.CacheMeta? = entries[uri]

    /** Forgets every recorded entry; tests use this between cases. */
    fun clear() {
        entries.clear()
        names.clear()
    }
}
