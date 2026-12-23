// Owns the one process-wide native encrypted true-peak cache service handle.
// Connects AndroidKeyStore (PeakCacheKeystore) to truepeak_core::PrivacyCacheLibrary
// under filesDir/peak-cache/. Legacy decisions.db* and track-durations*.tsv* are deleted
// natively on open ("delete and re-measure").

package dev.monochromatic.musicplayer

import android.content.Context
import dev.monochromatic.musicplayer.core.StartableTracks
import dev.monochromatic.musicplayer.core.displayRootOf
import dev.monochromatic.musicplayer.core.pageIdentityForDisplayPath
import dev.monochromatic.musicplayer.core.relativeDisplayPaths
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Owns the one process-wide native encrypted true-peak cache service handle, shared by
 * foreground gain resolution, background warming, session sealing, and sweep-ledger sealing.
 */
object TruePeakGain {
    /** Directory holding the encrypted peak cache under the app-private files directory. */
    private const val CACHE_DIR_NAME = "peak-cache"

    /** The cached native service handle, `0` until created. */
    @Volatile
    private var handle: Long = 0L

    /**
     * What:     `pendingStartable` holds the newest compact startable message sent before the native service existed.
     * Why:      A player composition can run before the library scan creates the service; the handle creation sends
     *           this message so those startable tracks are still preferred.
     */
    @Volatile
    private var pendingStartable: StartableTracks? = null

    /**
     * What:     `pendingMemoryLimitMegabytes` holds the whole-MB memory limit chosen before the native service exists,
     *           or null when none was chosen yet.
     * Why:      The first native service creation passes this limit so the cache and gain table open under it before
     *           any fill begins; null and zero both mean Automatic.
     */
    @Volatile
    private var pendingMemoryLimitMegabytes: Int? = null

    /** Whether the first cache access after a lost or unreachable answer still checks for a new generation. */
    private val generationCheckPending: AtomicBoolean = AtomicBoolean(false)

    /** Generation directory names seen before the cache service opened. */
    @Volatile
    private var generationDirsBeforeOpen: Set<String> = emptySet()

    /** Whether a generation holding a store existed before the cache service opened. */
    @Volatile
    private var olderStoreExistedBeforeOpen: Boolean = false

    /** Whether the latest keystore answer this launch opened the secret. */
    @Volatile
    private var keystoreAnsweredOpened: Boolean = false

