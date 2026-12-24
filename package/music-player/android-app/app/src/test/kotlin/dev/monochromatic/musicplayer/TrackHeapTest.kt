// Holds the heap one track takes in the app's Kotlin maps and lists to a ceiling, and checks that
// the pieces which keep it there are shared. The counts are taken on the host's JVM, not on ART.

package dev.monochromatic.musicplayer

// What:     each `import` makes one name of another package usable here without its full path.
// Why:      the test builds the addresses with Android's own class, the library with the app's
//           own builder, and asserts with JUnit under Robolectric (Android's classes on the host).
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildDocumentUriUsingTree, buildLibrary, TrackSignatures } from "./app";
// ```
import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.AppendedPathsAndAddresses
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE
import dev.monochromatic.musicplayer.core.LibraryFeed
import dev.monochromatic.musicplayer.core.LibraryIngest
import dev.monochromatic.musicplayer.core.SearchService
import dev.monochromatic.musicplayer.core.TrackSignatures
import java.util.concurrent.Executors
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `private const val` declares a file-private compile-time constant. `Int` is a 32-bit
//           whole number (its siblings are `Long` and `Short`).
// Why:      enough tracks that the collector's leftovers vanish in the per-track figure, few
//           enough to build in seconds. `Int` because a list is indexed by `Int`.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACKS = 20_000;
// ```
private const val TRACKS: Int = 20_000

// What:     `Long` is a 64-bit whole number; `L` marks the literal as one.
// Why:      the most heap one track may take in the structures built below. It is what was
//           reached when this test was written, with room for the collector's own noise. `Long`
//           because the heap's size is reported as `Long`.
//
// In TS you'd write (pseudocode):
// ```ts
// const BYTES_PER_TRACK_CEILING = 605;
// ```
private const val BYTES_PER_TRACK_CEILING: Long = 605L

/** The heap one track takes, and the sharing that keeps it down. */
@RunWith(RobolectricTestRunner::class)
class TrackHeapTest {
    /** The granted tree of a phone's own storage, the case most libraries are in. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    /** Empties the process-wide maps, so no earlier test's entries are counted or shared. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
    }

    /** Builds an invented path below the tree, shaped as artist, album and title. */
    private fun pathOf(index: Int): String =
        "Artist %04d/Album %02d/%02d - A Track Title %07d.flac".format(index / 120, index / 12 % 10, index % 12, index)

    /** Builds the address of one invented track, a new string at every call. */
    private fun uriOf(path: String): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString()

    /** Records one track in the two process-wide maps as the folder walk does, and returns it. */
    private fun walked(index: Int): Track {
        /** Path below the tree. */
        val path: String = pathOf(index)
        /** Address of the track. */
        val uri: String = uriOf(path)
        TrackSignatures.record(uri, index.toLong() + 1L)
        TrackSignatures.recordExact(uri, index.toLong() + 2L)
        TrackCacheMetadata.record(
            uri,
            TrackFingerprint.CacheMeta(
                folder = path.substringBeforeLast('/').substringAfterLast('/'),
                name = path.substringAfterLast('/'),
                size = index.toLong(),
                mtimeNs = index.toLong(),
                unit = tree.toString(),
            ),
        )
        return Track(uri = uri, displayPath = path)
    }

