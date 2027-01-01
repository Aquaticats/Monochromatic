// What: shared loading, key construction and Compose test screens for the touch, key and focus tests.
// Why: both numeric tests read the same Slint measurement files and draw the same hand-written screens.
package screensonce.runtime

// What: `android.view.KeyEvent` is Android's key event that Compose wraps for key input tests.
// Why: the key-name test presses real Android key codes with real modifier flags.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyEvent as AndroidKeyEvent } from 'android/view';
// ```
import android.view.KeyEvent as AndroidKeyEvent
// What: `androidx.compose.foundation.background` fills the fixture rectangles and buttons.
// Why: a drawn box is visible and carries the test tag a listener's node is found by.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout` supplies `Box`, `fillMaxSize`, `absoluteOffset` and `requiredSize` to place test nodes.
// Why: Slint logical pixels equal mdpi dp in these tests, and Slint's written positions are physical on right-to-left devices.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, absoluteOffset, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.foundation.lazy.LazyColumn` and `rememberLazyListState` are the scrolling list under a row touch area.
// Why: a finger that scrolls this list must not click the row it started on.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, rememberLazyListState } from '@compose/foundation/lazy';
// ```
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
// What: `androidx.compose.runtime` supplies composition state, effects and remembered values.
// Why: the test screens and their counters are Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, LaunchedEffect, getValue, mutableStateOf, remember, setValue, snapshotFlow } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
// What: `androidx.compose.ui.Alignment` places test children at Slint's physical top-left even in right to left.
// Why: Slint's written positions do not mirror with the reading direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from '@compose/ui';
// ```
import androidx.compose.ui.AbsoluteAlignment
// What: `androidx.compose.ui.Modifier` attaches placement, tags and sizes to test nodes.
// Why: every listener-visible node is found and clicked through its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the test pictures and buttons.
// Why: the picture stays drawn at its Slint size while its touch target grows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.input.key.KeyEvent` is Compose's wrapped Android key event.
// Why: the key mapping test calls the support mapper on the same event type the app receives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.KeyEvent as ComposeKeyEvent
// What: `androidx.compose.ui.platform.LocalDensity` reads the density used to convert list pixels to logical pixels.
// Why: Slint's content-y is in logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.platform.testTag` names a node in the semantics tree.
// Why: the tests act on the node a person would touch or key into.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` gives the fixture buttons a screen-reader role, name and click action.
// Why: a listener using TalkBack activates the same button that a pointer click activates.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role, contentDescription, onClick, role, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.unit.dp` turns Slint logical sizes into Compose dp.
// Why: the fixture sizes are in logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `java.io.File` reads the measurement files from the checkout.
// Why: expected numbers and key names come from the committed Slint captures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File
// What: `kotlin.math.abs` compares measured coordinates with Slint's numbers.
// Why: a failure reports how far the two sides differ.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs
// What: `kotlinx.coroutines.delay` waits for the long-press timer in its test screen.
// Why: the file's own Timer is a separate part; this screen models the same wait with a coroutine.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise((resolve) => setTimeout(resolve, ms));
// ```
import kotlinx.coroutines.delay
// What: `org.json.JSONObject` parses the Slint measurement JSON files.
// Why: the tests read the numbers and behavior slint-viewer wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject

// What: `SlintTouchFixture` holds the measured bounds and snapshots of the touch fixture.
// Why: the Compose screen is checked against the same element places and interaction outcomes.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintTouchFixture = { elements: Record<string, SlintBounds>; snapshots: Record<string, Record<string, unknown>> };
// ```
internal data class SlintTouchFixture(
    val elements: Map<String, SlintBounds>,
    val snapshots: Map<String, Map<String, Any>>,
)

// What: `SlintFocusFixture` holds the measured bounds and snapshots of the focus fixture.
// Why: the Compose focus screen is checked against Slint's focus and key logs.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintFocusFixture = { elements: Record<string, SlintBounds>; snapshots: Record<string, Record<string, unknown>> };
// ```
internal data class SlintFocusFixture(
    val elements: Map<String, SlintBounds>,
    val snapshots: Map<String, Map<String, Any>>,
)

