// What:     `package ...wiring` places these rendered pictures beside the other app wiring tests.
// Why:      the generated Permissions page is compared beside the handwritten one in light, dark, 100% and 200%.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.res.Configuration` and `android.graphics.Bitmap` set day or night and write PNG files.
// Why:      a reader opens the side-by-side picture outside the test run.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Configuration } from 'android/content/res';
// import { Bitmap } from 'android/graphics';
// ```
import android.content.res.Configuration
import android.graphics.Bitmap

// What:     `import androidx.compose.foundation.layout.Box` and `Row` place the two pages side by side.
// Why:      both pages are drawn at the same size and density for comparison.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Row, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the night configuration and density.
// Why:      the four pictures cover light, dark and both text sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.ui.Modifier` attaches sizes and tags to the page boxes.
// Why:      the pages are measured at the same size and captured separately.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.asAndroidBitmap` hands the captured image to Bitmap's PNG writer.
// Why:      the test writes the picture file through Android's bitmap encoder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap

// What:     `import androidx.compose.ui.graphics.toArgb` and `toPixelMap` read a captured corner pixel.
// Why:      the test checks both pages draw the same canvas colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toArgb, toPixelMap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.platform.LocalConfiguration` supplies the day or night configuration.
// Why:      the pictures cover both system appearances.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalConfiguration } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalConfiguration

// What:     `import androidx.compose.ui.platform.LocalDensity` supplies the 100% and 200% text scales.
// Why:      the pictures cover both text sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.platform.testTag` names each page box for checks.
// Why:      the canvas colour of each page is read from its own captured image.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.test.captureToImage` renders the two pages to an image.
// Why:      the picture is what a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` hosts each picture scene.
// Why:      the tests use Compose's real layout and native renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithTag` captures each page box separately.
// Why:      the two pages are checked and captured individually.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.test.onRoot` captures the whole two-page row for the picture file.
// Why:      the picture shows the generated page beside the handwritten one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onRoot } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onRoot

// What:     `import androidx.compose.ui.unit.Density` sets the test text scale.
// Why:      100% keeps the system density and 200% doubles only the font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.compose.ui.unit.dp` sizes each page at the folded cover width and height.
// Why:      the comparison holds the window size constant across all four pictures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.generatedScreenHost` supplies the generated page's host.
// Why:      the generated page must draw with the app's answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { generatedScreenHost } from '../GeneratedScreenHost';
// ```
import dev.monochromatic.musicplayer.generatedScreenHost

// What:     `import dev.monochromatic.musicplayer.PermissionsAllowed` gives the handwritten page its row states.
// Why:      the handwritten page is drawn with both permissions allowed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsAllowed } from '../PermissionsAccess';
// ```
import dev.monochromatic.musicplayer.PermissionsAllowed
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT

// What:     `import dev.monochromatic.musicplayer.permissionsPage` is the handwritten page beside the generated one.
// Why:      the pictures compare the two screens a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { permissionsPage } from '../PermissionsPage';
// ```
import dev.monochromatic.musicplayer.permissionsPage

// What:     `import dev.monochromatic.musicplayer.playerTheme` gives both pages the shared palette.
// Why:      both screens draw under the same theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPage` is the generated page.
// Why:      the generated screen is drawn next to the handwritten one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPage } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPage

// What:     `import java.io.File` writes the picture files into the folder the command names.
// Why:      a person looks at the PNGs after the run.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from 'node:fs';
// ```
import java.io.File

// What:     `import org.junit.Assert.assertEquals` checks both pages' canvas corners match.
// Why:      the colour equality is checked on the drawn pictures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Rule` and `Test` run the picture cases.
// Why:      Robolectric draws the Compose pages with native graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test } from 'test';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val SHOTS_FOLDER_VARIABLE` names the environment variable that asks for PNG files.
// Why:      ordinary runs skip writing files while the test's colour check still runs.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHOTS_FOLDER_VARIABLE = 'MUSIC_PLAYER_GENERATED_PERMISSIONS_SHOTS';
// ```
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_GENERATED_PERMISSIONS_SHOTS"

// What:     `private const val CORNER_OFFSET_PX` reads the page canvas away from its content.
// Why:      the corner pixel is the page background in every scheme.
//
// In TS you'd write (pseudocode):
// ```ts
// const CORNER_OFFSET_PX = 4;
// ```
private const val CORNER_OFFSET_PX: Int = 4

