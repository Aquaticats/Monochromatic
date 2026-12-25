package dev.monochromatic.musicplayer

import android.net.Uri
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs in the kept list: enough for the cost of one to show above what the test itself holds. */
private const val SONGS: Int = 20_000

/** Folders the songs lie in. */
private const val FOLDERS: Int = 200

/** Most bytes one song of a kept list may stay in memory with; a pair with its own address takes several times it. */
private const val MOST_BYTES_A_SONG: Long = 120L

private const val FOLDER: String = "content://com.android.externalstorage.documents/tree/primary%3AMusic"

/** A library that answers once and names a track the way the device's own storage provider does. */
private class AddressingLibrary : MusicFolderFacade {
    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()
    val named: AtomicInteger = AtomicInteger()

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String {
        named.incrementAndGet()
        return FOLDER + "/document/" + Uri.encode("primary:Music/$path")
    }

    override fun close() {
        answers.put(Unit)
    }
}

/** What the list of a folder's file costs the process that keeps it. */
@RunWith(RobolectricTestRunner::class)
class MusicFolderKeptListCostTest {
    private val library: AddressingLibrary = AddressingLibrary()

    private val owner: MusicFolderOwner = MusicFolderOwner(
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

    /** The paths are made here, so that nothing of the test keeps them after the answer. */
    private fun answerWithEveryLevel() {
        val paths: List<String> = List(SONGS) { song -> "Artist ${song % FOLDERS}/Some song title $song.opus" }
        val levels: List<MusicFolderLevel> = paths.map { path -> MusicFolderLevel(path = path, gain = 0.5f, kind = 2) }
        library.answers.put(MusicFolderAnswer.Opened(paths = paths, levels = levels))
    }

    /** Each song is named once, and the owner keeps the packed list in place of a pair a song. */
    @Test(timeout = 60_000L)
    fun aKeptListIsNamedOnceAndHeldPacked() {
        owner.follow { FOLDER }
        val list = owner.listOf(FOLDER)
        val before: Long = liveHeapBytes()
        answerWithEveryLevel()
        while (!list.isCompleted) {
            Thread.sleep(10L)
        }
        owner.takeFileFacts(FOLDER)
        assertEquals("addresses made", SONGS, library.named.get())
        // The levels known by address are not the list's: they are taken out of the measure below.
        owner.known.opened(FOLDER, emptyMap(), false)
        val bytesASong: Long = (liveHeapBytes() - before) / SONGS
        assertEquals(SONGS, list.getCompleted().size)
        assertTrue("$bytesASong bytes a song", bytesASong <= MOST_BYTES_A_SONG)
    }
}
