package dev.monochromatic.musicplayer

// What:     the imports bring in Android's file access, the columns of a document provider, logging, background
//           threads and Kotlin coroutines.
// Why:      a track is measured here for a folder that keeps its own levels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { open } from 'node:fs/promises';
// ```
import android.content.Context

// What:     `import android.database.Cursor` is the rows a query answers with, read one row and column at a time.
// Why:      The row of one document is read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// type Row = Record<string, unknown>;
// ```
import android.database.Cursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.util.Log
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext

/** Tag of the lines this file logs. */
private const val MEASURING_LOG_TAG: String = "MusicFolderMeasuring"

/** Place of the gain in the reply of the native measuring. */
private const val REPLY_GAIN: Int = 0

/** Place of the kind byte in the reply. */
private const val REPLY_KIND: Int = 1

/** Place of the peak in the reply. */
private const val REPLY_PEAK: Int = 2

/** Place of the length in the reply. */
private const val REPLY_SECONDS: Int = 3

/** Place of the content identity's highest part in the reply. */
private const val REPLY_IDENTITY: Int = 4

/** The one-value reply that says the file has no sound; the Rust measure JNI writes the same number. */
private const val REPLY_NO_SOUND: Double = 1.0

/** Bits of one part of the content identity in the reply. */
private const val IDENTITY_PART_BITS: Int = 32

/** Parts of the content identity in the reply, two for each half. */
private const val IDENTITY_PARTS: Int = 4

/** Name, size and time of a file as its provider gave them just before it was read. */
internal data class FileStamp(val name: String, val sizeBytes: Long, val modifiedMs: Long)

/**
 * Measures tracks of the chosen folder for the file in that folder.
 *
 * `object` is a single instance for the process. The `var`s are the calls into the phone, replaced by tests.
 */
internal object MusicFolderMeasuring {
    /** Reads name, size and time of one document, or null when its provider answers none. */
    var stampOf: (Context, Uri) -> FileStamp? = ::documentStamp

    /** Measures the file of one document; null when it cannot be decoded. */
    var measureFile: (Context, Uri, FileStamp, Boolean) -> DoubleArray? = ::nativeMeasure

    /** Measures an open descriptor natively: name, size, and whether the whole file is wanted. */
    var measureDescriptor: (Int, String, Long, Boolean) -> DoubleArray? = NativeBridge::nativeMeasureTrack

    /** Puts a level the folder refused into the private cache. */
    var keepPrivately: (Context, Uri, MusicFolderMeasuredLevel) -> Unit = ::storePrivately

    /** Levels sent to the folder that may still have to be kept privately, by track address. */
    private val unwritten: MutableMap<String, MusicFolderMeasuredLevel> = ConcurrentHashMap()

    /**
     * The chosen folder [uri] is a track of, or null for any other track and without a chosen folder.
     * A song of the shown virtual folder answers null: its level goes to the private cache only (D171).
     */
    fun folderOf(context: Context, uri: String): String? {
        if (OpenedSongsCache.isOpenedSong(uri)) {
            return null
        }
        /** The chosen folder's address. */
        val folder: String = LibraryRoot.heldRoot(context)?.toString() ?: return null
        // A document of a tree is named by the tree's address followed by "/document/".
        return folder.takeIf { uri.startsWith("$it/document/") }
    }

    /**
     * Waits for [folder]'s first and latest look to be answered and says where its levels belong.
     *
     * @param uri a track whose level, once known, ends the wait at once
     */
    suspend fun answerFor(context: Context, folder: String, uri: String? = null): MusicFolderPlace {
        MusicFolderProcessOwner.followRememberedFolder(context)
        // A look handed over just before this call is still queued for the owner's thread; it goes first.
        MusicFolderProcessOwner.afterQueued(context)
        return MusicFolderProcessOwner.of(context).known.await(folder, uri)
    }

    /**
     * Measures one track and holds its level for the folder's next write.
     *
     * Name, size and time are read before the file, so a file changed while it is read is measured again at the
     * next look and its new content never gets this level.
     *
     * @param full whether the whole file is measured; otherwise an estimate
     * @return the gain, or null when the file could not be measured
     */
    fun measure(context: Context, folder: String, uri: Uri, full: Boolean): Float? =
        when (val outcome: MeasureOutcome = measureOutcome(context, folder, uri, full)) {
            is MeasureOutcome.Measured -> outcome.level.gain
            MeasureOutcome.NoSound, MeasureOutcome.Failed -> null
        }

    /** What one measuring call of this folder found. */
    private sealed interface MeasureOutcome {
        /** The file measured to this level. */
        data class Measured(val level: MusicFolderMeasuredLevel) : MeasureOutcome

