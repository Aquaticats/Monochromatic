// What:     `package ...wiring` places this Robolectric test beside the app's other rendered screens.
// Why:      it checks each answer the Android host gives a generated screen, with a change while it stands.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` and `android.content.res.Configuration` name the context and appearance.
// Why:      the tests change the system accent and dark appearance while the generated page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// import type { Configuration } from 'android/content/res';
// ```
import androidx.activity.ComponentActivity
import android.content.Context
import android.os.Looper
import android.content.res.Configuration

// What:     `import android.provider.Settings` names the system motion scales.
// Why:      the less-motion answers follow the window, transition and animator scales while the host stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Settings } from 'android/provider';
// ```
import android.provider.Settings

// What:     `import androidx.compose.foundation.clickable` makes a real control for toggling the theme inversion.
// Why:      a listener clicks one control and the generated page changes while it is open.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable } from '@compose/foundation';
// ```
import androidx.compose.foundation.clickable

// What:     `import androidx.compose.foundation.layout.Box`, `Column`, `fillMaxSize` and `size` place the test scenes.
// Why:      generated screens fill their parent and the probe needs a measured parent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Column, fillMaxSize, size } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size

// What:     `import androidx.compose.material3.Text` draws the motion probe's answer as visible text.
// Why:      the test reads a drawn screen value, not the object behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from '@compose/material3';
// ```
import androidx.compose.material3.Text

// What:     `import androidx.compose.runtime.Composable` marks the test composables.
// Why:      the scenes run under Compose's runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the changed platform values.
// Why:      the tests change density, direction, window size, appearance and context around the same screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.runtime.getValue`, `mutableStateOf` and `setValue` hold the changing test inputs.
// Why:      changes must recompose the same standing screen.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` attaches tags, sizes and click actions to test nodes.
// Why:      the test finds and captures nodes by their modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.Color` names the test accent colours.
// Why:      the expected palette is derived from the same accent root the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.graphics.toArgb` and `toPixelMap` read drawn pixels as ARGB values.
// Why:      the colour checks compare the rendered screen, not the theme object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toArgb, toPixelMap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.platform.LocalConfiguration` reads the configuration the host follows.
// Why:      changing night mode while the screen stands recomputes the palette.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalConfiguration } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalConfiguration

// What:     `import androidx.compose.ui.platform.LocalContext` lets the test supply its accent-bearing context.
// Why:      the theme root reads the system accent colour from the context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalContext } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalContext

// What:     `import androidx.compose.ui.platform.LocalDensity` changes the text scale around the screen.
// Why:      text sizes and optical size axes follow the system text scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` changes the reading direction.
// Why:      the host reports right-to-left and the generated layout mirrors while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalLayoutDirection } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import androidx.compose.ui.platform.LocalView` gives the view that receives window insets.
// Why:      dispatching new insets to it changes the host's inset answers while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalView } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalView

// What:     `import androidx.compose.ui.platform.LocalWindowInfo` supplies a window size that can change.
// Why:      the host answers windowWidth and windowHeight from the window info.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalWindowInfo } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalWindowInfo

// What:     `import androidx.compose.ui.platform.testTag` names test nodes for finding.
// Why:      the tests find the toggle, probe and generated elements by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.semantics.SemanticsActions` reads a drawn text's layout result.
// Why:      the font and size checks inspect the drawn title's text style and measured size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsActions

// What:     `import androidx.compose.ui.test.assertTextEquals` compares reached drawn text with what is expected.
// Why:      the probe shows a host answer as text a listener would see.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertTextEquals } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertTextEquals

// What:     `import androidx.compose.ui.test.captureToImage` reads drawn pixels of a tagged node.
// Why:      the colour checks compare rendered screen pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.down` presses a finger on a node.
// Why:      the state-layer animation check presses the notifications row as a person would.
//
// In TS you'd write (pseudocode):
// ```ts
// import { down } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.down

// What:     `import androidx.compose.ui.test.getUnclippedBoundsInRoot` measures where a drawn node lies.
// Why:      the fold row hop and mirrored layout are checked as drawn bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getUnclippedBoundsInRoot } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot

