package dev.monochromatic.composeslints

// What: `android.os.SystemClock`, `android.view.InputDevice`, `android.view.MotionEvent` and `ViewRootForTest`
// build a real stylus touch event and hand it to the Compose view.
// Why: a stylus drag must reach the generated touch area as a stylus pointer, not as a finger or a mouse.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SystemClock } from 'android/os';
// import { InputDevice, MotionEvent } from 'android/view';
// import { ViewRootForTest } from '@compose/ui/test';
// ```
import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
// What: `Box` and `requiredSize` give each generated surface and the hand-written list a window size.
// Why: the list and both Flickables scroll only inside a sized viewport.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxWidth, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
// What: `LazyColumn`, `rememberLazyListState`, `key`, `MaterialTheme`, `CompositionLocalProvider` and state hold the screens.
// Why: the hand-written list and the generated Settings page are drawn in a real Compose tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, rememberLazyListState } from '@compose/foundation/lazy';
// import { key, mutableStateOf, CompositionLocalProvider } from '@compose/runtime';
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `Modifier`, `Offset`, `Density` and `dp` place and size the test nodes.
// Why: pointer coordinates and test bounds are in the test window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Offset } from '@compose/ui';
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.MouseButton
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.up
import androidx.compose.ui.unit.dp
// What: `dev.monochromatic.composeslints.screens.*` imports the generated row, list and flickable screens.
// Why: the test draws the exact Kotlin the generator wrote from the `touch_cancel` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TouchCancelFlickable, TouchCancelFlickableState, TouchCancelHorizontal, TouchCancelHorizontalState, TouchCancelList, TouchCancelListState, TouchCancelRow, TouchCancelRowState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.TouchCancelFlickable
import dev.monochromatic.composeslints.screens.TouchCancelFlickableState
import dev.monochromatic.composeslints.screens.TouchCancelHorizontal
import dev.monochromatic.composeslints.screens.TouchCancelHorizontalState
import dev.monochromatic.composeslints.screens.TouchCancelList
import dev.monochromatic.composeslints.screens.TouchCancelListState
import dev.monochromatic.composeslints.screens.TouchCancelRow
import dev.monochromatic.composeslints.screens.TouchCancelRowState
// What: `dev.monochromatic.composeslints.player.*` imports the generated Settings page whose Flickable holds the slider.
// Why: a horizontal drag the generated slider takes must not be cancelled by the scrolling page around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SettingsPage, SettingsPageState, S_SettingsTemplateRow } from './player';
// import { LocalSlintContext, SlintContext } from './player.support';
// ```
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
// What: JUnit and Robolectric draw the generated Compose trees on the host JVM.
// Why: real gestures, timers, layout and semantics produce what a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PointerKind` names the four pointers that replay the same press and scroll.
// Why: a finger, a second finger, a mouse drag and a stylus must all be cancelled as Slint cancels them.
//
// In TS you'd write (pseudocode):
// ```ts
// enum PointerKind { Finger, SecondFinger, Mouse, Stylus }
// ```
private enum class PointerKind {
    // The first touch pointer, id 0.
    Finger,
    // A touch pointer with id 1, as a second finger sends.
    SecondFinger,
    // The primary mouse button held and dragged.
    Mouse,
    // A stylus touching the glass and dragging.
    Stylus;

    // What: `touchPointerId` is the Compose pointer id for the touch kinds, or 0 for the others.
    // Why: the second-finger case must carry a nonzero pointer id and Slint finger id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get touchPointerId() { return this === PointerKind.SecondFinger ? 1 : 0 }
    // ```
    val touchPointerId: Int get() = if (this == SecondFinger) 1 else 0
}

