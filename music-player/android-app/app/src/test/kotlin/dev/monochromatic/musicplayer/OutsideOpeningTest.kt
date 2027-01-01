// Songs opened from outside (decision D171), from the handed address to what the player lists, sounds and saves.
// The documents provider is a stand-in; see HandedSongsProvider.
// What:     `package` names the folder of code this file belongs to.
// Why:      The test sits beside the code it tests.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the running app.
// Why:      The providers, grants and settings belong to it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the process
// ```
import android.app.Application

// What:     Holds the grant flags.
// Why:      A folder grant is taken as the picker takes it.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ = 1;
// ```
import android.content.Intent

// What:     What Android knows of a provider.
// Why:      The stand-in is made known as a documents provider.
//
// In TS you'd write (pseudocode):
// ```ts
// type ProviderInfo = { authority: string };
// ```
import android.content.pm.ProviderInfo

// What:     One answer to "who handles this intent".
// Why:      Android asks it to tell a document address.
//
// In TS you'd write (pseudocode):
// ```ts
// type ResolveInfo = { providerInfo: ProviderInfo };
// ```
import android.content.pm.ResolveInfo

// What:     A parsed address.
// Why:      Songs are named by addresses.
//
// In TS you'd write (pseudocode):
// ```ts
// URL
// ```
import android.net.Uri

// What:     Builds document and tree addresses.
// Why:      The handed and expected addresses are built with it.
//
// In TS you'd write (pseudocode):
// ```ts
// const url = build(authority, id);
// ```
import android.provider.DocumentsContract

// What:     Gives a test the running app.
// Why:      The code under test takes it.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = getApp();
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `PlaybackMode` is the persisted playback setting the visit save still keeps.
// Why:      The visit test changes it and checks that the saved track and position stay.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "./core/PlaybackMode";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `runBlocking` runs async code and waits for it.
// Why:      A test is a plain function and an opening is async.
//
// In TS you'd write (pseudocode):
// ```ts
// await opening.open(addresses);
// ```
import kotlinx.coroutines.runBlocking

// What:     Fails when two values differ.
// Why:      Expected answers are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(a).toEqual(b);
// ```
import org.junit.Assert.assertEquals

// What:     Fails when a value is true.
// Why:      For what must not happen.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBe(false);
// ```
import org.junit.Assert.assertFalse

// What:     Fails when a value is not null.
// Why:      For what must be absent.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull

// What:     Fails when a value is false.
// Why:      For what must hold.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBe(true);
// ```
import org.junit.Assert.assertTrue

// What:     `@Before` marks what runs before each test.
// Why:      Each test starts from the same grants.
//
// In TS you'd write (pseudocode):
// ```ts
// beforeEach(() => {});
// ```
import org.junit.Before

// What:     `@Test` marks a test.
// Why:      The runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// it("...", () => {});
// ```
import org.junit.Test

// What:     Names the runner of a test class.
// Why:      Android classes need the Robolectric runner.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.junit.runner.RunWith

// What:     Robolectric runs Android code on the computer that builds.
// Why:      It registers the stand-in provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.Robolectric

// What:     The Robolectric runner.
// Why:      Named in `@RunWith`.
//
// In TS you'd write (pseudocode):
// ```ts
// // vitest environment
// ```
import org.robolectric.RobolectricTestRunner

// What:     Gives the test a handle on a faked part of Android.
// Why:      The provider is made known through it.
//
// In TS you'd write (pseudocode):
// ```ts
// vi.mocked(x)
// ```
import org.robolectric.Shadows

/**
 * What:     The stand-in provider's authority.
 * Why:      Addresses are built with it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const AUTHORITY = "test.handed.documents";
 * ```
 */
private const val AUTHORITY: String = "test.handed.documents"

/**
 * What:     The tests of one opening each. `lateinit` fields are filled before each test.
 * Why:      Each rule of the opening has a test.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("opening songs from outside", () => {});
 * ```
 */
@RunWith(RobolectricTestRunner::class)
class OutsideOpeningTest {
    /** The running app. */
    private val app: Application = ApplicationProvider.getApplicationContext()

    /** The stand-in audio engine of this test. */
    private val engine = FakeAudioEngine()

    /** The player under test. */
    private val controller = PlayerController(engine)

    /** The stand-in documents provider. */
    private lateinit var provider: HandedSongsProvider

    /** How often the person's own folder was left. */
    private var left: Int = 0

    /** The opening under test. */
    private val opening = OutsideOpening(
        context = app,
        controller = controller,
        leaveOwnFolder = { left += 1 },
        listed = {},
    )

