// Host tests of Android's music-folder cache operations against a document provider made for the test.

// What:     `package dev.monochromatic.musicplayer` places these tests beside the cache code they exercise.
// Why:      the tests reach internal result codes, resolver helpers and app-file classes directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.Application` provides the Robolectric application context.
// Why:      the cache needs a context for its resolver and private files directory.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application

// What:     `import android.content.ContentProvider` is the base of the test document provider.
// Why:      the cache calls a real registered provider through the framework's resolver path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContentProvider } from "android/content";
// ```
import android.content.ContentProvider

// What:     `import android.content.ContentValues` fulfils the unused provider insert signature.
// Why:      ContentProvider declares insert and update even though this provider supports neither.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ContentValues } from "android/content";
// ```
import android.content.ContentValues

// What:     `import android.database.Cursor` is the query answer returned to the cache.
// Why:      the provider returns MatrixCursor rows with the requested projection columns.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Cursor } from "android/database";
// ```
import android.database.Cursor

// What:     `import android.database.MatrixCursor` builds in-memory query result rows.
// Why:      the test provider answers child and document queries without a database.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MatrixCursor } from "android/database";
// ```
import android.database.MatrixCursor

// What:     `import android.net.Uri` names the tree and document URIs the cache uses.
// Why:      tests build tree URIs and inspect documents through the same URI form as production.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.os.Bundle` carries the document provider call arguments and results.
// Why:      DocumentsContract create, rename and delete calls exchange their values in bundles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Bundle } from "android/os";
// ```
import android.os.Bundle

// What:     `import android.os.ParcelFileDescriptor` wraps the provider's open backing file.
// Why:      the cache detaches a descriptor and the tests close adopted descriptors after each call.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ParcelFileDescriptor } from "android/os";
// ```
import android.os.ParcelFileDescriptor

// What:     `import android.provider.DocumentsContract` names the provider methods and columns tested.
// Why:      the cache calls and the provider answers use these exact contract names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.system.ErrnoException` creates errno failures for classification tests.
// Why:      missing-folder and full-card mapping is driven by Linux error numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ErrnoException } from "android/system";
// ```
import android.system.ErrnoException

// What:     `import androidx.test.core.app.ApplicationProvider` supplies the Robolectric application.
// Why:      its filesDir gives the tests a disposable app-private folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import ...EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` registers the provider under the storage authority.
// Why:      base resolution compares only grants of this authority as paths.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import java.io.File` creates backing files and private app files.
// Why:      each fake document and app note is backed by a disposable file under the test folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "java/io";
// ```
import java.io.File

// What:     `import java.io.FileNotFoundException` creates missing-root provider failures.
// Why:      Android's audits show this exception for missing roots and refused document calls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileNotFoundException } from "java/io";
// ```
import java.io.FileNotFoundException

// What:     `import java.io.IOException` creates ordinary I/O provider failures.
// Why:      classification tests must prove generic I/O maps to the unexpected-I/O code.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException

// What:     `import java.io.SyncFailedException` creates the full-card failure Android returns on fsync.
// Why:      the full-card classification must recognize this exact exception class.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SyncFailedException } from "java/io";
// ```
import java.io.SyncFailedException

// What:     `import java.util.Random` is the draw source a deterministic test double extends.
// Why:      writer-number tests need exact sequences containing zero and the previous number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Random } from "java/util";
// ```
import java.util.Random

// What:     `import java.util.concurrent.CountDownLatch` coordinates the hanging-provider test.
// Why:      the test releases the provider from another thread and observes the caller still waits.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch } from "java/util/concurrent";
// ```
import java.util.concurrent.CountDownLatch

// What:     `import java.util.concurrent.TimeUnit` names the unit for latch waits.
// Why:      latch waits carry a deadline so a broken test cannot hang.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TimeUnit } from "java/util/concurrent";
// ```
import java.util.concurrent.TimeUnit

// What:     `import org.junit.After` runs cleanup after each test.
// Why:      backing files and app-private files must not leak between tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { afterEach } from "vitest";
// ```
import org.junit.After

// What:     `import org.junit.Assert.assertEquals` checks exact answers and result codes.
// Why:      each guard test asserts the exact error code or chosen document id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` checks conditions with a diagnostic message.
// Why:      descriptor and log assertions need a message explaining a failure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` registers a fresh provider before each test.
// Why:      each test starts from the same three-folder document tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from "vitest";
// ```
import org.junit.Before

// What:     `import org.junit.Test` declares one test method.
// Why:      JUnit runs and reports each guard and behavior test separately.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric test runner.
// Why:      Android framework classes and Shadows run on the host JVM through Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to selecting the jsdom test environment
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.Robolectric` registers the test content provider.
// Why:      setupContentProvider installs the provider under the storage authority.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setupContentProvider } from "robolectric";
// ```
import org.robolectric.Robolectric

// What:     `import org.robolectric.RobolectricTestRunner` runs these tests with Android framework shadows.
// Why:      ContentResolver, DocumentsContract and ParcelFileDescriptor need the framework runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to a jsdom environment annotation
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.shadows.ShadowLog` reads captured Android log lines.
// Why:      the log privacy test checks caught exception classes and absent provider words.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ShadowLog } from "robolectric/shadows";
// ```
import org.robolectric.shadows.ShadowLog

/** JUnit timeout for one host test in milliseconds. */
private const val TEST_TIMEOUT_MILLIS: Long = 60_000L

/** Wait bound for a latch released by the hanging-provider test in seconds. */
private const val LATCH_WAIT_SECONDS: Long = 5L

/** Wait bound for a provider call inside the test provider in seconds. */
private const val PROVIDER_WAIT_SECONDS: Long = 10L

/** Join bound after releasing the hanging provider in milliseconds. */
private const val THREAD_JOIN_MILLIS: Long = 5_000L

/** Linux errno for no space left on device as a test input. */
private const val TEST_ERRNO_NO_SPACE: Int = 28

/** Linux errno for disk quota exceeded as a test input. */
private const val TEST_ERRNO_QUOTA_EXCEEDED: Int = 122

/** Linux errno for no such file or directory as a test input. */
private const val TEST_ERRNO_NO_SUCH_FILE: Int = 2

/** Linux errno for a path that is not a directory as a test input. */
private const val TEST_ERRNO_NOT_DIRECTORY: Int = 20

/** First deterministic writer number used by app-file tests. */
private const val FIRST_WRITER_NUMBER: Long = 7L

/** Second deterministic writer number used by app-file tests. */
private const val SECOND_WRITER_NUMBER: Long = 8L

/** A valid stored writer number whose text has one extra hex character. */
private const val TOO_LONG_WRITER_NUMBER_TEXT: String = "00000000000000007"

/** A sixteen-character stored writer number that is not hex. */
private const val NON_HEX_WRITER_NUMBER_TEXT: String = "zzzzzzzzzzzzzzzz"

