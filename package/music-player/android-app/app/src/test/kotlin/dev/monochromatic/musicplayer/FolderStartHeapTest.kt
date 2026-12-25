// The heap the app holds, on the whole way of a start with a folder that holds its cache: the folder's file read by the
// folder's owner, the walk, the levels known, a measuring begun.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Songs of the library. */
private const val SONGS: Int = 100_000

/** Bytes a song the app may rest in with a listed folder; a second list is about 110 on top, a map of facts more. */
private const val INDEX_RESTING_CEILING: Long = 135L

/** The same for a provider whose addresses no path gives: a pair or a map entry of strings is over 100 on top. */
private const val PROVIDER_RESTING_CEILING: Long = 165L

/** Bytes a song while the kept list is read: the answer's arrays from Rust, and objects for one run of rows. */
private const val INDEX_PEAK_CEILING: Long = 300L

/** Bytes a song more that a begun measuring may hold: its plan; a second listing is over 90 on top. */
private const val MEASURING_MORE_CEILING: Long = 40L

/** Bytes a song while the walk's list takes the first one's place: two packed lists and one run's objects. */
private const val PROVIDER_PEAK_CEILING: Long = 340L

/** Classes printed for each state. */
private const val CLASSES_PRINTED: Int = 8

/** A provider whose addresses are not made from paths. */
private const val OPAQUE_AUTHORITY: String = "invented.documents"

/** The shortest chain of fields from a root to [target]. */
private fun pathTo(target: Any?, roots: List<Pair<String, Any>>): String {
    val seen = java.util.IdentityHashMap<Any, Boolean>()
    val queue = ArrayDeque<Pair<Any, String>>()
    roots.forEach { (name, root) -> queue.add(root to name) }
    fun push(next: Any?, path: String) {
        if (next != null && next !is String && !next.javaClass.isPrimitive && seen.put(next, true) == null) {
            queue.add(next to path)
        }
    }
    while (queue.isNotEmpty()) {
        val (at, path) = queue.removeFirst()
        if (at === target) {
            return path
        }
        if (at is Array<*>) {
            at.forEach { push(it, "$path[]") }
        } else if (at.javaClass.name.startsWith("java.")) {
            if (at is Map<*, *>) {
                at.entries.toList().forEach { push(it.key, "$path{k}"); push(it.value, "$path{v}") }
            } else if (at is Collection<*>) {
                at.toList().forEach { push(it, "$path()") }
            } else if (at is java.util.concurrent.atomic.AtomicReference<*>) {
                push(at.get(), "$path.ref")
            } else if (at is java.lang.ref.SoftReference<*>) {
                push(at.get(), "$path.soft")
            }
        } else {
            var type: Class<*>? = at.javaClass
            while (type != null && !type.name.startsWith("java.")) {
                for (field in type.declaredFields) {
                    if (!field.type.isPrimitive && runCatching { field.isAccessible = true }.isSuccess) {
                        push(field.get(at), "$path.${field.name}")
                    }
                }
                type = type.superclass
            }
        }
    }
    return "none"
}

/** The library's live bytes at each state of a start, over what was live before it. */
private class States(private val way: String) {
    private val empty: Long = liveHeapBytes()
    private val emptyClasses: Map<String, Long> = liveHeapClasses()

    /** Most bytes a song seen at any state or in between. */
    var peak: Long = 0L
        private set

    /** Bytes a song of the last [settled] or [between]. */
    private fun now(name: String): Long {
        val held: Long = (liveHeapBytes() - empty) / SONGS
        val classes: String = liveHeapClasses()
            .map { (type, bytes) -> type to (bytes - (emptyClasses[type] ?: 0L)) / SONGS }
            .filter { (_, bytes) -> bytes > 0L }
            .sortedByDescending { (_, bytes) -> bytes }
            .take(CLASSES_PRINTED)
            .joinToString { (type, bytes) -> "$type $bytes" }
        println("$way, $name: $held bytes a song ($classes)")
        peak = maxOf(peak, held)
        return held
    }

    /** A state the app rests in. */
    fun settled(name: String): Long = now(name)

    /** A moment between two states. */
    fun between(name: String) {
        now("between, $name")
    }
}

/** Rust's side of the folder's cache: hands out the answers a test pushes. */
private class AnsweringNative(private val beforeAdding: () -> Unit = {}) : MusicFolderNativeCalls {
    private val answers = LinkedBlockingQueue<() -> MusicFolderEventResult?>()
    private val asked = AtomicInteger()
    private var pushed = 0

    /** Hands [answer] to the owner and waits until the owner is done with it. */
    fun answer(answer: () -> MusicFolderEventResult?) {
        answers.put(answer)
        pushed += 1
        awaitAsked(pushed + 1)
    }