// What: `SlintBounds` holds one element's measured place and size in logical pixels.
// Why: the small picture, probe and list bounds come from Slint's element tree.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintBounds = { x: number; y: number; width: number; height: number };
// ```
internal data class SlintBounds(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `touchKeysFocusRepositoryRoot()` reads the checkout path Gradle passes as a system property.
// Why: the fixture files and measurement JSON live in the checkout by relative path.
//
// In TS you'd write (pseudocode):
// ```ts
// function repositoryRoot(): string { return process.env.COMPOSE_SUPPORT_REPO_ROOT; }
// ```
internal fun touchKeysFocusRepositoryRoot(): File =
    File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))

// What: `loadSlintKeyNames()` reads the measured text of each Slint key constant.
// Why: the support's key constants must equal what Slint itself reports.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadSlintKeyNames(): Map<string, string> { return parse(readFileSync(...)).values; }
// ```
internal fun loadSlintKeyNames(): Map<String, String> {
    // The key-name capture written by slint-viewer.
    val file = File(
        touchKeysFocusRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_key_names.json",
    )
    // The object holding the measured key strings.
    val values = JSONObject(file.readText()).getJSONObject("values")
    // The measured strings keyed by property name.
    val out = LinkedHashMap<String, String>()
    for (name in values.keys()) {
        out[name] = values.getString(name)
    }
    return out
}

// What: `parseBounds(object)` turns a JSON element record into `SlintBounds`.
// Why: both measurement files share the same bounds shape.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseBounds(object: JSONObject): SlintBounds { return { x: object.getDouble('x'), ... }; }
// ```
private fun parseBounds(`object`: JSONObject): SlintBounds = SlintBounds(
    `object`.getDouble("x").toFloat(),
    `object`.getDouble("y").toFloat(),
    `object`.getDouble("width").toFloat(),
    `object`.getDouble("height").toFloat(),
)

// What: `parseElements(object)` reads every measured element's bounds from a measurement file.
// Why: the tests compare drawn element bounds against Slint's own numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseElements(object: JSONObject): Map<string, SlintBounds> { ... }
// ```
private fun parseElements(`object`: JSONObject): Map<String, SlintBounds> {
    // The parsed bounds keyed by element id.
    val out = LinkedHashMap<String, SlintBounds>()
    for (name in `object`.keys()) {
        out[name] = parseBounds(`object`.getJSONObject(name))
    }
    return out
}

// What: `parseSnapshots(object)` reads each measured testable-property snapshot.
// Why: the tests replay the same interactions and compare the resulting values.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseSnapshots(object: JSONObject): Map<string, Map<string, unknown>> { ... }
// ```
private fun parseSnapshots(`object`: JSONObject): Map<String, Map<String, Any>> {
    // The parsed property maps keyed by snapshot name.
    val out = LinkedHashMap<String, Map<String, Any>>()
    for (name in `object`.keys()) {
        // One snapshot's property object.
        val entries = `object`.getJSONObject(name)
        // The property values of that snapshot.
        val values = LinkedHashMap<String, Any>()
        for (property in entries.keys()) {
            values[property] = entries.get(property)
        }
        out[name] = values
    }
    return out
}

// What: `loadSlintTouchFixture()` reads the touch fixture's bounds and behavior snapshots.
// Why: the Compose touch screen is checked against Slint's drawing and interaction results.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadSlintTouchFixture(): SlintTouchFixture { ... }
// ```
internal fun loadSlintTouchFixture(): SlintTouchFixture {
    // The touch measurement file written by slint-viewer.
    val file = File(
        touchKeysFocusRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_touch_measurements.json",
    )
    // The parsed measurement object.
    val root = JSONObject(file.readText())
    return SlintTouchFixture(
        elements = parseElements(root.getJSONObject("elements")),
        snapshots = parseSnapshots(root.getJSONObject("snapshots")),
    )
}

// What: `loadSlintFocusFixture()` reads the focus fixture's bounds and behavior snapshots.
// Why: the Compose focus screen is checked against Slint's focus order and key logs.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadSlintFocusFixture(): SlintFocusFixture { ... }
// ```
internal fun loadSlintFocusFixture(): SlintFocusFixture {
    // The focus measurement file written by slint-viewer.
    val file = File(
        touchKeysFocusRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_focus_keys_measurements.json",
    )
    // The parsed measurement object.
    val root = JSONObject(file.readText())
    return SlintFocusFixture(
        elements = parseElements(root.getJSONObject("elements")),
        snapshots = parseSnapshots(root.getJSONObject("snapshots")),
    )
}