/** A valid sixteen-character stored writer number equal to zero. */
private const val ZERO_WRITER_NUMBER_TEXT: String = "0000000000000000"

/** One document the test provider holds. */
internal class FakeDocument(
    /** Document id. */
    var id: String,
    /** Parent folder id. */
    var parentId: String,
    /** Display name. */
    var name: String,
    /** MIME type. */
    var mime: String,
    /** Document flags. */
    var flags: Long,
    /** Backing file. */
    val file: File,
)

/** Document provider whose answers fail, hang, change names or refuse on request. */
internal class MusicFolderTestProvider : ContentProvider() {
    /** Documents by id. */
    val documents: MutableMap<String, FakeDocument> = mutableMapOf()
    /** Directory holding backing files. */
    lateinit var baseDir: File
    /** Exception the next query throws, once. */
    var queryFailure: Exception? = null
    /** One-based query call number that throws [queryFailure], or null. */
    var failQueryAtCall: Int? = null
    /** One-based query call number that returns a null cursor, or null. */
    var queryReturnNullAtCall: Int? = null
    /** One-based query call number that returns an empty cursor, or null. */
    var queryEmptyAtCall: Int? = null
    /** Columns returned regardless of projection, or null to honour the projection. */
    var returnedColumns: List<String>? = null
    /** Whether size and last-modified columns are answered as null. */
    var nullSizesAndTimes: Boolean = false
    /** Whether display-name columns are answered as null. */
    var nullDisplayName: Boolean = false
    /** Number of query calls received so far. */
    var queryCallCount: Int = 0
    /** Number of child-folder queries received so far, which are the lookups by file or folder name. */
    var childQueryCallCount: Int = 0
    /** Whether creation is refused regardless of flags. */
    var refuseCreate: Boolean = false
    /** Name the next created document is given instead of the asked name. */
    var renamedOnCreate: String? = null
    /** If set, every query waits until this latch is released. */
    var hangLatch: CountDownLatch? = null
    /** Signalled when a query starts. */
    var entered: CountDownLatch? = null
    /** Exception the next create throws, once. */
    var createFailure: Exception? = null
    /** Whether the next created document is omitted from [documents]. */
    var hideCreatedDocument: Boolean = false
    /** Whether the next create answers a bundle without a URI. */
    var createEmptyUri: Boolean = false
    /** Exception the next rename throws, once. */
    var renameFailure: Exception? = null
    /** Name the next renamed document is given instead of the asked name. */
    var renamedOnRename: String? = null
    /** Whether the next renamed document is omitted from [documents]. */
    var hideRenamedDocument: Boolean = false
    /** Exception the next delete throws, once. */
    var deleteFailure: Exception? = null

    // What:     `var deleteFailsAfterRemoving: Exception?` makes the next delete remove the document, answer false,
    //           and leave its failure for the next query to throw.
    // Why:      A provider that deletes a file and then fails the existence question is the one trash error that
    //           still changed the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let deleteFailsAfterRemoving: Error | null = null;
    // ```
    /** Failure the next delete stores for the query after it, after removing the document and answering false. */
    var deleteFailsAfterRemoving: Exception? = null
    /** Exception the next open throws, once. */
    var openFailure: Exception? = null
    /** Whether the next open answers a null descriptor. */
    var openReturnsNull: Boolean = false

    override fun onCreate(): Boolean = true

    /**
     * Document id the URI addresses, reading the segment after `document`.
     *
     * What:
     * `documentIdOf` extracts the id from a tree or document URI's path segments.
     * Why:
     * every provider method receives only the URI and must find the fake document it names.
     */
    private fun documentIdOf(uri: Uri): String {
        /** Path segments of the URI. */
        val segments: List<String> = uri.pathSegments
        /** Index of the `document` segment, or -1 when absent. */
        val index: Int = segments.indexOf("document")
        return if (index >= 0) segments[index + 1] else segments.lastOrNull() ?: ""
    }

    /**
     * Whether the URI asks for a folder's children.
     *
     * What:
     * `isChildren` tests whether the last path segment is `children`.
     * Why:
     * one query method answers both document rows and child listings from that shape.
     */
    private fun isChildren(uri: Uri): Boolean = uri.pathSegments.lastOrNull() == "children"

    /**
     * Rows for one document in the asked projection.
     *
     * What:
     * `addRow` maps requested column names to one fake document's values.
     * Why:
     * the cache uses MatrixCursor and reads columns by name from exactly these values.
     */
    private fun addRow(cursor: MatrixCursor, columns: List<String>, doc: FakeDocument) {
        /** Values for the requested columns in order. */
        val values: List<Any?> = columns.map { column ->
            when (column) {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID -> doc.id
                DocumentsContract.Document.COLUMN_DISPLAY_NAME ->
                    if (nullDisplayName) null else doc.name
                DocumentsContract.Document.COLUMN_MIME_TYPE -> doc.mime
                DocumentsContract.Document.COLUMN_FLAGS -> doc.flags
                DocumentsContract.Document.COLUMN_SIZE ->
                    if (nullSizesAndTimes) null else doc.file.length()
                DocumentsContract.Document.COLUMN_LAST_MODIFIED ->
                    if (nullSizesAndTimes) null else doc.file.lastModified()
                else -> null
            }
        }
        cursor.addRow(values.toTypedArray())
    }

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queryCallCount += 1
        /** One-based number of this query call. */
        val callNumber: Int = queryCallCount
        entered?.countDown()
        hangLatch?.await(PROVIDER_WAIT_SECONDS, TimeUnit.SECONDS)
        if (failQueryAtCall != null) {
            if (failQueryAtCall == callNumber) {
                /** Failure saved for the selected query call. */
                val failure: Exception = queryFailure ?: IOException("injected query failure")
                failQueryAtCall = null
                queryFailure = null
                throw failure
            }
        } else {
            queryFailure?.let { failure ->
                queryFailure = null
                throw failure
            }
        }
        if (queryReturnNullAtCall == callNumber) {
            queryReturnNullAtCall = null
            return null
        }
        /** Columns returned in the cursor. */
        val columns: List<String> = returnedColumns ?: projection?.toList() ?: listOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        /** Document id the URI addresses. */
        val id: String = documentIdOf(uri)
        /** Document row for this query, or null when absent. */
        val doc: FakeDocument = documents[id] ?: return null
        /** Cursor holding zero rows or one row or the folder's children. */
        val cursor = MatrixCursor(columns.toTypedArray())
        if (queryEmptyAtCall == callNumber) {
            queryEmptyAtCall = null
            return cursor
        }
        if (isChildren(uri)) {
            childQueryCallCount += 1
            for (child in documents.values.filter { it.parentId == id }) {
                addRow(cursor, columns, child)
            }
        } else {
            addRow(cursor, columns, doc)
        }
        return cursor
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

