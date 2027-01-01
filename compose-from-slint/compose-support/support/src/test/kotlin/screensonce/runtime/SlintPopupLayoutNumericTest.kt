// What: draws each popup fixture under Robolectric and compares the popup's on-screen bounds with the bounds
// Slint drew in slint-viewer 1.19.1.
// Why: Slint's own clamped popup places are the numbers a listener sees, so a popup at another place must fail here.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the fixture window and the popup card.
// Why: the drawn nodes need real bounds and visible pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` make each fixture window its measured size.
// Why: Slint measured every fixture in the fixed window recorded beside its numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` hosts the fixture in the app's Material environment.
// Why: the popup support runs inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.Composable` marks the fixture drawing helper.
// Why: the test draws the fixture through Compose, not through a pure helper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` attaches fixture sizes, colors and tags.
// Why: the test reads the popup's bounds by its test tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` gives the fixture window its white fill.
// Why: Slint measured the fixtures over a white window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names each drawn node for the test.
// Why: the test finds the popup wrapper in the semantics tree by this tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives the Compose test rule and reads drawn bounds.
// Why: the assertion compares what the renderer drew, not the placement function's return value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.unit.dp` builds the fixture window sizes.
// Why: at the test's mdpi density one dp equals one Slint logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `java.io.File`, `java.util.Locale` and `kotlin.math.abs` read the Slint measurement file and compare numbers.
// Why: the expected numbers live in the repository and failure lines show both numbers with a dot decimal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// // Number comparison
// ```
import java.io.File
import java.util.Locale
import kotlin.math.abs
// What: `org.json.JSONObject` parses the Slint measurement file.
// Why: the file is written by the measurement tool as JSON.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject
// What: JUnit and Robolectric annotations run the drawn test on the JVM with native graphics.
// Why: the test needs the real Compose renderer and its layout.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PopupSlintElement` holds one popup's measured place and size in logical pixels.
// Why: the Compose popup's on-screen bounds are compared with these four numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type PopupSlintElement = { x: number; y: number; width: number; height: number };
// ```
private data class PopupSlintElement(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `PopupSlintFixture` holds one fixture window's size and its measured popup element.
// Why: each case draws in the same window and checks the popup's bounds against Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// type PopupSlintFixture = { width: number; height: number; popup: PopupSlintElement };
// ```
private data class PopupSlintFixture(
    val width: Float,
    val height: Float,
    val popup: PopupSlintElement,
)

// What: `loadPopupFixtures()` reads the popup measurements written by slint-viewer.
// Why: the expected numbers come from Slint's drawing, never from a copy in the test source.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadPopupFixtures(): Map<string, PopupSlintFixture> { return parse(readFileSync(...)); }
// ```
private fun loadPopupFixtures(): Map<String, PopupSlintFixture> {
    // The repository root Gradle passes as a system property.
    val repositoryRoot = File(
        System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"),
    )
    // The popup measurement file beside the fixtures.
    val file = File(
        repositoryRoot,
        "package/compose-from-slint/compose-support/fixtures/slint_popup_measurements.json",
    )
    // The parsed JSON root keyed by fixture file name.
    val root = JSONObject(file.readText())
    // The fixtures collected in a linked map by fixture stem.
    val fixtures = LinkedHashMap<String, PopupSlintFixture>()
    for (key in root.keys()) {
        // The fixture's JSON object.
        val fixtureJson = root.getJSONObject(key)
        // The measured popup element object.
        val popupJson = fixtureJson.getJSONObject("elements").getJSONObject("popup")
        fixtures[key] = PopupSlintFixture(
            width = fixtureJson.getDouble("width").toFloat(),
            height = fixtureJson.getDouble("height").toFloat(),
            popup = PopupSlintElement(
                x = popupJson.getDouble("x").toFloat(),
                y = popupJson.getDouble("y").toFloat(),
                width = popupJson.getDouble("width").toFloat(),
                height = popupJson.getDouble("height").toFloat(),
            ),
        )
    }
    return fixtures
}

// What: `DrawPopupFixture(name)` draws one popup fixture with its authored x, y, width and height.
// Why: the test exercises the same popup properties the `.slint` fixture writes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPopupFixture(name: string) { SlintPopupWindow(...) { Box(...) } }
// ```
@Composable
private fun DrawPopupFixture(name: String) {
    // The popup state opened before the first frame.
    val state = SlintPopupWindowState(initialOpen = true)
    // The authored geometry matched with the fixture file on disk.
    val authored = when (name) {
        "popup_position.slint" -> listOf(100f, 80f, 180f, 120f)
        "popup_clamp_right_bottom.slint" -> listOf(350f, 250f, 180f, 120f)
        "popup_clamp_left_top.slint" -> listOf(-40f, -30f, 180f, 120f)
        "popup_oversize.slint" -> listOf(150f, 80f, 500f, 400f)
        else -> error("no authored popup geometry for $name")
    }
    SlintPopupWindow(
        state = state,
        x = authored[0],
        y = authored[1],
        windowWidth = 400f,
        windowHeight = 300f,
        width = authored[2],
        height = authored[3],
        modifier = Modifier.testTag("popup"),
    ) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Color(0xFFFFFF00))
                .testTag("card"),
        )
    }
}

// What: `SlintPopupLayoutNumericTest` draws every popup fixture and checks its bounds against Slint's numbers.
// Why: Slint's clamped place is the user-visible place the Compose popup must hold.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintPopupLayoutNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPopupLayoutNumericTest {
    // The Compose rule that draws each fixture and reads its bounds.
    @get:Rule
    val rule = createComposeRule()

    // What: `drawsEachPopupWhereSlintPutIt` compares each popup's drawn bounds with Slint's measured bounds.
    // Why: this is the popup numeric test set, with Slint's own drawing as the source of every number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws each popup where Slint put it', () => { ... });
    // ```
    @Test
    fun drawsEachPopupWhereSlintPutIt() {
        // All measured popup fixtures.
        val fixtures = loadPopupFixtures()
        // The fixture currently drawn by the one Compose rule.
        val current = androidx.compose.runtime.mutableStateOf<String?>(null)
        rule.setContent {
            MaterialTheme {
                current.value?.let { name ->
                    val fixture = fixtures.getValue(name)
                    Box(
                        Modifier
                            .requiredSize(fixture.width.dp, fixture.height.dp)
                            .background(Color.White)
                            .testTag("case-root"),
                    ) {
                        DrawPopupFixture(name)
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (name in fixtures.keys.sorted()) {
            current.value = name
            rule.waitForIdle()
            val fixture = fixtures.getValue(name)
            // The fixture window's on-screen origin.
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                .fetchSemanticsNode().positionOnScreen
            // The popup wrapper's drawn bounds.
            val node = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
            val position = node.positionOnScreen
            val bounds = node.boundsInRoot
            val x = position.x - root.x
            val y = position.y - root.y
            try {
                assertPopupClose("$name popup x", x, fixture.popup.x)
                assertPopupClose("$name popup y", y, fixture.popup.y)
                assertPopupClose("$name popup width", bounds.width, fixture.popup.width)
                assertPopupClose("$name popup height", bounds.height, fixture.popup.height)
            } catch (error: AssertionError) {
                failures.add(error.message ?: "assertion failed")
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }
}

// What: `assertPopupClose` compares one measured number with Slint's measured number.
// Why: a failure names the fixture, field and both numbers within a small pixel tolerance.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertPopupClose(label: string, actual: number, expected: number): void { ... }
// ```
private fun assertPopupClose(
    label: String,
    actual: Float,
    expected: Float,
) {
    val difference = abs(actual - expected)
    if (difference > 1.25f) {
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
