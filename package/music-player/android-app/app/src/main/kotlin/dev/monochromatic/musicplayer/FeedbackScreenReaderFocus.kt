// What:     `package dev.monochromatic.musicplayer` places this file beside the feedback overlay and transport deck
//           that use it.
// Why:      Both ask here where the screen reader's focus is; they share one parent-view delegate.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `View` is one element of Android's own screen tree, `ViewGroup` is a view that holds other views, and
//           `import android.view.accessibility.*` brings in the report a view sends to a screen reader and the
//           description of one thing a screen reader can focus.
// Why:      Compose draws into one Android view, and only Android's own classes say where the screen reader is in it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built into the DOM: HTMLElement, AccessibilityEvent.
// ```
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo

// What:     Imports from `androidx.compose.runtime` bring in observable state, its delegate and the two effects.
// Why:      The shared answer is state both callers redraw from, found by one listener that lives while either uses it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState, useEffect } from "react";
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

// What:     `LocalView` hands out the Android view the current composition draws into.
// Why:      That view answers what the screen reader is on, and its parent hears the view's reports.
//
// In TS you'd write (pseudocode):
// ```ts
// const host = useRef<HTMLElement>(null);
// ```
import androidx.compose.ui.platform.LocalView

// What:     `internal const val FEEDBACK_PART_TAG_PREFIX` is the leading part of a message's part tag, and
//           `feedbackPartTag(messageId)` appends the message's id to it; `+` joins two strings as a TS template
//           literal does.
// Why:      The screen reader's focus is answered as a name, and the wrapper reads the message id back out of that
//           name, so both ends share one prefix.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_PART_TAG_PREFIX = "feedback-part:";
// const feedbackPartTag = (messageId: string): string => `${FEEDBACK_PART_TAG_PREFIX}${messageId}`;
// ```
/** Leading part of every drawn message part's test tag. */
internal const val FEEDBACK_PART_TAG_PREFIX: String = "feedback-part:"

/** Returns the test tag of the parts of the message with [messageId], which a screen reader also sees as their name. */
internal fun feedbackPartTag(messageId: String): String = FEEDBACK_PART_TAG_PREFIX + messageId

// What:     `private fun screenReaderFocusName(view: View): String?` asks the view what the screen reader is on.
//           `String?` is a string or nothing. `?.` stops with nothing when its left side is nothing.
//           `accessibilityNodeProvider` is the view's list of focusable things, `findFocus` picks the one the screen
//           reader is on, and `viewIdResourceName` is its name, which Compose fills from a test tag.
// Why:      Compose offers no callback for the screen reader's focus, which is not the keyboard's focus.
//
// In TS you'd write (pseudocode):
// ```ts
// const screenReaderFocusName = (view: View): string | undefined => view.nodeProvider?.findFocus()?.name;
// ```
/** Returns the name of what the screen reader is on inside [view], or null when it is on nothing named there. */
private fun screenReaderFocusName(view: View): String? = view.accessibilityNodeProvider
    ?.findFocus(AccessibilityNodeInfo.FOCUS_ACCESSIBILITY)
    ?.viewIdResourceName

// What:     `private class ScreenReaderFocusTracker` keeps the one answer for one drawn view and the one delegate
//           on its parent view that keeps the answer current.
// Why:      Android gives a parent view one accessibility delegate, so a second caller that set its own would take the
//           first one's place; both the messages and the position slider read the same shared answer.
//
// In TS you'd write (pseudocode):
// ```ts
// class ScreenReaderFocusTracker {
//   name = observable<string | undefined>(undefined);
//   subscribers = 0;
//   subscribe() { ... }
//   unsubscribe() { ... }
//   refresh() { this.name.set(focusName(view)); }
// }
// ```
/** Keeps the shared screen-reader focus name and the one parent-view delegate for one drawn view. */
private class ScreenReaderFocusTracker(private val view: View) {
    /** Parent view that hears the drawn view's reports, when it is a view. */
    private val parent: View? = view.parent as? View
    /** The shared answer both callers read, so either one redraws when focus moves. */
    val name: MutableState<String?> = mutableStateOf(null)
    /** How many composed callers currently use this tracker. */
    private var subscribers: Int = 0
    // What:     `delegate` is the one parent listener for this view.
    // Why:      Android hands every report of a child view through this method of the parent's delegate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delegate = { onRequestSendAccessibilityEvent: (host, child, event) => { ... } };
    // ```
    /** The one parent-view listener that refreshes the shared focus name on focus moves. */
    private val delegate: View.AccessibilityDelegate = object : View.AccessibilityDelegate() {
        /** Asks again after each report that the screen reader's focus came or went, and passes every report on. */
        override fun onRequestSendAccessibilityEvent(
            host: ViewGroup,
            child: View,
            event: AccessibilityEvent,
        ): Boolean {
            if (event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED ||
                event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED
            ) {
                refresh()
            }
            return super.onRequestSendAccessibilityEvent(host, child, event)
        }
    }
    /** Registers one composed caller, installing the delegate and reading the first answer for the first caller. */
    fun subscribe() {
        subscribers += 1
        if (subscribers == 1) {
            parent?.accessibilityDelegate = delegate
            refresh()
        }
    }
    /** Unregisters one composed caller, removing the delegate when the last caller leaves. */
    fun unsubscribe() {
        subscribers -= 1
        if (subscribers <= 0) {
            parent?.accessibilityDelegate = null
            screenReaderFocusTrackers.remove(view)
        }
    }
    /** Asks the view again what the screen reader is on. */
    fun refresh() {
        name.value = screenReaderFocusName(view)
    }
}

