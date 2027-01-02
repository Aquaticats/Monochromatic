// What: the focus host that keeps Slint's FocusScopes in declaration order, delivers capture and bubble keys the way
// Slint does, and walks Tab and Shift+Tab through the tab-eligible scopes.
// Why: a list, a field and a menu nested in one window must get keys in Slint's order, and Tab must skip a scope whose
// focus-on-tab-navigation is false while a programmatic focus can still reach it.
package screensonce.runtime

// What: `androidx.compose.runtime` supplies `Composable`, `CompositionLocalProvider`, `compositionLocalOf` and `remember`.
// Why: a screen's FocusScopes find their shared host and their parent scope through these composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, compositionLocalOf, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
// What: `androidx.compose.foundation.focusable` makes the host's hidden sink a Compose focus target.
// Why: clearing focus moves Compose focus to that sink so the Android view keeps focus and does not restore the first stop.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `androidx.compose.foundation.layout.Box` wraps the host content and carries its key preview handler.
// Why: key events pass through an ancestor before the focused node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.foundation.layout.size` gives the clear-focus sink zero size.
// Why: the sink takes no space and draws nothing while it keeps Compose focus inside the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { size } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.size
// What: `androidx.compose.ui.Modifier` configures the host wrapper.
// Why: a caller may attach a tag or placement to the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.focus` supplies the requester, properties, focus change observer and requester modifier of the hidden sink.
// Why: the host asks the sink to take Compose focus when a scope calls clear-focus or refuses focus, and keeps the sink out of Compose's Tab walk while no scope is clearing focus.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester, focusProperties, focusRequester, onFocusChanged } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
// What: `androidx.compose.ui.semantics.clearAndSetSemantics` hides the sink from accessibility services.
// Why: a zero-size hidden focus target must not appear as an empty stop to TalkBack.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clearAndSetSemantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.clearAndSetSemantics
// What: `androidx.compose.ui.unit.dp` gives the zero size of the hidden focus sink.
// Why: the sink takes no layout space at all.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.input.key` supplies `Key`, `KeyEvent`, `KeyEventType`, `isShiftPressed`, `key`, `type` and `onPreviewKeyEvent`.
// Why: the host reads each real key event's type and key and walks the scopes itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key, KeyEvent, KeyEventType, isShiftPressed, key, type, onPreviewKeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent as ComposeKeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type

// What: `LocalSlintFocusHost` is the nearest focus host, or null when none is above.
// Why: every FocusScope registers with one host and the topmost FocusScope creates one if the screen did not.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFocusHost = createContext<SlintFocusHostState | null>(null);
// ```
val LocalSlintFocusHost = compositionLocalOf<SlintFocusHostState?> { null }

// What: `LocalSlintFocusParent` is the enclosing FocusScope, or null at the root.
// Why: key delivery walks from a focused scope to its parent scopes for bubbling and capture.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFocusParent = createContext<SlintFocusScopeState | null>(null);
// ```
val LocalSlintFocusParent = compositionLocalOf<SlintFocusScopeState?> { null }

// What: `LocalSlintFocusWholeWindow` says whether the generated focus host is the whole window, true by default.
// Why: the app that places a generated screen beside hand-written controls sets it false so Tab leaves the area at its edges; a generated screen alone in its window keeps Slint's wrapping.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFocusWholeWindow = createContext(true);
// ```
val LocalSlintFocusWholeWindow = compositionLocalOf { true }

