// Owns the one process-wide native encrypted true-peak cache service handle.
// Connects AndroidKeyStore (PeakCacheKeystore) to truepeak_core::PrivacyCacheLibrary
// under filesDir/peak-cache/. Legacy decisions.db* and track-durations*.tsv* are deleted
// natively on open ("delete and re-measure").

package dev.monochromatic.musicplayer

import android.content.Context
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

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

    /** Whether the first cache access after a lost or unreachable answer still checks for a new generation. */
    private val generationCheckPending: AtomicBoolean = AtomicBoolean(false)

    /** Generation directory names seen before the cache service opened. */
    @Volatile
    private var generationDirsBeforeOpen: Set<String> = emptySet()

    /** Whether a generation holding a store existed before the cache service opened. */
    @Volatile
    private var olderStoreExistedBeforeOpen: Boolean = false

    /**
     * Returns the shared native true-peak service handle, opening it on first use.
     */
    @Synchronized
    fun handle(context: Context): Long {
        if (handle == 0L) {
            /** Application context whose files directory holds the encrypted cache. */
            val appContext = context.applicationContext
            /** Directory of the encrypted peak-cache generations. */
            val cacheDirectory = File(appContext.filesDir, CACHE_DIR_NAME)
            /** Generation directory names present before the service creates its own. */
            val beforeOpen: Set<String> = generationDirectoryNames(cacheDirectory)
            /** Whether an older generation already held a cache store. */
            val olderStoreExisted: Boolean = beforeOpen.any { name ->
                File(cacheDirectory, name).resolve("check").exists()
            }
            /** Absolute path of the encrypted peak-cache directory. */
            val cacheDir = cacheDirectory.absolutePath
            /** Normalized answer from the keystore wrapper. */
            val answer = PeakCacheKeystore.load(appContext)
            KeystoreNotices.reportKeystoreAnswer(answer)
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
            if (answer !is PeakKeystoreAnswer.Opened) {
                generationDirsBeforeOpen = beforeOpen
                olderStoreExistedBeforeOpen = olderStoreExisted
                generationCheckPending.set(true)
            }
        }
        return handle
    }

    /** Reads the names of the peak-cache generation directories under [cacheDirectory]. */
    private fun generationDirectoryNames(cacheDirectory: File): Set<String> {
        if (!cacheDirectory.isDirectory) {
            return emptySet()
        }
        /** Entries under the cache directory, or null when it cannot be listed. */
        val entries: Array<File>? = cacheDirectory.listFiles()
        if (entries == null) {
            return emptySet()
        }
        /** Generation directory names found in the listing. */
        val names: MutableSet<String> = mutableSetOf()
        for (entry in entries) {
            if (entry.isDirectory && entry.name.startsWith("gen-")) {
                names += entry.name
            }
        }
        return names
    }

    /** Reports a new cache generation once after the first cache access ending unlock. */
    fun noteCacheAccess(context: Context) {
        if (!generationCheckPending.compareAndSet(true, false)) {
            return
        }
        if (!olderStoreExistedBeforeOpen) {
            return
        }
        /** Generation directory names present after the first cache access. */
        val afterOpen: Set<String> = generationDirectoryNames(
            File(context.applicationContext.filesDir, CACHE_DIR_NAME),
        )
        if (afterOpen != generationDirsBeforeOpen) {
            KeystoreNotices.newGenerationStarted(olderExists = true)
        }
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
        noteCacheAccess(context)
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
        /** Plaintext reopened from the sealed bytes, or null when no retained secret opens them. */
        val opened: ByteArray? = NativeBridge.nativeOpenSelected(h, sealed)
        noteCacheAccess(context)
        if (opened != null) {
            KeystoreNotices.secretOpened()
        }
        return opened
    }
}
