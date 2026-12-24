// Counts today's track list and the app's packed list at invented libraries: bytes, and times taken in turns.
// Skipped unless MUSIC_PLAYER_MILLION_PROBE names the file the results are appended to.

// The probe has a package of its own among the tests.
package dev.monochromatic.musicplayer.millionlist

// What:     Android's parsed address type.
// Why:      The tree address is built as the app builds it.
//
// In TS you'd write (pseudocode):
// ```ts
// new URL(...)
// ```
import android.net.Uri
// What:     Android's helper that builds document addresses.
// Why:      Today's list holds addresses made by it, and the packed row must come out equal.
//
// In TS you'd write (pseudocode):
// ```ts
// buildDocumentUri(tree, id)
// ```
import android.provider.DocumentsContract
// What:     the lists the player derives from a library.
// Why:      The type of what today installs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BuiltLibrary } from '../core/BuiltLibrary';
// ```
import dev.monochromatic.musicplayer.core.BuiltLibrary
// What:     the app's map of change signatures by address.
// Why:      Today's cost includes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from '../core/TrackSignatures';
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures
// What:     the app's function that derives those lists.
// Why:      It is what runs for every scan batch today.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildLibrary } from '../core/BuiltLibrary';
// ```
import dev.monochromatic.musicplayer.core.buildLibrary
// What:     the app's pages, their entries and the function that makes them.
// Why:      The pages of both sides are the app's own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Page, PageEntry, paginate } from '../core/Pagination';
// ```
import dev.monochromatic.musicplayer.core.Page
import dev.monochromatic.musicplayer.core.PageEntry
import dev.monochromatic.musicplayer.core.paginate
// What:     the app's packed list and its writer.
// Why:      What the plan measures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PackedTracks, PackedTracksBuilder } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedTracksBuilder
// What:     the app's merge of a batch into the sorted list.
// Why:      The other half of a scan batch today.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mergeSortedTracks } from '../core/LibraryIngest';
// ```
import dev.monochromatic.musicplayer.core.mergeSortedTracks
// What:     the app's path order.
// Why:      Today's full sort uses it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { compareByCodePoint } from '../core/Pagination';
// ```
import dev.monochromatic.musicplayer.core.compareByCodePoint
// What:     the search index in the native library.
// Why:      It shows what the paths cost in native memory and what a call across costs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SharedSearchIndex } from './native';
// ```
import dev.monochromatic.musicplayer.search.SharedSearchIndex
// What:     the app's record of one measured level.
// Why:      Today's cost includes one per track.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KnownTrack } from '../MusicFolderKnownLevels';
// ```
import dev.monochromatic.musicplayer.KnownTrack
// What:     the app's holder of measured levels.
// Why:      Today's cost includes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MusicFolderKnownLevels } from '../MusicFolderKnownLevels';
// ```
import dev.monochromatic.musicplayer.MusicFolderKnownLevels
// What:     the app's record of one track.
// Why:      Today's list is a list of these.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Track } from '../Track';
// ```
import dev.monochromatic.musicplayer.Track
// What:     the app's map of scan metadata by address.
// Why:      Today's cost includes it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackCacheMetadata } from '../TrackCacheMetadata';
// ```
import dev.monochromatic.musicplayer.TrackCacheMetadata
// What:     the holder of the metadata record type.
// Why:      The map above stores it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackFingerprint } from '../TrackFingerprint';
// ```
import dev.monochromatic.musicplayer.TrackFingerprint
// What:     Java's file path type.
// Why:      Results are appended to a file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { appendFileSync } from 'node:fs';
// ```
import java.io.File
// What:     the test library's equality check.
// Why:      The packed list must answer what the list today answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from 'node:assert';
// ```
import org.junit.Assert.assertEquals
// What:     the test library's skip: the test counts as skipped when the condition is false.
// Why:      The probe takes minutes and gigabytes, so the suite skips it unless asked.
//
// In TS you'd write (pseudocode):
// ```ts
// test.skipIf(...)
// ```
import org.junit.Assume.assumeTrue
// What:     marks a function as a test.
// Why:      So that the runner runs it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'vitest';
// ```
import org.junit.Test
// What:     names who runs the test class.
// Why:      Android classes need the runner below.
//
// In TS you'd write (pseudocode):
// ```ts
// // configured in the test runner
// ```
import org.junit.runner.RunWith
// What:     a test runner that provides Android's classes on a computer.
// Why:      `Uri` is such a class.
//
// In TS you'd write (pseudocode):
// ```ts
// // a DOM emulation such as happy-dom
// ```
import org.robolectric.RobolectricTestRunner

// What:     `@RunWith(...)` above a class is a decorator naming the runner. `class` holds the test.
// Why:      One test, so the two designs run in the same program.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("probe", () => { test(...) })
// ```
@RunWith(RobolectricTestRunner::class)
class MillionTrackListProbeTest {
    // `?: ""` supplies the value when the left side is null.
    private val report: String = System.getenv("MUSIC_PLAYER_MILLION_PROBE") ?: ""
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun say(line: String) {
        File(report).appendText(line + "\n")
    }

