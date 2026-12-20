// Owns the one process-wide native encrypted true-peak cache service handle.
// Connects AndroidKeyStore (PeakCacheKeystore) to truepeak_core::PrivacyCacheLibrary
// under filesDir/peak-cache/. Legacy decisions.db* and track-durations*.tsv* are deleted
// natively on open ("delete and re-measure").

package dev.monochromatic.musicplayer

import android.content.Context
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Owns the one process-wide native encrypted true-peak cache service handle, shared by
 * foreground gain resolution, background warming, session sealing, and sweep-ledger sealing.
 */
object TruePeakGain {
    /** Directory holding the encrypted peak cache under the app-private files directory. */
    private const val CACHE_DIR_NAME = "peak-cache"

    /** Native kind value for a keystore answer that opened the library secret. */
    private const val KEYSTORE_OPENED = 0

    /** Native kind value for a keystore that is temporarily unavailable. */
    private const val KEYSTORE_UNREACHABLE = 2

    /** Native kind value for a missing, corrupt or foreign keystore secret. */
    private const val KEYSTORE_LOST = 3

    /** The cached native service handle, `0` until created. */
    @Volatile
    private var handle: Long = 0L

    /**
     * Returns the shared native true-peak service handle, opening it on first use.
     */
    @Synchronized
    fun handle(context: Context): Long {
        if (handle == 0L) {
            /** Application context whose files directory holds the encrypted cache. */
            val appContext = context.applicationContext
            /** Absolute path of the encrypted peak-cache directory. */
            val cacheDir = File(appContext.filesDir, CACHE_DIR_NAME).absolutePath
            /** Normalized answer from the keystore wrapper. */
            val answer = PeakCacheKeystore.load(appContext)
            /** Native keystore kind number passed to the service. */
            val kind = when (answer) {
                is PeakKeystoreAnswer.Opened -> KEYSTORE_OPENED
                PeakKeystoreAnswer.Unreachable -> KEYSTORE_UNREACHABLE
                PeakKeystoreAnswer.Lost -> KEYSTORE_LOST
            }
            /** Unwrapped library secret bytes, or null when the keystore did not open one. */
            val secret = when (answer) {
                is PeakKeystoreAnswer.Opened -> answer.secret
                else -> null
            }
            handle = NativeBridge.nativeTruePeakServiceCreate(cacheDir, kind, secret)
        }
        return handle
    }

    /** If unlock created or rotated a secret, wrap and persist it via AndroidKeyStore. */
    fun maybeReseal(context: Context) {
        /** Shared native service handle. */
        val h = handle(context)
        if (h == 0L) {
            return
        }
        /** Secret the native service asked to wrap again, or null when none was requested. */
        val secret = NativeBridge.nativeTakeResealSecret(h) ?: return
        if (secret.size == PeakCacheKeystore.SECRET_BYTES) {
            PeakCacheKeystore.seal(context.applicationContext, secret)
        }
    }

    /** Flush unsaved encrypted cache writes to disk. */
    fun flush(context: Context) {
        /** Shared native service handle. */
        val h = handle(context)
        if (h != 0L) {
            NativeBridge.nativeTruePeakFlush(h)
            maybeReseal(context)
        }
    }

    /** Seal selected-track or ledger bytes using the working generation's secret. */
    fun sealSelected(context: Context, plaintext: ByteArray): ByteArray? {
        /** Shared native service handle. */
        val h = handle(context)
        if (h == 0L) {
            return null
        }
        /** Sealed bytes, or null when no working generation is available. */
        val sealed = NativeBridge.nativeSealSelected(h, plaintext)
        maybeReseal(context)
        return sealed
    }

    /** Open sealed selected-track or ledger bytes using any unlocked generation's secret. */
    fun openSelected(context: Context, sealed: ByteArray): ByteArray? {
        /** Shared native service handle. */
        val h = handle(context)
        if (h == 0L) {
            return null
        }
        return NativeBridge.nativeOpenSelected(h, sealed)
    }

    /**
     * Registers the scanned library views and tries their time and Opus locks for the library secret.
     *
     * @param context any context of this app
     * @param tracks every track of the active library source
     */
    suspend fun registerViews(context: Context, tracks: List<Track>) {
        withContext(Dispatchers.IO) {
            /** Shared native service handle. */
            val h = handle(context)
            if (h == 0L) {
                return@withContext
            }
            /** Application context used by the Kotlin descriptor opener. */
            val appContext: Context = context.applicationContext
            /** Opener that hands the native side detached descriptors for Opus lock reads. */
            val opener: PeakCacheFileOpener = PeakCacheFileOpener(appContext)
            /** Track URI and metadata pairs grouped by unit identity, preserving scan order. */
            val byUnit: Map<String, List<Pair<String, TrackFingerprint.CacheMeta>>> = tracks.mapNotNull { track ->
                TrackCacheMetadata.of(track.uri)?.let { meta -> track.uri to meta }
            }.filter { (_, meta) -> meta.unit.isNotEmpty() }.groupBy { (_, meta) -> meta.unit }
            for ((unit, entries) in byUnit) {
                /** Parent folder names of the unit's files. */
                val folders: Array<String> = entries.map { (_, meta) -> meta.folder }.toTypedArray()
                /** File names of the unit's files. */
                val names: Array<String> = entries.map { (_, meta) -> meta.name }.toTypedArray()
                /** Byte sizes of the unit's files. */
                val sizes: LongArray = entries.map { (_, meta) -> meta.size }.toLongArray()
                /** Modification times in nanoseconds of the unit's files. */
                val mtimes: LongArray = entries.map { (_, meta) -> meta.mtimeNs }.toLongArray()
                /** Content URIs of the unit's files. */
                val uris: Array<String> = entries.map { (uri, _) -> uri }.toTypedArray()
                NativeBridge.nativeRegisterView(h, unit, folders, names, sizes, mtimes, uris, opener)
            }
            maybeReseal(context)
        }
    }

    /**
     * Tells the native side that one batch of view lookups finished, so changed folders append fresh locks.
     *
     * @param context any context of this app
     * @param tracks tracks whose lookups just finished
     */
    suspend fun viewLookupsDone(context: Context, tracks: List<Track>) {
        withContext(Dispatchers.IO) {
            /** Shared native service handle, or 0 when no service has opened in this process. */
            val h: Long = handle
            if (h == 0L) {
                return@withContext
            }
            /** Units touched by this batch, each finished once. */
            val units: Set<String> = tracks.mapNotNull { track ->
                TrackCacheMetadata.of(track.uri)?.unit
            }.filter { unit -> unit.isNotEmpty() }.toSet()
            for (unit in units) {
                NativeBridge.nativeFinishViewLookups(h, unit)
            }
        }
    }
}
