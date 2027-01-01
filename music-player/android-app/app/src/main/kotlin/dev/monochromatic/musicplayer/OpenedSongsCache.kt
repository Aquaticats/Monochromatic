// What the current virtual folder of opened songs keeps for the private cache: one entry by address, holding the
// provider display name and the metadata facts of its song. The whole map is replaced when another visit opens and
// dropped when the visit ends, so nothing from an earlier visit and nothing of a million ordinary songs gathers here.
package dev.monochromatic.musicplayer

// What:     `ConcurrentHashMap` is a map whose reads and writes from several threads are safe.
// Why:      the playback, page and measuring threads read entries the opening thread puts down.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a Map is single-threaded, so a lock would wrap it.
// ```
import java.util.concurrent.ConcurrentHashMap

/** One address of a song in the shown virtual folder: its provider name, and its facts once read. */
private class OpenedSongEntry(
    /** Provider display name of the song. */
    val name: String,
) {
    /** Cache facts read for this address, or null until a reader reads them. */
    @Volatile
    var meta: TrackFingerprint.CacheMeta? = null
}

/** The current virtual folder's songs for the private cache, by the addresses they have. */
internal object OpenedSongsCache {
    /** Entries of the visit showing now, or null when no opened virtual folder shows. */
    @Volatile
    private var entries: ConcurrentHashMap<String, OpenedSongEntry>? = null

    /** Takes [songs] of a virtual folder, under the addresses their rows use, and drops the earlier visit's entries. */
    fun show(songs: List<OutsideSong>, tracks: List<Track>) {
        /** Entries gathered for this visit. */
        val next: ConcurrentHashMap<String, OpenedSongEntry> = ConcurrentHashMap()
        for (index in songs.indices) {
            /** Provider display name of this song. */
            val name: String = songs[index].name
            next[songs[index].playAddress.toString()] = OpenedSongEntry(name = name)
            if (index < tracks.size) {
                next[tracks[index].uri] = OpenedSongEntry(name = name)
            }
        }
        entries = next
    }

    /** Forgets the visit's songs; called when the visit ends or the library becomes the person's own again. */
    fun clear() {
        entries = null
    }

    /** Provider display name remembered for [uri], or null when [uri] is not a song of the shown virtual folder. */
    fun nameOf(uri: String): String? = entries?.get(uri)?.name

    /** Cache facts already read for [uri], or null when none were read for the shown virtual folder. */
    fun metaOf(uri: String): TrackFingerprint.CacheMeta? = entries?.get(uri)?.meta

    /** Remembers [meta] for [uri] while the same visit still shows it. */
    fun rememberMeta(uri: String, meta: TrackFingerprint.CacheMeta) {
        /** The entry of [uri] for the shown visit, or null when it shows no such song. */
        val entry: OpenedSongEntry = entries?.get(uri) ?: return
        entry.meta = meta
    }

    /** Whether [uri] is an address of the shown virtual folder's songs. */
    fun isOpenedSong(uri: String): Boolean = entries?.containsKey(uri) == true
}
