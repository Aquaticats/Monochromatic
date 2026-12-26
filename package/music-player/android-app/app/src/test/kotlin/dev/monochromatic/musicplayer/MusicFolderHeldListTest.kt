// Cases of the sealed list the app holds for a folder of another provider, and of opening such a folder again.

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

// What:     `WalkedFile` is one audio file a walk found, with its size and time.
// Why:      a walk that finds files is one that works again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WalkedFile } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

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

// What:     `assertFalse` checks that something does not hold.
// Why:      each case states its result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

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

// What:     `ShadowLog` exposes the log lines Robolectric captured during the case.
// Why:      a refused held-list write must leave a line a reader can find.
//
// In TS you'd write (pseudocode):
// ```ts
// import { capturedLogs } from 'robolectric/shadows';
// ```
import org.robolectric.shadows.ShadowLog

/** A folder of a provider that is not the device's own storage, as this device's address text. */
private const val OTHER_FOLDER: String = "content://dev.probe.files.docs/tree/hang"

/** A second folder of that provider. */
private const val SECOND_FOLDER: String = "content://dev.probe.files.docs/tree/second"

/** One track of the first, whose address no path gives. */
private val HELD: List<Pair<String, String>> = listOf("content://dev.probe.files.docs/tree/hang/document/x7" to "a.flac")

/** Facade that answers only what a case puts into [answers]; nothing put means the folder hangs. */
private class Silent : MusicFolderFacade {
    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()
    val remembered: LinkedBlockingQueue<List<Pair<String, String>>> = LinkedBlockingQueue()
    val asked: LinkedBlockingQueue<Unit> = LinkedBlockingQueue()
    var named: Boolean = true

    override fun remember(tracks: List<Pair<String, String>>) {
        named = true
        remembered.put(tracks)
    }

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? {
        asked.put(Unit)
        return answers.take() as? MusicFolderAnswer
    }

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String? = if (named) "uri:$path" else null

    override fun recordMeasured(level: MusicFolderMeasuredLevel) = Unit

    override fun flush() = Unit

    override fun close() {
        answers.put(Unit)
    }

    /** Sends one answer and returns once the owner applied it and asks for the next. */
    fun answer(answer: MusicFolderAnswer) {
        asked.poll(5L, TimeUnit.SECONDS)
        answers.put(answer)
        asked.poll(5L, TimeUnit.SECONDS)
        asked.put(Unit)
    }

    /** Puts one answer in the queue without waiting for the owner to ask for it. */
    fun send(answer: MusicFolderAnswer) {
        answers.put(answer)
    }
}

/** Held lists kept in memory, counting the writes. */
private class Memory : MusicFolderHeldLists {
    val lists: MutableMap<String, List<Pair<String, String>>> = mutableMapOf()
    var writes: Int = 0

    override fun keeps(folder: String): Boolean = true

    override fun read(folder: String): HeldList = HeldList(lists[folder] ?: emptyList(), sealed = false)

    override fun stamp(folder: String): HeldListStamp? =
        lists[folder]?.let { list -> HeldListStamp(digest = digestOf(list), sealed = false) }

    override fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean {
        writes += 1
        lists[folder] = tracks
        return true
    }

    override fun deleteClear(folder: String): Boolean = lists.remove(folder) != null

    override fun keepOnly(folder: String?) {
        lists.keys.retainAll(setOfNotNull(folder))
    }
}

/** A seal that shows in the file as something else than what went in, and opens again. */
private fun scramble(bytes: ByteArray): ByteArray = ByteArray(bytes.size) { index -> (bytes[index] + 1).toByte() }

/** Undoes [scramble]. */
private fun unscramble(bytes: ByteArray): ByteArray = ByteArray(bytes.size) { index -> (bytes[index] - 1).toByte() }