    /** Registers the provider with a few songs and grants the chosen folder. */
    @Before
    fun aProviderAndAChosenFolder() {
        LimitedProviderCalls.resetForTests()
        provider = Robolectric.setupContentProvider(HandedSongsProvider::class.java, AUTHORITY)
        val info = ProviderInfo().apply {
            authority = AUTHORITY
            packageName = "other.app"
            name = HandedSongsProvider::class.java.name
        }
        Shadows.shadowOf(app.packageManager).addResolveInfoForIntent(
            Intent(DocumentsContract.PROVIDER_INTERFACE),
            ResolveInfo().apply { providerInfo = info },
        )
        for (id in listOf("Music/probe/one.flac", "Music/probe/two.flac", "Music/probe/sub/deep.flac",
            "Music/other/three.flac", "Download/four.flac", "Download/zebra.flac",
            "Books/five.flac")) {
            provider.files["primary:$id"] = "audio/flac"
        }
        provider.files["primary:Music/probe/notes.txt"] = "text/plain"
        grant("primary:Music")
        LibraryRoot.save(app, tree("primary:Music"))
        SessionStore.saveAutoPlayOnSelect(app, true)
    }

    /** One song: its own folder is listed, and it sounds. */
    @Test
    fun aSongInAGivenFolderOpensThatFolderAndSounds() {
        assertTrue(open("primary:Music/probe/two.flac"))
        assertEquals(underTree("primary:Music", "primary:Music/probe/two.flac"), engine.loadedUri)
        assertTrue(engine.playWhenReadyValue)
        assertEquals("probe", controller.visit?.name)
        assertEquals("primary:Music/probe", controller.visit?.folder?.documentId)
        assertEquals(listOf("one.flac", "sub/deep.flac", "two.flac"), shownPaths())
        assertEquals(underTree("primary:Music", "primary:Music/probe"), controller.listedFolder())
        assertEquals(engine.loadedUri, selectedUri())
        assertEquals(1, left)
    }

    /** With "Auto-play on select" off, the song is selected and silent. */
    @Test
    fun withAutoPlayOffTheSongIsOnlySelected() {
        SessionStore.saveAutoPlayOnSelect(app, false)
        open("primary:Music/probe/two.flac")
        assertFalse(engine.playWhenReadyValue)
        assertEquals(underTree("primary:Music", "primary:Music/probe/two.flac"), selectedUri())
    }

    /** Several songs: the deepest folder holding all of them, the first one selected. */
    @Test
    fun severalSongsOpenTheDeepestFolderThatHoldsThemAll() {
        open("primary:Music/probe/sub/deep.flac", "primary:Music/other/three.flac")
        assertEquals(tree("primary:Music").toString(), controller.listedFolder())
        assertEquals(underTree("primary:Music", "primary:Music/probe/sub/deep.flac"), selectedUri())
        assertEquals(4, controller.urisSnapshot().size)
    }

    /** The current song opened again is not started over, and a paused one goes on. */
    @Test
    fun theCurrentSongOpenedAgainGoesOn() {
        open("primary:Music/probe/one.flac")
        val loads: Int = engine.loadCount
        val listed: Int = provider.listed
        open("primary:Music/probe/one.flac")
        assertEquals(loads, engine.loadCount)
        assertEquals("a folder that is open is not read again", listed, provider.listed)
        engine.pause()
        open("primary:Music/probe/one.flac")
        assertEquals(loads, engine.loadCount)
        assertTrue(engine.playWhenReadyValue)
    }

    /** Another song of the open folder is selected without listing the folder again. */
    @Test
    fun aSongOfTheOpenFolderIsSelectedWithoutReadingItAgain() {
        open("primary:Music/probe/one.flac")
        val listed: Int = provider.listed
        open("primary:Music/probe/two.flac")
        assertEquals(listed, provider.listed)
        assertEquals(underTree("primary:Music", "primary:Music/probe/two.flac"), engine.loadedUri)
    }

    /** A song outside every given folder is listed alone, in a visit without a folder. */
    @Test
    fun aSongInNoGivenFolderPlaysAlone() {
        open("primary:Download/four.flac")
        assertEquals(document("primary:Download/four.flac").toString(), engine.loadedUri)
        assertEquals(OPENED_SONGS_NAME, controller.visit?.name)
        assertNull(controller.visit?.folder)
        assertEquals(listOf("$OPENED_SONGS_NAME/four.flac"), shownPaths())
        assertNull(controller.listedFolder())
    }