// What: `class SlintFocusHostState` keeps the host's scopes, their order, the focused one and the last focus reason.
// Why: Tab order, key capture and key bubbling are decided from these records.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFocusHostState {
//   scopes: SlintFocusScopeState[] = [];
//   focused: SlintFocusScopeState | null = null;
//   currentReason = WindowActivation;
//   register(scope) {} unregister(scope) {} handleKeyEvent(event) {}
// }
// ```
class SlintFocusHostState {
    // Every registered scope, in registration order.
    private val scopes = ArrayList<SlintFocusScopeState>()
    // The next declaration-order number given to a scope.
    private var nextOrder: Int = 0
    // The requester attached to the hidden focus sink that takes Compose focus when no Slint scope holds it.
    internal val focusSinkRequester: FocusRequester = FocusRequester()
    // Whether the hidden sink currently accepts Compose focus, true only while clear-focus or a refused focus holds it.
    internal var sinkTakesFocus: Boolean = false
    // Whether this host fills the whole window and wraps Tab at its edges instead of handing it to Compose's window order.
    internal var wholeWindow: Boolean = true
    // The scope that currently holds focus, or null.
    internal var focused: SlintFocusScopeState? = null
    // The last Slint scope that held focus, kept as the declaration-order place of a field inside the host that is not a scope.
    internal var lastFocused: SlintFocusScopeState? = null
    // The reason of the last focus request, used by focus-gained and focus-lost callbacks.
    internal var currentReason: SlintFocusReason = SlintFocusReason.WindowActivation

    // What: `allocateOrder()` gives one scope its declaration-order number.
    // Why: Tab walks scopes by the order the `.slint` file declares them, not by their drawn place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // allocateOrder(): number { return this.nextOrder++; }
    // ```
    internal fun allocateOrder(): Int {
        val order = nextOrder
        nextOrder += 1
        return order
    }

    // What: `register(scope)` adds a composed scope to this host.
    // Why: a scope takes part in Tab order and key delivery from when it composes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // register(scope) { if (!this.scopes.includes(scope)) this.scopes.push(scope); }
    // ```
    internal fun register(scope: SlintFocusScopeState) {
        if (!scopes.contains(scope)) {
            scopes.add(scope)
        }
    }

    // What: `unregister(scope)` removes a scope that left the composition.
    // Why: a removed scope must not be a Tab target or hold focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unregister(scope) { this.scopes = this.scopes.filter((s) => s !== scope); if (this.focused === scope) this.focused = null; }
    // ```
    internal fun unregister(scope: SlintFocusScopeState) {
        scopes.remove(scope)
        if (focused === scope) {
            focused = null
        }
        if (lastFocused === scope) {
            lastFocused = null
        }
    }

    // What: `noteFocused(scope)` records that a scope gained focus.
    // Why: keys after this go to that scope and its ancestors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteFocused(scope) { this.focused = scope; }
    // ```
    internal fun noteFocused(scope: SlintFocusScopeState) {
        focused = scope
        lastFocused = scope
    }

    // What: `noteLost(scope)` clears the focused scope when it was the one losing focus.
    // Why: a focus move from one scope to another must leave the new one recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteLost(scope) { if (this.focused === scope) this.focused = null; }
    // ```
    internal fun noteLost(scope: SlintFocusScopeState) {
        if (focused === scope) {
            focused = null
        }
    }

    // What: `setFocusReason(reason)` records why the next focus change happens.
    // Why: focus-gained and focus-lost callbacks receive Slint's FocusReason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setFocusReason(reason) { this.currentReason = reason; }
    // ```
    internal fun setFocusReason(reason: SlintFocusReason) {
        currentReason = reason
    }

    // What: `clearComposeFocus()` moves Compose focus from the current scope to the host's hidden sink.
    // Why: `FocusManager.clearFocus` clears the Android view focus too, so Compose then focuses the first stop again; the sink keeps focus in the tree with no Slint scope focused while staying out of Tab search otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // clearComposeFocus() { this.sinkTakesFocus = true; this.focusSinkRequester.requestFocus(); }
    // ```
    internal fun clearComposeFocus() {
        sinkTakesFocus = true
        focusSinkRequester.requestFocus()
    }

