// What: this file connects generated `TouchArea` and `FocusScope` state properties to the real touch and focus
// support in `SlintTouchInput.kt`, `SlintFocusScope.kt`, `SlintFocusHost.kt` and `SlintKeyEvents.kt`.
// Why: generated bindings read `Prop`s and write handler lambdas, while the support keeps Compose state and receives
// Slint's key and pointer event records, so one wrapper each converts between the two and draws the support view.
package screensonce.runtime

// What: `import androidx.compose.foundation.layout.Box` holds the authored box around a touch target.
// Why: the touch target can grow to 48 dp around a smaller picture while the authored box keeps its size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box

// What: `import androidx.compose.foundation.layout.fillMaxSize` makes the authored box fill its parent.
// Why: Slint's TouchArea and FocusScope expand to the box their parent gave them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What: `import androidx.compose.runtime.Composable` marks the generated support view functions.
// Why: generated screens call these view functions from their composable tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.DisposableEffect` runs when a focus scope leaves composition.
// Why: a scope that is removed must no longer report itself as attached.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DisposableEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.DisposableEffect

// What: `import androidx.compose.runtime.SideEffect` runs after composition commits.
// Why: bound properties must reach the support state without writing Compose state during composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SideEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect

// What: `import androidx.compose.ui.Modifier` carries the element's opacity, semantics and test tag.
// Why: generated screens place and tag the support view through its modifier argument.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.graphics.graphicsLayer` applies the authored opacity in the draw phase.
// Why: reading the opacity Prop there lets an animated opacity change without recomposing the view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { graphicsLayer } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.graphicsLayer

// What: `class SlintTouchAreaElementState` holds one generated TouchArea's written properties, callbacks and its
// real touch support state.
// Why: generated bindings and handlers use `Prop` and `Cb` fields while `SlintTouchArea` takes `SlintTouchAreaState`.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTouchAreaElementState extends ItemState {
//   runtime = new SlintTouchAreaState();
//   enabled = new Prop(true); pressed = new Prop(false); ...;
//   clicked = new Cb(); moved = new Cb(); pointerEvent = new Cb(); scrollEvent = new Cb();
// }
// ```
open class SlintTouchAreaElementState : ItemState() {
    // What: `internal val runtime` is the real touch support state `SlintTouchArea` drives.
    // Why: pointer, wheel, hover and press events are shared with the support's hit target and scroll container.
    internal val runtime = SlintTouchAreaState()

    // Whether the area accepts touches, passed to the support state before it handles an event.
    val enabled = Prop(true)
    // Whether the area is currently held down, filled from the support state's pressed result.
    val pressed = Prop(false)
    // Whether a pointer is hovering over the area, filled from the support state's hover result.
    val hasHover = Prop(false)
    // The pointer cursor shown over the area, passed to the support state after mapping its enum.
    val mouseCursor = Prop(MouseCursor.Default)
    // The pointer's x inside the area in logical pixels, filled before a callback reads it.
    val mouseX = Prop(0f)
    // The pointer's y inside the area in logical pixels, filled before a callback reads it.
    val mouseY = Prop(0f)
    // The pointer's x when the last primary press began, filled before a callback reads it.
    val pressedX = Prop(0f)
    // The pointer's y when the last primary press began, filled before a callback reads it.
    val pressedY = Prop(0f)
    // Fires on a click, after the release stayed inside the target and no parent scroll took the drag.
    val clicked = Cb<() -> Unit>()
    // Fires on each pointer move while a button or finger is held.
    val moved = Cb<() -> Unit>()
    // Fires for every pointer down, move, up and cancel.
    val pointerEvent = Cb<(SlintPointerEvent) -> Unit>()
    // Fires for a wheel event and answers whether it was accepted before the parent scrolls.
    val scrollEvent = Cb<(SlintPointerScrollEvent) -> EventResult>()