    /** Answers create, rename, delete, child, and path document calls from [DocumentsContract]. */
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle? {
        return when (method) {
            "android:createDocument" -> createDocumentCall(extras)
            "android:renameDocument" -> renameDocumentCall(extras)
            "android:deleteDocument" -> deleteDocumentCall(extras)
            "android:isChildDocument" -> isChildDocumentCall(extras)
            "android:findDocumentPath" -> findDocumentPathCall(extras)
            else -> null
        }
    }

    /**
     * Creates a document under the parent the extras bundle names.
     *
     * What:
     * `createDocumentCall` applies failure, refusal, rename and hide flags to one creation.
     * Why:
     * tests need each provider misbehavior without a second provider class.
     */
    private fun createDocumentCall(extras: Bundle?): Bundle {
        createFailure?.let { failure ->
            createFailure = null
            throw failure
        }
        /** Parent document URI carried in the call extras. */
        val uri: Uri = extras?.getParcelable("uri", Uri::class.java)
            ?: throw FileNotFoundException("No root for test")
        /** Parent document id. */
        val parentId: String = documentIdOf(uri)
        /** Parent document the new child is created under. */
        val parent: FakeDocument = documents[parentId]
            ?: throw FileNotFoundException("No root for test")
        /** Display name the caller asked for. */
        val asked: String =
            extras?.getString(DocumentsContract.Document.COLUMN_DISPLAY_NAME) ?: ""
        /** MIME type the caller asked for. */
        val mime: String =
            extras?.getString(DocumentsContract.Document.COLUMN_MIME_TYPE)
                ?: "application/octet-stream"
        if (refuseCreate || (parent.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            throw UnsupportedOperationException("provider refuses to create files")
        }
        /** Name the provider actually gives the created document. */
        val actual: String = renamedOnCreate ?: asked
        renamedOnCreate = null
        /** Document id of the created document. */
        val newId: String = parentId + "/" + actual
        /** Backing file of the created document. */
        val file: File = File(baseDir, "doc-" + documents.size + "-" + actual.hashCode())
        file.createNewFile()
        if (!hideCreatedDocument) {
            documents[newId] = FakeDocument(
                id = newId,
                parentId = parentId,
                name = actual,
                mime = mime,
                flags = if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                    DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()
                } else {
                    DocumentsContract.Document.FLAG_SUPPORTS_WRITE.toLong()
                },
                file = file,
            )
        }
        if (createEmptyUri) {
            createEmptyUri = false
            return Bundle()
        }
        return Bundle().apply {
            putParcelable("uri", DocumentsContract.buildDocumentUriUsingTree(uri, newId))
        }
    }

    /**
     * Renames one document, appending a counter when the name is taken.
     *
     * What:
     * `renameDocumentCall` applies failure, rename and hide flags to one rename.
     * Why:
     * the tests must distinguish a provider-chosen name from the asked target name.
     */
    private fun renameDocumentCall(extras: Bundle?): Bundle {
        renameFailure?.let { failure ->
            renameFailure = null
            throw failure
        }
        /** Document URI carried in the call extras. */
        val uri: Uri = extras?.getParcelable("uri", Uri::class.java)
            ?: throw FileNotFoundException("missing")
        /** Document id of the source document. */
        val id: String = documentIdOf(uri)
        /** Source document being renamed. */
        val doc: FakeDocument = documents[id] ?: throw FileNotFoundException("missing")
        /** Display name the caller asked for. */
        val asked: String =
            extras?.getString(DocumentsContract.Document.COLUMN_DISPLAY_NAME) ?: ""
        /** Parent folder id of the source document. */
        val parentId: String = doc.parentId
        /** Names already used by siblings other than this document. */
        val existingNames: Set<String> = documents.values
            .filter { it.parentId == parentId && it.id != id }
            .map { it.name }
            .toSet()
        /** Name the provider actually gives the renamed document. */
        var actual: String = renamedOnRename ?: asked
        renamedOnRename = null
        /** Counter appended when the asked name is already used. */
        var counter: Int = 1
        while (existingNames.contains(actual)) {
            actual = "$asked ($counter)"
            counter += 1
        }
        documents.remove(id)
        /** Document id of the renamed document. */
        val newId: String = parentId + "/" + actual
        doc.id = newId
        doc.name = actual
        if (!hideRenamedDocument) {
            documents[newId] = doc
        }
        return Bundle().apply {
            putParcelable("uri", DocumentsContract.buildDocumentUriUsingTree(uri, newId))
        }
    }

    /**
     * Deletes one document.
     *
     * What:
     * `deleteDocumentCall` applies failure and false-answer flags to one delete call.
     * Why:
     * tests must cover both a provider refusing deletion and a provider throwing.
     */
    private fun deleteDocumentCall(extras: Bundle?): Bundle {
        deleteFailure?.let { failure ->
            deleteFailure = null
            throw failure
        }
        /** Document URI carried in the call extras. */
        val uri: Uri = extras?.getParcelable("uri", Uri::class.java)
            ?: throw FileNotFoundException("missing")
        /** Document id of the deleted document. */
        val id: String = documentIdOf(uri)
        /** Whether one document was removed. */
        val removed: Boolean = documents.remove(id) != null
        // What:     `deleteFailsAfterRemoving?.let { failure -> ... }` takes the failure once and answers false.
        // Why:      the trash flow then asks whether the document still exists, which the stored failure refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let answered = removed;
        // if (deleteFailsAfterRemoving !== null) { const failure = deleteFailsAfterRemoving; deleteFailsAfterRemoving = null; answered = false; queryFailure = failure; }
        // ```
        /** Whether the delete call reports that it removed the document. */
        var answered: Boolean = removed
        deleteFailsAfterRemoving?.let { failure ->
            deleteFailsAfterRemoving = null
            answered = false
            queryFailure = failure
        }
        return Bundle().apply { putBoolean("result", answered) }
    }

    /** Answers whether the child document's parent chain passes through the parent document. */
    private fun isChildDocumentCall(extras: Bundle?): Bundle {
        /** Parent document URI carried under Android's own `uri` extra. */
        val parentUri: Uri = extras?.getParcelable("uri", Uri::class.java)
            ?: throw FileNotFoundException("missing parent")
        /** Child document URI carried under Android's own `android.content.extra.TARGET_URI` extra. */
        val childUri: Uri = extras?.getParcelable("android.content.extra.TARGET_URI", Uri::class.java)
            ?: throw FileNotFoundException("missing child")
        /** Parent document id the URI names. */
        val parentId: String = documentIdOf(parentUri)
        /** Child document id the URI names. */
        val childId: String = documentIdOf(childUri)
        /** Whether the document sits below the parent, found by walking its parent links. */
        var contained: Boolean = false
        /** Document whose ancestors are being checked, starting at the child. */
        var current: FakeDocument? = documents[childId]
        while (current != null && current.parentId.isNotEmpty()) {
            if (current.parentId == parentId) {
                contained = true
                break
            }
            current = documents[current.parentId]
        }
        return Bundle().apply { putBoolean("result", contained) }
    }

