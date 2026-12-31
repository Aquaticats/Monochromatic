// What: shared reading, bounds and drawing helpers for the flexbox numeric tests.
// Why: the core and player flexbox tests read the same Slint measurement file and compare the same four bounds.
package screensonce.runtime

// What: `android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint and Compose must measure the same font, or wrapped text heights would not be comparable.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, used through Compose's FontFamily
// ```
import android.graphics.Typeface
// What: `androidx.compose.foundation.background` fills a test box so a cell is visible.
// Why: every named element is drawn in the fixture's colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` is Compose's plain container used for a named drawn box.
// Why: a test tag on the box reports the child's measured place and size.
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
// What: `androidx.compose.material3.Text` draws a text with the fixture's font, size and wrapping.
// Why: the text fixtures measure and draw real text, not a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from '@compose/material3';
// ```
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.Composable` marks the test drawing helpers.
// Why: each helper is called from the Compose test content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` attaches fill sizes and test tags.
// Why: the helpers configure drawn nodes through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills fixture rectangles.
// Why: a drawn rectangle is visible in the rendered frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names a node for the semantics tree.
// Why: the tests find each named fixture element by its id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics.SemanticsNode`, `SemanticsProperties` and `getOrNull` read a node's test tag.
// Why: layout-order changes visual positions but must keep screen-reader order declaration order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsNode, SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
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
// What: `androidx.compose.ui.unit.sp` sets the test text size in scaled pixels.
// Why: Slint font sizes are logical pixels at 100 percent and scale with the system text size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from '@compose/ui/unit';
// ```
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

// What: `internal data class FlexboxSlintElement` holds one named element's place and size from Slint.
// Why: the Kotlin tests compare each drawn element with exactly these four numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlexboxSlintElement = { x: number; y: number; width: number; height: number };
// ```
internal data class FlexboxSlintElement(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `internal data class FlexboxSlintFixture` holds one fixture's window size and measured elements.
// Why: each case draws in the same window and checks its named elements.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlexboxSlintFixture = { width: number; height: number; elements: Record<string, FlexboxSlintElement> };
// ```
internal data class FlexboxSlintFixture(
    val width: Float,
    val height: Float,
    val elements: Map<String, FlexboxSlintElement>,
)

// What: `flexboxRepositoryRoot()` reads the checkout path passed by Gradle.
// Why: the measurement file and shared font are reached by checkout-relative path.
//
// In TS you'd write (pseudocode):
// ```ts
// function flexboxRepositoryRoot(): string { return process.env.COMPOSE_SUPPORT_REPO_ROOT; }
// ```
internal fun flexboxRepositoryRoot(): File =
    File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))

// What: `loadFlexboxFixtures()` reads every measured element of every flexbox fixture from its JSON file.
// Why: the numbers in the tests come from Slint's drawing, never from a copy in the test source.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadFlexboxFixtures(): Map<string, FlexboxSlintFixture> { return parse(readFileSync(...)); }
// ```
internal fun loadFlexboxFixtures(): Map<String, FlexboxSlintFixture> {
    // The flexbox measurement file written by the Slint viewer tool.
    val file = File(
        flexboxRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_flexbox_measurements.json",
    )
    // The parsed JSON object keyed by fixture file name.
    val root = JSONObject(file.readText())
    // The parsed fixtures collected by their file stem.
    val fixtures = LinkedHashMap<String, FlexboxSlintFixture>()
    for (key in root.keys()) {
        val fixtureJson = root.getJSONObject(key)
        val elementsJson = fixtureJson.getJSONObject("elements")
        val elements = LinkedHashMap<String, FlexboxSlintElement>()
        for (name in elementsJson.keys()) {
            val element = elementsJson.getJSONObject(name)
            elements[name] = FlexboxSlintElement(
                element.getDouble("x").toFloat(),
                element.getDouble("y").toFloat(),
                element.getDouble("width").toFloat(),
                element.getDouble("height").toFloat(),
            )
        }
        fixtures[key.removeSuffix(".slint")] = FlexboxSlintFixture(
            fixtureJson.getDouble("width").toFloat(),
            fixtureJson.getDouble("height").toFloat(),
            elements,
        )
    }
    return fixtures
}

// What: `collectFlexboxTags(node, out)` walks a semantics tree and appends each node's test tag in traversal order.
// Why: the test reads the order TalkBack receives for the layout-order case.
//
// In TS you'd write (pseudocode):
// ```ts
// function collectTags(node: SemanticsNode, out: string[]) { const tag = node.config.getOrNull(TestTag); if (tag) out.push(tag); node.children.forEach(c => collectTags(c, out)); }
// ```
internal fun collectFlexboxTags(
    node: SemanticsNode,
    out: MutableList<String>,
) {
    val tag = node.config.getOrNull(SemanticsProperties.TestTag)
    if (tag != null) out.add(tag)
    for (child in node.children) {
        collectFlexboxTags(child, out)
    }
}

// What: `assertFlexboxClose` compares one measured number with the number Slint reported.
// Why: a failure names the fixture, element, field and both numbers so a reader sees what moved.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number, tolerance: number): void { ... }
// ```
internal fun assertFlexboxClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float,
) {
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

// What: `flexboxSharedFontFamily()` loads the Inter variable font shared with the desktop app.
// Why: Slint laid the text fixtures out with this file, so Compose must use the same one.
//
// In TS you'd write (pseudocode):
// ```ts
// function sharedFontFamily(): FontFamily { return FontFamily(Typeface.createFromFile(interPath)); }
// ```
internal fun flexboxSharedFontFamily(): FontFamily = FontFamily(
    Typeface.createFromFile(
        File(flexboxRepositoryRoot(), "package/music-player/desktop-app/ui/fonts/InterVariable.ttf"),
    ),
)

// What: `FlexFill(tag, color)` draws a filled box that fills the cell it is measured in and carries a test tag.
// Why: the semantics bounds of that box are the child's measured place and size.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FlexFill(tag: string, color: Color) { Box(Modifier.fillMaxSize().background(color).testTag(tag)) }
// ```
@Composable
internal fun FlexFill(
    tag: String,
    color: Color = Color.Red,
) {
    Box(Modifier.fillMaxSize().background(color).testTag(tag))
}

// What: `FlexTextFill` draws a text inside a cell with its cell size and physical left alignment.
// Why: the text's bounds and line count are what Slint measured for the same characters and width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FlexTextFill(tag, text, fontSize, wrap) {
//   Text(text, Modifier.fillMaxSize().testTag(tag), fontSize = fontSize.sp, softWrap = wrap, ...)
// }
// ```
@Composable
internal fun FlexTextFill(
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