    // What: `init` connects the support state's callbacks to this state's generated handlers and result properties.
    // Why: generated screens assign only the handler fields, while the support calls its own callback properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // constructor() {
    //   runtime.clicked = () => { syncOutputs(); clicked.f?.(); };
    //   runtime.scrollEvent = (e) => toSlintResult(scrollEvent.f?.(e) ?? Reject);
    //   runtime.pressedChanged = () => { if (pressed.value !== runtime.pressed) pressed.set(runtime.pressed); };
    // }
    // ```
    init {
        // A click copies the latest pointer results before the written handler reads them.
        runtime.clicked = {
            syncTouchOutputs()
            clicked.f?.invoke()
        }
        // A drag move copies the latest pointer results before the written handler reads them.
        runtime.moved = {
            syncTouchOutputs()
            moved.f?.invoke()
        }
        // Every pointer event copies the latest results before the written handler reads them.
        runtime.pointerEvent = { event ->
            syncTouchOutputs()
            pointerEvent.f?.invoke(event)
        }
        // A wheel event converts the written handler's result to the support's result enum.
        runtime.scrollEvent = { event ->
            syncTouchOutputs()
            val result = scrollEvent.f?.invoke(event) ?: EventResult.Reject
            slintEventResultOf(result)
        }
        // A pressed flip reaches the generated property before any queued changed callback sees it.
        runtime.pressedChanged = {
            if (pressed.value != runtime.pressed) {
                pressed.set(runtime.pressed)
            }
        }
        // A hover flip reaches the generated property before any queued changed callback sees it.
        runtime.hasHoverChanged = {
            if (hasHover.value != runtime.hasHover) {
                hasHover.set(runtime.hasHover)
            }
        }
    }

    // What: `syncTouchOutputs()` copies the pointer coordinates and window place from the support state.
    // Why: a written handler reads `self.mouse-x`, `self.pressed-y` and `self.absolute-position` during its call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function syncTouchOutputs() { mouseX.set(runtime.mouseX); ...; absoluteY.set(runtime.absoluteY); }
    // ```
    private fun syncTouchOutputs() {
        // The pointer's horizontal place inside the area.
        if (mouseX.value != runtime.mouseX) mouseX.set(runtime.mouseX)
        // The pointer's vertical place inside the area.
        if (mouseY.value != runtime.mouseY) mouseY.set(runtime.mouseY)
        // The pointer's horizontal place at the last primary press.
        if (pressedX.value != runtime.pressedX) pressedX.set(runtime.pressedX)
        // The pointer's vertical place at the last primary press.
        if (pressedY.value != runtime.pressedY) pressedY.set(runtime.pressedY)
        // The area's left edge in the window.
        if (absoluteX.value != runtime.absoluteX) absoluteX.set(runtime.absoluteX)
        // The area's top edge in the window.
        if (absoluteY.value != runtime.absoluteY) absoluteY.set(runtime.absoluteY)
    }
}

// What: `@Composable fun SlintTouchAreaElement(state, modifier, content)` draws one generated TouchArea through the
// real touch support.
// Why: generated screens call it for each TouchArea element and bind its state and callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintTouchAreaElement(state, modifier = Modifier, content = {}) {
//   if (!state.visible.value) return;
//   SideEffect(() => { sync enabled and cursor into state.runtime; });
//   Box(Modifier.fillMaxSize().slintAssignedSize(state)) {
//     SlintTouchArea(state.runtime, Modifier.graphicsLayer{...}.slintSemantics(state, fallback).slintTestTag(state), content);
//   }
// }
// ```
@Composable
fun SlintTouchAreaElement(
    // The TouchArea's written properties, callbacks and real support state.
    state: SlintTouchAreaElementState,
    // Caller modifiers applied outside the authored box.
    modifier: Modifier = Modifier,
    // Any authored child, such as a tooltip.
    content: @Composable () -> Unit = { },
) {
    // A hidden touch area keeps its space but draws nothing and answers nothing.
    if (!state.visible.value) {
        return
    }
    // Read every input property here so a change recomposes this view and refreshes the support state.
    val enabledNow = state.enabled.value
    val cursorNow = state.mouseCursor.value
    // After composition commits, copy the bound inputs into the support state without writing state during composition.
    SideEffect {
        if (state.runtime.enabled != enabledNow) {
            state.runtime.enabled = enabledNow
        }
        // Slint and the touch support declare different cursor enums; the support one is written.
        val mappedCursor = slintMouseCursorOf(cursorNow)
        if (state.runtime.mouseCursor != mappedCursor) {
            state.runtime.mouseCursor = mappedCursor
        }
    }
    // Authored semantics when the source gave this touch area a role, name, state or action.
    val semantics = if (state.hasAccessibleSemantics()) {
        Modifier.slintSemantics(state, fallbackAction = { state.clicked.f?.invoke() })
    } else {
        Modifier
    }
    // The authored box keeps the size the parent placed; the support's target inside it may grow to 48 dp.
    Box(
        modifier = modifier
            .fillMaxSize()
            .slintAssignedSize(state),
    ) {
        // Draw the real touch target over the authored box with opacity, semantics and the written test tag.
        SlintTouchArea(
            state = state.runtime,
            modifier = Modifier
                .graphicsLayer { alpha = state.opacity.value }
                .then(semantics)
                .slintTestTag(state),
            content = content,
        )
    }
}

