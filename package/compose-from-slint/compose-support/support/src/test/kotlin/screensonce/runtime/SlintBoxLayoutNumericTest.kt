// What: draws every numeric box fixture with the support layouts under Compose and compares each named element's
// place and size with the numbers Slint itself wrote in fixtures/slint_measurements.json.
// Why: Slint owns the expected numbers; a layout that gives a child another place or size must fail this test.
package screensonce.runtime

// What: `android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint and Compose must measure the same font, or text heights would not be comparable.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, used through Compose's FontFamily
// ```
import android.graphics.Typeface
// What: `androidx.compose.foundation.background` fills a test box so a hidden cell can be seen in a picture.
// Why: the screen backgrounds and the hidden cell use the fixture's colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` is Compose's plain container used for the case window.
// Why: each case is drawn in one fixed-size box and its children are measured by the support layouts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.foundation.layout.fillMaxSize` sizes a test child to the fixed cell it is given.
// Why: a test tag must report the cell's bounds, not the child content's preferred size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.fillMaxSize
// What: `androidx.compose.foundation.layout.requiredSize` fixes the case window's width and height in dp.
// Why: Slint's window size is the fixed box the fixture was measured in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.LocalTextStyle` carries the shared font into Compose text.
// Why: the fixture font is Inter Variable on both sides.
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
// What: `androidx.compose.material3.Text` draws a text with the fixture's font, size and wrapping.
// Why: the text fixtures measure and draw real text, not a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from '@compose/material3';
// ```
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.Composable` marks the test screens that draw UI.
// Why: every fixture is replayed through the Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies density, direction and text defaults.
// Why: the test sets 200 percent density and the device reading direction per case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.runtime.getValue` and `setValue` let a `mutableStateOf` switch the drawn case.
// Why: one Compose rule draws all cases in sequence.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` configures a test child or layout.
// Why: tags and fill sizes attach through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the fixture rectangles.
// Why: a drawn rectangle is visible in the rendered frame.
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
// What: `androidx.compose.ui.platform.testTag` names a node for the semantics tree.
// Why: the test finds each named fixture element by its id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics.SemanticsNode`, `SemanticsProperties` and `getOrNull` let the test read a
// node's test tag while walking the semantics tree.
// Why: layout-order changes visual positions but must keep screen-reader order declaration order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsNode, SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `androidx.compose.ui.test.junit4.v2.createComposeRule` starts a Compose test activity.
// Why: the layouts must be drawn by the real Compose renderer, not a fake measure pass.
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
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.text.TextStyle` gives the test text its shared font and line settings.
// Why: Compose text uses the same font metrics as Slint's fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.text.font.FontFamily` wraps the loaded Inter typeface.
// Why: Material text takes a font family rather than an Android Typeface.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily
// What: `androidx.compose.ui.text.style.TextAlign` and `TextOverflow` set physical left alignment and clipping.
// Why: Slint text alignment stays physical when a row mirrors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign, TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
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
// What: `java.io.File` reads the Slint measurement file and the shared font file.
// Why: the expected numbers and font live on disk in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File
// What: `java.util.Locale` formats failure numbers with a dot.
// Why: failure messages should read the same in every locale.
//
// In TS you'd write (pseudocode):
// ```ts
// // Number formatting
// ```
import java.util.Locale
// What: `kotlin.math.abs` compares measured and expected numbers with a tolerance.
// Why: Compose layout pixels are whole numbers while Slint reports fractional ones.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs
// What: `org.json.JSONObject` parses the fixture measurement file.
// Why: the file is JSON written by the Slint measurement tool.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject
// What: `org.junit.Rule`, `Test`, `RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` run the Compose test under Robolectric.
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