// What: `TouchCancelProbe` exposes one generated screen's counters, pressed flag, offset and row node.
// Why: one scenario helper drives each generated container the same way without knowing its generated class.
//
// In TS you'd write (pseudocode):
// ```ts
// type TouchCancelProbe = { fresh(): void; node(): SemanticsNodeInteraction; downs(): number; ...; from: Offset; to: Offset; further: Offset };
// ```
private class TouchCancelProbe(
    // Recreates the screen and its generated state with zeroed counters.
    val fresh: () -> Unit,
    // The first row's touch area node in the current screen.
    val node: () -> SemanticsNodeInteraction,
    // Count of pointer downs on the row.
    val downs: () -> Int,
    // Count of pointer cancels on the row.
    val cancels: () -> Int,
    // Count of pointer ups on the row.
    val ups: () -> Int,
    // Count of clicks on the row.
    val clicks: () -> Int,
    // Count of timer openings on the row.
    val opens: () -> Int,
    // Whether the row's generated `pressed` property is true now.
    val pressed: () -> Boolean,
    // How far the surrounding scroll container has scrolled in logical pixels.
    val scrollOffset: () -> Float,
    // Where the press starts inside the row.
    val from: Offset,
    // Where the slow drag crosses the touch slop.
    val to: Offset,
    // A later point the drag continues to after the cancel.
    val further: Offset,
    // The pointer kinds this container can pan with, since Compose's LazyColumn has no mouse-drag scroll.
    val kinds: List<PointerKind> = PointerKind.entries,
)

// What: `dragTo` sends the moves of one pressed pointer from `from` to `to` in slow steps and leaves it down.
// Why: a finger that moves slowly past the touch slop must make the parent scroll while the finger stays down.
//
// In TS you'd write (pseudocode):
// ```ts
// function dragTo(rule, node, kind, from, to, downTime = 0) { for (let step = 1; step <= 6; step++) moveTo(lerp(from, to, step / 6)); }
// ```
private fun dragTo(
    rule: ComposeContentTestRule,
    node: SemanticsNodeInteraction,
    kind: PointerKind,
    from: Offset,
    to: Offset,
    downTime: Long = 0L,
) {
    // The number of slow move steps between the two points.
    val steps = 6
    when (kind) {
        // A touch finger or a second finger moves its Compose pointer id.
        PointerKind.Finger, PointerKind.SecondFinger -> {
            node.performTouchInput {
                for (step in 1..steps) {
                    advanceEventTime(20L)
                    moveTo(kind.touchPointerId, midpoint(from, to, step, steps))
                }
            }
        }
        // A mouse moves with its primary button held.
        PointerKind.Mouse -> {
            node.performMouseInput {
                for (step in 1..steps) {
                    advanceEventTime(20L)
                    moveTo(midpoint(from, to, step, steps))
                }
            }
        }
        // A stylus sends a real Android MotionEvent with the stylus tool type.
        PointerKind.Stylus -> {
            for (step in 1..steps) {
                dispatchStylus(rule, node, MotionEvent.ACTION_MOVE, midpoint(from, to, step, steps), downTime, downTime + step * 20L, MotionEvent.BUTTON_PRIMARY)
            }
        }
    }
    flushChangedFrames(rule)
}

// What: `flushChangedFrames(rule)` runs two short frames while the manual clock is paused.
// Why: a generated `changed pressed` callback settles through the change queue and a recomposition after a pointer edge.
//
// In TS you'd write (pseudocode):
// ```ts
// function flushChangedFrames(rule) { for (let i = 0; i < 2; i++) { rule.mainClock.advanceTimeBy(16, { ignoreFrameDuration: true }); rule.waitForIdle(); } }
// ```
private fun flushChangedFrames(rule: ComposeContentTestRule) {
    // Two 16 ms frames run the pointer change and the queued changed callback's recomposition.
    repeat(2) {
        rule.mainClock.advanceTimeBy(16L, ignoreFrameDuration = true)
        rule.waitForIdle()
    }
}

