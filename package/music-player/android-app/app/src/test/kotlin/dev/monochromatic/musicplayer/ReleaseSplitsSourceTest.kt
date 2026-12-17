// Source guard for the ABI splits: release outputs are chosen per variant, never by the invoked task name.

package dev.monochromatic.musicplayer

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Guards that app/build.gradle.kts configures release ABI splits from the variant, not the task name. */
class ReleaseSplitsSourceTest {
    /** Reads the app module's build script, wherever Gradle starts the test JVM. */
    private fun buildScript(): String {
        /** Candidate relative paths of the app module's build script. */
        val roots = listOf("build.gradle.kts", "app/build.gradle.kts", "package/music-player/android-app/app/build.gradle.kts")
        /** The first directory up from here that holds the app module's build script. */
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** Candidate build script under this directory. */
                val file = File(dir, root)
                if (file.isFile) {
                    /** Build script text. */
                    val text = file.readText()
                    if (text.contains("namespace = \"dev.monochromatic.musicplayer\"")) {
                        return text
                    }
                }
            }
            dir = dir.parentFile
        }
        error("app/build.gradle.kts was not found above ${System.getProperty("user.dir")}")
    }

    /** Release variants get their ABI-filtered outputs and no universal APK, whatever task requested them. */
    @Test
    fun releaseSplitsAreChosenPerVariantAndNotByTaskName() {
        /** app/build.gradle.kts text. */
        val script: String = buildScript()
        assertFalse(
            "no split is enabled from gradle.startParameter.taskNames",
            script.contains("gradle.startParameter.taskNames"),
        )
        assertTrue("ABI splits are enabled at configuration", script.contains("isEnable = true"))
        assertTrue(
            "onVariants sets each output's enabled state",
            script.contains("val release = variant.buildType == \"release\"")
                && script.contains("val universal = output.filters.isEmpty()")
                && script.contains("output.enabled.set(if (release) !universal else universal)"),
        )
        assertTrue(
            "the debug universal APK keeps the instrumented flow's exact name",
            script.contains("output.outputFileName.set(\"app-debug.apk\")"),
        )
    }
}
