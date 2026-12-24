// Cases of the list the app holds for each folder, which comes up while the folder does not answer.

// What:     `package` is the namespace of the app's own classes.
// Why:      the owner is internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives the app's files and grants.
// Why:      the process owner is asked with one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      a folder of another provider is named by one.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `ApplicationProvider` hands out the test's application.
// Why:      the process owner needs a context.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the test harness provides the app
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `FolderWalkResult` is what one walk found.
// Why:      the cases hand walks to the owner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `File` names a path on disk.
// Why:      the file-backed lists need a folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File

// What:     `LinkedBlockingQueue` is a queue whose `take` waits for an element.
// Why:      the stand-in facade answers from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // an async queue
// ```
import java.util.concurrent.LinkedBlockingQueue

// What:     `TimeUnit` names the unit of a waiting limit.
// Why:      a broken owner fails the case instead of hanging it.
//
// In TS you'd write (pseudocode):
// ```ts
// // milliseconds
// ```
import java.util.concurrent.TimeUnit

// What:     `assertEquals` compares expected and actual.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `assertTrue` checks that something holds.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `Rule` marks a helper set up around each case.
// Why:      the temporary folder is one.
//
// In TS you'd write (pseudocode):
// ```ts
// // beforeEach / afterEach
// ```
import org.junit.Rule

// What:     `Test` marks a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `TemporaryFolder` makes a folder that is removed after the case.
// Why:      no case leaves files behind.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mkdtemp } from 'node:fs/promises';
// ```
import org.junit.rules.TemporaryFolder

// What:     `RunWith` picks what runs the class.
// Why:      Android classes need Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment setting
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs cases on Android classes without a device.
// Why:      `Uri` and `Context` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** A folder of a provider that is not the device's own storage, as this device's address text. */
private const val OTHER_FOLDER: String = "content://dev.probe.files.docs/tree/hang"

/** One track of it, whose address no path gives. */
private val HELD: List<Pair<String, String>> = listOf("content://dev.probe.files.docs/tree/hang/document/x7" to "a.flac")

/** Facade that answers only what a case puts into [answers]; nothing put means the folder hangs. */
private class Silent : MusicFolderFacade {
    val answers: LinkedBlockingQueue<MusicFolderAnswer> = LinkedBlockingQueue()
    val remembered: LinkedBlockingQueue<List<Pair<String, String>>> = LinkedBlockingQueue()
    val asked: LinkedBlockingQueue<Unit> = LinkedBlockingQueue()

    override fun remember(tracks: List<Pair<String, String>>) {
        remembered.put(tracks)
    }

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer {
        asked.put(Unit)
        return answers.take()
    }

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String = "uri:$path"

    override fun recordMeasured(level: MusicFolderMeasuredLevel) = Unit

    override fun flush() = Unit

    override fun close() = Unit

    /** Sends one answer and returns once the owner applied it and asks for the next. */
    fun answer(answer: MusicFolderAnswer) {
        asked.poll(5L, TimeUnit.SECONDS)
        answers.put(answer)
        asked.poll(5L, TimeUnit.SECONDS)
        asked.put(Unit)
    }
}

/** Held lists kept in memory, counting the writes. */
private class Memory : MusicFolderHeldLists {
    val lists: MutableMap<String, List<Pair<String, String>>> = mutableMapOf()
    var writes: Int = 0

    override fun read(folder: String): List<Pair<String, String>> = lists[folder] ?: emptyList()

    override fun write(folder: String, tracks: List<Pair<String, String>>) {
        writes += 1
        lists[folder] = tracks
    }
}

