// Host tests of one-place path and track-URI translation for both provider kinds.

// What:     `package dev.monochromatic.musicplayer` places these tests beside the translation they exercise.
// Why:      the translation uses Android URI and DocumentsContract helpers that Robolectric runs on the host.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.net.Uri` parses the track URIs the translation returns.
// Why:      reading the document id back checks the URI really carries the expected encoded id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` builds tree and document URIs.
// Why:      the same framework builders production uses must encode special characters once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import ...EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the provider with path-based document ids.
// Why:      one test covers its prefix and URI derivation while another covers an opaque provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY

// What:     `import org.junit.Assert.assertEquals` checks exact translated text.
// Why:      a percent sign, colon or non-ASCII character changed by translation must fail visibly.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertNull` checks paths outside the opened folder are refused.
// Why:      sibling names and unrelated opaque ids must not translate into the opened folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertNull

// What:     `import java.util.concurrent.CountDownLatch` is a gate threads wait at until another opens it.
// Why:      both writing threads must start together, or they would hardly ever overlap.
//
// In TS you'd write (pseudocode):
// ```ts
// const gate = Promise.withResolvers<void>();
// ```
import java.util.concurrent.CountDownLatch

// What:     `import org.junit.Test` declares one test method.
// Why:      each provider kind and edge name has its own failing test if translation regresses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "vitest";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches the Robolectric runner.
// Why:      framework URI builders and document-id parsing run on the host JVM through Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to selecting the jsdom test environment
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` supplies the Android framework shadows.
// Why:      DocumentsContract static helpers are framework code unavailable on a plain JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // equivalent to a jsdom environment annotation
// ```
import org.robolectric.RobolectricTestRunner

/** Authority of a test provider whose document ids are opaque and may hold punctuation. */
private const val OPAQUE_PROVIDER_AUTHORITY: String = "com.example.opaque.documents"

/** Folder holding the cache in the external-storage tests. */
private const val BASE_FOLDER_ID: String = "primary:Music"

/** Opened folder inside the cache folder, named with a colon, percent sign and non-ASCII text. */
private const val OPENED_FOLDER_NAME: String = "Albüm 50%: live"

/** Relative track path with percent signs, colons, non-ASCII folders and a non-ASCII file name. */
private const val SPECIAL_TRACK_PATH: String = "01 100% Real: Mix/日本語/é.flac"

/** Opaque document id holding a slash, colon, percent sign and non-ASCII text. */
private const val OPAQUE_DOCUMENT_ID: String = "opaque/doc:50%é"

/** Opened folder id of the opaque provider, also holding punctuation. */
private const val OPAQUE_TREE_ID: String = "tree/root:100%é"

/** Relative track path used with the opaque provider. */
private const val OPAQUE_TRACK_PATH: String = "Album 100%/Track: 1 é.flac"

/** How many tracks each thread of the concurrent test remembers, enough for the maps to grow many times. */
private const val TRACKS_PER_THREAD: Int = 20_000

/** JUnit timeout of the concurrent test in milliseconds; a plain map can loop for ever instead of failing. */
private const val CONCURRENCY_TIMEOUT_MILLIS: Long = 120_000L

/**
 * Host tests of path and track-URI translation.
 *
 * What:
 * `class MusicFolderPathsTest` checks both directions for external-storage and opaque document ids.
 * Why:
 * one wrong prefix or encoding marks files gone or loses their levels on the next launch.
 */