// What: `pressAt` sends the pointer down at `point` and leaves it down.
// Why: each scenario first checks that the press alone reached the row's down callback and pressed property.
//
// In TS you'd write (pseudocode):
// ```ts
// function pressAt(rule, node, kind, point, downTime = 0) { ... }
// ```
private fun pressAt(
    rule: ComposeContentTestRule,
    node: SemanticsNodeInteraction,
    kind: PointerKind,
    point: Offset,
    downTime: Long = 0L,
) {
    when (kind) {
        // The two touch pointers go down with their own ids.
        PointerKind.Finger, PointerKind.SecondFinger -> {
            node.performTouchInput { down(kind.touchPointerId, point) }
        }
        // The mouse arrives over the row and presses its primary button.
        PointerKind.Mouse -> {
            node.performMouseInput {
                moveTo(point)
                press(MouseButton.Primary)
            }
        }
        // The stylus touches the glass with its primary button.
        PointerKind.Stylus -> {
            dispatchStylus(rule, node, MotionEvent.ACTION_DOWN, point, downTime, downTime, MotionEvent.BUTTON_PRIMARY)
        }
    }
    flushChangedFrames(rule)
}

// What: `liftAt` releases the pressed pointer at `point`.
// Why: a cancelled press must not become an up or a click, while a plain lift must click the row.
//
// In TS you'd write (pseudocode):
// ```ts
// function liftAt(rule, node, kind, point, downTime = 0, eventTime = 100) { ... }
// ```
private fun liftAt(
    rule: ComposeContentTestRule,
    node: SemanticsNodeInteraction,
    kind: PointerKind,
    point: Offset,
    downTime: Long = 0L,
    eventTime: Long = 100L,
) {
    when (kind) {
        // The two touch pointers lift their own ids.
        PointerKind.Finger, PointerKind.SecondFinger -> {
            node.performTouchInput { up(kind.touchPointerId) }
        }
        // The mouse releases its primary button.
        PointerKind.Mouse -> {
            node.performMouseInput { release(MouseButton.Primary) }
        }
        // The stylus leaves the glass with no button pressed.
        PointerKind.Stylus -> {
            dispatchStylus(rule, node, MotionEvent.ACTION_UP, point, downTime, eventTime, 0)
        }
    }
    flushChangedFrames(rule)
}

// What: `midpoint(from, to, step, steps)` returns the point a fraction of the way from `from` to `to`.
// Why: the drag must cross the touch slop gradually, as a finger moves, and not jump in one event.
//
// In TS you'd write (pseudocode):
// ```ts
// function midpoint(from, to, step, steps) { const f = step / steps; return new Offset(from.x + (to.x - from.x) * f, from.y + (to.y - from.y) * f); }
// ```
private fun midpoint(
    from: Offset,
    to: Offset,
    step: Int,
    steps: Int,
): Offset {
    // The fraction of the drag completed.
    val fraction = step.toFloat() / steps.toFloat()
    return Offset(
        from.x + (to.x - from.x) * fraction,
        from.y + (to.y - from.y) * fraction,
    )
}

// What: `dispatchStylus` sends one stylus MotionEvent to the Compose view at the row's local point.
// Why: Compose's test gestures always send finger or mouse tool types, so the stylus case needs a real stylus event.
//
// In TS you'd write (pseudocode):
// ```ts
// function dispatchStylus(rule, node, action, local, downTime, eventTime, buttons) { ... }
// ```
private fun dispatchStylus(
    rule: ComposeContentTestRule,
    node: SemanticsNodeInteraction,
    action: Int,
    local: Offset,
    downTime: Long,
    eventTime: Long,
    buttons: Int,
) {
    // The row's bounds in the test window.
    val bounds = node.fetchSemanticsNode().boundsInRoot
    // The absolute point in the Compose view.
    val x = bounds.left + local.x
    // The absolute y in the Compose view.
    val y = bounds.top + local.y
    // The Compose view that receives the Android event.
    val view = (rule.onRoot().fetchSemanticsNode().root as ViewRootForTest).view
    // Dispatch on the UI thread as Android would.
    val handled = rule.runOnUiThread {
        // The one pointer has the stylus tool type, so Compose reports PointerType.Stylus.
        val properties = arrayOf(
            MotionEvent.PointerProperties().apply {
                id = 0
                toolType = MotionEvent.TOOL_TYPE_STYLUS
            },
        )
        // Its coordinates carry contact pressure and size like a real stylus.
        val coordinates = arrayOf(
            MotionEvent.PointerCoords().apply {
                this.x = x
                this.y = y
                pressure = 1f
                size = 1f
            },
        )
        // The event carries the stylus tool type through its source and pointer properties.
        val event = MotionEvent.obtain(
            downTime,
            eventTime,
            action,
            1,
            properties,
            coordinates,
            0,
            buttons,
            1f,
            1f,
            0,
            0,
            InputDevice.SOURCE_STYLUS,
            0,
        )
        try {
            view.dispatchTouchEvent(event)
        } finally {
            event.recycle()
        }
    }
    if (!handled) {
        throw AssertionError("the stylus event at $x,$y was not delivered to the Compose view")
    }
}

