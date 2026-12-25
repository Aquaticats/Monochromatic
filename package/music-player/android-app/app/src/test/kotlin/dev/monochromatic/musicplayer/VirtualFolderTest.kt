// Songs opened from outside that lie in no one given folder (decision D171): one page named "Opened songs",
// folder names in the supporting line only where a provider told them, a refresh that asks each song once,
// trash only where Undo can bring the song back, levels in the private cache, and the folder rules that do not apply.
package dev.monochromatic.musicplayer

// What:     `Application` is the running app.
// Why:      providers, grants and settings belong to it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the process
// ```
import android.app.Application
// What:     `ContentProvider` is the base class of a data provider.
// Why:      the counting provider answers refresh questions.
//
// In TS you'd write (pseudocode):
// ```ts
// // an HTTP server that answers content: addresses
// ```
import android.content.ContentProvider
// What:     `ContentValues` is the record the provider base class asks for.
// Why:      the base class declares insert and update with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Record<string, unknown>
// ```
import android.content.ContentValues
// What:     `Intent` carries grant flags.
// Why:      a folder grant is taken with its read and write flags.
//
// In TS you'd write (pseudocode):
// ```ts
// // const READ = 1;
// ```
import android.content.Intent
// What:     `ProviderInfo` names one provider to the package manager.
// Why:      the stand-in is made known as a documents provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // type ProviderInfo = { authority: string };
// ```
import android.content.pm.ProviderInfo
// What:     `ResolveInfo` is one answer to who handles an intent.
// Why:      Android asks it to tell a document address.
//
// In TS you'd write (pseudocode):
// ```ts
// // type ResolveInfo = { providerInfo: ProviderInfo };
// ```
import android.content.pm.ResolveInfo
// What:     `Cursor` is a table of rows a provider answers with.
// Why:      the counting provider returns one.
//
// In TS you'd write (pseudocode):
// ```ts
// // type Cursor = unknown[][];
// ```
import android.database.Cursor
// What:     `MatrixCursor` is a cursor built from arrays in memory.
// Why:      the answers are made of it.
//
// In TS you'd write (pseudocode):
// ```ts
// // const rows: unknown[][] = [];
// ```
import android.database.MatrixCursor
// What:     `Uri` is a parsed address.
// Why:      songs and folders are named by addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// // URL
// ```
import android.net.Uri
// What:     `DocumentsContract` builds and reads document addresses.
// Why:      tree and document addresses are built with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // const url = build(authority, id);
// ```
import android.provider.DocumentsContract
// What:     `OpenableColumns` names the display-name column.
// Why:      the counting provider answers that column.
//
// In TS you'd write (pseudocode):
// ```ts
// // const DISPLAY_NAME = "_display_name";
// ```
import android.provider.OpenableColumns
// What:     `ApplicationProvider` gives a test the running app.
// Why:      the code under test takes it.
//
// In TS you'd write (pseudocode):
// ```ts
// // const app = getApp();
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `DEFAULT_TRACK_TEMPLATE` is the default supporting line.
// Why:      the supporting-line case draws rows with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { DEFAULT_TRACK_TEMPLATE } from "./core/TrackTemplate";
// ```
import dev.monochromatic.musicplayer.core.DEFAULT_TRACK_TEMPLATE
// What:     `TrackRowLineSource` computes each row's supporting line on demand.
// Why:      the opened rows' folder names are read through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { TrackRowLineSource } from "./core/TrackRowLineSource";
// ```
import dev.monochromatic.musicplayer.core.TrackRowLineSource
// What:     `runBlocking` waits for async code in a test.
// Why:      an opening and a refresh are async.
//
// In TS you'd write (pseudocode):
// ```ts
// // await opening.open(addresses);
// ```
import kotlinx.coroutines.runBlocking
// What:     `CoroutineScope` starts background work.
// Why:      the first-song case runs an opening while a provider question is held.
//
// In TS you'd write (pseudocode):
// ```ts
// // void someAsync()
// ```
import kotlinx.coroutines.CoroutineScope
// What:     `Dispatchers` names the thread pools a coroutine runs on.
// Why:      the held opening runs off the test's main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a worker pool.
// ```
import kotlinx.coroutines.Dispatchers
// What:     `launch` starts a coroutine without waiting for it.
// Why:      the test releases the provider question after seeing the first song play.
//
// In TS you'd write (pseudocode):
// ```ts
// // void someAsync()
// ```
import kotlinx.coroutines.launch
// What:     `After` marks cleanup after a test.
// Why:      process-wide test state is put back.
//
// In TS you'd write (pseudocode):
// ```ts
// // afterEach(() => {});
// ```
import org.junit.After
// What:     `assertEquals` fails when two values differ.
// Why:      expected answers are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(a).toEqual(b);
// ```
import org.junit.Assert.assertEquals
// What:     `assertFalse` fails when a value is true.
// Why:      absent offers are checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBe(false);
// ```
import org.junit.Assert.assertFalse
// What:     `assertNull` fails when a value is not null.
// Why:      absent folders are checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull
// What:     `assertTrue` fails when a value is false.
// Why:      what must hold is checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(x).toBe(true);
// ```
import org.junit.Assert.assertTrue
// What:     `Before` marks setup before each test.
// Why:      each test starts from the same providers and grants.
//
// In TS you'd write (pseudocode):
// ```ts
// // beforeEach(() => {});
// ```
import org.junit.Before
// What:     `Test` marks a test.
// Why:      the runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// // it("...", () => {});
// ```
import org.junit.Test
// What:     `RunWith` names the runner of a test class.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.junit.runner.RunWith
// What:     `CountDownLatch` is a gate one thread opens and another waits on.
// Why:      the first-song case waits for the held provider question and releases it.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: a Promise resolved elsewhere.
// ```
import java.util.concurrent.CountDownLatch
// What:     `TimeUnit` gives the unit of a bounded wait.
// Why:      the wait for the held question has a limit.
//
// In TS you'd write (pseudocode):
// ```ts
// // // Built in: milliseconds.
// ```
import java.util.concurrent.TimeUnit
// What:     `Robolectric` sets up Android providers on the JVM.
// Why:      the stand-in provider is registered through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // // jsdom, for Android
// ```
import org.robolectric.Robolectric
// What:     `RobolectricTestRunner` runs Android code on the computer.
// Why:      named in `@RunWith`.
//
// In TS you'd write (pseudocode):
// ```ts
// // // vitest environment
// ```
import org.robolectric.RobolectricTestRunner
// What:     `Shadows` reaches Robolectric's stand-ins.
// Why:      the provider is made known to the package manager through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // vi.mocked(x)
// ```
import org.robolectric.Shadows

