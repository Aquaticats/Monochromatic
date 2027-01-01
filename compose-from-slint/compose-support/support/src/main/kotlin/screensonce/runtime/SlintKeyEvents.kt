// What: Slint's key names and event result plus the mapping from an Android Compose key event to Slint's key event.
// Why: a shared `.slint` screen compares `event.text` with Slint's `Key` constants and hands it to shared Rust code,
// so Android key codes must become the same text Slint uses on the desktop.
package screensonce.runtime

// What: `android.view.KeyEvent.KEYCODE_*` are Android's numeric key codes for letters and digits.
// Why: Compose names each key by code, and the D106 letter and digit shortcuts must map from their Android codes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyEvent as AndroidKeyEvent } from 'android/view';
// ```
import android.view.KeyEvent as AndroidKeyEvent
// What: `androidx.compose.ui.input.key.Key` is Compose's typed key value.
// Why: the mapper matches named keys such as Tab, Return, Escape and the arrows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.input.key.KeyEvent` is Compose's wrapped Android key event.
// Why: generated focus scopes receive this event type from `.slint` key callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.KeyEvent as ComposeKeyEvent
// What: `isAltPressed`, `isCtrlPressed`, `isMetaPressed` and `isShiftPressed` read the held modifiers.
// Why: Slint's `KeyEvent.modifiers` carries the four flags the player passes to Rust.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isAltPressed, isCtrlPressed, isMetaPressed, isShiftPressed } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isMetaPressed
import androidx.compose.ui.input.key.isShiftPressed
// What: `key` reads the typed Compose key value.
// Why: the named-key switch chooses Slint's text by Compose's key value rather than by raw key code.
//
// In TS you'd write (pseudocode):
// ```ts
// import { key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.key

// What: `enum class SlintEventResult` is Slint's `EventResult`: reject or accept an event.
// Why: scroll and key callbacks return it to stop or continue propagation.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintEventResult { Reject, Accept }
// ```
enum class SlintEventResult {
    // Hand the event on to the parent.
    Reject,
    // Stop the event from going further.
    Accept,
}