/** Pins which list comes up for a folder and when the app's own copy of it is written. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderHeldListTest {
    @get:Rule
    val scratch: TemporaryFolder = TemporaryFolder()

    private val memory: Memory = Memory()
    private val facade: Silent = Silent()

    private val owner: MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> facade },
        gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched() = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) = Unit
        },
        control = { task -> task.run() },
        heldLists = memory,
    )

    private val walk: FolderWalkResult = FolderWalkResult(
        tracks = listOf(Track(uri = HELD[0].first, displayPath = HELD[0].second)),
        files = emptyList(),
        complete = true,
    )

    /** The folder of another provider hangs, and its list still comes up, through the call the launch makes. */
    @Test(timeout = 10_000L)
    fun aHangingFolderOfAnotherProviderShowsTheHeldList() {
        memory.lists[OTHER_FOLDER] = HELD
        MusicFolderProcessOwner.replaceForTests(owner)
        try {
            val context: Context = ApplicationProvider.getApplicationContext()
            val list = MusicFolderProcessOwner.fileListOf(context, Uri.parse(OTHER_FOLDER))
            assertTrue(list.isCompleted)
            assertEquals(HELD, list.getCompleted())
            assertEquals(HELD, facade.remembered.poll(5L, TimeUnit.SECONDS))
        } finally {
            MusicFolderProcessOwner.replaceForTests(null)
        }
    }

    /** With nothing held the folder's answer decides; one without a file lists nothing, and the walk stays first. */
    @Test(timeout = 10_000L)
    fun withoutAHeldListTheFoldersAnswerDecides() {
        val list = owner.listOf(OTHER_FOLDER)
        assertEquals(false, list.isCompleted)
        facade.answer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()))
        assertEquals(emptyList<Pair<String, String>>(), list.getCompleted())
    }

    @Test(timeout = 10_000L)
    fun aWalkOfAFolderWithItsOwnFileIsHeldOnce() {
        owner.follow { OTHER_FOLDER }
        facade.answer(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = emptyList()))
        owner.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        repeat(2) { facade.answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true)) }
        assertEquals(HELD, memory.read(OTHER_FOLDER))
        assertEquals(1, memory.writes)
    }

    /** A folder without a file of its own has its names nowhere in clear text, so the app writes none either. */
    @Test(timeout = 10_000L)
    fun aWalkOfAFolderWithoutAFileIsNotHeld() {
        owner.follow { OTHER_FOLDER }
        facade.answer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()))
        owner.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        facade.answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(0, memory.writes)
    }

    /** A walk that could not list every folder would take tracks out of the held list. */
    @Test(timeout = 10_000L)
    fun aWalkThatIsNotWholeIsNotHeld() {
        owner.follow { OTHER_FOLDER }
        facade.answer(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = emptyList()))
        owner.offerWalk(OTHER_FOLDER, FolderWalkResult(walk.tracks, emptyList(), complete = false)) { OTHER_FOLDER }
        facade.answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(0, memory.writes)
    }

    /** The held list is read while a walk may already have shown a newer address, which stays. */
    @Test
    fun aHeldAddressNeverReplacesAWalkedOne() {
        val context: Context = ApplicationProvider.getApplicationContext()
        val cache = MusicFolderCache(context, Uri.parse(OTHER_FOLDER))
        cache.remember(HELD)
        cache.remember(listOf("content://dev.probe.files.docs/tree/hang/document/older" to "a.flac"))
        assertEquals(HELD[0].first, cache.trackUriOf("a.flac"))
    }

    /** The levels of the folder's file and its last place are named through the same addresses, before a walk. */
    @Test
    fun heldAddressesNameAnotherProvidersTracksBeforeAWalk() {
        val context: Context = ApplicationProvider.getApplicationContext()
        val cache = MusicFolderCache(context, Uri.parse(OTHER_FOLDER))
        assertEquals(null, cache.trackUriOf("a.flac"))
        cache.remember(HELD)
        assertEquals(HELD[0].first, cache.trackUriOf("a.flac"))
    }

    @Test
    fun theListSurvivesTheProcessWithNamesThatHoldLineBreaks() {
        val directory: File = scratch.newFolder()
        val tracks: List<Pair<String, String>> = listOf("content://x/1" to "é\n\tb.flac", "content://x/2" to "c.flac")
        MusicFolderHeldListFiles(directory).write(OTHER_FOLDER, tracks)
        assertEquals(tracks, MusicFolderHeldListFiles(directory).read(OTHER_FOLDER))
        assertEquals(emptyList<Pair<String, String>>(), MusicFolderHeldListFiles(directory).read("another"))
    }
}
