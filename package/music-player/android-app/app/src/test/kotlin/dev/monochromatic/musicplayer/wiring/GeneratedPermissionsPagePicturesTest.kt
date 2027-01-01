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

// What:     `import androidx.compose.runtime.getValue`, `mutableStateOf` and `setValue` hold the changing text scale.
// Why:      the level check changes the text size while both pages stand.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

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

// What:     `import androidx.compose.ui.graphics.PixelMap` types the captured page pixels the level checks read.
// Why:      the title and arrow centres are measured from the drawn ink at every text size.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PixelMap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.PixelMap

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
import org.junit.Assert.assertTrue

// What:     `import kotlin.math.abs` measures how far a title is from its arrow.
// Why:      the level check compares the drawn title and arrow centres.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.abs is global.
// ```
import kotlin.math.abs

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

/** Width of the embedded Permissions page in the wide Settings right pane. */
private val WIDE_PAGE_WIDTH = 542.dp

/** Height of the wide Settings window. */
private val WIDE_PAGE_HEIGHT = 700.dp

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

    /** Draws both pages at [textScale] in [dark], [allowed] states, [rtl] and [embedded], capturing when named. */
    private fun showSideBySide(
        dark: Boolean,
        textScale: Float,
        rtl: Boolean,
        allowed: PermissionsAllowed,
        name: String,
        isEmbedded: Boolean = false,
        width: androidx.compose.ui.unit.Dp = PAGE_WIDTH,
        height: androidx.compose.ui.unit.Dp = PAGE_HEIGHT,
    ) {
        // The output folder when the caller asked for pictures.
        val folder: String? = System.getenv(SHOTS_FOLDER_VARIABLE)
        // The generated page's state with both rows and their Android words.
        val state = generatedPermissionsState().apply {
            this.embedded.value = isEmbedded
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
                        Box(modifier = Modifier.requiredSize(width, height).testTag(HANDWRITTEN_PAGE_TAG)) {
                            permissionsPage(
                                allowed = allowed,
                                onPress = { },
                                onBack = if (isEmbedded) null else ({ }),
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                        Box(modifier = Modifier.requiredSize(width, height).testTag(GENERATED_PAGE_TAG)) {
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

    // What:     `inkCenterY(pixels, fromX, toX, maxY, density, background)` reads one drawn region's vertical middle.
    // Why:      the title and the back arrow are level when their drawn ink centres agree at every text size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function inkCenterY(pixels, fromX, toX, maxY, density, background): number { ... }
    // ```
    private fun inkCenterY(
        // The captured page pixels.
        pixels: PixelMap,
        // Left edge of the region in logical pixels.
        fromX: Float,
        // Right edge of the region in logical pixels.
        toX: Float,
        // Bottom edge of the region in logical pixels.
        maxY: Float,
        // Device pixels per logical pixel.
        density: Float,
        // The page's background ARGB colour.
        background: Int,
    ): Float {
        // Index of the first region column in device pixels.
        val startX: Int = (fromX * density).toInt().coerceIn(0, pixels.width)
        // Index after the last region column in device pixels.
        val endX: Int = (toX * density).toInt().coerceIn(0, pixels.width)
        // Index after the last region row in device pixels.
        val endY: Int = (maxY * density).toInt().coerceIn(0, pixels.height)
        // The background colour's red channel.
        val backgroundRed: Int = (background shr 16) and 0xFF
        // The background colour's green channel.
        val backgroundGreen: Int = (background shr 8) and 0xFF
        // The background colour's blue channel.
        val backgroundBlue: Int = background and 0xFF
        // Topmost ink row, or a value past the region when nothing was drawn.
        var top: Int = Int.MAX_VALUE
        // Bottommost ink row, or -1 when nothing was drawn.
        var bottom: Int = -1
        for (y in 0 until endY) {
            for (x in startX until endX) {
                // The pixel's ARGB colour.
                val color: Int = pixels[x, y].toArgb()
                // The red channel difference from the background.
                val red: Int = abs(((color shr 16) and 0xFF) - backgroundRed)
                // The green channel difference from the background.
                val green: Int = abs(((color shr 8) and 0xFF) - backgroundGreen)
                // The blue channel difference from the background.
                val blue: Int = abs((color and 0xFF) - backgroundBlue)
                if (maxOf(red, green, blue) > 32) {
                    top = minOf(top, y)
                    bottom = maxOf(bottom, y)
                }
            }
        }
        if (bottom < top) {
            throw AssertionError("no ink was drawn in x=$fromX..$toX y=0..$maxY logical pixels")
        }
        // The middle row of the drawn ink in logical pixels.
        return ((top + bottom + 1) / 2f) / density
    }

    // What:     `@Test fun titleStandsLevelWithTheArrowAtEveryTextSize()` measures both pages at three text sizes.
    // Why:      the generated title must stand level with its Back arrow at 100, 130 and 200 percent as the handwritten one does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('title stands level with the arrow at every text size', () => { ... });
    // ```
    /** Confirms the generated and handwritten titles stay level with their arrows at 100, 130 and 200 percent text. */
    @Test
    fun titleStandsLevelWithTheArrowAtEveryTextSize() {
        // The system text scale the test changes between 100, 130 and 200 percent.
        val scale = mutableStateOf(1f)
        // The generated page's state with the Android notification row.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            // The density keeping the display scale and setting the requested text scale.
            val inherited = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(inherited.density, scale.value)) {
                playerTheme {
                    Row {
                        Box(modifier = Modifier.requiredSize(PAGE_WIDTH, PAGE_HEIGHT).testTag(HANDWRITTEN_PAGE_TAG)) {
                            permissionsPage(
                                allowed = PermissionsAllowed(music = true, notifications = true),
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
        // The device density that turns logical pixel measurements into device pixels.
        val density: Float = composeTestRule.density.density
        // Each way the title and arrow fail to stand level.
        val failures = ArrayList<String>()
        // The three text scales the plan measures.
        for (textScale in listOf(1f, 1.3f, 2f)) {
            composeTestRule.runOnIdle { scale.value = textScale }
            composeTestRule.waitForIdle()
            for ((name, tag) in listOf("handwritten" to HANDWRITTEN_PAGE_TAG, "generated" to GENERATED_PAGE_TAG)) {
                // The drawn pixels of one page.
                val pixels = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true)
                    .captureToImage().toPixelMap()
                // The canvas colour sampled at the page corner.
                val background: Int = pixels[CORNER_OFFSET_PX, pixels.height - CORNER_OFFSET_PX].toArgb()
                // The drawn middle of the Back arrow in the header's start column.
                val arrowY: Float = inkCenterY(pixels, 0f, 80f, 64f, density, background)
                // The drawn middle of the title after the arrow column.
                val titleY: Float = inkCenterY(pixels, 84f, PAGE_WIDTH.value, 64f, density, background)
                // How far apart the title and arrow centres stand in logical pixels.
                val difference: Float = abs(titleY - arrowY)
                if (difference > 0.75f) {
                    failures.add(
                        "$name at ${(textScale * 100).toInt()} percent: title $titleY vs arrow $arrowY differ by $difference dp",
                    )
                }
            }
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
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

    /** Draws the music permission denied and the notification permission allowed, and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun musicDeniedAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = false, notifications = true),
        name = "permissions-music-denied-light-100",
    )

    /** Draws the notification permission denied and the music permission allowed, and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w822dp-h891dp-xhdpi")
    fun notificationsDeniedAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = false),
        name = "permissions-notifications-denied-light-100",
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

    /** Draws the wide embedded page in light at 100 percent and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-xhdpi")
    fun wideLightAtOneHundredPercent() = showSideBySide(
        dark = false,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-wide-light-100",
        isEmbedded = true,
        width = WIDE_PAGE_WIDTH,
        height = WIDE_PAGE_HEIGHT,
    )

    /** Draws the wide embedded page in dark at 100 percent and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-night-xhdpi")
    fun wideDarkAtOneHundredPercent() = showSideBySide(
        dark = true,
        textScale = 1f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-wide-dark-100",
        isEmbedded = true,
        width = WIDE_PAGE_WIDTH,
        height = WIDE_PAGE_HEIGHT,
    )

    /** Draws the wide embedded page in light at 200 percent and checks the shared canvas. */
    @Test
    @Config(qualifiers = "w1100dp-h700dp-xhdpi")
    fun wideLightAtTwoHundredPercent() = showSideBySide(
        dark = false,
        textScale = 2f,
        rtl = false,
        allowed = PermissionsAllowed(music = true, notifications = true),
        name = "permissions-wide-light-200",
        isEmbedded = true,
        width = WIDE_PAGE_WIDTH,
        height = WIDE_PAGE_HEIGHT,
    )
}