// What: `class SlintFocusScopeElementState` holds one generated FocusScope's properties, callbacks and its real focus
// support state.
// Why: generated bindings and handlers use `Prop` and `Cb` fields while `SlintFocusScope` takes a
// `SlintFocusScopeState`.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFocusScopeElementState extends ItemState {
//   runtime = new SlintFocusScopeState();
//   enabled = new Prop(true); focusOnClick = new Prop(true); ...; hasFocus = new Prop(false);
//   keyPressed = new Cb(); focusGained = new Cb(); ...;
// }
// ```
open class SlintFocusScopeElementState : ItemState() {
    // What: `internal val runtime` is the real focus support state `SlintFocusScope` drives.
    // Why: a scope's place in the host, its key chain and its Compose focus requester live in the support state.
    internal val runtime = SlintFocusScopeState()

    // Whether the scope accepts focus, passed to the support state before it handles a focus request.
    val enabled = Prop(true)
    // Whether a press over the scope moves focus here, passed to the support state before it handles a press.
    val focusOnClick = Prop(true)
    // Whether Tab visits the scope, passed to the support state before it walks Tab order.
    val focusOnTabNavigation = Prop(true)
    // Whether the scope holds keyboard focus, filled from the support state's focus callback.
    val hasFocus = Prop(false)
    // Fires on capture-key-pressed before normal key delivery.
    val captureKeyPressed = Cb<(KeyEvent) -> EventResult>()
    // Fires on capture-key-released before normal key release delivery.
    val captureKeyReleased = Cb<(KeyEvent) -> EventResult>()
    // Fires on key-pressed for the focused scope and its ancestors when it is focused or an ancestor is.
    val keyPressed = Cb<(KeyEvent) -> EventResult>()
    // Fires on key-released for the focused scope and its ancestors.
    val keyReleased = Cb<(KeyEvent) -> EventResult>()
    // Fires whenever focus is gained or lost, before the gain or loss callback.
    val focusChangedEvent = Cb<(SlintFocusReason) -> Unit>()
    // Fires when focus is gained, with the reason the player reports.
    val focusGained = Cb<(SlintFocusReason) -> Unit>()
    // Fires when focus is lost, with the reason the player reports.
    val focusLost = Cb<(SlintFocusReason) -> Unit>()
    // Whether the scope's composable is attached to a composition's focus requester.
    internal var attached: Boolean = false
    // Whether an init callback asked for focus before the first composition existed.
    internal var pendingFocus: Boolean = false
    // Whether an init callback asked to clear focus before the first composition existed.
    internal var pendingClearFocus: Boolean = false

