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

    /** The service keeps the stored selection while the saved track waits for the walk. */
    @Test(timeout = 10_000L)
    fun theServiceKeepsTheStoredSelectionWhileTheSavedTrackWaits() {
        /** PlaybackService code text without comments. */
        val service: String = codeOnly(source("PlaybackService.kt"))
        assertTrue(
            "the save asks the controller whether a stored selection stays",
            service.contains("controller.keepStoredSelectionWhenSaving(selectionStayedLocked)"),
        )
        assertTrue(
            "the finished walk drops a saved track it did not list",
            service.contains("controller.finishPendingSavedSelectionAfterWalk()"),
        )
        assertTrue(
            "the finished walk registers and analyses the tracks it found",
            service.contains("TruePeakGain.registerViews(this@PlaybackService, walked)") &&
                service.contains("analyzeNewTracks()"),
        )
    }
}