    private fun histogram(): Map<String, Long> {
        val server = Class.forName("java.lang.management.ManagementFactory").getMethod("getPlatformMBeanServer").invoke(null)
        val nameClass = Class.forName("javax.management.ObjectName")
        val name = nameClass.getConstructor(String::class.java).newInstance("com.sun.management:type=DiagnosticCommand")
        val text = Class.forName("javax.management.MBeanServer")
            .getMethod("invoke", nameClass, String::class.java, Array<Any>::class.java, Array<String>::class.java)
            .invoke(server, name, "gcClassHistogram", arrayOf<Any>(arrayOf<String>()), arrayOf(Array<String>::class.java.name)) as String
        return text.lineSequence().mapNotNull { line ->
            val parts = line.trim().split(Regex(" +"))
            if (parts.size >= 4 && parts[0].endsWith(":")) parts[3] to parts[2].toLong() else null
        }.toMap()
    }

    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        /** The JVM's own account of its heap. */
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    // The answer is built in its own function: built in the test's body, the map under construction
    // stays in a slot of the test's frame and the collector counts the addresses it holds.
    /** Returns a whole measurement of every track, under addresses built anew as the owner does. */
    private fun answerFor(tracks: List<Track>): Map<String, KnownTrack> = tracks.associate { track ->
        uriOf(track.displayPath) to KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5)
    }

    // The walk's songs are made and let go inside this function, so what stays counted is what the
    // ingest's own answer keeps of them.
    /** Takes every invented track through the scan's ingest and returns the library it ends with. */
    private fun scanned(paths: MusicFolderPaths): BuiltLibrary {
        /** The Search the ingest would feed; finishing alone sends it nothing. */
        val service = SearchService(deliver = {})
        /** The ingest of this scan. */
        val ingest = LibraryIngest(
            feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
            install = { true },
            executor = Executors.newSingleThreadScheduledExecutor(),
            minIntervalNanos = Long.MAX_VALUE / 8,
        )
        try {
            (0 until TRACKS).chunked(LIBRARY_BATCH_SIZE).forEach { numbers ->
                ingest.accept(
                    numbers.map { index ->
                        walked(index).also { track -> paths.rememberWalkTrack(track.displayPath, track.uri) }
                    },
                )
            }
            return ingest.finish().built
        } finally {
            ingest.cancel()
            service.close()
        }
    }

    // Everything the songs put on the heap, in one object, so that letting this object go lets all of it go.
    /** What holds the songs after a scan: the library, the folder's file's levels and its path translations. */
    private class Holders(val built: BuiltLibrary, val known: MusicFolderKnownLevels, val paths: MusicFolderPaths)

    // Built in its own function, so no local of the test's frame goes on holding a part of it.
    /** Takes every invented track through a scan and measures it, as the app holds it afterwards. */
    private fun held(): Array<Holders?> {
        /** The music folder's path translations, filled as after a walk. */
        val paths = MusicFolderPaths(tree, "primary:Music")
        /** The library the screen and the queue are built from, taken in as a scan takes it. */
        val built: BuiltLibrary = scanned(paths)
        /** What the folder's file knows, every track measured, under addresses built anew as the owner does. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched("folder")
        known.opened("folder", answerFor(built.tracks), failed = false)
        assertTrue(built.uris.size == TRACKS && known.trackOf(built.uris[0]) != null && paths.openedPrefix.isEmpty())
        return arrayOf(Holders(built, known, paths))
    }

    // The count is what letting the songs go frees, not the growth since the test began: earlier tests of the same
    // JVM leave things that are collected, or loaded for the first time, while this test runs, and those would be
    // counted for or against the songs. They are on the heap both with the songs and without them, so they cancel.
    /** A library with every track measured stays under the ceiling per track. */
    @Test
    fun oneTrackTakesNoMoreHeapThanItDidWhenThisWasWritten() {
        val histogramBefore = histogram()
        /** Heap in use before anything of the library exists. */
        val before: Long = heapInUse()
        /** The holders of everything the songs put on the heap. */
        val songs: Array<Holders?> = held()
        /** Heap in use with the songs held. */
        val with: Long = heapInUse()
        songs[0] = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        /** Heap in use once they are let go. */
        val without: Long = heapInUse()
        /** Bytes each track added. */
        val perTrack: Long = (with - without) / TRACKS
        println("heap per track: $perTrack bytes")
        println("heap per track counted as growth since the start: ${(with - before) / TRACKS} bytes")
        println("heap changed beside the songs: ${without - before} bytes")
        val histogramAfter = histogram()
        (histogramBefore.keys + histogramAfter.keys)
            .map { it to ((histogramAfter[it] ?: 0L) - (histogramBefore[it] ?: 0L)) }
            .sortedByDescending { kotlin.math.abs(it.second) }.take(30)
            .forEach { println("beside ${it.second} ${it.first}") }
        assertTrue("one track takes $perTrack bytes of heap", perTrack <= BYTES_PER_TRACK_CEILING)
    }

    /** The folder's file's answer keeps the walk's own address string, not a second copy of it. */
    @Test
    fun knownLevelsKeepTheAddressTheWalkHolds() {
        /** The walked track. */
        val track: Track = walked(0)
        /** The keys the known levels hand back. */
        val told: MutableList<String> = ArrayList()
        /** Known levels running their callbacks at once. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.changed = { uris -> told.addAll(uris) }
        known.switched("folder")
        known.opened("folder", mapOf(uriOf(track.displayPath) to KnownTrack(gain = 0.5f)), failed = false)
        assertSame(track.uri, told.single())
    }

    /** Two tracks of one album share the album's name and the tree's address. */
    @Test
    fun tracksOfOneFolderShareItsName() {
        /** First track of the album. */
        val first: Track = walked(0)
        /** Second track of the same album. */
        val second: Track = walked(1)
        assertSame(TrackCacheMetadata.of(first.uri)!!.folder, TrackCacheMetadata.of(second.uri)!!.folder)
        assertSame(TrackCacheMetadata.of(first.uri)!!.unit, TrackCacheMetadata.of(second.uri)!!.unit)
    }
}
