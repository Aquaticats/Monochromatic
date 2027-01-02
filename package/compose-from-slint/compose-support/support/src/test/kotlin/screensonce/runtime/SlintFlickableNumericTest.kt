// What: Robolectric tests that draw the Flickable and ScrollView fixtures and check their content offsets,
// fling, wheel, page keys, focus reveal, screen-reader actions, bars, clipping and text-growth place against Slint.
// Why: the design's scroll rules are numeric and behavioral contracts a listener meets on a real Compose renderer.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills test windows and content boxes.
// Why: the fixtures were measured on a white window and colored named children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.focusable` makes a test child a focus target.
// Why: a focused element must scroll into view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `Box`, `Row`, `absoluteOffset`, `fillMaxSize`, `height`, `offset`, `requiredSize`, `size` and `width` lay out test nodes.
// Why: each fixture window and content child is drawn at exact logical sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Row, absoluteOffset, fillMaxSize, height, offset, requiredSize, size, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
// What: `MaterialTheme` provides the app's color roles and text defaults.
// Why: the bars use Material colors and text measures with Material defaults.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider`, `Composable`, `mutableStateOf`, `remember` and `getValue` manage test state.
// Why: one rule draws every fixture and changes content height to test place keeping.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, mutableStateOf, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `Modifier` attaches sizes, fills, offsets and test tags.
// Why: every compared element is found by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
// What: `FocusRequester`, `focusRequester` and `LocalLayoutDirection` place focus and reading direction.
// Why: focus reveal and right-to-left tests drive those device states.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester, focusRequester, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
// What: `Color`, `asAndroidBitmap` inspect drawn pixels.
// Why: the clipping and bar tests read captured pixels from the rendered frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color, asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `Key` names the Page Down, Page Up, Home and End keys.
// Why: the keyboard scroll test presses those keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `LocalDensity`, `LocalLayoutDirection`, `LayoutDirection` set density and reading direction.
// Why: the RTL test draws a Flickable under a right-to-left device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection, LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
// What: `ScrollAxisRange`, `SemanticsProperties`, `getOrNull`, `role`, `SemanticsNode` and `semantics` inspect TalkBack data.
// Why: the screen-reader test reads the scroll range and invokes the scroll action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ScrollAxisRange, SemanticsActions, SemanticsNode, SemanticsProperties, getOrNull, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.ScrollAxisRange
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.semantics.semantics
// What: `Density`, `LayoutDirection` and `dp` set test display units.
// Why: Slint logical pixels equal mdpi dp in these tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.test` drives touch, mouse, keys, semantics actions, capture and assertions.
// Why: every behavior test acts through the same inputs a person gives the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, performKeyInput, performMouseInput, performSemanticsAction, performTouchInput, scroll, swipeUp, pressKey } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.animateMoveTo
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.swipeUp
// What: `StateRestorationTester` drops and recreates the composition to test saved scroll place.
// Why: a turned screen or process restore recreates the Composable tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { StateRestorationTester } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.StateRestorationTester
// What: `java.io.File` and `org.json.JSONObject` read the Slint measurement file.
// Why: the expected numbers come from drawing the fixtures with slint-viewer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs'; JSON.parse
// ```
import java.io.File
import java.util.Locale
import kotlin.math.abs
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `FlickableSlintFixture` is one fixture window size and its named Slint element rectangles.
// Why: each named element's place and size is compared against the Slint drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlickableSlintFixture = { width: number; height: number; elements: Record<string, Rect> };
// ```
private data class FlickableSlintFixture(
    val width: Float,
    val height: Float,
    val elements: Map<String, FlickableSlintElement>,
)

// What: `FlickableSlintElement` is one element's place and size Slint drew.
// Why: the Compose bounds must match these four numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlickableSlintElement = { x: number; y: number; width: number; height: number };
// ```
private data class FlickableSlintElement(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `flickableRepositoryRoot()` reads the checkout path from Gradle.
// Why: the measurement JSON lives in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function repositoryRoot(): string { return process.env.COMPOSE_SUPPORT_REPO_ROOT; }
// ```
private fun flickableRepositoryRoot(): File =
    File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))

