// Host tests of how the music-folder facade makes, uses and closes its native owner, with a stand-in for Rust.

// What:     `package dev.monochromatic.musicplayer` places these tests beside the facade they exercise.
// Why:      they reach the facade's internal values.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.Application` is the application object Robolectric supplies.
// Why:      the facade needs a context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application

// What:     `import android.content.ContentProvider` is the base of a document provider.
// Why:      the test registers its provider to count what it is asked.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContentProvider } from "android/content";
// ```
import android.content.ContentProvider

// What:     `import android.net.Uri` names a folder.
// Why:      the facade is opened on a tree URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` builds tree URIs and names document columns.
// Why:      the opened folder is a tree URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import androidx.test.core.app.ApplicationProvider` hands out the Robolectric application.
// Why:      each test needs one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from "androidx/test/core/app";
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the storage provider.
// Why:      the test provider registers under it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import dev.monochromatic.musicplayer.core.FolderWalkResult` is the result of one walk.
// Why:      look() takes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `import dev.monochromatic.musicplayer.core.WalkedFile` is one walked file.
// Why:      the test gives the walk real sizes and times.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WalkedFile } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

// What:     `import org.junit.Assert.assertArrayEquals` compares two arrays element by element.
// Why:      the sent times are an array.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertArrayEquals

// What:     `import org.junit.Assert.assertEquals` compares two values.
// Why:      each test states exact answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertNull` checks that a value is null.
// Why:      a closed facade answers null.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks a test.
// Why:      JUnit runs the marked functions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` chooses the test runner.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to choosing a test environment
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.Robolectric` sets up test components.
// Why:      it registers the provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { setupContentProvider } from "robolectric";
// ```
import org.robolectric.Robolectric

// What:     `import org.robolectric.RobolectricTestRunner` runs tests with Android framework stand-ins.
// Why:      URI builders are framework code.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to the jsdom environment
// ```
import org.robolectric.RobolectricTestRunner

/** A provider time in milliseconds as a walk gives it. */
private const val WALKED_MILLIS: Long = 1_766_500_123_456L

/** A size a walk gives. */
private const val WALKED_BYTES: Long = 31_457_280L

/** An error number of a drive that stopped answering. */
private const val EIO: Int = 5

/** Records every call the facade makes into Rust and answers with prepared events. */
private class RecordingNative : MusicFolderNativeCalls {
    /** Names of the calls in order. */
    val calls: MutableList<String> = mutableListOf()

    /** Times of the last look. */
    var lookTimes: LongArray = longArrayOf()

    /** Events [nextEvent] hands out. */
    val events: ArrayDeque<MusicFolderEventResult> = ArrayDeque()

    override fun create(store: MusicFolderCache): Long {
        calls.add("create")
        return 1L
    }

    override fun release(handle: Long) {
        calls.add("release")
    }

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        calls.add("nextEvent")
        return events.removeFirstOrNull()
    }

    /** Most files one run carried. */
    var largestRun: Int = 0

    /** Files of all runs. */
    var lookFiles: Int = 0

    /** Told when a walk is sent. */
    var atLook: () -> Unit = {}

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean {
        largestRun = maxOf(largestRun, paths.size)
        lookFiles += paths.size
        lookTimes = timesNanos
        return true
    }

    override fun look(handle: Long, files: Long, ended: Boolean) {
        calls.add("look")
        atLook()
    }

    override fun dropLookFiles(files: Long) {
        calls.add("dropLookFiles")
    }

    override fun flush(handle: Long) {
        calls.add("flush")
    }

    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) {
        calls.add("recordMeasured")
    }

    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) {
        calls.add("writeListeningState")
    }
}