    /** Whether the first view registration has finished and therefore tried the locks. */
    @Volatile
    private var viewsRegistered: Boolean = false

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
            generationDirsBeforeOpen = beforeOpen
            olderStoreExistedBeforeOpen = olderStoreExisted
            keystoreAnsweredOpened = false
            generationCheckPending.set(olderStoreExisted)
            /** Quiet loader the native service calls on its own worker threads. */
            val loader = PeakKeystoreLoader(
                loadAnswer = { PeakCacheKeystore.load(appContext) },
                reportAnswer = { answer ->
                    keystoreAnsweredOpened = answer is PeakKeystoreAnswer.Opened
                    KeystoreNotices.reportKeystoreAnswer(answer)
                },
            )
            // What:     Read the pending whole-MB limit, using 0 for Automatic when none was stored.
            // Why:      The native create entry resolves this limit before opening the cache and gain table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const initialLimitMb = pendingMemoryLimitMegabytes ?? 0;
            // ```
            /** Whole-MB initial limit passed to the native create entry, 0 meaning Automatic. */
            val initialLimitMb: Int = pendingMemoryLimitMegabytes ?: 0
            /** Shared native service handle this first call created, or 0 when creation failed. */
            val created: Long = NativeBridge.nativeTruePeakServiceCreateWithKeystore(
                cacheDir,
                loader,
                initialLimitMb,
            )
            handle = created
            // What:     Send the newest compact startable message that arrived before the service existed.
            // Why:      The actor fills those tracks first, and the player's composition never created the service
            //           itself in the host tests or before the scan.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pending = pendingStartable;
            // if (created !== 0n && pending !== null) sendStartable(created, pending);
            // ```
            /** Newest compact startable message stored before this service existed, or null when none arrived. */
            val pending: StartableTracks? = pendingStartable
            if (created != 0L && pending != null) {
                sendStartable(created, pending)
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

    /** Reports a new cache generation or an opened lock once the first view registration tried unlock. */
    private fun finishGenerationCheck(context: Context, unlockedByRegistration: Boolean) {
        viewsRegistered = true
        if (!olderStoreExistedBeforeOpen) {
            return
        }
        /** Generation directory names present after registration tried the locks. */
        val afterOpen: Set<String> = generationDirectoryNames(
            File(context.applicationContext.filesDir, CACHE_DIR_NAME),
        )
        if (afterOpen != generationDirsBeforeOpen) {
            if (generationCheckPending.compareAndSet(true, false)) {
                KeystoreNotices.newGenerationStarted(olderExists = true)
            }
            return
        }
        if (unlockedByRegistration && !keystoreAnsweredOpened) {
            if (generationCheckPending.compareAndSet(true, false)) {
                KeystoreNotices.lockOpened()
            }
            return
        }
        if (keystoreAnsweredOpened) {
            generationCheckPending.set(false)
        }
    }

    /** Reports a new cache generation once after a later cache access changed the generations. */
    fun noteCacheAccess(context: Context) {
        if (!viewsRegistered || !olderStoreExistedBeforeOpen) {
            return
        }
        if (!generationCheckPending.get()) {
            return
        }
        /** Generation directory names present after this cache access. */
        val afterOpen: Set<String> = generationDirectoryNames(
            File(context.applicationContext.filesDir, CACHE_DIR_NAME),
        )
        if (afterOpen != generationDirsBeforeOpen) {
            if (generationCheckPending.compareAndSet(true, false)) {
                KeystoreNotices.newGenerationStarted(olderExists = true)
            }
        } else if (keystoreAnsweredOpened) {
            generationCheckPending.set(false)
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

    // What:     `fun tableGain(uri: String): Float?` reads one track's saved gain from the native memory table,
    //           returning null when it is not known or no cache service exists yet.
    // Why:      A track start reads this without creating the service and without waiting for the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function tableGain(uri: string): number | null {
    //   if (handle === 0n) return null;
    //   const gain = NativeBridge.nativeTableGain(handle, uri);
    //   return Number.isNaN(gain) ? null : gain;
    // }
    // ```
    /**
     * Returns the gain saved in the shared memory table for [uri], or null when it is not known.
     *
     * @param uri track address whose saved gain is read
     */
    fun tableGain(uri: String): Float? {
        /**
         * What:     `val h: Long = handle` reads the shared native service handle without creating it.
         * Why:      A load before any service exists must not bring one up or wait for anything.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const h = handle;
         * ```
         */
        val h: Long = handle
        // What:     `if (h == 0L) return null` answers "not known" when no service has opened yet.
        // Why:      There is no table to read before the service exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (h === 0n) return null;
        // ```
        if (h == 0L) {
            return null
        }
        /**
         * What:     `val gain: Float = NativeBridge.nativeTableGain(h, uri)` asks the table for the track's gain.
         * Why:      The native side answers from the lock-free snapshot without a message or a wait.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const gain = NativeBridge.nativeTableGain(h, uri);
         * ```
         */
        val gain: Float = NativeBridge.nativeTableGain(h, uri)
        // What:     `if (gain.isNaN()) return null` maps the not-known sentinel to a Kotlin null.
        // Why:      Callers tell a saved gain from a table miss with one nullable answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isNaN(gain)) return null;
        // ```
        if (gain.isNaN()) {
            return null
        }
        // What:     Return the known gain.
        // Why:      The start uses it as its starting gain and asks for no further lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return gain;
        // ```
        return gain
    }

    // What:     `fun setMemoryLimit(megabytes: Int?)` applies a whole-MB memory limit to the cache and gain table,
    //           or Automatic when the value is null or zero; a limit given before the service exists waits for its
    //           first opening.
    // Why:      Settings applies a new limit while the app runs without waiting for the cache actor, and the limit
    //           survives until service creation when no service has opened yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setMemoryLimit(megabytes: number | null): void {
    //   const h = handle;
    //   if (h === 0n) { pendingMemoryLimitMegabytes = megabytes ?? 0; return; }
    //   NativeBridge.nativeSetMemoryLimit(h, megabytes ?? 0);
    // }
    // ```
    /**
     * Applies a memory limit in whole megabytes, or Automatic when [megabytes] is null or zero, to the cache and
     * gain table without waiting for the cache actor.
     *
     * @param megabytes whole-MB limit, or null or zero for Automatic
     */
    @Synchronized
    fun setMemoryLimit(megabytes: Int?) {
        /**
         * What:     `val limitMb: Int = megabytes ?: 0` converts a null Automatic choice to the native zero sentinel.
         * Why:      A whole-MB limit is at least one, so zero is free to mean Automatic across the JNI boundary.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const limitMb = megabytes ?? 0;
         * ```
         */
        val limitMb: Int = megabytes ?: 0
        // What:     `if (handle == 0L)` checks whether the native service has opened yet.
        // Why:      A limit given before the service exists must wait for its first opening instead of creating it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (handle === 0n) { pendingMemoryLimitMegabytes = limitMb; return; }
        // ```
        if (handle == 0L) {
            pendingMemoryLimitMegabytes = limitMb
            return
        }
        /**
         * What:     `val h: Long = handle` copies the shared native service handle while synchronized.
         * Why:      The handle is non-zero here and can be passed straight to the native message entry.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const h = handle;
         * ```
         */
        val h: Long = handle
        // What:     `NativeBridge.nativeSetMemoryLimit(h, limitMb)` queues the limit message without waiting.
        // Why:      The actor applies the cap and table budget on its own thread and the settings row returns at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // NativeBridge.nativeSetMemoryLimit(h, limitMb);
        // ```
        NativeBridge.nativeSetMemoryLimit(h, limitMb)
    }

    // What:     `fun memoryLimitSizesMegabytes(): Pair<Int, Int>` asks the native cache budget for the automatic
    //           memory limit and the largest limit a person may choose, in whole MB, without opening the service.
    // Why:      Settings shows Automatic and clamps a typed number to the device's memory before any service exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function memoryLimitSizesMegabytes(): [number, number] {
    //   const sizes = NativeBridge.nativeMemoryLimitSizes();
    //   return [Number(sizes[0]), Number(sizes[1])];
    // }
    // ```
    /**
     * Returns the automatic and largest allowed memory limits in whole megabytes without opening the service.
     * The pair holds the automatic size first and the largest chosen size second.
     */
    fun memoryLimitSizesMegabytes(): Pair<Int, Int> {
        /**
         * What:     `val sizes: LongArray = NativeBridge.nativeMemoryLimitSizes()` reads both whole-MB sizes natively.
         * Why:      The shared cache budget owns the device memory rule and needs no service handle.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const sizes = NativeBridge.nativeMemoryLimitSizes();
         * ```
         */
        val sizes: LongArray = NativeBridge.nativeMemoryLimitSizes()
        // What:     `if (sizes.size != 2) throw IllegalStateException(...)` refuses a malformed native reply.
        // Why:      A missing size would otherwise silently become an IndexOutOfBounds instead of a clear diagnostic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sizes.length !== 2) throw new Error("native memory limit sizes must hold two values");
        // ```
        if (sizes.size != 2) {
            throw IllegalStateException("native memory limit sizes must hold two values, got ${sizes.size}")
        }
        /**
         * What:     `val automaticMb: Int = sizes[0].toInt()` narrows the first Long to Kotlin's 32-bit Int.
         * Why:      Whole MB counts fit the settings field's Int range and the UI takes Int values.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const automaticMb = Number(sizes[0]);
         * ```
         */
        val automaticMb: Int = sizes[0].toInt()
        /**
         * What:     `val largestMb: Int = sizes[1].toInt()` narrows the second Long to Kotlin's 32-bit Int.
         * Why:      The settings field's upper bound is an Int whole-MB count.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const largestMb = Number(sizes[1]);
         * ```
         */
        val largestMb: Int = sizes[1].toInt()
        // What:     Return the automatic size first and the largest chosen size second as a pair.
        // Why:      One function gives Settings both numbers it shows beside the controls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [automaticMb, largestMb];
        // ```
        return Pair(automaticMb, largestMb)
    }

    /** Send one compact startable message through the native entry. */
    private fun sendStartable(
        h: Long,
        request: StartableTracks,
    ) {
        // What:     Pass empty strings for absent values and the two bounded visible-row arrays.
        // Why:      The JNI entry reads fixed arguments whose absent strings mean none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // NativeBridge.nativeSetStartableTracks(h, request.saved ?? "", request.playingPage ?? "",
        //   request.openPage ?? "", request.visiblePage.toTypedArray(), request.visibleSearch.toTypedArray());
        // ```
        NativeBridge.nativeSetStartableTracks(
            handle = h,
            saved = request.saved ?: "",
            playingPage = request.playingPage ?: "",
            openPage = request.openPage ?: "",
            visiblePage = request.visiblePage.toTypedArray(),
            visibleSearch = request.visibleSearch.toTypedArray(),
        )
    }

    /**
     * What:     `suspend fun setStartableTracks(request: StartableTracks)` sends the compact startable message to
     *           the native actor on the IO dispatcher, without waiting for a reply.
     * Why:      The message names pages plus visible rows, so it costs the same whatever the page or library holds,
     *           and sending it off the main thread never makes a frame wait for the cache actor.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async function setStartableTracks(request: StartableTracks): Promise<void> {
     *   await withContext(IO, () => {
     *     pendingStartable = request;
     *     if (handle !== 0n) sendStartable(handle, request);
     *   });
     * }
     * ```
     *
     * @param request saved track, named pages, and visible rows in priority order
     */
    suspend fun setStartableTracks(request: StartableTracks) {
        // What:     `withContext(Dispatchers.IO) { ... }` runs the handle lookup and fire-and-forget call off
        //           the main thread.
        // Why:      Opening the service or queueing the message must never stall a Compose frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await withContext(Dispatchers.IO, async () => { /* ... */ });
        // ```
        withContext(Dispatchers.IO) {
            // What:     `pendingStartable = request` keeps the newest message for a service that does not exist yet.
            // Why:      Composition before the library scan creates the service must not call native code or lose the
            //           startable preference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pendingStartable = request;
            // ```
            pendingStartable = request
            /**
             * What:     `val h: Long = handle` reads the existing shared service handle without creating one.
             * Why:      The host tests have no native library, and only the scan's own handle creation brings the
             *           service up on a device.
             *
             * In TS you'd write (pseudocode):
             * ```ts
             * const h = handle;
             * ```
             */
            val h: Long = handle
            // What:     `if (h == 0L) return@withContext` stops when no service has opened yet.
            // Why:      The pending message is sent when the handle creation runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (h === 0n) return;
            // ```
            if (h == 0L) {
                return@withContext
            }
            // What:     Send the compact message without waiting for the actor.
            // Why:      Only the visible arrays are copied; page identities stay single strings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sendStartable(h, request);
            // ```
            sendStartable(h = h, request = request)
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
            /** Segments of the library root that the scan paths are relative to, from the first track source. */
            val root: List<String>? = tracks.firstOrNull()?.let { track -> displayRootOf(track.uri) }
            /** Relative display path of each scanned track, the same paths `buildLibrary` paginates. */
            val displayPaths: List<String> = relativeDisplayPaths(tracks.map { track -> track.displayPath }, root)
            /** Track URI, metadata, and page identity grouped by unit identity, preserving scan order. */
            val byUnit: Map<String, List<Triple<String, TrackFingerprint.CacheMeta, String>>> =
                tracks.mapIndexedNotNull { index, track ->
                    TrackCacheMetadata.of(track.uri)?.let { meta ->
                        Triple(track.uri, meta, pageIdentityForDisplayPath(displayPaths[index]))
                    }
                }.filter { (_, meta, _) -> meta.unit.isNotEmpty() }.groupBy { (_, meta, _) -> meta.unit }
            /** Whether any registered view opened the library secret. */
            var anyUnlocked: Boolean = false
            for ((unit, entries) in byUnit) {
                /** Parent folder names of the unit's files. */
                val folders: Array<String> = entries.map { (_, meta, _) -> meta.folder }.toTypedArray()
                /** File names of the unit's files. */
                val names: Array<String> = entries.map { (_, meta, _) -> meta.name }.toTypedArray()
                /** Byte sizes of the unit's files. */
                val sizes: LongArray = entries.map { (_, meta, _) -> meta.size }.toLongArray()
                /** Modification times in nanoseconds of the unit's files. */
                val mtimes: LongArray = entries.map { (_, meta, _) -> meta.mtimeNs }.toLongArray()
                /** Content URIs of the unit's files. */
                val uris: Array<String> = entries.map { (uri, _, _) -> uri }.toTypedArray()
                /** Page identities of the unit's files. */
                val pages: Array<String> = entries.map { (_, _, page) -> page }.toTypedArray()
                /** Whether this view registration opened the library secret. */
                val opened: Boolean = NativeBridge.nativeRegisterView(
                    h,
                    unit,
                    folders,
                    names,
                    sizes,
                    mtimes,
                    uris,
                    pages,
                    opener,
                )
                if (opened) {
                    anyUnlocked = true
                }
            }
            finishGenerationCheck(context, unlockedByRegistration = anyUnlocked)
            maybeReseal(context)
        }
    }

    /**
     * Tells the native side that one batch of view lookups finished, so changed folders append fresh locks.
     *
     * @param tracks tracks whose lookups just finished
     */
    suspend fun viewLookupsDone(tracks: List<Track>) {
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