// What: `number(name)` reads one snapshot value as a float.
// Why: counts and coordinates compare as numbers in failure messages.
//
// In TS you'd write (pseudocode):
// ```ts
// function number(snapshot: Record<string, unknown>, name: string): number { return Number(snapshot[name]); }
// ```
internal fun Map<String, Any>.number(name: String): Float = (this[name] as Number).toFloat()

// What: `text(name)` reads one snapshot value as a string.
// Why: the logs and owner names compare as exact strings.
//
// In TS you'd write (pseudocode):
// ```ts
// function text(snapshot: Record<string, unknown>, name: string): string { return String(snapshot[name]); }
// ```
internal fun Map<String, Any>.text(name: String): String = this[name] as String

// What: `composeKeyEvent(keyCode, metaState, action)` builds a real Android key event wrapped for Compose.
// Why: the key mapping test feeds the same key codes and modifiers an Android keyboard sends.
//
// In TS you'd write (pseudocode):
// ```ts
// function composeKeyEvent(keyCode: number, metaState = 0, action = ACTION_DOWN): KeyEvent { return new KeyEvent(new AndroidKeyEvent(action, keyCode)); }
// ```
internal fun composeKeyEvent(
    keyCode: Int,
    metaState: Int = 0,
    action: Int = AndroidKeyEvent.ACTION_DOWN,
): ComposeKeyEvent {
    // A real Android key event with the given code and modifiers.
    val native = AndroidKeyEvent(
        0L,
        0L,
        action,
        keyCode,
        0,
        metaState,
    )
    return ComposeKeyEvent(native)
}

// What: `assertTouchKeysClose(label, actual, expected, tolerance)` checks a measured coordinate against Slint's number.
// Why: a failure names the label and both values.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertTouchKeysClose(label: string, actual: number, expected: number, tolerance = 0.5): void { ... }
// ```
internal fun assertTouchKeysClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float = 0.5f,
) {
    // The distance between the two numbers.
    val difference = abs(actual - expected)
    if (difference > tolerance) {
        throw AssertionError("$label: Slint says $expected, Compose measured $actual (difference $difference)")
    }
}

// What: `SlintTestPlace(x, y, width, height, content)` places content at Slint's logical bounds.
// Why: the fixture elements have written x, y, width and height like Slint's own items.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintTestPlace(x, y, width, height, content) { Box(Modifier.absoluteOffset(x.dp, y.dp).requiredSize(width.dp, height.dp)) { content() } }
// ```
@Composable
internal fun SlintTestPlace(
    x: Int,
    y: Int,
    width: Int,
    height: Int,
    content: @Composable () -> Unit,
) {
    Box(
        modifier = Modifier.absoluteOffset(x.dp, y.dp).requiredSize(width.dp, height.dp),
        contentAlignment = AbsoluteAlignment.TopLeft,
    ) {
        content()
    }
}

// What: `TouchInputScreenState` holds the touch states and counters of the touch fixture's Compose screen.
// Why: the callbacks update the same values slint-viewer measured.
//
// In TS you'd write (pseudocode):
// ```ts
// class TouchInputScreenState { smallTouch = new SlintTouchAreaState(); probeTouch = ...; smallClicks = 0; ... }
// ```
internal class TouchInputScreenState {
    // The touch area over the 32 px picture.
    val smallTouch = SlintTouchAreaState()
    // The pointer probe area.
    val probeTouch = SlintTouchAreaState()
    // The scroll-blocking area.
    val blockerTouch = SlintTouchAreaState()
    // Click count of the small touch area.
    var smallClicks: Int = 0
    // Click count of the probe.
    var probeClicks: Int = 0
    // Pointer down count of the probe.
    var probeDowns: Int = 0
    // Pointer up count of the probe.
    var probeUps: Int = 0
    // Pointer move count of the probe.
    var probeMoves: Int = 0
    // Moved-callback count of the probe.
    var probeMovedCallbacks: Int = 0
    // Pointer cancel count of the probe.
    var probeCancels: Int = 0
    // Right-button down count of the probe.
    var probeRightDowns: Int = 0
    // Hover change count of the probe.
    var probeHoverChanges: Int = 0
    // Pressed change count of the probe.
    var probePressedChanges: Int = 0
    // Last mouse-x inside the probe in logical pixels.
    var probeLastMouseX: Float = -1f
    // Last mouse-y inside the probe in logical pixels.
    var probeLastMouseY: Float = -1f
    // Last pressed-x inside the probe in logical pixels.
    var probeLastPressedX: Float = -1f
    // Last pressed-y inside the probe in logical pixels.
    var probeLastPressedY: Float = -1f
    // Pointer log of the probe.
    var probeLog: String = ""
    // Scroll events accepted by the blocker.
    var blockerScrolls: Int = 0
    // Scroll events rejected by the list rows.
    var rowScrolls: Int = 0
    // Clicks on the list rows.
    var rowClicks: Int = 0
    // The list's content-y in logical pixels.
    var listY: Float = 0f
    // Whether the probe's hover was seen before, so only changes count.
    private var lastHover: Boolean = false
    // Whether the probe's pressed was seen before, so only changes count.
    private var lastPressed: Boolean = false