// What:     `private val screenReaderFocusTrackers` maps each drawn view to its one shared tracker.
// Why:      Two callers in the same composition must share one delegate and one answer.
//
// In TS you'd write (pseudocode):
// ```ts
// const trackers = new Map<View, ScreenReaderFocusTracker>();
// ```
/** Maps each drawn view to the tracker every caller shares, so one delegate serves them all. */
private val screenReaderFocusTrackers: MutableMap<View, ScreenReaderFocusTracker> = mutableMapOf()

// What:     `private fun screenReaderFocusTracker(view)` returns the tracker of `view`, making it on first use.
// Why:      Every caller shares the same object instead of replacing the other's delegate.
//
// In TS you'd write (pseudocode):
// ```ts
// const trackerFor = (view) => trackers.get(view) ?? trackers.set(view, new Tracker(view)).get(view);
// ```
/** Returns the shared focus tracker for [view], making it on first use. */
private fun screenReaderFocusTracker(view: View): ScreenReaderFocusTracker =
    screenReaderFocusTrackers.getOrPut(view) { ScreenReaderFocusTracker(view) }

// What:     `@Composable internal fun rememberScreenReaderFocusName(changesWith: Any): String?` keeps the shared
//           answer current while the caller is on screen. `Any` is TS's `unknown`, without null.
// Why:      The overlay holds a message's time while the screen reader is inside that message, and the position slider
//           freezes its spoken time while the screen reader rests on it.
//
// In TS you'd write (pseudocode):
// ```ts
// function useScreenReaderFocusName(changesWith: unknown): string | undefined;
// ```
/**
 * Returns the name of what the screen reader is on, or null when it is on nothing named.
 *
 * Every caller shares one parent-view delegate and one answer for the same drawn view. The parent view gets the
 * listener while at least one caller is composed, and loses it when the last one leaves.
 *
 * @param changesWith value whose change asks again, for a change that moves no focus, such as a message leaving
 */
@Composable
internal fun rememberScreenReaderFocusName(changesWith: Any): String? {
    /** The view Compose draws into. */
    val view: View = LocalView.current
    // What:     `val tracker = remember(view) { ... }` holds the one shared tracker for this view.
    // Why:      Both callers must read the same state and install only one delegate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tracker = useMemo(() => trackerFor(view), [view]);
    // ```
    /** Shared tracker for [view]. */
    val tracker: ScreenReaderFocusTracker = remember(view) { screenReaderFocusTracker(view) }
    // What:     `DisposableEffect(view)` subscribes on first composition and unsubscribes on leaving.
    // Why:      The listener must be shared and removed only when no caller needs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { tracker.subscribe(); return () => tracker.unsubscribe(); }, [view]);
    // ```
    DisposableEffect(view) {
        tracker.subscribe()
        onDispose { tracker.unsubscribe() }
    }
    // What:     `LaunchedEffect(changesWith)` asks again after drawing, and again when the value changes.
    // Why:      A message that leaves takes the focused thing with it, and Android may report no move for that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => tracker.refresh(), [changesWith]);
    // ```
    LaunchedEffect(changesWith) {
        tracker.refresh()
    }
    return tracker.name.value
}