private const val AUTHORITY: String = "com.android.externalstorage.documents"
private const val COUNT_AUTHORITY: String = "test.counting.documents"
private const val QUESTION_LIMIT_MS: Long = 50L
private val REFRESH_COUNTS: List<Int> = listOf(1, 100, 5_000)

/** Provider that answers only "is this document present", counting every question. */
internal class VirtualFolderCountingProvider : ContentProvider() {
    /** Document ids that still exist. */
    val present: MutableSet<String> = LinkedHashSet()

    /** Questions asked so far. */
    var queries: Int = 0

    /** How long each answer takes; zero answers at once. */
    var answerDelayMs: Long = 0L

    /** Whether the provider answers no cursor at all, as one that died or refused. */
    var answerNull: Boolean = false

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queries += 1
        if (answerDelayMs > 0L) {
            Thread.sleep(answerDelayMs)
        }
        if (answerNull) {
            return null
        }
        val columns: Array<String> = projection?.map { column -> column }?.toTypedArray()
            ?: arrayOf(OpenableColumns.DISPLAY_NAME)
        val rows = MatrixCursor(columns)
        val id: String = uri.lastPathSegment.orEmpty()
        if (id in present) {
            rows.addRow(columns.map { column -> if (column == OpenableColumns.DISPLAY_NAME) "$id.flac" else "" })
        }
        return rows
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

/** Cases of the virtual folder of opened songs. */
@RunWith(RobolectricTestRunner::class)
class VirtualFolderTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val engine = FakeAudioEngine()
    private val controller = PlayerController(engine)
    private lateinit var provider: HandedSongsProvider
    private lateinit var counting: VirtualFolderCountingProvider

    private val opening = OutsideOpening(
        context = app,
        controller = controller,
        leaveOwnFolder = {},
        listed = {},
        registerLevels = {},
    )