// What: `data class SlintElement` holds one named element's place and size from the Slint measurement file.
// Why: the Kotlin test compares each drawn element with exactly these four numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintElement = { x: number; y: number; width: number; height: number };
// ```
private data class SlintElement(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `data class SlintFixture` holds one fixture's window size and measured elements.
// Why: each case draws in the same window and checks its named elements.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintFixture = { width: number; height: number; elements: Record<string, SlintElement> };
// ```
private data class SlintFixture(
    val width: Float,
    val height: Float,
    val elements: Map<String, SlintElement>,
)

// What: `data class RtlCase` names one right-to-left test drawing: its fixture, device answer, Compose direction and
// comparison kind.
// Why: the RTL test draws the same row under several direction combinations.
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

// What: `repositoryRoot()` reads the checkout path passed by Gradle.
// Why: the measurement file and the shared font are reached by checkout-relative path.
//
// In TS you'd write (pseudocode):
// ```ts
// function repositoryRoot(): string { return process.env.COMPOSE_SUPPORT_REPO_ROOT; }
// ```
private fun repositoryRoot(): File =
    File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))

// What: `loadFixtures()` reads every measured element of every fixture from the JSON file.
// Why: the numbers in the test come from Slint's drawing, never from a copy in the test source.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadFixtures(): Map<string, SlintFixture> { return parse(readFileSync(...)); }
// ```
private fun loadFixtures(): Map<String, SlintFixture> {
    // What: `file` is the measurement file written by the Slint viewer tool.
    // Why: every fixture's numbers are read from this one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = path.join(repoRoot, 'package/compose-from-slint/compose-support/fixtures/slint_measurements.json');
    // ```
    val file = File(
        repositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_measurements.json",
    )
    // What: `root` is the parsed JSON object keyed by fixture file name.
    // Why: lookup by fixture stem gives one fixture's measurements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = JSON.parse(readFileSync(file, 'utf8'));
    // ```
    val root = JSONObject(file.readText())
    // What: `fixtures` collects the parsed fixtures by their file stem.
    // Why: the test iterates the sorted keys to draw every case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtures = new Map<string, SlintFixture>();
    // ```
    val fixtures = LinkedHashMap<String, SlintFixture>()
    for (key in root.keys()) {
        val fixtureJson = root.getJSONObject(key)
        val elementsJson = fixtureJson.getJSONObject("elements")
        val elements = LinkedHashMap<String, SlintElement>()
        for (name in elementsJson.keys()) {
            val element = elementsJson.getJSONObject(name)
            elements[name] = SlintElement(
                element.getDouble("x").toFloat(),
                element.getDouble("y").toFloat(),
                element.getDouble("width").toFloat(),
                element.getDouble("height").toFloat(),
            )
        }
        fixtures[key.removeSuffix(".slint")] = SlintFixture(
            fixtureJson.getDouble("width").toFloat(),
            fixtureJson.getDouble("height").toFloat(),
            elements,
        )
    }
    return fixtures
}

// What: `assertClose` compares one measured number with the number Slint reported.
// Why: a failure names the fixture, element, field and both numbers so a reader sees what moved.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number, tolerance: number): void { ... }
// ```
// What: `collectTags(node, out)` walks a semantics tree and appends each node's test tag in traversal order.
// Why: the test reads the order TalkBack receives for the layout-order case.
//
// In TS you'd write (pseudocode):
// ```ts
// function collectTags(node: SemanticsNode, out: string[]) { const tag = node.config.getOrNull(TestTag); if (tag) out.push(tag); node.children.forEach(c => collectTags(c, out)); }
// ```
private fun collectTags(node: SemanticsNode, out: MutableList<String>) {
    val tag = node.config.getOrNull(SemanticsProperties.TestTag)
    if (tag != null) out.add(tag)
    for (child in node.children) {
        collectTags(child, out)
    }
}

// What: `assertClose` compares one measured number with the number Slint reported.
// Why: a failure names the fixture, element, field and both numbers so a reader sees what moved.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number, tolerance: number): void { ... }
// ```
private fun assertClose(label: String, actual: Float, expected: Float, tolerance: Float) {
    val difference = abs(actual - expected)
    if (difference > tolerance) {
        throw AssertionError(
            String.format(
                Locale.ROOT,
                "%s: Slint says %.3f, Compose measured %.3f (difference %.3f)",
                label,
                expected,
                actual,
                difference,
            ),
        )
    }
}

