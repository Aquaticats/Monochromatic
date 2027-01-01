// What:     `GeneratedPlayerScreensCompileTest` checks the twenty player screens were written and compiled together.
// Why:      a change to a `.slint` file that no longer compiles on Android turns this test's Gradle run red.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('player screens compile together', () => { ... });
// ```
package dev.monochromatic.composeslints

// What:     `java.io.File` reads the generated player source folder.
// Why:      the test confirms every screen file was written by this run from the repository's `.slint` files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { existsSync, readFileSync } from 'node:fs';
// ```
import java.io.File

// What:     `org.junit.Assert.assertTrue` checks the generated classes and files exist.
// Why:      the check must fail when a screen did not compile or was not written.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertTrue

// What:     `org.junit.Test` marks the one compile check test.
// Why:      Gradle runs it after compiling every generated player screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'test';
// ```
import org.junit.Test

// What:     `org.junit.runner.RunWith` and `RobolectricTestRunner` supply Android classes the generated code names.
// Why:      the compiled Compose state classes load through Robolectric's Android runtime like the other tests.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android classes come from the test runtime.
// ```
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `PLAYER_SCREENS` lists the twenty player components generated and compiled together.
// Why: the check names each screen so a missing or uncompiled file fails with that name.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAYER_SCREENS = ['AppWindow', 'CoverTopRow', ...];
// ```
private val PLAYER_SCREENS: List<String> = listOf(
    "AppWindow",
    "CoverTopRow",
    "DeckAsAButton",
    "FeedbackOverlay",
    "FileDetailsDialog",
    "FirstRunPane",
    "FolderPickerPane",
    "HeaderActions",
    "LicensesPage",
    "MemoryPage",
    "PermissionsPage",
    "SearchPage",
    "SettingsPage",
    "TemplateEditor",
    "TextSizePage",
    "TrackListPane",
    "TrackMenu",
    "TransportDeck",
    "UnfoldedFoldersHeader",
    "UnfoldedTrackHeader",
    "FolderNameLine",
    "FolderNameHeading",
)

// What: `GeneratedPlayerScreensCompileTest` runs the compile check on the host JVM at API 36.
// Why: the generated screen's Compose classes load on the same host runtime as the other compile-test checks.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) @Config(sdk = [36])
// class GeneratedPlayerScreensCompileTest { @Test fun everyPlayerScreenWasWrittenAndCompiled() { ... } }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class GeneratedPlayerScreensCompileTest {
    // What: `everyPlayerScreenWasWrittenAndCompiled` loads each generated state class and reads its source file.
    // Why: compilation proves the twenty compile together; this names any screen that failed or was skipped.
    @Test
    fun everyPlayerScreenWasWrittenAndCompiled() {
        // The generated player package name whose classes Kotlin compiled.
        val packageName = "dev.monochromatic.composeslints.player"
        // The generated folder named by Gradle for this test run.
        val generatedFolder = File(
            System.getProperty("composeFromSlint.playerGeneratedDir")
                ?: error("composeFromSlint.playerGeneratedDir is unset"),
        )
        // Every one of the twenty screens must have a source file and compiled state and file classes.
        for (screen in PLAYER_SCREENS) {
            // The generated source file for this screen.
            val source = File(generatedFolder, "$screen.kt")
            assertTrue("$screen.kt was not written", source.isFile && source.readText().isNotBlank())
            // The compiled state class for this screen.
            Class.forName("$packageName.${screen}State", false, javaClass.classLoader)
            // The compiled top-level file class holding the composable.
            Class.forName("$packageName.${screen}Kt", false, javaClass.classLoader)
        }
    }
}