    @Before
    fun setUp() {
        LimitedProviderCalls.resetForTests()
        MusicFolderMeasuring.resetForTests()
        TrackCacheMetadata.clear()
        provider = Robolectric.setupContentProvider(HandedSongsProvider::class.java, AUTHORITY)
        registerProvider(AUTHORITY)
        counting = Robolectric.setupContentProvider(VirtualFolderCountingProvider::class.java, COUNT_AUTHORITY)
        SessionStore.saveAutoPlayOnSelect(app, false)
        LibraryRoot.clear(app)
    }

    @After
    fun tearDown() {
        LimitedProviderCalls.resetForTests()
        MusicFolderMeasuring.resetForTests()
        TrackCacheMetadata.clear()
        LibraryRoot.clear(app)
    }

    private fun registerProvider(authority: String) {
        val info = ProviderInfo().apply {
            this.authority = authority
            packageName = "other.app"
            name = HandedSongsProvider::class.java.name
        }
        Shadows.shadowOf(app.packageManager).addResolveInfoForIntent(
            Intent(DocumentsContract.PROVIDER_INTERFACE),
            ResolveInfo().apply { providerInfo = info },
        )
    }

    private fun tree(id: String): Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, id)

    private fun document(id: String): Uri = DocumentsContract.buildDocumentUri(AUTHORITY, id)

    private fun grant(id: String, write: Boolean = false) {
        var flags: Int = Intent.FLAG_GRANT_READ_URI_PERMISSION
        if (write) {
            flags = flags or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        }
        app.contentResolver.takePersistableUriPermission(tree(id), flags)
    }

    private fun open(vararg ids: String): Boolean =
        runBlocking { opening.open(ids.map { id -> document(id) }) }

    private fun shownPaths(): List<String> = controller.pathsSnapshot().sorted()

    private fun linesOfOpenedRows(): List<String?> {
        val names: Map<String, String> = controller.visit?.folderNames.orEmpty()
        val source = TrackRowLineSource.forPage(
            pageItems = controller.uiState.pageItems,
            template = DEFAULT_TRACK_TEMPLATE,
            measureOf = { null },
            folderNameAt = { index -> controller.uriAt(index)?.let { uri -> names[uri] } ?: "" },
        )
        return controller.uiState.pageItems.map { entry -> source.lineOf(entry.index) }
    }

    @Test(timeout = 20_000L)
    fun twoSongsWithOneNameFromTwoFoldersAreToldApartByTheirFolders() {
        provider.files["primary:Music/A/same.flac"] = "audio/flac"
        provider.files["primary:Books/B/same.flac"] = "audio/flac"
        grant("primary:Music")
        grant("primary:Books")
        LibraryRoot.save(app, tree("primary:Music"))
        assertTrue(open("primary:Music/A/same.flac", "primary:Books/B/same.flac"))
        assertEquals(listOf(OPENED_SONGS_NAME), controller.uiState.pageLabels)
        assertEquals(2, controller.urisSnapshot().size)
        assertEquals(setOf<String?>("A", "B"), linesOfOpenedRows().toSet())
        assertEquals("a virtual folder has no real folder", null, controller.visit?.folder)
        assertEquals("the chosen folder stays remembered", tree("primary:Music"), LibraryRoot.rememberedRoot(app))
        assertNull(controller.listedFolder())
        assertEquals("no folder was listed", 0, provider.listed)
    }

    @Test(timeout = 20_000L)
    fun aSongWhoseFolderIsUnknownShowsNoFolderInItsLine() {
        provider.files["primary:Lent/one/same.flac"] = "audio/flac"
        provider.files["primary:Lent/two/same.flac"] = "audio/flac"
        assertTrue(open("primary:Lent/one/same.flac", "primary:Lent/two/same.flac"))
        assertEquals(listOf(OPENED_SONGS_NAME), controller.uiState.pageLabels)
        assertTrue("a lent song told no folder", controller.visit?.folderNames.isNullOrEmpty())
        assertTrue(linesOfOpenedRows().all { line -> line == null })
        assertEquals(listOf("$OPENED_SONGS_NAME/same.flac", "$OPENED_SONGS_NAME/same.flac"), shownPaths())
    }

    @Test(timeout = 20_000L)
    fun openedSongsOfDifferentLettersMakeOnePage() {
        provider.files["primary:Download/Apple.flac"] = "audio/flac"
        provider.files["primary:Download/Zebra.flac"] = "audio/flac"
        provider.files["primary:Download/1.flac"] = "audio/flac"
        assertTrue(open("primary:Download/Apple.flac", "primary:Download/Zebra.flac", "primary:Download/1.flac"))
        assertEquals(listOf(OPENED_SONGS_NAME), controller.uiState.pageLabels)
    }

    @Test(timeout = 20_000L)
    fun aSongThatComesBackComesBackThroughRefreshBecauseTheOpenedListStays() {
        provider.files["primary:Download/one.flac"] = "audio/flac"
        provider.files["primary:Download/two.flac"] = "audio/flac"
        assertTrue(open("primary:Download/one.flac", "primary:Download/two.flac"))
        provider.files.remove("primary:Download/two.flac")
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/one.flac"), shownPaths())
        provider.files["primary:Download/two.flac"] = "audio/flac"
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/one.flac", "$OPENED_SONGS_NAME/two.flac"), shownPaths())
    }

    @Test(timeout = 20_000L)
    fun twoWritableGivenFoldersEachOfferTrashForItsOwnSong() {
        provider.files["primary:Music/A/one.flac"] = "audio/flac"
        provider.files["primary:Books/B/two.flac"] = "audio/flac"
        grant("primary:Music", write = true)
        grant("primary:Books", write = true)
        assertTrue(open("primary:Music/A/one.flac", "primary:Books/B/two.flac"))
        assertEquals(listOf("Opened songs"), controller.uiState.pageLabels)
        assertTrue(trashOfferedInVisit(app, controller, controller.uriAt(0)!!))
        assertTrue(trashOfferedInVisit(app, controller, controller.uriAt(1)!!))
        assertEquals(
            dev.monochromatic.musicplayer.core.TrashRoute.SAF_DELETE_WITH_COPY_BACK,
            trashRouteForVisit(app, controller.uriAt(0)!!),
        )
        assertEquals(
            dev.monochromatic.musicplayer.core.TrashRoute.SAF_DELETE_WITH_COPY_BACK,
            trashRouteForVisit(app, controller.uriAt(1)!!),
        )
    }

    @Test(timeout = 20_000L)
    fun aLentSongAndAGivenSongTogetherKeepTheirOwnTrashOffer() {
        provider.files["primary:Music/A/given.flac"] = "audio/flac"
        provider.files["primary:Lent/lent.flac"] = "audio/flac"
        grant("primary:Music", write = true)
        LibraryRoot.save(app, tree("primary:Music"))
        assertTrue(open("primary:Music/A/given.flac", "primary:Lent/lent.flac"))
        val givenUri: String = controller.uriAt(0)!!
        val lentUri: String = controller.uriAt(1)!!
        assertTrue("a given writable folder offers trash", trashOfferedInVisit(app, controller, givenUri))
        assertFalse("a lent song offers no trash", trashOfferedInVisit(app, controller, lentUri))
        assertEquals(listOf("Opened songs"), controller.uiState.pageLabels)
    }

    @Test(timeout = 90_000L)
    fun aRefreshAsksEachOpenedSongOnceForOneHundredAndFiveThousand() {
        for (count in REFRESH_COUNTS) {
            counting.present.clear()
            counting.queries = 0
            val opened: List<OutsideSong> = (0 until count).map { index ->
                val id = "song-$index"
                counting.present.add(id)
                OutsideSong(
                    playAddress = Uri.parse("content://$COUNT_AUTHORITY/document/$id"),
                    name = "$id.flac",
                    trees = emptyList(),
                    documentId = null,
                )
            }
            val fresh = PlayerController(FakeAudioEngine())
            fresh.visit = OutsideVisit(name = OPENED_SONGS_NAME, opened = opened)
            assertTrue(runBlocking { relistVisit(app, fresh) {} })
            assertEquals("questions for $count songs", count, counting.queries)
            assertEquals("shown songs for $count songs", count, fresh.urisSnapshot().size)
        }
    }

    @Test(timeout = 20_000L)
    fun aRefreshDropsAGoneSongAndThePlayingOneGoesOn() {
        provider.files["primary:Download/one.flac"] = "audio/flac"
        provider.files["primary:Download/two.flac"] = "audio/flac"
        SessionStore.saveAutoPlayOnSelect(app, true)
        assertTrue(open("primary:Download/one.flac", "primary:Download/two.flac"))
        val playing: String = engine.loadedUri!!
        val loads: Int = engine.loadCount
        provider.files.remove("primary:Download/two.flac")
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/one.flac"), shownPaths())
        assertEquals(playing, engine.loadedUri)
        assertEquals(loads, engine.loadCount)
        assertTrue(engine.playWhenReadyValue)
    }

    @Test(timeout = 20_000L)
    fun aProviderThatDoesNotAnswerDropsNothing() {
        counting.present.add("silent")
        counting.answerDelayMs = 500L
        LimitedProviderCalls.limitMs = QUESTION_LIMIT_MS
        val song = OutsideSong(
            playAddress = Uri.parse("content://$COUNT_AUTHORITY/document/silent"),
            name = "silent.flac",
            trees = emptyList(),
            documentId = null,
        )
        controller.visit = OutsideVisit(name = OPENED_SONGS_NAME, opened = listOf(song))
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/silent.flac"), shownPaths())
    }

    @Test(timeout = 20_000L)
    fun aProviderThatReturnsNoCursorAtAllDropsNothing() {
        counting.present.add("null-answer")
        counting.answerNull = true
        val song = OutsideSong(
            playAddress = Uri.parse("content://$COUNT_AUTHORITY/document/null-answer"),
            name = "null-answer.flac",
            trees = emptyList(),
            documentId = null,
        )
        controller.visit = OutsideVisit(name = OPENED_SONGS_NAME, opened = listOf(song))
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/null-answer.flac"), shownPaths())
    }

    @Test(timeout = 20_000L)
    fun theFirstSongPlaysWhileALaterSongsProviderQuestionIsHeld() {
        provider.files["primary:Music/A/same.flac"] = "audio/flac"
        provider.files["primary:Books/B/same.flac"] = "audio/flac"
        grant("primary:Music")
        grant("primary:Books")
        SessionStore.saveAutoPlayOnSelect(app, true)
        val arrived = CountDownLatch(1)
        val released = CountDownLatch(1)
        provider.heldId = "primary:Books/B"
        provider.arrived = arrived
        provider.released = released
        val job = CoroutineScope(Dispatchers.Default).launch {
            opening.open(listOf(document("primary:Music/A/same.flac"), document("primary:Books/B/same.flac")))
        }
        assertTrue("the later provider question is reached", arrived.await(5, TimeUnit.SECONDS))
        assertTrue("the first song already plays", engine.loadedUri?.contains("Music") == true)
        assertTrue(engine.playWhenReadyValue)
        released.countDown()
        runBlocking { job.join() }
        assertTrue("the later folder name still arrives", controller.visit?.folderNames?.values?.contains("B") == true)
    }

    @Test(timeout = 20_000L)
    fun levelsAreKeyedByNameAndFoundUnderAnotherAddressAndTheChosenFolderIsUntouched() {
        provider.files["primary:Music/A/same.flac"] = "audio/flac"
        provider.files["primary:Books/B/same.flac"] = "audio/flac"
        grant("primary:Music")
        grant("primary:Books")
        LibraryRoot.save(app, tree("primary:Music"))
        assertTrue(open("primary:Music/A/same.flac", "primary:Books/B/same.flac"))
        val first: TrackFingerprint.CacheMeta = requireNotNull(
            runBlocking { TrackFingerprint.metaOf(app, Uri.parse(controller.uriAt(0))) },
        )
        val second: TrackFingerprint.CacheMeta = requireNotNull(
            runBlocking { TrackFingerprint.metaOf(app, Uri.parse(controller.uriAt(1))) },
        )
        assertEquals("the same file has one cache record under both addresses", first, second)
        assertEquals("same.flac", first.name)
        assertEquals("no folder key", "", first.folder)
        assertEquals("the private cache unit", PRIVATE_CACHE_UNIT, first.unit)
        assertEquals(0L, first.mtimeNs % 1_000_000_000L)
        assertNull(
            "the given folder rule does not apply during a visit",
            MusicFolderMeasuring.folderOf(app, controller.uriAt(0)!!),
        )
        assertFalse(MusicFolderPrivateViews.holdBack(app, controller.libraryTracks()))
        /** A song of the person's own chosen folder that is not an opened song. */
        val normal: String = "${tree("primary:Music")}/document/primary%3AMusic%2FA%2Fnormal.flac"
        assertEquals(
            "the person's own folder still answers for its own songs",
            tree("primary:Music").toString(),
            MusicFolderMeasuring.folderOf(app, normal),
        )
        assertEquals(tree("primary:Music"), LibraryRoot.rememberedRoot(app))
    }
}