    // What: `init` connects the support state's callbacks to this state's generated handlers.
    // Why: generated screens assign only the handler fields, while the support calls its own callback properties with
    // Slint's key event and event result types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // constructor() {
    //   runtime.keyPressed = (e) => toSlintResult(keyPressed.f?.(fromSlintKeyEvent(e)) ?? Reject);
    //   runtime.focusChangedEvent = (reason) => { hasFocus.set(runtime.hasFocus); focusChangedEvent.f?.(reason); };
    // }
    // ```
    init {
        // A capture key press converts the support's key event into the generated one and its answer back.
        runtime.captureKeyPressed = { event ->
            val answer = captureKeyPressed.f?.invoke(keyEventOf(event)) ?: EventResult.Reject
            slintEventResultOf(answer)
        }
        // A capture key release converts the support's key event into the generated one and its answer back.
        runtime.captureKeyReleased = { event ->
            val answer = captureKeyReleased.f?.invoke(keyEventOf(event)) ?: EventResult.Reject
            slintEventResultOf(answer)
        }
        // A key press converts the support's key event into the generated one and its answer back.
        runtime.keyPressed = { event ->
            val answer = keyPressed.f?.invoke(keyEventOf(event)) ?: EventResult.Reject
            slintEventResultOf(answer)
        }
        // A key release converts the support's key event into the generated one and its answer back.
        runtime.keyReleased = { event ->
            val answer = keyReleased.f?.invoke(keyEventOf(event)) ?: EventResult.Reject
            slintEventResultOf(answer)
        }
        // A focus change copies the support state's has-focus before the written changed handler runs.
        runtime.focusChangedEvent = { reason ->
            if (hasFocus.value != runtime.hasFocus) {
                hasFocus.set(runtime.hasFocus)
            }
            focusChangedEvent.f?.invoke(reason)
        }
        // A gained focus reaches the written gain callback with Slint's reason.
        runtime.focusGained = { reason ->
            focusGained.f?.invoke(reason)
        }
        // A lost focus reaches the written loss callback with Slint's reason.
        runtime.focusLost = { reason ->
            focusLost.f?.invoke(reason)
        }
    }

    // What: `override fun focus()` sends focus to this scope or its forward-focus target.
    // Why: a written `.focus()` call may run in init before composition or in a handler after it.
    override fun focus() {
        // Copy a bound forward-focus target into the support state first.
        syncForwardFocus()
        if (attached) {
            runtime.focus()
        } else {
            pendingFocus = true
        }
    }

    // What: `override fun clearFocus()` clears focus from this scope, or its forward-focus target.
    // Why: a written `.clear-focus()` call must clear only when the named scope holds the focus.
    override fun clearFocus() {
        // Copy a bound forward-focus target into the support state first.
        syncForwardFocus()
        if (attached) {
            runtime.clearFocus()
        } else {
            pendingClearFocus = true
        }
    }

    // What: `syncForwardFocus()` copies the written forward-focus Prop into the support state.
    // Why: the support follows forward-focus itself when `focus()` walks its scope chain.
    internal fun syncForwardFocus() {
        // The written target is either one generated scope wrapper or the support state itself.
        val target = when (val written = forwardFocus.value) {
            is SlintFocusScopeElementState -> written.runtime
            is SlintFocusScopeState -> written
            else -> null
        }
        if (runtime.forwardFocus !== target) {
            runtime.forwardFocus = target
        }
    }
}

// What: `@Composable fun SlintFocusScopeElement(state, orderPath, modifier, content)` draws one generated FocusScope
// through the real focus support.
// Why: generated screens call it for each FocusScope element or component root and bind its state and callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintFocusScopeElement(state, orderPath = null, modifier = Modifier, content = {}) {
//   if (!state.visible.value) return;
//   SideEffect(() => { sync inputs; if (pendingFocus) runtime.focus(); });
//   SlintFocusScope(state.runtime, modifier..., orderPath, content);
// }
// ```
@Composable
fun SlintFocusScopeElement(
    // The FocusScope's written properties, callbacks and real support state.
    state: SlintFocusScopeElementState,
    // Declaration-order path in the file, so Tab order holds across if and for rows; null falls back to composition order.
    orderPath: List<Int>? = null,
    // Semantics, tags and caller modifiers applied to the focusable node.
    modifier: Modifier = Modifier,
    // The scope's authored children.
    content: @Composable () -> Unit = { },
) {
    // A hidden focus scope draws nothing and takes no focus.
    if (!state.visible.value) {
        return
    }
    // Read every input property here so a change recomposes this view and refreshes the support state.
    val enabledNow = state.enabled.value
    val focusOnClickNow = state.focusOnClick.value
    val focusOnTabNow = state.focusOnTabNavigation.value
    val forwardNow = state.forwardFocus.value
    // After composition commits, copy the bound inputs and run a focus request queued in init.
    SideEffect {
        state.attached = true
        if (state.runtime.enabled != enabledNow) {
            state.runtime.enabled = enabledNow
        }
        if (state.runtime.focusOnClick != focusOnClickNow) {
            state.runtime.focusOnClick = focusOnClickNow
        }
        if (state.runtime.focusOnTabNavigation != focusOnTabNow) {
            state.runtime.focusOnTabNavigation = focusOnTabNow
        }
        // Copy the written forward-focus target into the support state's own field.
        val target = when (val written = forwardNow) {
            is SlintFocusScopeElementState -> written.runtime
            is SlintFocusScopeState -> written
            else -> null
        }
        if (state.runtime.forwardFocus !== target) {
            state.runtime.forwardFocus = target
        }
        // A focus request from init runs once the requester is attached to the composition.
        if (state.pendingFocus) {
            state.pendingFocus = false
            state.runtime.focus()
        }
        // A clear request from init runs after the first composition too.
        if (state.pendingClearFocus) {
            state.pendingClearFocus = false
            state.runtime.clearFocus()
        }
    }
    // Once the scope leaves composition, a later focus call queues until it is drawn again.
    DisposableEffect(state.runtime) {
        onDispose {
            state.attached = false
        }
    }
    // The authored accessibility rides on the same node that receives focus.
    val semantics = Modifier.slintSemantics(state)
    // Draw the real focus scope with opacity, assigned size, semantics and the written test tag.
    SlintFocusScope(
        state = state.runtime,
        modifier = modifier
            .graphicsLayer { alpha = state.opacity.value }
            .slintAssignedSize(state)
            .then(semantics)
            .slintTestTag(state),
        orderPath = orderPath,
        content = content,
    )
}