// What: `Fill(tag, color)` draws a filled box that fills the cell it is measured in and carries a test tag.
// Why: the semantics bounds of that box are the child's measured place and size.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Fill(tag: string, color: Color) { Box(Modifier.fillMaxSize().background(color).testTag(tag)) }
// ```
@Composable
private fun Fill(
    tag: String,
    color: Color = Color.Red,
) {
    Box(Modifier.fillMaxSize().background(color).testTag(tag))
}

// What: `TextFill` draws a text inside a cell with its cell size and physical left alignment.
// Why: the text's bounds and line count are what Slint measured for the same characters and width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TextFill(tag, text, fontSize, wrap) {
//   Text(text, Modifier.fillMaxSize().testTag(tag), fontSize = fontSize.sp, softWrap = wrap, ...)
// }
// ```
@Composable
private fun TextFill(
    tag: String,
    text: String,
    fontSize: Float,
    wrap: Boolean,
) {
    Text(
        text = text,
        modifier = Modifier.fillMaxSize().testTag(tag),
        color = Color.Black,
        fontSize = fontSize.sp,
        softWrap = wrap,
        maxLines = if (wrap) Int.MAX_VALUE else 1,
        overflow = TextOverflow.Clip,
        textAlign = TextAlign.Left,
    )
}

