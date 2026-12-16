package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

/** Longest wait for a Search answer in these cases, in seconds. */
private const val ANSWER_WAIT_SECONDS: Long = 30L

/** Feed behavior when the Search library is replaced while a scan feeds it. */
class LibraryFeedTest {
    @Test
    fun aRefusedFeedStopsAndLeavesCompletionToTheNewLibrary() {
        val logs = CopyOnWriteArrayList<String>()
        val answers = LinkedBlockingQueue<SearchAnswer>()
        SearchService(deliver = { answer -> answers.put(answer) }, logger = { line -> logs.add(line) }).use { service ->
            val oldGeneration: Long = service.replaceLibrary(emptyList(), null)
            val feed = LibraryFeed(service, oldGeneration)
            val newGeneration: Long = service.replaceLibrary(listOf("New/kept.flac"), listOf("u-kept"))
            assertFalse(oldGeneration == newGeneration)
            feed.accept(listOf(Track(uri = "old-1", displayPath = "Music/old1.flac")))
            feed.accept(listOf(Track(uri = "old-2", displayPath = "Music/old2.flac")))
            assertEquals(1, logs.count { line -> line.startsWith("search append refused") })
            feed.finish()
            service.query("kept")
            val answer: SearchAnswer = answers.poll(ANSWER_WAIT_SECONDS, TimeUnit.SECONDS)
                ?: error("no Search answer in time")
            assertEquals(1, answer.knownTracks)
            assertFalse("a stale feed must not complete the replacement library", answer.complete)
        }
    }
}