    private fun awaitAsked(times: Int) {
        while (asked.get() < times) {
            Thread.sleep(5L)
        }
    }

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) {
        answers.put { null }
    }

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        asked.incrementAndGet()
        return answers.take()()
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean {
        beforeAdding()
        return true
    }

    override fun look(handle: Long, files: Long, ended: Boolean) = Unit

    override fun dropLookFiles(files: Long) = Unit

    override fun flush(handle: Long) = Unit

    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) = Unit

    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) = Unit
}

/** The kept list as the folder's file of [SONGS] songs opens it: every other song measured. */
private fun openedAnswer(pathOf: (Int) -> String): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        event.kind = 1
        event.paths = Array(SONGS, pathOf)
        event.sizes = LongArray(SONGS) { song -> 1_000L + song }
        event.timesNanos = LongArray(SONGS) { song -> (1_700_000_000_000L + song) * 1_000_000L }
        event.gains = FloatArray(SONGS) { song -> if (song % 2 == 0) 0.5f else Float.NaN }
        event.durations = DoubleArray(SONGS) { song -> if (song % 2 == 0) 60.0 else Double.NaN }
        event.kinds = ByteArray(SONGS) { 2 }
        event.peaks = FloatArray(SONGS) { Float.NaN }
    }

/** The answer that ends a look. */
private fun lookedAnswer(): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        event.kind = 2
        event.looked = true
    }

/** No state of a start with a kept folder holds an object for every song. */
@RunWith(RobolectricTestRunner::class)
class FolderStartHeapTest {
    private val application: Application = ApplicationProvider.getApplicationContext()

