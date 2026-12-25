// Cases of what a background run asks of the chosen folder's provider.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the run and the owner are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Manifest` names the audio permissions.
// Why:      a run without them does nothing and the case would pass empty.
//
// In TS you'd write (pseudocode):
// ```ts
// // "android.permission.READ_MEDIA_AUDIO"
// ```
import android.Manifest
// What:     `Application` is the app's context.
// Why:      the run and the grant need one.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = {};
// ```
import android.app.Application
// What:     `ContentProvider` is another app answering queries.
// Why:      the case counts what the folder's provider is asked.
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
// Why:      the run reads only a folder the app holds a grant for.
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
// Why:      a counted query answers with none.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows: unknown[] = [];
// ```
import android.database.MatrixCursor
// What:     `Uri` is an address.
// Why:      the folder and the tracks have one.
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
// Why:      the case needs a context.
//
// In TS you'd write (pseudocode):
// ```ts
// const app = testApplication();
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `FolderWalkResult` is what a look hands the folder's file.
// Why:      the case records each.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.SweepOutcome
// What:     `LinkedBlockingQueue` is a queue whose reader waits.
// Why:      the owner's answer thread waits for the next answer.
//
// In TS you'd write (pseudocode):
// ```ts
// // an async queue
// ```
import java.util.concurrent.LinkedBlockingQueue
// What:     `runBlocking` waits for a suspending call.
// Why:      the run is one.
//
// In TS you'd write (pseudocode):
// ```ts
// await run();
// ```
import kotlinx.coroutines.runBlocking
// What:     `After` runs after each case.
// Why:      the process's owner is put back.
//
// In TS you'd write (pseudocode):
// ```ts
// afterEach(() => {});
// ```
import org.junit.After
// What:     `assertEquals` compares what was expected with what came.
// Why:      each case states what was asked and shown.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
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
// What:     `shadowOf` reaches the simulated side of an Android object.
// Why:      the permissions are granted through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // a test double of the permission API
// ```
import org.robolectric.Shadows.shadowOf

/** Authority of Android's own storage provider, whose folders the media index can list. */
private const val LOOK_AUTHORITY: String = "com.android.externalstorage.documents"

/** Longest one case may take; a run that waits for an answer no look asks for runs into it. */
private const val LOOK_CASE_MS: Long = 30_000L

/** Counts the queries for a folder's children, which only a walk makes. */
private class ChildCountingProvider : ContentProvider() {
    var childQueries: Int = 0

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        if (uri.lastPathSegment == "children") {
            childQueries += 1
        }
        return MatrixCursor(projection.orEmpty().map { name -> name }.toTypedArray())
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Folder library that answers every look and keeps what it was shown. */
private class LookingLibrary : MusicFolderFacade {
    val looks: MutableList<FolderWalkResult> = mutableListOf()

    private val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) {
        synchronized(looks) { looks.add(walk) }
        answers.add(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
    }

    override fun trackUriOf(path: String): String = path

    override fun flush() = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() {
        answers.add(Unit)
    }
}

/** Pins that a background run walks no folder. */
@RunWith(RobolectricTestRunner::class)
class BackgroundSweepFolderLookTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(LOOK_AUTHORITY, "primary:Music")

    private val library = LookingLibrary()

    @After
    fun putBack() {
        MusicFolderProcessOwner.replaceForTests(null)
        ChosenFolderWalks.receiver = null
        library.close()
        LibraryRoot.clear(app)
    }

    @Test(timeout = LOOK_CASE_MS)
    fun aRunLearnsWhereLevelsBelongWithoutWalkingTheFolder() {
        shadowOf(app).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        val provider: ChildCountingProvider =
            Robolectric.setupContentProvider(ChildCountingProvider::class.java, LOOK_AUTHORITY)
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val owner = MusicFolderOwner(
            facadeFor = { _ -> library },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        // As in the app: a walk of the folder reaches its owner.
        ChosenFolderWalks.receiver = { folder, walk -> MusicFolderProcessOwner.walked(app, folder, walk) }
        // The index lists nothing, so the run has only to learn where levels belong.
        val run = BackgroundSweepRun(
            context = app,
            markOf = { _, _ -> dev.monochromatic.musicplayer.core.MediaStoreMark("v", 1L) },
            listIndex = { _, _, _ -> emptyList() },
            readLedger = { SweepLedgerRead.Loaded(ledger = dev.monochromatic.musicplayer.core.SweepLedger.EMPTY) },
            writeLedger = { _, _ -> },
            needCache = {},
            withdrawNotice = { _ -> },
        )
        assertEquals(BackgroundSweepResult.NOTHING_NEW, runBlocking { run.run() })
        assertEquals("no folder walk query", 0, provider.childQueries)
        assertEquals("one look that names nothing", listOf(0 to false), library.looks.map { it.files.size to it.complete })
    }

    /** A listing that answered null stays null, even when the app holds rows; nothing is measured or noted failed. */
    @Test(timeout = LOOK_CASE_MS)
    fun aNullListingStaysNullWhenTheAppHoldsAList() {
        shadowOf(app).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
        Robolectric.setupContentProvider(ChildCountingProvider::class.java, LOOK_AUTHORITY)
        LibraryRoot.save(app, tree)
        app.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        /** What is known of the folder, with the app's held rows. */
        val known: MusicFolderKnownLevels = MusicFolderKnownLevels(later = { action -> action() })
        known.switched(tree.toString())
        /** Packed rows the app holds for the folder. */
        val builder = PackedTracksBuilder()
        /** Address of the one held song. */
        val heldUri: String = DocumentsContract.buildDocumentUriUsingTree(
            tree,
            "primary:Music/One.flac",
        ).toString()
        builder.add(
            uri = heldUri,
            displayPath = "One.flac",
            sizeBytes = 10L,
            modifiedMs = 1_000L,
            name = "One.flac",
            unit = tree.toString(),
        )
        known.adopt(builder.snapshot())
        /** Folder owner the run talks to. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> library },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
            known = known,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        ChosenFolderWalks.receiver = { folder, walk -> MusicFolderProcessOwner.walked(app, folder, walk) }
        /** Songs the run reported measuring. */
        val measured: MutableList<String> = mutableListOf()
        /** Whether the run wrote a ledger. */
        var ledgerWritten: Boolean = false
        /** The run with a listing that answered null while the app held rows. */
        val run = BackgroundSweepRun(
            context = app,
            markOf = { _, _ -> dev.monochromatic.musicplayer.core.MediaStoreMark("v", 1L) },
            listIndex = { _, _, _ -> null },
            heldList = { _ -> known.listHeld() },
            readLedger = { SweepLedgerRead.Loaded(ledger = dev.monochromatic.musicplayer.core.SweepLedger.EMPTY) },
            writeLedger = { _, _ -> ledgerWritten = true },
            registerViews = { _, _ -> },
            measure = { _, track, _ ->
                measured.add(track.uri)
                SweepOutcome.MEASURED
            },
            needCache = {},
            withdrawNotice = { _ -> },
        )
        assertEquals("the null listing ends the run as unavailable", BackgroundSweepResult.INDEX_UNAVAILABLE,
            runBlocking { run.run() })
        assertTrue("no song was measured", measured.isEmpty())
        assertFalse("no ledger was written", ledgerWritten)
        assertNull("no look was recorded", readSweepLook(app))
    }
}