// What: `DrawCase` draws one fixture's screen with the support layouts and named elements.
// Why: every fixture case is replayed through the user-visible Compose views, not the pure solver.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawCase(name: string, metrics: SlintTextMetrics) { when (name) { ... } }
// ```
@Composable
private fun DrawCase(
    name: String,
    metrics: SlintTextMetrics,
    recordedWidths: MutableList<Float>,
) {
    when (name) {
        "stretch_and_minimum" -> {
            SlintVerticalLayout {
                Cell(source = SlintRectangle(minHeight = 40f, verticalStretch = 1f)) { Fill("red") }
                Cell(source = SlintRectangle(height = 20f)) { Fill("blue", Color.Blue) }
            }
        }
        "all_zero_stretches" -> {
            SlintHorizontalLayout(alignment = BoxAlignment.Stretch) {
                Cell(source = SlintRectangle(preferredWidth = 10f, height = 20f)) { Fill("one") }
                Cell(source = SlintRectangle(preferredWidth = 10f, height = 20f)) { Fill("two", Color.Green) }
                Cell(source = SlintRectangle(preferredWidth = 10f, height = 20f)) { Fill("three", Color.Blue) }
            }
        }
        "capped_cell_loops" -> {
            SlintHorizontalLayout(spacing = 0f) {
                Cell(source = SlintRectangle(maxWidth = 20f, horizontalStretch = 1f)) { Fill("a") }
                Cell(source = SlintRectangle(maxWidth = 100f, horizontalStretch = 1f)) { Fill("b", Color.Green) }
                Cell(source = SlintRectangle(maxWidth = 100f, horizontalStretch = 1f)) { Fill("c", Color.Blue) }
            }
        }
        "hidden_cell" -> {
            SlintHorizontalLayout(spacing = 10f) {
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("red") }
                Cell(source = SlintRectangle(width = 20f, height = 20f), visible = false) {
                    Fill("ghost", Color.Yellow)
                }
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("blue", Color.Blue) }
            }
        }
        "percent_spacing_row" -> {
            SlintHorizontalLayout(spacing = 10f) {
                Cell(source = SlintRectangle(widthPercent = 100f, height = 20f)) { Fill("first") }
                Cell(source = SlintRectangle(width = 10f, height = 20f)) { Fill("second", Color.Blue) }
            }
        }
        "percent_spacing_column" -> {
            SlintVerticalLayout(paddingLeft = 10f) {
                Cell(source = SlintRectangle(widthPercent = 50f, height = 20f)) { Fill("child") }
            }
        }
        "if_present" -> {
            SlintHorizontalLayout(spacing = 10f) {
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("first") }
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("middle", Color.Yellow) }
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("last", Color.Blue) }
            }
        }
        "if_absent" -> {
            SlintHorizontalLayout(spacing = 10f) {
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("first") }
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("last", Color.Blue) }
            }
        }
        "cross_alignment" -> DrawCrossAlignment()
        "layout_order" -> {
            SlintHorizontalLayout(spacing = 0f) {
                Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 2) { Fill("one") }
                Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 0) { Fill("two", Color.Green) }
                Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 1) { Fill("three", Color.Blue) }
            }
        }
        "empty_box" -> {
            // What: `empty` is the empty column with its vertical padding, reported to the outer column as a cell.
            // Why: the outer column places the green box after the empty column's preferred height.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const empty = SlintBox(horizontal = false, paddingTop = 4, paddingBottom = 6, cells = () => []);
            // ```
            val empty = SlintBox(
                horizontal = false,
                paddingTop = 4f,
                paddingBottom = 6f,
                cells = { emptyList() },
            )
            SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
                Cell(source = empty, widthPercent = 100f) {
                    SlintVerticalLayout(
                        paddingTop = 4f,
                        paddingBottom = 6f,
                        modifier = Modifier.testTag("empty"),
                    ) {}
                }
                Cell(source = SlintRectangle(height = 20f)) { Fill("green", Color.Green) }
            }
        }
        "overflow" -> {
            SlintHorizontalLayout(spacing = 0f) {
                Cell(source = SlintRectangle(minWidth = 80f, horizontalStretch = 1f)) { Fill("a") }
                Cell(source = SlintRectangle(minWidth = 80f, horizontalStretch = 1f)) { Fill("b", Color.Blue) }
            }
        }
        "minimum_above_preferred" -> {
            SlintVerticalLayout(alignment = BoxAlignment.Start) {
                Cell(source = SlintRectangle(widthPercent = 100f, preferredHeight = 10f, minHeight = 40f)) {
                    Fill("cell")
                }
            }
        }
        "text_wrap_wide" -> DrawWrappedText(metrics, 16f, "Harbour lights across the bay")
        "text_wrap_narrow" -> DrawWrappedText(metrics, 16f, "Harbour lights across the bay")
        "text_200_percent" -> DrawWrappedText(metrics, 20f, "Larger text needs more room")
        "alignment_main" -> DrawAlignmentMain()
        "nested_card" -> DrawNestedCard(metrics, recordedWidths)
        "rtl_row" -> DrawRtlRow(rightToLeft = false)
        "rtl_column" -> DrawRtlColumn(metrics, rightToLeft = false)
        else -> error("no Compose screen for fixture $name")
    }
}

