// Opens one track's file for the native cache's Opus-lock read through a ParcelFileDescriptor,
// the same kind of descriptor RustEngine opens for decoding. Kotlin detaches the raw descriptor,
// and the native side takes ownership and closes it after reading the small header and tail.

package dev.monochromatic.musicplayer

import android.content.Context
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.util.Log
import java.io.File

/**
 * Kotlin-side descriptor opener called by the native cache actor while it tries Opus locks.
 */
class PeakCacheFileOpener(
    /** Application context whose content resolver opens content URIs. */
    private val context: Context,
) {
    /**
     * Opens [uri] read-only and returns its detached raw descriptor, or `-1` when it cannot be opened.
     */
    fun openFd(uri: String): Int {
        return try {
            /** Descriptor opened from a bare path or through the content resolver. */
            val descriptor: ParcelFileDescriptor? = if (uri.startsWith("/")) {
                ParcelFileDescriptor.open(File(uri), ParcelFileDescriptor.MODE_READ_ONLY)
            } else {
                context.contentResolver.openFileDescriptor(Uri.parse(uri), "r")
            }
            if (descriptor == null) {
                -1
            } else {
                // The native side closes the detached descriptor after its header and tail reads.
                descriptor.detachFd()
            }
        } catch (expectedFailure: Exception) {
            Log.w(LOG_TAG, "could not open a descriptor for Opus lock recovery", expectedFailure)
            -1
        }
    }

    /** Static companion holding the log tag used by descriptor open failures. */
    companion object {
        /** Logcat tag of descriptor open failures. */
        private const val LOG_TAG: String = "PeakCacheFileOpener"
    }
}
