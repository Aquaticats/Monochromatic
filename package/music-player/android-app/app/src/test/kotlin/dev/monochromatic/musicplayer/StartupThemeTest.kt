// What:     `StartupThemeTest` checks the window the system draws before the first Compose frame.
// Why:      The starting window and the splash screen must use the player's own canvas color in light and in
//           dark, so no black or white panel shows before the player appears.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer

import android.content.ComponentName
import android.content.Context
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.view.ContextThemeWrapper
import androidx.test.core.app.ApplicationProvider
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     The Robolectric runner supplies a real Android resource table and theme resolution on the host JVM.
// Why:      The test reads the compiled manifest theme and its attributes, which plain JUnit cannot resolve.
//
// In TS you'd write (pseudocode):
// ```ts
// import { describe, it, expect } from "vitest";
// ```
@RunWith(RobolectricTestRunner::class)
class StartupThemeTest {
    /** Application context that resolves the app's compiled theme resources. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Resolves the activity's theme after the manifest is merged. */
    private fun activityTheme(): android.content.res.Resources.Theme {
        /** Theme resource of the launcher activity, or of the application when the activity sets none. */
        val themeRes: Int = context.packageManager.getActivityInfo(
            ComponentName(context, MainActivity::class.java),
            0,
        ).theme.takeIf { it != 0 } ?: context.applicationInfo.theme
        return ContextThemeWrapper(context, themeRes).theme
    }

    /** Reads a color attribute from the activity theme, failing when the attribute is absent or not a color. */
    private fun themeColor(attribute: Int): Int {
        /** Styled attribute array holding the one attribute under test. */
        val attrs = activityTheme().obtainStyledAttributes(intArrayOf(attribute))
        try {
            return attrs.getColor(0, Color.TRANSPARENT)
        } finally {
            attrs.recycle()
        }
    }

    /** Reads the window background drawable from the activity theme and requires a solid color. */
    private fun windowBackgroundColor(): Int {
        /** Styled attribute array holding the window background attribute. */
        val attrs = activityTheme().obtainStyledAttributes(intArrayOf(android.R.attr.windowBackground))
        try {
            /** Background drawable the starting window paints before Compose draws. */
            val drawable = attrs.getDrawable(0)
            assertNotNull("the activity theme has a window background", drawable)
            return (drawable as ColorDrawable).color
        } finally {
            attrs.recycle()
        }
    }

    /** In the light scheme the starting window and splash screen use the player's white canvas. */
    @Test
    @Config(qualifiers = "notnight")
    fun theStartingWindowIsWhiteInLight() {
        assertEquals("windowBackground is the light player canvas", 0xFFFFFFFF.toInt(), windowBackgroundColor())
        assertEquals(
            "splash background is the light player canvas",
            0xFFFFFFFF.toInt(),
            themeColor(android.R.attr.windowSplashScreenBackground),
        )
    }

    /** In the dark scheme the starting window and splash screen use the player's pure-black canvas. */
    @Test
    @Config(qualifiers = "night")
    fun theStartingWindowIsBlackInDark() {
        assertEquals("windowBackground is the dark player canvas", 0xFF000000.toInt(), windowBackgroundColor())
        assertEquals(
            "splash background is the dark player canvas",
            0xFF000000.toInt(),
            themeColor(android.R.attr.windowSplashScreenBackground),
        )
    }

    /** The splash screen shows the app's launcher icon, which is an adaptive icon. */
    @Test
    fun theSplashShowsTheLauncherIcon() {
        /** Styled attribute array holding the splash icon attribute. */
        val attrs = activityTheme().obtainStyledAttributes(intArrayOf(android.R.attr.windowSplashScreenAnimatedIcon))
        try {
            assertNotNull("splash icon is set", attrs.getDrawable(0))
        } finally {
            attrs.recycle()
        }
    }
}