        /** The file opened and has no sound. */
        data object NoSound : MeasureOutcome

        /** Any other failure to measure the file. */
        data object Failed : MeasureOutcome
    }

    /** Measures one track and says whether it gave a level, has no sound, or failed. */
    private fun measureOutcome(context: Context, folder: String, uri: Uri, full: Boolean): MeasureOutcome {
        /** Size and time as they were before the file is read. */
        // A size and time that cannot be read, like a file that does not open, is not the file's failing.
        val stamp: FileStamp = LimitedProviderCalls.call(uri.toString()) { stampOf(context, uri) }
            ?: throw FileNotReached("$uri gave no size and time")
        /** Announcements that the track's card or drive was leaving, before the file is read. */
        val departures: Long = LeavingVolumes.departuresOf(uri.toString())
        takeMeasuringSeat(context)
        /** Gain, kind, peak and length, or the no-sound marker. */
        val reply: DoubleArray = measureFile(context, uri, stamp, full) ?: return MeasureOutcome.Failed
        // A file closed under the measuring may have been read only in part, so no level of it is kept.
        if (LeavingVolumes.departuresOf(uri.toString()) != departures) {
            return MeasureOutcome.Failed
        }
        if (reply.size == 1 && reply[0] == REPLY_NO_SOUND) {
            return MeasureOutcome.NoSound
        }
        /** Level for the folder. */
        val level = MusicFolderMeasuredLevel(
            trackUri = uri.toString(),
            sizeBytes = stamp.sizeBytes,
            modifiedMs = stamp.modifiedMs,
            durationSeconds = reply[REPLY_SECONDS],
            gain = reply[REPLY_GAIN].toFloat(),
            measuredPeak = reply[REPLY_PEAK].toFloat(),
            kind = reply[REPLY_KIND].toInt().toByte(),
            content = identityIn(reply),
        )
        unwritten[level.trackUri] = level
        /** The process's owner of the folder. */
        val owner: MusicFolderOwner = MusicFolderProcessOwner.of(context)
        owner.known.measured(
            level.trackUri,
            KnownTrack(level.gain, level.kind, level.measuredPeak, level.durationSeconds),
        )
        owner.recordMeasured(folder, level)
        return MeasureOutcome.Measured(level)
    }

    /** Keeps the levels of [uris] in the private cache, each once; runs on the caller's thread. */
    fun keepNotWritten(context: Context, uris: List<String>) {
        // `mapNotNull` keeps the tracks this process measured, taking each out of what waits.
        for (level in uris.mapNotNull(unwritten::get)) {
            /** Address of the track. */
            val uri: Uri = Uri.parse(level.trackUri)
            // A file that cannot be asked about, on a card that left, keeps waiting for its folder.
            /** Size and time of the file as it is now; null when its provider does not tell. */
            val now: FileStamp? = stampNow(context, uri)
            if (now != null) {
                unwritten.remove(level.trackUri, level)
                // A file changed since it was measured must not get the level of its old content.
                if (sameContent(now, level)) {
                    keepPrivately(context, uri, level)
                }
            }
        }
    }

    /**
     * The levels this process measured for tracks of [folder] that no write has confirmed, for writing now that
     * the folder is there again: its card may have left as the measuring ended. A level the file is [held] to
     * have, and one whose file changed since, is forgotten; one whose file cannot be asked about keeps waiting.
     */
    fun stillToWrite(context: Context, folder: String, held: Set<String>): List<MusicFolderMeasuredLevel> {
        written(held)
        return unwritten.values
            .filter { waiting -> waiting.trackUri.startsWith("$folder/document/") }
            .filter { level -> stillCounts(context, level) }
    }

    /** Forgets the levels of [uris], which stand in their folder's file. */
    fun written(uris: Collection<String>) {
        uris.forEach(unwritten::remove)
    }

    /**
     * Writes what waits for [folder] now, before anything of it is taken for unmeasured. Where the folder took no
     * write, the levels go to the private cache as well, so that the sweep finds them there.
     */
    fun settle(context: Context, folder: String) {
        /** Levels that still wait. */
        val levels: List<MusicFolderMeasuredLevel> = stillToWrite(context, folder, emptySet())
        if (levels.isEmpty()) {
            return
        }
        /** The process's owner of the folder. */
        val owner: MusicFolderOwner = MusicFolderProcessOwner.of(context)
        /** Whether the last write failed, so that the private cache is asked. */
        val private: Boolean = owner.known.placeOf(folder) == MusicFolderPlace.PRIVATE
        for (level in levels) {
            owner.known.measured(
                level.trackUri,
                KnownTrack(level.gain, level.kind, level.measuredPeak, level.durationSeconds),
            )
            owner.recordMeasured(folder, level)
            if (private) {
                keepPrivately(context, Uri.parse(level.trackUri), level)
            }
        }
        owner.flush()
    }