    /** Songs of two given folders have no real folder. */
    @Test
    fun songsOfTwoGivenFoldersAreListedAlone() {
        grant("primary:Books")
        open("primary:Music/probe/one.flac", "primary:Books/five.flac")
        assertEquals(listOf("$OPENED_SONGS_NAME/five.flac", "$OPENED_SONGS_NAME/one.flac"), shownPaths())
        assertEquals(underTree("primary:Music", "primary:Music/probe/one.flac"), selectedUri())
        assertEquals(OPENED_SONGS_NAME, controller.visit?.name)
        assertNull(controller.visit?.folder)
    }

    /** A provider that tells no paths, as one with opaque ids, has its folders searched. */
    @Test
    fun aProviderThatTellsNoPathHasItsFoldersSearched() {
        provider.tellsPaths = false
        open("primary:Music/probe/sub/deep.flac", "primary:Music/probe/one.flac")
        assertEquals(underTree("primary:Music", "primary:Music/probe"), controller.listedFolder())
    }

    /** Text, a file address and this app's own provider change nothing. */
    @Test
    fun anAddressThatIsNoSongOfAnotherAppChangesNothing() {
        val own: String = OutsideSongs.ownAuthorities(app).first()
        val opened: Boolean = runBlocking {
            opening.open(
                listOf(
                    document("primary:Music/probe/notes.txt"),
                    Uri.parse("file:///data/data/dev.monochromatic.musicplayer/files/one.flac"),
                    Uri.parse("content://$own/one.flac"),
                ),
            )
        }
        assertFalse(opened)
        assertNull(controller.visit)
        assertNull(engine.loadedUri)
        assertEquals(0, left)
    }

    /** A provider that never answers is given up on. */
    @Test(timeout = 30_000L)
    fun aSilentProviderIsGivenUpOn() {
        provider.silentMs = 5_000L
        LimitedProviderCalls.limitMs = 100L
        assertFalse(open("primary:Music/probe/one.flac"))
        LimitedProviderCalls.resetForTests()
    }

    /** During a visit the saved position stays; the playback mode is stored. */
    @Test
    fun aVisitLeavesTheSavedPlaceAsItWas() {
        SessionStore.save(app, SessionStore.read(app).session.copy(positionSecs = 42.0))
        controller.setPlaybackMode(PlaybackMode.REPEAT)
        assertFalse(savedSettingsOfVisit(app, controller))
        controller.visit = OutsideVisit(name = "probe")
        assertTrue(savedSettingsOfVisit(app, controller))
        assertEquals(42.0, SessionStore.read(app).session.positionSecs, 0.0)
        assertEquals(PlaybackMode.REPEAT, SessionStore.read(app).session.playbackMode)
    }

    /** A rescan during a visit lists the visited folder: a new song appears, and the playing one goes on. */
    @Test
    fun aVisitIsListedAgainFromItsOwnFolder() {
        assertFalse(runBlocking { relistVisit(app, controller) {} })
        open("primary:Music/probe/two.flac")
        val loads: Int = engine.loadCount
        provider.files["primary:Music/probe/new.flac"] = "audio/flac"
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("new.flac", "one.flac", "sub/deep.flac", "two.flac"), shownPaths())
        assertEquals(loads, engine.loadCount)
    }

    /** Songs without a folder form one queue: the next one follows, whatever letter its name begins with. */
    @Test
    fun songsWithoutAFolderPlayOneAfterAnother() {
        open("primary:Download/four.flac", "primary:Download/zebra.flac")
        controller.next()
        assertEquals(document("primary:Download/zebra.flac").toString(), engine.loadedUri)
    }

    /** Songs in no one folder stay as they are through a rescan. */
    @Test
    fun aVisitWithoutAFolderIsNotListedAgain() {
        open("primary:Download/four.flac")
        assertTrue(runBlocking { relistVisit(app, controller) {} })
        assertEquals(listOf("$OPENED_SONGS_NAME/four.flac"), shownPaths())
    }

    /** Takes the grant of a folder, as after the folder picker. */
    private fun grant(id: String) {
        app.contentResolver.takePersistableUriPermission(tree(id), Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }

    /** The tree address of a folder. */
    private fun tree(id: String): Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, id)

    /** The plain document address, as a file manager hands it over. */
    private fun document(id: String): Uri = DocumentsContract.buildDocumentUri(AUTHORITY, id)

    /** The document address under a granted tree. */
    private fun underTree(treeId: String, id: String): String =
        DocumentsContract.buildDocumentUriUsingTree(tree(treeId), id).toString()

    /** Opens documents. */
    private fun open(vararg ids: String): Boolean = runBlocking { opening.open(ids.map { id -> document(id) }) }

    /** The paths listed, sorted. */
    private fun shownPaths(): List<String> = controller.pathsSnapshot().sorted()

    /** The address of the selected row. */
    private fun selectedUri(): String? = controller.uiState.currentIndex?.let { at -> controller.uriAt(at) }
}
