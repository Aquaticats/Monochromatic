// What: draws every numeric flexbox fixture and compares each named element with Slint's measured numbers.
// Why: Slint owns the expected numbers; a flexbox that gives a child another place or size must fail this test.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the case window white.
// Why: the fixtures were measured against a white window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` is Compose's plain container used for the case window.
// Why: each case is drawn in one fixed-size box and its children are measured by the support flexbox.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.foundation.layout.requiredSize` fixes the case window's width and height in dp.
// Why: Slint's window size is the fixed box the fixture was measured in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.LocalTextStyle` carries the shared font into Compose text.
// Why: the flexbox text fixtures and the player arrangements use the same font on both sides.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
// What: `androidx.compose.material3.MaterialTheme` provides Material 3 defaults around the test content.
// Why: generated screens run inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies density, direction and text defaults.
// Why: the test sets 200 percent density and the device reading direction per case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.runtime.getValue`, `mutableStateOf` and `setValue` switch the drawn case in one rule.
// Why: one Compose rule draws every fixture in sequence.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` attaches the case window's size, background and tag.
// Why: the test reads the case window's root bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the case window white.
// Why: the fixtures were measured against a white window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.LocalDensity` reads the test density and `LocalLayoutDirection` sets the
// device reading direction.
// Why: the test needs the same density and direction as the device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.platform.testTag` names the case window for the semantics tree.
// Why: the test finds the root box by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test.junit4.v2.createComposeRule` starts a Compose test activity.
// Why: the flexbox must be drawn by the real Compose renderer, not a fake measure pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
// What: `androidx.compose.ui.test.onNodeWithTag` finds a named element and reads its bounds.
// Why: the bounds are what the listener sees on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertDoesNotExist
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.text.TextStyle` gives the test text its shared font and line settings.
// Why: Compose text uses the same font metrics as Slint's fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.unit.Density`, `LayoutDirection`, `TextUnit`, `dp` and `sp` build the test density and sizes.
// Why: Compose takes dp and sp units while Slint fixtures are in logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, TextUnit, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `org.junit.Rule`, `Test`, `RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` run the Compose test.
// Why: the module's tests draw real Compose in a JVM test with native graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `RtlCase` names one right-to-left flexbox drawing: its fixture, device answer, Compose direction
// and comparison kind.
// Why: the RTL test draws the same flexboxes under several direction combinations.
//
// In TS you'd write (pseudocode):
// ```ts
// type RtlCase = { fixture: string; rightToLeft: boolean; direction: LayoutDirection; kind: string };
// ```
private data class RtlCase(
    val fixture: String,
    val rightToLeft: Boolean,
    val direction: LayoutDirection,
    val kind: String,
)