    /** Answers the document ids on the path from the tree root down to one document. */
    private fun findDocumentPathCall(extras: Bundle?): Bundle {
        /** Document URI carried under Android's own `uri` extra. */
        val uri: Uri = extras?.getParcelable("uri", Uri::class.java)
            ?: throw FileNotFoundException("missing document")
        /** Document id the URI names. */
        val id: String = documentIdOf(uri)
        /** Path ids from the root down, built from the child to the root. */
        val path: MutableList<String> = mutableListOf()
        /** Document whose ancestors are followed up to the root. */
        var current: FakeDocument = documents[id] ?: throw FileNotFoundException("missing document")
        while (true) {
            path.add(0, current.id)
            if (current.parentId.isEmpty()) {
                break
            }
            current = documents[current.parentId] ?: throw FileNotFoundException("missing parent")
        }
        return Bundle().apply { putParcelable("result", DocumentsContract.Path(null, path)) }
    }

    /** Opens the backing file of one document. */
    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        openFailure?.let { failure ->
            openFailure = null
            throw failure
        }
        if (openReturnsNull) {
            openReturnsNull = false
            return null
        }
        /** Document whose backing file is opened. */
        val doc: FakeDocument =
            documents[documentIdOf(uri)] ?: throw FileNotFoundException("missing")
        /** Parcel file mode matching the asked string mode. */
        val fileMode: Int = when (mode) {
            "r" -> ParcelFileDescriptor.MODE_READ_ONLY
            "rw" -> ParcelFileDescriptor.MODE_READ_WRITE
            "wa" -> ParcelFileDescriptor.MODE_WRITE_ONLY or ParcelFileDescriptor.MODE_APPEND
            "wt" -> ParcelFileDescriptor.MODE_WRITE_ONLY or ParcelFileDescriptor.MODE_TRUNCATE
            "w" -> ParcelFileDescriptor.MODE_WRITE_ONLY or ParcelFileDescriptor.MODE_TRUNCATE
            else -> throw IllegalArgumentException("mode $mode")
        }
        return ParcelFileDescriptor.open(doc.file, fileMode)
    }
}

/**
 * Deterministic random source for writer-number guard tests.
 *
 * What:
 * `class SequenceRandom` returns one prepared sequence from `nextLong()`.
 * Why:
 * zero and repeated draws can then be forced exactly before a valid number.
 */
private class SequenceRandom(
    /** Remaining draws in order. */
    private val values: ArrayDeque<Long>,
) : Random() {
    /**
     * Returns the next prepared number.
     *
     * What:
     * `nextLong` removes and returns the first remaining value.
     * Why:
     * each test supplies the exact invalid draws it must skip.
     */
    override fun nextLong(): Long {
        return values.removeFirst()
    }

    /** Companion building a sequence from the given draws. */
    companion object {
        /** Builds a random source returning [values] in order. */
        fun of(vararg values: Long): SequenceRandom = SequenceRandom(ArrayDeque(values.toList()))
    }
}

/**
 * Host tests of Android's music-folder cache operations.
 *
 * What:
 * `class MusicFolderCacheTest` registers a fresh provider and exercises every cache guard and branch.
 * Why:
 * each provider failure, rename and resolution rule has one failing test if its guard is removed.
 */
@RunWith(RobolectricTestRunner::class)
class MusicFolderCacheTest {
    /** Test application. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Provider answering the storage authority. */
    private lateinit var provider: MusicFolderTestProvider

    /** Backing file folder. */
    private lateinit var baseDir: File

    /** App-private folder used by note and writer-number tests. */
    private lateinit var appFolder: File

    /** Registers a fresh provider and document tree. */
    @Before
    fun setUp() {
        ShadowLog.clear()
        baseDir = File(application.filesDir, "music-folder-test-" + System.nanoTime())
        baseDir.mkdirs()
        appFolder = File(application.filesDir, MUSIC_FOLDER_APP_FOLDER_NAME)
        appFolder.deleteRecursively()
        provider = Robolectric.setupContentProvider(
            MusicFolderTestProvider::class.java,
            EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY,
        )
        provider.baseDir = baseDir
        addFolder("primary:", "", "Music", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        addFolder(
            "primary:Music",
            "primary:",
            "Music",
            DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
        )
        addFolder(
            "primary:Music/Artist",
            "primary:Music",
            "Artist",
            DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
        )
    }

    /** Removes the backing files and private app folder. */
    @After
    fun tearDown() {
        baseDir.deleteRecursively()
        appFolder.deleteRecursively()
    }

    /** Adds a folder document. */
    private fun addFolder(id: String, parentId: String, name: String, flags: Long) {
        /** Backing directory of the fake folder. */
        val file: File = File(baseDir, "dir-" + id.hashCode())
        file.mkdirs()
        provider.documents[id] = FakeDocument(
            id,
            parentId,
            name,
            DocumentsContract.Document.MIME_TYPE_DIR,
            flags,
            file,
        )
    }

    /** Adds the hidden cache folder under one parent folder. */
    private fun addCacheFolder(parentId: String, flags: Long = DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) {
        addFolder(parentId + "/" + CACHE_FOLDER_NAME, parentId, CACHE_FOLDER_NAME, flags)
    }

    /** Tree URI of one storage folder. */
    private fun treeUri(id: String): Uri =
        DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, id)

    /** Writable grant for one storage folder. */
    private fun writeGrant(id: String): TreeGrant = TreeGrant(treeUri(id), canWrite = true)

    /** Read-only grant for one storage folder. */
    private fun readOnlyGrant(id: String): TreeGrant = TreeGrant(treeUri(id), canWrite = false)

    /** A cache store over one opened folder. */
    private fun store(openedId: String, grants: List<TreeGrant>): MusicFolderCache =
        MusicFolderCache(application, treeUri(openedId), grants).also { made ->
            // The owner's thread finds the folder before any operation; injected failures come after that.
            made.folderKey()
        }

    /** Creates one cache file and closes its descriptor. */
    private fun createAndClose(store: MusicFolderCache, name: String) {
        /** Descriptor answer from createFile. */
        val fd: Long = store.createFile(name)
        assertTrue("create returns a descriptor for $name, got $fd", fd >= 0)
        ParcelFileDescriptor.adoptFd(fd.toInt()).close()
    }