    // What: `handleKeyEvent(event)` runs Slint's key delivery: capture top-down, then bubble bottom-up, then Tab walk.
    // Why: the focused scope and its ancestors see keys in Slint's exact order, and an accepted key stops delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // handleKeyEvent(event): boolean {
    //   const chain = focusedToRoot(focused);
    //   if (event.type === KeyDown) { for (rootToFocused) capture; for (focusedToRoot) key; if Tab walk; }
    //   else { for (rootToFocused) captureRelease; for (focusedToRoot) release; }
    // }
    // ```
    internal fun handleKeyEvent(event: ComposeKeyEvent): Boolean {
        // Only key presses and releases carry Slint's key callbacks.
        val type = event.type
        if (type != KeyEventType.KeyDown && type != KeyEventType.KeyUp) {
            return false
        }
        // The scope that holds focus, or null when no element does.
        val current = focused
        // Slint's key event for this Compose event.
        val keyEvent = slintKeyEventOf(event)
        // A key with no Slint text (such as a bare modifier key this mapper leaves empty) is not delivered.
        if (keyEvent.text.isEmpty()) {
            return false
        }
        // The focus path from the focused scope up to the root.
        val chain = ArrayList<SlintFocusScopeState>()
        var cursor: SlintFocusScopeState? = current
        while (cursor != null) {
            chain.add(cursor)
            cursor = cursor.parent
        }
        if (type == KeyEventType.KeyDown) {
            // Capture callbacks run from the root down to the focused scope.
            for (index in chain.indices.reversed()) {
                // The capture callback's result, or reject when unset.
                val result = chain[index].captureKeyPressed?.invoke(keyEvent) ?: SlintEventResult.Reject
                if (result == SlintEventResult.Accept) {
                    return true
                }
            }
            // Normal key handlers run from the focused scope up to the root.
            for (scope in chain) {
                // The key callback's result, or reject when unset.
                val result = scope.keyPressed?.invoke(keyEvent) ?: SlintEventResult.Reject
                if (result == SlintEventResult.Accept) {
                    return true
                }
            }
            // Tab and Shift+Tab walk the tab-eligible scopes when no key handler accepted the press.
            if (event.key == Key.Tab) {
                return walkTab(backward = event.isShiftPressed)
            }
            return false
        }
        // Capture release callbacks run from the root down to the focused scope.
        for (index in chain.indices.reversed()) {
            // The capture release callback's result, or reject when unset.
            val result = chain[index].captureKeyReleased?.invoke(keyEvent) ?: SlintEventResult.Reject
            if (result == SlintEventResult.Accept) {
                return true
            }
        }
        // Release callbacks run from the focused scope up to the root.
        for (scope in chain) {
            // The release callback's result, or reject when unset.
            val result = scope.keyReleased?.invoke(keyEvent) ?: SlintEventResult.Reject
            if (result == SlintEventResult.Accept) {
                return true
            }
        }
        return false
    }

    // What: `tabEligibleScopes()` lists the scopes Tab may visit in declaration order.
    // Why: both Tab walking and the walk after a refused focus visit the same tab-eligible scopes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tabEligibleScopes() { return this.scopes.filter((s) => s.enabled && s.focusOnTabNavigation && s.forwardFocus == null).sort((a, b) => a.order - b.order); }
    // ```
    // What: `orderKey(scope)` gives the declaration-order key of one scope.
    // Why: a generated path compares across components, if branches and rows, while older callers keep the allocated number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function orderKey(scope: SlintFocusScopeState): number[] { return scope.orderPath ?? [scope.order]; }
    // ```
    private fun orderKey(scope: SlintFocusScopeState): List<Int> = scope.orderPath ?: listOf(scope.order)

    // What: `compareOrderKeys(left, right)` compares two declaration-order paths segment by segment.
    // Why: a shorter prefix sorts before its children, and an if branch or row keeps its place in the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function compareOrderKeys(left: number[], right: number[]): number { for (let i = 0; i < Math.min(left.length, right.length); i++) { if (left[i] !== right[i]) return left[i] - right[i]; } return left.length - right.length; }
    // ```
    private fun compareOrderKeys(
        left: List<Int>,
        right: List<Int>,
    ): Int {
        // Walk the shared prefix of both paths.
        val shared = minOf(left.size, right.size)
        for (index in 0 until shared) {
            if (left[index] != right[index]) {
                return left[index].compareTo(right[index])
            }
        }
        // One path that is a prefix of the other comes first.
        return left.size.compareTo(right.size)
    }