    init {
        smallTouch.clicked = { smallClicks += 1 }
        probeTouch.pointerEvent = { event ->
            probeLastMouseX = probeTouch.mouseX
            probeLastMouseY = probeTouch.mouseY
            if (event.kind == SlintPointerEventKind.Down) {
                probeDowns += 1
                probeLastPressedX = probeTouch.pressedX
                probeLastPressedY = probeTouch.pressedY
                // The button letter in the log.
                val letter = when (event.button) {
                    SlintPointerEventButton.Left -> "L"
                    SlintPointerEventButton.Right -> "R"
                    else -> "O"
                }
                probeLog += "d$letter;"
                if (event.button == SlintPointerEventButton.Right) {
                    probeRightDowns += 1
                }
            }
            if (event.kind == SlintPointerEventKind.Up) {
                probeUps += 1
                probeLog += "u;"
            }
            if (event.kind == SlintPointerEventKind.Move) {
                probeMoves += 1
            }
            if (event.kind == SlintPointerEventKind.Cancel) {
                probeCancels += 1
                probeLog += "x;"
            }
        }
        probeTouch.moved = {
            probeMovedCallbacks += 1
        }
        probeTouch.clicked = {
            probeClicks += 1
            probeLog += "c;"
        }
        probeTouch.hasHoverChanged = { probeHoverChanges += 1 }
        probeTouch.pressedChanged = { probePressedChanges += 1 }
        blockerTouch.scrollEvent = {
            blockerScrolls += 1
            SlintEventResult.Accept
        }
    }

    // What: `observeChanges()` updates the hover and pressed change counters from the current states.
    // Why: Slint counts a `changed has-hover` and `changed pressed` each time the value flips.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // observeChanges() { if (probeTouch.hasHover !== lastHover) { probeHoverChanges++; lastHover = ...; } ... }
    // ```
    fun observeChanges() {
        if (probeTouch.hasHover != lastHover) {
            probeHoverChanges += 1
            lastHover = probeTouch.hasHover
        }
        if (probeTouch.pressed != lastPressed) {
            probePressedChanges += 1
            lastPressed = probeTouch.pressed
        }
    }
}