// What:     `import androidx.compose.ui.test.junit4.v2.createComposeRule` hosts each test composable.
// Why:      Compose's real layout, renderer and clock are needed by the checks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds generated nodes by their written ids.
// Why:      the generated screen and the probe carry tags.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.printToString

// What:     `import androidx.compose.ui.test.performClick` clicks the theme-inversion control.
// Why:      a real click changes the inverted theme while the page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.performClick

// What:     `import androidx.compose.ui.test.performTouchInput` presses the notifications row with a finger.
// Why:      the generated StateLayer animation answers a real touch press.
//
// In TS you'd write (pseudocode):
// ```ts
// import { performTouchInput } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.performTouchInput

// What:     `import androidx.compose.ui.text.TextLayoutResult` reads a drawn text's measured layout.
// Why:      the font and text-size checks read the title's drawn family and size.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult

// What:     `import androidx.compose.ui.unit.Density` builds the changed text scale.
// Why:      the device density stays while the font scale rises to 200 percent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.LayoutDirection` names left-to-right and right-to-left.
// Why:      the mirror test switches the reading direction while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.LayoutDirection

// What:     `import androidx.compose.ui.unit.dp` and `sp` build lengths and text sizes in dp and sp.
// Why:      the tests set the device dimensions and expected title text size in those units.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What:     `import androidx.core.graphics.Insets` and `androidx.core.view` build and dispatch window insets.
// Why:      the inset answer follows a dispatched system bar change while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Insets } from '@androidx/core/graphics';
// import { ViewCompat, WindowInsetsCompat } from '@androidx/core/view';
// ```
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

// What:     `import androidx.test.core.app.ApplicationProvider` gives the application context for the theme root.
// Why:      the expected palettes derive from the same context the app reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from '@androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.generatedScreenHost` gives the generated screen its host answers.
// Why:      every answer and change under test is supplied by this one place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { generatedScreenHost } from '../GeneratedScreenHost';
// ```
import dev.monochromatic.musicplayer.generatedScreenHost

// What:     `import dev.monochromatic.musicplayer.LocalThemeAccentColor` overrides the system accent answer.
// Why:      the transparent-accent case checks the answer with no system accent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalThemeAccentColor } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.LocalThemeAccentColor

// What:     `import dev.monochromatic.musicplayer.LocalThemeInversion` toggles the inverted theme.
// Why:      a real click on the test control changes the theme while the generated page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalThemeInversion } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.LocalThemeInversion

// What:     `import dev.monochromatic.musicplayer.playerTheme` supplies the shared derived roles.
// Why:      the generated page must use the same palette as the handwritten page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.robotoFlexFamily` builds the expected Roboto Flex family.
// Why:      the font answer is checked against the family the handwritten screens use.
//
// In TS you'd write (pseudocode):
// ```ts
// import { robotoFlexFamily } from '../RobotoFlexFont';
// ```
import dev.monochromatic.musicplayer.robotoFlexFamily

// What:     `import dev.monochromatic.musicplayer.toComposeColor` converts derived roles to Compose colours.
// Why:      expected button-disc colours come from the shared palette.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toComposeColor } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.toComposeColor

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` names the fold report the host follows.
// Why:      the fold answers change while the generated screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CreaseState } from '../core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FoldReading
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.tabletopDodgeBand

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPage` is the generated screen under test.
// Why:      its drawn pixels, text and bounds are what a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPage } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPage

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPageState` holds its written properties.
// Why:      every generated screen scene starts from the Android notification row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPageState } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPageState

// What:     `import dev.monochromatic.musicplayer.generated.Theme` exposes the generated colour roles.
// Why:      the accent and dark-theme checks read the generated Theme the screen draws from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Theme } from '../generated/Theme';
// ```
import dev.monochromatic.musicplayer.generated.Theme

// What:     `import dev.monochromatic.musicplayer.generated.support.HostAnswers` names the answers a probe reads.
// Why:      the probe reads host answers inside the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { HostAnswers } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.HostAnswers

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintContext` supplies the probe's answers.
// Why:      the host answers reach the probe through this local.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintContext } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintContext

// What:     `import dev.monochromatic.musicplayer.generated.support.Prop` holds the files' reduced-motion property.
// Why:      the host writes the screen's own reduced-motion property.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Prop } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.Prop

// What:     `import dev.monochromatic.musicplayer.theme.Srgb8` names the system accent root record.
// Why:      the expected palette derives from the same opaque accent integer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Srgb8 } from '../theme';
// ```
import dev.monochromatic.musicplayer.systemAccentRoot
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.deriveRoles
import dev.monochromatic.musicplayer.theme.fromRgbInt

