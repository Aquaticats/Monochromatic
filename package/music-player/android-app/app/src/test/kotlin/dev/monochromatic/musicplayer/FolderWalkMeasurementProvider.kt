// Imitated storage provider and invented folder trees for measuring the folder walk with several askers.

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import java.io.File
import java.util.Collections
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock

/** Authority of the invented measurement provider. */
internal const val MEASURE_AUTHORITY: String = "invented.walk.measure.provider"

/** One way the invented provider serves a call. */
internal enum class ProviderService {
    /** Several calls run at once, each waiting its own answer time. */
    CONCURRENT,

    /** One call runs at a time, as one slow card may serve them. */
    ONE_AT_A_TIME,
}

/** One invented folder tree's shape and size. */
internal data class InventedTree(val folders: Int, val deep: Boolean)

/** Builds the answers of one invented tree: each folder holds one song, folders may hold children. */
internal fun answersOf(tree: InventedTree): Map<String, List<Map<String, Any?>>> {
    /** Folder ids by number, root first. */
    val ids: List<String> = (0 until tree.folders).map { number -> if (number == 0) ROOT_ID else "$ROOT_ID/f$number" }
    /** Children of each folder, by folder number. */
    val children: Array<MutableList<Int>> = Array(tree.folders) { mutableListOf() }
    if (!tree.deep) {
        for (number in 1 until tree.folders) {
            children[0].add(number)
        }
    } else {
        /** Most children one folder gets in the deep tree. */
        val branch: Int = if (tree.folders <= 400) 7 else 10
        /** Folder whose children are being placed. */
        var parent: Int = 0
        /** Next folder number to place. */
        var next: Int = 1
        while (next < tree.folders) {
            while (children[parent].size < branch && next < tree.folders) {
                children[parent].add(next)
                next += 1
            }
            parent += 1
        }
    }
    /** Answers by folder id. */
    val answers = HashMap<String, List<Map<String, Any?>>>(tree.folders)
    for (number in 0 until tree.folders) {
        /** Rows of this folder: its song, then its subfolders in number order. */
        val rows: MutableList<Map<String, Any?>> = mutableListOf()
        /** Name of this folder's song. */
        val songName: String = if (number == 0) "root.flac" else "song $number.flac"
        rows.add(row(id = "${ids[number]}/$songName", name = songName, mime = "audio/flac"))
        for (child in children[number]) {
            /** Name of the child folder. */
            val childName: String = "f$child"
            rows.add(row(id = ids[child], name = childName, mime = Document.MIME_TYPE_DIR))
        }
        answers[ids[number]] = rows
    }
    return answers
}

/** Root document id of every invented tree. */
internal const val ROOT_ID: String = "primary:Music"

/** One row of the invented document provider. */
private fun row(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
    Document.COLUMN_DOCUMENT_ID to id,
    Document.COLUMN_DISPLAY_NAME to name,
    Document.COLUMN_MIME_TYPE to mime,
    Document.COLUMN_SIZE to 1_000L,
    Document.COLUMN_LAST_MODIFIED to 1_700_000_000_000L,
)

/** Provider whose folder queries and song opens take [delayMs], served concurrently or one at a time. */
internal class MeasurementWalkProvider : ContentProvider() {
    /** Answers by folder id. */
    var answers: Map<String, List<Map<String, Any?>>> = emptyMap()

    /** How long each folder query and each song open takes. */
    var delayMs: Long = 1L

    /** Whether one call runs at a time. */
    var service: ProviderService = ProviderService.CONCURRENT

    /** Song file every open returns. */
    lateinit var songFile: File

    /** Provider context, kept for the song read begun during a walk. */
    private var contextRef: Context? = null

    /** Lock that makes one call run at a time when [service] is [ProviderService.ONE_AT_A_TIME]. */
    private val gate: ReentrantLock = ReentrantLock(true)

    /** Folder queries asked since [resetForWalk]. */
    private val asked: AtomicInteger = AtomicInteger(0)

    /** Query counts at which a song read is begun during the current walk. */
    private var songReadAt: Set<Int> = emptySet()

    /** Query counts whose song read already started. */
    private val startedReads: MutableSet<Int> = ConcurrentHashMap.newKeySet()

    /** Latencies of song reads begun during the current walk, in milliseconds. */
    val songWaitsMs: MutableList<Long> = Collections.synchronizedList(mutableListOf<Long>())

    /** Threads of the song reads begun during the current walk. */
    private val readers: MutableList<Thread> = Collections.synchronizedList(mutableListOf<Thread>())

    override fun onCreate(): Boolean {
        contextRef = getContext()
        return true
    }

    /** Clears the counters and names the query counts that start a song read in this walk. */
    fun resetForWalk(songReadsAt: Set<Int>) {
        asked.set(0)
        startedReads.clear()
        songWaitsMs.clear()
        readers.clear()
        songReadAt = songReadsAt
    }

    /** Waits until every song read begun in this walk has answered. */
    fun joinSongReads() {
        /** Reader threads copied safely from the list. */
        val snapshot: List<Thread> = synchronized(readers) { readers.toList() }
        for (reader in snapshot) {
            reader.join(20_000L)
        }
    }

    /** Begins a song read at [count] when this walk triggers one there. */
    private fun maybeReadSong(count: Int) {
        if (count !in songReadAt || !startedReads.add(count)) {
            return
        }
        /** Context whose resolver reaches this provider. */
        val context: Context = contextRef ?: return
        /** Song address opened by the reader. */
        val uri: Uri = DocumentsContract.buildDocumentUri(MEASURE_AUTHORITY, "$ROOT_ID/root.flac")
        /** Thread performing one song open. */
        val reader = Thread({
            /** When the read was asked for. */
            val started: Long = System.nanoTime()
            try {
                context.contentResolver.openFileDescriptor(uri, "r")?.close()
            } catch (failure: Exception) {
                // A failed read still records how long it waited.
            }
            /** How long the read took, including its wait for the drive. */
            val waitedMs: Long = (System.nanoTime() - started) / 1_000_000L
            songWaitsMs.add(waitedMs)
        }, "measure-song-read-$count")
        readers.add(reader)
        reader.start()
    }

    /** Waits the provider's answer time, holding the one-at-a-time gate when needed. */
    private fun serve(count: Int) {
        if (service == ProviderService.ONE_AT_A_TIME) {
            gate.withLock {
                maybeReadSong(count)
                Thread.sleep(delayMs)
            }
        } else {
            maybeReadSong(count)
            Thread.sleep(delayMs)
        }
    }

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        /** Folder whose children are asked. */
        val folderId: String = DocumentsContract.getDocumentId(uri)
        /** Ordinal of this folder query in the walk. */
        val count: Int = asked.incrementAndGet()
        serve(count)
        /** Columns the provider must place in each row. */
        val columns: List<String> = projection?.toList().orEmpty()
        /** Cursor over this folder's rows. */
        val cursor = MatrixCursor(columns.toTypedArray())
        for (row in answers[folderId].orEmpty()) {
            cursor.addRow(columns.map { column -> row[column] }.toTypedArray())
        }
        return cursor
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        serve(Int.MAX_VALUE)
        return ParcelFileDescriptor.open(songFile, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}