    /** Whether [level] still stands for its file, forgetting it when the file changed. */
    private fun stillCounts(context: Context, level: MusicFolderMeasuredLevel): Boolean {
        /** Size and time now. */
        val now: FileStamp = stampNow(context, Uri.parse(level.trackUri)) ?: return false
        if (sameContent(now, level)) {
            return true
        }
        unwritten.remove(level.trackUri, level)
        return false
    }

    /** Whether the file with [now] is the one [level] was measured from, by size and time. */
    private fun sameContent(now: FileStamp, level: MusicFolderMeasuredLevel): Boolean =
        now.sizeBytes == level.sizeBytes && now.modifiedMs == level.modifiedMs

    /** Size and time of the file at [uri] now, or null when its provider does not tell in time. */
    internal fun stampNow(context: Context, uri: Uri): FileStamp? =
        try {
            LimitedProviderCalls.call(uri.toString()) { stampOf(context, uri) }
        } catch (unreached: FileNotReached) {
            Log.w(MEASURING_LOG_TAG, "a measured level waits: its file was not reached", unreached)
            null
        }

    /** Puts the calls into the phone back, after a test replaced them. */
    fun resetForTests() {
        stampOf = ::documentStamp
        measureFile = ::nativeMeasure
        measureDescriptor = NativeBridge::nativeMeasureTrack
        keepPrivately = ::storePrivately
        unwritten.clear()
    }

    /**
     * The gain of [uri] that stands in memory: the one of the shared table ([table]), else the one the music folder's
     * file holds, for a library with more tracks than the table takes. Waits for nothing, so a start can ask it.
     */
    fun gainInMemory(
        context: Context,
        uri: String,
        table: (String) -> Float? = TruePeakGain::tableGain,
    ): Float? = table(uri) ?: MusicFolderProcessOwner.of(context).known.trackOf(uri)?.gain

    /**
     * The gain a track that starts playing gets: what the folder's file holds, a new measurement for the folder, or
     * what [privately] answers where the private cache is the place.
     */
    suspend fun gainForPlayback(context: Context, uri: String, privately: suspend (String) -> Float?): Float? {
        /** Folder the track belongs to; without one everything stays as it was. */
        val folder: String = withContext(Dispatchers.IO) { folderOf(context, uri) } ?: return privately(uri)
        /** Where the folder's levels belong. */
        val place: MusicFolderPlace = answerFor(context, folder, uri)
        /** Gain the file already holds, which needs no music file. */
        val held: Float? = MusicFolderProcessOwner.of(context).known.trackOf(uri)?.gain
        return when {
            held != null -> held
            place == MusicFolderPlace.FILE -> withContext(Dispatchers.IO) {
                /** The estimate, or null when the file was not reached or could not be measured. */
                val estimate: Float? = try {
                    measure(context, folder, Uri.parse(uri), full = false)
                } catch (unreached: FileNotReached) {
                    Log.w(MEASURING_LOG_TAG, "a track to be played was not reached to measure it", unreached)
                    null
                }
                // A played track's measuring ends here, unless the service runs, whose end writes too.
                if (AnalysisControl.activeTotal.value == 0) {
                    MusicFolderProcessOwner.of(context).flush()
                }
                estimate
            }
            place == MusicFolderPlace.PRIVATE -> privately(uri)
            else -> null
        }
    }

    /**
     * Measures [uri] for the measuring service and the background check, or answers null where the private cache's
     * way applies.
     */
    suspend fun sweepOne(context: Context, uri: Uri, dispatcher: CoroutineDispatcher): SweepOutcome? {
        /** Folder the track belongs to. */
        val folder: String = withContext(Dispatchers.IO) { folderOf(context, uri.toString()) } ?: return null
        return when (answerFor(context, folder)) {
            MusicFolderPlace.FILE -> withContext(dispatcher) {
                when (measureOutcome(context, folder, uri, full = true)) {
                    is MeasureOutcome.Measured -> SweepOutcome.MEASURED
                    MeasureOutcome.NoSound -> SweepOutcome.NO_SOUND
                    MeasureOutcome.Failed -> SweepOutcome.FAILED
                }
            }
            MusicFolderPlace.GONE -> SweepOutcome.SKIPPED
            MusicFolderPlace.PRIVATE, MusicFolderPlace.ASKING -> null
        }
    }
}

