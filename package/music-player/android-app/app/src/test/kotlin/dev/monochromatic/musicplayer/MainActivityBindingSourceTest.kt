// Source guard for the activity's service binding: a refused bindService must not reach the unbindService in onDestroy.

package dev.monochromatic.musicplayer

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Guards that MainActivity keeps the bindService answer and unbinds only a live binding. */
class MainActivityBindingSourceTest {
    /** Reads one Kotlin source file of the app, wherever Gradle starts the test JVM. */
    private fun source(relative: String): String {
        /** The source path below the Android app module. */
        val tail = "src/main/kotlin/dev/monochromatic/musicplayer/" + relative
        /** Candidate roots, from the app module down to the repository root. */
        val roots = listOf("", "app/", "package/music-player/android-app/", "package/music-player/android-app/app/")
        /** The first directory that holds the source file. */
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            for (root in roots) {
                /** The source file under this candidate root. */
                val file = File(dir, root + tail)
                if (file.isFile) {
                    return file.readText()
                }
            }
            dir = dir.parentFile
        }
        error("the source file $tail was not found above ${System.getProperty("user.dir")}")
    }

    /** The bind result is kept, refusal logged, and onDestroy unbinds only when the bind succeeded. */
    @Test
    fun aRefusedBindIsLoggedAndOnDestroyUnbindsOnlyALiveBinding() {
        /** MainActivity source text. */
        val activity: String = source("MainActivity.kt")
        assertTrue(
            "MainActivity keeps the bindService result",
            activity.contains("serviceBound = bindService("),
        )
        assertTrue(
            "MainActivity logs a refused binding",
            activity.contains("PlaybackService refused the binding"),
        )
        assertTrue(
            "onDestroy unbinds only when the bind succeeded",
            activity.contains("if (serviceBound) {\n            unbindService(connection)"),
        )
        assertFalse(
            "onDestroy never calls unbindService unconditionally",
            activity.contains("\n        unbindService(connection)\n"),
        )
    }
}