// What: `checkScrollCancelsPress` drives one slow drag past the touch slop and checks Slint's cancel result.
// Why: exactly one cancel, pressed false, no click, no up and no timer opening are what a scrolling parent produces.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkScrollCancelsPress(rule, probe, kind) { ... }
// ```
private fun checkScrollCancelsPress(
    rule: ComposeContentTestRule,
    probe: TouchCancelProbe,
    kind: PointerKind,
) {
    // Start from a fresh generated screen with zeroed counters.
    probe.fresh()
    // The first row's touch area in this fresh screen.
    val node = probe.node()
    // The event time origin for the stylus events.
    val downTime = SystemClock.uptimeMillis()
    // Put the pointer down on the row and check the press arrived.
    pressAt(rule, node, kind, probe.from, downTime)
    assertEquals("$kind down count", 1, probe.downs())
    assertTrue("$kind pressed after down", probe.pressed())
    // Drag slowly past the slop, which makes the surrounding container scroll.
    dragTo(rule, node, kind, probe.from, probe.to, downTime)
    assertTrue("$kind container scrolled", probe.scrollOffset() > 0.5f)
    assertEquals("$kind cancel count after scroll", 1, probe.cancels())
    assertFalse("$kind pressed after cancel", probe.pressed())
    assertEquals("$kind clicks after cancel", 0, probe.clicks())
    assertEquals("$kind timer openings after cancel", 0, probe.opens())
    // Keep moving after the cancel: no second cancel arrives and pressed stays false.
    dragTo(rule, node, kind, probe.to, probe.further, downTime)
    assertEquals("$kind exactly one cancel", 1, probe.cancels())
    assertFalse("$kind pressed stays false", probe.pressed())
    assertEquals("$kind clicks after further movement", 0, probe.clicks())
    // Hold the cancelled pointer down past the 500 ms timer: the timer was stopped and opens nothing.
    rule.mainClock.advanceTimeBy(700L, ignoreFrameDuration = true)
    rule.waitForIdle()
    assertEquals("$kind timer never opens after cancel", 0, probe.opens())
    // Lift the pointer: the cancelled press sends no up and never clicks.
    liftAt(rule, node, kind, probe.further, downTime, downTime + 800L)
    assertEquals("$kind no up after cancel", 0, probe.ups())
    assertEquals("$kind no click after lift", 0, probe.clicks())
    assertEquals("$kind still exactly one cancel", 1, probe.cancels())
    assertFalse("$kind pressed stays false after lift", probe.pressed())
}