/** Pins which list comes up for a folder, when the app's own copy of it is written and when it goes. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderHeldListTest {
    @get:Rule
    val scratch: TemporaryFolder = TemporaryFolder()

    private val memory: Memory = Memory()
    private val facades: MutableList<Silent> = mutableListOf()

    /** Work on the held lists that a case runs itself, when it asks for that. */
    private val waiting: MutableList<Runnable> = mutableListOf()
    private var heldAtOnce: Boolean = true

    private val levels: MutableList<String> = mutableListOf()

    private val owner: MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> Silent().also(facades::add) },
        gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
                this@MusicFolderHeldListTest.levels.addAll(levels.map { (uri, _) -> uri })
            }

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched(folder: String?) = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) = Unit
        },
        control = { task -> task.run() },
        known = MusicFolderKnownLevels(later = { action -> action() }),
        heldLists = memory,
        heldWork = { task -> if (heldAtOnce) task.run() else waiting.add(task) },
    )

    private val walk: FolderWalkResult = FolderWalkResult(
        tracks = listOf(Track(uri = HELD[0].first, displayPath = HELD[0].second)),
        files = listOf(),
        complete = true,
    )

    private val context: Context = ApplicationProvider.getApplicationContext()

    /** An owner over [lists] whose control and held work run on this thread; its facades are added to [opened]. */
    private fun ownerOver(
        lists: MusicFolderHeldLists,
        known: MusicFolderKnownLevels,
        opened: MutableList<Silent>,
    ): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> Silent().also(opened::add) },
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
        heldLists = lists,
        heldWork = { task -> task.run() },
    )

    private fun files(
        directory: File,
        seal: (ByteArray) -> ByteArray? = ::scramble,
        unseal: (ByteArray) -> ByteArray? = ::unscramble,
    ): MusicFolderHeldListFiles = MusicFolderHeldListFiles(directory, seal, unseal)

    /** Waits up to five seconds until [condition] holds, failing the case when it does not. */
    private fun awaitThat(what: String, condition: () -> Boolean) {
        /** When the wait ends, in nanoseconds. */
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(5L)
        while (!condition()) {
            check(System.nanoTime() < end) { "$what did not happen" }
            Thread.sleep(5L)
        }
    }

    /** The folder of another provider hangs, and its list still comes up, through the call the launch makes. */
    @Test(timeout = 10_000L)
    fun aHangingFolderOfAnotherProviderShowsTheHeldList() {
        memory.lists[OTHER_FOLDER] = HELD
        MusicFolderProcessOwner.replaceForTests(owner)
        try {
            val list = MusicFolderProcessOwner.fileListOf(context, Uri.parse(OTHER_FOLDER))
            assertTrue(list.isCompleted)
            assertEquals(HELD, list.getCompleted())
            assertEquals(HELD, facades[0].remembered.poll(5L, TimeUnit.SECONDS))
        } finally {
            MusicFolderProcessOwner.replaceForTests(null)
        }
    }

    /** With nothing held the folder's answer decides; one without a file lists nothing, and the walk stays first. */
    @Test(timeout = 10_000L)
    fun withoutAHeldListTheFoldersAnswerDecides() {
        val list = owner.listOf(OTHER_FOLDER)
        assertFalse(list.isCompleted)
        facades[0].answer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()))
        assertEquals(emptyList<Pair<String, String>>(), list.getCompleted())
    }

    /** A folder that never took a file is held too, sealed, and another order of the same walk writes nothing. */
    @Test(timeout = 10_000L)
    fun aWalkIsHeldOnceUntilItDiffers() {
        val other = Track(uri = "content://dev.probe.files.docs/tree/hang/document/y", displayPath = "b.flac")
        val both = FolderWalkResult(walk.tracks + other, emptyList(), true)
        owner.follow { OTHER_FOLDER }
        owner.offerWalk(OTHER_FOLDER, both) { OTHER_FOLDER }
        facades[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        owner.offerWalk(OTHER_FOLDER, FolderWalkResult(both.tracks.reversed(), emptyList(), true)) { OTHER_FOLDER }
        facades[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(1, memory.writes)
        owner.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        facades[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(2, memory.writes)
        assertEquals(HELD, memory.read(OTHER_FOLDER).tracks)
    }

    /** A walk that could not list every folder would take tracks out of the held list. */
    @Test(timeout = 10_000L)
    fun aWalkThatIsNotWholeIsNotHeld() {
        owner.follow { OTHER_FOLDER }
        owner.offerWalk(OTHER_FOLDER, FolderWalkResult(walk.tracks, emptyList(), complete = false)) { OTHER_FOLDER }
        assertEquals(0, memory.writes)
    }

    @Test(timeout = 10_000L)
    fun aReplacedOrGivenUpFolderLosesItsHeldList() {
        memory.lists[OTHER_FOLDER] = HELD
        owner.follow { OTHER_FOLDER }
        owner.follow { SECOND_FOLDER }
        assertEquals(emptyList<Pair<String, String>>(), memory.read(OTHER_FOLDER).tracks)
        memory.lists[SECOND_FOLDER] = HELD
        owner.follow { null }
        assertEquals(emptyList<Pair<String, String>>(), memory.read(SECOND_FOLDER).tracks)
    }

    /** At a start whose remembered folder is gone there is no switch, and its held list still goes. */
    @Test(timeout = 10_000L)
    fun aStartWithoutAFolderRemovesWhatWasHeld() {
        memory.lists[OTHER_FOLDER] = HELD
        owner.follow { null }
        assertEquals(emptyList<Pair<String, String>>(), memory.read(OTHER_FOLDER).tracks)
    }

    /** Unsealing may take longer than the folder's answer, whose levels then had no track to go to. */
    @Test(timeout = 10_000L)
    fun levelsAnsweredBeforeTheHeldAddressesAreNamedOnceTheyAreThere() {
        memory.lists[OTHER_FOLDER] = HELD
        heldAtOnce = false
        owner.follow { OTHER_FOLDER }
        facades[0].named = false
        val level = MusicFolderLevel(path = "a.flac", gain = 0.5f, kind = 2)
        facades[0].send(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = listOf(level)))
        assertEquals(emptyList<String>(), levels)
        waiting.toList().forEach(Runnable::run)
        awaitThat("the opening's level is known") { owner.known.trackOf("uri:a.flac")?.gain == 0.5f }
        assertEquals(listOf("uri:a.flac"), levels)
    }

    /** The first list is built from them, and then they do not stay in memory beside it. */
    @Test(timeout = 10_000L)
    fun theFilesSizesAndTimesAreThereWithItsListAndHandedOutOnce() {
        owner.follow { OTHER_FOLDER }
        val facts: Map<String, FileFacts> = mapOf("a.flac" to FileFacts(10L, 5L))
        facades[0].answer(
            MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = emptyList(), facts = facts),
        )
        assertEquals(facts, owner.takeFileFacts(OTHER_FOLDER))
        assertEquals(emptyMap<String, FileFacts>(), owner.takeFileFacts(OTHER_FOLDER))
    }

    /** An empty answer of the folder's file, in before the held list is unsealed, is not the list. */
    @Test(timeout = 10_000L)
    fun anEmptyFileListDoesNotBeatTheHeldList() {
        memory.lists[OTHER_FOLDER] = HELD
        heldAtOnce = false
        val list = owner.listOf(OTHER_FOLDER)
        facades[0].send(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()))
        assertFalse(list.isCompleted)
        waiting.toList().forEach(Runnable::run)
        awaitThat("the held list answers") { list.isCompleted }
        assertEquals(HELD, list.getCompleted())
    }

    /** Naming the opening's tracks late must not put its older levels over a later answer's. */
    @Test(timeout = 10_000L)
    fun aLaterLevelStaysWhenTheHeldAddressesArrive() {
        memory.lists[OTHER_FOLDER] = HELD
        heldAtOnce = false
        owner.follow { OTHER_FOLDER }
        val old = MusicFolderLevel(path = "a.flac", gain = 0.5f, kind = 2)
        facades[0].send(MusicFolderAnswer.Opened(paths = listOf("a.flac"), levels = listOf(old)))
        val newer = MusicFolderLevel(path = "a.flac", gain = 0.9f, kind = 2)
        facades[0].send(MusicFolderAnswer.Written(listOf(newer), emptyList(), 1, null, paths = listOf("a.flac")))
        waiting.toList().forEach(Runnable::run)
        awaitThat("the later answer's level stands") { owner.known.trackOf("uri:a.flac")?.gain == 0.9f }
        assertEquals(0.9f, owner.known.trackOf("uri:a.flac")?.gain)
    }

    /** A card that was out when the folder was chosen: the library is opened again once a walk finds files. */
    @Test(timeout = 10_000L)
    fun aLibraryThatNeverOpenedIsOpenedByAWalkThatFindsFiles() {
        owner.follow { OTHER_FOLDER }
        facades[0].answer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList(), failed = true))
        owner.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        assertEquals(1, facades.size)
        val found = FolderWalkResult(walk.tracks, listOf(WalkedFile("a.flac", 10L, 1_000L)), true)
        owner.offerWalk(OTHER_FOLDER, found) { OTHER_FOLDER }
        assertEquals(2, facades.size)
        facades[1].answer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()))
        owner.offerWalk(OTHER_FOLDER, found) { OTHER_FOLDER }
        assertEquals(2, facades.size)
    }

    /** The held list is read while a walk may already have shown a newer address, which stays. */
    @Test
    fun aHeldAddressNeverReplacesAWalkedOne() {
        val cache = MusicFolderCache(context, Uri.parse(OTHER_FOLDER))
        cache.remember(HELD)
        cache.remember(listOf("content://dev.probe.files.docs/tree/hang/document/older" to "a.flac"))
        assertEquals(HELD[0].first, cache.trackUriOf("a.flac"))
    }

    /** The levels of the folder's file and its last place are named through the same addresses, before a walk. */
    @Test
    fun heldAddressesNameAnotherProvidersTracksBeforeAWalk() {
        val cache = MusicFolderCache(context, Uri.parse(OTHER_FOLDER))
        assertEquals(null, cache.trackUriOf("a.flac"))
        cache.remember(HELD)
        assertEquals(HELD[0].first, cache.trackUriOf("a.flac"))
    }

    @Test
    fun theDevicesOwnStorageHasNoHeldList() {
        val lists = files(scratch.newFolder())
        assertFalse(lists.keeps("content://com.android.externalstorage.documents/tree/primary%3AMusic"))
        assertTrue(lists.keeps(OTHER_FOLDER))
    }

    /** A writable folder holds its own facts file, so its kept list is written while the private cache never opens. */
    @Test(timeout = 10_000L)
    fun aKeptListIsWrittenAndReadWhileTheFolderHoldsItsLevels() {
        /** Folder of the app's own storage holding the list. */
        val directory: File = scratch.newFolder()
        /** Number of times the sleeping private cache was asked to seal or unseal. */
        var cacheCalls: Int = 0
        /** The list class with a private cache that never opened. */
        val lists = MusicFolderHeldListFiles(
            directory = directory,
            seal = { cacheCalls += 1; null },
            unseal = { cacheCalls += 1; null },
        )
        /** Facades the owner opens, in order. */
        val opened: MutableList<Silent> = mutableListOf()
        /** What the owner knows about the folder's file. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** Owner whose control and held work run on this thread. */
        val live = ownerOver(lists = lists, known = known, opened = opened)
        live.follow { OTHER_FOLDER }
        live.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        opened[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
        assertEquals(0, cacheCalls)
    }

    /** A folder that cannot be written keeps its list sealed, and only a clear list is deleted. */
    @Test(timeout = 10_000L)
    fun aFolderThatCannotBeWrittenKeepsItsSealedList() {
        /** Folder of the app's own storage holding the list. */
        val directory: File = scratch.newFolder()
        /** The list class with a stand-in key store. */
        val lists = files(directory)
        assertTrue(lists.write(OTHER_FOLDER, HELD, sealed = true))
        /** Bytes of the one file on disk, read as text that keeps every byte distinct. */
        val disk: String = directory.listFiles()!!.single().readBytes().toString(Charsets.ISO_8859_1)
        assertFalse(disk.contains("a.flac"))
        assertTrue(lists.read(OTHER_FOLDER).sealed)
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
        assertFalse(lists.deleteClear(OTHER_FOLDER))
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
        /** A clear list records that it is not sealed. */
        val clearDirectory: File = scratch.newFolder()
        /** The list class over [clearDirectory]. */
        val clearLists = files(clearDirectory)
        assertTrue(clearLists.write(OTHER_FOLDER, HELD, sealed = false))
        assertFalse(clearLists.read(OTHER_FOLDER).sealed)
        assertEquals(HELD, clearLists.read(OTHER_FOLDER).tracks)
        assertTrue(clearLists.deleteClear(OTHER_FOLDER))
        assertEquals(0, clearDirectory.listFiles()!!.size)
    }

    /** That a folder cannot be written is found out at every start, and the list this start shows is needed again. */
    @Test(timeout = 10_000L)
    fun aStartOnAFolderThatCannotBeWrittenLeavesItsSealedList() {
        /** Folder of the app's own storage holding the list. */
        val directory: File = scratch.newFolder()
        /** The list class with a stand-in key store. */
        val lists = files(directory)
        assertTrue(lists.write(OTHER_FOLDER, HELD, sealed = true))
        /** What the owner knows about the folder's file. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** Owner whose control and held work run on this thread. */
        val live = ownerOver(lists = lists, known = known, opened = mutableListOf())
        /** How often the folder turned to the private cache. */
        var turned: Int = 0
        known.becamePrivate = { folder ->
            turned += 1
            live.dropHeldList(folder)
        }
        live.follow { OTHER_FOLDER }
        known.answered(OTHER_FOLDER, emptyMap(), emptyList(), looked = true, failed = true, worked = false)
        assertEquals(1, turned)
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
    }

    /** A folder that turns to the private cache deletes its clear list. */
    @Test(timeout = 10_000L)
    fun aFolderTurningPrivateDeletesItsClearList() {
        /** Folder of the app's own storage holding the list. */
        val directory: File = scratch.newFolder()
        /** The list class with a private cache that never opened. */
        val lists = files(directory, seal = { _ -> null }, unseal = { _ -> null })
        /** Facades the owner opens. */
        val opened: MutableList<Silent> = mutableListOf()
        /** What the owner knows about the folder's file. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** Owner whose control and held work run on this thread. */
        val live = ownerOver(lists = lists, known = known, opened = opened)
        known.becamePrivate = { folder -> live.dropHeldList(folder) }
        live.follow { OTHER_FOLDER }
        live.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        opened[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(1, directory.listFiles()!!.size)
        known.answered(OTHER_FOLDER, emptyMap(), emptyList(), looked = true, failed = true, worked = false)
        assertEquals(0, directory.listFiles()!!.size)
    }

    /** A second start walks then reads the kept list before any walk with no key-store question. */
    @Test(timeout = 10_000L)
    fun aSecondStartShowsTheKeptListBeforeAnyWalk() {
        /** Folder of the app's own storage holding the list. */
        val directory: File = scratch.newFolder()
        /** Number of times the sleeping private cache was asked to seal or unseal. */
        var cacheCalls: Int = 0
        /** The list class with a private cache that never opened. */
        val lists = MusicFolderHeldListFiles(
            directory = directory,
            seal = { cacheCalls += 1; null },
            unseal = { cacheCalls += 1; null },
        )
        /** Facades the first start opens. */
        val firstOpened: MutableList<Silent> = mutableListOf()
        /** Owner whose control and held work run on this thread. */
        val first = ownerOver(
            lists = lists,
            known = MusicFolderKnownLevels(later = { action -> action() }),
            opened = firstOpened,
        )
        first.follow { OTHER_FOLDER }
        first.offerWalk(OTHER_FOLDER, walk) { OTHER_FOLDER }
        firstOpened[0].answer(MusicFolderAnswer.Written(emptyList(), emptyList(), 0, null, looked = true))
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
        /** Facades the second start opens. */
        val opened: MutableList<Silent> = mutableListOf()
        /** Owner whose control and held work run on this thread. */
        val second = ownerOver(
            lists = lists,
            known = MusicFolderKnownLevels(later = { action -> action() }),
            opened = opened,
        )
        second.follow { OTHER_FOLDER }
        /** The list the start asks for. */
        val list = second.listOf(OTHER_FOLDER)
        assertTrue(list.isCompleted)
        assertEquals(HELD, list.getCompleted())
        assertEquals(HELD, opened[0].remembered.poll(5L, TimeUnit.SECONDS))
        assertEquals(0, cacheCalls)
    }

    @Test
    fun theListIsOnTheDiskOnlySealedAndSurvivesTheProcess() {
        val directory: File = scratch.newFolder()
        // In path order, which is how the app writes a list and how it is read.
        val tracks: List<Pair<String, String>> = listOf(
            "content://dev.probe.files.docs/tree/hang/document/y" to "c.flac",
            "content://dev.probe.files.docs/tree/hang/document/x7" to "é\n\tsecret.flac",
        )
        assertTrue(files(directory).write(OTHER_FOLDER, tracks, sealed = true))
        val disk: String = directory.listFiles()!!.single().readBytes().toString(Charsets.ISO_8859_1)
        assertFalse(disk.contains("secret"))
        assertEquals(tracks, files(directory).read(OTHER_FOLDER).tracks)
        assertEquals(emptyList<Pair<String, String>>(), files(directory).read(SECOND_FOLDER).tracks)
    }

    /** A key store that does not answer leaves no list to read, logs the refusal, and writes nothing in clear. */
    @Test
    fun withoutTheKeyThereIsNoHeldList() {
        val directory: File = scratch.newFolder()
        ShadowLog.clear()
        assertFalse(files(directory, seal = { _ -> null }).write(OTHER_FOLDER, HELD, sealed = true))
        assertEquals(0, directory.listFiles()!!.size)
        assertTrue(
            "the refused write logged no line",
            ShadowLog.getLogs().any { line -> line.msg.contains("could not be sealed") },
        )
        files(directory).write(OTHER_FOLDER, HELD, sealed = true)
        assertEquals(
            emptyList<Pair<String, String>>(),
            files(directory, unseal = { _ -> null }).read(OTHER_FOLDER).tracks,
        )
    }

    /** A key store that answers only later: the read it refused is not kept, so the next one gives the list. */
    @Test
    fun aReadTheKeyStoreRefusedIsDoneAgain() {
        /** Folder the sealed file lies in. */
        val directory: File = scratch.newFolder()
        assertTrue(files(directory).write(OTHER_FOLDER, HELD, sealed = true))
        /** Whether the key store answers by now. */
        var answers = false
        /** The lists of one process. */
        val lists = files(directory, unseal = { sealed -> if (answers) unscramble(sealed) else null })
        assertEquals(emptyList<Pair<String, String>>(), lists.read(OTHER_FOLDER).tracks)
        answers = true
        assertEquals(HELD, lists.read(OTHER_FOLDER).tracks)
    }

    @Test
    fun onlyTheOpenFoldersFileStays() {
        val lists = files(scratch.newFolder())
        lists.write(OTHER_FOLDER, HELD, sealed = true)
        lists.write(SECOND_FOLDER, HELD, sealed = true)
        lists.keepOnly(SECOND_FOLDER)
        assertEquals(emptyList<Pair<String, String>>(), lists.read(OTHER_FOLDER).tracks)
        assertEquals(1, lists.read(SECOND_FOLDER).tracks.size)
    }
}
