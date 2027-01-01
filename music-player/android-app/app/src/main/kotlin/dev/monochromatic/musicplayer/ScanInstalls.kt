// The installs of one streaming load, which others can get between: a song deleted while the folder is still read
// leaves the library, and the load's next list, made from what it read before, must not bring it back.

package dev.monochromatic.musicplayer

/** Watches the library between the installs of one load. Main thread only. */
internal class ScanInstalls(private val controller: PlayerController) {
    /** The library as this load left it last, or as it found it. */
    private var own: LibraryAsItWas = controller.libraryNow()

    /** Installs a part of the load's list, unless another changed the library: then the end of the load settles it. */
    fun part(install: () -> Unit) {
        if (controller.changedSince(own)) {
            return
        }
        install()
        own = controller.libraryNow()
    }

    /**
     * Installs the load's whole list with [install], unless another changed the library: then [tracks] is taken in
     * beside that change and [install] is not run.
     *
     * @return whether [install] ran
     */
    suspend fun whole(tracks: List<Track>, install: () -> Unit): Boolean {
        if (controller.changedSince(own)) {
            controller.finishScanAfterOthers(tracks, own)
            return false
        }
        install()
        return true
    }
}