// What: `SlintFlexboxLayoutNumericTest` draws every flexbox fixture case and the right-to-left variants.
// Why: the tests show what a listener sees and read only Slint's measured numbers as expected values.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintFlexboxLayoutNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintFlexboxLayoutNumericTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: the test reads real rendered bounds and the semantics tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `drawsEveryFlexboxCaseWithSlintsBounds` draws all flexbox fixtures and checks every measured element.
    // Why: this is the flexbox numeric test set, with Slint's own drawing as the source of each number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws every flexbox case', () => { for (const fixture of fixtures) { ... } });
    // ```
    @Test
    fun drawsEveryFlexboxCaseWithSlintsBounds() {
        // All Slint flexbox measurements, keyed by fixture name.
        val fixtures = loadFlexboxFixtures()
        // The shared Inter font family.
        val fontFamily = flexboxSharedFontFamily()
        // The case name currently drawn by the one Compose rule.
        val current = mutableStateOf<String?>(null)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val name = current.value
                    if (name != null) {
                        val fixture = fixtures.getValue(name)
                        val inherited = LocalDensity.current
                        // 200 percent text case uses fontScale 2; every other case uses 1.
                        val fontScale = if (name == "flex_text_200_percent") 2f else 1f
                        CompositionLocalProvider(
                            LocalDensity provides Density(inherited.density, fontScale),
                            LocalLayoutDirection provides LayoutDirection.Ltr,
                        ) {
                            val metrics = rememberSlintTextMetrics()
                            Box(
                                Modifier
                                    .requiredSize(fixture.width.dp, fixture.height.dp)
                                    .background(Color.White)
                                    .testTag("case-root"),
                            ) {
                                DrawFlexboxCase(name, metrics)
                            }
                        }
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (name in fixtures.keys.sorted()) {
            current.value = name
            rule.waitForIdle()
            val fixture = fixtures.getValue(name)
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            // Cases with text use the measured few-pixel line-height gap.
            val tolerance = if (
                name.contains("text") ||
                name.startsWith("player_") ||
                name == "flex_rtl_column"
            ) 2.5f else 1.25f
            for ((tag, expected) in fixture.elements) {
                val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
                try {
                    assertFlexboxClose("$name $tag x", bounds.left - root.left, expected.x, tolerance)
                    assertFlexboxClose("$name $tag y", bounds.top - root.top, expected.y, tolerance)
                    assertFlexboxClose("$name $tag width", bounds.width, expected.width, tolerance)
                    assertFlexboxClose("$name $tag height", bounds.height, expected.height, tolerance)
                } catch (error: AssertionError) {
                    failures.add(error.message ?: "assertion failed")
                }
            }
            when (name) {
                "flex_hidden" -> rule.onNodeWithTag("ghost", useUnmergedTree = true).assertDoesNotExist()
                "flex_if_absent" -> rule.onNodeWithTag("middle", useUnmergedTree = true).assertDoesNotExist()
                "flex_layout_order" -> {
                    val tags = ArrayList<String>()
                    collectFlexboxTags(
                        rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode(),
                        tags,
                    )
                    val cellOrder = tags.filter { it == "one" || it == "two" || it == "three" }
                    if (cellOrder != listOf("one", "two", "three")) {
                        throw AssertionError("flex_layout_order: screen-reader order was $cellOrder")
                    }
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }

    // What: `rightToLeftDeviceMirrorsFlexboxesFromTheDeviceAnswer` draws the RTL fixtures in both directions.
    // Why: Slint draws LTR; a row mirrors once from the device answer, row-reverse is not mirrored again,
    // a column keeps its vertical main axis and moves only its cross-axis start, and wrap-reverse keeps its lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right to left devices mirror flexbox rows once', () => { ... });
    // ```
    @Test
    fun rightToLeftDeviceMirrorsFlexboxesFromTheDeviceAnswer() {
        // The cases of the RTL test.
        val cases = listOf(
            RtlCase("flex_rtl_row", true, LayoutDirection.Rtl, "mirrored-row"),
            RtlCase("flex_rtl_row", true, LayoutDirection.Ltr, "mirrored-row"),
            RtlCase("flex_rtl_row", false, LayoutDirection.Rtl, "ltr-row"),
            RtlCase("flex_rtl_row_reverse", true, LayoutDirection.Rtl, "ltr-row"),
            RtlCase("flex_rtl_wrap_reverse", true, LayoutDirection.Rtl, "mirrored-row"),
            RtlCase("flex_rtl_column", true, LayoutDirection.Rtl, "mirrored-column"),
        )
        // All Slint flexbox measurements.
        val fixtures = loadFlexboxFixtures()
        // The shared font family.
        val fontFamily = flexboxSharedFontFamily()
        // The case index currently drawn.
        val currentIndex = mutableStateOf<Int?>(null)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val index = currentIndex.value
                    if (index != null) {
                        val rtlCase = cases[index]
                        val fixture = fixtures.getValue(rtlCase.fixture)
                        val inherited = LocalDensity.current
                        CompositionLocalProvider(
                            LocalDensity provides Density(inherited.density, 1f),
                            LocalLayoutDirection provides rtlCase.direction,
                        ) {
                            val metrics = rememberSlintTextMetrics()
                            Box(
                                Modifier
                                    .requiredSize(fixture.width.dp, fixture.height.dp)
                                    .background(Color.White)
                                    .testTag("case-root"),
                            ) {
                                when (rtlCase.fixture) {
                                    "flex_rtl_row" -> DrawFlexRtlRow(rtlCase.rightToLeft)
                                    "flex_rtl_row_reverse" -> DrawFlexRtlRowReverse(rtlCase.rightToLeft)
                                    "flex_rtl_column" -> DrawFlexRtlColumn(metrics, rtlCase.rightToLeft)
                                    "flex_rtl_wrap_reverse" -> DrawFlexRtlWrapReverse(rtlCase.rightToLeft)
                                    else -> error("unknown RTL fixture ${rtlCase.fixture}")
                                }
                            }
                        }
                    }
                }
            }
        }
        for ((index, rtlCase) in cases.withIndex()) {
            currentIndex.value = index
            rule.waitForIdle()
            val fixture = fixtures.getValue(rtlCase.fixture)
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            for ((tag, expected) in fixture.elements) {
                val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
                val x = bounds.left - root.left
                val y = bounds.top - root.top
                when (rtlCase.kind) {
                    "ltr-row" -> {
                        assertFlexboxClose("ltr_row $tag x", x, expected.x, 1.25f)
                        assertFlexboxClose("ltr_row $tag y", y, expected.y, 1.25f)
                        assertFlexboxClose("ltr_row $tag width", bounds.width, expected.width, 1.25f)
                        assertFlexboxClose("ltr_row $tag height", bounds.height, expected.height, 1.25f)
                    }
                    "mirrored-row" -> {
                        val mirroredX = fixture.width - (expected.x + expected.width)
                        assertFlexboxClose("rtl_row $tag x", x, mirroredX, 1.25f)
                        assertFlexboxClose("rtl_row $tag y", y, expected.y, 1.25f)
                        assertFlexboxClose("rtl_row $tag width", bounds.width, expected.width, 1.25f)
                        assertFlexboxClose("rtl_row $tag height", bounds.height, expected.height, 1.25f)
                    }
                    "mirrored-column" -> {
                        val rightInnerEdge = fixture.width - 16f
                        assertFlexboxClose("rtl_column $tag right edge", x + bounds.width, rightInnerEdge, 2.5f)
                        assertFlexboxClose("rtl_column $tag y", y, expected.y, 2.5f)
                        assertFlexboxClose("rtl_column $tag width", bounds.width, expected.width, 2.5f)
                        assertFlexboxClose("rtl_column $tag height", bounds.height, expected.height, 2.5f)
                    }
                    else -> error("unknown RTL case kind ${rtlCase.kind}")
                }
            }
        }
    }
}