// What:     `private val PAGE_SIZE = 411.dp to 891.dp` is the folded cover window size.
// Why:      every picture uses the same window size while only scheme and text scale change.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_SIZE = [411, 891];
// ```
private val PAGE_WIDTH = 411.dp
private val PAGE_HEIGHT = 891.dp

// What:     `@RunWith(...)` above `class GeneratedPermissionsPagePicturesTest` runs the cases under Robolectric.
// Why:      the Compose renderer runs natively on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated permissions page pictures', () => { ... });
// ```
/** Draws the generated Permissions page beside the handwritten one and checks and captures both. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w822dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPermissionsPagePicturesTest {
    // What:     `@get:Rule val composeTestRule` hosts each picture scene.
    // Why:      the cases need Compose's real layout and native renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    /** Compose test fixture for the side-by-side scenes. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws both pages at [textScale] in [dark], [allowed] states, and [rtl], capturing the row when named. */
    private fun showSideBySide(dark: Boolean, textScale: Float, rtl: Boolean, allowed: PermissionsAllowed, name: String) {
        // The output folder when the caller asked for pictures.
        val folder: String? = System.getenv(SHOTS_FOLDER_VARIABLE)
        // The generated page's state with both rows and their Android words.
        val state = generatedPermissionsState().apply {
            musicRow.value = true
            musicStatus.value = if (allowed.music) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT
            notificationsStatus.value =
                if (allowed.notifications) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT
        }
        composeTestRule.setContent {
            // The configuration with the requested day or night appearance.
            val configuration = Configuration(LocalConfiguration.current).apply {
                uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or
                    if (dark) Configuration.UI_MODE_NIGHT_YES
                    else Configuration.UI_MODE_NIGHT_NO
            }
            // The density keeping the display scale and setting the requested text scale.
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(inherited.density, textScale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Row {
                        Box(modifier = Modifier.requiredSize(PAGE_WIDTH, PAGE_HEIGHT).testTag(HANDWRITTEN_PAGE_TAG)) {
                            permissionsPage(
                                allowed = allowed,
                                onPress = { },
                                onBack = { },
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                        Box(modifier = Modifier.requiredSize(PAGE_WIDTH, PAGE_HEIGHT).testTag(GENERATED_PAGE_TAG)) {
                            generatedScreenHost(fold = flatCrease()) {
                                PermissionsPage(state, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The handwritten page's canvas corner.
        val handwritten = composeTestRule.onNodeWithTag(HANDWRITTEN_PAGE_TAG, useUnmergedTree = true)
            .captureToImage().toPixelMap()
        // The generated page's canvas corner.
        val generated = composeTestRule.onNodeWithTag(GENERATED_PAGE_TAG, useUnmergedTree = true)
            .captureToImage().toPixelMap()
        assertEquals(
            handwritten[CORNER_OFFSET_PX, handwritten.height - CORNER_OFFSET_PX].toArgb(),
            generated[CORNER_OFFSET_PX, generated.height - CORNER_OFFSET_PX].toArgb(),
        )
        if (folder != null) {
            // The folder that receives the PNG files.
            val into = File(folder).apply { mkdirs() }
            File(into, "$name.png").outputStream().use { out ->
                composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                    .compress(Bitmap.CompressFormat.PNG, 100, out)
            }
        }
    }

    /** Draws the light 100 percent picture and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun lightAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-light-100",
    )

    /** Draws the dark 100 percent picture and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-night-xhdpi")
    fun darkAtOneHundredPercent() = showSideBySide(
        dark = true,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-dark-100",
    )

    /** Draws the light 200 percent picture and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun lightAtTwoHundredPercent() = showSideBySide(
        dark = false,
        textScale = 2f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-light-200",
    )

    /** Draws the dark 200 percent picture and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-night-xhdpi")
    fun darkAtTwoHundredPercent() = showSideBySide(
        dark = true,
        textScale = 2f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-dark-200",
    )

    /** Draws the right-to-left picture and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun rightToLeftAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = true,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-rtl-light-100",
    )

    /** Draws both permissions denied and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun deniedAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = false, notifications = false),
        name = "permissions-denied-light-100",
    )
}