// What: `TouchInputScreen` draws the touch fixture's Compose counterpart.
// Why: its elements, pointer log and list match what slint-viewer measured.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TouchInputScreen(state: TouchInputScreenState) { ... }
// ```
@Composable
internal fun TouchInputScreen(state: TouchInputScreenState) {
    // The list's scroll state.
    val listState = rememberLazyListState()
    // The density used to turn list pixel offsets into logical pixels.
    val density = LocalDensity.current
    // Publish the list's content-y in Slint's sign.
    LaunchedEffect(listState, density) {
        snapshotFlow {
            -(listState.firstVisibleItemIndex * 100f + listState.firstVisibleItemScrollOffset / density.density)
        }.collect { value -> state.listY = value }
    }
    Box(
        modifier = Modifier.requiredSize(320.dp, 240.dp).background(Color.White),
        contentAlignment = AbsoluteAlignment.TopLeft,
    ) {
        // The 32 px picture drawn as Slint drew it.
        Box(
            modifier = Modifier
                .absoluteOffset(8.dp, 8.dp)
                .requiredSize(32.dp, 32.dp)
                .background(Color.Red)
                .testTag("picture"),
        )
        SlintTestPlace(8, 8, 32, 32) {
            SlintTouchArea(state.smallTouch, modifier = Modifier.testTag("small-touch"))
        }
        // The probe's filled rectangle.
        Box(
            modifier = Modifier
                .absoluteOffset(80.dp, 8.dp)
                .requiredSize(120.dp, 80.dp)
                .background(Color.Green)
                .testTag("probe"),
        )
        SlintTestPlace(80, 8, 120, 80) {
            SlintTouchArea(state.probeTouch, modifier = Modifier.testTag("probe-touch"))
        }
        // The blocker lies under the list, as in the fixture where scroll-blocker is declared before scroll-list.
        Box(
            modifier = Modifier
                .absoluteOffset(240.dp, 100.dp)
                .requiredSize(80.dp, 120.dp)
                .background(Color.Blue)
                .testTag("scroll-blocker"),
        )
        SlintTestPlace(240, 100, 80, 120) {
            SlintTouchArea(state.blockerTouch, modifier = Modifier.testTag("blocker-touch"))
        }
        // The scrolling list whose rows reject wheel scrolling, in a SlintScrollContainer so its wheel moves like Flickable.
        SlintScrollContainer(listState) {
            LazyColumn(
                state = listState,
                modifier = Modifier
                    .absoluteOffset(0.dp, 100.dp)
                    .requiredSize(320.dp, 120.dp)
                    .testTag("scroll-list"),
            ) {
                items(6) { index ->
                    // Each row has its own touch area state, as each repeated Slint row does.
                    val rowTouch = remember {
                        SlintTouchAreaState().also { touch ->
                            touch.scrollEvent = {
                                state.rowScrolls += 1
                                SlintEventResult.Reject
                            }
                            touch.clicked = { state.rowClicks += 1 }
                        }
                    }
                    Box(
                        modifier = Modifier
                            .requiredSize(320.dp, 100.dp)
                            .background(if (index % 2 == 0) Color.LightGray else Color.Gray),
                    ) {
                        SlintTouchArea(rowTouch, modifier = Modifier.testTag("row-touch-$index"))
                    }
                }
            }
        }
    }
}

// What: `TouchTargetScreen` draws one 32 px picture under a 32 px touch area inside a roomy window.
// Why: a listener can hit a 48 dp target around the picture while the picture stays 32 px.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TouchTargetScreen(state: TouchInputScreenState) { ... }
// ```
@Composable
internal fun TouchTargetScreen(state: TouchInputScreenState) {
    Box(
        modifier = Modifier.requiredSize(200.dp, 200.dp).background(Color.White).testTag("touch-target-root"),
        contentAlignment = AbsoluteAlignment.TopLeft,
    ) {
        Box(
            modifier = Modifier
                .absoluteOffset(48.dp, 48.dp)
                .requiredSize(32.dp, 32.dp)
                .background(Color.Red)
                .testTag("picture"),
        )
        SlintTestPlace(48, 48, 32, 32) {
            SlintTouchArea(state.smallTouch, modifier = Modifier.testTag("small-touch"))
        }
    }
}

// What: `TouchContentHeightScreen` draws a touch area holding content taller than the 48 dp target inside a lazy list.
// Why: a list item leaves the height unbounded, so the target must keep the height of the content it holds.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TouchContentHeightScreen(state) { <LazyColumn><SlintTouchArea><Box height={72}/></SlintTouchArea></LazyColumn> }
// ```
@Composable
internal fun TouchContentHeightScreen(state: SlintTouchAreaState) {
    // The fixed window holding the lazy list.
    Box(modifier = Modifier.requiredSize(200.dp, 200.dp).background(Color.White)) {
        // A lazy list measures its items with an unbounded height.
        LazyColumn(modifier = Modifier.requiredSize(200.dp, 200.dp)) {
            item {
                // The touch area around the taller content.
                SlintTouchArea(state, modifier = Modifier.testTag("tall-touch")) {
                    // The content with the height the target must keep.
                    Box(
                        modifier = Modifier
                            .requiredSize(200.dp, 72.dp)
                            .background(Color.Red)
                            .testTag("tall-content"),
                    )
                }
            }
        }
    }
}

