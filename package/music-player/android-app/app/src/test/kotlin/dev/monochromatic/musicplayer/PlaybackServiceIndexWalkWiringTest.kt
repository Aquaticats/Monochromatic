// Cases of the playback service wiring the remembered index-versus-walk difference, the folder walk gate and the
// waiting saved selection into its launch, rescan and save paths.

// What:     `package dev.monochromatic.musicplayer` places this test beside `PlaybackService`, whose wiring it pins.
// Why:      the service builds the native engine in onCreate, which a host JVM cannot construct, so these cases read
//           the service source text the way `PlaybackServiceForegroundStartTest` does.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import java.io.File` locates the service source file above the test working directory.
// Why:      the source is read as text on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "node:fs";
// ```
import java.io.File

// What:     `import org.junit.Assert.assertEquals` compares the number of index listings that announce a walk.
// Why:      a listing that forgets it would let a new cache start too early.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` checks that a cancelled walk tells the cache nothing.
// Why:      a cancelled walk has not brought every time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertTrue` checks each required wiring call is present.
// Why:      a removed call would otherwise only show on a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks each method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `private const val HELD_TREE_OVERLAY_SITES: Int = 2` is the number of service paths that overlay a held
//           folder's listing: the launch and the rescan.
// Why:      checking the count against a named constant keeps the relation in the case visible.
//
// In TS you'd write (pseudocode):
// ```ts
// const HELD_TREE_OVERLAY_SITES = 2;
// ```
private const val HELD_TREE_OVERLAY_SITES: Int = 2

// What:     `private const val INDEX_LISTING_SITES: Int = 3` is the number of service paths that register a listing from
//           the media index: the launch, a picked folder and the rescan.
// Why:      each of them is followed by a walk, and the peak cache has to know.
//
// In TS you'd write (pseudocode):
// ```ts
// const INDEX_LISTING_SITES = 3;
// ```
private const val INDEX_LISTING_SITES: Int = 3

/** Number of complete branches in the analysis service that store the media index mark. */
private const val COMPLETE_LOOK_SITES: Int = 2

/** Number of service paths that report an unread library instead of opening an empty one. */
private const val UNREAD_LOAD_FAILURE_SITES: Int = 5

