// What: Robolectric screens that hold a player-like song menu in the popup support.
// Why: the popup must keep that menu on screen, off the fold, readable at 200 percent text and named for TalkBack.
package screensonce.runtime

// What: `androidx.compose.foundation` supplies backgrounds and clickable rows.
// Why: the menu rows are real clickable and focusable nodes with readable bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background, clickable } from '@compose/foundation';
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.width
// What: `androidx.compose.material3` supplies the Material environment and row text.
// Why: the menu draws real texts and runs in the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime` holds Compose state and locals for text size and direction.
// Why: the 200 percent and right-to-left cases set the same device locals the app reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, getValue, mutableStateOf, remember, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui` supplies the modifier, focus requester and text direction locals.
// Why: the tests tag nodes, request focus and set density and direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { LocalDensity, LocalLayoutDirection, testTag } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.test` drives clicks, keys, scrolls and bounds reads.
// Why: the tests assert what a listener sees and hears through the real renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertIsDisplayed, assertIsFocused, assertIsNotFocused, assertTextEquals, click, createComposeRule, onNodeWithTag, performKeyInput, performTouchInput, pressKey, requestFocus, swipeUp } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.performScrollTo
// What: `androidx.compose.ui.text` sets the row text style in sp.
// Why: the 200 percent case scales sp through the device density just as Android does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `kotlin.math.abs` compares measured bounds with a small tolerance.
// Why: the failure lines report the number that moved.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.abs
// ```
import kotlin.math.abs
// What: JUnit and Robolectric annotations run the drawn cases under the real Compose renderer.
// Why: the menu must hold on the renderer the app uses.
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

// What: `playerPopupRows` are the six invented song-menu actions drawn in the player cases.
// Why: the test holds the same kind of menu the player opens, without copying real song names.
//
// In TS you'd write (pseudocode):
// ```ts
// const playerPopupRows = ['Play', 'Start shuffle from here', 'File details', 'Show in file manager', 'Copy filename', 'Move to trash'];
// ```
private val playerPopupRows = listOf(
    "Play",
    "Start shuffle from here",
    "File details",
    "Show in file manager",
    "Copy filename",
    "Move to trash",
)

// What: `DrawPlayerPopupMenu` draws the menu card inside the popup support.
// Why: the test exercises the popup with the menu's rows, semantics and text measurements together.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerPopupMenu(state, title, rows, x, y, width, height, windowWidth, windowHeight, ...) { ... }
// ```
@Composable
private fun DrawPlayerPopupMenu(
    state: SlintPopupWindowState,
    title: String,
    rows: List<String>,
    x: Float,
    y: Float,
    width: Float,
    height: Float,
    windowWidth: Float,
    windowHeight: Float,
    insetLeft: Float = 0f,
    insetRight: Float = 0f,
    insetTop: Float = 0f,
    insetBottom: Float = 0f,
    foldTop: Float = Float.NaN,
    foldBottom: Float = Float.NaN,
    foldLeft: Float = Float.NaN,
    foldRight: Float = Float.NaN,
    returnFocus: FocusRequester? = null,
    rowFocusRequesters: List<FocusRequester> = emptyList(),
) {
    // The text measurer of the current density and text scale.
    val metrics = rememberSlintTextMetrics()
    SlintPopupWindow(
        state = state,
        x = x,
        y = y,
        windowWidth = windowWidth,
        windowHeight = windowHeight,
        width = width,
        height = height,
        insetLeft = insetLeft,
        insetRight = insetRight,
        insetTop = insetTop,
        insetBottom = insetBottom,
        foldTop = foldTop,
        foldBottom = foldBottom,
        foldLeft = foldLeft,
        foldRight = foldRight,
        returnFocus = returnFocus,
        modifier = Modifier.testTag("popup"),
    ) {
        Box(
            Modifier
                .background(Color.White)
                .testTag("menu-card")
                .semantics {
                    contentDescription = title
                    isTraversalGroup = true
                },
        ) {
            SlintVerticalLayout(
                alignment = BoxAlignment.Start,
                spacing = 0f,
                paddingLeft = 16f,
                paddingRight = 16f,
                paddingTop = 8f,
                paddingBottom = 8f,
                modifier = Modifier.width(width.dp),
            ) {
                Cell(
                    source = SlintText(metrics, title, 14f, wrap = false),
                    minHeight = 36f,
                ) {
                    Box(Modifier.fillMaxSize().testTag("menu-title")) {
                        Text(title, fontSize = 14.sp)
                    }
                }
                for ((index, label) in rows.withIndex()) {
                    Cell(
                        source = SlintText(metrics, label, 16f, wrap = true),
                        minHeight = 48f,
                    ) {
                        val requester = rowFocusRequesters.getOrNull(index)
                        val rowModifier = Modifier
                            .fillMaxSize()
                            .padding(vertical = 8.dp)
                            .background(Color(0xFFF0F0F0))
                            .testTag("row$index")
                            .semantics {
                                contentDescription = label
                                role = Role.Button
                                onClick(label = "Activate") { true }
                            }
                            .then(if (requester == null) Modifier else Modifier.focusRequester(requester).focusable())
                        Box(rowModifier) {
                            Text(label, fontSize = 16.sp, textAlign = TextAlign.Left)
                        }
                    }
                }
            }
        }
    }
}