    // What: `tabEligibleScopes()` lists the scopes Tab may visit in declaration order.
    // Why: both Tab walking and the walk after a refused focus visit the same tab-eligible scopes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tabEligibleScopes() { return this.scopes.filter((s) => s.enabled && s.focusOnTabNavigation && s.forwardFocus == null).sort((a, b) => compareOrderKeys(orderKey(a), orderKey(b))); }
    // ```
    private fun tabEligibleScopes(): List<SlintFocusScopeState> = scopes
        .filter { scope -> scope.enabled && scope.focusOnTabNavigation && scope.forwardFocus == null }
        .sortedWith { left, right -> compareOrderKeys(orderKey(left), orderKey(right)) }

    // What: `nextTabScopeAfter(scope)` finds the tab-eligible scope after one declaration-order scope, wrapping.
    // Why: Slint's refused focus clears the current focus and moves to the next focusable scope with TabNavigation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // nextTabScopeAfter(scope) { const eligible = tabEligibleScopes(); if (!eligible.length) return null; const key = orderKey(scope); return eligible.find((s) => compareOrderKeys(orderKey(s), key) > 0) ?? eligible[0]; }
    // ```
    internal fun nextTabScopeAfter(scope: SlintFocusScopeState): SlintFocusScopeState? {
        // The scopes Tab may visit, in declaration order.
        val eligible = tabEligibleScopes()
        if (eligible.isEmpty()) {
            return null
        }
        // The refused scope's place in that order.
        val key = orderKey(scope)
        return eligible.firstOrNull { candidate -> compareOrderKeys(orderKey(candidate), key) > 0 } ?: eligible.first()
    }

    // What: `walkTab(backward)` moves focus inside the host and hands Tab on at either edge.
    // Why: Slint's Tab traversal skips disabled scopes, scopes refusing Tab focus and forward-focus scopes; when no
    //      stop lies further inside the host, the key press goes on to Compose's own window order so an embedded area
    //      does not trap the keyboard, while a screen alone in its window wraps by Compose's own wrapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walkTab(backward): boolean { ... if no current or no candidate return false; target.focus(TabNavigation); return true; }
    // ```
    private fun walkTab(backward: Boolean): Boolean {
        // The scopes Tab may visit, in declaration order.
        val eligible = tabEligibleScopes()
        if (eligible.isEmpty()) {
            return false
        }
        // The scope whose declaration-order place anchors the walk: the focused scope, or the last Slint scope before a
        // non-scope field inside the host took focus; null while the hidden clear-focus sink holds focus.
        val anchor: SlintFocusScopeState? = focused ?: if (sinkTakesFocus) null else lastFocused
        // The scope that receives focus next.
        val target: SlintFocusScopeState
        if (anchor == null) {
            target = if (backward) eligible.last() else eligible.first()
        } else {
            // The anchor scope's place in declaration order.
            val anchorKey = orderKey(anchor)
            // The next tab-eligible scope in the pressed direction, or null at the host's edge.
            val candidate: SlintFocusScopeState? = if (backward) {
                eligible.lastOrNull { scope -> compareOrderKeys(orderKey(scope), anchorKey) < 0 }
            } else {
                eligible.firstOrNull { scope -> compareOrderKeys(orderKey(scope), anchorKey) > 0 }
            }
            if (candidate == null) {
                if (!wholeWindow) {
                    // No tab stop lies further inside the area, so Compose handles this Tab in the window's own order.
                    setFocusReason(SlintFocusReason.TabNavigation)
                    return false
                }
                // A generated screen alone in its window wraps to its own first or last tab stop as Slint does.
                target = if (backward) eligible.last() else eligible.first()
            } else {
                target = candidate
            }
        }
        // A forward-focus scope is not in the eligible list; walk its target with the same reason.
        target.focus(SlintFocusReason.TabNavigation)
        return true
    }
}

