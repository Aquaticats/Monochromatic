// What:     `package ...wiring` places this Robolectric Compose test beside the other generated-screen tests.
// Why:      it opens a generated page through the app's host and checks what its first composition and layout read.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` gives the resolver whose motion scales the host reads.
// Why:      the screen's reduced-motion property follows Android's three motion scales.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// ```
import android.content.Context

// What:     `import android.provider.Settings` names the motion scale the test switches.
// Why:      switching the window scale off makes the screen's reduced-motion property true.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Settings } from 'android/provider';
// ```
import android.os.Looper
import android.provider.Settings

// What:     `import androidx.compose.foundation.layout.Box`, `fillMaxSize` and `requiredSize` place the scene.
// Why:      a generated page fills its parent, so the test gives it a measured window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize

// What:     `import androidx.compose.runtime.Composable` marks the probe that reads the host values during composition.
// Why:      the test records what the first composition read before any later composition runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.ui.platform.testTag` names the boxes the standing-page test toggles.
// Why:      the test proves an unrelated recomposition arrived while the page stood.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds the toggled box.
// Why:      the test verifies the unrelated recomposition reached the standing page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.Modifier` attaches the layout counter to the generated page's box.
// Why:      the test counts each measure pass and records the host values that pass laid out with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.layout.layout` wraps a node to run code on every measure pass.
// Why:      counting measures shows the first layout happened once with the host's final values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout

// What:     `import androidx.compose.ui.test.junit4.createComposeRule` hosts each generated page scene.
// Why:      the scene needs Compose's real composition, layout and test clock.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule

// What:     `import androidx.compose.ui.unit.dp` sizes the test window.
// Why:      the generated page needs a measured parent to lay itself out.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
// What:     `import androidx.compose.ui.unit.Density` is a screen's pixels per dp and its text scale.
// Why:      the app's letter styles are made for one density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density

import androidx.compose.ui.unit.dp

// What:     `import androidx.compose.ui.text.TextStyle` names the Material text role the expected factor comes from.
// Why:      the host derives each line-height factor from that role's size and line height.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.test.core.app.ApplicationProvider` gives the application context with the motion scales.
// Why:      the host's observers read those scales from the application's resolver.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ApplicationProvider } from '@androidx/test/core';
// ```
import androidx.test.core.app.ApplicationProvider

// What:     `import dev.monochromatic.musicplayer.MusicPlayerApplication` is the app's own application class.
// Why:      the line-height factors are written when the app starts, before any composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MusicPlayerApplication } from '../MusicPlayerApplication';
// ```
import dev.monochromatic.musicplayer.MusicPlayerApplication

// What:     `import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX` is the least fold clearance in pixels.
// Why:      the generated Fold global's crease floor is that clearance divided by the window density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CREASE_FLOOR_WIDTH_PX } from '../core/SettingsPaneSplit';
// ```
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX

// What:     `import dev.monochromatic.musicplayer.core.CreaseSource`, `CreaseState` and `FoldReading` describe the fold.
// Why:      the test opens the page with a vertical fold so its Fold values differ from the generated defaults.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CreaseSource, CreaseState, FoldReading } from '../core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FoldReading

// What:     `import dev.monochromatic.musicplayer.generated.Fold` is the generated fold global the page reads.
// Why:      the first composition and first layout must already see its final values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Fold } from '../generated/Fold';
// ```
import dev.monochromatic.musicplayer.generated.Fold

// What:     `import dev.monochromatic.musicplayer.generated.FirstRunPane` and its state are the first-start screen.
// Why:      the first start is one of the generated pages that opens through the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FirstRunPane, FirstRunPaneState } from '../generated/FirstRunPane';
// ```
import dev.monochromatic.musicplayer.generated.FirstRunPane
import dev.monochromatic.musicplayer.generated.FirstRunPaneState

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPage` is the Permissions screen.
// Why:      Permissions is one of the generated pages that opens through the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPage } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPage

// What:     `import dev.monochromatic.musicplayer.generated.SettingsPage` and its state are the Settings screen.
// Why:      Settings is one of the generated pages that opens through the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SettingsPage, SettingsPageState } from '../generated/SettingsPage';
// ```
import dev.monochromatic.musicplayer.generated.SettingsPage
import dev.monochromatic.musicplayer.generated.SettingsPageState