// What: `LongPressScreenState` holds one row's menu opening and click outcomes.
// Why: a long press opens what a right click opens, and releasing must not play the row.
//
// In TS you'd write (pseudocode):
// ```ts
// class LongPressScreenState { rowTouch = new SlintTouchAreaState(); suppress = false; menuOpens = 0; plays = 0; }
// ```
internal class LongPressScreenState {
    // The row's touch area.
    val rowTouch = SlintTouchAreaState()
    // Set by the long press so the release does not also play.
    var suppress: Boolean = false
    // How many times the menu opened.
    var menuOpens: Int = 0
    // How many times the row played.
    var plays: Int = 0
    // Whether the long-press wait is still running.
    var holding: Boolean = false

    init {
        rowTouch.pointerEvent = { event ->
            if (event.kind == SlintPointerEventKind.Down) {
                if (event.button == SlintPointerEventButton.Right) {
                    suppress = true
                    menuOpens += 1
                }
                if (event.button == SlintPointerEventButton.Left) {
                    suppress = false
                    holding = true
                }
            }
            if (event.kind == SlintPointerEventKind.Up || event.kind == SlintPointerEventKind.Cancel) {
                holding = false
            }
        }
        rowTouch.clicked = {
            if (!suppress) {
                plays += 1
            }
        }
    }
}

// What: `LongPressScreen(state, longPressMillis)` models the player's row with a hold timer.
// Why: holding a finger still opens the menu, and the release clicks no row.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function LongPressScreen(state, longPressMillis = 400) { ... }
// ```
@Composable
internal fun LongPressScreen(
    state: LongPressScreenState,
    longPressMillis: Long = 400L,
) {
    // Wait out the hold while the finger stays down.
    LaunchedEffect(state.rowTouch.pressed) {
        if (state.rowTouch.pressed && state.holding) {
            delay(longPressMillis)
            if (state.rowTouch.pressed && state.holding && !state.suppress) {
                state.suppress = true
                state.menuOpens += 1
            }
        }
    }
    Box(modifier = Modifier.requiredSize(200.dp, 100.dp).background(Color.LightGray)) {
        SlintTouchArea(state.rowTouch, modifier = Modifier.fillMaxSize().testTag("row-touch"))
    }
}

// What: `slintKeyNameKey(text)` names one Slint key text as the focus fixture logs it.
// Why: the Compose log compares directly with Slint's measured log.
//
// In TS you'd write (pseudocode):
// ```ts
// function keyName(text: string): string { switch (text) { case SlintKey.Return: return 'ret'; ... } }
// ```
internal fun slintKeyNameKey(text: String): String = when (text) {
    SlintKey.Return -> "ret"
    SlintKey.Escape -> "esc"
    SlintKey.UpArrow -> "up"
    SlintKey.DownArrow -> "down"
    SlintKey.Tab -> "tab"
    SlintKey.Backtab -> "btab"
    SlintKey.Delete -> "del"
    SlintKey.Space -> "space"
    SlintKey.Shift -> "shift"
    SlintKey.ShiftR -> "shift-r"
    "x" -> "x"
    else -> "other"
}

// What: `slintFocusReasonName(reason)` names one focus reason as the focus fixture logs it.
// Why: the Compose log compares directly with Slint's measured log.
//
// In TS you'd write (pseudocode):
// ```ts
// function reasonName(reason: FocusReason): string { switch (reason) { case Programmatic: return 'program'; ... } }
// ```
internal fun slintFocusReasonName(reason: SlintFocusReason): String = when (reason) {
    SlintFocusReason.Programmatic -> "program"
    SlintFocusReason.TabNavigation -> "tab"
    SlintFocusReason.PointerClick -> "pointer"
    SlintFocusReason.PopupActivation -> "popup"
    SlintFocusReason.WindowActivation -> "window"
}

// What: `appendScopeFocusCallbacks(scope, name, state)` wires one fixture scope's focus logging.
// Why: each scope logs gain, loss, changed-event and owner the way the `.slint` fixture does.
//
// In TS you'd write (pseudocode):
// ```ts
// function wireFocus(scope, name, state) { scope.focusGained = ...; scope.focusLost = ...; scope.focusChangedEvent = ...; }
// ```
internal fun appendScopeFocusCallbacks(
    scope: SlintFocusScopeState,
    name: String,
    state: FocusKeysScreenState,
) {
    scope.focusGained = { reason ->
        state.owner = name
        state.lastReason = slintFocusReasonName(reason)
        state.log += "G($name:${slintFocusReasonName(reason)});"
    }
    scope.focusLost = { reason ->
        state.log += "L($name:${slintFocusReasonName(reason)});"
        if (state.owner == name) {
            state.owner = ""
        }
    }
    scope.focusChangedEvent = {
        state.focusChanges += 1
    }
}

