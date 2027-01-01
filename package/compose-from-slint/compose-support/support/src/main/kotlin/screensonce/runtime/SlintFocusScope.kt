// What: the Compose FocusScope support: has-focus, enabled, focus-on-click, focus-on-tab-navigation, key callbacks,
// focus reasons, focus() and clear-focus(), plus a click that moves focus only when the scope takes clicks.
// Why: a shared `.slint` screen focuses stops, reports focus reasons and routes keys as Slint's FocusScope does.
package screensonce.runtime

// What: `androidx.compose.foundation.gestures.awaitEachGesture`, `awaitFirstDown` and `consume` read a press for focus-on-click.
// Why: a press that no child accepted focuses a FocusScope whose focus-on-click is true, as Slint does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { awaitEachGesture, awaitFirstDown } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
// What: `androidx.compose.foundation.layout.Box` and `fillMaxSize` hold the scope's content and size its click area.
// Why: a Slint FocusScope with no written size fills its parent and receives a press over its whole area.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
// What: `androidx.compose.runtime` holds Compose state, effects and remembered values.
// Why: has-focus and the written properties are Compose state, while the requester and host stay across frames.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, DisposableEffect, getValue, mutableStateOf, remember, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` carries the focus target, requester, properties and pointer input.
// Why: one scope node can be focused, moved by Tab, clicked and receive keys.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.focus` holds FocusManager, FocusRequester and focus modifiers.
// Why: Slint's focus() and clear-focus() call the Compose focus system, and focusProperties refuses focus when disabled.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusManager, FocusRequester, focusProperties, focusRequester, onFocusChanged } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
// What: `androidx.compose.foundation.focusable` makes the scope a keyboard focus target.
// Why: Slint's FocusScope receives focus from Tab, a click and focus().
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `androidx.compose.ui.input.pointer.pointerInput` handles a press that moves focus on click.
// Why: Slint's FocusScope with focus-on-click takes focus from an unclaimed press.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.pointerInput
// What: `androidx.compose.ui.input.key.onPreviewKeyEvent` lets the root FocusScope carry the host's key handler.
// Why: a screen whose outermost element is a FocusScope needs no explicit host around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onPreviewKeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.onPreviewKeyEvent
// What: `androidx.compose.ui.platform.LocalFocusManager` gives the scope the Compose focus manager for clear-focus().
// Why: clear-focus() clears focus from the window through Compose's manager.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalFocusManager } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalFocusManager

// What: `enum class SlintFocusReason` is Slint's FocusReason.
// Why: focus-gained and focus-lost callbacks receive the reason the player inspects.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintFocusReason { Programmatic, TabNavigation, PointerClick, PopupActivation, WindowActivation }
// ```
enum class SlintFocusReason {
    // A programmatic focus() or clear-focus() call.
    Programmatic,
    // Tab or Shift+Tab navigation.
    TabNavigation,
    // A pointer click.
    PointerClick,
    // A popup.
    PopupActivation,
    // The window became active.
    WindowActivation,
}

// What: `class SlintFocusScopeState` holds one FocusScope's properties, focus state, callbacks, requester and place in the host.
// Why: generated screens bind these fields and callbacks to the FocusScope element.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFocusScopeState {
//   enabled = true; focusOnClick = true; focusOnTabNavigation = true; hasFocus = false;
//   forwardFocus: SlintFocusScopeState | null = null;
//   keyPressed?: (event) => SlintEventResult; captureKeyPressed?: ...; ...
//   focus(): void; clearFocus(): void;
// }
// ```
class SlintFocusScopeState {
    // Whether the scope accepts focus.
    var enabled: Boolean by mutableStateOf(true)
    // Whether a press over the scope moves focus here.
    var focusOnClick: Boolean by mutableStateOf(true)
    // Whether Tab visits the scope.
    var focusOnTabNavigation: Boolean by mutableStateOf(true)
    // Whether the scope currently holds keyboard focus.
    var hasFocus: Boolean by mutableStateOf(false)
    // A target that receives this scope's focus() call, from forward-focus.
    var forwardFocus: SlintFocusScopeState? = null
    // Fired on capture-key-pressed before normal key delivery.
    var captureKeyPressed: ((SlintKeyEvent) -> SlintEventResult)? = null
    // Fired on capture-key-released before normal key release delivery.
    var captureKeyReleased: ((SlintKeyEvent) -> SlintEventResult)? = null
    // Fired on key-pressed for the focused scope and its ancestors when it is focused or an ancestor is.
    var keyPressed: ((SlintKeyEvent) -> SlintEventResult)? = null
    // Fired on key-released for the focused scope and its ancestors.
    var keyReleased: ((SlintKeyEvent) -> SlintEventResult)? = null
    // Fired whenever focus is gained or lost, before the gain or loss callback.
    var focusChangedEvent: ((SlintFocusReason) -> Unit)? = null
    // Fired when focus is gained.
    var focusGained: ((SlintFocusReason) -> Unit)? = null
    // Fired when focus is lost.
    var focusLost: ((SlintFocusReason) -> Unit)? = null
    // The Compose focus requester attached to this scope.
    internal val requester: FocusRequester = FocusRequester()
    // The host this scope is registered with.
    internal var host: SlintFocusHostState? = null
    // The enclosing FocusScope, or null at the root.
    internal var parent: SlintFocusScopeState? = null
    // The scope's declaration-order number in the host.
    internal var order: Int = 0
    // The scope's declaration-order path in the file when the generator supplies one, or null.
    internal var orderPath: List<Int>? = null
    // The window's Compose focus manager, remembered by the scope composable.
    internal var focusManager: FocusManager? = null
    // The reason stored before a Compose focus request finishes.
    internal var pendingReason: SlintFocusReason = SlintFocusReason.Programmatic
    // A focus request supplied by a support element that owns its own Compose focus target, such as a text input.
    internal var focusRequest: (() -> Unit)? = null