    /** Lists the opened folder with one injected query failure and returns its error code. */
    private fun listErrorWith(failure: Exception): Int {
        /** Store whose provider query will fail. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = failure
        return opened.list().errorCode
    }

    /** Creates a file with the hidden cache folder present and returns the error code. */
    private fun createErrorWith(failure: Exception): Long {
        addCacheFolder("primary:Music")
        /** Store over the folder with an existing hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.createFailure = failure
        return opened.createFile("a.tmp")
    }

    /** Opens an existing file with one injected open failure and returns the descriptor answer. */
    private fun openErrorWith(failure: Exception): Long {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        provider.openFailure = failure
        return opened.openRead("a.tmp")
    }

    /** Topmost granted ancestor with a cache wins. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun topmostGrantedAncestorWithACacheIsUsed() {
        addCacheFolder("primary:Music")
        addCacheFolder("primary:Music/Artist")
        /** Store opened on Artist with both ancestor grants. */
        val opened = store(
            "primary:Music/Artist",
            listOf(writeGrant("primary:Music"), writeGrant("primary:Music/Artist")),
        )
        assertEquals("primary:Music/$CACHE_FOLDER_NAME", opened.resolvedCacheDocumentId)
    }

    /** Without a cache above, the opened folder is the cache's parent. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun withoutAnAncestorCacheTheOpenedFolderIsUsed() {
        /** Store opened on Artist with only the ancestor grant. */
        val opened = store("primary:Music/Artist", listOf(writeGrant("primary:Music")))
        assertEquals(null, opened.resolvedCacheDocumentId)
        assertEquals("primary:Music/Artist", opened.resolvedBaseDocumentId)
    }