// What: `DrawCrossAlignment` draws three rows in a start-aligned column, each with one 30px cell.
// Why: the default row stretches it to 100, the center row puts it at 35, and the end row at 70.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawCrossAlignment() { SlintVerticalLayout(alignment = Start) { row1; row2; row3 } }
// ```
@Composable
private fun DrawCrossAlignment() {
    // What: `stretchRow` is the info source of the first row: one cell with width 30 and preferred height 30.
    // Why: the outer column needs the row's layout info while the row itself draws the cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stretchRow = SlintBox(horizontal = true, cells = () => [new SlintBoxCell(rect30by30())]);
    // ```
    val stretchRow = SlintBox(
        horizontal = true,
        cells = { listOf(SlintBoxCell(source = SlintRectangle(width = 30f, preferredHeight = 30f))) },
    )
    // What: `centerRow` is the same row with its cross-axis alignment centered.
    // Why: the second row's cell must sit 35 below the row's top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const centerRow = SlintBox(horizontal = true, cells = () => [new SlintBoxCell(rect30by30())]);
    // ```
    val centerRow = SlintBox(
        horizontal = true,
        cells = { listOf(SlintBoxCell(source = SlintRectangle(width = 30f, preferredHeight = 30f))) },
    )
    // What: `endRow` is the third row whose cell aligns its own cross axis to the end.
    // Why: the third row's cell must sit 70 below the row's top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endRow = SlintBox(horizontal = true, cells = () => [new SlintBoxCell(rect30by30())]);
    // ```
    val endRow = SlintBox(
        horizontal = true,
        cells = { listOf(SlintBoxCell(source = SlintRectangle(width = 30f, preferredHeight = 30f))) },
    )
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = stretchRow, widthPercent = 100f, height = 100f) {
            SlintHorizontalLayout(modifier = Modifier.testTag("row1")) {
                Cell(source = SlintRectangle(width = 30f, preferredHeight = 30f)) { Fill("stretchCell") }
            }
        }
        Cell(source = centerRow, widthPercent = 100f, height = 100f) {
            SlintHorizontalLayout(
                crossAxisAlignment = CrossAxisAlignment.Center,
                modifier = Modifier.testTag("row2"),
            ) {
                Cell(source = SlintRectangle(width = 30f, preferredHeight = 30f)) { Fill("centerCell", Color.Green) }
            }
        }
        Cell(source = endRow, widthPercent = 100f, height = 100f) {
            SlintHorizontalLayout(modifier = Modifier.testTag("row3")) {
                Cell(
                    source = SlintRectangle(width = 30f, preferredHeight = 30f),
                    crossAxisAlignment = CrossAxisAlignment.End,
                ) {
                    Fill("endCell", Color.Blue)
                }
            }
        }
    }
}

// What: `AlignmentRow` draws one row of two 20px cells under one main-axis alignment.
// Why: all six alignment values are checked against Slint's measured positions.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintBoxScope.AlignmentRow(rowTag, alignment, aTag, bTag) { ... }
// ```
@Composable
private fun SlintBoxScope.AlignmentRow(
    rowTag: String,
    alignment: BoxAlignment,
    aTag: String,
    bTag: String,
) {
    // What: `row` is the row's layout info source for the outer column's height budget.
    // Why: the row is 40 high and full width, as the fixture writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = SlintBox(horizontal = true, spacing = 10, alignment = alignment, cells = () => [cell20(), cell20()]);
    // ```
    val row = SlintBox(
        horizontal = true,
        spacing = 10f,
        alignment = alignment,
        cells = {
            listOf(
                SlintBoxCell(source = SlintRectangle(width = 20f, height = 20f)),
                SlintBoxCell(source = SlintRectangle(width = 20f, height = 20f)),
            )
        },
    )
    Cell(source = row, widthPercent = 100f, height = 40f) {
        SlintHorizontalLayout(
            spacing = 10f,
            alignment = alignment,
            modifier = Modifier.testTag(rowTag),
        ) {
            Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill(aTag) }
            Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill(bTag, Color.Green) }
        }
    }
}

// What: `DrawAlignmentMain` draws the six rows of alignment_main in one start-aligned column.
// Why: each row's row box and both cells carry the fixture ids.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawAlignmentMain() { SlintVerticalLayout { AlignmentRow(...); ... } }
// ```
@Composable
private fun DrawAlignmentMain() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        AlignmentRow("rowStart", BoxAlignment.Start, "startA", "startB")
        AlignmentRow("rowCenter", BoxAlignment.Center, "centerA", "centerB")
        AlignmentRow("rowEnd", BoxAlignment.End, "endA", "endB")
        AlignmentRow("rowBetween", BoxAlignment.SpaceBetween, "betweenA", "betweenB")
        AlignmentRow("rowAround", BoxAlignment.SpaceAround, "aroundA", "aroundB")
        AlignmentRow("rowEvenly", BoxAlignment.SpaceEvenly, "evenlyA", "evenlyB")
    }
}

