// Whether a song file is open on the drive now, as the playback engine reports it.

package dev.monochromatic.musicplayer

/** Process-wide flag the playback engine sets while it reads a song file or holds one not yet whole in memory. */
internal object SongFilesOnTheDrive {
    /** True while any playing or next song file is open and not yet wholly in memory. */
    @Volatile
    var isOpen: Boolean = false
}
