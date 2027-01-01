// What: the detector for Slint's double Shift key sequence: two clean presses and releases of Shift within 400 ms
// with no other key between them, as D106 opens Search and D217 makes the same key work on both apps.
// Why: generated screens deliver modifier key events to the app's key adapter; this holds the timing and
// clean-tap rules so the Android adapter and the desktop's Rust detector open Search on the same sequences.
package screensonce.runtime

// What: `SLINT_DOUBLE_SHIFT_WINDOW_MS` is the longest time from the first Shift press to the second Shift release.
// Why: D106 fixes the double tap window at 400 ms.
//
// In TS you'd write (pseudocode):
// ```ts
// const SLINT_DOUBLE_SHIFT_WINDOW_MS = 400;
// ```
const val SLINT_DOUBLE_SHIFT_WINDOW_MS: Long = 400L

// What: `class SlintDoubleShift` holds the press in progress and the first clean tap between key events.
// Why: the desktop's Rust `DoubleShift` follows the same rules; the Android key adapter needs one detector per
// window thread so two Shift presses with no other key between them complete a double tap.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintDoubleShift {
//   private held: { at: number; clean: boolean } | null = null;
//   private firstTapAt: number | null = null;
//   keyPressed(event: SlintKeyEvent, nowMillis: number): boolean { ... }
//   keyReleased(event: SlintKeyEvent, nowMillis: number): boolean { ... }
// }
// ```
class SlintDoubleShift {
    // When the Shift press in progress went down, in milliseconds.
    private var heldAt: Long = 0L
    // Whether a Shift press is in progress.
    private var held: Boolean = false
    // Whether no other key came during the Shift press in progress.
    private var heldClean: Boolean = false
    // When the press of the first clean tap went down, or null before one.
    private var firstTapAt: Long? = null

    // What: `keyPressed(event, nowMillis)` feeds one key press to the detector and reports a completed double tap.
    // Why: a Shift press starts a hold, a repeated or already held Shift press does nothing, and any other key
    // interrupts both the first tap and the press in progress, as a chord such as Shift+A is not a tap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // keyPressed(event, nowMillis) { if (shift) { if (repeat || held) return false; held = { at: nowMillis, clean: true }; return false; } if (held) held.clean = false; firstTapAt = null; return false; }
    // ```
    fun keyPressed(event: SlintKeyEvent, nowMillis: Long): Boolean {
        // Whether this event is either Shift key.
        val isShift = event.text == SlintKey.Shift || event.text == SlintKey.ShiftR
        if (isShift) {
            // A repeat or a second Shift key while one is held is the same press.
            if (event.repeat || held) {
                return false
            }
            held = true
            heldClean = true
            heldAt = nowMillis
            return false
        }
        // Any other key spoils a held Shift and forgets a first tap.
        if (held) {
            heldClean = false
        }
        firstTapAt = null
        return false
    }

    // What: `keyReleased(event, nowMillis)` feeds one key release and reports a completed double tap.
    // Why: a clean Shift release remembers the first tap, and a second clean release within the window completes
    // the double tap; a release of another key is not part of the sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // keyReleased(event, nowMillis) { if (!shift || !held) return false; const press = held; held = null; if (!press.clean) { firstTapAt = null; return false; } if (firstTapAt !== null && nowMillis - firstTapAt <= 400) { firstTapAt = null; return true; } firstTapAt = press.at; return false; }
    // ```
    fun keyReleased(event: SlintKeyEvent, nowMillis: Long): Boolean {
        // Whether this event is either Shift key.
        val isShift = event.text == SlintKey.Shift || event.text == SlintKey.ShiftR
        if (!isShift) {
            return false
        }
        if (!held) {
            return false
        }
        // The press that this release ends.
        val pressedAt = heldAt
        // Whether that press stayed clean until this release.
        val clean = heldClean
        held = false
        heldClean = false
        if (!clean) {
            firstTapAt = null
            return false
        }
        // The press time of the first clean tap, if one is waiting.
        val first = firstTapAt
        if (first != null && nowMillis - first <= SLINT_DOUBLE_SHIFT_WINDOW_MS) {
            firstTapAt = null
            return true
        }
        firstTapAt = pressedAt
        return false
    }
}
