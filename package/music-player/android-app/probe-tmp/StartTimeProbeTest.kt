package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import kotlinx.coroutines.runBlocking
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

private const val SONGS: Int = 100_000
private const val ROUNDS: Int = 9
private const val OPAQUE: String = "invented.documents"

private class ProbeNative : MusicFolderNativeCalls {
    private val queue = LinkedBlockingQueue<() -> MusicFolderEventResult?>()
    @Volatile private var drained = CountDownLatch(1)

    fun give(answers: List<MusicFolderEventResult>) {
        drained = CountDownLatch(1)
        answers.forEach { answer -> queue.put { answer } }
        val latch = drained
        queue.put { latch.countDown(); queue.take()() }
        latch.await()
    }

    override fun create(store: MusicFolderCache): Long = 1L
    override fun release(handle: Long) { queue.put { null } }
    override fun nextEvent(handle: Long): MusicFolderEventResult? = queue.take()()
    override fun newLookFiles(): Long = 1L
    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean = true
    override fun look(handle: Long, files: Long, ended: Boolean) = Unit
    override fun dropLookFiles(files: Long) = Unit
    override fun flush(handle: Long) = Unit
    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) = Unit
    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) = Unit
}

@RunWith(RobolectricTestRunner::class)
class StartTimeProbeTest {
    private val application: Application = ApplicationProvider.getApplicationContext()
    private val times = LinkedHashMap<String, MutableList<Long>>()

    private fun <T> timed(name: String, work: () -> T): T {
        val began = System.nanoTime()
        val answer = work()
        times.getOrPut(name) { ArrayList() }.add((System.nanoTime() - began) / 1_000_000L)
        return answer
    }

    private fun ownerOf(native: ProbeNative, known: MusicFolderKnownLevels, held: MusicFolderHeldLists) = MusicFolderOwner(
        facadeFor = { folder -> MusicFolderCacheFacade(application, Uri.parse(folder), native) },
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
        heldLists = held,
    )

    private fun walk(listed: PackedTracks, tree: Uri) = FolderWalkList(unit = tree.toString(), onBatch = null, listed = listed).let { found ->
        runBlocking {
            for (at in 0 until listed.size) {
                val path = listed.pathAt(at)
                found.add(listed.uriAt(at), path, 1_000L + at, 1_700_000_000_000L + at, path.substringAfterLast('/'))
            }
        }
        found.result(true)
    }

    private fun looked() = listOf(MusicFolderEventResult().also { it.kind = 2; it.looked = true })

    private fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
    }

    private fun index(early: Boolean) {
        clear()
        val tree = listedTree()
        val paths = List(SONGS) { listedFolderOf(it).removePrefix("Music/") + listedNameOf(it) }
        val known = MusicFolderKnownLevels(later = { it() })
        val native = ProbeNative()
        val owner = ownerOf(native, known, NoHeldLists)
        owner.follow { tree.toString() }
        val answers = keptAnswers(SONGS, paths::get)
        if (early) timed("kept list read before the list is installed") { native.give(answers) }
        val scanned = timed("index: listed and shown") { scanTheIndexedFolder() }
        scanned.answer = null
        scanned.library = null
        val listed = scanned.controller.listedRows()!!.packedRows()!!
        timed(if (early) "installed list takes the levels over" else "levels adopt") { known.adopt(listed) }
        if (!early) timed("kept list read after the list is installed") { native.give(answers) }
        timed("walk, offered and answered") {
            owner.offerWalk(tree.toString(), walk(listed, tree)) { tree.toString() }
            native.give(looked())
        }
        if (!early) timed("the sweep lists the index") { sweepListing(application, tree, listed) }
        scanned.search.close()
        owner.follow { null }
    }

    private fun provider() {
        clear()
        val tree = DocumentsContract.buildTreeDocumentUri(OPAQUE, "root")
        val held = MusicFolderHeldListFiles(File(application.noBackupFilesDir, "held-probe"), seal = { it }, unseal = { it })
        val pathOf: (Int) -> String = { listedFolderOf(it).removePrefix("Music/") + listedNameOf(it) }
        held.write(tree.toString(), List(SONGS) {
            DocumentsContract.buildDocumentUriUsingTree(tree, "opaque-document-$it").toString() to pathOf(it)
        })
        val known = MusicFolderKnownLevels(later = { it() })
        val native = ProbeNative()
        val owner = ownerOf(native, known, held)
        val scanned = timed("provider: first song shown from the held list") {
            val pairs = runBlocking { owner.listOf(tree.toString()).await() }
            val rows = rowsOfFileList(pairs, owner.takeFileFacts(tree.toString()), tree.toString())
            scanListing { onBatch -> rows.also { onBatch(it) } }
        }
        val listed = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(listed)
        timed("provider: kept list read") { native.give(keptAnswers(SONGS, pathOf)) }
        timed("provider: walk, offered and answered") {
            owner.offerWalk(tree.toString(), walk(listed, tree)) { tree.toString() }
            native.give(looked())
        }
        scanned.search.close()
        owner.follow { null }
    }

    @Test
    fun timeTheStart() {
        val tree = listedTree()
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        repeat(ROUNDS) {
            index(early = false)
            index(early = true)
            provider()
        }
        times.forEach { (name, all) ->
            val kept = all.drop(all.size / ROUNDS * 2).sorted()
            println("PROBE|$name|median ${kept[kept.size / 2]}|min ${kept.first()}|max ${kept.last()}")
        }
    }
}
