// A packed list fed to the Search index as it stands: hits carry the addresses the list makes, with letters that
// an address must encode.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.SearchAnswer
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchService
import dev.monochromatic.musicplayer.core.SearchState
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class SearchIntakePackedTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    @Test
    fun aHitInAPackedListCarriesThatTracksAddress() {
        // Added out of path order, so a position in the list is not the order of adding.
        val paths = listOf("Zoë/100% sure.flac", "Ana/# one é.flac", "root %23.flac")
        val builder = PackedTracksBuilder()
        val uris: Map<String, String> = paths.associateWith { path ->
            DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString()
        }
        paths.forEach { builder.add(uri = uris.getValue(it), displayPath = it, sizeBytes = 1L, modifiedMs = 1L) }
        val answers = LinkedBlockingQueue<SearchAnswer>()
        SearchService(deliver = { answers.put(it) }).use { service ->
            service.replaceLibrary(builder.snapshot())
            for ((query, path) in listOf("sure" to paths[0], "one" to paths[1], "root" to paths[2])) {
                val sequence = service.query(query)
                var answer: SearchAnswer
                do {
                    answer = answers.poll(30L, TimeUnit.SECONDS) ?: error("no answer to $query")
                } while (answer.sequence != sequence || answer.refresh)
                val row = (answer.state as SearchState.Results).items.single { it.kind == SearchResultKind.TRACK }
                assertEquals(uris.getValue(path), row.trackUri)
            }
        }
    }
}