    // What: `focus()` transfers focus to this scope, or to its forward-focus target.
    // Why: Slint's `.focus()` function is called from handlers and init blocks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // focus() { this.focus(SlintFocusReason.Programmatic); }
    // ```
    fun focus() {
        focus(SlintFocusReason.Programmatic)
    }

    // What: `focus(reason)` follows forward-focus and requests focus with Slint's reason.
    // Why: a forwarded focus lands on the target scope and reports the reason the caller used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // focus(reason) { let target = this; while (target.forwardFocus) target = target.forwardFocus; target.focusDirect(reason); }
    // ```
    fun focus(reason: SlintFocusReason) {
        // The scope that finally takes focus.
        var target: SlintFocusScopeState = this
        // Scopes already followed, so a forward loop ends instead of spinning.
        val visited = HashSet<SlintFocusScopeState>()
        while (target.forwardFocus != null) {
            if (!visited.add(target)) {
                return
            }
            // The next scope in the forward-focus chain.
            val next = target.forwardFocus ?: break
            target = next
        }
        target.focusDirect(reason)
    }

    // What: `focusDirect(reason)` checks Slint's refusals and asks Compose for focus.
    // Why: a refused focus clears the current scope with the requested reason and walks to the next tab-eligible
    // scope with TabNavigation, as Slint's WindowInner::set_focus_item and move_focus do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // focusDirect(reason) {
    //   const refuses = !enabled || (reason === TabNavigation && !focusOnTabNavigation) || (reason === PointerClick && !focusOnClick);
    //   if (refuses) { clear current with reason; focus next tab-eligible with TabNavigation; return; }
    //   host.currentReason = reason; requester.requestFocus();
    // }
    // ```
    internal fun focusDirect(reason: SlintFocusReason) {
        // Whether this scope refuses the requested focus reason.
        val refuses = !enabled ||
            (reason == SlintFocusReason.TabNavigation && !focusOnTabNavigation) ||
            (reason == SlintFocusReason.PointerClick && !focusOnClick)
        if (refuses) {
            // Slint clears the focused scope with the requested reason and walks to the next tab-eligible scope
            // with TabNavigation when the target refuses focus (WindowInner::set_focus_item and move_focus).
            val currentHost = host ?: return
            // The scope that held focus before the refusal.
            val current = currentHost.focused
            if (current != null) {
                currentHost.setFocusReason(reason)
                current.composeFocusChanged(false)
            }
            // The next tab-eligible scope after this one, or null when there is none.
            val next = currentHost.nextTabScopeAfter(this)
            if (next == null) {
                currentHost.clearComposeFocus()
                return
            }
            currentHost.setFocusReason(SlintFocusReason.TabNavigation)
            next.pendingReason = SlintFocusReason.TabNavigation
            if (next === current) {
                // Compose already focuses the same node, so Slint's lost-then-gained pair is reported directly.
                next.composeFocusChanged(true)
            } else {
                val request = next.focusRequest
                if (request != null) request() else next.requester.requestFocus()
            }
            return
        }
        host?.setFocusReason(reason)
        pendingReason = reason
        val request = focusRequest
        if (request != null) request() else requester.requestFocus()
    }

    // What: `clearFocus()` removes focus from this scope when it holds focus.
    // Why: Slint's `.clear-focus()` clears the focused scope with a programmatic reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clearFocus() { this.clearFocus(SlintFocusReason.Programmatic); }
    // ```
    fun clearFocus() {
        clearFocus(SlintFocusReason.Programmatic)
    }

    // What: `clearFocus(reason)` clears the window focus when this scope is the focused one.
    // Why: clearing focus on a scope that does not hold it must leave the focused element alone, as Slint measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clearFocus(reason) { if (!hasFocus) return; host?.currentReason = reason; host?.clearComposeFocus(); }
    // ```
    fun clearFocus(reason: SlintFocusReason) {
        if (!hasFocus) {
            return
        }
        host?.setFocusReason(reason)
        pendingReason = reason
        val currentHost = host
        if (currentHost != null) {
            currentHost.clearComposeFocus()
        } else {
            focusManager?.clearFocus(force = true)
        }
    }