// What: `FocusKeysScreenState` holds every scope and log value of the focus fixture.
// Why: the test replays Slint's key and click sequence and compares the resulting log.
//
// In TS you'd write (pseudocode):
// ```ts
// class FocusKeysScreenState { rootScope = new SlintFocusScopeState(); ... }
// ```
internal class FocusKeysScreenState {
    // Log text of focus and key events.
    var log: String = ""
    // Owner name of the focused scope.
    var owner: String = ""
    // Last focus reason name.
    var lastReason: String = ""
    // Number of focus-changed-event callbacks.
    var focusChanges: Int = 0
    // Number of accepted keys.
    var accepted: Int = 0
    // The root observing scope.
    val rootScope = SlintFocusScopeState()
    // The list scope that contains the menu and field.
    val listScope = SlintFocusScopeState()
    // The menu scope inside the list.
    val menuScope = SlintFocusScopeState()
    // The field scope inside the list.
    val fieldScope = SlintFocusScopeState()
    // The skipped scope that is not in the Tab order.
    val skippedScope = SlintFocusScopeState()
    // The disabled scope.
    val disabledScope = SlintFocusScopeState()
    // The scope that accepts Tab.
    val trapScope = SlintFocusScopeState()
    // The scope that forwards focus to the field.
    val forwarder = SlintFocusScopeState()
    // The scope that takes focus on click.
    val clickTarget = SlintFocusScopeState()
    // The scope that refuses focus on click.
    val clickNoFocus = SlintFocusScopeState()