    /** A read-only ancestor with a cache does not shadow an opened writable folder. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun readOnlyTopmostGrantWithCacheDoesNotShadowWritableOpenedFolder() {
        addCacheFolder("primary:Music")
        /** Store opened on writable Artist while Music is granted read-only. */
        val opened = store(
            "primary:Music/Artist",
            listOf(readOnlyGrant("primary:Music"), writeGrant("primary:Music/Artist")),
        )
        assertEquals("primary:Music/Artist", opened.resolvedBaseDocumentId)
        assertEquals(null, opened.resolvedCacheDocumentId)
        createAndClose(opened, "a.tmp")
        assertEquals("primary:Music/Artist/$CACHE_FOLDER_NAME", opened.resolvedCacheDocumentId)
        assertTrue(
            "the writable folder got its own cache file",
            provider.documents.values.any { it.name == "a.tmp" && it.id.startsWith("primary:Music/Artist/") },
        )
    }

    /** With no writable grant, the topmost read-only cache is still read. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun readOnlyGrantsStillChooseTopmostCacheWhenNoWritableGrantExists() {
        addCacheFolder("primary:Music")
        /** Store opened on read-only Artist with read-only grants for Music and Artist. */
        val opened = store(
            "primary:Music/Artist",
            listOf(readOnlyGrant("primary:Music"), readOnlyGrant("primary:Music/Artist")),
        )
        assertEquals("primary:Music", opened.resolvedBaseDocumentId)
        assertEquals("primary:Music/$CACHE_FOLDER_NAME", opened.resolvedCacheDocumentId)
    }

    /** Listing an absent cache folder answers empty. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun listingWithoutACacheIsEmpty() {
        /** Listing answer from a folder with no hidden cache. */
        val result = store("primary:Music", listOf(writeGrant("primary:Music"))).list()
        assertEquals(MUSIC_FOLDER_ERROR_NONE, result.errorCode)
        assertEquals(0, result.names.size)
    }

    /** Listing skips subfolders and answers zero for absent size and time fields. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun listingSkipsSubfoldersAndMissingSizeAndTime() {
        addCacheFolder("primary:Music")
        addFolder(
            "primary:Music/$CACHE_FOLDER_NAME/sub",
            "primary:Music/$CACHE_FOLDER_NAME",
            "sub",
            DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
        )
        /** Store over the existing hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        provider.nullSizesAndTimes = true
        /** Listing with null size and modified columns. */
        val result = opened.list()
        assertEquals(MUSIC_FOLDER_ERROR_NONE, result.errorCode)
        assertEquals(listOf("a.tmp"), result.names.toList())
        assertEquals(listOf(0L), result.sizes.toList())
        assertEquals(listOf(0L), result.modifiedNanos.toList())
    }

    /** A provider that leaves the size, time and type columns out still has its files listed and opened. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aProviderThatLeavesColumnsOutStillListsAndOpensTheFiles() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache used to create the file. */
        val creator = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(creator, "a.tmp")
        provider.returnedColumns = listOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
        )
        /** Fresh store with no remembered file id, over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        /** Listing without size, time and type. */
        val result = opened.list()
        assertEquals(MUSIC_FOLDER_ERROR_NONE, result.errorCode)
        assertEquals(listOf("a.tmp"), result.names.toList())
        assertEquals(listOf(0L), result.sizes.toList())
        assertEquals(listOf(0L), result.modifiedNanos.toList())
        /** Descriptor of the file, found by name alone. */
        val readFd: Long = opened.openRead("a.tmp")
        assertTrue("the file is found without a type column", readFd >= 0)
        ParcelFileDescriptor.adoptFd(readFd.toInt()).close()
    }

    /** Without names nothing can be listed or found, which is an error and not an empty folder. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aProviderThatLeavesTheNameOutAnswersAnErrorAndNoCrash() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache used to create the file. */
        val creator = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(creator, "a.tmp")
        /** Fresh store with no remembered file id, over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.returnedColumns = listOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
        assertEquals(MUSIC_FOLDER_ERROR_IO, opened.list().errorCode)
        assertEquals(-MUSIC_FOLDER_ERROR_IO.toLong(), opened.openRead("a.tmp"))
    }

    /** Listing skips rows whose display name is absent. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun listingSkipsRowsWithoutDisplayName() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        provider.nullDisplayName = true
        /** Listing whose only row has no name. */
        val result = opened.list()
        assertEquals(MUSIC_FOLDER_ERROR_NONE, result.errorCode)
        assertEquals(0, result.names.size)
    }

    /** A created file is listed and can be opened for reading and appending. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun createdFileIsListedAndOpened() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, ".tmp")
        /** Listing after one file was created. */
        val listing = opened.list()
        assertEquals(MUSIC_FOLDER_ERROR_NONE, listing.errorCode)
        assertEquals(listOf(".tmp"), listing.names.toList())
        /** Descriptor from read-only open. */
        val readFd: Long = opened.openRead(".tmp")
        assertTrue("open returns a descriptor", readFd >= 0)
        ParcelFileDescriptor.adoptFd(readFd.toInt()).close()
        /** Descriptor from read-write open. */
        val appendFd: Long = opened.openAppend(".tmp")
        assertTrue("append open returns a descriptor", appendFd >= 0)
        ParcelFileDescriptor.adoptFd(appendFd.toInt()).close()
    }

    /** Opening and deleting one file asks the provider for its child row once. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aFileLookupIsAskedOnceAndItsIdKeptForLaterCalls() {
        addCacheFolder("primary:Music")
        /** Store that made the file. */
        val creator = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(creator, "a.tmp")
        /** Store with no remembered file id. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.childQueryCallCount = 0
        /** Descriptor from read-only open. */
        val readFd: Long = opened.openRead("a.tmp")
        assertTrue("read open returns a descriptor", readFd >= 0)
        ParcelFileDescriptor.adoptFd(readFd.toInt()).close()
        /** Descriptor from read-write open. */
        val appendFd: Long = opened.openAppend("a.tmp")
        assertTrue("append open returns a descriptor", appendFd >= 0)
        ParcelFileDescriptor.adoptFd(appendFd.toInt()).close()
        assertEquals(1, provider.childQueryCallCount)
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.deleteFile("a.tmp"))
        assertEquals(1, provider.childQueryCallCount)
    }

    /** Creating then renaming a file asks the provider for one child row, and its new name remembers the id. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aCreatedFileRenamesWithOneLookupAndRemembersTheNewId() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.childQueryCallCount = 0
        /** Descriptor of the newly created file. */
        val createdFd: Long = opened.createFile("new.tmp")
        assertTrue("create returns a descriptor", createdFd >= 0)
        ParcelFileDescriptor.adoptFd(createdFd.toInt()).close()
        assertEquals(0, provider.childQueryCallCount)
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.renameFile("new.tmp", "final.tmp"))
        assertEquals(1, provider.childQueryCallCount)
        /** Descriptor of the renamed file opened for reading. */
        val readFd: Long = opened.openRead("final.tmp")
        assertTrue("renamed file opens for reading", readFd >= 0)
        ParcelFileDescriptor.adoptFd(readFd.toInt()).close()
        /** Descriptor of the renamed file opened for appending. */
        val appendFd: Long = opened.openAppend("final.tmp")
        assertTrue("renamed file opens for appending", appendFd >= 0)
        ParcelFileDescriptor.adoptFd(appendFd.toInt()).close()
        assertEquals(1, provider.childQueryCallCount)
    }

    /** A file that somebody removed is told as missing at once, not as a folder that refuses to be written. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aFileRemovedBehindARememberedIdIsMissing() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        /** Document row of the file that disappears behind the store's back. */
        val doc: FakeDocument = provider.documents.values.single { it.name == "a.tmp" }
        provider.documents.remove(doc.id)
        provider.childQueryCallCount = 0
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FILE.toLong(), opened.openAppend("a.tmp"))
        assertEquals("the folder was asked once", 1, provider.childQueryCallCount)
    }

    /** A file that was removed and made again under another id is found at the first call. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aFileReplacedBehindARememberedIdIsOpenedAtOnce() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache, which remembers the first file. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        /** The first file, which disappears behind the store's back. */
        val doc: FakeDocument = provider.documents.values.single { it.name == "a.tmp" }
        provider.documents.remove(doc.id)
        doc.id = "${doc.id}-again"
        provider.documents[doc.id] = doc
        /** Descriptor of the file that stands there now. */
        val appendFd: Long = opened.openAppend("a.tmp")
        assertTrue("the replaced file opens", appendFd >= 0)
        ParcelFileDescriptor.adoptFd(appendFd.toInt()).close()
    }

    /** Opening without a cache or file answers the missing-file code. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun openingWithoutCacheOrFileIsMissingFile() {
        /** Store without any hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FILE.toLong(), opened.openRead("a.tmp"))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FILE.toLong(), opened.openAppend("a.tmp"))
        addCacheFolder("primary:Music")
        /** Store over the existing hidden cache without the asked file. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FILE.toLong(), withCache.openRead("a.tmp"))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FILE.toLong(), withCache.openAppend("a.tmp"))
    }

    /** Opening surfaces lookup, descriptor and null-descriptor failures. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun openingSurfacesLookupAndDescriptorFailures() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache used to create the file. */
        val creator = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(creator, "a.tmp")
        /** Fresh store with no remembered file id, over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = SecurityException("denied")
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            opened.openRead("a.tmp"),
        )
        provider.openFailure = FileNotFoundException("refused")
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            opened.openRead("a.tmp"),
        )
        provider.openReturnsNull = true
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            opened.openRead("a.tmp"),
        )
    }

    /** Opening fails with the missing-folder code when its child query returns no cursor. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun openingSeesMissingFolderWhenChildQueryReturnsNoCursor() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryReturnNullAtCall = provider.queryCallCount + 1
        assertEquals(
            -MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(),
            opened.openRead("a.tmp"),
        )
    }

    /** A folder whose flags lack create support comes back as its own error. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun providerWithoutCreateSupportIsDistinct() {
        addFolder("primary:Music/NoCreate", "primary:Music", "NoCreate", 0L)
        /** Store over the folder that declares no creation support. */
        val opened = store("primary:Music/NoCreate", listOf(writeGrant("primary:Music/NoCreate")))
        assertEquals(-MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED.toLong(), opened.createFile("a.tmp"))
    }

    /** An existing hidden cache folder without create support is distinct too. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun hiddenCacheWithoutCreateSupportIsDistinct() {
        addCacheFolder("primary:Music", flags = 0L)
        /** Store over the existing hidden cache whose flags refuse creation. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED.toLong(), opened.createFile("a.tmp"))
    }

    /** A refused write comes back as its own error. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun refusedWriteIsDistinct() {
        provider.refuseCreate = true
        /** Store whose provider refuses creation. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(), opened.createFile("a.tmp"))
    }

    /** A missing opened folder comes back as its own error. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun missingFolderIsDistinct() {
        /** Store over a folder absent from the provider. */
        val opened = store("primary:Music/Gone", listOf(writeGrant("primary:Music/Gone")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(), opened.createFile("a.tmp"))
    }

    /** A provider that renames the hidden folder is refused and its folder removed. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun providerThatRenamesTheCreatedCacheFolderIsRefusedAndRemoved() {
        provider.renamedOnCreate = "other-folder"
        /** Store that does not have a hidden cache folder yet. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_RENAMED_FILE.toLong(), opened.createFile("asked.tmp"))
        assertTrue(provider.documents.values.none { it.name == "other-folder" })
    }

    /** A provider that renaming a created file is refused and the file removed. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun providerThatRenamesACreatedFileIsRefusedAndTheFileRemoved() {
        addCacheFolder("primary:Music")
        provider.renamedOnCreate = "other.tmp"
        /** Store whose hidden cache folder already exists. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_RENAMED_FILE.toLong(), opened.createFile("asked.tmp"))
        assertTrue(provider.documents.values.none { it.name == "other.tmp" })
        assertTrue(provider.documents.values.any { it.name == CACHE_FOLDER_NAME })
    }

    /** A provider that renames a renamed file is refused and the file removed. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun providerThatRenamesARenamedFileIsRefusedAndRemoved() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        provider.renamedOnRename = "surprise.tmp"
        assertEquals(MUSIC_FOLDER_ERROR_RENAMED_FILE, opened.renameFile("a.tmp", "b.tmp"))
        assertTrue(provider.documents.values.none { it.name == "surprise.tmp" })
    }

    /** Renaming over an existing name does not replace it. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun renameOverAnExistingFileFailsAndLeavesIt() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(opened, "a.tmp")
        createAndClose(opened, "b.tmp")
        assertEquals(MUSIC_FOLDER_ERROR_ALREADY_EXISTS, opened.renameFile("a.tmp", "b.tmp"))
        assertTrue(provider.documents.values.any { it.name == "a.tmp" })
        assertTrue(provider.documents.values.any { it.name == "b.tmp" })
    }

    /** Renaming without a cache or source answers the missing-file code. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun renameWithoutCacheOrSourceIsMissingFile() {
        /** Store without any hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FILE, opened.renameFile("a.tmp", "b.tmp"))
        addCacheFolder("primary:Music")
        /** Store over the hidden cache without the source file. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FILE, withCache.renameFile("a.tmp", "b.tmp"))
    }

    /** Renaming surfaces source, target and provider failures. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun renameSurfacesLookupAndProviderFailures() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache used to create the file. */
        val creator = store("primary:Music", listOf(writeGrant("primary:Music")))
        createAndClose(creator, "a.tmp")
        /** Fresh store with no remembered file id, over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = SecurityException("denied")
        assertEquals(MUSIC_FOLDER_ERROR_REFUSED_WRITE, opened.renameFile("a.tmp", "b.tmp"))
        provider.failQueryAtCall = provider.queryCallCount + 2
        provider.queryFailure = SecurityException("denied")
        assertEquals(MUSIC_FOLDER_ERROR_REFUSED_WRITE, opened.renameFile("a.tmp", "b.tmp"))
        provider.renameFailure = FileNotFoundException("refused")
        assertEquals(MUSIC_FOLDER_ERROR_REFUSED_WRITE, opened.renameFile("a.tmp", "b.tmp"))
        provider.hideRenamedDocument = true
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FOLDER, opened.renameFile("a.tmp", "b.tmp"))
    }

    /** Deleting surfaces missing cache, missing file, refused delete and provider errors. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun deleteSurfacesMissingAndProviderFailures() {
        /** Store without any hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FILE, opened.deleteFile("a.tmp"))
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FILE, withCache.deleteFile("a.tmp"))
        createAndClose(withCache, "a.tmp")
        provider.deleteFailure = IOException("broken")
        assertEquals(MUSIC_FOLDER_ERROR_REFUSED_WRITE, withCache.deleteFile("a.tmp"))
        provider.deleteFailure = SecurityException("denied")
        assertEquals(MUSIC_FOLDER_ERROR_REFUSED_WRITE, withCache.deleteFile("a.tmp"))
        assertEquals(MUSIC_FOLDER_ERROR_NONE, withCache.deleteFile("a.tmp"))
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FILE, withCache.deleteFile("a.tmp"))
    }

    /** Creating reports an empty create answer as a refused write. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun creatingEmptyCreateUriIsRefused() {
        provider.createEmptyUri = true
        /** Store without a hidden cache whose folder creation returns no URI. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(), opened.createFile("a.tmp"))
        addCacheFolder("primary:Music")
        provider.createEmptyUri = true
        /** Store over a hidden cache whose file creation returns no URI. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(), withCache.createFile("a.tmp"))
    }

    /** Creating reports a missing created row and removes a created file whose row is unreadable. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun creatingReportsMissingCreatedRow() {
        provider.hideCreatedDocument = true
        /** Store whose hidden folder creation is not visible to the next query. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(), opened.createFile("a.tmp"))
        addCacheFolder("primary:Music")
        provider.hideCreatedDocument = true
        /** Store over a hidden cache whose created file row is not visible. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(), withCache.createFile("a.tmp"))
        assertTrue(provider.documents.values.none { it.name == "a.tmp" })
    }

    /** Creating removes the created file when opening its descriptor fails. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun creatingRemovesFileWhenDescriptorOpenFails() {
        addCacheFolder("primary:Music")
        provider.openFailure = SecurityException("denied")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(), opened.createFile("a.tmp"))
        assertTrue(provider.documents.values.none { it.name == "a.tmp" })
    }

    /** A cache folder made after the folder was resolved is used, not doubled. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aCacheFolderMadeAfterResolvingIsUsed() {
        /** Store resolved while there is no cache folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        // Another device's folder, with an id the provider would not give one made here.
        addFolder(
            "primary:Music/synced",
            "primary:Music",
            CACHE_FOLDER_NAME,
            DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong(),
        )
        createAndClose(opened, "a.tmp")
        assertEquals("primary:Music/synced", opened.resolvedCacheDocumentId)
        assertEquals(1, provider.documents.values.count { it.name == CACHE_FOLDER_NAME })
        assertEquals(listOf("a.tmp"), opened.list().names.toList())
    }

    /** Creating surfaces base and cache document query failures. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun creatingSurfacesBaseAndCacheQueryFailures() {
        /** Store whose base folder query will fail while ensuring the hidden folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = FileNotFoundException("gone")
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(), opened.createFile("a.tmp"))
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val withCache = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = FileNotFoundException("gone")
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(), withCache.createFile("a.tmp"))
    }

    /** Listing an existing cache returns the missing-folder code when its query returns no cursor. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun listingSeesMissingFolderWhenQueryReturnsNoCursor() {
        addCacheFolder("primary:Music")
        /** Store over the hidden cache. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryReturnNullAtCall = provider.queryCallCount + 1
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FOLDER, opened.list().errorCode)
    }

    /** A document query returning no row reports the missing folder. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun documentInfoReportsMissingFolderWhenCursorIsEmpty() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryEmptyAtCall = provider.queryCallCount + 1
        assertEquals(MUSIC_FOLDER_ERROR_MISSING_FOLDER, opened.list().errorCode)
    }

    /** A document query that omits optional columns is read as empty name, MIME and flags. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun documentInfoHandlesMissingColumnIndexes() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.returnedColumns = listOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.list().errorCode)
    }

    /** Classification maps every full-card, missing-folder, refused and I/O failure condition. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun classificationCoversEveryExceptionBranch() {
        assertEquals(
            MUSIC_FOLDER_ERROR_FULL_CARD,
            listErrorWith(SyncFailedException("sync failed")),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_FULL_CARD,
            listErrorWith(ErrnoException("write", TEST_ERRNO_NO_SPACE)),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_FULL_CARD,
            listErrorWith(ErrnoException("write", TEST_ERRNO_QUOTA_EXCEEDED)),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_MISSING_FOLDER,
            listErrorWith(ErrnoException("read", TEST_ERRNO_NO_SUCH_FILE)),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_MISSING_FOLDER,
            listErrorWith(ErrnoException("read", TEST_ERRNO_NOT_DIRECTORY)),
        )
        for (message in listOf("ENOSPC", "EDQUOT", "No space left on device", "Disk quota exceeded")) {
            assertEquals(
                MUSIC_FOLDER_ERROR_FULL_CARD,
                listErrorWith(IOException(message)),
            )
        }
        assertEquals(
            MUSIC_FOLDER_ERROR_FULL_CARD,
            listErrorWith(IOException("outer", SyncFailedException("sync"))),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_REFUSED_WRITE,
            listErrorWith(SecurityException("denied")),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_REFUSED_WRITE,
            listErrorWith(IllegalArgumentException("bad")),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_REFUSED_WRITE,
            listErrorWith(IllegalStateException("bad")),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_IO,
            listErrorWith(IOException("broken")),
        )
        assertEquals(
            MUSIC_FOLDER_ERROR_MISSING_FOLDER,
            listErrorWith(FileNotFoundException("refused")),
        )
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            createErrorWith(UnsupportedOperationException("refused")),
        )
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            createErrorWith(FileNotFoundException("No root for secret")),
        )
        assertEquals(
            -MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(),
            openErrorWith(FileNotFoundException("No root for secret")),
        )
        assertEquals(
            -MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong(),
            openErrorWith(FileNotFoundException("document not found")),
        )
        assertEquals(
            -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong(),
            openErrorWith(FileNotFoundException("refused")),
        )
    }

    /** The provider's own words holding folder names never reach the log. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun providerWordsStayOutOfLogs() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.queryFailure = FileNotFoundException("No root for secret-artist-name")
        opened.list()
        assertTrue(ShadowLog.getLogs().none { log -> log.msg?.contains("secret-artist-name") == true })
        assertTrue(
            ShadowLog.getLogs().any { log ->
                log.msg?.contains("FileNotFoundException") == true
            },
        )
    }

    /** Notes round-trip, delete as absent and reject unsafe keys. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun notesRoundTripAndRejectUnsafeKeys() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        assertEquals(MUSIC_FOLDER_ERROR_INVALID_KEY, opened.readNote("bad/key").errorCode)
        assertEquals(MUSIC_FOLDER_ERROR_INVALID_KEY, opened.writeNote("bad/key", byteArrayOf(1)))
        assertEquals(MUSIC_FOLDER_ERROR_INVALID_KEY, opened.deleteNote("bad/key"))
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.writeNote("good-key", byteArrayOf(1, 2)))
        assertEquals(listOf(1.toByte(), 2.toByte()), opened.readNote("good-key").bytes?.toList())
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.deleteNote("good-key"))
        assertEquals(MUSIC_FOLDER_ERROR_NONE, opened.deleteNote("good-key"))
        assertEquals(null, opened.readNote("good-key").bytes)
    }

    /** Writer numbers skip zero and the previous value and persist the drawn value. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun writerNumbersSkipZeroAndPreviousValue() {
        /** Deterministic draw source with invalid values before each valid one. */
        val random = SequenceRandom.of(
            0L,
            FIRST_WRITER_NUMBER,
            0L,
            FIRST_WRITER_NUMBER,
            SECOND_WRITER_NUMBER,
        )
        /** App files store using the deterministic draw source. */
        val files = MusicFolderAppFiles(appFolder, random)
        assertEquals(FIRST_WRITER_NUMBER, files.writerNumber().value)
        assertEquals(SECOND_WRITER_NUMBER, files.takeNewWriterNumber().value)
        assertEquals(SECOND_WRITER_NUMBER, files.writerNumber().value)
    }

    /** Damaged writer-number files in each rejected shape start a fresh number. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun damagedWriterNumbersStartFresh() {
        appFolder.mkdirs()
        /** Writer-number file overwritten with each damaged shape. */
        val numberFile = File(appFolder, "writer-number")
        numberFile.writeText(TOO_LONG_WRITER_NUMBER_TEXT)
        assertEquals(
            FIRST_WRITER_NUMBER,
            MusicFolderAppFiles(appFolder, SequenceRandom.of(FIRST_WRITER_NUMBER)).writerNumber().value,
        )
        numberFile.writeText(NON_HEX_WRITER_NUMBER_TEXT)
        /** Fresh number after a non-hex stored text. */
        val afterNonHex: Long =
            MusicFolderAppFiles(appFolder, SequenceRandom.of(SECOND_WRITER_NUMBER)).writerNumber().value
        assertEquals(SECOND_WRITER_NUMBER, afterNonHex)
        numberFile.writeText(ZERO_WRITER_NUMBER_TEXT)
        /** Fresh number after a stored zero. */
        val afterZero: Long =
            MusicFolderAppFiles(appFolder, SequenceRandom.of(FIRST_WRITER_NUMBER)).writerNumber().value
        assertEquals(FIRST_WRITER_NUMBER, afterZero)
    }

    /** App-file operations report I/O failures when the private folder cannot be created or deleted from. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun appFilesReportIoWhenFolderIsAFileOrNoteIsADirectory() {
        /** Path that is a regular file instead of the app-private directory. */
        val notAFolder = File(application.filesDir, "music-folder-not-a-folder-" + System.nanoTime())
        notAFolder.createNewFile()
        /** App files store whose folder path is a regular file. */
        val files = MusicFolderAppFiles(notAFolder, SequenceRandom.of(FIRST_WRITER_NUMBER))
        assertEquals(MUSIC_FOLDER_ERROR_IO, files.writeNote("key", byteArrayOf(1)))
        assertEquals(MUSIC_FOLDER_ERROR_IO, files.writerNumber().errorCode)
        notAFolder.delete()
        appFolder.mkdirs()
        /** Note-named directory made nonempty so file deletion fails. */
        val noteDirectory = File(appFolder, "note-key")
        noteDirectory.mkdirs()
        File(noteDirectory, "child").createNewFile()
        /** App files store over the nonempty note-named directory. */
        val directoryFiles = MusicFolderAppFiles(appFolder, SequenceRandom.of(FIRST_WRITER_NUMBER))
        assertEquals(MUSIC_FOLDER_ERROR_IO, directoryFiles.deleteNote("key"))
    }

    /** A hanging provider blocks its caller only, leaving another thread running. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun aHangingProviderConfinesItsWaitToOneThread() {
        /** Store over the opened folder. */
        val opened = store("primary:Music", listOf(writeGrant("primary:Music")))
        provider.hangLatch = CountDownLatch(1)
        provider.entered = CountDownLatch(1)
        /** Worker blocked inside the provider query. */
        val worker = Thread { opened.list() }
        worker.start()
        assertTrue(provider.entered!!.await(LATCH_WAIT_SECONDS, TimeUnit.SECONDS))
        assertTrue("the main test thread keeps running", worker.isAlive)
        provider.hangLatch!!.countDown()
        worker.join(THREAD_JOIN_MILLIS)
        assertTrue("the call finishes after the provider answers", !worker.isAlive)
    }

    /** A remembered folder is used even when no persisted grant lists it. */
    @Test(timeout = TEST_TIMEOUT_MILLIS)
    fun rememberedFolderIsKeptSeparateFromGrants() {
        LibraryRoot.save(application, treeUri("primary:Music/Artist"))
        assertEquals(treeUri("primary:Music/Artist"), LibraryRoot.rememberedRoot(application))
    }
}
