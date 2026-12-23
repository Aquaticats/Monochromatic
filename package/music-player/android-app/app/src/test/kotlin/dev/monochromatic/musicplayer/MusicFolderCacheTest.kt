@file:Suppress("RequireKDoc", "TooGenericExceptionCaught", "SwallowedException", "MagicNumber", "LoopWithTooManyJumpStatements", "MaxLineLength")
// Host tests of Android's music-folder cache operations against a document provider made for the test.
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import java.io.File
import java.io.FileNotFoundException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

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

    override fun onCreate(): Boolean = true

    /** Document id the URI addresses, reading the segment after `document`. */
    private fun documentIdOf(uri: Uri): String {
        val segments = uri.pathSegments
        val index = segments.indexOf("document")
        return if (index >= 0) segments[index + 1] else segments.lastOrNull() ?: ""
    }

    /** Whether the URI asks for a folder's children. */
    private fun isChildren(uri: Uri): Boolean = uri.pathSegments.lastOrNull() == "children"

    /** Rows for one document in the asked projection. */
    private fun addRow(cursor: MatrixCursor, columns: List<String>, doc: FakeDocument) {
        val values: List<Any?> = columns.map { column ->
            when (column) {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID -> doc.id
                DocumentsContract.Document.COLUMN_DISPLAY_NAME -> doc.name
                DocumentsContract.Document.COLUMN_MIME_TYPE -> doc.mime
                DocumentsContract.Document.COLUMN_FLAGS -> doc.flags
                DocumentsContract.Document.COLUMN_SIZE -> doc.file.length()
                DocumentsContract.Document.COLUMN_LAST_MODIFIED -> doc.file.lastModified()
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
        entered?.countDown()
        hangLatch?.await(10, TimeUnit.SECONDS)
        queryFailure?.let { failure ->
            queryFailure = null
            throw failure
        }
        val columns = projection?.toList() ?: listOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        val id = documentIdOf(uri)
        val doc = documents[id] ?: return null
        val cursor = MatrixCursor(columns.toTypedArray())
        if (isChildren(uri)) {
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
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Answers create, rename and delete document calls from [DocumentsContract]. */
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle? {
        return when (method) {
            "android:createDocument" -> createDocumentCall(extras)
            "android:renameDocument" -> renameDocumentCall(extras)
            "android:deleteDocument" -> deleteDocumentCall(extras)
            else -> null
        }
    }

    /** Creates a document under the parent the extras bundle names. */
    private fun createDocumentCall(extras: Bundle?): Bundle {
        createFailure?.let { failure ->
            createFailure = null
            throw failure
        }
        val uri = extras?.getParcelable("uri", Uri::class.java) ?: throw FileNotFoundException("No root for test")
        val parentId = documentIdOf(uri)
        val parent = documents[parentId] ?: throw FileNotFoundException("No root for test")
        val asked = extras?.getString(DocumentsContract.Document.COLUMN_DISPLAY_NAME) ?: ""
        val mime = extras?.getString(DocumentsContract.Document.COLUMN_MIME_TYPE) ?: "application/octet-stream"
        if (refuseCreate || (parent.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            throw UnsupportedOperationException("provider refuses to create files")
        }
        val actual = renamedOnCreate ?: asked
        renamedOnCreate = null
        val newId = parentId + "/" + actual
        val file = File(baseDir, "doc-" + documents.size + "-" + actual.hashCode())
        file.createNewFile()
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
        return Bundle().apply {
            putParcelable("uri", DocumentsContract.buildDocumentUriUsingTree(uri, newId))
        }
    }

    /** Renames one document, appending a counter when the name is taken. */
    private fun renameDocumentCall(extras: Bundle?): Bundle {
        val uri = extras?.getParcelable("uri", Uri::class.java) ?: throw FileNotFoundException("missing")
        val id = documentIdOf(uri)
        val doc = documents[id] ?: throw FileNotFoundException("missing")
        val asked = extras?.getString(DocumentsContract.Document.COLUMN_DISPLAY_NAME) ?: ""
        val parentId = doc.parentId
        val existingNames = documents.values.filter { it.parentId == parentId && it.id != id }.map { it.name }.toSet()
        var actual = asked
        var counter = 1
        while (actual in existingNames) {
            actual = "$asked ($counter)"
            counter += 1
        }
        documents.remove(id)
        val newId = parentId + "/" + actual
        doc.id = newId
        doc.name = actual
        documents[newId] = doc
        return Bundle().apply {
            putParcelable("uri", DocumentsContract.buildDocumentUriUsingTree(uri, newId))
        }
    }

    /** Deletes one document. */
    private fun deleteDocumentCall(extras: Bundle?): Bundle {
        val uri = extras?.getParcelable("uri", Uri::class.java) ?: throw FileNotFoundException("missing")
        val id = documentIdOf(uri)
        val removed = documents.remove(id) != null
        return Bundle().apply { putBoolean("result", removed) }
    }

    /** Opens the backing file of one document. */
    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        val doc = documents[documentIdOf(uri)] ?: throw FileNotFoundException("missing")
        val fileMode = when (mode) {
            "r" -> ParcelFileDescriptor.MODE_READ_ONLY
            "rw" -> ParcelFileDescriptor.MODE_READ_WRITE
            "wa" -> ParcelFileDescriptor.MODE_WRITE_ONLY or ParcelFileDescriptor.MODE_APPEND
            "wt" -> ParcelFileDescriptor.MODE_WRITE_ONLY or ParcelFileDescriptor.MODE_TRUNCATE
            else -> throw IllegalArgumentException("mode $mode")
        }
        return ParcelFileDescriptor.open(doc.file, fileMode)
    }
}

@RunWith(RobolectricTestRunner::class)
class MusicFolderCacheTest {
    /** Test application. */
    private val application: Application = ApplicationProvider.getApplicationContext()
    /** Provider answering the storage authority. */
    private lateinit var provider: MusicFolderTestProvider
    /** Backing file folder. */
    private lateinit var baseDir: File

    /** Registers a fresh provider and document tree. */
    @Before
    fun setUp() {
        ShadowLog.clear()
        baseDir = File(application.filesDir, "music-folder-test-" + System.nanoTime()).apply { mkdirs() }
        provider = Robolectric.setupContentProvider(MusicFolderTestProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        provider.baseDir = baseDir
        addFolder("primary:", "", "Music", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        addFolder("primary:Music", "primary:", "Music", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        addFolder("primary:Music/Artist", "primary:Music", "Artist", DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
    }

    /** Removes the backing files. */
    @After
    fun tearDown() {
        baseDir.deleteRecursively()
    }

    /** Adds a folder document. */
    private fun addFolder(id: String, parentId: String, name: String, flags: Long) {
        val file = File(baseDir, "dir-" + id.hashCode()).apply { mkdirs() }
        provider.documents[id] = FakeDocument(id, parentId, name, DocumentsContract.Document.MIME_TYPE_DIR, flags, file)
    }

    /** Tree URI of one storage folder. */
    private fun treeUri(id: String): Uri =
        DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, id)

    /** A cache store over one opened folder. */
    private fun store(openedId: String, grants: List<Uri>): MusicFolderCache =
        MusicFolderCache(application, treeUri(openedId), grants)

    /** Topmost granted ancestor with a cache wins. */
    @Test(timeout = 60_000)
    fun topmostGrantedAncestorWithACacheIsUsed() {
        addFolder("primary:Music/$CACHE_FOLDER_NAME", "primary:Music", CACHE_FOLDER_NAME, DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        addFolder("primary:Music/Artist/$CACHE_FOLDER_NAME", "primary:Music/Artist", CACHE_FOLDER_NAME, DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong())
        val store = store(
            "primary:Music/Artist",
            listOf(treeUri("primary:Music"), treeUri("primary:Music/Artist")),
        )
        assertEquals("primary:Music/$CACHE_FOLDER_NAME", store.resolvedCacheDocumentId)
    }

    /** Without a cache above, the opened folder is the cache's parent. */
    @Test(timeout = 60_000)
    fun withoutAnAncestorCacheTheOpenedFolderIsUsed() {
        val store = store("primary:Music/Artist", listOf(treeUri("primary:Music")))
        assertEquals(null, store.resolvedCacheDocumentId)
        assertEquals("primary:Music/Artist", store.resolvedBaseDocumentId)
    }

    /** Listing an absent cache folder answers empty. */
    @Test(timeout = 60_000)
    fun listingWithoutACacheIsEmpty() {
        val result = store("primary:Music", listOf(treeUri("primary:Music"))).list()
        assertEquals(0, result.errorCode)
        assertEquals(0, result.names.size)
    }

    /** A created file is listed and can be opened for reading. */
    @Test(timeout = 60_000)
    fun createdFileIsListedAndOpened() {
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        val fd = store.createFile(".tmp")
        assertTrue("create returns a descriptor, got " + fd, fd >= 0)
        ParcelFileDescriptor.adoptFd(fd.toInt()).close()
        val listing = store.list()
        assertEquals(0, listing.errorCode)
        assertEquals(listOf(".tmp"), listing.names.toList())
        val readFd = store.openRead(".tmp")
        assertTrue("open returns a descriptor", readFd >= 0)
        ParcelFileDescriptor.adoptFd(readFd.toInt()).close()
    }

    /** A folder whose flags lack create support comes back as its own error. */
    @Test(timeout = 60_000)
    fun providerWithoutCreateSupportIsDistinct() {
        addFolder("primary:Music/NoCreate", "primary:Music", "NoCreate", 0L)
        val store = store("primary:Music/NoCreate", listOf(treeUri("primary:Music/NoCreate")))
        assertEquals(-MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED, store.createFile("a.tmp").toInt())
    }

    /** A refused write comes back as its own error. */
    @Test(timeout = 60_000)
    fun refusedWriteIsDistinct() {
        provider.refuseCreate = true
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_REFUSED_WRITE, store.createFile("a.tmp").toInt())
    }

    /** A missing opened folder comes back as its own error. */
    @Test(timeout = 60_000)
    fun missingFolderIsDistinct() {
        val store = store("primary:Music/Gone", listOf(treeUri("primary:Music/Gone")))
        assertEquals(-MUSIC_FOLDER_ERROR_MISSING_FOLDER, store.createFile("a.tmp").toInt())
    }

    /** A provider that gives a new file another name is refused and the file removed. */
    @Test(timeout = 60_000)
    fun providerThatRenamesACreatedFileIsRefusedAndTheFileRemoved() {
        provider.renamedOnCreate = "other.tmp"
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        assertEquals(-MUSIC_FOLDER_ERROR_RENAMED_FILE, store.createFile("asked.tmp").toInt())
        assertTrue(provider.documents.values.none { it.name == "other.tmp" })
    }

    /** Renaming over an existing name does not replace it. */
    @Test(timeout = 60_000)
    fun renameOverAnExistingFileFailsAndLeavesIt() {
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        val first = store.createFile("a.tmp")
        assertTrue(first >= 0)
        ParcelFileDescriptor.adoptFd(first.toInt()).close()
        val second = store.createFile("b.tmp")
        assertTrue(second >= 0)
        ParcelFileDescriptor.adoptFd(second.toInt()).close()
        assertEquals(MUSIC_FOLDER_ERROR_ALREADY_EXISTS, store.renameFile("a.tmp", "b.tmp"))
        assertTrue(provider.documents.values.any { it.name == "a.tmp" })
        assertTrue(provider.documents.values.any { it.name == "b.tmp" })
    }

    /** The provider's own words holding folder names never reach the log. */
    @Test(timeout = 60_000)
    fun providerWordsStayOutOfLogs() {
        provider.queryFailure = FileNotFoundException("No root for secret-artist-name")
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        store.list()
        assertTrue(ShadowLog.getLogs().none { log -> log.msg?.contains("secret-artist-name") == true })
    }

    /** A hanging provider blocks its caller only, leaving another thread running. */
    @Test(timeout = 60_000)
    fun aHangingProviderConfinesItsWaitToOneThread() {
        val store = store("primary:Music", listOf(treeUri("primary:Music")))
        provider.hangLatch = CountDownLatch(1)
        provider.entered = CountDownLatch(1)
        val worker = Thread { store.list() }
        worker.start()
        assertTrue(provider.entered!!.await(5, TimeUnit.SECONDS))
        assertTrue("the main test thread keeps running", worker.isAlive)
        provider.hangLatch!!.countDown()
        worker.join(5_000)
        assertTrue("the call finishes after the provider answers", !worker.isAlive)
    }

    /** A remembered folder is used even when no persisted grant lists it. */
    @Test(timeout = 60_000)
    fun rememberedFolderIsKeptSeparateFromGrants() {
        LibraryRoot.save(application, treeUri("primary:Music/Artist"))
        assertEquals(treeUri("primary:Music/Artist"), LibraryRoot.rememberedRoot(application))
    }
}