    @Before
    fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
    }

    private fun ownerOf(
        native: AnsweringNative,
        known: MusicFolderKnownLevels,
        states: States,
        heldLists: MusicFolderHeldLists,
    ): MusicFolderOwner = MusicFolderOwner(
        facadeFor = { folder -> MusicFolderCacheFacade(application, Uri.parse(folder), native) },
        gains = object : MusicFolderGains {
            private var told = false

            override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
                if (!told) {
                    told = true
                    states.between("the kept list's levels are handed on")
                }
            }

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched(folder: String?) = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) = Unit
        },
        control = { task -> task.run() },
        known = known,
        heldLists = heldLists,
    )

    /** The walk of the folder as the app makes it over the list it holds: the folder is as it was. */
    private fun walkOver(listed: PackedTracks, tree: Uri): FolderWalkResult {
        val found = FolderWalkList(unit = tree.toString(), onBatch = null, listed = listed)
        runBlocking {
            for (at in 0 until listed.size) {
                val path: String = listed.pathAt(at)
                found.add(
                    listed.uriAt(at),
                    path,
                    listed.sizeBytesAt(at),
                    listed.modifiedMsAt(at),
                    path.substringAfterLast('/'),
                )
            }
        }
        return found.result(true)
    }

    /** Runs a measuring up to its first song. */
    private fun measureTheFirst(known: MusicFolderKnownLevels, atFirst: () -> Unit) {
        var stop = false
        var reached = false
        val run = BackgroundSweepRun(
            context = application,
            stopped = { stop },
            markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) },
            readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
            writeLedger = { _, _ -> },
            placeOfFolder = { _, _ -> MusicFolderPlace.FILE },
            measuredInFolder = { _, uri -> known.measuredWhole(uri) },
            heldList = { _ -> known.listHeld() },
            showFiles = { _, _, _, _ -> },
            flushFolder = { _ -> },
            registerViews = { _, _ -> },
            exactPeaks = { _, _, _ -> emptySet() },
            measure = { _, _, _ ->
                if (!reached) {
                    reached = true
                    atFirst()
                    stop = true
                }
                SweepOutcome.SKIPPED
            },
            viewLookupsDone = { _, _ -> },
            reportFailures = { _, _ -> },
            needCache = {},
            accessTaken = { _ -> false },
            withdrawNotice = { _ -> },
        )
        runBlocking { run.run() }
        assertTrue("the measuring reached its first song", reached)
    }

    @Test
    fun aStartWithAKeptFolderOfTheIndex() {
        val tree: Uri = listedTree()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val states = States("index")
        val scanned: ListedScan = scanTheIndexedFolder()
        scanned.answer = null
        scanned.library = null
        val listed: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        states.settled("listed")

        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        var lookSampled = false
        val native = AnsweringNative(beforeAdding = {
            if (!lookSampled) {
                lookSampled = true
                states.between("the walk is sent to the folder's file")
            }
        })
        val owner: MusicFolderOwner = ownerOf(native, known, states, NoHeldLists)
        owner.follow { tree.toString() }
        known.adopt(listed)
        // Opened paths are below the chosen folder.
        native.answer { openedAnswer { song -> listed.pathAt(song) } }
        states.settled("kept list read")

        var walk: FolderWalkResult? = walkOver(listed, tree)
        states.between("the walk's answer is held")
        owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
        walk = null
        states.settled("walked")

        native.answer(::lookedAnswer)
        val levelled: Long = states.settled("levels known")
        assertEquals(0.5f, known.trackOf(listed.uriAt(0))?.gain)

        val measuring: Long = run {
            var held = 0L
            measureTheFirst(known) { held = states.settled("measuring") }
            held
        }
        println("index: highest ${states.peak}, levelled $levelled, measuring $measuring")
        assertTrue("a listed folder rests in $levelled bytes a song", levelled <= INDEX_RESTING_CEILING)
        assertTrue("a measuring holds $measuring bytes a song", measuring <= INDEX_RESTING_CEILING + MEASURING_MORE_CEILING)
        assertTrue("a start held ${states.peak} bytes a song at once", states.peak <= INDEX_PEAK_CEILING)
        scanned.search.close()
        owner.follow { null }
    }

    @Test
    fun aStartWithAKeptFolderOfAProviderWithOpaqueAddresses() {
        val tree: Uri = DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "root")
        val directory = File(application.noBackupFilesDir, "held-heap")
        val heldLists = MusicFolderHeldListFiles(directory, seal = { it }, unseal = { it })
        val pathOf: (Int) -> String = { song -> listedFolderOf(song).removePrefix("Music/") + listedNameOf(song) }
        assertTrue(
            heldLists.write(
                tree.toString(),
                List(SONGS) { song ->
                    DocumentsContract.buildDocumentUriUsingTree(tree, "opaque-document-$song").toString() to pathOf(song)
                },
            ),
        )
        LibraryRoot.save(application, tree)
        val states = States("provider")
        val known = MusicFolderKnownLevels(later = { action -> action() })
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        var lookSampled = false
        val native = AnsweringNative(beforeAdding = {
            if (!lookSampled) {
                lookSampled = true
                states.between("the walk is sent to the folder's file")
            }
        })
        val owner: MusicFolderOwner = ownerOf(native, known, states, heldLists)
        // The way of the player's first list: the owner's list, then the rows the player installs.
        var pairs: List<Pair<String, String>>? = runBlocking { owner.listOf(tree.toString()).await() }
        states.between("the held list is read")
        var rows: List<Track>? = rowsOfFileList(pairs!!, owner.takeFileFacts(tree.toString()), tree.toString())
        var scanned: ListedScan = scanListing { onBatch -> rows!!.also { onBatch(it) } }
        pairs = null
        rows = null
        scanned.answer = null
        scanned.library = null
        shadowOf(Looper.getMainLooper()).idle()
        var listed: PackedTracks? = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(listed)
        states.settled("first list shown")

        native.answer { openedAnswer(pathOf) }
        states.settled("kept list read")

        var walk: FolderWalkResult? = walkOver(listed!!, tree)
        // The test keeps no hold of the first list: whoever still has it is the app.
        listed = null
        states.between("the walk's answer is held")
        owner.offerWalk(tree.toString(), walk!!) { tree.toString() }
        // The walk has sizes and times the held list lacked, so the player installs its list in place of the first.
        var walked: List<Track>? = walk!!.tracks
        val oldRef = java.lang.ref.WeakReference(scanned.controller.listedRows()!!.packedRows()!!)
        val walkRef = java.lang.ref.WeakReference(walked!!.packedRows()!!)
        walk = null
        scanned = scanListing(into = scanned) { onBatch -> walked!!.also { onBatch(it) } }
        walked = null
        scanned.answer = null
        scanned.library = null
        shadowOf(Looper.getMainLooper()).idle()
        known.adopt(scanned.controller.listedRows()!!.packedRows()!!)
        states.settled("walked")
        val now = scanned.controller.listedRows()!!.packedRows()!!
        println("highest 0 DEBUG old=${oldRef.get() != null} walk=${walkRef.get() != null} oldIsInstalled=${oldRef.get() === now} knownNow=${known.listHeld() === now} same=${oldRef.get()?.holdsTheSameFiles(now)}")
        println(
            "highest 0 DEBUG path=" + pathTo(
                oldRef.get(),
                listOf(
                    "owner" to owner, "known" to known, "controller" to scanned.controller, "search" to scanned.search,
                    "facts" to HeldTrackFacts, "signatures" to TrackSignatures, "metadata" to TrackCacheMetadata,
                    "invalidation" to MeasureInvalidation,
                ),
            ),
        )

        native.answer(::lookedAnswer)
        val levelled: Long = states.settled("levels known")
        assertEquals(0.5f, known.trackOf(scanned.controller.listedRows()!![0].uri)?.gain)
        println("provider: highest ${states.peak}, levelled $levelled")
        assertTrue("a provider's folder rests in $levelled bytes a song", levelled <= PROVIDER_RESTING_CEILING)
        assertTrue("a start held ${states.peak} bytes a song at once", states.peak <= PROVIDER_PEAK_CEILING)
        scanned.search.close()
        owner.follow { null }
    }
}