@RunWith(RobolectricTestRunner::class)
class MusicFolderPathsTest {
    /** Tree URI of one folder of the external storage provider. */
    private fun externalTree(id: String): Uri =
        DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, id)

    /** Tree URI of one folder of the opaque test provider. */
    private fun opaqueTree(id: String): Uri =
        DocumentsContract.buildTreeDocumentUri(OPAQUE_PROVIDER_AUTHORITY, id)

    /** External provider prefix and URI translation survive special names in both directions. */
    @Test
    fun externalProviderTranslatesSpecialNamesBothWaysWhenCacheLiesAbove() {
        /** Opened folder id below the base folder. */
        val openedId: String = "$BASE_FOLDER_ID/$OPENED_FOLDER_NAME"
        /** Translation over the external provider with its cache in the folder above. */
        val paths = MusicFolderPaths(externalTree(openedId), BASE_FOLDER_ID)
        assertEquals(OPENED_FOLDER_NAME, paths.openedPrefix)
        /** Cache-root path of the special track. */
        val cachePath: String = "$OPENED_FOLDER_NAME/$SPECIAL_TRACK_PATH"
        assertEquals(SPECIAL_TRACK_PATH, paths.openedPathOfCachePath(cachePath))
        assertEquals(cachePath, paths.cachePathOfOpenedPath(SPECIAL_TRACK_PATH))
        assertNull(paths.openedPathOfCachePath("${OPENED_FOLDER_NAME}2/$SPECIAL_TRACK_PATH"))
        /** Track URI built from the cache path. */
        val uri: String = paths.trackUriOfCachePath(cachePath) ?: error("track URI expected")
        assertEquals("$BASE_FOLDER_ID/$OPENED_FOLDER_NAME/$SPECIAL_TRACK_PATH", DocumentsContract.getDocumentId(Uri.parse(uri)))
        assertEquals(SPECIAL_TRACK_PATH, paths.openedPathOfTrackUri(uri))
        assertEquals(cachePath, paths.cachePathOfTrackUri(uri))
    }

    /** A volume-root opened folder appends a child path without a doubled slash. */
    @Test
    fun externalRootFolderBuildsTheChildDocumentIdWithoutExtraSlash() {
        /** Translation over the volume root folder. */
        val paths = MusicFolderPaths(externalTree("primary:"), "primary:")
        assertEquals("", paths.openedPrefix)
        /** Track URI below the volume root. */
        val uri: String = paths.trackUriOfOpenedPath("Music/a.flac") ?: error("track URI expected")
        assertEquals("primary:Music/a.flac", DocumentsContract.getDocumentId(Uri.parse(uri)))
        assertEquals("Music/a.flac", paths.openedPathOfTrackUri(uri))
    }

    /** Opaque document ids map through the walk in both directions without splitting on punctuation. */
    @Test
    fun opaqueProviderMapsIdsWithPunctuationBothWays() {
        /** Translation over a provider whose document ids say nothing about paths. */
        val paths = MusicFolderPaths(opaqueTree(OPAQUE_TREE_ID), OPAQUE_TREE_ID)
        assertEquals("", paths.openedPrefix)
        /** Track URI the walk discovered for the opaque document id. */
        val uri: String = DocumentsContract.buildDocumentUriUsingTree(
            opaqueTree(OPAQUE_TREE_ID),
            OPAQUE_DOCUMENT_ID,
        ).toString()
        paths.rememberWalkTrack(OPAQUE_TRACK_PATH, uri)
        assertEquals(uri, paths.trackUriOfOpenedPath(OPAQUE_TRACK_PATH))
        assertEquals(OPAQUE_TRACK_PATH, paths.openedPathOfTrackUri(uri))
        assertEquals(uri, paths.trackUriOfCachePath(OPAQUE_TRACK_PATH))
        assertEquals(OPAQUE_TRACK_PATH, paths.cachePathOfTrackUri(uri))
        /** URI of another document the walk never reported. */
        val unknownUri: String = DocumentsContract.buildDocumentUriUsingTree(
            opaqueTree(OPAQUE_TREE_ID),
            "other/doc",
        ).toString()
        assertNull(paths.openedPathOfTrackUri(unknownUri))
        assertNull(paths.trackUriOfOpenedPath("not/walked.flac"))
    }

    /** Songs read from packed rows are found both ways, and one a later whole walk lacks is still named. */
    @Test
    fun aWholeWalkReplacesTheRowsAndStillNamesWhatLeft() {
        /** Translation over a provider whose addresses no path gives. */
        val paths = MusicFolderPaths(opaqueTree(OPAQUE_TREE_ID), OPAQUE_TREE_ID)
        /** Address of an invented document. */
        fun address(id: String): String =
            DocumentsContract.buildDocumentUriUsingTree(opaqueTree(OPAQUE_TREE_ID), id).toString()
        /** Rows of the songs named. */
        fun rowsOf(vararg songs: Pair<String, String>): PackedTracks {
            val built = PackedTracksBuilder()
            for ((id, path) in songs) {
                built.add(uri = address(id), displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
            }
            return built.snapshot()
        }
        paths.rememberRows(rowsOf("one" to "a.flac", "two" to "b.flac"), whole = false)
        // A walk that was not whole adds to what is held.
        paths.rememberRows(rowsOf("three" to "c.flac"), whole = false)
        assertEquals(address("three"), paths.trackUriOfOpenedPath("c.flac"))
        assertEquals(address("one"), paths.trackUriOfOpenedPath("a.flac"))
        // A whole walk: a moved document takes its path's place, and a song that left keeps its name.
        paths.rememberRows(rowsOf("four" to "a.flac"), whole = true)
        assertEquals(address("four"), paths.trackUriOfOpenedPath("a.flac"))
        assertEquals("a.flac", paths.openedPathOfTrackUri(address("four")))
        assertEquals(address("two"), paths.trackUriOfOpenedPath("b.flac"))
        assertEquals("b.flac", paths.openedPathOfTrackUri(address("two")))
        assertEquals(address("three"), paths.trackUriOfOpenedPath("c.flac"))
    }

    /** Tracks remembered by two threads at once are all found afterwards. */
    @Test(timeout = CONCURRENCY_TIMEOUT_MILLIS)
    fun rememberingFromTwoThreadsLosesNoTrack() {
        /** Translation over a provider whose tracks are only known from the walk. */
        val paths = MusicFolderPaths(opaqueTree(OPAQUE_TREE_ID), OPAQUE_TREE_ID)
        /** Track URIs each thread remembers, built before any thread starts so the threads only fill the maps. */
        val tracks: List<List<String>> = List(2) { writer ->
            List(TRACKS_PER_THREAD) { index ->
                DocumentsContract.buildDocumentUriUsingTree(
                    opaqueTree(OPAQUE_TREE_ID),
                    "doc-$writer-$index",
                ).toString()
            }
        }
        /** Gate that lets both threads start filling at the same moment. */
        val gate = CountDownLatch(1)
        /** Threads filling the shared maps. */
        val writers: List<Thread> = tracks.mapIndexed { writer, uris ->
            Thread {
                gate.await()
                uris.forEachIndexed { index, uri -> paths.rememberWalkTrack("$writer/$index.flac", uri) }
            }.apply { start() }
        }
        gate.countDown()
        writers.forEach { thread -> thread.join() }
        /** Tracks one of the two directions no longer finds. */
        var lost = 0
        tracks.forEachIndexed { writer, uris ->
            uris.forEachIndexed { index, uri ->
                if (paths.trackUriOfOpenedPath("$writer/$index.flac") != uri ||
                    paths.openedPathOfTrackUri(uri) != "$writer/$index.flac"
                ) {
                    lost += 1
                }
            }
        }
        assertEquals(0, lost)
    }
}