// What: `checkWithinSlopKeepsPressAndTimer` moves less than the touch slop and holds past the timer.
// Why: a press that stays inside the slop keeps its pressed property and its timer fires.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkWithinSlopKeepsPressAndTimer(rule, probe, kind) { ... }
// ```
private fun checkWithinSlopKeepsPressAndTimer(
    rule: ComposeContentTestRule,
    probe: TouchCancelProbe,
    kind: PointerKind,
) {
    // Start from a fresh generated screen.
    probe.fresh()
    // The first row's touch area in this fresh screen.
    val node = probe.node()
    // The event time origin for the stylus events.
    val downTime = SystemClock.uptimeMillis()
    // Put the pointer down on the row.
    pressAt(rule, node, kind, probe.from, downTime)
    // Move only two pixels, well inside the touch slop.
    val slight = if (probe.from.x == probe.to.x) {
        Offset(probe.from.x, probe.from.y - 2f)
    } else {
        Offset(probe.from.x - 2f, probe.from.y)
    }
    // Send the small move without letting the pointer lift.
    when (kind) {
        PointerKind.Finger, PointerKind.SecondFinger -> {
            node.performTouchInput {
                advanceEventTime(20L)
                moveTo(kind.touchPointerId, slight)
            }
        }
        PointerKind.Mouse -> {
            node.performMouseInput {
                advanceEventTime(20L)
                moveTo(slight)
            }
        }
        PointerKind.Stylus -> {
            dispatchStylus(rule, node, MotionEvent.ACTION_MOVE, slight, downTime, downTime + 20L, MotionEvent.BUTTON_PRIMARY)
        }
    }
    flushChangedFrames(rule)
    // The small move did not scroll or cancel the press.
    assertTrue("$kind press stays inside slop", probe.pressed())
    assertEquals("$kind no cancel inside slop", 0, probe.cancels())
    // Hold past the 500 ms timer while the pointer stays down.
    rule.mainClock.advanceTimeBy(700L, ignoreFrameDuration = true)
    rule.waitForIdle()
    assertEquals("$kind timer opens inside slop", 1, probe.opens())
    assertTrue("$kind pressed stays true for the timer", probe.pressed())
    assertEquals("$kind no cancel for the timer", 0, probe.cancels())
    // Lift the pointer to leave the screen clean.
    liftAt(rule, node, kind, slight, downTime, downTime + 800L)
}

// What: `checkLiftClicks` presses and lifts without moving and checks one click and no timer.
// Why: a plain tap must still click and must never open the long-press menu.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkLiftClicks(rule, probe, kind) { ... }
// ```
private fun checkLiftClicks(
    rule: ComposeContentTestRule,
    probe: TouchCancelProbe,
    kind: PointerKind,
) {
    // Start from a fresh generated screen.
    probe.fresh()
    // The first row's touch area in this fresh screen.
    val node = probe.node()
    // The event time origin for the stylus events.
    val downTime = SystemClock.uptimeMillis()
    // Put the pointer down and lift it again without moving.
    pressAt(rule, node, kind, probe.from, downTime)
    liftAt(rule, node, kind, probe.from, downTime, downTime + 40L)
    assertEquals("$kind one click", 1, probe.clicks())
    assertEquals("$kind one up", 1, probe.ups())
    assertEquals("$kind no cancel", 0, probe.cancels())
    assertEquals("$kind no timer", 0, probe.opens())
    assertFalse("$kind released press is false", probe.pressed())
}

// What: `GeneratedTouchCancelTest` checks scrolling cancels, slop and lift behavior on every container and pointer.
// Why: a generated touch area must cancel as Slint's TouchArea does inside a list, a Flickable and a sideways pane.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h400dp-mdpi")
class GeneratedTouchCancelTest {
    // What: `rule` hosts each generated screen and drives its real pointer events and clock.
    // Why: scroll slop, cancels, timers and clicks come from the real Compose renderer.
    @get:Rule
    val rule = createComposeRule()

    // What: `checkEveryPointer` runs the scroll, slop and lift checks for each of the four pointers.
    // Why: a finger, a second finger, a mouse drag and a stylus share the same cancel contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function checkEveryPointer(probe: TouchCancelProbe) { for (const kind of PointerKind) { checkScrollCancelsPress(...); checkWithinSlopKeepsPressAndTimer(...); checkLiftClicks(...); } }
    // ```
    private fun checkEveryPointer(probe: TouchCancelProbe) {
        // Every pointer kind this container scrolls with takes its turn on a fresh screen.
        for (kind in probe.kinds) {
            checkScrollCancelsPress(rule, probe, kind)
            checkWithinSlopKeepsPressAndTimer(rule, probe, kind)
            checkLiftClicks(rule, probe, kind)
        }
    }