    // Invented names; the é keeps one character that is two bytes.
    private fun pathOf(index: Int): String =
        "Artist %04d/Album %02d/%02d - A Track Titlé %07d.flac".format(index / 120, index / 12 % 10, index % 12, index)

    // `System.gc` asks for a collection; asked four times with pauses, what is left is what is held.
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    // `/proc/self/status` is Linux's page about this process; `VmRSS` is the memory it has in RAM, in KiB.
    private fun residentBytes(): Long = File("/proc/self/status").readLines()
        .first { it.startsWith("VmRSS:") }.filter { it.isDigit() }.toLong() * 1024L

    // `block: () -> Unit` is a function argument, `() => void`. The result is milliseconds.
    private fun timed(block: () -> Unit): Double {
        val start: Long = System.nanoTime()
        block()
        return (System.nanoTime() - start) / 1_000_000.0
    }

    /** What the app holds for a library today, as TrackHeapTest builds it, plus the known levels' keys. */
    private class Today(val tracks: List<Track>, val built: BuiltLibrary, val known: MusicFolderKnownLevels)

    private fun walked(path: String, index: Int): Track {
        val address: String = DocumentsContract.buildDocumentUriUsingTree(treeUri, "primary:Music/$path").toString()
        TrackSignatures.record(address, index + 1L)
        TrackSignatures.recordExact(address, index + 2L)
        TrackCacheMetadata.record(
            address,
            TrackFingerprint.CacheMeta(
                folder = path.substringBeforeLast('/').substringAfterLast('/'),
                name = path.substringAfterLast('/'),
                size = index.toLong(),
                mtimeNs = index.toLong(),
                unit = treeUri.toString(),
            ),
        )
        return Track(uri = address, displayPath = path)
    }

