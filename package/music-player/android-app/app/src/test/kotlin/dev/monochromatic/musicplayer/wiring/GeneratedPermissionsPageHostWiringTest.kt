// What:     `package ...wiring` places this Robolectric test beside the app's other rendered screens.
// Why:      it draws the generated Permissions page over the app's theme and checks the colours a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` gives the application context whose system accent themes the page.
// Why:      the expected dark canvas comes from the same shared palette the handwritten page reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// ```
import android.content.Context

// What:     `import androidx.compose.foundation.layout.Box` and `fillMaxSize` give the generated page a window.
// Why:      a generated root fills its parent, so the test needs a measured parent box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.ui.Modifier` attaches the page's fill size inside the test box.
// Why:      the generated composable takes a modifier from its caller.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.toArgb` compares a captured pixel with the expected colour.
// Why:      the test asserts on the drawn screen, not on a state object behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Pixel colour readback.
// ```
import androidx.compose.ui.graphics.toArgb

// What:     `import androidx.compose.ui.graphics.toPixelMap` reads captured pixels as a two-dimensional array.
// Why:      the expected canvas colour is checked at a pixel where no text or row covers it.
//
// In TS you'd write (pseudocode):
// ```ts
// // image.toPixelMap() reads pixels.
// ```
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.test.captureToImage` renders the test box to an image.
// Why:      a listener sees the drawn page, and captureToImage reads what was put on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` hosts the test composable.
// Why:      the generated screen needs Compose's real layout and renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds the tagged test box for capture.
// Why:      the pixel check captures the box that holds the generated page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.platform.testTag` names the captured box for the test.
// Why:      captureToImage needs one node to find.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.test.core.app.ApplicationProvider` gives the application context for the system accent.
// Why:      the expected palette is derived from the same context the app reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from '@androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPage` is the composable the build writes.
// Why:      the test draws the exact Kotlin generated from the desktop's Permissions page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPage } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPage

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPageState` holds its written properties.
// Why:      the test sets the notification row on, as the Android notifications page shows it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPageState } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPageState

// What:     `import dev.monochromatic.musicplayer.generatedScreenHost` wraps the generated page in the app's host.
// Why:      the page gets the app's font, theme, fold and system answers through this one place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { generatedScreenHost } from '../GeneratedScreenHost';
// ```
import dev.monochromatic.musicplayer.generatedScreenHost

// What:     `import dev.monochromatic.musicplayer.playerTheme` gives the page the app's derived colours.
// Why:      the generated page must come out in the colours the handwritten page beside it has.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.systemAccentRoot` reads the platform accent that roots the theme.
// Why:      the expected dark canvas is derived from the same root the handwritten page uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { systemAccentRoot } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.systemAccentRoot

// What:     `import dev.monochromatic.musicplayer.theme.deriveRoles` computes the shared palette.
// Why:      the expected canvas is the role the handwritten page paints.
//
// In TS you'd write (pseudocode):
// ```ts
// import { deriveRoles } from '../theme';
// ```
import dev.monochromatic.musicplayer.theme.deriveRoles

// What:     `import dev.monochromatic.musicplayer.toComposeColor` converts a role to a Compose colour.
// Why:      the captured pixel is ARGB and the role is the shared crate's Srgb8.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toComposeColor } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.toComposeColor

// What:     `import org.junit.Assert.assertEquals` compares the drawn pixel with the expected role.
// Why:      the difference is what a listener sees on the page background.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Rule` marks the Compose fixture field.
// Why:      JUnit runs the fixture around every test method.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from 'test';
// ```
import org.junit.Rule

// What:     `import org.junit.Test` marks one test method.
// Why:      JUnit runs each marked method.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'test';
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` chooses the runner of the class.
// Why:      Robolectric supplies Android's framework and native graphics on the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { environment } from 'test';
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` is that runner.
// Why:      Compose's renderer runs on the host JVM through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import 'jsdom';
// ```
import org.robolectric.RobolectricTestRunner

// What:     `import org.robolectric.annotation.Config` sets the screen qualifiers and dark system appearance.
// Why:      the page is checked in the dark scheme the handwritten page wears.
//
// In TS you'd write (pseudocode):
// ```ts
// // test environment qualifiers
// ```
import org.robolectric.annotation.Config

// What:     `import org.robolectric.annotation.GraphicsMode` selects native graphics.
// Why:      `captureToImage` needs the real Skia drawing path.
//
// In TS you'd write (pseudocode):
// ```ts
// // real canvas rendering
// ```
import org.robolectric.annotation.GraphicsMode

// What:     `private const val PERMISSIONS_PAGE_TAG` names the captured page box.
// Why:      captureToImage finds that one box by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const PERMISSIONS_PAGE_TAG = 'generated-permissions-page';
// ```
private const val PERMISSIONS_PAGE_TAG: String = "generated-permissions-page"

// What:     `private const val PAGE_CORNER_OFFSET_PX` picks a pixel away from headers and text.
// Why:      the page background is what the colour check reads, and a corner shows it alone.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_CORNER_OFFSET_PX = 4;
// ```
private const val PAGE_CORNER_OFFSET_PX: Int = 4

// What:     `@RunWith(...)` above `class GeneratedPermissionsPageHostWiringTest` runs the class under Robolectric.
// Why:      the generated page is compiled into the app and drawn on the host renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated permissions page host', () => { ... });
// ```
/** Draws the generated Permissions page over the app's theme and checks the colours it puts on screen. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_DARK)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPermissionsPageHostWiringTest {
    // What:     `@get:Rule val composeTestRule` hosts the generated page in a test activity.
    // Why:      the cases need Compose's real layout, renderer and snapshot state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    /** Compose test fixture for drawing the generated page. */
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `@Test fun generatedPageDrawsTheDarkCanvasTheHandwrittenPageDraws()` checks the drawn background.
    // Why:      before the host supplies the shared palette, the generated Theme global draws its baseline light roles
    //           in a dark window, which a listener sees as a white page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws the dark canvas', () => { ... });
    // ```
    /** Confirms the generated page draws the shared palette's dark canvas in a dark window. */
    @Test
    fun generatedPageDrawsTheDarkCanvasTheHandwrittenPageDraws() {
        // The context whose system accent roots the palette.
        val context: Context = ApplicationProvider.getApplicationContext()
        // The root colour the handwritten theme derives from.
        val root = systemAccentRoot(context)
        // The dark canvas colour the shared palette derives for that root.
        val expected: Int = deriveRoles(root).dark.canvas.toComposeColor().toArgb()
        // The generated page's state, with its notification row shown.
        val state = PermissionsPageState()
        // Turn on the notification row the Android page shows.
        state.notificationsRow.value = true
        // Draw the generated page under the app theme in a full-window box.
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.fillMaxSize().testTag(PERMISSIONS_PAGE_TAG)) {
                    generatedScreenHost(fold = flatCrease()) {
                        PermissionsPage(state, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Capture what the page put on screen.
        val pixels = composeTestRule.onNodeWithTag(PERMISSIONS_PAGE_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        // Read the page background in its lower-left corner.
        val drawn: Int = pixels[PAGE_CORNER_OFFSET_PX, pixels.height - PAGE_CORNER_OFFSET_PX].toArgb()
        assertEquals(expected, drawn)
    }
}