// What: `DrawWrappedText` draws a column with a wrapping text and a 20px box below it.
// Why: the text height at the column's assigned width moves the box below it.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawWrappedText(metrics, fontSize, text) { SlintVerticalLayout { label; below } }
// ```
@Composable
private fun DrawWrappedText(
    metrics: SlintTextMetrics,
    fontSize: Float,
    text: String,
) {
    SlintVerticalLayout(
        alignment = BoxAlignment.Start,
        spacing = 0f,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
    ) {
        Cell(source = SlintText(metrics, text, fontSize, wrap = true)) {
            TextFill("label", text, fontSize, wrap = true)
        }
        Cell(source = SlintRectangle(height = 20f)) { Fill("below", Color.Blue) }
    }
}

// What: `DrawNestedCard` draws the outer column, the row and the wrapped title card, recording the width asked of
// the card's vertical info.
// Why: the row must ask the card for its height at 260, not at the row's 328 width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawNestedCard(metrics, recordedWidths) { ... }
// ```
@Composable
private fun DrawNestedCard(
    metrics: SlintTextMetrics,
    recordedWidths: MutableList<Float>,
) {
    // The title that wraps at the card's content width.
    val titleText = "Harbour lights across the bay"
    // The short line below the title.
    val secondText = "and the boats"
    // What: `card` is the card's vertical layout info: 16 padding, 4 spacing, the wrapped title and second line.
    // Why: the row asks the card for its preferred height through this source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const card = SlintBox(horizontal = false, padding = 16, spacing = 4, cells = () => [titleCell, secondCell]);
    // ```
    val card = SlintBox(
        horizontal = false,
        paddingLeft = 16f,
        paddingRight = 16f,
        paddingTop = 16f,
        paddingBottom = 16f,
        spacing = 4f,
        cells = {
            listOf(
                SlintBoxCell(source = SlintText(metrics, titleText, 28f, wrap = true)),
                SlintBoxCell(source = SlintText(metrics, secondText, 14f, wrap = false)),
            )
        },
    )
    // What: `cardInfo` forwards the card's info and records every width asked of its vertical info.
    // Why: the test proves the row asked 260 and never 328.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cardInfo = { infoH: h => card.infoH(h), infoV: w => { recordedWidths.push(w); return card.infoV(w); } };
    // ```
    val cardInfo = object : SlintLayoutInfoSource {
        override fun infoH(ownHeight: Float): LayoutInfo = card.infoH(ownHeight)
        override fun infoV(assignedWidth: Float): LayoutInfo {
            recordedWidths.add(assignedWidth)
            return card.infoV(assignedWidth)
        }
    }
    // What: `row` is the row's info source: the 60px red cell and the stretchy card between min 100 and max 260.
    // Why: the outer column asks this row for its vertical height at the window's content width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = SlintBox(horizontal = true, spacing = 8, cells = () => [redCell, cardCell]);
    // ```
    val row = SlintBox(
        horizontal = true,
        spacing = 8f,
        cells = {
            listOf(
                SlintBoxCell(source = SlintRectangle(width = 60f, height = 20f)),
                SlintBoxCell(source = cardInfo, minWidth = 100f, maxWidth = 260f, horizontalStretch = 1f),
            )
        },
    )
    SlintVerticalLayout(
        paddingLeft = 16f,
        paddingRight = 16f,
        paddingTop = 16f,
        paddingBottom = 16f,
        spacing = 12f,
    ) {
        Cell(source = row, widthPercent = 100f) {
            SlintHorizontalLayout(spacing = 8f, modifier = Modifier.testTag("row")) {
                Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill("red") }
                Cell(source = cardInfo, minWidth = 100f, maxWidth = 260f, horizontalStretch = 1f) {
                    SlintVerticalLayout(
                        paddingLeft = 16f,
                        paddingRight = 16f,
                        paddingTop = 16f,
                        paddingBottom = 16f,
                        spacing = 4f,
                        modifier = Modifier.testTag("card"),
                    ) {
                        Cell(source = SlintText(metrics, titleText, 28f, wrap = true)) {
                            TextFill("title", titleText, 28f, wrap = true)
                        }
                        Cell(source = SlintText(metrics, secondText, 14f, wrap = false)) {
                            TextFill("second", secondText, 14f, wrap = false)
                        }
                    }
                }
            }
        }
        Cell(source = SlintRectangle(width = 100f, height = 20f)) { Fill("green", Color.Green) }
    }
}