// What:     `import dev.monochromatic.musicplayer.generated.Theme` is the generated theme global the page reads.
// Why:      the first composition and first layout must already see the host's line-height factors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Theme } from '../generated/Theme';
// ```
import dev.monochromatic.musicplayer.generated.Theme

// What:     `import dev.monochromatic.musicplayer.generated.support.Prop` is the generated property type.
// Why:      the test passes the screen's own reduced-motion property to the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Prop } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.Prop

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintDependencyListener` is the support's change listener.
// Why:      a test listener counts every write each generated property receives.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SlintDependencyListener } from '../generated/support/AnimationSupport';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintDependencyListener

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintPropTracking` notifies listeners on every write.
// Why:      registering a listener on one property counts exactly that property's writes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintPropTracking } from '../generated/support/AnimationSupport';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintPropTracking

// What:     `import dev.monochromatic.musicplayer.generatedScreenHost` is the app's one generated-screen host.
// Why:      the test opens each page through the host the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { generatedScreenHost } from '../GeneratedScreenHost';
// ```
import dev.monochromatic.musicplayer.generatedScreenHost

// What:     `import dev.monochromatic.musicplayer.playerTheme` gives the app's theme around the host.
// Why:      the pages draw under the same Material theme as the app's screens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTheme } from '../PlayerTheme';
// ```
import dev.monochromatic.musicplayer.playerTheme

// What:     `import dev.monochromatic.musicplayer.playerTypography` holds the Material roles the host reads.
// Why:      the expected line-height factors come from those roles, not from written numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerTypography } from '../RobotoFlexFont';
// ```
import dev.monochromatic.musicplayer.playerTypography

// What:     `import org.junit.Assert.assertEquals` and `assertTrue` check the recorded first-open facts.
// Why:      the test states each value the first composition and layout must read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

// What:     `import org.junit.Before` resets the shared generated globals before each case.
// Why:      the generated Theme, Fold and support objects are shared by every test in the process.
//
// In TS you'd write (pseudocode):
// ```ts
// import { beforeEach } from 'test';
// ```
import org.junit.Before

// What:     `import org.junit.Rule` and `Test` run the cases under Robolectric.
// Why:      Robolectric supplies Android's framework and Compose's runtime on the host JVM.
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

// What:     `private const val ROBOTO_FLEX_NATURAL_LINE_RATIO` is Roboto Flex's natural line height per size.
// Why:      the host divides each Material role's line/height ratio by this font ratio.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROBOTO_FLEX_NATURAL_LINE_RATIO = 2400 / 2048;
// ```
private const val ROBOTO_FLEX_NATURAL_LINE_RATIO: Float = 2400f / 2048f

// What:     `private const val FOLD_LEFT_PX`, `FOLD_RIGHT_PX`, `FOLD_BOTTOM_PX` are the reported vertical fold edges.
// Why:      the test opens each page with this fold so the generated defaults differ from the host's answers.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOLD_LEFT_PX = 150; const FOLD_RIGHT_PX = 162; const FOLD_BOTTOM_PX = 2100;
// ```
private const val FOLD_LEFT_PX: Int = 150
private const val FOLD_RIGHT_PX: Int = 162
private const val FOLD_BOTTOM_PX: Int = 2100

// What:     `private const val TOLERANCE` is the float comparison allowance for computed factors.
// Why:      the test and host compute the same values in float arithmetic.
//
// In TS you'd write (pseudocode):
// ```ts
// const TOLERANCE = 0.0001;
// ```
private const val TOLERANCE: Float = 0.0001f

// What:     `private data class HostValues` is the host values a composition or layout pass read.
// Why:      the test records one snapshot per composition and per layout pass and compares it with the final values.
//
// In TS you'd write (pseudocode):
// ```ts
// type HostValues = { bodyLarge: number; foldKnown: boolean; foldLeft: number; foldRight: number;
//   creaseFloor: number; reducedMotion: boolean };
// ```
private data class HostValues(
    /** Body-large line-height factor read from the generated Theme global. */
    val bodyLargeLineFactor: Float,
    /** Whether the generated Fold global knew the fold. */
    val foldKnown: Boolean,
    /** Left edge of the upright fold in the generated Fold global. */
    val foldLeft: Float,
    /** Right edge of the upright fold in the generated Fold global. */
    val foldRight: Float,
    /** Physical crease floor in the generated Fold global. */
    val creaseFloor: Float,
    /** The screen's own reduced-motion property. */
    val reducedMotion: Boolean,
)

