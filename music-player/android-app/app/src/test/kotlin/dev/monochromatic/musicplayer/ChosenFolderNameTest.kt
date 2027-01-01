// Cases for what a chosen folder is called: by the name its provider gives it, not by its document id.
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.ComponentName
import android.content.Intent
import android.content.pm.ProviderInfo
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import androidx.compose.runtime.State
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import java.util.concurrent.CountDownLatch
import dev.probe.files.ProbeProvider
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController

/** Authority the test documents provider answers under. */
private const val PROBE_AUTHORITY: String = "dev.probe.files.docs"

/** Authority of the stand-in that answers each case's own rows. */
private const val ANSWERING_AUTHORITY: String = "test.answering.documents"

/** Time limit of a provider call in the case of a provider that hangs. */
private const val SHORT_LIMIT_MS: Long = 200L

/** Answers each folder query as the case sets it, and counts the queries. */
private class NamingProvider : ContentProvider() {
    /** What a query of the given columns answers. */
    var answer: (Array<out String>) -> Cursor? = { _ -> null }

    /** How many queries arrived. */
    var queries: Int = 0

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queries += 1
        return answer(projection.orEmpty())
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** One row holding [name] under the columns asked for. */
private fun rowNaming(name: String?): (Array<out String>) -> Cursor = { columns ->
    MatrixCursor(columns).apply { addRow(arrayOf<Any?>(name)) }
}

/** Longest one wait for the activity lasts. */
private const val SHOWN_WAIT_MS: Long = 10_000L

/** Pause between two looks at what the activity shows. */
private const val LOOK_PAUSE_MS: Long = 10L

/** Longest one case may take. */
private const val NAME_CASE_MS: Long = 60_000L

/** Pins the name of a chosen folder whose provider's ids are not for reading. */
@RunWith(RobolectricTestRunner::class)
class ChosenFolderNameTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(PROBE_AUTHORITY, "writable")

    private val release: CountDownLatch = CountDownLatch(1)

    /** A folder of the answering stand-in, whose id is a line of signs. */
    private val opaqueTree: Uri = DocumentsContract.buildTreeDocumentUri(ANSWERING_AUTHORITY, "d41d8cd98f")

    /** Registers the answering stand-in. */
    private fun answering(): NamingProvider =
        Robolectric.setupContentProvider(NamingProvider::class.java, ANSWERING_AUTHORITY)

    private val activities: MutableList<ActivityController<MainActivity>> = mutableListOf()

    @After
    fun putBack() {
        activities.forEach { activity -> activity.pause().stop().destroy() }
        release.countDown()
        LimitedProviderCalls.resetForTests()
        LibraryRoot.clear(app)
    }