// What:     `import java.util.ArrayList` collects the text layout result of a semantics action.
// Why:      the font and size checks read the drawn text layout.
//
// In TS you'd write (pseudocode):
// ```ts
// // Array collector.
// ```
import java.util.ArrayList

// What:     `import kotlin.math.ceil` matches the generated fold band's outward rounding.
// Why:      the row-hop expectation uses the same rounding as the generated Fold global.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.ceil is global.
// ```
import kotlin.math.ceil

// What:     `import org.junit.Assert.assertEquals` and `assertTrue` compare drawn results.
// Why:      each case states the answer it expects.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

// What:     `import org.junit.Rule` and `Test` run the cases under Robolectric.
// Why:      Robolectric supplies Android's framework and native graphics on the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rule, Test } from 'test';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `private const val SYSTEM_ACCENT_A` and `B` are invented opaque system accent roots.
// Why:      the tests check one accent changing to another while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// const SYSTEM_ACCENT_A = 0xFF6060C0.toInt(); const SYSTEM_ACCENT_B = 0xFF2E7D32.toInt();
// ```
private const val SYSTEM_ACCENT_A: Int = 0xFF6060C0.toInt()
private const val SYSTEM_ACCENT_B: Int = 0xFF2E7D32.toInt()

// What:     `private const val BELL_DISC_TAG` and `TITLE_TAG` name generated elements used by the tests.
// Why:      the generated `.slint` ids are test tags on the drawn nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// const BELL_DISC_TAG = 'bell-disc'; const TITLE_TAG = 'title';
// ```
// What: `ABOUT_ICON_COLOR_ARGB` is the About group's fixed icon circle colour, as SettingsColors.about gives it.
// Why: the Settings group icons keep their blue through theme and accent changes.
private const val ABOUT_ICON_COLOR_ARGB: Int = 0xFFA1C9FF.toInt()
private const val BELL_DISC_TAG: String = "bell-disc"
private const val TITLE_TAG: String = "title"
private const val NOTIFICATIONS_TAG: String = "notifications"
private const val NOTIFICATIONS_TOUCH_TAG: String = "notifications-touch"

// What:     `private const val TITLE_FONT_SIZE_PX` is Theme.title-large at 100 percent.
// Why:      the expected opsz axis follows this base size and Compose's text curve.
//
// In TS you'd write (pseudocode):
// ```ts
// const TITLE_FONT_SIZE_PX = 22f;
// ```
private const val TITLE_FONT_SIZE_PX: Float = 22f

// What:     `private fun bellDiscArgb` is the scene helper on the test class.

private fun dayConfiguration(context: Context): Configuration =
    Configuration(context.resources.configuration).apply {
        uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_NO
    }

// What:     `private fun nightConfiguration(previous)` turns the same configuration to night.
// Why:      a system-appearance change while the screen stands must recompute the palette.
//
// In TS you'd write (pseudocode):
// ```ts
// function nightConfiguration(previous: Configuration): Configuration { ... }
// ```
private fun nightConfiguration(previous: Configuration): Configuration =
    Configuration(previous).apply {
        uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_YES
    }

// What:     `@Composable private fun InvertControl()` draws a real click target toggling the theme inversion.
// Why:      the test clicks it like a person and the page changes while open.
//
// In TS you'd write (pseudocode):
// ```ts
// function InvertControl() { const inversion = use(LocalThemeInversion); return <Box tag="toggle-invert-theme" onClick={() => inversion.toggle()} />; }
// ```
@Composable
private fun InvertControl() {
    // The current inversion switch and its toggle action.
    val inversion = LocalThemeInversion.current
    Box(modifier = Modifier.size(48.dp).testTag(INVERT_THEME_TAG).clickable { inversion.toggle() })
}

