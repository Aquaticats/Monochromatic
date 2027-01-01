// A stand-in documents provider for the tests of songs opened from outside. It answers document, tree and
// children addresses of a fixed tree the way Android's storage provider answered them in the emulator trial
// (document ids spell the path, `findDocumentPath` gives the ids from the tree's root down). It is a
// stand-in: it enforces only what these tests ask.
// What:     `package` names the folder of code this file belongs to.
// Why:      The tests use the provider without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `ContentProvider` is the base class of an app that serves data to others.
// Why:      The stand-in is one.
//
// In TS you'd write (pseudocode):
// ```ts
// // an HTTP server that answers content: addresses
// ```
import android.content.ContentProvider

// What:     A record of column values.
// Why:      The base class asks for methods that take it.
//
// In TS you'd write (pseudocode):
// ```ts
// Record<string, unknown>
// ```
import android.content.ContentValues

// What:     A table of rows a query returns.
// Why:      Query answers with one.
//
// In TS you'd write (pseudocode):
// ```ts
// type Cursor = unknown[][];
// ```
import android.database.Cursor

// What:     A cursor built from arrays in memory.
// Why:      The answers are made of it.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows: unknown[][] = [];
// ```
import android.database.MatrixCursor

// What:     A parsed address.
// Why:      Queries arrive as addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// URL
// ```
import android.net.Uri

// What:     A keyed record passed between processes.
// Why:      `findDocumentPath` travels in one.
//
// In TS you'd write (pseudocode):
// ```ts
// Map<string, unknown>
// ```
import android.os.Bundle

// What:     Column names and address parsing of document providers.
// Why:      The stand-in answers in their terms.
//
// In TS you'd write (pseudocode):
// ```ts
// const COLUMNS = { id: "document_id" };
// ```
import android.provider.DocumentsContract

// What:     The column that holds a file's name.
// Why:      Names are asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// const DISPLAY_NAME = "_display_name";
// ```
import android.provider.OpenableColumns
// What:     `CountDownLatch` is a gate one thread opens and another waits on.
// Why:      the virtual-folder case holds a later song's provider question until the first song plays.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a Promise resolved elsewhere.
// ```
import java.util.concurrent.CountDownLatch
// What:     `TimeUnit` gives the unit of a bounded wait.
// Why:      a held question gives up after five seconds so a failed case ends.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: milliseconds.
// ```
import java.util.concurrent.TimeUnit

/**
 * What:     Serves a tree of documents. `files` maps each document id to its type; folders are the ids other ids start with. `var` fields are set by the test.
 * Why:      Each test gives it the songs it needs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class HandedSongsProvider { files: Map<string, string>; tellsPaths = true; }
 * ```
 */
class HandedSongsProvider : ContentProvider() {
    /** Type by document id of every file. */
    val files: MutableMap<String, String> = LinkedHashMap()

    /** Whether `findDocumentPath` answers, as Android's storage provider does, or is not supported. */
    var tellsPaths: Boolean = true

    /** How many times a folder's children were listed. */
    var listed: Int = 0

    /** How many questions of any kind the provider was asked. */
    var questions: Int = 0

    /** How long a type question stays unanswered; 0 answers at once. */
    var silentMs: Long = 0L

    /** Document id whose question is held, or null when no question is held. */
    var heldId: String? = null

    /** Counted down when a held question arrives. */
    var arrived: CountDownLatch? = null

    /** The held question waits until this gate opens, or five seconds pass. */
    var released: CountDownLatch? = null

    // What:     `var queryFailure: Exception? = null` is a failure the provider throws at every question while set.
    // Why:      A case that needs one folder read to fail while an earlier one stands sets it for that read alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let queryFailure: Error | null = null;
    // ```
    /** Exception every query throws while set, or null when questions are answered. */
    var queryFailure: Exception? = null

    /** Nothing to set up. */
    override fun onCreate(): Boolean = true

    /** Answers children, tree documents and documents. A document outside the asked tree is refused. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        questions += 1
        // What:     `queryFailure?.let { failure -> throw failure }` throws the set failure, or goes on when none is set.
        // Why:      A folder read whose walk asks a failing provider comes back incomplete and installs nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (queryFailure !== null) throw queryFailure;
        // ```
        queryFailure?.let { failure -> throw failure }
        val columns: Array<String> = projection?.map { column -> column }?.toTypedArray()
            ?: arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
        val rows = MatrixCursor(columns)
        val segments: List<String> = uri.pathSegments
        val id: String = segments[segments.indexOf("document") + 1]
        /** The id whose question is held now. */
        val hold: String? = heldId
        if (hold != null && id == hold) {
            arrived?.countDown()
            released?.await(5, TimeUnit.SECONDS)
        }
        if (segments.first() == "tree" && id != segments[1] && !id.startsWith(segments[1] + "/")) {
            throw SecurityException("Document $id is not a descendant of ${segments[1]}")
        }
        if (segments.last() == "children") {
            listed += 1
            childrenOf(id).forEach { child -> addRow(rows, columns, child) }
        } else if (id in files || childrenOf(id).isNotEmpty()) {
            addRow(rows, columns, id)
        }
        return rows
    }

    /** The files and folders directly in a folder. */
    private fun childrenOf(folder: String): List<String> = files.keys
        .filter { id -> id.startsWith("$folder/") }
        .map { id -> "$folder/" + id.removePrefix("$folder/").substringBefore('/') }
        .distinct()

    /** One row of the columns asked for. */
    private fun addRow(rows: MatrixCursor, columns: Array<String>, id: String) {
        val values: List<Any?> = columns.map { column ->
            when (column) {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID -> id
                DocumentsContract.Document.COLUMN_MIME_TYPE -> files[id] ?: DocumentsContract.Document.MIME_TYPE_DIR
                OpenableColumns.DISPLAY_NAME -> id.substringAfterLast('/')
                OpenableColumns.SIZE -> 12L
                DocumentsContract.Document.COLUMN_LAST_MODIFIED -> 1_700_000_000_000L
                else -> null
            }
        }
        rows.addRow(values)
    }

    /** The type of the document an address names. */
    override fun getType(uri: Uri): String? {
        Thread.sleep(silentMs)
        return files[uri.pathSegments.last()]
    }

    /** Answers `findDocumentPath`, or says it cannot. The method and key names are Android's own. */
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle? {
        if (method != "android:findDocumentPath" || !tellsPaths) {
            throw UnsupportedOperationException("findDocumentPath not supported.")
        }
        val address: Uri = checkNotNull(extras?.getParcelable("uri", Uri::class.java))
        val rootId: String = address.pathSegments[1]
        val id: String = address.pathSegments.last()
        val below: List<String> = id.removePrefix(rootId).split('/').filter { part -> part.isNotEmpty() }
        val path: List<String> = below.runningFold(rootId) { parent, part -> "$parent/$part" }
        return Bundle().apply { putParcelable("result", DocumentsContract.Path(null, path)) }
    }

    /** The stand-in takes no new rows. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** The stand-in deletes nothing. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** The stand-in changes nothing. */
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}