    // What: `generatedListViewCancelsAPressThatBecomesAScroll` drives the generated ListView with every pointer.
    // Why: a row in a generated ListView must receive Slint's cancel instead of opening its long-press menu.
    @Test
    fun generatedListViewCancelsAPressThatBecomesAScroll() {
        // The generated list state that the current screen draws.
        var state: TouchCancelListState? = null
        // The screen to draw; replacing it gives each scenario fresh state.
        val screen = mutableStateOf<(@Composable () -> Unit)?>(null)
        // A changing key gives every scenario its own remembered states.
        val generation = mutableStateOf(0)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                key(generation.value) {
                    screen.value?.invoke()
                }
            }
        }
        // The probe over the generated list window.
        val probe = TouchCancelProbe(
            fresh = {
                val next = TouchCancelListState()
                state = next
                rule.mainClock.autoAdvance = true
                rule.runOnIdle {
                    generation.value += 1
                    screen.value = { TouchCancelList(next) }
                }
                rule.waitForIdle()
                rule.mainClock.autoAdvance = false
            },
            node = { rule.onAllNodesWithTag("row-touch", useUnmergedTree = true)[0] },
            downs = { state?.downs?.value ?: 0 },
            cancels = { state?.cancels?.value ?: 0 },
            ups = { state?.ups?.value ?: 0 },
            clicks = { state?.clicks?.value ?: 0 },
            opens = { state?.opens?.value ?: 0 },
            pressed = { state?.rowPressed?.value ?: false },
            scrollOffset = { state?.scrollOffset?.value ?: 0f },
            from = Offset(120f, 64f),
            to = Offset(120f, 24f),
            further = Offset(120f, 4f),
            kinds = listOf(PointerKind.Finger, PointerKind.SecondFinger, PointerKind.Stylus),
        )
        checkEveryPointer(probe)
    }

    // What: `generatedFlickableCancelsAPressThatBecomesAScroll` drives the generated vertical Flickable.
    // Why: a row inside a generated Flickable must cancel its press when the Flickable scrolls.
    @Test
    fun generatedFlickableCancelsAPressThatBecomesAScroll() {
        // The generated Flickable state that the current screen draws.
        var state: TouchCancelFlickableState? = null
        // The screen to draw; replacing it gives each scenario fresh state.
        val screen = mutableStateOf<(@Composable () -> Unit)?>(null)
        // A changing key gives every scenario its own remembered states.
        val generation = mutableStateOf(0)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                key(generation.value) {
                    screen.value?.invoke()
                }
            }
        }
        // The probe over the generated vertical Flickable window.
        val probe = TouchCancelProbe(
            fresh = {
                val next = TouchCancelFlickableState()
                state = next
                rule.mainClock.autoAdvance = true
                rule.runOnIdle {
                    generation.value += 1
                    screen.value = { TouchCancelFlickable(next) }
                }
                rule.waitForIdle()
                rule.mainClock.autoAdvance = false
            },
            node = { rule.onAllNodesWithTag("row-touch", useUnmergedTree = true)[0] },
            downs = { state?.downs?.value ?: 0 },
            cancels = { state?.cancels?.value ?: 0 },
            ups = { state?.ups?.value ?: 0 },
            clicks = { state?.clicks?.value ?: 0 },
            opens = { state?.opens?.value ?: 0 },
            pressed = { state?.rowPressed?.value ?: false },
            scrollOffset = { state?.scrollOffset?.value ?: 0f },
            from = Offset(120f, 64f),
            to = Offset(120f, 24f),
            further = Offset(120f, 4f),
        )
        checkEveryPointer(probe)
    }

    // What: `generatedHorizontalPaneCancelsAPressThatBecomesAScroll` drives the sideways scrolling Flickable.
    // Why: a sideways parent scroll must cancel the row press too, as Slint's Flickable does on either axis.
    @Test
    fun generatedHorizontalPaneCancelsAPressThatBecomesAScroll() {
        // The generated sideways Flickable state that the current screen draws.
        var state: TouchCancelHorizontalState? = null
        // The screen to draw; replacing it gives each scenario fresh state.
        val screen = mutableStateOf<(@Composable () -> Unit)?>(null)
        // A changing key gives every scenario its own remembered states.
        val generation = mutableStateOf(0)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                key(generation.value) {
                    screen.value?.invoke()
                }
            }
        }
        // The probe over the generated sideways Flickable window.
        val probe = TouchCancelProbe(
            fresh = {
                val next = TouchCancelHorizontalState()
                state = next
                rule.mainClock.autoAdvance = true
                rule.runOnIdle {
                    generation.value += 1
                    screen.value = { TouchCancelHorizontal(next) }
                }
                rule.waitForIdle()
                rule.mainClock.autoAdvance = false
            },
            node = { rule.onAllNodesWithTag("row-touch", useUnmergedTree = true)[0] },
            downs = { state?.downs?.value ?: 0 },
            cancels = { state?.cancels?.value ?: 0 },
            ups = { state?.ups?.value ?: 0 },
            clicks = { state?.clicks?.value ?: 0 },
            opens = { state?.opens?.value ?: 0 },
            pressed = { state?.rowPressed?.value ?: false },
            scrollOffset = { state?.scrollOffset?.value ?: 0f },
            from = Offset(200f, 36f),
            to = Offset(100f, 36f),
            further = Offset(20f, 36f),
        )
        checkEveryPointer(probe)
    }

    // What: `handWrittenLazyColumnCancelsAPressThatBecomesAScroll` wraps the generated row in a hand-written list.
    // Why: the Android song list draws the generated row in its own LazyColumn, which must cancel the press too.
    @Test
    fun handWrittenLazyColumnCancelsAPressThatBecomesAScroll() {
        // The row states that the current hand-written list draws.
        var rows: List<TouchCancelRowState>? = null
        // The recorder the current row callbacks report into.
        var recorder: TouchCancelRecorder? = null
        // The current hand-written list's scroll state, for its real offset.
        var listState: LazyListState? = null
        // The screen to draw; replacing it gives each scenario fresh state.
        val screen = mutableStateOf<(@Composable () -> Unit)?>(null)
        // A changing key gives every scenario its own remembered states.
        val generation = mutableStateOf(0)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                key(generation.value) {
                    screen.value?.invoke()
                }
            }
        }
        // The probe over the hand-written LazyColumn and its generated row.
        val probe = TouchCancelProbe(
            fresh = {
                val nextRecorder = TouchCancelRecorder()
                val nextRows = List(6) { index ->
                    TouchCancelRowState().apply {
                        label.set("Row ${index + 1}")
                        down.f = { nextRecorder.downs += 1 }
                        cancel.f = { nextRecorder.cancels += 1 }
                        up.f = { nextRecorder.ups += 1 }
                        click.f = { nextRecorder.clicks += 1 }
                        open.f = { nextRecorder.opens += 1 }
                        pressedChanged.f = { value -> nextRecorder.pressed = value }
                    }
                }
                recorder = nextRecorder
                rows = nextRows
                rule.mainClock.autoAdvance = true
                rule.runOnIdle {
                    generation.value += 1
                    screen.value = {
                        key(nextRows) {
                            val currentListState = rememberLazyListState()
                            listState = currentListState
                            LazyColumn(
                                modifier = Modifier.requiredSize(240.dp, 240.dp),
                                state = currentListState,
                            ) {
                                items(count = nextRows.size) { index ->
                                    TouchCancelRow(nextRows[index], Modifier.fillMaxWidth())
                                }
                            }
                        }
                    }
                }
                rule.waitForIdle()
                rule.mainClock.autoAdvance = false
            },
            node = { rule.onAllNodesWithTag("row-touch", useUnmergedTree = true)[0] },
            downs = { recorder?.downs ?: 0 },
            cancels = { recorder?.cancels ?: 0 },
            ups = { recorder?.ups ?: 0 },
            clicks = { recorder?.clicks ?: 0 },
            opens = { recorder?.opens ?: 0 },
            pressed = { recorder?.pressed ?: false },
            scrollOffset = {
                listState?.let { state ->
                    state.firstVisibleItemIndex * 72f + state.firstVisibleItemScrollOffset / rule.density.density
                } ?: 0f
            },
            from = Offset(120f, 64f),
            to = Offset(120f, 24f),
            further = Offset(120f, 4f),
            kinds = listOf(PointerKind.Finger, PointerKind.SecondFinger, PointerKind.Stylus),
        )
        checkEveryPointer(probe)
    }

    // What: `sliderDragInsideTheScrollingPageIsNotCancelled` drags the generated volume slider sideways in Settings.
    // Why: the page's Flickable scrolls around the slider, and it must not cancel a drag the slider itself takes.
    @Test
    fun sliderDragInsideTheScrollingPageIsNotCancelled() {
        // The generated Settings page state with enough rows that the page scrolls at this height.
        val state = SettingsPageState().apply {
            rows.set(
                List(2) { index ->
                    S_SettingsTemplateRow(
                        icon = if (index % 2 == 0) "queue_music" else "play_circle",
                        label = "Folder ${index + 1}",
                        line = "3:20 -1.0 dBTP",
                    )
                },
            )
            autoPlayText.set("Select first, then Play")
            textSizeSummary.set("20, 20, 14, 14")
            textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
            memorySummary.set("Automatic")
            appVolumePercent.set(100)
            volumeText.set("100%")
        }
        // The percentages the slider reported while the drag moved.
        val changed = ArrayList<Int>()
        // The percentages the slider committed when the drag ended.
        val committed = ArrayList<Int>()
        state.volumeChanged.f = { value -> changed.add(value) }
        state.volumeCommitted.f = { value -> committed.add(value) }
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(Modifier.requiredSize(411.dp, 600.dp)) {
                        SettingsPage(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        // The volume slider node by its spoken name.
        val slider = rule.onNodeWithContentDescription("Volume")
        // Its drawn bounds in the page.
        val bounds = slider.fetchSemanticsNode().boundsInRoot
        // The slider's height in pixels, to drag across its middle.
        val middleY = bounds.height / 2f
        // A slow horizontal drag from near the left end to near the right end.
        slider.performTouchInput {
            down(Offset(bounds.width * 0.1f, middleY))
            for (step in 1..20) {
                advanceEventTime(20L)
                moveTo(Offset(bounds.width * (0.1f + 0.8f * step / 20f), middleY))
            }
            up()
        }
        rule.waitForIdle()
        // The drag moved the volume through many percentages and committed a high value.
        assertTrue("the slider reported several percentages, got $changed", changed.size > 5)
        assertTrue("the slider committed before the right end, got $committed", committed.isNotEmpty() && committed.last() > 70)
        assertEquals("the page itself did not scroll vertically", 0f, state.bodyFlick.contentY.value, 0.5f)
    }
}

// What: `TouchCancelRecorder` holds one hand-written-list scenario's callbacks.
// Why: the generated row reports its press, cancel, up, click, timer and pressed changes into plain fields.
private class TouchCancelRecorder {
    // Count of pointer downs on the row.
    var downs: Int = 0
    // Count of pointer cancels on the row.
    var cancels: Int = 0
    // Count of pointer ups on the row.
    var ups: Int = 0
    // Count of clicks on the row.
    var clicks: Int = 0
    // Count of timer openings on the row.
    var opens: Int = 0
    // Whether the row's generated pressed property is true now.
    var pressed: Boolean = false
}
