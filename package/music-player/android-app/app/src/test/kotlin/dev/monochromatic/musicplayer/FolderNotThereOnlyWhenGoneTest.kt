// Cases of which answer of a folder's provider makes the folder the reason a track would not open.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the probe is internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the app's context.
// Why:      the grant and the chosen folder need one.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = {};
// ```
import android.app.Application
// What:     `ContentProvider` is another app answering queries.
// Why:      the cases stand in for one that hangs or refuses.
//
// In TS you'd write (pseudocode):
// ```ts
// class Provider { query() {} }
// ```
import android.content.ContentProvider
// What:     `ContentValues` is a row to write.
// Why:      the provider must declare methods that take it.
//
// In TS you'd write (pseudocode):
// ```ts
// type Values = Record<string, unknown>;
// ```
import android.content.ContentValues
// What:     `Intent` holds the flag of a read grant.
// Why:      the app asks only a folder it holds a grant for.
//
// In TS you'd write (pseudocode):
// ```ts
// // a permission flag
// ```
import android.content.Intent
// What:     `Cursor` is the rows a query answers with.
// Why:      the provider returns one.
//
// In TS you'd write (pseudocode):
// ```ts
// type Rows = unknown[];
// ```
import android.database.Cursor
// What:     `MatrixCursor` is rows built in memory.
// Why:      a folder that is there or gone is one row or none.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows: unknown[] = [];
// ```
import android.database.MatrixCursor
// What:     `Uri` is an address.
// Why:      the folder and the track have one.
//
// In TS you'd write (pseudocode):
// ```ts
// new URL(text);
// ```
import android.net.Uri
// What:     `DocumentsContract` builds the addresses of folders.
// Why:      the chosen folder is named by such an address.
//
// In TS you'd write (pseudocode):
// ```ts
// const tree = treeUri(authority, id);
// ```
import android.provider.DocumentsContract
// What:     `ApplicationProvider` hands out the test application.
// Why:      the cases need a context.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = testApplication();
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `CountDownLatch` is a gate that opens once.
// Why:      the hanging query waits at it until the case is over.
//
// In TS you'd write (pseudocode):
// ```ts
// const gate = Promise.withResolvers();
// ```
import java.util.concurrent.CountDownLatch
// What:     `After` runs after each case.
// Why:      the time limit is put back.
//
// In TS you'd write (pseudocode):
// ```ts
// afterEach(() => {});
// ```
import org.junit.After
// What:     `assertEquals` compares what was expected with what came.
// Why:      one case expects the name.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
// What:     `assertNull` checks that there is nothing.
// Why:      the other cases expect no folder to be blamed.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(value).toBeNull();
// ```
import org.junit.Assert.assertNull
// What:     `Before` runs before each case.
// Why:      each case chooses the folder anew.
//
// In TS you'd write (pseudocode):
// ```ts
// beforeEach(() => {});
// ```
import org.junit.Before
// What:     `Test` marks each method as a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test
// What:     `RunWith` picks what runs the class.
// Why:      Android classes need the simulated Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith
// What:     `Robolectric` installs a provider into the simulated Android.
// Why:      the app's queries reach the stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// registerProvider(authority, provider);
// ```
import org.robolectric.Robolectric
// What:     `RobolectricTestRunner` simulates Android on this machine.
// Why:      content queries work without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment
// ```
import org.robolectric.RobolectricTestRunner

/** Authority of the stand-in provider. */
private const val PROBE_AUTHORITY: String = "test.probe.documents"

/** Longest one case may take; a probe that waits for the hanging provider runs into it. */
private const val PROBE_CASE_MS: Long = 10_000L

/** Time limit of a provider call inside the cases. */
private const val PROBE_LIMIT_MS: Long = 200L

/** Answers each folder query as the case sets it. */
private class AnsweringProvider : ContentProvider() {
    // What:     `lateinit var` is a field assigned after construction, like `answer!: () => Cursor`.
    // Why:      each case says how the provider behaves.
    lateinit var answer: (Array<out String>) -> Cursor

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor = answer(projection.orEmpty())

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Pins that only a folder that is gone is named as the reason. */
@RunWith(RobolectricTestRunner::class)
class FolderNotThereOnlyWhenGoneTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(PROBE_AUTHORITY, "music:Card Album")

    private val release: CountDownLatch = CountDownLatch(1)

    private lateinit var provider: AnsweringProvider

    private fun named(): String? = nameOfFolderNotThere(app, "$tree/document/a")

    @Before
    fun prepare() {
        provider = Robolectric.setupContentProvider(AnsweringProvider::class.java, PROBE_AUTHORITY)
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        LimitedProviderCalls.limitMs = PROBE_LIMIT_MS
    }

    @After
    fun putBack() {
        release.countDown()
        LimitedProviderCalls.resetForTests()
        LibraryRoot.clear(app)
    }

    @Test(timeout = PROBE_CASE_MS)
    fun aProviderThatHangsCostsTheLimitAndBlamesNoFolder() {
        provider.answer = { columns ->
            release.await()
            MatrixCursor(columns)
        }
        assertNull(named())
        // The next failure does not wait again for the same unanswered folder.
        assertNull(named())
    }

    @Test(timeout = PROBE_CASE_MS)
    fun aProviderThatGivesNoAnswerBlamesNoFolder() {
        provider.answer = { _ -> throw IllegalStateException("busy") }
        assertNull(named())
    }

    @Test(timeout = PROBE_CASE_MS)
    fun aProviderThatRefusesBlamesNoFolder() {
        provider.answer = { _ -> throw SecurityException("refused") }
        assertNull(named())
    }

    @Test(timeout = PROBE_CASE_MS)
    fun aFolderThatIsGoneIsNamed() {
        provider.answer = { columns -> MatrixCursor(columns) }
        // The provider's name for the folder, as kept while the folder was there.
        LibraryRoot.keepFolderName(app, tree, "Albums on the card")
        assertEquals("Albums on the card", named())
    }
}