// What: `loadFlickableFixtures()` parses the Slint Flickable measurements JSON.
// Why: the test compares every named element against Slint's real drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadFixtures(): Map<string, Fixture> { return parse(readFileSync(...)); }
// ```
private fun loadFlickableFixtures(): Map<String, FlickableSlintFixture> {
    // The measurement file written by the Slint viewer tool.
    val file = File(
        flickableRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_flickable_measurements.json",
    )
    // Parse the JSON object keyed by fixture file name.
    val root = JSONObject(file.readText())
    // The collected fixtures keyed by file stem.
    val fixtures = LinkedHashMap<String, FlickableSlintFixture>()
    for (key in root.keys()) {
        val fixtureJson = root.getJSONObject(key)
        val elementsJson = fixtureJson.getJSONObject("elements")
        val elements = LinkedHashMap<String, FlickableSlintElement>()
        for (name in elementsJson.keys()) {
            val element = elementsJson.getJSONObject(name)
            elements[name] = FlickableSlintElement(
                element.getDouble("x").toFloat(),
                element.getDouble("y").toFloat(),
                element.getDouble("width").toFloat(),
                element.getDouble("height").toFloat(),
            )
        }
        fixtures[key.removeSuffix(".slint")] = FlickableSlintFixture(
            fixtureJson.getDouble("width").toFloat(),
            fixtureJson.getDouble("height").toFloat(),
            elements,
        )
    }
    return fixtures
}

// What: `assertFlickableClose` compares one measured number with Slint's number.
// Why: a failure names the fixture, element, field and both numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number, tolerance: number): void { ... }
// ```
private fun assertFlickableClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float = 1.25f,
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

// What: `flickableChild` draws one named colored rectangle inside the content at Slint's written place.
// Why: fixtures and behavior cases place named children the same way Slint writes them.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Child(tag, x, y, width, height, color) { Box(Modifier.offset(x.dp, y.dp).size(width.dp, height.dp).background(color).testTag(tag)) }
// ```
@Composable
private fun FlickableChild(
    tag: String,
    x: Float,
    y: Float,
    width: Float,
    height: Float,
    color: Color = Color.Red,
) {
    Box(
        Modifier
            // Slint's x is physical left to right even in a right-to-left reading direction.
            .absoluteOffset(x.dp, y.dp)
            .size(width.dp, height.dp)
            .background(color)
            .testTag(tag),
    )
}