    init {
        rootScope.focusOnClick = false
        rootScope.focusOnTabNavigation = false
        appendScopeFocusCallbacks(rootScope, "root", this)
        rootScope.captureKeyPressed = { event ->
            log += "cap(root:${slintKeyNameKey(event.text)});"
            if (event.text == SlintKey.Delete) {
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }
        rootScope.captureKeyReleased = { event ->
            log += "capr(root:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }
        rootScope.keyPressed = { event ->
            log += "key(root:${slintKeyNameKey(event.text)});"
            if (event.text == SlintKey.Escape) {
                accepted += 1
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }
        rootScope.keyReleased = { event ->
            log += "keyr(root:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }

        appendScopeFocusCallbacks(listScope, "list", this)
        listScope.keyPressed = { event ->
            log += "key(list:${slintKeyNameKey(event.text)});"
            if (event.text == SlintKey.DownArrow || event.text == SlintKey.UpArrow) {
                accepted += 1
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }
        listScope.keyReleased = { event ->
            log += "keyr(list:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }

        appendScopeFocusCallbacks(menuScope, "menu", this)
        menuScope.keyPressed = { event ->
            log += "key(menu:${slintKeyNameKey(event.text)});"
            if (event.text == SlintKey.Return) {
                accepted += 1
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }
        menuScope.keyReleased = { event ->
            log += "keyr(menu:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }

        appendScopeFocusCallbacks(fieldScope, "field", this)
        fieldScope.keyPressed = { event ->
            log += "key(field:${slintKeyNameKey(event.text)});"
            if (event.text == "x" || event.text == SlintKey.Space) {
                accepted += 1
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }
        fieldScope.keyReleased = { event ->
            log += "keyr(field:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }

        skippedScope.focusOnTabNavigation = false
        appendScopeFocusCallbacks(skippedScope, "skipped", this)
        skippedScope.keyPressed = { event ->
            log += "key(skipped:${slintKeyNameKey(event.text)});"
            SlintEventResult.Reject
        }

        disabledScope.enabled = false
        appendScopeFocusCallbacks(disabledScope, "disabled", this)
        disabledScope.keyPressed = {
            log += "key(disabled);"
            SlintEventResult.Reject
        }

        appendScopeFocusCallbacks(trapScope, "trap", this)
        trapScope.keyPressed = { event ->
            log += "key(trap:${slintKeyNameKey(event.text)});"
            if (event.text == SlintKey.Tab) {
                accepted += 1
                SlintEventResult.Accept
            } else {
                SlintEventResult.Reject
            }
        }

        forwarder.forwardFocus = fieldScope

        appendScopeFocusCallbacks(clickTarget, "click", this)
        appendScopeFocusCallbacks(clickNoFocus, "click-no", this)
        clickNoFocus.focusOnClick = false
    }
}

// What: `FocusButtonArea(tag, clicked)` draws one 64x40 clickable fixture button.
// Why: a real pointer click runs the same focus() or clear-focus() call the `.slint` button makes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FocusButtonArea(tag: string, clicked: () -> Unit) { Box(...) { TouchArea(...) } }
// ```
@Composable
private fun FocusButtonArea(
    tag: String,
    clicked: () -> Unit,
) {
    // The button's one touch area state.
    val touch = remember {
        SlintTouchAreaState().also { state ->
            state.clicked = clicked
        }
    }
    Box(
        modifier = Modifier
            .requiredSize(64.dp, 40.dp)
            .background(Color.LightGray)
            .testTag(tag)
            .semantics {
                role = Role.Button
                contentDescription = tag
                onClick(label = "Activate") {
                    clicked()
                    true
                }
            },
    ) {
        SlintTouchArea(touch, modifier = Modifier.testTag("$tag-touch"))
    }
}

// What: `FocusKeysScreen` draws the focus fixture's Compose counterpart.
// Why: its scope tree and callbacks mirror the `.slint` file measured by slint-viewer.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FocusKeysScreen(state: FocusKeysScreenState) { ... }
// ```
@Composable
internal fun FocusKeysScreen(state: FocusKeysScreenState) {
    Box(
        modifier = Modifier.requiredSize(320.dp, 240.dp).background(Color.White),
        contentAlignment = AbsoluteAlignment.TopLeft,
    ) {
        SlintFocusScope(
            state = state.rootScope,
            modifier = Modifier.fillMaxSize().testTag("root-scope"),
        ) {
            SlintTestPlace(0, 0, 160, 120) {
                SlintFocusScope(
                    state = state.listScope,
                    modifier = Modifier.fillMaxSize().testTag("list-scope"),
                ) {
                    SlintTestPlace(10, 10, 120, 40) {
                        SlintFocusScope(
                            state = state.menuScope,
                            modifier = Modifier.fillMaxSize().testTag("menu-scope"),
                        )
                    }
                    SlintTestPlace(10, 60, 120, 40) {
                        SlintFocusScope(
                            state = state.fieldScope,
                            modifier = Modifier.fillMaxSize().testTag("field-scope"),
                        )
                    }
                }
            }
            SlintTestPlace(180, 0, 60, 50) {
                SlintFocusScope(
                    state = state.skippedScope,
                    modifier = Modifier.fillMaxSize().testTag("skipped-scope"),
                )
            }
            SlintTestPlace(250, 0, 60, 50) {
                SlintFocusScope(
                    state = state.disabledScope,
                    modifier = Modifier.fillMaxSize().testTag("disabled-scope"),
                )
            }
            SlintTestPlace(180, 50, 60, 40) {
                SlintFocusScope(
                    state = state.trapScope,
                    modifier = Modifier.fillMaxSize().testTag("trap-scope"),
                )
            }
            SlintTestPlace(250, 50, 60, 40) {
                SlintFocusScope(
                    state = state.forwarder,
                    modifier = Modifier.fillMaxSize().testTag("forwarder"),
                )
            }
            SlintTestPlace(180, 100, 64, 40) {
                FocusButtonArea("starter") { state.listScope.focus() }
            }
            SlintTestPlace(180, 140, 64, 40) {
                FocusButtonArea("focus-skipped") { state.skippedScope.focus() }
            }
            SlintTestPlace(250, 140, 64, 40) {
                FocusButtonArea("focus-disabled") { state.disabledScope.focus() }
            }
            SlintTestPlace(180, 180, 64, 40) {
                FocusButtonArea("focus-forward") { state.forwarder.focus() }
            }
            SlintTestPlace(250, 180, 64, 40) {
                FocusButtonArea("clear-focus") { state.listScope.clearFocus() }
            }
            SlintTestPlace(0, 180, 160, 40) {
                SlintFocusScope(
                    state = state.clickNoFocus,
                    modifier = Modifier.fillMaxSize().testTag("click-no-focus"),
                )
            }
            SlintTestPlace(0, 130, 160, 40) {
                SlintFocusScope(
                    state = state.clickTarget,
                    modifier = Modifier.fillMaxSize().testTag("click-target"),
                )
            }
        }
    }
}