// What: `rememberSlintFocusHost()` remembers one host state for a composition.
// Why: a screen with an explicit host keeps its scope registry across recompositions.
//
// In TS you'd write (pseudocode):
// ```ts
// function rememberSlintFocusHost(): SlintFocusHostState { return useMemo(() => new SlintFocusHostState(), []); }
// ```
@Composable
fun rememberSlintFocusHost(): SlintFocusHostState = remember { SlintFocusHostState() }

// What: `SlintFocusSink(state)` is the hidden zero-size focus target that holds Compose focus while no Slint scope does.
// Why: a clear-focus or refused focus moves focus here instead of clearing the Android view focus, which would make Compose focus the first stop again; it accepts Compose focus only while it holds or is asked for that role, so Compose's own Tab and Shift+Tab walk skips it.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintFocusSink(state) {
//   Box(Modifier.size(0.dp).focusRequester(state.focusSinkRequester).focusProperties{
//     canFocus = state.sinkTakesFocus
//   }.onFocusChanged{ if (!it.isFocused) state.sinkTakesFocus = false }.clearAndSetSemantics{}.focusable()) {}
// }
// ```
@Composable
internal fun SlintFocusSink(state: SlintFocusHostState) {
    Box(
        modifier = Modifier
            .size(0.dp)
            .focusRequester(state.focusSinkRequester)
            .focusProperties { canFocus = state.sinkTakesFocus }
            .onFocusChanged { focusState ->
                if (!focusState.isFocused) {
                    state.sinkTakesFocus = false
                }
            }
            .clearAndSetSemantics { }
            .focusable(),
    ) { }
}

// What: `SlintFocusHost(state, modifier, content)` supplies a focus host around a screen's FocusScopes.
// Why: a screen whose FocusScopes are siblings under a plain container shares one host and Slint key delivery.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintFocusHost(state, modifier = Modifier, content) {
//   CompositionLocalProvider(LocalSlintFocusHost provides state, LocalSlintFocusParent provides null) {
//     Box(modifier.onPreviewKeyEvent { state.handleKeyEvent(it) }) { SlintFocusSink(state); content() }
//   }
// }
// ```
@Composable
fun SlintFocusHost(
    // The host state shared by every scope under this call.
    state: SlintFocusHostState = rememberSlintFocusHost(),
    // Modifiers applied to the host wrapper.
    modifier: Modifier = Modifier,
    // The screen content with its FocusScopes.
    content: @Composable () -> Unit,
) {
    // Whether the app placing this host says it fills the whole window.
    state.wholeWindow = LocalSlintFocusWholeWindow.current
    // Count the two locals this focus host provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(2)
    CompositionLocalProvider(
        LocalSlintFocusHost provides state,
        LocalSlintFocusParent provides null,
    ) {
        Box(
            modifier = modifier.onPreviewKeyEvent { event ->
                state.handleKeyEvent(event)
            },
        ) {
            content()
            // The hidden sink comes last, so Compose's own Tab walk from outside the host reaches a real scope first.
            SlintFocusSink(state)
        }
    }
}

// What: `SlintFocusHostScope(content)` creates a focus host only when no host is above this component.
// Why: a generated component can be drawn alone, where its sibling scopes need one host,
// or inside another generated screen, whose host must stay shared across both trees.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintFocusHostScope(content: () => void) {
//   if (LocalSlintFocusHost.current === null) <SlintFocusHost>{content()}</SlintFocusHost>;
//   else content();
// }
// ```
@Composable
fun SlintFocusHostScope(
    // The component's content, which may register focus scopes.
    content: @Composable () -> Unit,
) {
    // The host inherited from an enclosing generated component, or null at a screen root.
    val inheritedHost = LocalSlintFocusHost.current
    println("SLINTHOSTSCOPE inherited=${inheritedHost != null}")
    if (inheritedHost == null) {
        SlintFocusHost { content() }
    } else {
        content()
    }
}