/** Pins the playback service calls that keep the index listing, the walk gate and the waiting selection. */
class PlaybackServiceIndexWalkWiringTest {
    /** Reads one Kotlin source file of the app, wherever Gradle starts the test JVM. */
    private fun source(relative: String): String {
        /** Path tail below the Android app module. */
        val tail: String = "src/main/kotlin/dev/monochromatic/musicplayer/" + relative
        /** Candidate roots from the app module up to the repository root. */
        val roots: List<String> = listOf(
            "",
            "app/",
            "package/music-player/android-app/",
            "package/music-player/android-app/app/",
        )
        /** First ancestor directory holding the source file. */
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** Candidate file under this root. */
                val file: File = File(dir, root + tail)
                if (file.isFile) {
                    return file.readText()
                }
            }
            dir = dir.parentFile
        }
        error("the source file $tail was not found above ${System.getProperty("user.dir")}")
    }

    /** Keeps only code lines of [source], dropping comment lines so comments cannot satisfy an assertion. */
    private fun codeOnly(source: String): String = source.lines()
        .filterNot { line ->
            /** Trimmed start of this line. */
            val trimmed: String = line.trimStart()
            trimmed.startsWith("//") || trimmed.startsWith("/*") || trimmed.startsWith("*")
        }
        .joinToString(separator = "\n")

    /** The service overlays every index listing, records the walk difference and gates the unseen walk. */
    @Test(timeout = 10_000L)
    fun theServiceOverlaysListingsAndGatesTheUnseenWalk() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertTrue(
            "the launch overlays the held folder's listing",
            service.contains("FolderIndexWalkOverlay.apply(folderKey = heldTree.toString(), indexed = rawIndexed)"),
        )
        assertTrue(
            "the folder pick overlays the picked folder's listing",
            service.contains("FolderIndexWalkOverlay.apply(folderKey = treeUri.toString(), indexed = rawIndexed)"),
        )
        assertTrue(
            "the rescan overlays the held folder's listing",
            Regex(
                """FolderIndexWalkOverlay\.apply\(folderKey = heldTree\.toString\(\), indexed = rawIndexed\)""",
            ).findAll(service).count() >= HELD_TREE_OVERLAY_SITES,
        )
        assertTrue(
            "the finished walk records its index-versus-walk difference",
            service.contains("FolderIndexWalkOverlay.record("),
        )
        assertTrue(
            "the return to the front asks the walk gate",
            service.contains("FolderWalkGate.needsWalk(") && service.contains("FolderWalkGate.recordFinishedWalk("),
        )
        assertTrue(
            "the folder observer counts reports for the gate",
            service.contains("folderChangeCount += 1"),
        )
    }

    /** The peak cache hears that a walk ended when it failed or was left out, and never from a cancelled one. */
    @Test(timeout = 10_000L)
    fun theCacheHearsOfAFailedAndASkippedWalkButNotOfACancelledOne() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        /** The walk's own function, up to the next member. */
        val walk: String = service.substringAfter("private fun startBackgroundWalk(").substringBefore("private val localBinder")
        assertFalse("nothing of the walk runs when it is cancelled", walk.contains("finally"))
        assertTrue(
            "a failed walk ends the wait",
            walk.substringAfterLast("} else {").contains("TruePeakGain.walkEnded(treeUri.toString())"),
        )
        assertTrue(
            "a walk that is left out ends the wait",
            service.substringAfter("the folder walk is left out").substringBefore("}")
                .contains("TruePeakGain.walkEnded(heldTree.toString())"),
        )
        assertTrue(
            "each listing from the index says that a walk follows",
            Regex("""registerViews\(\s*this@PlaybackService,\s*tracks,\s*walkFollows = indexed != null""")
                .findAll(service).count() >= INDEX_LISTING_SITES,
        )
        assertTrue(
            "a list from the folder's file says that a walk follows too",
            service.contains("walkFollows = indexed != null || fromFile != null"),
        )
    }

    /** Only the analysis records the mark on disk, after it measured; the launch walk before it does not. */
    @Test(timeout = 10_000L)
    fun theCompleteLooksRecordTheirMediaIndexMark() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        /** The walk's own function, up to the next member. */
        val walk: String = service.substringAfter("private fun startBackgroundWalk(").substringBefore("private val localBinder")
        assertFalse(
            "the launch walk stores no mark: its new tracks are not measured yet, and the app can end before they are",
            walk.contains("writeSweepLook("),
        )
        /** What the analysis service prepares before measuring. */
        val preparing: String = codeOnly(source("PreparedSweep.kt"))
        /** PeakSweepService code text without comments. */
        val analysis: String = codeOnly(source("PeakSweepService.kt"))
        assertTrue(
            "the analysis service captures the chosen folder's mark before listing",
            preparing.indexOf("FolderIndexSource.mediaStoreMarkOf(appContext, root)") <
                preparing.indexOf("theListToMeasure(held, wholeLookConfirmed)"),
        )
        assertTrue(
            "a stored whole look or the app's finished walk confirms the held list at the mark read now",
            preparing.contains("heldListIsWhole(held, chosenKey, chosenMark, readLook(context), finishedRows)"),
        )
        assertTrue(
            "both complete branches of the analysis service store the mark",
            Regex("""writeSweepLook\([\s\S]*?complete = prepared\.complete,?\s*\)""")
                .findAll(analysis).count() >= COMPLETE_LOOK_SITES,
        )
        assertTrue(
            "an incomplete walk does not register views over files it did not list",
            preparing.contains("if (list.complete) {") &&
                preparing.contains("registerViews(context, library)"),
        )
    }

    /** The service keeps the stored selection while the saved track waits for the walk. */
    // A caller that forgets to hand over the list gets a right answer and holds the folder twice, so nothing but the
    // source shows it.
    @Test(timeout = 10_000L)
    fun everyWalkOfAListedFolderIsComparedWithItsList() {
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertTrue(
            "the unseen walk is compared with the list",
            service.contains("SafTreeSource.query(contentResolver, treeUri, listed = listed)"),
        )
        assertTrue(
            "the rescan without an index is compared with the list",
            service.contains("LibrarySource.load(this@PlaybackService, listed = controller.listedRows())"),
        )
        assertTrue(
            "a folder read again is compared with its list",
            service.contains("LibrarySource.scanRoot(this@PlaybackService, treeUri, listed = listed)"),
        )
        assertTrue(
            "the reload after a trash is compared with the list",
            codeOnly(source("PlayerHost.kt")).contains("LibrarySource.load(context, listed = listed)"),
        )
    }

    // What a join made before a wait brings back is shown by JoinedAroundAWaitTest; that the callers use it shows only
    // in the source.
    @Test(timeout = 10_000L)
    fun aListKeptThroughAWaitIsJoinedAgainAfterIt() {
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertEquals(
            "the unseen walk, the rescan and the folder read again",
            3,
            Regex("""= joinedAround\(""").findAll(service).count(),
        )
        assertTrue(
            "the reload after a trash",
            codeOnly(source("PlayerHost.kt")).contains("= joinedAround("),
        )
    }

    // What the controller and ScanInstalls do with these is shown by SongDeletedDuringARescanTest; that the service
    // hands them over shows only in the source.
    @Test(timeout = 10_000L)
    fun everyListingTellsHowTheLibraryWasWhenItBegan() {
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertEquals(
            "the unseen walk, whole or not, and the rescan",
            3,
            Regex("""controller\.reconcileFromScan\([^)]*since = since\)""").findAll(service).count(),
        )
        assertEquals(
            "the two streaming loads and the folder read again watch the library",
            3,
            Regex("""= ScanInstalls\(controller\)""").findAll(service).count(),
        )
        assertEquals("batches install as parts", 2, Regex("""installs\.part \{""").findAll(service).count())
        assertEquals("each load ends through the watcher", 3, Regex("""installs\.whole\(""").findAll(service).count())
        assertTrue(
            "the reload after a trash",
            codeOnly(source("PlayerHost.kt")).contains("controller.reconcileFromScan(tracks, since = since)"),
        )
    }

    @Test(timeout = 10_000L)
    fun theServiceKeepsTheStoredSelectionWhileTheSavedTrackWaits() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        /** The walk's own function, up to the next member. */
        val walk: String = service.substringAfter("private fun startBackgroundWalk(").substringBefore("private val localBinder")
        assertTrue(
            "the save asks the controller whether a stored selection stays",
            service.contains("controller.keepStoredSelectionWhenSaving(selectionStayedLocked || lastPlaces.awaiting)"),
        )
        assertTrue(
            "the finished walk drops a saved track it did not list",
            service.contains("controller.finishPendingSavedSelectionAfterWalk()"),
        )
        assertTrue(
            "the finished walk registers and analyses the tracks it found",
            service.contains("TruePeakGain.registerViews(this@PlaybackService, walk.tracks)") &&
                service.contains("analyzeNewTracks()"),
        )
        assertTrue(
            "the incomplete walk keeps unlisted tracks and forgets the finished walk",
            walk.contains("if (walk.complete) {") &&
                walk.contains("walk.tracksKeepingMissing(") &&
                walk.contains("TruePeakGain.registerViews(this@PlaybackService, tracks)"),
        )
        assertTrue(
            "both incomplete walk branches forget the finished walk",
            Regex("""FolderWalkGate\.forgetFinishedWalk\(treeUri\.toString\(\)\)""")
                .findAll(walk).count() >= 2,
        )
        assertEquals(
            "each load path reports an unread library instead of opening an empty one",
            UNREAD_LOAD_FAILURE_SITES,
            Regex("""controller\.libraryLoadFailed\(\)""").findAll(service).count(),
        )
    }

    /** A picked folder stops the old one's track first, and a folder read again keeps its list while it is read. */
    @Test(timeout = 10_000L)
    fun aPickedFolderStopsTheTrackOfAnother() {
        /** The folder pick's own function, up to the next member. */
        val pick: String = codeOnly(source("PlaybackService.kt"))
            .substringAfter("fun reloadFromRoot(treeUri: Uri) {")
            .substringBefore("private suspend fun closedUnreadableFolder(")
        assertTrue(
            "the pick tells the controller which folder was opened, before its load starts",
            pick.substringBefore("launchLoad")
                .contains("val anotherFolder: Boolean = controller.openFolder(treeUri.toString())"),
        )
        assertTrue(
            "batches are shown for another folder or an empty screen only",
            pick.contains("anotherFolder || controller.uiState.queueSize == 0") &&
                pick.contains("if (indexed == null && showsBatches)"),
        )
        assertTrue(
            "the launch names the folder it lists",
            codeOnly(source("PlaybackService.kt")).contains("controller.listsFolder(heldTree?.toString())"),
        )
    }

    /** Without a chosen folder the launch tells about the media library, and only once it has listed music. */
    @Test(timeout = 10_000L)
    fun theLaunchTellsAboutTheMediaLibraryOnceItListedMusic() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        /** The launch, from its log line to the next public function. */
        val launch: String = service.substringAfter("PlaybackService streamed").substringBefore("fun reloadFromRoot(")
        assertTrue(
            "the launch tells about the media library",
            Regex("""if \(heldTree == null && tracks\.isNotEmpty\(\)\) \{\s*MusicFolderProcessOwner\.mediaLibraryOpened\(""")
                .containsMatchIn(launch),
        )
    }
}
