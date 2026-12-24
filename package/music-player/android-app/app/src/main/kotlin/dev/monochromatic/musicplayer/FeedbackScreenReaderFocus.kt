// What:     `package dev.monochromatic.musicplayer` places this file beside the feedback overlay that uses it.
// Why:      The overlay asks here where the screen reader's focus is; nothing else reads it.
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

// What:     Imports from `androidx.compose.runtime` bring in observable state, its delegates and the two effects.
// Why:      The answer is state the overlay redraws from, found by a listener that lives as long as the overlay.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState, useEffect } from "react";
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     `LocalView` hands out the Android view the current composition draws into.
// Why:      That view answers what the screen reader is on, and its parent hears the view's reports.
//
// In TS you'd write (pseudocode):
// ```ts
// const host = useRef<HTMLElement>(null);
// ```
import androidx.compose.ui.platform.LocalView

// What:     `internal fun feedbackPartTag(messageId: String): String` names the controls and words of one message.
//           `"...$messageId"` puts the value into the string, as a TS template literal does.
// Why:      The screen reader's focus is answered as a name, and the name has to say which message it is inside.
//
// In TS you'd write (pseudocode):
// ```ts
// const feedbackPartTag = (messageId: string): string => `feedback-part:${messageId}`;
// ```
/** Returns the test tag of the parts of the message with [messageId], which a screen reader also sees as their name. */
internal fun feedbackPartTag(messageId: String): String = "feedback-part:$messageId"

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

// What:     `@Composable internal fun rememberScreenReaderFocusName(changesWith: Any): String?` keeps the answer above
//           current while the caller is on screen. `Any` is TS's `unknown`, without null.
// Why:      The overlay holds a message's time while the screen reader is inside that message.
//
// In TS you'd write (pseudocode):
// ```ts
// function useScreenReaderFocusName(changesWith: unknown): string | undefined;
// ```
/**
 * Returns the name of what the screen reader is on, or null when it is on nothing named.
 *
 * The drawn view reports every move of that focus to its parent view, so the parent is given a listener for as long as
 * the caller is composed. The app sets no other listener on that parent.
 *
 * @param changesWith value whose change asks again, for a change that moves no focus, such as a message leaving
 */
@Composable
internal fun rememberScreenReaderFocusName(changesWith: Any): String? {
    /** The view Compose draws into. */
    val view: View = LocalView.current
    // What:     `var name: String? by remember { mutableStateOf(null) }` is observable state kept between redraws.
    //           `by` lets the name be read and written like a plain variable.
    // Why:      A move of the screen reader has to redraw the message that reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [name, setName] = useState<string | undefined>();
    // ```
    /** The last answer. */
    var name: String? by remember { mutableStateOf<String?>(null) }
    // What:     `DisposableEffect(view)` runs its block once the caller is on screen, and `onDispose` when it leaves.
    // Why:      The listener must be taken off again when no message is shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { add(); return () => remove(); }, [view]);
    // ```
    DisposableEffect(view) {
        // What:     `view.parent as? View` treats the parent as a view, or gives nothing when it is not one.
        // Why:      Only a view can be given a listener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = view.parent instanceof View ? view.parent : undefined;
        // ```
        /** The view that hears the drawn view's reports. */
        val parent: View? = view.parent as? View
        // What:     `object : View.AccessibilityDelegate() { ... }` makes one object of an unnamed subclass, and
        //           `override` replaces one of its methods. `super` calls the replaced method.
        // Why:      Android hands every report of a child view through this method of the parent's delegate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parent.addEventListener("accessibilityfocuschange", () => setName(screenReaderFocusName(view)));
        // ```
        parent?.accessibilityDelegate = object : View.AccessibilityDelegate() {
            /** Asks again after each report that the screen reader's focus came or went, and passes every report on. */
            override fun onRequestSendAccessibilityEvent(
                host: ViewGroup,
                child: View,
                event: AccessibilityEvent,
            ): Boolean {
                if (event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED ||
                    event.eventType == AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED
                ) {
                    name = screenReaderFocusName(view)
                }
                return super.onRequestSendAccessibilityEvent(host, child, event)
            }
        }
        onDispose { parent?.accessibilityDelegate = null }
    }
    // What:     `LaunchedEffect(changesWith)` runs its block after drawing, and again when the value changes.
    // Why:      A message that leaves takes the focused thing with it, and Android may report no move for that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => setName(screenReaderFocusName(view)), [changesWith]);
    // ```
    LaunchedEffect(changesWith) {
        name = screenReaderFocusName(view)
    }
    return name
}
