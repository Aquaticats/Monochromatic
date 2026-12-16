// Source guards for the template editor's typeface and the Licenses page's monospace face (D143).
// The Android editor draws its template field, help signature and insert column in the app's normal text font,
// while the Licenses page keeps the monospace face its preformatted notice lines need.

package dev.monochromatic.musicplayer

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Guards which font family the template editor and the Licenses page name in their source. */
class TemplateEditorFontSourceTest {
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

    /** The template editor names no monospace family, so it draws in MaterialTheme's normal text font. */
    @Test
    fun theEditorNamesNoMonospaceFamily() {
        /** The editor source text. */
        val editor: String = source("TemplateEditor.kt")
        assertFalse("TemplateEditor.kt still names FontFamily.Monospace", editor.contains("FontFamily.Monospace"))
        assertFalse("TemplateEditor.kt still imports FontFamily", editor.contains("import androidx.compose.ui.text.font.FontFamily"))
    }

    /** The Licenses page keeps its monospace face for the notice lines that are kept as written. */
    @Test
    fun theLicensesPageKeepsItsMonospaceFace() {
        /** The Licenses page source text. */
        val licenses: String = source("LicensesPage.kt")
        assertTrue("LicensesPage.kt keeps FontFamily.Monospace", licenses.contains("FontFamily.Monospace"))
    }
}