// What: `object SlintKey` holds the exact text Slint puts in `KeyEvent.text` for every key constant.
// Why: shared `.slint` files compare `event.text` with `Key.*`, so these values must equal Slint's own.
// Every value is copied from the slint-viewer capture in
// `package/compose-from-slint/compose-support/fixtures/slint_key_names.json`.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintKey = { Return: '\n', Escape: '\u001b', LeftArrow: '\uf702', ... };
// ```
object SlintKey {
    // Backspace, Slint Key.Backspace.
    const val Backspace: String = "\b"
    // Tab, Slint Key.Tab.
    const val Tab: String = "\t"
    // Return/Enter, Slint Key.Return.
    const val Return: String = "\n"
    // Escape, Slint Key.Escape.
    const val Escape: String = "\u001B"
    // Backtab/Shift+Tab, Slint Key.Backtab.
    const val Backtab: String = "\u0019"
    // Delete, Slint Key.Delete.
    const val Delete: String = "\u007F"
    // Left Shift, Slint Key.Shift, captured in fixtures/slint_key_names.json.
    const val Shift: String = "\u0010"
    // Right Shift, Slint Key.ShiftR, captured in fixtures/slint_key_names.json.
    const val ShiftR: String = "\u0015"
    // Left Control, Slint Key.Control, captured in fixtures/slint_key_names.json.
    const val Control: String = "\u0011"
    // Right Control, Slint Key.ControlR, captured in fixtures/slint_key_names.json.
    const val ControlR: String = "\u0016"
    // Left Alt, Slint Key.Alt, captured in fixtures/slint_key_names.json.
    const val Alt: String = "\u0012"
    // AltGr, Slint Key.AltGr, captured in fixtures/slint_key_names.json.
    const val AltGr: String = "\u0013"
    // Caps Lock, Slint Key.CapsLock, captured in fixtures/slint_key_names.json.
    const val CapsLock: String = "\u0014"
    // Left Meta, Slint Key.Meta, captured in fixtures/slint_key_names.json.
    const val Meta: String = "\u0017"
    // Right Meta, Slint Key.MetaR, captured in fixtures/slint_key_names.json.
    const val MetaR: String = "\u0018"
    // Space, Slint Key.Space.
    const val Space: String = " "
    // Up arrow, Slint Key.UpArrow.
    const val UpArrow: String = "\uF700"
    // Down arrow, Slint Key.DownArrow.
    const val DownArrow: String = "\uF701"
    // Left arrow, Slint Key.LeftArrow.
    const val LeftArrow: String = "\uF702"
    // Right arrow, Slint Key.RightArrow.
    const val RightArrow: String = "\uF703"
    // Home, Slint Key.Home.
    const val Home: String = "\uF729"
    // End, Slint Key.End.
    const val End: String = "\uF72B"
    // PageUp, Slint Key.PageUp.
    const val PageUp: String = "\uF72C"
    // PageDown, Slint Key.PageDown.
    const val PageDown: String = "\uF72D"
    // Menu/context menu, Slint Key.Menu.
    const val Menu: String = "\uF735"
    // Letter a, Slint Key.A.
    const val A: String = "a"
    // Letter b, Slint Key.B.
    const val B: String = "b"
    // Letter c, Slint Key.C.
    const val C: String = "c"
    // Letter d, Slint Key.D.
    const val D: String = "d"
    // Letter e, Slint Key.E.
    const val E: String = "e"
    // Letter f, Slint Key.F.
    const val F: String = "f"
    // Letter g, Slint Key.G.
    const val G: String = "g"
    // Letter h, Slint Key.H.
    const val H: String = "h"
    // Letter i, Slint Key.I.
    const val I: String = "i"
    // Letter j, Slint Key.J.
    const val J: String = "j"
    // Letter k, Slint Key.K.
    const val K: String = "k"
    // Letter l, Slint Key.L.
    const val L: String = "l"
    // Letter m, Slint Key.M.
    const val M: String = "m"
    // Letter n, Slint Key.N.
    const val N: String = "n"
    // Letter o, Slint Key.O.
    const val O: String = "o"
    // Letter p, Slint Key.P.
    const val P: String = "p"
    // Letter q, Slint Key.Q.
    const val Q: String = "q"
    // Letter r, Slint Key.R.
    const val R: String = "r"
    // Letter s, Slint Key.S.
    const val S: String = "s"
    // Letter t, Slint Key.T.
    const val T: String = "t"
    // Letter u, Slint Key.U.
    const val U: String = "u"
    // Letter v, Slint Key.V.
    const val V: String = "v"
    // Letter w, Slint Key.W.
    const val W: String = "w"
    // Letter x, Slint Key.X.
    const val X: String = "x"
    // Letter y, Slint Key.Y.
    const val Y: String = "y"
    // Letter z, Slint Key.Z.
    const val Z: String = "z"
    // Digit 0, Slint Key.Digit0.
    const val Digit0: String = "0"
    // Digit 1, Slint Key.Digit1.
    const val Digit1: String = "1"
    // Digit 2, Slint Key.Digit2.
    const val Digit2: String = "2"
    // Digit 3, Slint Key.Digit3.
    const val Digit3: String = "3"
    // Digit 4, Slint Key.Digit4.
    const val Digit4: String = "4"
    // Digit 5, Slint Key.Digit5.
    const val Digit5: String = "5"
    // Digit 6, Slint Key.Digit6.
    const val Digit6: String = "6"
    // Digit 7, Slint Key.Digit7.
    const val Digit7: String = "7"
    // Digit 8, Slint Key.Digit8.
    const val Digit8: String = "8"
    // Digit 9, Slint Key.Digit9.
    const val Digit9: String = "9"
}

// What: `data class SlintKeyModifiers` holds the four modifier flags of one key event.
// Why: Slint's `KeyEvent.modifiers` exposes control, meta, alt and shift to the `.slint` expressions.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintKeyModifiers = { control: boolean; meta: boolean; alt: boolean; shift: boolean };
// ```
data class SlintKeyModifiers(
    // Control held.
    val control: Boolean = false,
    // Meta/Command held.
    val meta: Boolean = false,
    // Alt/Option held.
    val alt: Boolean = false,
    // Shift held.
    val shift: Boolean = false,
)