    private fun today(paths: Array<String>): Today {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        // `String(path.toCharArray())` copies the text, so the input's own string is not counted as held.
        val tracks: List<Track> = List(paths.size) { walked(String(paths[it].toCharArray()), it) }
        val built: BuiltLibrary = buildLibrary(tracks)
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched("folder")
        known.opened(
            "folder",
            // `associate` builds a Map from pairs; `a to b` is a pair.
            tracks.associate { it.uri to KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5) },
            failed = false,
        )
        return Today(tracks, built, known)
    }

    /** The address the folder walk gives the file at this path. */
    private fun addressOf(path: String): String =
        DocumentsContract.buildDocumentUriUsingTree(treeUri, "primary:Music/$path").toString()

    // What:     `Array<String>` is the input's paths; `toLong()` widens the index, which stands in for size and time.
    // Why:      the app's builder holding every row, its order not yet made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function added(paths: string[]): PackedTracksBuilder
    // ```
    private fun added(paths: Array<String>): PackedTracksBuilder {
        val builder = PackedTracksBuilder()
        paths.forEachIndexed { index, path ->
            builder.add(
                uri = addressOf(path),
                displayPath = path,
                sizeBytes = index.toLong(),
                modifiedMs = index.toLong(),
                unit = treeUri.toString(),
            )
        }
        return builder
    }

    // What:     `for (position in list.indices)` counts 0 to the last position without reading a row.
    // Why:      every track measured, as today's side holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function packed(paths: string[]): PackedTracks
    // ```
    private fun packed(paths: Array<String>): PackedTracks {
        val list: PackedTracks = added(paths).snapshot()
        val levels = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5)
        for (position in list.indices) {
            list.setKnown(position, levels)
        }
        return list
    }

    // What:     `object : AbstractList<String>() { ... }` makes a one-off read-only list, like an object literal
    //           that implements `ReadonlyArray`.
    // Why:      pages are made from display paths; this one decodes a path when it is asked, keeping none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = { length: list.length, at: (i: number) => list.pathAt(i) };
    // ```
    private fun pathsOf(list: PackedTracks): List<String> = object : AbstractList<String>() {
        override val size: Int get() = list.size

        override fun get(index: Int): String = list.pathAt(index)
    }

    // What:     `List<Page>` is the app's pages.
    // Why:      the time of a screen of rows asked from pages, each row's entry made as it is asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function screensOfPageRows(pages: Page[]): number
    // ```
    private fun screensOfPageRows(pages: List<Page>): Int {
        var seen = 0
        for (screen in 0 until SCREENS) {
            val page: List<PageEntry> = pages[screen % pages.size].entries
            for (row in 0 until ROWS) {
                seen += page[(screen + row) % page.size].name.length
            }
        }
        return seen
    }

    private fun measure(count: Int) {
        val paths: Array<String> = Array(count) { pathOf(it) }
        // Heap: each design alone, from the same empty start.
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        val empty: Long = heapInUse()
        // `var x: T? = ...` may be set to null later, which lets the collector free it.
        var old: Today? = today(paths)
        say("$count\tbytes a track, today\t${(heapInUse() - empty) / count}")
        old = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        val again: Long = heapInUse()
        var list: PackedTracks? = packed(paths)
        var pages: List<Page>? = paginate(pathsOf(list!!))
        say("$count\tbytes a track, packed with pages\t${(heapInUse() - again) / count}")
        // Times: today, packed, today, packed.
        val batch: Array<String> = Array(BATCH) { "Artist %04d/New %04d.flac".format(it % 500, it) }
        val batchTracks: List<Track> = batch.mapIndexed { i, path -> walked(path, count + i) }
        old = today(paths)
        // `Random(7)` is a seeded generator, so every run shuffles alike.
        val mixed: List<Track> = old!!.tracks.shuffled(kotlin.random.Random(7))
        val mixedPaths: Array<String> = Array(count) { mixed[it].displayPath }
        repeat(ROUNDS) { round ->
            say("$count\tround $round build from a listing, today ms\t${timed { today(paths) }}")
            say("$count\tround $round build from a listing, packed ms\t${timed { paginate(pathsOf(packed(paths))) }}")
            say("$count\tround $round full sort, today ms\t${timed { mixed.sortedWith { a, b -> compareByCodePoint(a.displayPath, b.displayPath) } }}")
            // A builder's first list sorts every row. A folder walk hands rows over nearly in path order, another
            // listing may not, so both are timed.
            val inOrder: PackedTracksBuilder = added(paths)
            say("$count\tround $round full sort, packed, listed in path order ms\t${timed { inOrder.snapshot() }}")
            val unsorted: PackedTracksBuilder = added(mixedPaths)
            say("$count\tround $round full sort, packed, listed shuffled ms\t${timed { unsorted.snapshot() }}")
            say("$count\tround $round add $BATCH, today ms\t${timed { buildLibrary(mergeSortedTracks(old!!.tracks, batchTracks)) }}")
            val fresh: PackedTracksBuilder = added(paths)
            fresh.snapshot()
            say("$count\tround $round add $BATCH, packed ms\t${timed {
                for (track in batchTracks) {
                    fresh.add(uri = track.uri, displayPath = track.displayPath, sizeBytes = 1L, modifiedMs = 1L,
                        unit = treeUri.toString())
                }
                paginate(pathsOf(fresh.snapshot()))
            }}")
            // A screen is 20 rows; many screens at scattered places give a time per screen.
            var seen = 0
            say("$count\tround $round 1000 screens of 20 rows, today ms\t${timed {
                for (screen in 0 until SCREENS) {
                    for (row in 0 until ROWS) {
                        seen += old!!.built.uris[(screen * 7919 + row) % count].length
                    }
                }
            }}")
            say("$count\tround $round 1000 screens of 20 rows, packed ms\t${timed {
                for (screen in 0 until SCREENS) {
                    for (row in 0 until ROWS) {
                        seen += list!![(screen * 7919 + row) % count].uri.length
                    }
                }
            }}")
            val last: String = old!!.built.uris[count - 1]
            say("$count\tround $round find one address, today ms\t${timed { seen += old!!.built.uris.indexOf(last) }}")
            say("$count\tround $round find one address, packed ms\t${timed { seen += list!!.positionOfUri(last) }}")
            say("$count\tround $round make pages from paths ms\t${timed { seen += paginate(old!!.built.displayPaths).size }}")
            say("$count\tround $round make pages from the packed list ms\t${timed { seen += paginate(pathsOf(list!!)).size }}")
            say("$count\tround $round 1000 screens of 20 page rows, today ms\t${timed { seen += screensOfPageRows(old!!.built.pages) }}")
            say("$count\tround $round 1000 screens of 20 page rows, packed ms\t${timed { seen += screensOfPageRows(pages!!) }}")
            check(seen > 0)
        }
        // The packed row equals today's row, address included.
        for (position in listOf(0, count / 2, count - 1)) {
            assertEquals(old!!.tracks[position], list!![position])
            assertEquals(position, list!!.positionOfUri(old!!.tracks[position].uri))
        }
        // The native search index: its memory, a search over all, and the bare cost of a call across.
        old = null
        pages = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        heapInUse()
        val before: Long = residentBytes()
        val index = SharedSearchIndex(0UL)
        say("$count\thand all paths to the search index ms\t${timed { check(index.append(0UL, paths.asList())) }}")
        heapInUse()
        say("$count\tsearch index resident bytes a track\t${(residentBytes() - before) / count}")
        repeat(ROUNDS) { round ->
            say("$count\tround $round search over all, one hit ms\t${timed { index.search("0000042") }}")
            say("$count\tround $round search over all, many hits ms\t${timed { index.search("track") }}")
            say("$count\tround $round 10000 calls into the library ms\t${timed { repeat(10_000) { index.trackCount() } }}")
        }
        index.close()
        list = null
    }

    @Test
    fun countsTodaysListAgainstThePackedOne() {
        assumeTrue(report.isNotEmpty())
        measure(10_000)
        measure(1_000_000)
    }

    // `companion object` with `const val` holds the class's constants, like `static readonly`.
    private companion object {
        const val BATCH: Int = 4096
        const val ROUNDS: Int = 3
        const val SCREENS: Int = 1000
        const val ROWS: Int = 20
    }
}
