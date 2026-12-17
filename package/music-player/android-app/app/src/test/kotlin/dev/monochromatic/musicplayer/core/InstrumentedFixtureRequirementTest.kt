// Host JVM checks for the instrumentation fixture requirement and its source usage.

package dev.monochromatic.musicplayer.core

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Checks the loud device-fixture requirement without starting an emulator or device. */
class InstrumentedFixtureRequirementTest {
    /** Reads all androidTest Kotlin sources, wherever Gradle starts the test JVM. */
    private fun androidTestSources(): List<Pair<String, String>> {
        /** Candidate roots from the app module down to the repository root. */
        val roots = listOf(
            "src/androidTest/kotlin/dev/monochromatic/musicplayer/",
            "app/src/androidTest/kotlin/dev/monochromatic/musicplayer/",
            "package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/",
        )
        /** First directory holding the androidTest package. */
        var packageDirectory: File? = null
        /** First directory up that holds the androidTest package. */
        var directory: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while ((directory != null) && (packageDirectory == null)) {
            for (root in roots) {
                /** Candidate androidTest package directory. */
                val candidate = File(directory, root)
                if (candidate.isDirectory) {
                    packageDirectory = candidate
                }
            }
            directory = directory.parentFile
        }
        /** Located androidTest package directory. */
        val found = packageDirectory
            ?: error("androidTest package directory was not found above ${System.getProperty("user.dir")}")
        return found.listFiles()
            ?.filter { file -> file.isFile && file.name.endsWith(".kt") }
            ?.sortedBy { file -> file.name }
            ?.map { file -> file.name to file.readText() }
            ?: emptyList()
    }

    /** A missing audio fixture fails loudly with the preparation task named. */
    @Test
    fun missingAudioFailsWithThePreparationTaskNamed() {
        /** Failure reported when indexed audio is absent. */
        var caught: AssertionError? = null
        try {
            InstrumentedFixtureRequirement.require(false, "no indexed MediaStore audio")
        }
        catch (error: AssertionError) {
            caught = error
        }
        assertTrue("a missing fixture must throw AssertionError", caught != null)
        assertTrue(
            "the failure names the missing audio condition",
            caught?.message?.contains("no indexed MediaStore audio") == true,
        )
        assertTrue(
            "the failure names the fixture preparation task",
            caught?.message?.contains(InstrumentedFixtureRequirement.PREPARE_COMMAND) == true,
        )
    }

    /** A present audio fixture passes without throwing. */
    @Test
    fun presentAudioPassesWithoutThrowing() {
        InstrumentedFixtureRequirement.require(true, "unused")
    }

    /** Instrumentation code uses the loud requirement and no assumeTrue skip. */
    @Test
    fun instrumentationUsesTheLoudRequirementInsteadOfAssumeTrue() {
        /** Every androidTest source with its file name. */
        val sources = androidTestSources()
        assertTrue("androidTest sources must exist", sources.isNotEmpty())
        for ((name, text) in sources) {
            /** Non-comment code lines of this source file. */
            val codeLines = text.split("\n")
                .map { line -> line.trim() }
                .filter { line -> !line.startsWith("//") && !line.startsWith("*") && !line.startsWith("/*") }
            assertFalse(
                "$name must not import or call assumeTrue for audio coverage",
                codeLines.any { line ->
                    line.startsWith("import org.junit.Assume.assumeTrue") ||
                        line.startsWith("assumeTrue(")
                },
            )
        }
        /** Files whose playback or decoder coverage requires prepared audio fixtures. */
        val requiredFiles = setOf(
            "NativeBridgeTest.kt",
            "PeakSweepWorkerTest.kt",
            "RustEngineTest.kt",
            "TrackFingerprintMediaStoreValueTest.kt",
        )
        for (name in requiredFiles) {
            /** Source text of one required instrumentation file. */
            val text = sources.firstOrNull { entry -> entry.first == name }?.second
            assertTrue("$name must exist", text != null)
            assertTrue(
                "$name must require its audio fixtures loudly",
                text?.contains("InstrumentedFixtureRequirement.require(") == true,
            )
        }
    }
}