/**
 * The stamp in the row [cursor] stands on, or null when the row gives no name.
 * The columns are found by name, since a provider may answer its own columns in its own order.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function stampOfRow(row: Record<string, unknown>): FileStamp | null
 * ```
 */
private fun stampOfRow(cursor: Cursor): FileStamp? {
    // What:     `getColumnIndex` finds a column by its name, or answers -1 when the row has none; `?: return null`
    //           leaves when the text that follows it is `null`.
    // Why:      Without its name a file's format cannot be told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = row["_display_name"] ?? null; if (name === null) return null;
    // ```
    /** Where the name stands in the row. */
    val nameColumn: Int = cursor.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
    /** The file's name. */
    val name: String = (if (nameColumn < 0) null else cursor.getString(nameColumn)) ?: return null
    return FileStamp(
        name = name,
        sizeBytes = numberInRow(cursor, DocumentsContract.Document.COLUMN_SIZE),
        modifiedMs = numberInRow(cursor, DocumentsContract.Document.COLUMN_LAST_MODIFIED),
    )
}

/** The number in [column] of the row, zero when the row leaves the column out or gives null, as a listing does. */
private fun numberInRow(cursor: Cursor, column: String): Long {
    // What:     `Long` is a 64-bit whole number (`Int` would hold no size above 2 GB); `||` stops at the first true.
    // Why:      Asking for a column that is not there throws.
    /** Where the column stands in the row. */
    val index: Int = cursor.getColumnIndex(column)
    return if (index < 0 || cursor.isNull(index)) 0L else cursor.getLong(index)
}

/** Asks the provider for one document's name, size and time. */
private fun documentStamp(context: Context, uri: Uri): FileStamp? =
    try {
        context.contentResolver.query(
            uri,
            arrayOf(
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_SIZE,
                DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            ),
            null,
            null,
            null,
        )?.use { cursor ->
            if (cursor.moveToFirst()) stampOfRow(cursor) else null
        }
    } catch (expectedFailure: RuntimeException) {
        Log.w(MEASURING_LOG_TAG, "a track's size and time could not be read", expectedFailure)
        null
    }

/** Opens the document and measures it natively. */
private fun nativeMeasure(context: Context, uri: Uri, stamp: FileStamp, full: Boolean): DoubleArray? =
    try {
        /** The file, opened within the limit of any opening. */
        val opened: ParcelFileDescriptor = LimitedProviderCalls.call(
            uri = uri.toString(),
            discard = { late: ParcelFileDescriptor? -> late?.close() },
        ) { context.contentResolver.openFileDescriptor(uri, "r") }
            ?: throw FileNotReached("$uri was not handed out")
        opened.use { descriptor: ParcelFileDescriptor ->
            MusicFolderMeasuring.measureDescriptor(descriptor.fd, stamp.name, stamp.sizeBytes, full)
        }
    } catch (unreached: FileNotReached) {
        throw unreached
    } catch (expectedFailure: Exception) {
        Log.w(MEASURING_LOG_TAG, "a track could not be measured", expectedFailure)
        null
    }

/** The content identity a measuring reply carries, or null when it carries none. */
private fun identityIn(reply: DoubleArray): ContentIdentity? {
    if (reply.size < REPLY_IDENTITY + IDENTITY_PARTS || reply[REPLY_IDENTITY].isNaN()) {
        return null
    }
    /** The two halves, each made of two parts. */
    val high: Long = (reply[REPLY_IDENTITY].toLong() shl IDENTITY_PART_BITS) or reply[REPLY_IDENTITY + 1].toLong()
    /** Lower half. */
    val low: Long = (reply[REPLY_IDENTITY + 2].toLong() shl IDENTITY_PART_BITS) or reply[REPLY_IDENTITY + 3].toLong()
    return ContentIdentity(high, low)
}

/** Stores the level in the private cache under the content identity its measuring read; no file is opened. */
private fun storePrivately(context: Context, uri: Uri, level: MusicFolderMeasuredLevel) {
    /** Name of the file's content, without which the private cache cannot hold the level. */
    val content: ContentIdentity = level.content ?: run {
        Log.w(MEASURING_LOG_TAG, "a measured file has no content identity; it is measured again")
        return
    }
    try {
        // `runBlocking` waits for the suspend call; this runs on a thread of its own.
        /** Name, size and time as the private cache knows the file. */
        val meta: TrackFingerprint.CacheMeta = runBlocking { TrackFingerprint.metaOf(context, uri) } ?: return
        PrivateCacheCalls.store(context, content, meta, level)
    } catch (expectedFailure: Exception) {
        Log.w(MEASURING_LOG_TAG, "a level could not be kept privately; it is measured again", expectedFailure)
    }
}