    // What: `composeFocusChanged(focused)` updates hasFocus and fires Slint's three focus callbacks.
    // Why: every gain and loss reports the reason and the changed-event fires before the gain or loss callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // composeFocusChanged(focused) {
    //   if (focused && !hasFocus) { hasFocus = true; host.noteFocused(this); reason = host.currentReason; focusChangedEvent?.(reason); focusGained?.(reason); }
    //   if (!focused && hasFocus) { hasFocus = false; host.noteLost(this); reason = host.currentReason; focusChangedEvent?.(reason); focusLost?.(reason); }
    // }
    // ```
    internal fun composeFocusChanged(focused: Boolean) {
        if (focused) {
            if (hasFocus) {
                return
            }
            if (!enabled) {
                val currentHost = host
                if (currentHost != null) {
                    currentHost.clearComposeFocus()
                } else {
                    focusManager?.clearFocus(force = true)
                }
                return
            }
            hasFocus = true
            host?.noteFocused(this)
            // The reason of this focus request.
            val reason = host?.currentReason ?: pendingReason
            focusChangedEvent?.invoke(reason)
            focusGained?.invoke(reason)
            return
        }
        if (!hasFocus) {
            return
        }
        // The reason of this focus loss.
        val reason = host?.currentReason ?: pendingReason
        hasFocus = false
        host?.noteLost(this)
        focusChangedEvent?.invoke(reason)
        focusLost?.invoke(reason)
    }
}

// What: `SlintFocusScope(state, modifier, content)` makes one FocusScope a Compose focus target and wires its keys and click.
// Why: generated screens call it for each FocusScope component or element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintFocusScope(state, modifier = Modifier, content) { ... }
// ```
@Composable
fun SlintFocusScope(
    // The FocusScope's properties, focus state, callbacks and host place.
    state: SlintFocusScopeState,
    // Semantics, tags and other modifiers applied to the scope wrapper.
    modifier: Modifier = Modifier,
    // The scope's declaration-order path when the generator supplies one, or null for composition order.
    orderPath: List<Int>? = null,
    // The scope's authored children.
    content: @Composable () -> Unit = { },
) {
    // The host inherited from an enclosing scope or host, or null at the root.
    val inheritedHost = LocalSlintFocusHost.current
    // The enclosing scope, or null at the root.
    val parentScope = LocalSlintFocusParent.current
    // Whether this scope creates the host because none is above it.
    val ownsHost = inheritedHost == null
    // The shared host state for this scope tree.
    val hostState = inheritedHost ?: remember { SlintFocusHostState() }
    if (inheritedHost == null) {
        // A scope that owns its host also follows the app's decision whether the area is the whole window.
        hostState.wholeWindow = LocalSlintFocusWholeWindow.current
    }
    // The declaration-order number for this scope.
    val order = remember(state, hostState, orderPath) { hostState.allocateOrder() }
    state.host = hostState
    state.parent = parentScope
    state.order = order
    state.orderPath = orderPath
    state.focusManager = LocalFocusManager.current
    // Register this scope while it is composed.
    DisposableEffect(state, hostState) {
        hostState.register(state)
        onDispose {
            if (state.hasFocus) {
                state.composeFocusChanged(false)
            }
            hostState.unregister(state)
        }
    }
    // The written enabled value read during composition so canFocus follows it.
    val enabledNow = state.enabled
    // The wrapper that receives keys when this is the outermost scope and handles focus-on-click.
    var wrapper = Modifier.fillMaxSize()
    // What: `focusOnClickNow` is whether this scope takes a press that no child claimed.
    // Why: a scope that refuses pointer focus must not sit in the hit path over a TouchArea beside it, as Slint's
    //       focus-on-click false does not consume a press and lets the touch area underneath receive the click.
    val focusOnClickNow = state.focusOnClick
    if (focusOnClickNow) {
        wrapper = wrapper.pointerInput(state.enabled) {
            awaitEachGesture {
                // The first pointer down, even if a child already consumed it.
                val down = awaitFirstDown(requireUnconsumed = false)
                if (!down.isConsumed && state.enabled) {
                    // A click the scope takes claims the press so its parent scope does not also focus.
                    down.consume()
                    state.focus(SlintFocusReason.PointerClick)
                }
            }
        }
    }
    if (ownsHost) {
        wrapper = wrapper.onPreviewKeyEvent { event ->
            hostState.handleKeyEvent(event)
        }
    }
    // Count the two locals this scope provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(2)
    CompositionLocalProvider(
        LocalSlintFocusHost provides hostState,
        LocalSlintFocusParent provides state,
    ) {
        Box(modifier = wrapper) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .then(modifier)
                    .focusRequester(state.requester)
                    .focusProperties {
                        canFocus = enabledNow
                        // Slint moves focus only with Tab and with focus(); arrows stay with the scope's handlers.
                        up = FocusRequester.Cancel
                        down = FocusRequester.Cancel
                        left = FocusRequester.Cancel
                        right = FocusRequester.Cancel
                    }
                    .onFocusChanged { focusState ->
                        state.composeFocusChanged(focusState.isFocused)
                    }
                    .focusable(),
            ) {
                content()
            }
            if (ownsHost) {
                // The hidden sink comes last, so Compose's own Tab walk from outside the scope reaches this scope first.
                SlintFocusSink(hostState)
            }
        }
    }
}