// What: `DrawRtlRow` draws the padded row in the direction the device answers.
// Why: the same row is drawn LTR and RTL, and on RTL its padded box mirrors as one unit.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlRow(rightToLeft: Boolean) { SlintHorizontalLayout(..., rightToLeft = rightToLeft) { ... } }
// ```
@Composable
private fun DrawRtlRow(rightToLeft: Boolean) {
    SlintHorizontalLayout(
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintRectangle(width = 30f)) { Fill("first") }
        Cell(source = SlintRectangle(width = 50f)) { Fill("second", Color.Green) }
    }
}

// What: `DrawRtlColumn` draws the padded column with a left-aligned label and a 30px swatch.
// Why: on RTL the column's main axis stays vertical and its cross-axis start moves to the right inner edge.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlColumn(metrics, rightToLeft) { SlintVerticalLayout(..., rightToLeft = rightToLeft) { ... } }
// ```
@Composable
private fun DrawRtlColumn(
    metrics: SlintTextMetrics,
    rightToLeft: Boolean,
) {
    SlintVerticalLayout(
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintText(metrics, "Left", 16f, wrap = false)) {
            TextFill("label", "Left", 16f, wrap = false)
        }
        Cell(source = SlintRectangle(width = 30f, height = 20f)) { Fill("swatch", Color.Blue) }
    }
}