// What: `slintMouseCursorOf(cursor)` maps a generated MouseCursor enum value to the touch support's cursor enum.
// Why: the support pointer node reads `SlintMouseCursor`, while generated expressions name `MouseCursor`.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintMouseCursorOf(cursor: MouseCursor): SlintMouseCursor { return ({ Pointer: Pointer, Text: Text, Crosshair: Crosshair, Grab: Grab, Grabbing: Grabbing, NotAllowed: NotAllowed, None: None })[cursor] ?? Default; }
// ```
private fun slintMouseCursorOf(cursor: MouseCursor): SlintMouseCursor = when (cursor) {
    // A hand pointer over a button or link.
    MouseCursor.Pointer -> SlintMouseCursor.Pointer
    // An I-beam over text.
    MouseCursor.Text -> SlintMouseCursor.Text
    // A crosshair over a drawing surface.
    MouseCursor.Crosshair -> SlintMouseCursor.Crosshair
    // An open hand over a draggable handle.
    MouseCursor.Grab -> SlintMouseCursor.Grab
    // A closed hand while dragging.
    MouseCursor.Grabbing -> SlintMouseCursor.Grabbing
    // A forbidden action cursor.
    MouseCursor.NotAllowed -> SlintMouseCursor.NotAllowed
    // No cursor at all.
    MouseCursor.None -> SlintMouseCursor.None
    // Every other cursor falls back to the normal arrow.
    else -> SlintMouseCursor.Default
}

// What: `slintEventResultOf(result)` converts a generated EventResult answer into the focus and touch support's answer.
// Why: the merged text field support declares `EventResult`, while focus scopes and touch areas read `SlintEventResult`.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintEventResultOf(result: EventResult): SlintEventResult { return result === EventResult.Accept ? SlintEventResult.Accept : SlintEventResult.Reject; }
// ```
private fun slintEventResultOf(result: EventResult): SlintEventResult =
    if (result == EventResult.Accept) SlintEventResult.Accept else SlintEventResult.Reject

// What: `keyEventOf(event)` converts the support state's key event into the generated KeyEvent record.
// Why: generated focus handlers take the text field support's `KeyEvent` record with `text`, `modifiers` and `repeat`.
//
// In TS you'd write (pseudocode):
// ```ts
// function keyEventOf(event: SlintKeyEvent): KeyEvent { return new KeyEvent(event.text, new KeyboardModifiers(event.modifiers.alt, event.modifiers.control, event.modifiers.shift, event.modifiers.meta), event.repeat); }
// ```
private fun keyEventOf(event: SlintKeyEvent): KeyEvent = KeyEvent(
    text = event.text,
    modifiers = KeyboardModifiers(
        alt = event.modifiers.alt,
        control = event.modifiers.control,
        shift = event.modifiers.shift,
        meta = event.modifiers.meta,
    ),
    repeat = event.repeat,
)