// What: `SlintFlickableNumericTest` draws the fixtures and drives the scroll behaviors under Robolectric.
// Why: the Flickable support must give the same numbers and behavior a listener meets on the device.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintFlickableNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintFlickableNumericTest {
    // What: `rule` starts the Compose test activity.
    // Why: bounds, semantics, gestures and pixels come from the real renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `drawsEveryFlickableFixtureWithSlintsBounds` compares each fixture's named elements with Slint.
    // Why: the expected content offset, content size and ScrollView geometry come from slint-viewer's drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws every flickable fixture', () => { ... });
    // ```
    @Test
    fun drawsEveryFlickableFixtureWithSlintsBounds() {
        // All Slint Flickable measurements.
        val fixtures = loadFlickableFixtures()
        // The fixture currently drawn.
        val current = mutableStateOf<String?>(null)
        rule.setContent {
            MaterialTheme {
                val name = current.value
                if (name != null) {
                    val fixture = fixtures.getValue(name)
                    Box(
                        Modifier
                            .requiredSize(fixture.width.dp, fixture.height.dp)
                            .background(Color.White)
                            .testTag("case-root"),
                    ) {
                        DrawFlickableFixture(name)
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
            for ((tag, expected) in fixture.elements) {
                val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
                try {
                    val tolerance = if (name == "flickable_auto_content") 2f else 1.25f
                    assertFlickableClose("$name $tag x", bounds.left - root.left, expected.x, tolerance)
                    assertFlickableClose("$name $tag y", bounds.top - root.top, expected.y, tolerance)
                    assertFlickableClose("$name $tag width", bounds.width, expected.width, tolerance)
                    assertFlickableClose("$name $tag height", bounds.height, expected.height, tolerance)
                } catch (error: AssertionError) {
                    failures.add(error.message ?: "assertion failed")
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }

    // What: `writesMoveTheContentAndClampToTheRange` writes content-x and content-y and checks clamping.
    // Why: scrollbars, page functions and keyboard handlers write offsets which must move content and stay in range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('writes move and clamp', () => { ... });
    // ```
    @Test
    fun writesMoveTheContentAndClampToTheRange() {
        // The state driven through its live content offset properties.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                state = remember { FlickableElementState() }
                state.contentWidth.bind { 400f }
                state.contentHeight.bind { 400f }
                state.attach(rememberSlintFlickableState())
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("first", 120f, 120f, 50f, 30f)
                            FlickableChild("side", 120f, 0f, 50f, 30f, Color.Blue)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { state.contentY.set(-70f) }
        rule.waitForIdle()
        assertFlickableClose("programmatic contentY", state.contentY.value, -70f, 1f)
        val root = rule.onNodeWithTag("root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val first = rule.onNodeWithTag("first", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("written contentY child y", first.top - root.top, 50f)
        // A write past the bottom clamps to viewport - content.
        rule.runOnIdle { state.contentY.set(-1000f) }
        rule.waitForIdle()
        assertFlickableClose("clamped bottom contentY", state.contentY.value, -300f, 1f)
        // A positive write clamps to zero.
        rule.runOnIdle { state.contentY.set(40f) }
        rule.waitForIdle()
        assertFlickableClose("clamped top contentY", state.contentY.value, 0f, 1f)
        // Horizontal writes move and clamp on the x axis too.
        rule.runOnIdle { state.contentX.set(-80f) }
        rule.waitForIdle()
        assertFlickableClose("written contentX", state.contentX.value, -80f, 1f)
        val side = rule.onNodeWithTag("side", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("contentX child x", side.left - root.left, 40f)
        rule.runOnIdle { state.contentX.set(-9999f) }
        rule.waitForIdle()
        assertFlickableClose("clamped right contentX", state.contentX.value, -200f, 1f)
    }

    // What: `aFingerSwipeFlingsAsAndroidFlingAndFiresFlicked` swipes the content and checks movement, fling and callback.
    // Why: Slint's Flickable flings after a finger drag and fires flicked only for user actions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('finger swipe flings and fires flicked', () => { ... });
    // ```
    @Test
    fun aFingerSwipeFlingsAsAndroidFlingAndFiresFlicked() {
        // Clicks the flicked callback counted.
        var flickedCount = 0
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 1000f }
                remembered.flicked.f = { flickedCount += 1 }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("flick", useUnmergedTree = true).performTouchInput {
            swipeUp(startY = bottom - 10f, endY = top + 10f, durationMillis = 100L)
        }
        rule.waitForIdle()
        if (state.contentY.value >= -30f) {
            throw AssertionError("the finger swipe did not scroll: contentY=${state.contentY.value}")
        }
        if (flickedCount == 0) {
            throw AssertionError("a user swipe should fire flicked")
        }
        // The fling keeps moving past the finger's 80 px drag.
        if (state.contentY.value > -80f) {
            throw AssertionError("a fast swipe should fling past the drag: contentY=${state.contentY.value}")
        }
        // A programmatic write does not fire flicked.
        val before = flickedCount
        rule.runOnIdle { state.contentY.set(-40f) }
        rule.waitForIdle()
        if (flickedCount != before) {
            throw AssertionError("a programmatic write should not fire flicked, was $flickedCount before $before")
        }
    }

    // What: `interactiveFalseStopsTouchButNotWheel` checks the two pointer rules Slint documents.
    // Why: interactive disables touch panning while the mouse wheel still scrolls the view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('interactive false stops touch but wheel still scrolls', () => { ... });
    // ```
    @Test
    fun interactiveFalseStopsTouchButNotWheel() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 1000f }
                remembered.interactive.set(false)
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("flick", useUnmergedTree = true).performTouchInput {
            swipeUp(startY = bottom - 10f, endY = top + 10f, durationMillis = 100L)
        }
        rule.waitForIdle()
        assertFlickableClose("interactive false touch stays", state.contentY.value, 0f, 0.5f)
        rule.onNodeWithTag("flick", useUnmergedTree = true).performMouseInput {
            scroll(60f)
        }
        rule.waitForIdle()
        if (state.contentY.value >= -10f) {
            throw AssertionError("wheel should scroll even when interactive is false: contentY=${state.contentY.value}")
        }
    }

    // What: `pageKeysAndAFocusedChildScrollTheContent` checks Page Down, Home, End and focus reveal.
    // Why: a keyboard listener pages the list, and a focused row below the viewport scrolls into view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('page keys and focus reveal', () => { ... });
    // ```
    @Test
    fun pageKeysAndAFocusedChildScrollTheContent() {
        // The focusable child far below the viewport.
        val targetRequester = FocusRequester()
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 1000f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                            Box(
                                Modifier
                                    .offset(0.dp, 250.dp)
                                    .size(200.dp, 40.dp)
                                    .background(Color.Blue)
                                    .testTag("target")
                                    .slintBringIntoViewOnFocus()
                                    .focusRequester(targetRequester)
                                    .focusable(),
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { targetRequester.requestFocus() }
        rule.waitForIdle()
        if (state.contentY.value > -150f) {
            throw AssertionError("focus should reveal the child at 250: contentY=${state.contentY.value}")
        }
        val root = rule.onNodeWithTag("root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val target = rule.onNodeWithTag("target", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        if (target.top < root.top - 1f || target.bottom > root.bottom + 1f) {
            throw AssertionError("focused child should be inside the viewport: target=$target root=$root")
        }
        // Move back to the top and page down by 90 percent of the 100 px viewport.
        rule.runOnIdle { state.contentY.set(0f) }
        rule.waitForIdle()
        rule.onRoot().performKeyInput { pressKey(Key.PageDown) }
        rule.waitForIdle()
        assertFlickableClose("PageDown contentY", state.contentY.value, -90f, 2f)
        rule.onRoot().performKeyInput { pressKey(Key.MoveHome) }
        rule.waitForIdle()
        assertFlickableClose("Home contentY", state.contentY.value, 0f, 1f)
        rule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        rule.waitForIdle()
        assertFlickableClose("End contentY", state.contentY.value, -900f, 2f)
    }

    // What: `aFocusedChildTallerThanTheViewportKeepsTheTopVisible` focuses a child that fills the whole scroll content.
    // Why: Compose's built-in reveal scrolls the bottom of a tall focused child into view, moving the top off screen;
    // Slint keeps the list top at content-y zero when the list itself takes the keyboard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a tall focused child keeps its top visible', () => { ... });
    // ```
    @Test
    fun aFocusedChildTallerThanTheViewportKeepsTheTopVisible() {
        // The focus requester of the child that fills the whole scroll content.
        val targetRequester = FocusRequester()
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(
                            Modifier
                                .width(200.dp)
                                .height(400.dp)
                                .testTag("tall")
                                .focusRequester(targetRequester)
                                .focusable(),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { targetRequester.requestFocus() }
        rule.waitForIdle()
        assertFlickableClose("tall focused child keeps content-y at zero", state.contentY.value, 0f, 1f)
        val root = rule.onNodeWithTag("root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val tall = rule.onNodeWithTag("tall", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        if (tall.top < root.top - 1f || tall.top > root.top + 1f) {
            throw AssertionError("focused tall child should keep its top at the viewport top: tall=$tall root=$root")
        }
    }

    // What: `aScreenReaderScansTheScrollRangeAndScrollsByAction` checks the semantics a listener receives.
    // Why: TalkBack reads a vertical scroll range and uses the scroll action to move the content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('screen reader scroll range and action', () => { ... });
    // ```
    @Test
    fun aScreenReaderScansTheScrollRangeAndScrollsByAction() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.accessibleRole.set(AccessibleRole.List)
                remembered.accessibleLabel.set("Scrollable body")
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val node = rule.onNodeWithTag("flick", useUnmergedTree = true).fetchSemanticsNode()
        val range = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        if (range == null) {
            throw AssertionError("the Flickable should announce a vertical scroll range")
        }
        assertFlickableClose("screen reader range max", range.maxValue(), 300f, 2f)
        rule.onNodeWithTag("flick", useUnmergedTree = true)
            .performSemanticsAction(SemanticsActions.ScrollBy) { action -> action(0f, 50f) }
        rule.waitForIdle()
        assertFlickableClose("screen reader scrollBy", state.contentY.value, -50f, 2f)
    }

    // What: `aFlickableIsOneScreenReaderStop` counts the scroll stops one Flickable exposes.
    // Why: a screen reader must meet one stop per scrollable area, not its viewport and its inner scrolling box twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one flickable is one stop', () => { render(flickable); expect(count(scrollStops)).toBe(1); });
    // ```
    @Test
    fun aFlickableIsOneScreenReaderStop() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Every node inside the case that announces a vertical scroll stop.
        val stops = rule.onAllNodes(
            SemanticsMatcher.keyIsDefined(SemanticsProperties.VerticalScrollAxisRange),
            useUnmergedTree = true,
        ).fetchSemanticsNodes()
        if (stops.size != 1) {
            throw AssertionError("one Flickable should expose one scroll stop, found ${stops.size}")
        }
    }

    // What: `scrollViewDrawsItsBarsAndDragsThem` checks a ScrollView bar is drawn, follows the content and moves it.
    // Why: ScrollView adds visible draggable bars over the same scrolling content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('scroll view bars draw and drag', () => { ... });
    // ```
    @Test
    fun scrollViewDrawsItsBarsAndDragsThem() {
        // The ScrollView state under test.
        lateinit var state: ScrollViewElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { ScrollViewElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.verticalScrollbarPolicy.set(ScrollBarPolicy.AlwaysOn)
                remembered.horizontalScrollbarPolicy.set(ScrollBarPolicy.AlwaysOff)
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintScrollViewElement(state, Modifier.fillMaxSize().testTag("view")) {
                        Box(Modifier.fillMaxSize().background(Color.White))
                    }
                }
            }
        }
        rule.waitForIdle()
        val picture = rule.onNodeWithTag("root", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        val barPixel = picture.getPixel(196, 10)
        if (barPixel == android.graphics.Color.WHITE) {
            throw AssertionError("the vertical bar should be drawn at the right edge, pixel was $barPixel")
        }
        // Dragging the thumb down halfway moves the content halfway.
        val geometry = computeFlickableScrollbarGeometry(0f, 400f, 100f, 48f)
        rule.onNodeWithTag("view", useUnmergedTree = true).performTouchInput {
            val startY = geometry.thumbStart + geometry.thumbLength / 2f
            down(androidx.compose.ui.geometry.Offset(196f, startY))
            val targetY = geometry.thumbStart + geometry.travel * 0.5f + geometry.thumbLength / 2f
            for (step in 1..10) {
                advanceEventTime(16L)
                moveTo(androidx.compose.ui.geometry.Offset(196f, startY + (targetY - startY) * step / 10f))
            }
            up()
        }
        rule.waitForIdle()
        assertFlickableClose("dragged bar contentY", state.contentY.value, -150f, 12f)
    }

    // What: `textGrowthKeepsTheTopPlaceAndShrinkingClampsIt` changes the content height while scrolled.
    // Why: a bigger system text size grows content below the viewport without jumping the visible content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('text growth keeps the top place', () => { ... });
    // ```
    @Test
    fun textGrowthKeepsTheTopPlaceAndShrinkingClampsIt() {
        // The content height that grows with text.
        val contentHeight = mutableStateOf(300f)
        // The system text scale that grows to 200 percent when the text grows.
        val fontScale = mutableStateOf(1f)
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val inheritedDensity = LocalDensity.current
                CompositionLocalProvider(LocalDensity provides Density(inheritedDensity.density, fontScale.value)) {
                    val remembered = remember { FlickableElementState() }
                    remembered.contentWidth.bind { 200f }
                    remembered.contentHeight.bind { contentHeight.value }
                    remembered.attach(rememberSlintFlickableState())
                    state = remembered
                    Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                        SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                            Box(Modifier.fillMaxSize()) {
                                FlickableChild("marker", 0f, 150f, 80f, 30f)
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { state.contentY.set(-120f) }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val before = rule.onNodeWithTag("marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("marker before growth", before.top - root.top, 30f)
        // Growing content at 200 percent text keeps the same top offset and the marker stays put.
        rule.runOnIdle {
            fontScale.value = 2f
            contentHeight.value = 600f
        }
        rule.waitForIdle()
        assertFlickableClose("contentY after growth", state.contentY.value, -120f, 1f)
        val after = rule.onNodeWithTag("marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("marker after growth", after.top - root.top, 30f)
        // Shrinking below the offset clamps to the new bottom.
        rule.runOnIdle { contentHeight.value = 150f }
        rule.waitForIdle()
        assertFlickableClose("contentY after shrink", state.contentY.value, -50f, 1f)
    }

    // What: `aLayoutChildKeepsItsPreferredHeightBesideATallerContentHeight` lays a layout child in a Flickable whose
    // content height is taller than the child.
    // Why: content height sets the scroll extent, not the size of a layout child; stretching the child to that height
    // moved every fold row in the template editor while the height caught up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('layout child keeps preferred height', () => { ... });
    // ```
    @Test
    fun aLayoutChildKeepsItsPreferredHeightBesideATallerContentHeight() {
        // The content height the Flickable reads through its binding.
        val wantedHeight = mutableStateOf(100f)
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { wantedHeight.value }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 300.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        // A vertical layout child whose height is its own preferred height.
                        SlintVerticalLayout(modifier = Modifier.testTag("body")) {
                            // One cell that prefers 200 by 50 px and accepts more height, so a bounded box would stretch it.
                            Cell(
                                infoH = { LayoutInfo(preferred = 200f) },
                                infoV = { LayoutInfo(preferred = 50f) },
                            ) {
                                Box(Modifier.fillMaxSize().testTag("filler"))
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val before = rule.onNodeWithTag("filler", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("filler height beside a 100 px content", before.height, 50f, 1f)
        rule.runOnIdle { wantedHeight.value = 200f }
        rule.waitForIdle()
        val after = rule.onNodeWithTag("filler", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("filler height beside a 200 px content", after.height, 50f, 1f)
    }

    // What: `theLastLayoutChildStaysReachableWhenTheWrittenContentHeightFallsShort` lays two 200 px layout cells in a
    // Flickable whose written content height is only 100 px, then scrolls to the written range's end and beyond it.
    // Why: a real page writes `content-height: body.preferred-height`, and that preferred height can be answered
    // before a row wraps at the width it is drawn at; the rows then draw past the written height, and a scroll range
    // that stops at the written height leaves the last row out of reach for a listener (the Settings list's Licenses
    // row in the wide layout). The scroll extent must follow the height the content actually lays out to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('last layout child stays reachable past a short written content height', () => { ... });
    // ```
    @Test
    fun theLastLayoutChildStaysReachableWhenTheWrittenContentHeightFallsShort() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                // The written content height falls short of the 400 px the layout child below lays out to.
                remembered.contentHeight.bind { 100f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 300.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        // A vertical layout child whose two cells prefer 200 px each.
                        SlintVerticalLayout(modifier = Modifier.testTag("body")) {
                            // The first cell, at the top of the content.
                            Cell(
                                infoH = { LayoutInfo(preferred = 200f) },
                                infoV = { LayoutInfo(preferred = 200f) },
                            ) {
                                Box(Modifier.fillMaxSize().testTag("filler1"))
                            }
                            // The last cell, whose bottom is the last row a listener must reach.
                            Cell(
                                infoH = { LayoutInfo(preferred = 200f) },
                                infoV = { LayoutInfo(preferred = 200f) },
                            ) {
                                Box(Modifier.fillMaxSize().testTag("filler2"))
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Scroll to the end of the laid-out content: 400 px of content in a 300 px viewport.
        rule.runOnIdle { state.contentY.set(-100f) }
        rule.waitForIdle()
        // The last cell's bottom rests at the viewport's bottom edge, whole in view.
        val last = rule.onNodeWithTag("filler2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("last cell bottom at the bottom of the scroll range", last.bottom, 300f, 1f)
        assertFlickableClose("last cell top at the bottom of the scroll range", last.top, 100f, 1f)
    }

    // What: `contentIsClippedAtTheViewportAndKeepsItsPlaceAcrossRestoration` checks clipping and saved scroll place.
    // Why: Slint clips content at the Flickable edges and a recreated screen restores the same scroll position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('clip and restore', () => { ... });
    // ```
    @Test
    fun contentIsClippedAtTheViewportAndKeepsItsPlaceAcrossRestoration() {
        // The restoration helper drops and recreates the composition.
        val restoration = StateRestorationTester(rule)
        // The state being scrolled.
        lateinit var state: FlickableElementState
        restoration.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 150.dp).background(Color.White).testTag("root")) {
                    Box(Modifier.offset(0.dp, 20.dp).width(200.dp).height(100.dp)) {
                        SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                            Box(Modifier.width(200.dp).height(400.dp).background(Color.Red))
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val picture = rule.onNodeWithTag("root", useUnmergedTree = true).captureToImage().asAndroidBitmap()
        if (picture.getPixel(10, 10) != android.graphics.Color.WHITE) {
            throw AssertionError("content should not draw above the viewport: pixel was ${picture.getPixel(10, 10)}")
        }
        if (picture.getPixel(10, 40) != android.graphics.Color.RED) {
            throw AssertionError("content inside the viewport should draw: pixel was ${picture.getPixel(10, 40)}")
        }
        if (picture.getPixel(10, 135) != android.graphics.Color.WHITE) {
            throw AssertionError("content should not draw below the viewport: pixel was ${picture.getPixel(10, 135)}")
        }
        rule.runOnIdle { state.contentY.set(-120f) }
        rule.waitForIdle()
        restoration.emulateSavedInstanceStateRestore()
        rule.waitForIdle()
        assertFlickableClose("restored contentY", state.contentY.value, -120f, 2f)
    }

    // What: `mouseDragPanDisabledStillAllowsTouchPanning` checks a finger still scrolls when mouse panning is off.
    // Why: Slint's mouse-drag-pan-enabled only affects mouse dragging, never touch panning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('mouse drag pan off keeps touch panning', () => { ... });
    // ```
    @Test
    fun mouseDragPanDisabledStillAllowsTouchPanning() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 1000f }
                remembered.mouseDragPanEnabled.set(false)
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("flick", useUnmergedTree = true).performTouchInput {
            swipeUp(startY = bottom - 10f, endY = top + 10f, durationMillis = 100L)
        }
        rule.waitForIdle()
        if (state.contentY.value >= -30f) {
            throw AssertionError("a finger should still pan when mouse drag panning is off: contentY=${state.contentY.value}")
        }
    }

    // What: `aMouseDragPansOnlyWhenMouseDragPanIsEnabled` drags with a mouse under both flag values.
    // Why: Slint pans by mouse drag only while mouse-drag-pan-enabled is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('mouse drag pan flag', () => { ... });
    // ```
    @Test
    fun aMouseDragPansOnlyWhenMouseDragPanIsEnabled() {
        // The state being scrolled.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 1000f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                    SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                        Box(Modifier.fillMaxSize()) {
                            FlickableChild("top", 0f, 0f, 200f, 40f)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.onNodeWithTag("flick", useUnmergedTree = true).performMouseInput {
            moveTo(androidx.compose.ui.geometry.Offset(centerX, bottom - 10f))
            press()
            animateMoveTo(androidx.compose.ui.geometry.Offset(centerX, top + 10f), durationMillis = 100L)
            release()
        }
        rule.waitForIdle()
        if (state.contentY.value >= -20f) {
            throw AssertionError("a mouse drag should pan when mouse-drag-pan-enabled is true: contentY=${state.contentY.value}")
        }
        rule.runOnIdle {
            state.contentY.set(0f)
            state.mouseDragPanEnabled.set(false)
        }
        rule.waitForIdle()
        rule.onNodeWithTag("flick", useUnmergedTree = true).performMouseInput {
            moveTo(androidx.compose.ui.geometry.Offset(centerX, bottom - 10f))
            press()
            animateMoveTo(androidx.compose.ui.geometry.Offset(centerX, top + 10f), durationMillis = 100L)
            release()
        }
        rule.waitForIdle()
        assertFlickableClose("mouse drag with pan disabled stays", state.contentY.value, 0f, 2f)
    }

    // What: `rightToLeftKeepsThePhysicalScrollPositions` draws the vertical and horizontal fixtures under RTL.
    // Why: Slint draws Flickable offsets physically, and a right-to-left device must scroll the same content the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right to left scroll positions', () => { ... });
    // ```
    @Test
    fun rightToLeftKeepsThePhysicalScrollPositions() {
        // The fixtures measured from Slint.
        val fixtures = loadFlickableFixtures()
        // The fixture currently drawn.
        val current = mutableStateOf("flickable_horizontal")
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("case-root")) {
                        DrawFlickableFixture(current.value)
                    }
                }
            }
        }
        for (name in listOf("flickable_horizontal", "flickable_vertical")) {
            current.value = name
            rule.waitForIdle()
            val fixture = fixtures.getValue(name)
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            for ((tag, expected) in fixture.elements) {
                val bounds = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
                assertFlickableClose("rtl $name $tag x", bounds.left - root.left, expected.x, 2f)
                assertFlickableClose("rtl $name $tag y", bounds.top - root.top, expected.y, 2f)
            }
        }
    }

    // What: `contentFollowsReadingDirectionChangeWhileStanding` changes the reading direction around a standing Flickable.
    // Why: Slint's Flickable keeps its scroll offsets physical, while the layouts and texts inside it still mirror for a right-to-left reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('content follows reading direction change', () => { ... });
    // ```
    @Test
    fun contentFollowsReadingDirectionChangeWhileStanding() {
        // The reading direction the test changes while the Flickable stands.
        val direction = mutableStateOf(LayoutDirection.Ltr)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalLayoutDirection provides direction.value) {
                    val state = remember {
                        FlickableElementState().apply {
                            contentWidth.bind { 200f }
                            contentHeight.bind { 100f }
                        }
                    }
                    state.attach(rememberSlintFlickableState())
                    Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White).testTag("root")) {
                        SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                            Row(Modifier.size(200.dp, 100.dp)) {
                                // The first row cell reads right to left at the mirrored end of the row.
                                Box(Modifier.size(20.dp).testTag("marker"))
                                Box(Modifier.size(20.dp))
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // The marker's left edge before the reading direction changes.
        val root = rule.onNodeWithTag("root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val before = rule.onNodeWithTag("marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("marker before direction change", before.left - root.left, 0f, 1f)
        // Flip the reading direction while the Flickable stands.
        rule.runOnIdle { direction.value = LayoutDirection.Rtl }
        rule.waitForIdle()
        // The marker moved to the mirrored end of the row.
        val after = rule.onNodeWithTag("marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertFlickableClose("marker after direction change", after.left - root.left, 180f, 1f)
    }
}

// What: `DrawFlickableFixture` draws one measured fixture with the support runtime.
// Why: the numeric and right-to-left tests share the same four fixture arrangements.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawFlickableFixture(name: string) { ... }
// ```
@Composable
private fun DrawFlickableFixture(name: String) {
    // One Flickable state remembered per fixture.
    val state = remember {
        FlickableElementState().apply {
            contentWidth.bind { 200f }
            contentHeight.bind { 400f }
            contentY.bind { -70f }
        }
    }
    // The runtime attached before the element reads its offsets.
    val runtime = rememberSlintFlickableState()
    state.attach(runtime)
    when (name) {
        "flickable_vertical" -> {
            SlintFlickableElement(state, Modifier.fillMaxSize().testTag("flick")) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = AbsoluteAlignment.TopLeft) {
                    FlickableChild("first", 0f, 80f, 80f, 30f, Color.Red)
                    FlickableChild("second", 0f, 130f, 80f, 30f, Color.Green)
                }
            }
        }
        "flickable_horizontal" -> {
            val horizontal = remember {
                FlickableElementState().apply {
                    contentWidth.bind { 400f }
                    contentHeight.bind { 100f }
                    contentX.bind { -80f }
                }
            }
            horizontal.attach(rememberSlintFlickableState())
            SlintFlickableElement(horizontal, Modifier.fillMaxSize().testTag("flick")) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = AbsoluteAlignment.TopLeft) {
                    FlickableChild("first", 100f, 20f, 30f, 30f, Color.Red)
                    FlickableChild("second", 160f, 20f, 30f, 30f, Color.Green)
                }
            }
        }
        "flickable_auto_content" -> {
            val auto = remember {
                FlickableElementState().apply {
                    contentY.bind { -200f }
                }
            }
            auto.attach(rememberSlintFlickableState())
            SlintFlickableElement(auto, Modifier.fillMaxSize().testTag("flick")) {
                Box(
                    modifier = Modifier
                        .requiredSize(200.dp, 300.dp)
                        .background(Color.LightGray)
                        .testTag("child"),
                    contentAlignment = AbsoluteAlignment.TopLeft,
                ) {
                    FlickableChild("marker", 0f, 250f, 50f, 30f, Color.Blue)
                }
            }
        }
        "flickable_scroll_view" -> {
            val scrollView = remember {
                ScrollViewElementState().apply {
                    contentWidth.bind { 200f }
                    contentHeight.bind { 400f }
                    contentY.bind { -70f }
                }
            }
            scrollView.attach(rememberSlintFlickableState())
            SlintScrollViewElement(scrollView, Modifier.fillMaxSize().testTag("view")) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = AbsoluteAlignment.TopLeft) {
                    FlickableChild("first", 0f, 120f, 60f, 30f, Color.Red)
                }
            }
        }
        else -> error("unknown fixture $name")
    }
}
