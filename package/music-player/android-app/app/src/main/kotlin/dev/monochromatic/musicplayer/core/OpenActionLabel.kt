// The rule that decides whether a top bar's Open action shows its label or its icon alone, so the folder title keeps
// the room it needs. It takes plain pixel widths only, so it is unit-tested on the JVM and the composable applies it.

// What:     `package dev.monochromatic.musicplayer.core` places the rule beside the other pure layout helpers.
// Why:      The top bar's composable reads it while it lays the row out, and the JVM test reaches it without Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal fun openActionHidesLabel(...)` decides the icon-only Open action.
// Why:      D166 hides the label whenever the folder title is cut beside the labelled action and gets more room
//           beside the icon alone. Only widths are read, never the form now shown, so the button cannot flicker.
//
// In TS you'd write (pseudocode):
// ```ts
// const openActionHidesLabel = (triggerWidthPx, roomWithLabelPx, roomWithoutLabelPx) =>
//   triggerWidthPx > roomWithLabelPx && roomWithoutLabelPx > Math.max(roomWithLabelPx, 0);
// ```
/**
 * Returns whether the Open action shows its icon alone: the title does not fit beside the labelled action, and it gets
 * more room once the action keeps only its icon.
 *
 * @param triggerWidthPx width the folder title and its caret need to show whole
 * @param triggerRoomWithLabelPx width the title has beside the action with its label
 * @param triggerRoomWithoutLabelPx width the title has beside the action with its icon alone
 */
internal fun openActionHidesLabel(
    triggerWidthPx: Int,
    triggerRoomWithLabelPx: Int,
    triggerRoomWithoutLabelPx: Int,
): Boolean = triggerWidthPx > triggerRoomWithLabelPx && triggerRoomWithoutLabelPx > maxOf(triggerRoomWithLabelPx, 0)