// What:     `private fun lineHeightFactor(style)` mirrors the host's factor from a Material role.
// Why:      the expected value is derived from the app's own Material roles and bundled font metrics.
//
// In TS you'd write (pseudocode):
// ```ts
// function lineHeightFactor(style: TextStyle): number { ... }
// ```
private fun lineHeightFactor(style: TextStyle): Float {
    /** The role's size in sp at 100 percent. */
    val size = style.fontSize.value
    /** The role's line height in sp at 100 percent. */
    val line = style.lineHeight.value
    // A role without a usable line height keeps the font's natural line height.
    if (size <= 0f || line <= 0f || !line.isFinite()) {
        return 1f
    }
    return (line / size) / ROBOTO_FLEX_NATURAL_LINE_RATIO
}

// What:     `private fun readHostValues(motion)` reads the generated globals and reduced-motion property.
// Why:      both the composition probe and the layout counter record these same values at their own phase.
//
// In TS you'd write (pseudocode):
// ```ts
// function readHostValues(motion: Prop<boolean>): HostValues { ... }
// ```
private fun readHostValues(motion: Prop<Boolean>): HostValues = HostValues(
    bodyLargeLineFactor = Theme.bodyLargeLineFactor.value,
    foldKnown = Fold.known.value,
    foldLeft = Fold.left.value,
    foldRight = Fold.right.value,
    creaseFloor = Fold.creaseFloor.value,
    reducedMotion = motion.value,
)