/** A provider that only counts what it is asked. */
internal class CountingProvider : ContentProvider() {
    /** Number of queries received. */
    var queries: Int = 0

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): android.database.Cursor? {
        queries += 1
        return null
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: android.content.ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(
        uri: Uri,
        values: android.content.ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Host tests of the facade's owner. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderCacheOwnerTest {
    /** Application of the test. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Tree URI of one storage folder. */
    private fun tree(id: String): Uri =
        DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, id)

    /** A facade over one folder with the recording stand-in. */
    private fun facade(native: MusicFolderNativeCalls, folder: String = "primary:Music"): MusicFolderCache =
        MusicFolderCache(application, tree(folder), listOf(TreeGrant(tree(folder), canWrite = true)), native)

    /** A walk of one file. */
    private val walk = FolderWalkResult(
        tracks = listOf(Track(uri = "content://example/1", displayPath = "A/1.flac")),
        files = listOf(WalkedFile("A/1.flac", WALKED_BYTES, WALKED_MILLIS)),
        complete = true,
    )

    /** Making the facade asks the provider nothing; resolving the folder does. */
    @Test
    fun makingAsksNoProvider() {
        /** Provider under the storage authority. */
        val provider = Robolectric.setupContentProvider(CountingProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        /** Facade made as at a start. */
        val made = facade(RecordingNative(), "primary:Music/Artist")
        made.trackUriOf("A/1.flac")
        assertEquals(0, provider.queries)
        made.folderKey()
        assertEquals(1, provider.queries)
    }

    /** After close nothing makes an owner again and nothing reaches Rust. */
    @Test
    fun closedStaysClosed() {
        /** Stand-in for Rust. */
        val native = RecordingNative()
        /** Facade that is used, then closed twice. */
        val made = facade(native)
        made.start()
        made.close()
        made.close()
        made.start()
        made.look(walk)
        made.flush()
        made.writeListeningState("content://example/1", 1.0, 1L)
        made.recordMeasured(MusicFolderMeasuredLevel("content://example/1", 1L, 1L, 1.0, 1f, 1f, 2))
        assertNull(made.nextEvent())
        assertEquals(listOf("create", "release"), native.calls)
    }

    /** Closing a facade that never opened makes no owner. */
    @Test
    fun closingBeforeStartMakesNoOwner() {
        /** Stand-in for Rust. */
        val native = RecordingNative()
        /** Facade closed at once. */
        val made = facade(native)
        made.close()
        made.start()
        assertEquals(emptyList<String>(), native.calls)
    }

    /** The walk's milliseconds reach Rust as nanoseconds. */
    @Test
    fun lookConvertsMillisecondsToNanoseconds() {
        /** Stand-in for Rust. */
        val native = RecordingNative()
        facade(native).look(walk)
        assertArrayEquals(longArrayOf(1_766_500_123_456_000_000L), native.lookTimes)
        assertEquals(Long.MAX_VALUE / 1_000_000L * 1_000_000L, nanosOfMillis(Long.MAX_VALUE))
    }

    /** A walk of a whole library goes across in runs, and no path of it is kept when it is sent. */
    @Test
    fun aWalkGoesAcrossInRunsThatKeepNoPath() {
        /** Songs of the walk. */
        val songs = 100_000
        /** Files made when read, as the packed walk makes them. */
        val files: List<WalkedFile> = object : AbstractList<WalkedFile>() {
            override val size: Int = songs

            override fun get(index: Int): WalkedFile = WalkedFile("Artist/%07d.flac".format(index), index.toLong(), 1L)
        }
        /** Stand-in for Rust. */
        val native = RecordingNative()
        /** Facade whose walk is sent. */
        val made = facade(native)
        /** Heap before the walk is sent. */
        val before: Long = liveHeapBytes()
        /** Heap the sending holds when the walk is handed over. */
        var held = 0L
        native.atLook = { held = liveHeapBytes() - before }
        made.look(FolderWalkResult(tracks = emptyList(), files = files, complete = true))
        assertEquals(songs, native.lookFiles)
        assertTrue("a run of ${native.largestRun} files", native.largestRun <= 512)
        assertTrue("held $held bytes", held < songs * 10L)
    }

    /** An error number without an exception becomes the exception Kotlin would have caught. */
    @Test
    fun anErrorNumberBecomesAnException() {
        /** Stand-in for Rust with one failed write. */
        val native = RecordingNative()
        native.events.add(
            MusicFolderEventResult().apply {
                kind = 2
                errorCode = MUSIC_FOLDER_ERROR_IO
                errno = EIO
                earlierWriteWorked = true
            },
        )
        /** The answer as the app sees it. */
        val event = facade(native).nextEvent()!!
        assertEquals(EIO, (event.failure as android.system.ErrnoException).errno)
    }

    /** A provider call's exception is handed to Rust once, and the next call starts without it. */
    @Test
    fun theCaughtExceptionIsHandedOverOnce() {
        Robolectric.setupContentProvider(CountingProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        /** Facade whose provider answers no cursor, and whose note folder refuses nothing. */
        val made = facade(RecordingNative())
        /** Failures recorded while running one operation. */
        val holder = MusicFolderCaughtFailure()
        /** The first of two caught exceptions is the cause. */
        val cause = IllegalStateException("first")
        holder.during {
            holder.record(cause)
            holder.record(IllegalStateException("second"))
        }
        assertEquals(cause, holder.take())
        assertNull(holder.take())
        assertNull(made.takeCaughtFailure())
    }

    /** Two folders keep their notes apart. */
    @Test
    fun notesOfTwoFoldersStayApart() {
        Robolectric.setupContentProvider(CountingProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        /** Facade of one folder. */
        val music = facade(RecordingNative(), "primary:Music")
        /** Facade of another. */
        val other = facade(RecordingNative(), "primary:Other")
        assertEquals(MUSIC_FOLDER_ERROR_NONE, music.writeNote("own-facts-current", byteArrayOf(1)))
        assertNull(other.readNote("own-facts-current").bytes)
        assertArrayEquals(byteArrayOf(1), music.readNote("own-facts-current").bytes)
    }
}