// What: `data class SlintKeyEvent` is Slint's `KeyEvent` struct: text, modifiers and repeat.
// Why: generated FocusScope callbacks receive this value.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintKeyEvent = { text: string; modifiers: SlintKeyModifiers; repeat: boolean };
// ```
data class SlintKeyEvent(
    // Key text in Slint's spelling: a character or a private key character.
    val text: String,
    // Modifiers active during the event.
    val modifiers: SlintKeyModifiers = SlintKeyModifiers(),
    // True for an auto-repeat key press.
    val repeat: Boolean = false,
)

// What: `printableKeyText(native)` converts an Android key event's code to Slint's printable text.
// Why: letters and digits have Android key codes but Slint compares the lowercase character or digit.
//
// In TS you'd write (pseudocode):
// ```ts
// function printableKeyText(native: AndroidKeyEvent): string { ... }
// ```
private fun printableKeyText(native: AndroidKeyEvent): String {
    // Android's key code of this event.
    val code = native.keyCode
    // A letter key becomes its lowercase letter.
    if (code in AndroidKeyEvent.KEYCODE_A..AndroidKeyEvent.KEYCODE_Z) {
        return ('a' + (code - AndroidKeyEvent.KEYCODE_A)).toString()
    }
    // A digit key becomes its digit.
    if (code in AndroidKeyEvent.KEYCODE_0..AndroidKeyEvent.KEYCODE_9) {
        return ('0' + (code - AndroidKeyEvent.KEYCODE_0)).toString()
    }
    // Any other printable character is Android's Unicode character.
    val unicode = native.unicodeChar
    if (unicode >= 0x20 && unicode != 0x7F) {
        return unicode.toChar().toString()
    }
    return ""
}

// What: `slintKeyEventOf(event)` maps one Compose key event to Slint's `KeyEvent`.
// Why: every FocusScope callback reads Slint's key text and modifiers, not Compose's key codes.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintKeyEventOf(event: ComposeKeyEvent): SlintKeyEvent {
//   return { text: keyText(event), modifiers: ..., repeat: event.nativeKeyEvent.repeatCount > 0 };
// }
// ```
fun slintKeyEventOf(event: ComposeKeyEvent): SlintKeyEvent {
    // The Android key event wrapped by Compose.
    val native = event.nativeKeyEvent
    // The typed Compose key value.
    val pressed = event.key
    // Slint's text for this key.
    val text: String = when {
        pressed == Key.Tab && event.isShiftPressed -> SlintKey.Backtab
        pressed == Key.Tab -> SlintKey.Tab
        pressed == Key.Enter || pressed == Key.NumPadEnter -> SlintKey.Return
        pressed == Key.Escape -> SlintKey.Escape
        pressed == Key.Spacebar -> SlintKey.Space
        pressed == Key.DirectionLeft -> SlintKey.LeftArrow
        pressed == Key.DirectionRight -> SlintKey.RightArrow
        pressed == Key.DirectionUp -> SlintKey.UpArrow
        pressed == Key.DirectionDown -> SlintKey.DownArrow
        pressed == Key.MoveHome -> SlintKey.Home
        pressed == Key.MoveEnd -> SlintKey.End
        pressed == Key.PageUp -> SlintKey.PageUp
        pressed == Key.PageDown -> SlintKey.PageDown
        pressed == Key.Delete -> SlintKey.Delete
        pressed == Key.Backspace -> SlintKey.Backspace
        pressed == Key.Menu -> SlintKey.Menu
        pressed == Key.ShiftLeft -> SlintKey.Shift
        pressed == Key.ShiftRight -> SlintKey.ShiftR
        pressed == Key.CtrlLeft -> SlintKey.Control
        pressed == Key.CtrlRight -> SlintKey.ControlR
        pressed == Key.AltLeft -> SlintKey.Alt
        pressed == Key.AltRight -> SlintKey.AltGr
        pressed == Key.CapsLock -> SlintKey.CapsLock
        pressed == Key.MetaLeft -> SlintKey.Meta
        pressed == Key.MetaRight -> SlintKey.MetaR
        else -> printableKeyText(native)
    }
    return SlintKeyEvent(
        text = text,
        modifiers = SlintKeyModifiers(
            control = event.isCtrlPressed,
            meta = event.isMetaPressed,
            alt = event.isAltPressed,
            shift = event.isShiftPressed,
        ),
        repeat = native.repeatCount > 0,
    )
}