// What:     `private fun Modifier.recordLayout(motion, layouts)` counts each measure pass and its read values.
// Why:      a first layout at other host values then shows as a wrong recorded snapshot and a count above one.
//
// In TS you'd write (pseudocode):
// ```ts
// const recordLayout = (motion, layouts) => layout((measurable, constraints) => { ... });
// ```
private fun Modifier.recordLayout(
    motion: Prop<Boolean>,
    layouts: MutableList<HostValues>,
): Modifier = layout { measurable, constraints ->
    // Record the host values this measure pass reads.
    layouts.add(readHostValues(motion))
    // Measure the child once under the incoming constraints.
    val placeable = measurable.measure(constraints)
    // Report the child's size and place it at the origin.
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What:     `@Composable private fun ReadProbe(motion, reads)` records each composition's host values.
// Why:      the first composition's snapshot shows whether the page was composed before the host wrote its values.
//
// In TS you'd write (pseudocode):
// ```ts
// function ReadProbe({ motion, reads }) { reads.push(readHostValues(motion)); }
// ```
@Composable
private fun ReadProbe(
    motion: Prop<Boolean>,
    reads: MutableList<HostValues>,
) {
    // Record the host values this composition reads.
    reads.add(readHostValues(motion))
}

// What:     `private fun verticalFold()` builds the fold report the host answers from.
// Why:      its values differ from generated defaults, so a first pass before the host writes is visible.
//
// In TS you'd write (pseudocode):
// ```ts
// function verticalFold(): CreaseState { ... }
// ```
private fun verticalFold(
    leftPx: Int = FOLD_LEFT_PX,
    rightPx: Int = FOLD_RIGHT_PX,
): CreaseState = CreaseState(
    present = true,
    reportedWidthPx = (rightPx - leftPx).toFloat(),
    fold = FoldReading(
        vertical = true,
        separating = true,
        occluding = false,
        leftPx = leftPx,
        rightPx = rightPx,
        topPx = 0,
        bottomPx = FOLD_BOTTOM_PX,
    ),
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
    horizontalFold = null,
)

// What:     `private class WriteCounter` counts writes a generated property receives while registered.
// Why:      the standing-page test proves each moved host value is written once for a change and never again.
//
// In TS you'd write (pseudocode):
// ```ts
// class WriteCounter implements SlintDependencyListener { writes = 0; changed() { this.writes++; } }
// ```
private class WriteCounter : SlintDependencyListener {
    /** Number of property writes that notified this listener. */
    var writes: Int = 0

    /** Runs before animated bindings, which this counter does not care about. */
    override val slintListenerPriority: Int = 0

    /** Dependencies the support sets when this listener is registered. */
    override var slintDependencies: Set<Any> = emptySet()

    /** Counts one write of the property this listener follows. */
    override fun slintDependencyChanged(nowNanos: Long) {
        // Add one to this property's write count.
        writes += 1
    }
}

// What:     `private fun countWrites(on)` registers one counter for the generated property [on].
// Why:      each call counts writes to exactly that property while the returned counter is held.
//
// In TS you'd write (pseudocode):
// ```ts
// function countWrites(on: unknown): WriteCounter { const c = new WriteCounter(); SlintPropTracking.register(c, new Set([on])); return c; }
// ```
private fun countWrites(on: Any): WriteCounter {
    // The counter that receives every write of this property.
    val counter = WriteCounter()
    // Ask the support to notify the counter when this property is written.
    SlintPropTracking.register(counter, setOf(on))
    return counter
}

// What:     `@RunWith(...)` above `class GeneratedScreenHostFirstLayoutWiringTest` runs under Robolectric.
// Why:      Android's framework, Compose and native graphics run on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated screen host first layout', () => { ... });
// ```
/** Opens generated pages through the app host and checks what their first composition and layout read. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT, application = MusicPlayerApplication::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedScreenHostFirstLayoutWiringTest {
    // What:     `@get:Rule val composeTestRule` hosts each generated page scene.
    // Why:      the cases need Compose's real composition, layout and clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    /** Compose test fixture for the generated pages. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Application context that holds the motion settings the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Puts the shared generated Fold global back to values other than the host's answers before each case. */
    @Before
    fun resetGeneratedGlobals() {
        Fold.known.value = false
        Fold.left.value = 0f
        Fold.right.value = 0f
        Fold.top.value = 0f
        Fold.bottom.value = 0f
        Fold.upright.value = true
        Fold.separating.value = false
        Fold.occluding.value = false
        Fold.creaseFloor.value = 0f
    }

    /** Opens one generated page through the app host and checks its first composition and layout pass. */
    private fun openAndCheckFirstPass(
        motion: Prop<Boolean>,
        page: @Composable () -> Unit,
    ) {
        // Every composition's read host values.
        val reads = mutableListOf<HostValues>()
        // Every layout pass's read host values.
        val layouts = mutableListOf<HostValues>()
        // Density of this test window, for the fold's logical-pixel answers.
        val density = composeTestRule.density.density
        composeTestRule.setContent {
            playerTheme {
                Box(Modifier.requiredSize(411.dp, 891.dp)) {
                    generatedScreenHost(
                        fold = verticalFold(),
                        reducedMotionProperty = motion,
                    ) {
                        Box(Modifier.fillMaxSize().recordLayout(motion, layouts)) {
                            page()
                            ReadProbe(motion, reads)
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // Expected line-height factor from the app's own body-large Material text role.
        val expectedBodyLarge = lineHeightFactor(playerTypography(Density(1f)).bodyLarge)
        // Expected vertical fold left edge in logical pixels from the reported pixels and window density.
        val expectedFoldLeft = FOLD_LEFT_PX.toFloat() / density
        // Expected right fold edge in logical pixels.
        val expectedFoldRight = FOLD_RIGHT_PX.toFloat() / density
        // Expected physical crease floor in logical pixels.
        val expectedCreaseFloor = CREASE_FLOOR_WIDTH_PX / density
        // Expected reduced-motion property from the window scale switched off in this class.
        val expectedReducedMotion = true
        // The values every first-open read and layout must hold.
        val expected = HostValues(
            bodyLargeLineFactor = expectedBodyLarge,
            foldKnown = true,
            foldLeft = expectedFoldLeft,
            foldRight = expectedFoldRight,
            creaseFloor = expectedCreaseFloor,
            reducedMotion = expectedReducedMotion,
        )
        /** Reports the first field of [actual] that differs from [expected]. */
        fun assertValues(where: String, actual: HostValues) {
            assertEquals("$where body-large line factor", expected.bodyLargeLineFactor, actual.bodyLargeLineFactor, TOLERANCE)
            assertEquals("$where fold known", expected.foldKnown, actual.foldKnown)
            assertEquals("$where fold left", expected.foldLeft, actual.foldLeft, TOLERANCE)
            assertEquals("$where fold right", expected.foldRight, actual.foldRight, TOLERANCE)
            assertEquals("$where crease floor", expected.creaseFloor, actual.creaseFloor, TOLERANCE)
            assertEquals("$where reduced motion", expected.reducedMotion, actual.reducedMotion)
        }
        assertTrue("the page composed", reads.isNotEmpty())
        assertTrue("the page laid out", layouts.isNotEmpty())
        assertValues("first composition", reads.first())
        for ((index, layout) in layouts.withIndex()) {
            assertValues("layout $index", layout)
        }
        assertEquals("the page laid out once", 1, layouts.size)
        assertEquals("the page composed once", 1, reads.size)
    }

    /** Settings opens with the host's final values before its first layout. */
    @Test(timeout = CASE_LIMIT_MS)
    fun settingsPageFirstCompositionReadsHostFinalValues() {
        // Window animation off makes the screen's own reduced-motion property true.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.WINDOW_ANIMATION_SCALE, 0f)
        // Keep the other scales on so the host's animator answer stays false.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        // The screen's own reduced-motion property as a generated page starts it.
        val motion = Prop(false)
        // The generated Settings page state.
        val state = SettingsPageState()
        openAndCheckFirstPass(motion) { SettingsPage(state, Modifier.fillMaxSize()) }
    }

    /** Permissions opens with the host's final values before its first layout. */
    @Test(timeout = CASE_LIMIT_MS)
    fun permissionsPageFirstCompositionReadsHostFinalValues() {
        // Window animation off makes the screen's own reduced-motion property true.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.WINDOW_ANIMATION_SCALE, 0f)
        // Keep the other scales on so the host's animator answer stays false.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        // The screen's own reduced-motion property as a generated page starts it.
        val motion = Prop(false)
        // The generated Permissions page state the Android page shows.
        val state = generatedPermissionsState()
        openAndCheckFirstPass(motion) { PermissionsPage(state, Modifier.fillMaxSize()) }
    }

    /** The first start opens with the host's final values before its first layout. */
    @Test(timeout = CASE_LIMIT_MS)
    fun firstStartPageFirstCompositionReadsHostFinalValues() {
        // Window animation off makes the screen's own reduced-motion property true.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.WINDOW_ANIMATION_SCALE, 0f)
        // Keep the other scales on so the host's animator answer stays false.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        // The screen's own reduced-motion property as a generated page starts it.
        val motion = Prop(false)
        // The generated first-start page state with invented words.
        val state = FirstRunPaneState().apply {
            title.value = "No audio found"
            body.value = "Open a folder to hear your songs."
            primaryLabel.value = "Open a folder"
        }
        openAndCheckFirstPass(motion) { FirstRunPane(state, Modifier.fillMaxSize()) }
    }

    /** Sets the window animation scale and tells the host's observer it changed. */
    private fun setWindowScale(value: Float) {
        composeTestRule.runOnUiThread {
            Settings.Global.putFloat(context.contentResolver, Settings.Global.WINDOW_ANIMATION_SCALE, value)
            context.contentResolver.notifyChange(Settings.Global.getUriFor(Settings.Global.WINDOW_ANIMATION_SCALE), null)
            shadowOf(Looper.getMainLooper()).idle()
        }
        composeTestRule.waitForIdle()
    }

    /** A standing page comes to rest: each moved host value is written once for a change and not on other draws. */
    @Test(timeout = CASE_LIMIT_MS)
    fun standingPageWritesEachMovedHostValueOnceForEachChangeAndThenRests() {
        // Window animation off makes the screen's own reduced-motion property true.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.WINDOW_ANIMATION_SCALE, 0f)
        // Keep the other scales on so the host's animator answer stays false.
        Settings.Global.putFloat(context.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 1f)
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        // The screen's own reduced-motion property as a generated page starts it.
        val motion = Prop(false)
        // Counters for every generated line-height factor the host used to rewrite after composition.
        val lineHeightCounters = listOf(
            countWrites(Theme.bodyLargeLineFactor),
            countWrites(Theme.bodyMediumLineFactor),
            countWrites(Theme.bodySmallLineFactor),
            countWrites(Theme.titleLargeLineFactor),
            countWrites(Theme.titleMediumLineFactor),
            countWrites(Theme.labelLargeLineFactor),
        )
        // Counters for every generated Fold property the host writes.
        val foldCounters = listOf(
            countWrites(Fold.known),
            countWrites(Fold.left),
            countWrites(Fold.right),
            countWrites(Fold.top),
            countWrites(Fold.bottom),
            countWrites(Fold.upright),
            countWrites(Fold.separating),
            countWrites(Fold.occluding),
            countWrites(Fold.creaseFloor),
        )
        // Counter for the screen's own reduced-motion property.
        val motionCounter = countWrites(motion)
        // The fold report the standing page follows.
        val fold = mutableStateOf(verticalFold())
        // An unrelated state the outer scene reads to make the host compose again.
        val unrelated = mutableStateOf(false)
        // The generated Permissions page state the Android page shows.
        val state = generatedPermissionsState()
        composeTestRule.setContent {
            playerTheme {
                Box(Modifier.requiredSize(411.dp, 891.dp)) {
                    // This state change recomposes the scene around the standing host.
                    val tag = if (unrelated.value) "after-unrelated" else "before-unrelated"
                    generatedScreenHost(
                        fold = fold.value,
                        reducedMotionProperty = motion,
                    ) {
                        Box(Modifier.fillMaxSize().testTag(tag)) {
                            PermissionsPage(state, Modifier.fillMaxSize())
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        // The app start already wrote the line-height factors, so opening wrote none of them.
        assertEquals("line heights written while opening", 0, lineHeightCounters.sumOf { counter -> counter.writes })
        // The first open wrote each Fold value that differs from the generated default once.
        val foldWritesAfterOpen = foldCounters.map { counter -> counter.writes }
        assertTrue("opening wrote the fold values", foldWritesAfterOpen.sum() > 0)
        assertTrue("each fold value written at most once on open: $foldWritesAfterOpen", foldWritesAfterOpen.all { count -> count <= 1 })
        // The first open wrote the screen's reduced-motion property once.
        assertEquals("reduced motion written once on open", 1, motionCounter.writes)
        // Compose the scene again for an unrelated state change while the page stands.
        unrelated.value = true
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("after-unrelated", useUnmergedTree = true).assertExists()
        assertEquals("line heights written by an unrelated composition", 0, lineHeightCounters.sumOf { counter -> counter.writes })
        assertEquals("fold written by an unrelated composition", foldWritesAfterOpen, foldCounters.map { counter -> counter.writes })
        assertEquals("reduced motion written by an unrelated composition", 1, motionCounter.writes)
        // Change the fold while the page stands, moving its right edge.
        fold.value = verticalFold(leftPx = FOLD_LEFT_PX, rightPx = FOLD_RIGHT_PX + 30)
        composeTestRule.waitForIdle()
        // Fold writes after the change.
        val foldWritesAfterChange = foldCounters.map { counter -> counter.writes }
        assertTrue("the changed fold wrote its values", foldWritesAfterChange.sum() > foldWritesAfterOpen.sum())
        assertTrue(
            "each fold value written at most once for the fold change: $foldWritesAfterChange",
            foldWritesAfterChange.zip(foldWritesAfterOpen).all { (after, before) -> after - before <= 1 },
        )
        // A later idle draw writes nothing more, so the page came to rest.
        composeTestRule.waitForIdle()
        assertEquals("fold written again after settling", foldWritesAfterChange, foldCounters.map { counter -> counter.writes })
        // Turn the window animation back on while the page stands, which clears the property.
        setWindowScale(1f)
        assertEquals("reduced motion written once for its change", 2, motionCounter.writes)
        assertEquals("the reduced-motion property followed the system change", false, motion.value)
        composeTestRule.waitForIdle()
        assertEquals("reduced motion written again after settling", 2, motionCounter.writes)
        assertEquals("line heights never written while standing", 0, lineHeightCounters.sumOf { counter -> counter.writes })
    }
}