// What: `SlintBoxLayoutNumericTest` draws every fixture case and the right-to-left variants.
// Why: the tests show what a listener sees and read only Slint's measured numbers as expected values.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintBoxLayoutNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintBoxLayoutNumericTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: the test reads real rendered bounds and the semantics tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `recordedWidths` collects every width asked of the nested card's vertical info.
    // Why: the nested card test proves the row asked 260 and not 328.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedWidths: number[] = [];
    // ```
    private val recordedWidths: MutableList<Float> = ArrayList()

    // What: `sharedFontFamily()` loads the Inter variable font shared with the desktop app.
    // Why: Slint laid the text fixtures out with this file, so Compose must use the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function sharedFontFamily(): FontFamily { return FontFamily(Typeface.createFromFile(interPath)); }
    // ```
    private fun sharedFontFamily(): FontFamily = FontFamily(
        Typeface.createFromFile(
            File(repositoryRoot(), "package/music-player/desktop-app/ui/fonts/InterVariable.ttf"),
        ),
    )

    // What: `drawsEveryNumericCaseWithSlintsBounds` draws all fixture cases and checks every measured element.
    // Why: this is the page's numeric test set, with Slint's own drawing as the source of each number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws every case', () => { for (const fixture of fixtures) { ... } });
    // ```
    @Test
    fun drawsEveryNumericCaseWithSlintsBounds() {
        // All Slint measurements, keyed by fixture name.
        val fixtures = loadFixtures()
        // The shared Inter font family.
        val fontFamily = sharedFontFamily()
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
                        val fontScale = if (name == "text_200_percent") 2f else 1f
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
                                DrawCase(name, metrics, recordedWidths)
                            }
                        }
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (name in fixtures.keys.sorted()) {
            recordedWidths.clear()
            current.value = name
            rule.waitForIdle()
            val fixture = fixtures.getValue(name)
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            // Text cases use a slightly wider tolerance for the one pixel of line-height rounding.
            val tolerance = if (name.startsWith("text_") || name == "nested_card") 2.5f else 1.25f
            for ((tag, expected) in fixture.elements) {
                val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
                try {
                    assertClose("$name $tag x", bounds.left - root.left, expected.x, tolerance)
                    assertClose("$name $tag y", bounds.top - root.top, expected.y, tolerance)
                    assertClose("$name $tag width", bounds.width, expected.width, tolerance)
                    assertClose("$name $tag height", bounds.height, expected.height, tolerance)
                } catch (error: AssertionError) {
                    failures.add(error.message ?: "assertion failed")
                }
            }
            when (name) {
                "hidden_cell" -> rule.onNodeWithTag("ghost", useUnmergedTree = true).assertDoesNotExist()
                "if_absent" -> rule.onNodeWithTag("middle", useUnmergedTree = true).assertDoesNotExist()
                "layout_order" -> {
                    val tags = ArrayList<String>()
                    collectTags(rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode(), tags)
                    val cellOrder = tags.filter { it == "one" || it == "two" || it == "three" }
                    if (cellOrder != listOf("one", "two", "three")) {
                        throw AssertionError("layout_order: screen-reader order was $cellOrder")
                    }
                }
                "nested_card" -> {
                    if (recordedWidths.isEmpty()) {
                        throw AssertionError("nested_card: no width was asked of card.infoV")
                    }
                    for (width in recordedWidths) {
                        assertClose("nested_card asked card.infoV width", width, 260f, 0.01f)
                    }
                    if (recordedWidths.any { abs(it - 328f) < 0.01f }) {
                        throw AssertionError("nested_card: card.infoV was asked the row width 328, not its solved 260")
                    }
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }

    // What: `rightToLeftDeviceMirrorsRowsAndColumnsFromTheDeviceAnswer` draws the RTL fixtures in both directions.
    // Why: Slint draws LTR; on an RTL device the row mirrors once from the device answer, while a column keeps its
    // vertical main axis and moves only its cross-axis start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right to left devices mirror rows once', () => { ... });
    // ```
    @Test
    fun rightToLeftDeviceMirrorsRowsAndColumnsFromTheDeviceAnswer() {
        // The cases of the RTL test.
        val cases = listOf(
            RtlCase("rtl_row", true, LayoutDirection.Rtl, "mirrored-row"),
            RtlCase("rtl_row", true, LayoutDirection.Ltr, "mirrored-row"),
            RtlCase("rtl_row", false, LayoutDirection.Rtl, "ltr-row"),
            RtlCase("rtl_column", true, LayoutDirection.Rtl, "mirrored-column"),
        )
        // All Slint measurements.
        val fixtures = loadFixtures()
        // The shared font family.
        val fontFamily = sharedFontFamily()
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
                                if (rtlCase.fixture == "rtl_row") {
                                    DrawRtlRow(rtlCase.rightToLeft)
                                } else {
                                    DrawRtlColumn(metrics, rtlCase.rightToLeft)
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
                        assertClose("ltr_row $tag x", x, expected.x, 1.25f)
                        assertClose("ltr_row $tag y", y, expected.y, 1.25f)
                        assertClose("ltr_row $tag width", bounds.width, expected.width, 1.25f)
                        assertClose("ltr_row $tag height", bounds.height, expected.height, 1.25f)
                    }
                    "mirrored-row" -> {
                        val mirroredX = fixture.width - (expected.x + expected.width)
                        assertClose("rtl_row $tag x", x, mirroredX, 1.25f)
                        assertClose("rtl_row $tag y", y, expected.y, 1.25f)
                        assertClose("rtl_row $tag width", bounds.width, expected.width, 1.25f)
                        assertClose("rtl_row $tag height", bounds.height, expected.height, 1.25f)
                    }
                    "mirrored-column" -> {
                        val rightInnerEdge = fixture.width - 16f
                        assertClose("rtl_column $tag right edge", x + bounds.width, rightInnerEdge, 1.25f)
                        assertClose("rtl_column $tag y", y, expected.y, 1.25f)
                        assertClose("rtl_column $tag width", bounds.width, expected.width, 2.5f)
                        assertClose("rtl_column $tag height", bounds.height, expected.height, 2.5f)
                    }
                    else -> error("unknown RTL case kind ${rtlCase.kind}")
                }
            }
        }
    }
}