    /** Registers the test documents provider and chooses its folder, grant held. */
    private fun chooseProbeFolder() {
        val provider = ProviderInfo().apply {
            authority = PROBE_AUTHORITY
            exported = true
            grantUriPermissions = true
            readPermission = "android.permission.MANAGE_DOCUMENTS"
            writePermission = "android.permission.MANAGE_DOCUMENTS"
        }
        Robolectric.buildContentProvider(ProbeProvider::class.java).create(provider)
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    /** Starts the player's activity and waits until it calls the chosen folder [expected]. */
    private fun startActivityAndAwaitName(expected: String?): String? {
        // No playback service in this case: the title over the starting player is what is looked at.
        shadowOf(app).declareComponentUnbindable(ComponentName(app, PlaybackService::class.java))
        val activity: ActivityController<MainActivity> = Robolectric.buildActivity(MainActivity::class.java)
        activity.create().start()
        activities.add(activity)
        return awaitShown(activity.get(), expected)
    }

    /** Lets the activity work until it calls the chosen folder [expected], and returns what it calls it then. */
    private fun awaitShown(activity: MainActivity, expected: String?): String? {
        // The name the title and the messages are drawn from is private to the activity.
        val field = MainActivity::class.java.getDeclaredField("heldFolderName\$delegate")
        field.isAccessible = true
        val name = field.get(activity) as State<*>
        val deadline: Long = System.nanoTime() + SHOWN_WAIT_MS * 1_000_000L
        while (name.value != expected && System.nanoTime() < deadline) {
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(LOOK_PAUSE_MS)
        }
        return name.value as String?
    }

    @Test(timeout = NAME_CASE_MS)
    fun theTitleCallsTheFolderByTheNameItsProviderGives() {
        chooseProbeFolder()
        assertEquals("Writable music", startActivityAndAwaitName("Writable music"))
    }

    @Test(timeout = NAME_CASE_MS)
    fun aFolderWhoseAccessWasTakenAwayKeepsItsName() {
        chooseProbeFolder()
        startActivityAndAwaitName("Writable music")
        app.contentResolver.releasePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        assertEquals("Writable music", nameOfFolderNotThere(app, "$tree/document/a"))
    }

    @Test(timeout = NAME_CASE_MS)
    fun aFolderPickedInTheActivityIsAskedForItsName() {
        answering().answer = rowNaming("Picked music")
        startActivityAndAwaitName(null)
        app.contentResolver.takePersistableUriPermission(opaqueTree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val activity: MainActivity = activities.last().get()
        val picked = MainActivity::class.java.getDeclaredMethod("onFolderChosen", Uri::class.java)
        picked.isAccessible = true
        picked.invoke(activity, opaqueTree)
        assertEquals("Picked music", awaitShown(activity, "Picked music"))
    }

    @Test(timeout = NAME_CASE_MS)
    fun theScreenSaysSelectedFolderWhileTheProviderIsSilentAndNeverTheId() {
        val provider: NamingProvider = answering()
        provider.answer = { columns ->
            release.await()
            rowNaming("Slow music")(columns)
        }
        LibraryRoot.save(app, opaqueTree)
        app.contentResolver.takePersistableUriPermission(opaqueTree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        assertEquals("Selected folder", startActivityAndAwaitName("Selected folder"))
        release.countDown()
        assertEquals("Slow music", awaitShown(activities.last().get(), "Slow music"))
    }

    @Test(timeout = NAME_CASE_MS)
    fun aNameChangedAtTheProviderShowsAtTheNextStart() {
        val provider: NamingProvider = answering()
        provider.answer = rowNaming("Old name")
        LibraryRoot.save(app, opaqueTree)
        app.contentResolver.takePersistableUriPermission(opaqueTree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        assertEquals("Old name", startActivityAndAwaitName("Old name"))
        provider.answer = rowNaming("New name")
        val activity: ActivityController<MainActivity> = activities.last()
        activity.stop().start()
        assertEquals("New name", awaitShown(activity.get(), "New name"))
    }

    @Test(timeout = NAME_CASE_MS)
    fun aBlankNameOrARowWithoutANameFallsBackToTheId() {
        val provider: NamingProvider = answering()
        provider.answer = rowNaming("  ")
        assertEquals("d41d8cd98f", askedFolderNameOf(app, opaqueTree))
        provider.answer = rowNaming(null)
        assertEquals("d41d8cd98f", askedFolderNameOf(app, opaqueTree))
        provider.answer = { _ -> MatrixCursor(arrayOf("document_id")).apply { addRow(arrayOf<Any?>("d41d8cd98f")) } }
        assertEquals("d41d8cd98f", askedFolderNameOf(app, opaqueTree))
    }

    @Test(timeout = NAME_CASE_MS)
    fun aFolderThatGivesNoAnswerKeepsTheNameHeardBefore() {
        val provider: NamingProvider = answering()
        // Nothing heard yet: no row, no cursor and a refusal all leave the folder unnamed.
        provider.answer = { columns -> MatrixCursor(columns) }
        assertEquals("Selected folder", askedFolderNameOf(app, opaqueTree))
        assertNull(LibraryRoot.keptFolderName(app, opaqueTree))
        provider.answer = rowNaming("Cloud music")
        assertEquals("Cloud music", askedFolderNameOf(app, opaqueTree))
        provider.answer = { columns -> MatrixCursor(columns) }
        assertEquals("Cloud music", askedFolderNameOf(app, opaqueTree))
        provider.answer = { _ -> null }
        assertEquals("Cloud music", askedFolderNameOf(app, opaqueTree))
        provider.answer = { _ -> throw SecurityException("refused") }
        assertEquals("Cloud music", askedFolderNameOf(app, opaqueTree))
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        provider.answer = { columns ->
            release.await()
            MatrixCursor(columns)
        }
        assertEquals("Cloud music", askedFolderNameOf(app, opaqueTree))
    }

    @Test(timeout = NAME_CASE_MS)
    fun thePhonesOwnStorageIsNotAsked() {
        val provider: NamingProvider =
            Robolectric.setupContentProvider(NamingProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        provider.answer = rowNaming("0")
        val top: Uri = DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, "primary:")
        assertEquals("Internal storage", askedFolderNameOf(app, top))
        assertEquals(0, provider.queries)
    }

    @Test(timeout = NAME_CASE_MS)
    fun anotherChosenFolderDoesNotGetTheNameOfTheOneBefore() {
        val other: Uri = DocumentsContract.buildTreeDocumentUri(ANSWERING_AUTHORITY, "0cc175b9c0")
        LibraryRoot.save(app, opaqueTree)
        LibraryRoot.keepFolderName(app, opaqueTree, "First")
        LibraryRoot.save(app, other)
        assertEquals("Selected folder", shownFolderNameOf(app, other))
        assertNull(LibraryRoot.keptFolderName(app, opaqueTree))
        // An answer about the first folder that comes late is kept under the first folder alone.
        LibraryRoot.keepFolderName(app, opaqueTree, "First")
        assertEquals("Selected folder", shownFolderNameOf(app, other))
    }
}
