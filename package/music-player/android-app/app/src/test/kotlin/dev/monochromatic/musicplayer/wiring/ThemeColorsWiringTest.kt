// Wiring cases of the theme colors the window draws: the first frame carries the shared crate's roles, and a theme
// whose native roles cannot be loaded still opens with the baseline palette.

// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The cases render the app's theme composable and read back the pixels it paints.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.LocalThemeRoles
import dev.monochromatic.musicplayer.ThemeRolesSource
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.systemAccentRoot
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.deriveRoles
import dev.monochromatic.musicplayer.toComposeColor
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Primary color of the baseline light scheme, which the fallback palette draws. */
private const val BASELINE_LIGHT_PRIMARY_ARGB: Int = 0xFF455481.toInt()

/** Renders `playerTheme` and checks the colors its first frame paints. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class ThemeColorsWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Puts the shared-crate call back after a case replaces it. */
    @After
    fun restoreThemeRolesSource() {
        ThemeRolesSource.resetForTests()
    }

    /** Draws a full-window box in the current scheme's primary role. */
    private fun showPrimaryBox() {
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            playerTheme {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(LocalThemeRoles.current.primary.toComposeColor()),
                )
            }
        }
        composeTestRule.mainClock.advanceTimeByFrame()
    }

    /** Reads the middle pixel of the drawn window as an ARGB integer. */
    private fun middlePixelArgb(): Int {
        /** Drawn pixels of the window root. */
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        return pixels[pixels.width / 2, pixels.height / 2].toArgb()
    }

    /** Confirms the first frame paints the primary role the shared native crate derives for the system accent. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theFirstFrameDrawsTheSharedCrateRole() {
        /** Context whose system accent gives the theme root. */
        val context: Context = ApplicationProvider.getApplicationContext()
        /** Root color the app reads from the system, or null below API 31. */
        val root: Srgb8? = systemAccentRoot(context)
        /** Primary color derived through the shared native crate for that root. */
        val expected: Int = deriveRoles(root).light.primary.toComposeColor().toArgb()
        showPrimaryBox()
        assertEquals(expected, middlePixelArgb())
    }

    /** Confirms a missing native theme library still opens the player with the baseline palette. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aMissingNativeLibraryStillOpensWithTheBaselinePalette() {
        ThemeRolesSource.deriveRoles = {
            throw UnsatisfiedLinkError("invented missing theme library")
        }
        showPrimaryBox()
        assertEquals(BASELINE_LIGHT_PRIMARY_ARGB, middlePixelArgb())
    }
}