// What: `SlintPopupPlayerMenuTest` checks the popup around the player's song menu at the device edges.
// Why: system insets, a fold, 200 percent text, right to left and TalkBack are all user-visible cases.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintPopupPlayerMenuTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPopupPlayerMenuTest {
    // The Compose rule that draws each menu case and reads its bounds and semantics.
    @get:Rule
    val rule = createComposeRule()

    // What: `aScreenInsetKeepsTheMenuClearOfTheEdges` checks safe area clamping.
    // Why: Android system bars shrink the window; the menu must stay inside that safe area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('screen insets keep the menu clear', () => { ... });
    // ```
    @Test
    fun aScreenInsetKeepsTheMenuClearOfTheEdges() {
        // The popup state used by the drawn screen.
        val state = SlintPopupWindowState(initialOpen = true)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(400.dp, 300.dp)
                        .background(Color.White)
                        .testTag("case-root"),
                ) {
                    DrawPlayerPopupMenu(
                        state = state,
                        title = "Another Xronixle",
                        rows = playerPopupRows,
                        x = 370f,
                        y = 280f,
                        width = 180f,
                        height = 120f,
                        windowWidth = 400f,
                        windowHeight = 300f,
                        insetLeft = 20f,
                        insetRight = 30f,
                        insetTop = 10f,
                        insetBottom = 40f,
                    )
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
            .fetchSemanticsNode().positionOnScreen
        val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
        val position = popup.positionOnScreen
        val x = position.x - root.x
        val y = position.y - root.y
        if (abs(x - 190f) > 1.25f || abs(y - 140f) > 1.25f) {
            throw AssertionError("safely clamped popup was at ($x, $y), expected (190, 140)")
        }
    }

    // What: `aFoldKeepsTheMenuOnTheSideItOpensOn` checks the fold band is never crossed.
    // Why: a menu on the upper pane must stay above the fold and one below stays below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('fold keeps the menu on its side', () => { ... });
    // ```
    @Test
    fun aFoldKeepsTheMenuOnTheSideItOpensOn() {
        // The upper-pane and lower-pane menu cases.
        val cases = listOf(230f to 120f, 380f to 380f)
        // The index of the case currently drawn.
        val current = mutableStateOf(0)
        rule.setContent {
            MaterialTheme {
                val case = cases[current.value]
                val state = remember { SlintPopupWindowState(initialOpen = true) }
                Box(
                    Modifier
                        .requiredSize(400.dp, 600.dp)
                        .background(Color.White)
                        .testTag("case-root"),
                ) {
                    DrawPlayerPopupMenu(
                        state = state,
                        title = "Another Xronixle",
                        rows = playerPopupRows.take(2),
                        x = 100f,
                        y = case.first,
                        width = 180f,
                        height = 160f,
                        windowWidth = 400f,
                        windowHeight = 600f,
                        foldTop = 280f,
                        foldBottom = 340f,
                    )
                }
            }
        }
        for (index in cases.indices) {
            current.value = index
            rule.waitForIdle()
            val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                .fetchSemanticsNode().positionOnScreen
            val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
            val top = popup.positionOnScreen.y - root.y
            val bottom = top + popup.boundsInRoot.height
            val expectedTop = cases[index].second
            if (abs(top - expectedTop) > 1.25f) {
                throw AssertionError("case $index popup top was $top, expected $expectedTop")
            }
            if (index == 0) {
                if (bottom > 280f) {
                    throw AssertionError("case $index menu crossed the upper fold edge: $top to $bottom")
                }
            } else {
                if (top < 340f) {
                    throw AssertionError("case $index menu crossed the lower fold edge at $top")
                }
            }
        }
    }

    // What: `anUprightFoldKeepsTheMenuWholeOnItsSideAtEveryTextSizeAndDirection` checks left and right fold sides.
    // Why: a fold that stands upright must keep the whole menu on the side it opened on, at 100 and 200 percent text,
    // in right-to-left reading as in left-to-right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('upright fold keeps the menu on its side', () => { ... });
    // ```
    @Test
    fun anUprightFoldKeepsTheMenuWholeOnItsSideAtEveryTextSizeAndDirection() {
        // The fold case currently drawn: 0 wants the right side and 1 wants the left side.
        val foldCase = mutableStateOf(0)
        // The current font scale, 1 for 100 percent text and 2 for 200 percent text.
        val fontScale = mutableStateOf(1f)
        // The current reading direction.
        val direction = mutableStateOf(LayoutDirection.Ltr)
        rule.setContent {
            MaterialTheme {
                val inherited = LocalDensity.current
                CompositionLocalProvider(
                    LocalDensity provides Density(inherited.density, fontScale.value),
                    LocalLayoutDirection provides direction.value,
                ) {
                    val state = remember { SlintPopupWindowState(initialOpen = true) }
                    Box(
                        Modifier
                            .requiredSize(400.dp, 300.dp)
                            .background(Color.White)
                            .testTag("case-root"),
                    ) {
                        DrawPlayerPopupMenu(
                            state = state,
                            title = "Another Xronixle",
                            rows = playerPopupRows,
                            x = if (foldCase.value == 0) 260f else 20f,
                            y = 20f,
                            width = 280f,
                            height = Float.NaN,
                            windowWidth = 400f,
                            windowHeight = 300f,
                            foldLeft = 180f,
                            foldRight = 220f,
                        )
                    }
                }
            }
        }
        for (scale in listOf(1f, 2f)) {
            for (reading in listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)) {
                for (side in 0..1) {
                    fontScale.value = scale
                    direction.value = reading
                    foldCase.value = side
                    rule.waitForIdle()
                    val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                        .fetchSemanticsNode().positionOnScreen
                    val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
                    val left = popup.positionOnScreen.x - root.x
                    val width = popup.boundsInRoot.width
                    val right = left + width
                    if (width > 180f + 1.25f) {
                        throw AssertionError(
                            "scale $scale reading $reading side $side menu width $width was wider than its 180 side",
                        )
                    }
                    if (side == 0) {
                        if (left < 220f - 1.25f || right > 400f + 1.25f) {
                            throw AssertionError(
                                "scale $scale reading $reading right-side menu spanned $left to $right, past 220 to 400",
                            )
                        }
                    } else {
                        if (left < -1.25f || right > 180f + 1.25f) {
                            throw AssertionError(
                                "scale $scale reading $reading left-side menu spanned $left to $right, past 0 to 180",
                            )
                        }
                    }
                }
            }
        }
    }

    // What: `bothFoldKindsCannotBeGivenAtOnce` refuses an upright and a lying fold together.
    // Why: the two folds split different axes, so one placement cannot choose both sides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('both fold kinds are refused', () => { ... });
    // ```
    @Test
    fun bothFoldKindsCannotBeGivenAtOnce() {
        // The exception the placement raises, or null when it accepted both folds.
        val failure = runCatching {
            placeSlintPopup(
                x = 0f,
                y = 0f,
                popupWidth = 100f,
                popupHeight = 100f,
                windowWidth = 400f,
                windowHeight = 300f,
                foldTop = 100f,
                foldBottom = 120f,
                foldLeft = 100f,
                foldRight = 120f,
            )
        }.exceptionOrNull()
        if (failure !is IllegalArgumentException) {
            throw AssertionError("both fold kinds were accepted: $failure")
        }
    }

    // What: `aMenuTallerThanTheFoldedSideScrollsToItsLastRow` checks the folded tall-menu case.
    // Why: when a menu cannot fit one side of the fold it stays on that side and scrolls internally.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('folded menu scrolls', () => { ... });
    // ```
    @Test
    fun aMenuTallerThanTheFoldedSideScrollsToItsLastRow() {
        // The popup state used by the tall folded menu.
        val state = SlintPopupWindowState(initialOpen = true)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(400.dp, 600.dp)
                        .background(Color.White)
                        .testTag("case-root"),
                ) {
                    DrawPlayerPopupMenu(
                        state = state,
                        title = "Another Xronixle",
                        rows = playerPopupRows,
                        x = 20f,
                        y = 380f,
                        width = 280f,
                        height = Float.NaN,
                        windowWidth = 400f,
                        windowHeight = 600f,
                        insetBottom = 16f,
                        foldTop = 280f,
                        foldBottom = 340f,
                    )
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
            .fetchSemanticsNode().positionOnScreen
        val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
        val top = popup.positionOnScreen.y - root.y
        val height = popup.boundsInRoot.height
        if (abs(top - 340f) > 1.25f) {
            throw AssertionError("folded menu top was $top, expected 340")
        }
        if (height > 600f - 340f - 16f + 1.25f) {
            throw AssertionError("folded menu height $height crossed its side or the inset")
        }
        // Scrolling inside the popup reveals the last row inside the visible side.
        rule.onNodeWithTag("row5", useUnmergedTree = true).performScrollTo()
        rule.waitForIdle()
        rule.onNodeWithTag("row5", useUnmergedTree = true).assertIsDisplayed()
    }

    // What: `aMenuTallerThanTheScreenAt200PercentScrolls` checks the tall 200 percent text case.
    // Why: a phone screen in a short window must still reach every menu action with 200 percent text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('200 percent tall menu', () => { ... });
    // ```
    @Test
    fun aMenuTallerThanTheScreenAt200PercentScrolls() {
        // The popup state used by the 200 percent menu.
        val state = SlintPopupWindowState(initialOpen = true)
        // One focus requester for each menu row.
        val rowFocus = List(playerPopupRows.size) { FocusRequester() }
        rule.setContent {
            MaterialTheme {
                val inherited = LocalDensity.current
                CompositionLocalProvider(
                    LocalDensity provides Density(inherited.density, 2f),
                    LocalLayoutDirection provides LayoutDirection.Ltr,
                ) {
                    Box(
                        Modifier
                            .requiredSize(360.dp, 260.dp)
                            .background(Color.White)
                            .testTag("case-root"),
                    ) {
                        DrawPlayerPopupMenu(
                            state = state,
                            title = "Another Xronixle",
                            rows = playerPopupRows,
                            x = 20f,
                            y = 20f,
                            width = 300f,
                            height = Float.NaN,
                            windowWidth = 360f,
                            windowHeight = 260f,
                            rowFocusRequesters = rowFocus,
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
        if (popup.boundsInRoot.height > 260f + 1.25f) {
            throw AssertionError("200 percent menu height ${popup.boundsInRoot.height} left the 260 tall screen")
        }
        // The whole card is one named group so TalkBack hears the song once.
        val card = rule.onNodeWithTag("menu-card", useUnmergedTree = true).fetchSemanticsNode()
        val description = card.config.getOrNull(androidx.compose.ui.semantics.SemanticsProperties.ContentDescription)
        if (description != listOf("Another Xronixle")) {
            throw AssertionError("TalkBack group name was $description")
        }
        // Tab stays inside the open menu.
        rule.runOnIdle { rowFocus[0].requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("row0", useUnmergedTree = true).assertIsFocused()
        rule.onNodeWithTag("row0", useUnmergedTree = true).performKeyInput { pressKey(Key.Tab) }
        rule.waitForIdle()
        rule.onNodeWithTag("row1", useUnmergedTree = true).assertIsFocused()
        // The last row is reachable by scrolling the menu itself.
        rule.onNodeWithTag("row5", useUnmergedTree = true).performScrollTo()
        rule.waitForIdle()
        rule.onNodeWithTag("row5", useUnmergedTree = true).assertIsDisplayed()
    }

    // What: `rightToLeftKeepsThePhysicalPlaceAndMirrorsTheMenuRows` checks the RTL case.
    // Why: reading direction mirrors the menu's row layout, not the popup's authored place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right to left menu', () => { ... });
    // ```
    @Test
    fun rightToLeftKeepsThePhysicalPlaceAndMirrorsTheMenuRows() {
        // The popup state used by the right-to-left case.
        val state = SlintPopupWindowState(initialOpen = true)
        // The layout direction the test draws under.
        val direction = LayoutDirection.Rtl
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    Box(
                        Modifier
                            .requiredSize(400.dp, 300.dp)
                            .background(Color.White)
                            .testTag("case-root"),
                    ) {
                        SlintPopupWindow(
                            state = state,
                            x = 100f,
                            y = 80f,
                            windowWidth = 400f,
                            windowHeight = 300f,
                            width = 180f,
                            height = 120f,
                            modifier = Modifier.testTag("popup"),
                        ) {
                            SlintHorizontalLayout(
                                rightToLeft = true,
                                paddingLeft = 8f,
                                paddingRight = 16f,
                                spacing = 0f,
                                alignment = BoxAlignment.Start,
                            ) {
                                Cell(source = SlintRectangle(width = 40f, height = 20f)) {
                                    FlexFill("badge", Color.Blue)
                                }
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("case-root", useUnmergedTree = true)
            .fetchSemanticsNode().positionOnScreen
        val popup = rule.onNodeWithTag("popup", useUnmergedTree = true).fetchSemanticsNode()
        val popupX = popup.positionOnScreen.x - root.x
        if (abs(popupX - 100f) > 1.25f) {
            throw AssertionError("right-to-left popup moved to $popupX, expected its physical 100")
        }
        val badge = rule.onNodeWithTag("badge", useUnmergedTree = true).fetchSemanticsNode()
        val badgeLeft = badge.positionOnScreen.x - root.x
        val badgeCenter = badgeLeft + badge.boundsInRoot.width / 2f
        if (badgeCenter <= 190f) {
            throw AssertionError("right-to-left row put the badge at $badgeCenter, still left of centre")
        }
    }
}