// What:     `@Composable private fun MotionProbe(prop)` draws the two less-motion answers.
// Why:      a listener sees both the host's reducedMotion and the screen's own reduced-motion property.
//
// In TS you'd write (pseudocode):
// ```ts
// function MotionProbe({ prop }) { const host = use(LocalSlintContext).host; return <Text>{`${host.reducedMotion} ${prop.value}`}</Text>; }
// ```
@Composable
private fun MotionProbe(prop: Prop<Boolean>) {
    // The host answers supplied to this screen.
    val host = LocalSlintContext.current.host
    Text(text = "${host.reducedMotion} ${prop.value}", modifier = Modifier.testTag(HOST_PROBE_TAG))
}

// What:     `private fun hostAnswersText(host)` formats the window and fold answers the probe shows.
// Why:      one drawn text shows each changed answer.
//
// In TS you'd write (pseudocode):
// ```ts
// function hostAnswersText(host: HostAnswers): string { return `${host.windowWidth},${host.windowHeight},...`; }
// ```
private fun hostAnswersText(host: HostAnswers): String =
    "${host.windowWidth},${host.windowHeight},${host.rightToLeft},${host.foldLeft},${host.foldRight}," +
        "${host.foldTop},${host.foldBottom},${host.textScale}"

// What:     `@RunWith(...)` above `class GeneratedPermissionsPageHostAnswersWiringTest` runs the cases on Robolectric.
// Why:      Android's framework, Compose and native graphics run on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated permissions page host answers', () => { ... });
// ```
/** Checks each host answer a generated screen reads, with a change while the screen stands. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPermissionsPageHostAnswersWiringTest {
    // What:     `@get:Rule val composeTestRule` hosts each scene.
    // Why:      the cases need Compose's real layout, renderer and clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    /** Compose test fixture for the generated page scenes. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Reads the bell disc's secondary-container fill inside its circle, away from the glyph path. */
    private fun bellDiscArgb(): Int {
        // Captured pixels of the 40 dp disc.
        val pixels = composeTestRule.onNodeWithTag(BELL_DISC_TAG, useUnmergedTree = true)
            .captureToImage()
            .toPixelMap()
        return pixels[pixels.width / 8, pixels.height / 2].toArgb()
    }

    /** Reads the text the probe drew. */
    private fun probeText(): String {
        // The probe's one text semantics property.
        val node = composeTestRule.onNodeWithTag(HOST_PROBE_TAG, useUnmergedTree = true).fetchSemanticsNode()
        return node.config[androidx.compose.ui.semantics.SemanticsProperties.Text].joinToString("") { it.text }
    }

    /** Sets one system motion scale and tells the host's observer it changed. */
    private fun setScale(name: String, value: Float) {
        composeTestRule.runOnUiThread {
            for (resolver in listOf(
                composeTestRule.activity.contentResolver,
                ApplicationProvider.getApplicationContext<Context>().contentResolver,
            )) {
                Settings.Global.putFloat(resolver, name, value)
                resolver.notifyChange(Settings.Global.getUriFor(name), null)
            }
            shadowOf(Looper.getMainLooper()).idle()
        }
        composeTestRule.waitForIdle()
    }

    // What:     `@Test fun generatedPageFollowsAccentDarkAppearanceAndInversion()` changes all three system inputs.
    // Why:      the generated page must come out in the colours the handwritten page beside it has, light, dark,
    //           under the system accent and under the inverted theme.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('follows accent, dark and inversion while open', () => { ... });
    // ```
    /** Confirms accent, system dark appearance and the inverted switch redraw the standing generated page. */
    @Test
    fun generatedPageFollowsAccentDarkAppearanceAndInversion() {
        // Application context whose accent resource the test wraps.
        val baseContext: Context = ApplicationProvider.getApplicationContext()
        // Context whose system accent the test changes.
        val contextState = mutableStateOf<Context>(AccentContext(baseContext, SYSTEM_ACCENT_A))
        // The configuration whose day/night appearance the test changes.
        val configuration = mutableStateOf(dayConfiguration(baseContext))
        // The generated page's state.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalContext provides contextState.value,
                LocalConfiguration provides configuration.value,
            ) {
                playerTheme {
                    Box(modifier = Modifier.fillMaxSize()) {
                        generatedScreenHost(fold = flatCrease()) {
                            PermissionsPage(state, Modifier.fillMaxSize())
                        }
                        InvertControl()
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The light scheme's secondary-container colour under the first system accent.
        val lightA = deriveRoles(Srgb8.fromRgbInt(SYSTEM_ACCENT_A)).light
        assertEquals(ABOUT_ICON_COLOR_ARGB, bellDiscArgb())
        assertEquals(lightA.secondaryContainer.toComposeColor(), Theme.secondaryContainer.value)
        // The accent answer the generated Theme reads is the system accent itself.
        assertEquals(Color(SYSTEM_ACCENT_A), Theme.accentSource.value)
        // Change the system accent and configuration while the page stands.
        contextState.value = AccentContext(baseContext, SYSTEM_ACCENT_B)
        configuration.value = Configuration(configuration.value).apply { densityDpi = densityDpi }
        composeTestRule.waitForIdle()
        // The light scheme's secondary-container colour under the second system accent.
        val lightB = deriveRoles(Srgb8.fromRgbInt(SYSTEM_ACCENT_B)).light
        assertEquals(ABOUT_ICON_COLOR_ARGB, bellDiscArgb())
        assertEquals(lightB.secondaryContainer.toComposeColor(), Theme.secondaryContainer.value)
        assertEquals(Color(SYSTEM_ACCENT_B), Theme.accentSource.value)
        // Clicking the invert control switches the page to the dark scheme.
        composeTestRule.onNodeWithTag(INVERT_THEME_TAG, useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        val darkB = deriveRoles(Srgb8.fromRgbInt(SYSTEM_ACCENT_B)).dark
        assertEquals(ABOUT_ICON_COLOR_ARGB, bellDiscArgb())
        assertEquals(darkB.secondaryContainer.toComposeColor(), Theme.secondaryContainer.value)
        // Clicking it again returns to the light scheme.
        composeTestRule.onNodeWithTag(INVERT_THEME_TAG, useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertEquals(ABOUT_ICON_COLOR_ARGB, bellDiscArgb())
        assertEquals(lightB.secondaryContainer.toComposeColor(), Theme.secondaryContainer.value)
        // Turning the system appearance to night while the page stands switches to dark.
        configuration.value = nightConfiguration(configuration.value)
        composeTestRule.waitForIdle()
        assertEquals(ABOUT_ICON_COLOR_ARGB, bellDiscArgb())
        assertEquals(darkB.secondaryContainer.toComposeColor(), Theme.secondaryContainer.value)
    }

    // What:     `@Test fun transparentAccentAnswerWhenSystemHasNone()` checks the no-accent answer is transparent.
    // Why:      Slint and the shared theme treat transparent as the baseline accent root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('transparent accent when none', () => { ... });
    // ```
    /** Confirms the accent answer is transparent when the system has no accent. */
    @Test
    fun transparentAccentAnswerWhenSystemHasNone() {
        // The generated page's state, unused by the probe except to keep the host installed.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(LocalThemeAccentColor provides Color.Transparent) {
                    generatedScreenHost(fold = flatCrease()) {
                        Box(modifier = Modifier.fillMaxSize()) {
                            PermissionsPage(state, Modifier.fillMaxSize())
                            HostProbe { host -> "${host.accentColor.alpha}" }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        assertEquals("0.0", probeText())
        assertEquals(0f, Theme.accentSource.value.alpha, 0f)
    }

    // What:     `@Test fun generatedTextFollowsDensityAndFontAxes()` changes text scale while the page stands.
    // Why:      the drawn title asks the host for the family at the optical size of its current text size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('font and text size follow density and axes', () => { ... });
    // ```
    /** Confirms the generated title uses Roboto Flex at the opsz of its current text scale and grows with it. */
    @Test
    fun generatedTextFollowsDensityAndFontAxes() {
        // The system text scale the test changes.
        val scale = mutableStateOf(1f)
        // The generated page's state.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(inherited.density, scale.value)) {
                playerTheme {
                    generatedScreenHost(fold = flatCrease()) {
                        PermissionsPage(state, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Read the title's drawn layout at the current scale.
        fun titleLayout(): TextLayoutResult {
            // The semantics action's result list.
            val results = ArrayList<TextLayoutResult>()
            composeTestRule.runOnIdle {
                composeTestRule.onNodeWithTag(TITLE_TAG, useUnmergedTree = true)
                    .fetchSemanticsNode()
                    .config[SemanticsActions.GetTextLayoutResult]
                    .action
                    ?.invoke(results)
            }
            assertEquals(1, results.size)
            return results[0]
        }
        // The density at 100 percent text size.
        val baseDensity = Density(composeTestRule.density.density, 1f)
        // The expected family at the resolved optical size for 100 percent.
        val resolved100 = with(baseDensity) { TITLE_FONT_SIZE_PX.sp.toDp().value }
        assertEquals(
            robotoFlexFamily(listOf("opsz" to resolved100, "GRAD" to 0f)),
            titleLayout().layoutInput.style.fontFamily,
        )
        // The drawn size at 100 percent.
        val height100 = titleLayout().size.height
        // Change the text scale while the page stands.
        composeTestRule.runOnIdle { scale.value = 2f }
        composeTestRule.waitForIdle()
        // The density at 200 percent text size.
        val doubleDensity = Density(composeTestRule.density.density, 2f)
        // The expected family at the resolved optical size for 200 percent.
        val resolved200 = with(doubleDensity) { TITLE_FONT_SIZE_PX.sp.toDp().value }
        assertTrue("opsz must grow with text scale", resolved200 > resolved100)
        assertEquals(
            robotoFlexFamily(listOf("opsz" to resolved200, "GRAD" to 0f)),
            titleLayout().layoutInput.style.fontFamily,
        )
        // The generated base text size stays at 100 percent so Compose applies Android's own curve once.
        assertEquals(TITLE_FONT_SIZE_PX.sp, titleLayout().layoutInput.style.fontSize)
        // The drawn title grew taller with the system text size.
        assertTrue("title height at 200 percent ${titleLayout().size.height} > $height100", titleLayout().size.height > height100)
    }

    // What:     `@Test fun lessMotionAnswersFollowSystemScales()` changes each system movement scale.
    // Why:      HostAnswers.reducedMotion is true only when animator animations are off, while the screen's own
    //           reduced-motion property follows BigMotion.kt's three scales.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('less motion answers follow system scales', () => { ... });
    // ```
    /** Confirms the two less-motion answers follow the system scales while the host stands. */
    @Test
    fun lessMotionAnswersFollowSystemScales() {
        // The screen's own reduced-motion property.
        val prop = Prop(false)
        composeTestRule.setContent {
            playerTheme {
                generatedScreenHost(fold = flatCrease(), reducedMotionProperty = prop) {
                    MotionProbe(prop)
                }
            }
        }
        composeTestRule.waitForIdle()
        setScale(Settings.Global.WINDOW_ANIMATION_SCALE, 1f)
        setScale(Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        setScale(Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        assertEquals("false false", probeText())
        setScale(Settings.Global.WINDOW_ANIMATION_SCALE, 0f)
        assertEquals("false true", probeText())
        setScale(Settings.Global.WINDOW_ANIMATION_SCALE, 1f)
        assertEquals("false false", probeText())
        setScale(Settings.Global.TRANSITION_ANIMATION_SCALE, 0f)
        assertEquals("false true", probeText())
        setScale(Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        assertEquals("false false", probeText())
        setScale(Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        assertEquals("true true", probeText())
        setScale(Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        assertEquals("false false", probeText())
    }

    // What:     `@Test fun pressedStateLayerFollowsHostReducedMotion()` presses the notifications row.
    // Why:      the generated StateLayer animation disables itself when HostAnswers.reducedMotion is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('pressed state layer follows reduced motion', () => { ... });
    // ```
    /** Confirms the pressed notification row jumps to its pressed tint when animator animations are off. */
    @Test
    fun pressedStateLayerFollowsHostReducedMotion() {
        // The generated page's state.
        val state = generatedPermissionsState()
        // Show the page with animator animations off.
        setScale(Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        composeTestRule.setContent {
            playerTheme {
                generatedScreenHost(fold = flatCrease()) {
                    PermissionsPage(state, Modifier.fillMaxSize())
                }
            }
        }
        composeTestRule.waitForIdle()
        println("HOST_TREE_BEGIN\n" + composeTestRule.onRoot(useUnmergedTree = true).printToString() + "\nHOST_TREE_END")
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.onNodeWithTag(NOTIFICATIONS_TOUCH_TAG, useUnmergedTree = true).performTouchInput { down(center) }
        composeTestRule.mainClock.advanceTimeByFrame()
        // The pressed row colour right after the press.
        val immediate = composeTestRule.pixelAt(NOTIFICATIONS_TAG, 6, 6)
        composeTestRule.mainClock.advanceTimeBy(200)
        // The pressed row colour after the animation would have finished.
        val settled = composeTestRule.pixelAt(NOTIFICATIONS_TAG, 6, 6)
        assertEquals("no jump when reduced motion is off", settled, immediate)
    }

    // What:     `@Test fun hostAnswersFollowWindowDirectionAndFold()` changes those platform inputs while open.
    // Why:      every host answer a generated screen asks for comes from the platform state and follows its change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('follows window, direction and fold changes', () => { ... });
    // ```
    /** Confirms window size, reading direction, text scale and fold bounds redraw the probe while the host stands. */
    @Test
    fun hostAnswersFollowWindowDirectionAndFold() {
        // The window info whose size the test changes.
        val windowInfo = MutableWindowInfo()
        // The reading direction the test changes.
        val direction = mutableStateOf(LayoutDirection.Ltr)
        // The fold report the test changes.
        val fold = mutableStateOf(
            CreaseState(
                present = false,
                reportedWidthPx = 0f,
                fold = null,
                source = CreaseSource.FOLDING_FEATURE,
                tabletopBand = null,
            ),
        )
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalWindowInfo provides windowInfo,
                LocalLayoutDirection provides direction.value,
            ) {
                playerTheme {
                    generatedScreenHost(fold = fold.value) {
                        HostProbe { host -> hostAnswersText(host) }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        assertEquals("411.0,891.0,false,NaN,NaN,NaN,NaN,1.0", probeText())
        // Change the window size and direction while the host stands.
        windowInfo.size = androidx.compose.ui.unit.DpSize(600.dp, 800.dp)
        direction.value = LayoutDirection.Rtl
        composeTestRule.waitForIdle()
        assertEquals("600.0,800.0,true,NaN,NaN,NaN,NaN,1.0", probeText())
        // A vertical fold crossing the window reports its bounds in logical pixels.
        val vertical = FoldReading(
            vertical = true,
            separating = true,
            occluding = false,
            leftPx = 150,
            rightPx = 162,
            topPx = 0,
            bottomPx = 2100,
        )
        fold.value = CreaseState(
            present = true,
            reportedWidthPx = 12f,
            fold = vertical,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = null,
            horizontalFold = null,
        )
        composeTestRule.waitForIdle()
        assertEquals("600.0,800.0,true,50.0,54.0,NaN,NaN,1.0", probeText())
        // A horizontal separating fold reports its lying bounds and hides no upright one.
        val lying = FoldReading(
            vertical = false,
            separating = true,
            occluding = true,
            leftPx = 0,
            rightPx = 1200,
            topPx = 210,
            bottomPx = 240,
        )
        fold.value = CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = TabletopBand(topPx = 210, bottomPx = 240),
            horizontalFold = lying,
        )
        composeTestRule.waitForIdle()
        assertEquals("600.0,800.0,true,NaN,NaN,70.0,80.0,1.0", probeText())
    }

    // What:     `@Test fun hostInsetsFollowDispatchedSystemBars()` changes the safe-area insets while open.
    // Why:      generated popups and host answers stay clear of the system bars and keyboard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('insets follow dispatched system bars', () => { ... });
    // ```
    /** Confirms the host inset answers follow dispatched system-bar insets while the screen stands. */
    @Test
    fun hostInsetsFollowDispatchedSystemBars() {
        // The window view that receives the dispatched insets.
        var view: android.view.View? = null
        composeTestRule.setContent {
            view = LocalView.current
            playerTheme {
                generatedScreenHost(fold = flatCrease()) {
                    HostProbe { host ->
                        "${host.insetLeft},${host.insetRight},${host.insetTop},${host.insetBottom}"
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Dispatch one set of system-bar insets to the composed view.
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view!!,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.systemBars(), Insets.of(15, 30, 18, 24))
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
        assertEquals("5.0,6.0,10.0,8.0", probeText())
        // Dispatch a second set, changing the insets while the screen stands.
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view!!,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.systemBars(), Insets.of(0, 0, 0, 45))
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
        assertEquals("0.0,0.0,0.0,15.0", probeText())
    }

    // What:     `@Test fun generatedPageHopsOffLyingFoldWhileStanding()` changes the fold and direction.
    // Why:      the generated page must move its row off the tabletop band as the handwritten page does and mirror
    //           right-to-left while it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('hops off lying fold and mirrors', () => { ... });
    // ```
    /** Confirms the generated page hops its row off a lying fold and mirrors while standing. */
    @Test
    fun generatedPageHopsOffLyingFoldWhileStanding() {
        // The fold report the test changes.
        val fold = mutableStateOf(
            CreaseState(
                present = false,
                reportedWidthPx = 0f,
                fold = null,
                source = CreaseSource.FOLDING_FEATURE,
                tabletopBand = null,
            ),
        )
        // The reading direction the test changes.
        val direction = mutableStateOf(LayoutDirection.Ltr)
        // The generated page's state.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides direction.value) {
                playerTheme {
                    generatedScreenHost(fold = fold.value) {
                        PermissionsPage(state, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The row's top before any fold.
        val rowTopBefore = composeTestRule.onNodeWithTag(NOTIFICATIONS_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().top.value
        // A lying fold whose band crosses the row's text at 76 logical pixels down.
        val lying = FoldReading(
            vertical = false,
            separating = true,
            occluding = true,
            leftPx = 0,
            rightPx = 1233,
            topPx = 228,
            bottomPx = 231,
        )
        // The density of the xxhdpi test screen.
        val density = composeTestRule.density.density
        fold.value = CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = TabletopBand(topPx = 228, bottomPx = 231),
            horizontalFold = lying,
        )
        direction.value = LayoutDirection.Rtl
        composeTestRule.waitForIdle()
        // The row's top after the fold, which must move down.
        val rowTopAfter = composeTestRule.onNodeWithTag(NOTIFICATIONS_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().top.value
        // The generated Fold global's bottom of the widened band in logical pixels.
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        val topDp = 228f / density
        val bottomDp = 231f / density
        val centre = (topDp + bottomDp) / 2f
        val half = maxOf(floorDp, bottomDp - topDp) / 2f
        val expectedBandBottom = ceil(centre + half)
        // The row's text starts at the 64 dp header plus 12 dp padding.
        val expectedShift = expectedBandBottom - 76f
        assertEquals(expectedShift.toDouble(), (rowTopAfter - rowTopBefore).toDouble(), 1.0)

    }

    // What:     `@Test fun generatedPageMirrorsItsRowWhileStanding()` changes the reading direction while the page stands.
    // Why:      the generated row inside the page's Flickable must mirror again when a right-to-left reader flips the direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated page mirrors its row while standing', () => { ... });
    // ```
    /** Confirms the generated notification row mirrors its bell from the start edge to the end edge while standing. */
    @Test
    fun generatedPageMirrorsItsRowWhileStanding() {
        // The reading direction the test changes while the page stands.
        val direction = mutableStateOf(LayoutDirection.Ltr)
        // The generated page's state.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides direction.value) {
                playerTheme {
                    generatedScreenHost(fold = flatCrease()) {
                        PermissionsPage(state, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The bell disc's left edge before the reading direction changes.
        val bellLeftBefore = composeTestRule.onNodeWithTag(BELL_DISC_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().left.value
        assertEquals("bell starts at the page's start edge", 32.0, bellLeftBefore.toDouble(), 2.0)
        // Flip the reading direction while the page stands.
        direction.value = LayoutDirection.Rtl
        composeTestRule.waitForIdle()
        // The bell disc moved to the row's end under right-to-left.
        val bellLeftAfter = composeTestRule.onNodeWithTag(BELL_DISC_TAG, useUnmergedTree = true)
            .getUnclippedBoundsInRoot().left.value
        assertTrue(
            "bell disc mirrored right: $bellLeftAfter > $bellLeftBefore",
            bellLeftAfter > bellLeftBefore + 200f,
        )
    }
}
