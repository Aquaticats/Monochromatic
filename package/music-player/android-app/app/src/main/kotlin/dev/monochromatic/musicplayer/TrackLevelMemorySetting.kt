// The Settings row for "Memory for track levels" (D144): the title, supporting line, icon, and the control made of
// a minus button, a typed whole-MB number with its MB unit, a plus button and a Reset to Automatic button.
// Every target is at least 48 by 48 dp, the number shows an outline at rest, and the keyboard reaches every control.

// What:     `package dev.monochromatic.musicplayer` places this row beside the Settings page that hosts it.
// Why:      The Settings page draws the row inside its Memory group in both the one-pane and two-pane forms.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.view.KeyEvent` names the Android key codes of the digit keys.
// Why:      A focused number at rest starts editing when a digit key is pressed, and the digit is read from
//           the key code.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { KeyEvent } from "android/view";
// ```
import android.view.KeyEvent as AndroidKeyEvent

// What:     `import androidx.activity.compose.BackHandler` intercepts the system Back button while the number edits.
// Why:      D144 makes Back put the old number back instead of leaving Settings while someone is typing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BackHandler } from "androidx/activity/compose";
// ```
import androidx.activity.compose.BackHandler

// What:     `import androidx.compose.foundation.border` draws the number cell's outline at rest and while editing.
// Why:      The number shows at rest that it can be typed, with an outline around its cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { border } from "compose/foundation";
// ```
import androidx.compose.foundation.border

// What:     `import androidx.compose.foundation.background` fills the enabled step button's circle.
// Why:      A disabled step button is outlined instead of filled, so its state shows by more than color alone (CXD).
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from "compose/foundation";
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.clickable` makes the number cell and buttons activate on tap, Enter
//           and Space.
// Why:      Every control is a focusable target that the keyboard reaches and activates.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable } from "compose/foundation";
// ```
import androidx.compose.foundation.clickable

// What:     `import androidx.compose.foundation.layout.Arrangement` spaces the stacked step buttons.
// Why:      The narrow list pane stacks the buttons under the number with a fixed gap.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Arrangement } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Arrangement

// What:     `import androidx.compose.foundation.layout.Box` aligns an icon inside its button and hosts the layout.
// Why:      The step button centers its glyph in the 48 dp cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.BoxWithConstraints` reports the available width to the stepper.
// Why:      The stepper sizes its number cell to its largest text and stacks the buttons when the row is narrow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BoxWithConstraints } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.BoxWithConstraints

// What:     `import androidx.compose.foundation.layout.Column` stacks the title, supporting line and control.
// Why:      The control sits under the text so a large font size never squeezes or cuts the title or line.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Column

// What:     `import androidx.compose.foundation.layout.PaddingValues` sets the reset button's inner padding.
// Why:      Zero horizontal padding puts the reset's text at the title's text, while vertical padding
//           keeps it 48 dp tall.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PaddingValues } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.PaddingValues

// What:     `import androidx.compose.foundation.layout.Row` lays the icon beside the text column.
// Why:      The row matches the 40 dp icon circle and the title column of the other Settings rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Row } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Row

// What:     `import androidx.compose.foundation.layout.Spacer` adds the fixed gaps between icon, text and parts.
// Why:      The gaps are the stock row's spacing and the spacing between the title, line and control.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Spacer } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.Spacer

// What:     `import androidx.compose.foundation.layout.defaultMinSize` keeps every target at least 48 by 48 dp.
// Why:      The number cell and the reset button keep the 48 dp minimum even when their text is short.
//
// In TS you'd write (pseudocode):
// ```ts
// import { defaultMinSize } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.defaultMinSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` spreads the row and stepper across the card.
// Why:      The control's layout needs the row's full width to decide whether its buttons fit in one row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxWidth } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.height` fixes the small gaps between stacked parts.
// Why:      The control keeps its parts apart without a spacer text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { height } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.height

// What:     `import androidx.compose.foundation.layout.padding` insets the row and the number cell's content.
// Why:      The stock row keeps its inner padding with the page's crease inset added at the end.
//
// In TS you'd write (pseudocode):
// ```ts
// import { padding } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.padding

// What:     `import androidx.compose.foundation.layout.WindowInsets` names the system insets the control reads.
// Why:      The stepper reacts to the software keyboard inset while the number is being typed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsets } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.WindowInsets

// What:     `import androidx.compose.foundation.layout.ime` names the software keyboard inset.
// Why:      Its height changes when the keyboard opens, and the stepper scrolls its whole control above it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ime } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.ime

// What:     `import androidx.compose.foundation.relocation.BringIntoViewRequester` requests a scroll to the control.
// Why:      The stepper asks its scrolling page to keep the whole control clear of the keyboard while editing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BringIntoViewRequester } from "compose/foundation/relocation";
// ```
import androidx.compose.foundation.relocation.BringIntoViewRequester

// What:     `import androidx.compose.foundation.relocation.bringIntoViewRequester` attaches that requester to a target.
// Why:      The stepper column itself is what the page brings above the keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import { bringIntoViewRequester } from "compose/foundation/relocation";
// ```
import androidx.compose.foundation.relocation.bringIntoViewRequester

// What:     `import androidx.compose.foundation.layout.size` fixes the 48 dp step button and the 24 dp glyph.
// Why:      Every button has an explicit 48 by 48 dp target and its glyph a fixed size at every font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { size } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.size

// What:     `import androidx.compose.foundation.layout.width` fixes the number cell and small gap widths.
// Why:      The buttons do not move when the number's digit count changes, and the cell fits its widest value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { width } from "compose/foundation/layout";
// ```
import androidx.compose.foundation.layout.width

// What:     `import androidx.compose.foundation.shape.RoundedCornerShape` gives the number cell its outlined corners.
// Why:      The outline and the focus ring follow one corner shape.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundedCornerShape } from "compose/foundation/shape";
// ```
import androidx.compose.foundation.shape.RoundedCornerShape

// What:     `import androidx.compose.foundation.shape.CircleShape` gives the step buttons and reset their round shape.
// Why:      The step buttons are circles, like the desktop stepper and the stock icon buttons.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CircleShape } from "compose/foundation/shape";
// ```
import androidx.compose.foundation.shape.CircleShape

// What:     `import androidx.compose.foundation.text.BasicTextField` is the editable number while typing.
// Why:      It takes the draft digits, reports changes and exposes the platform text input actions.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BasicTextField } from "compose/foundation/text";
// ```
import androidx.compose.foundation.text.BasicTextField

// What:     `import androidx.compose.foundation.text.KeyboardActions` receives the IME Done action.
// Why:      D144 applies the typed number on Done, Enter or leaving the field.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyboardActions } from "compose/foundation/text";
// ```
import androidx.compose.foundation.text.KeyboardActions

// What:     `import androidx.compose.foundation.text.KeyboardOptions` sets the numeric keyboard and Done action.
// Why:      The field asks for digits and a Done key, so typing is a number session rather than free text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyboardOptions } from "compose/foundation/text";
// ```
import androidx.compose.foundation.text.KeyboardOptions

// What:     `import androidx.compose.material3.Icon` draws the row icon and the two step glyphs.
// Why:      The icons are embedded vectors with no icon font and no network access.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Icon } from "material3";
// ```
import androidx.compose.material3.Icon

// What:     `import androidx.compose.material3.MaterialTheme` supplies the app's colors and text styles.
// Why:      The outline, focus colors and text styles come from the same theme roles as the page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.material3.Text` draws the number at rest, its unit, title and supporting line.
// Why:      All words and numbers use the app's typography roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from "material3";
// ```
import androidx.compose.material3.Text

// What:     `import androidx.compose.material3.TextButton` draws the Reset to Automatic button.
// Why:      Material's text button gives the reset its disabled state, colors and minimum target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextButton } from "material3";
// ```
import androidx.compose.material3.TextButton

// What:     `import androidx.compose.runtime.Composable` marks the drawing functions of this row.
// Why:      The row and its helper composables draw UI and read Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.DisposableEffect` runs cleanup when the row leaves composition.
// Why:      Leaving Settings while the number edits must clear the host's typing flag so shortcuts return.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from "compose/runtime";
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.LaunchedEffect` moves focus after the next composition.
// Why:      The field is focused only after it composes, and the number target is refocused after editing ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from "compose/runtime";
// ```
import androidx.compose.runtime.LaunchedEffect

// What:     `import androidx.compose.runtime.getValue` lets mutable state be read through `by`.
// Why:      Editing, draft and focus flags are read as plain values while held as Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// const editing = editingState.value;
// ```
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.mutableStateOf` creates the row's small UI state.
// Why:      Editing the number, its draft text and the focus flag change the row's drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// const [editing, setEditing] = useState(false);
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.remember` keeps the row's state and focus requesters across frames.
// Why:      A tap selects the old number and keeps its draft until Done, Enter, Escape or focus loss.
//
// In TS you'd write (pseudocode):
// ```ts
// const state = useMemo(() => ({ ... }), []);
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.runtime.setValue` lets mutable state be assigned through `by`.
// Why:      Starting and ending editing updates the state the row draws from.
//
// In TS you'd write (pseudocode):
// ```ts
// setEditing(true);
// ```
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Alignment` centers the button glyphs and aligns the row's parts.
// Why:      The icons sit centered in their circles and the row's icon sits beside its text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from "compose/ui";
// ```
import androidx.compose.ui.Alignment

// What:     `import androidx.compose.ui.Modifier` is the chain every composable receives.
// Why:      Sizes, focus rings, semantics and click handlers are all modifiers on the row's parts.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from "compose/ui";
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.draw.clip` bounds ripples and backgrounds to the control's shape.
// Why:      A step button's press indication and the number cell's focus ring follow their rounded shapes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clip } from "compose/ui/draw";
// ```
import androidx.compose.ui.draw.clip

// What:     `import androidx.compose.ui.focus.FocusRequester` moves keyboard focus to the field or number target.
// Why:      Tab onto the number and Enter or Escape on it must put focus where a keyboard user can type or move on.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FocusRequester } from "compose/ui/focus";
// ```
import androidx.compose.ui.focus.FocusRequester

// What:     `import androidx.compose.ui.focus.focusRequester` attaches a requester to a target.
// Why:      The number cell and its editing field are the two targets that receive focus.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusRequester } from "compose/ui/focus";
// ```
import androidx.compose.ui.focus.focusRequester

// What:     `import androidx.compose.ui.focus.onFocusChanged` reports when the typing field gains or loses focus.
// Why:      Leaving the field applies its draft, as D144 requires.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onFocusChanged } from "compose/ui/focus";
// ```
import androidx.compose.ui.focus.onFocusChanged

// What:     `import androidx.compose.ui.graphics.Color` is the transparent and disabled glyph color.
// Why:      Disabled buttons draw no circle fill and a faded glyph.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from "compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.graphics.SolidColor` colors the text field's caret.
// Why:      The caret takes the theme's accent role.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from "compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.SolidColor

// What:     `import androidx.compose.ui.graphics.vector.ImageVector` is the type of the embedded icons.
// Why:      The row and its buttons receive the Settings vector icons.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ImageVector } from "compose/ui/graphics/vector";
// ```
import androidx.compose.ui.graphics.vector.ImageVector

// What:     `import androidx.compose.ui.input.key.isAltPressed` tells whether Alt is held on a key event.
// Why:      The number target leaves shortcut chords to the host while it handles plain digits and arrows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isAltPressed } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.isAltPressed

// What:     `import androidx.compose.ui.input.key.isCtrlPressed` tells whether Control is held on a key event.
// Why:      The number target leaves shortcut chords to the host while it handles plain digits and arrows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isCtrlPressed } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.isCtrlPressed

// What:     `import androidx.compose.ui.input.key.isMetaPressed` tells whether Meta is held on a key event.
// Why:      The number target leaves shortcut chords to the host while it handles plain digits and arrows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isMetaPressed } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.isMetaPressed

// What:     `import androidx.compose.ui.input.key.Key` names the keys the number field handles itself.
// Why:      Enter, Escape and the arrow keys need the control's actions instead of text insertion.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.Key

// What:     `import androidx.compose.ui.input.key.KeyEventType` separates key-downs from key-ups.
// Why:      Only a key-down applies, cancels or starts editing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEventType } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.KeyEventType

// What:     `import androidx.compose.ui.input.key.key` reads the pressed key.
// Why:      The number field checks Escape, Enter/Space and the digit keys by their key values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { key } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.key

// What:     `import androidx.compose.ui.input.key.nativeKeyCode` reads the Android key code of a key.
// Why:      The digit keys are recognized by the same Android key-code range the host keyboard uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { nativeKeyCode } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.nativeKeyCode

// What:     `import androidx.compose.ui.input.key.onPreviewKeyEvent` sees keys before the focused target does.
// Why:      Enter, Escape and digits act on the number before the text field or clickable consumes them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onPreviewKeyEvent } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.onPreviewKeyEvent

// What:     `import androidx.compose.ui.input.key.type` reads whether the event is a key-down or key-up.
// Why:      Only key-downs run an action, so holding a key does not repeat it against the text field.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type } from "compose/ui/input/key";
// ```
import androidx.compose.ui.input.key.type

// What:     `import androidx.compose.ui.layout.Layout` arranges the step buttons and number in one or two rows.
// Why:      The control places its children itself so the narrow list pane stacks them without cutting the number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Layout } from "compose/ui/layout";
// ```
import androidx.compose.ui.layout.Layout

// What:     `import androidx.compose.ui.platform.LocalDensity` converts measured pixels to dp.
// Why:      The number cell width follows the measured width of its widest value at the current font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.platform.testTag` names the controls for the host wiring tests.
// Why:      Each target and the editing field are found by a stable tag in the layout and semantics cases.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.semantics.Role` marks the step and reset buttons as buttons.
// Why:      TalkBack announces each button with its role and its spoken description.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Role } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.Role

// What:     `import androidx.compose.ui.semantics.contentDescription` gives the number and step buttons their names.
// Why:      TalkBack reads the number with its name, value and unit, and each button with its action and next size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { contentDescription } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.contentDescription

// What:     `import androidx.compose.ui.semantics.semantics` attaches those spoken names to a target.
// Why:      A merged target reads one plain sentence instead of separate digits and unit fragments.
//
// In TS you'd write (pseudocode):
// ```ts
// import { semantics } from "compose/ui/semantics";
// ```
import androidx.compose.ui.semantics.semantics

// What:     `import androidx.compose.ui.text.AnnotatedString` wraps the measured text the cell width is sized for.
// Why:      TextMeasurer measures an AnnotatedString, and the widest allowed value plus its unit sets the cell width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString } from "compose/ui/text";
// ```
import androidx.compose.ui.text.AnnotatedString

// What:     `import androidx.compose.ui.text.TextRange` selects the whole old number when typing starts.
// Why:      D144 says a tap selects the old number, so the first digit replaces it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextRange } from "compose/ui/text";
// ```
import androidx.compose.ui.text.TextRange

// What:     `import androidx.compose.ui.text.input.TextFieldValue` holds the draft digits and their selection.
// Why:      The field can select the old number and accept or reject a whole change while keeping its selection.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextFieldValue } from "compose/ui/text/input";
// ```
import androidx.compose.ui.text.input.TextFieldValue

// What:     `import androidx.compose.ui.text.rememberTextMeasurer` measures the widest value the cell must hold.
// Why:      At the largest font size the cell still fits every digit and "MB" without cutting the number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rememberTextMeasurer } from "compose/ui/text";
// ```
import androidx.compose.ui.text.rememberTextMeasurer

// What:     `import androidx.compose.ui.text.style.TextAlign` centers the number and unit inside their cell.
// Why:      Centered digits beside the unit read as one value, as in the desktop stepper.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from "compose/ui/text/style";
// ```
import androidx.compose.ui.text.style.TextAlign

// What:     `import androidx.compose.ui.unit.Dp` is the density-independent length type of the cell and gaps.
// Why:      Every layout size is a `Dp` so the targets and spacing scale with the display density.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp

// What:     `import androidx.compose.ui.unit.dp` builds those density-independent lengths.
// Why:      The 48 dp target, cell width and gaps are written as `dp` literals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE` names the row for TalkBack.
// Why:      The number's spoken name begins with the setting's own title.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TRACK_LEVEL_MEMORY_SETTING_TITLE } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE

// What:     `import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_UNIT` is the unit beside the number.
// Why:      The cell, spoken description, supporting line and button labels all name the same unit.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TRACK_LEVEL_MEMORY_UNIT } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_UNIT

// What:     `import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit` is the choice the row edits.
// Why:      The row takes the current choice and hands each changed choice to the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb` gives the shown number.
// Why:      The number at rest shows Automatic's size while Automatic holds the setting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { effectiveTrackLevelMemoryLimitMb } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb

// What:     `import dev.monochromatic.musicplayer.core.isTrackLevelMemoryDigits` accepts a digit-only change.
// Why:      The field refuses letters, signs and a paste holding anything but digits.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTrackLevelMemoryDigits } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.isTrackLevelMemoryDigits

// What:     `import dev.monochromatic.musicplayer.core.memoryRangeMaxMb` is the widest value the cell must fit.
// Why:      The cell is sized to the device's largest allowed number plus its unit.
//
// In TS you'd write (pseudocode):
// ```ts
// import { memoryRangeMaxMb } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.memoryRangeMaxMb

// What:     `import dev.monochromatic.musicplayer.core.parseTypedTrackLevelMemoryMb` applies a draft number.
// Why:      Empty keeps the old value and an out-of-range number becomes the nearest allowed one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { parseTypedTrackLevelMemoryMb } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.parseTypedTrackLevelMemoryMb

// What:     `import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit` gives a button press's target.
// Why:      Minus and plus move to the next smaller or larger power of two in MB and stop at the range ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import { stepTrackLevelMemoryLimit } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription` speaks a button's action.
// Why:      Each step button says what it does and the size it leads to, or the boundary it cannot pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackLevelMemoryStepDescription } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine` words the row's second line.
// Why:      Automatic says its size on this device and a chosen size says "Up to N MB".
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackLevelMemorySupportingLine } from "./core/TrackLevelMemoryLimit";
// ```
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_ICON_GLYPH_DP` is the glyph size inside icon circles.
// Why:      The plus and minus glyphs keep the stock 24 dp size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SETTINGS_ICON_GLYPH_DP } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_GLYPH_DP

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_ICON_TITLE_GAP_DP` is the gap after the icon circle.
// Why:      The title starts at the same x as every other Settings row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SETTINGS_ICON_TITLE_GAP_DP } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_ICON_TITLE_GAP_DP

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_ROW_HEIGHT_DP` is the stock row height.
// Why:      The memory row keeps the same 72 dp minimum height as the other rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SETTINGS_ROW_HEIGHT_DP } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_HEIGHT_DP

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_ROW_INNER_PADDING_DP` is the row's inner padding.
// Why:      The row keeps the stock icon column and end padding.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SETTINGS_ROW_INNER_PADDING_DP } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_INNER_PADDING_DP

// What:     `internal const val TRACK_LEVEL_MEMORY_ROW_TAG` names the memory row for layout cases.
// Why:      The layout cases read the row's bounds to prove its controls fit without overlap or cutting.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_ROW_TAG = "track-level-memory-row";
// ```
/** Test tag of the whole Memory for track levels row. */
internal const val TRACK_LEVEL_MEMORY_ROW_TAG: String = "track-level-memory-row"

// What:     `internal const val TRACK_LEVEL_MEMORY_MINUS_TAG` names the smaller button.
// Why:      The layout cases measure its 48 dp target and its stacked place.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_MINUS_TAG = "track-level-memory-minus";
// ```
/** Test tag of the smaller-size step button. */
internal const val TRACK_LEVEL_MEMORY_MINUS_TAG: String = "track-level-memory-minus"

// What:     `internal const val TRACK_LEVEL_MEMORY_NUMBER_TAG` names the number target at rest.
// Why:      Cases check its 48 dp height, its outline, its spoken name and that a tap selects the old number.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_NUMBER_TAG = "track-level-memory-number";
// ```
/** Test tag of the number cell while it shows its value at rest. */
internal const val TRACK_LEVEL_MEMORY_NUMBER_TAG: String = "track-level-memory-number"

// What:     `internal const val TRACK_LEVEL_MEMORY_FIELD_TAG` names the editable number field while typing.
// Why:      Cases type into it, read its selection and press Done, Enter and Escape on it.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_FIELD_TAG = "track-level-memory-field";
// ```
/** Test tag of the editable number field while typing. */
internal const val TRACK_LEVEL_MEMORY_FIELD_TAG: String = "track-level-memory-field"

// What:     `internal const val TRACK_LEVEL_MEMORY_PLUS_TAG` names the larger button.
// Why:      Cases find the button, check its disabled state at the top of the range and read its bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_PLUS_TAG = "track-level-memory-plus";
// ```
/** Test tag of the larger-size step button. */
internal const val TRACK_LEVEL_MEMORY_PLUS_TAG: String = "track-level-memory-plus"

// What:     `internal const val TRACK_LEVEL_MEMORY_RESET_TAG` names the Reset to Automatic button.
// Why:      Cases check that the reset is active only while a size was chosen and returns to Automatic.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_RESET_TAG = "track-level-memory-reset";
// ```
/** Test tag of the Reset to Automatic button. */
internal const val TRACK_LEVEL_MEMORY_RESET_TAG: String = "track-level-memory-reset"

// What:     `internal const val TRACK_LEVEL_MEMORY_RESET_LABEL: String = "Reset to Automatic"` is the reset's name.
// Why:      The visible text is also what TalkBack reads for the reset button.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_RESET_LABEL = "Reset to Automatic";
// ```
/** Visible and spoken name of the reset button that returns the setting to Automatic. */
internal const val TRACK_LEVEL_MEMORY_RESET_LABEL: String = "Reset to Automatic"

// What:     `private val TRACK_LEVEL_MEMORY_TOUCH_TARGET: Dp = 48.dp` is the minimum size of each target.
// Why:      D144 and the Android touch rule make every control, the number included, at least 48 by 48 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_TOUCH_TARGET = 48;
// ```
/** Minimum width and height in dp of every target of the memory setting. */
private val TRACK_LEVEL_MEMORY_TOUCH_TARGET: Dp = 48.dp

// What:     `private val TRACK_LEVEL_MEMORY_NUMBER_MIN_WIDTH: Dp = 64.dp` is the narrowest number cell.
// Why:      A short value still leaves a comfortable target and lines the plus button up with its neighbours.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_NUMBER_MIN_WIDTH = 64;
// ```
/** Narrowest width in dp of the number and unit cell. */
private val TRACK_LEVEL_MEMORY_NUMBER_MIN_WIDTH: Dp = 64.dp

// What:     `private val TRACK_LEVEL_MEMORY_NUMBER_PADDING: Dp = 8.dp` is the horizontal padding of the cell.
// Why:      The digits and unit keep a small gap from the outline on both sides.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_NUMBER_PADDING = 8;
// ```
/** Horizontal padding in dp inside the number cell on each side. */
private val TRACK_LEVEL_MEMORY_NUMBER_PADDING: Dp = 8.dp

// What:     `private val TRACK_LEVEL_MEMORY_NUMBER_EXTRA_WIDTH: Dp = 20.dp` is added to the measured widest text.
// Why:      The measured text plus padding and the gap before the unit fits inside the cell at every font scale.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_NUMBER_EXTRA_WIDTH = 20;
// ```
/** Extra width in dp added to the measured widest value and unit when sizing the number cell. */
private val TRACK_LEVEL_MEMORY_NUMBER_EXTRA_WIDTH: Dp = 20.dp

// What:     `private val TRACK_LEVEL_MEMORY_CONTROL_GAP: Dp = 4.dp` is the gap between the control's parts.
// Why:      A small gap keeps the targets apart, and four dp lets the one-line control fit the narrow list pane.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_CONTROL_GAP = 4;
// ```
/** Gap in dp between the minus button, the number cell and the plus button. */
private val TRACK_LEVEL_MEMORY_CONTROL_GAP: Dp = 4.dp

// What:     `private val TRACK_LEVEL_MEMORY_NUMBER_RADIUS: Dp = 4.dp` is the corner radius of the number cell.
// Why:      The outline and the focus ring around the number share a small rounded corner.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_NUMBER_RADIUS = 4;
// ```
/** Corner radius in dp of the number cell's outline and focus ring. */
private val TRACK_LEVEL_MEMORY_NUMBER_RADIUS: Dp = 4.dp

// What:     `private val TRACK_LEVEL_MEMORY_STACK_GAP: Dp = 4.dp` is the gap under the stepper and above the reset.
// Why:      The reset button sits under the control with a small gap while its own 48 dp target holds its text.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_STACK_GAP = 4;
// ```
/** Gap in dp between the stepper, the reset button and the row's parts. */
private val TRACK_LEVEL_MEMORY_STACK_GAP: Dp = 4.dp

// What:     `@Composable internal fun trackLevelMemoryRow(...)` draws the Memory for track levels Settings row.
// Why:      D144 gives the setting its own row with icon, title, supporting line and the stepper control; the row
//           works in the one-pane and two-pane Settings and grows instead of cutting text at the largest font size.
//
// In TS you'd write (pseudocode):
// ```ts
// function TrackLevelMemoryRow(props: { icon; limit; deviceMemoryMb; textEndExtra; textBounds;
//   onChoose(limit): void; onEditingChanged(editing: boolean): void }): UIElement;
// ```
/**
 * Draws the Memory for track levels row with its icon, title, supporting line, stepper and reset button.
 *
 * @param icon leading Material Symbols icon of the Memory group.
 * @param limit the current memory limit choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes, which bounds the setting.
 * @param textEndExtra extra end inset that keeps the row's text clear of the crease.
 * @param textBounds modifier that reports the row's own text to its form, which answers the hinge strip from it (E3).
 * @param onChoose called with each changed choice the control produces.
 * @param onEditingChanged called true when typing begins and false when it ends or the row leaves composition.
 */
@Composable
internal fun trackLevelMemoryRow(
    icon: ImageVector,
    limit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    textEndExtra: Dp,
    textBounds: Modifier = Modifier,
    onChoose: (TrackLevelMemoryLimit) -> Unit,
    onEditingChanged: (Boolean) -> Unit,
) {
    // What:     `supportingText` is the row's second line, wording Automatic or the chosen size.
    // Why:      D144 says the supporting line says Automatic or the chosen size, computed by the pure rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const supportingText = trackLevelMemorySupportingLine(limit, deviceMemoryMb);
    // ```
    /** `supportingText` is the row's second line, wording Automatic or the chosen size. */
    val supportingText: String = trackLevelMemorySupportingLine(limit = limit, deviceMemoryMb = deviceMemoryMb)
    Row(
        modifier = Modifier.fillMaxWidth()
            .testTag(TRACK_LEVEL_MEMORY_ROW_TAG)
            .defaultMinSize(minHeight = SETTINGS_ROW_HEIGHT_DP.dp)
            .padding(
                start = SETTINGS_ROW_INNER_PADDING_DP.dp,
                end = SETTINGS_ROW_INNER_PADDING_DP.dp + textEndExtra,
                top = SETTINGS_ROW_VERTICAL_INSET,
                bottom = SETTINGS_ROW_VERTICAL_INSET,
            ),
        verticalAlignment = Alignment.Top,
    ) {
        settingsIconCircle(icon = icon)
        Spacer(modifier = Modifier.width(SETTINGS_ICON_TITLE_GAP_DP.dp))
        Column(modifier = Modifier.weight(1f).then(textBounds)) {
            Text(
                text = TRACK_LEVEL_MEMORY_SETTING_TITLE,
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.bodyLarge,
            )
            Spacer(modifier = Modifier.height(TRACK_LEVEL_MEMORY_STACK_GAP))
            Text(
                text = supportingText,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodyMedium,
            )
            Spacer(modifier = Modifier.height(SETTINGS_ROW_TEXT_FOLLOWING_GAP))
            trackLevelMemoryStepper(
                limit = limit,
                deviceMemoryMb = deviceMemoryMb,
                onChoose = onChoose,
                onEditingChanged = onEditingChanged,
            )
        }
    }
}

// What:     `@Composable private fun trackLevelMemoryStepper(...)` draws minus, number and plus with their state.
// Why:      The control owns the typed draft, its selection, its focus, the step descriptions and the button actions.
//
// In TS you'd write (pseudocode):
// ```ts
// function Stepper(props: { limit; deviceMemoryMb; onChoose; onEditingChanged }): UIElement;
// ```
/**
 * Draws the stepper: a 48 dp minus button, the number cell with its MB unit, and a 48 dp plus button.
 *
 * @param limit the current memory limit choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes.
 * @param onChoose called with each changed choice the stepper produces.
 * @param onEditingChanged called true when typing begins and false when it ends.
 */
@Composable
private fun trackLevelMemoryStepper(
    limit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    onChoose: (TrackLevelMemoryLimit) -> Unit,
    onEditingChanged: (Boolean) -> Unit,
) {
    // What:     `shownMb` is the whole-MB number the cell shows while not typing.
    // Why:      Automatic shows its own size, and a chosen size shows its clamped number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownMb = effectiveTrackLevelMemoryLimitMb(limit, deviceMemoryMb);
    // ```
    /** `shownMb` is the whole-MB number the cell shows while not typing. */
    val shownMb: Int = effectiveTrackLevelMemoryLimitMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    // What:     `shownText` is [shownMb] as the digits the cell holds and compares a draft with.
    // Why:      An untouched or empty draft keeps the old choice, while a changed number becomes a chosen size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownText = String(shownMb);
    // ```
    /** `shownText` is [shownMb] as the digits the cell holds and compares a draft with. */
    val shownText: String = shownMb.toString()
    // What:     `smallerTarget` is the choice the minus button leads to, or null at the one-megabyte floor.
    // Why:      The button's disabled state and its spoken description both come from this target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const smallerTarget = stepTrackLevelMemoryLimit(limit, false, deviceMemoryMb);
    // ```
    /** `smallerTarget` is the choice the minus button leads to, or null at the one-megabyte floor. */
    val smallerTarget: TrackLevelMemoryLimit? =
        stepTrackLevelMemoryLimit(limit = limit, larger = false, deviceMemoryMb = deviceMemoryMb)
    // What:     `largerTarget` is the choice the plus button leads to, or null at the device's memory.
    // Why:      The button's disabled state and its spoken description both come from this target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largerTarget = stepTrackLevelMemoryLimit(limit, true, deviceMemoryMb);
    // ```
    /** `largerTarget` is the choice the plus button leads to, or null at the device's memory. */
    val largerTarget: TrackLevelMemoryLimit? =
        stepTrackLevelMemoryLimit(limit = limit, larger = true, deviceMemoryMb = deviceMemoryMb)
    // What:     `smallerMb` is the whole-MB size the minus button leads to, or null at the floor.
    // Why:      D144 makes the minus button say the new size it leads to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const smallerMb = smallerTarget?.kind === "chosen" ? smallerTarget.megabytes : null;
    // ```
    /** `smallerMb` is the whole-MB size the minus button leads to, or null at the floor. */
    val smallerMb: Int? = (smallerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    // What:     `largerMb` is the whole-MB size the plus button leads to, or null at the top.
    // Why:      D144 makes the plus button say the new size it leads to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largerMb = largerTarget?.kind === "chosen" ? largerTarget.megabytes : null;
    // ```
    /** `largerMb` is the whole-MB size the plus button leads to, or null at the top. */
    val largerMb: Int? = (largerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    // What:     `smallerDescription` is the minus button's spoken name.
    // Why:      TalkBack reads what the button does and the size it leads to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const smallerDescription = trackLevelMemoryStepDescription(false, smallerMb, deviceMemoryMb);
    // ```
    /** `smallerDescription` is the minus button's spoken name. */
    val smallerDescription: String =
        trackLevelMemoryStepDescription(larger = false, targetMb = smallerMb, deviceMemoryMb = deviceMemoryMb)
    // What:     `largerDescription` is the plus button's spoken name.
    // Why:      TalkBack reads what the button does and the size it leads to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largerDescription = trackLevelMemoryStepDescription(true, largerMb, deviceMemoryMb);
    // ```
    /** `largerDescription` is the plus button's spoken name. */
    val largerDescription: String =
        trackLevelMemoryStepDescription(larger = true, targetMb = largerMb, deviceMemoryMb = deviceMemoryMb)
    // What:     `editing` is true while the number is being typed.
    // Why:      Only while typing do Escape and Back cancel, the field show its outline and shortcuts stay off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [editing, setEditing] = useState(false);
    // ```
    /** `editing` is true while the number is being typed. */
    var editing: Boolean by remember { mutableStateOf(false) }
    // What:     `draft` is the text and selection the editing field holds.
    // Why:      A tap selects the old number, and a refused non-digit change keeps the last valid draft.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [draft, setDraft] = useState(new TextFieldValue(""));
    // ```
    /** `draft` is the text and selection the editing field holds. */
    var draft: TextFieldValue by remember { mutableStateOf(TextFieldValue(text = shownText)) }
    // What:     `requestNumberFocus` asks the next frame to put focus on the number at rest.
    // Why:      Enter, Escape and Back return keyboard focus to the number after the field leaves composition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [requestNumberFocus, setRequestNumberFocus] = useState(false);
    // ```
    /** `requestNumberFocus` asks the next frame to put focus on the number at rest. */
    var requestNumberFocus: Boolean by remember { mutableStateOf(false) }
    // What:     `numberFocusRequester` focuses the number target at rest.
    // Why:      The keyboard returns to the number after typing ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numberFocusRequester = useRef(new FocusRequester());
    // ```
    /** `numberFocusRequester` focuses the number target at rest. */
    val numberFocusRequester: FocusRequester = remember { FocusRequester() }
    // What:     `fieldFocusRequester` focuses the editing field as soon as it composes.
    // Why:      A tap, Tab, Enter, Space or digit must put the caret in the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fieldFocusRequester = useRef(new FocusRequester());
    // ```
    /** `fieldFocusRequester` focuses the editing field as soon as it composes. */
    val fieldFocusRequester: FocusRequester = remember { FocusRequester() }

    // What:     `fun exitEditing(applyDraft, returnFocus)` ends typing and chooses the draft when asked.
    // Why:      Done, Enter, leaving the field, Escape, Back, a button press and the reset all share one end rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function exitEditing(applyDraft: boolean, returnFocus: boolean): void {
    //   if (!editing) return;
    //   const raw = draft.text;
    //   const changed = raw !== "" && raw !== shownText;
    //   setEditing(false); onEditingChanged(false); setDraft(new TextFieldValue(shownText));
    //   if (returnFocus) setRequestNumberFocus(true);
    //   if (applyDraft && changed) onChoose(Chosen(parse(raw, shownMb, deviceMemoryMb)));
    // }
    // ```
    /**
     * Ends typing. Applies the typed number when [applyDraft] is true and the text changed; an empty or unchanged
     * field keeps the old choice. Returns keyboard focus to the number when [returnFocus] is true.
     */
    fun exitEditing(applyDraft: Boolean, returnFocus: Boolean) {
        if (!editing) {
            return
        }
        // What:     `raw` is the typed digits before the state changes.
        // Why:      The parse and the unchanged comparison both read the text as it was left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const raw = draft.text;
        // ```
        /** `raw` is the typed digits before the state changes. */
        val raw: String = draft.text
        editing = false
        onEditingChanged(false)
        draft = TextFieldValue(text = shownText)
        if (returnFocus) {
            requestNumberFocus = true
        }
        if (applyDraft && raw.isNotEmpty() && raw != shownText) {
            // What:     `targetMb` is the draft parsed and clamped into this device's range.
            // Why:      D144 applies an out-of-range typed number as the nearest allowed one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const targetMb = parse(raw, shownMb, deviceMemoryMb);
            // ```
            /** `targetMb` is the draft parsed and clamped into this device's range. */
            val targetMb: Int = parseTypedTrackLevelMemoryMb(
                text = raw,
                oldValueMb = shownMb,
                deviceMemoryMb = deviceMemoryMb,
            )
            // What:     `TrackLevelMemoryLimit.Chosen(targetMb)` wraps the applied number as a chosen size.
            // Why:      Typing a number chooses that size and leaves Automatic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // onChoose({ kind: "chosen", megabytes: targetMb });
            // ```
            onChoose(TrackLevelMemoryLimit.Chosen(megabytes = targetMb))
        }
    }

    // What:     `fun cancelEditing()` puts the old number back and leaves the field.
    // Why:      D144 makes Escape and Back restore the old value without changing the setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function cancelEditing(): void { exitEditing(false, true); }
    // ```
    /** Ends typing without applying the draft, returning focus to the number target. */
    fun cancelEditing() {
        exitEditing(applyDraft = false, returnFocus = true)
    }

    // What:     `fun beginEditing(text, selectOld)` starts typing with [text] in the field.
    // Why:      A tap selects the old number, while a typed digit starts with that digit replacing the selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function beginEditing(text: string, selectOld: boolean): void {
    //   const selection = selectOld ? new TextRange(0, text.length) : new TextRange(text.length);
    //   setDraft(new TextFieldValue(text, selection));
    //   setEditing(true); onEditingChanged(true);
    // }
    // ```
    /**
     * Starts typing in the field with [text] as the draft, selecting all of it when [selectOld] is true.
     */
    fun beginEditing(text: String, selectOld: Boolean) {
        // What:     `selection` selects the whole old number for a tap and puts the caret after a typed digit.
        // Why:      D144 says a tap selects the old number so the first typed digit replaces it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selection = selectOld ? TextRange(0, text.length) : TextRange(text.length);
        // ```
        /** `selection` selects the whole old number for a tap and puts the caret after a typed digit. */
        val selection: TextRange = if (selectOld) TextRange(0, text.length) else TextRange(text.length)
        draft = TextFieldValue(text = text, selection = selection)
        editing = true
        onEditingChanged(true)
    }

    // What:     `fun step(larger)` applies a step button's move, first taking a typed draft as its base.
    // Why:      Desktop applies the draft before stepping, and applying the result directly is one changed choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function step(larger: boolean): void {
    //   if (editing) {
    //     const baseMb = parse(draft.text, shownMb, deviceMemoryMb);
    //     exitEditing(false, true);
    //     const target = step(Chosen(baseMb), larger, deviceMemoryMb);
    //     if (target) onChoose(target);
    //   } else {
    //     const target = step(limit, larger, deviceMemoryMb);
    //     if (target) onChoose(target);
    //   }
    // }
    // ```
    /**
     * Moves the limit one power of two in the pressed direction, using a typed draft's number as the base first.
     */
    fun step(larger: Boolean) {
        // What:     `baseLimit` is the choice the step counts from: the parsed draft while typing, else the limit.
        // Why:      A typed number steps on from what the person typed, and leaving Automatic steps from its size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const baseLimit = editing ? Chosen(parse(draft.text, shownMb, deviceMemoryMb)) : limit;
        // ```
        /** `baseLimit` is the choice the step counts from: the parsed draft while typing, else the limit. */
        val baseLimit: TrackLevelMemoryLimit = if (editing) {
            TrackLevelMemoryLimit.Chosen(
                megabytes = parseTypedTrackLevelMemoryMb(
                    text = draft.text,
                    oldValueMb = shownMb,
                    deviceMemoryMb = deviceMemoryMb,
                ),
            )
        } else {
            limit
        }
        if (editing) {
            exitEditing(applyDraft = false, returnFocus = true)
        }
        // What:     `target` is the choice the pressed direction leads to from [baseLimit], or null at an end.
        // Why:      Only a non-null target changes the setting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = stepTrackLevelMemoryLimit(baseLimit, larger, deviceMemoryMb);
        // ```
        /** `target` is the choice the pressed direction leads to from [baseLimit], or null at an end. */
        val target: TrackLevelMemoryLimit? =
            stepTrackLevelMemoryLimit(limit = baseLimit, larger = larger, deviceMemoryMb = deviceMemoryMb)
        if (target != null) {
            onChoose(target)
        }
    }

    // What:     `LaunchedEffect(editing, requestNumberFocus)` moves keyboard focus after the target composes.
    // Why:      The editing field is focused once it exists, and the number target is refocused after typing ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => {
    //   if (editing) fieldFocusRequester.requestFocus();
    //   else if (requestNumberFocus) { setRequestNumberFocus(false); numberFocusRequester.requestFocus(); }
    // }, [editing, requestNumberFocus]);
    // ```
    LaunchedEffect(editing, requestNumberFocus) {
        if (editing) {
            fieldFocusRequester.requestFocus()
        } else if (requestNumberFocus) {
            requestNumberFocus = false
            numberFocusRequester.requestFocus()
        }
    }

    // What:     `DisposableEffect(Unit) { onDispose { onEditingChanged(false) } }` clears the host's typing flag.
    // Why:      Leaving Settings while the field still edits must let the player's shortcuts return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => () => onEditingChanged(false), []);
    // ```
    DisposableEffect(Unit) {
        onDispose {
            onEditingChanged(false)
        }
    }

    // What:     `BackHandler(enabled = editing) { cancelEditing() }` restores the old number on system Back.
    // Why:      D144 makes Back restore the old value while typing instead of leaving Settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useBackHandler(editing, () => cancelEditing());
    // ```
    BackHandler(enabled = editing) {
        cancelEditing()
    }

    // What:     `density` converts the measured widest text into dp for the number cell width.
    // Why:      The cell is sized from its real widest content at the current display and font scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const density = useDensity();
    // ```
    /** `density` converts the measured widest text into dp for the number cell width. */
    val density = LocalDensity.current
    // What:     `textMeasurer` measures a text string in the current typography and density.
    // Why:      The widest allowed number plus "MB" must fit the cell at the largest font size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textMeasurer = useTextMeasurer();
    // ```
    /** `textMeasurer` measures a text string in the current typography and density. */
    val textMeasurer = rememberTextMeasurer()
    // What:     `numberStyle` is the body-large text style of the number and unit.
    // Why:      The measured widest value uses the exact style the cell draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numberStyle = MaterialTheme.typography.bodyLarge;
    // ```
    /** `numberStyle` is the body-large text style of the number and unit. */
    val numberStyle = MaterialTheme.typography.bodyLarge
    // What:     `widestNumberText` is the widest value the cell must show, the device's memory plus its unit.
    // Why:      Sizing the cell to it keeps the buttons still while the number changes and cuts nothing at any font.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const widestNumberText = `${memoryRangeMaxMb(deviceMemoryMb)} MB`;
    // ```
    /** `widestNumberText` is the widest value the cell must show, the device's memory plus its unit. */
    val widestNumberText: String = "${memoryRangeMaxMb(deviceMemoryMb)} $TRACK_LEVEL_MEMORY_UNIT"
    // What:     `widestNumberPx` is the measured width of [widestNumberText] in pixels.
    // Why:      The cell width in dp is derived from the text's own width, not a guessed digit count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const widestNumberPx = textMeasurer.measure(widestNumberText, numberStyle).size.width;
    // ```
    /** `widestNumberPx` is the measured width of [widestNumberText] in pixels. */
    val widestNumberPx: Int = remember(widestNumberText, numberStyle, density) {
        textMeasurer.measure(text = AnnotatedString(widestNumberText), style = numberStyle).size.width
    }
    // What:     `baseCellWidth` is the number cell's width in dp: its widest text plus padding, at least 64 dp.
    // Why:      Every value the range allows fits the cell without cutting, and the buttons keep a steady place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseCellWidth = Math.max(64, pxToDp(widestNumberPx) + 20);
    // ```
    /** `baseCellWidth` is the number cell's width in dp: its widest text plus padding, at least 64 dp. */
    val baseCellWidth: Dp = with(density) {
        maxOf(
            TRACK_LEVEL_MEMORY_NUMBER_MIN_WIDTH,
            widestNumberPx.toDp() + TRACK_LEVEL_MEMORY_NUMBER_EXTRA_WIDTH,
        )
    }
    // What:     `wordSpacePx` is the measured width of an ordinary space in the number's text style.
    // Why:      The number and its unit are separated by one word space, matching the desktop stepper's pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wordSpacePx = textMeasurer.measure(" ", numberStyle).size.width;
    // ```
    /** `wordSpacePx` is the measured width of an ordinary space in the number's text style. */
    val wordSpacePx: Int = remember(numberStyle, density) {
        textMeasurer.measure(text = AnnotatedString(" "), style = numberStyle).size.width
    }
    // What:     `wordSpaceWidth` is that measured space width in dp.
    // Why:      The cell's spacer takes the text style's own space width, not a fixed guess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wordSpaceWidth = pxToDp(wordSpacePx);
    // ```
    /** `wordSpaceWidth` is the measured width of an ordinary word space in dp. */
    val wordSpaceWidth: Dp = with(density) { wordSpacePx.toDp() }
    // What:     `imeBottomPx` is the height of the software keyboard inset in pixels, or zero when it is closed.
    // Why:      Its change re-runs the scroll request after the keyboard opens or closes while typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const imeBottomPx = WindowInsets.ime.getBottom(density);
    // ```
    /** `imeBottomPx` is the height of the software keyboard inset in pixels. */
    val imeBottomPx: Int = WindowInsets.ime.getBottom(density)
    // What:     `controlBringIntoView` asks the scrolling page to keep this stepper in view.
    // Why:      The whole control, border included, must stay above the keyboard while the number is edited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controlBringIntoView = useRef(new BringIntoViewRequester());
    // ```
    /** `controlBringIntoView` asks the scrolling page to keep this stepper in view. */
    val controlBringIntoView: BringIntoViewRequester = remember { BringIntoViewRequester() }
    // What:     `LaunchedEffect(editing, imeBottomPx)` scrolls the stepper into view while editing.
    // Why:      Focusing the field or the keyboard opening must leave the whole control above the keyboard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { if (editing) controlBringIntoView.bringIntoView(); }, [editing, imeBottomPx]);
    // ```
    LaunchedEffect(editing, imeBottomPx) {
        if (editing) {
            controlBringIntoView.bringIntoView()
        }
    }
    Column(
        modifier = Modifier.bringIntoViewRequester(controlBringIntoView),
        verticalArrangement = Arrangement.spacedBy(TRACK_LEVEL_MEMORY_STACK_GAP),
    ) {
    BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
        // What:     `cellWidth` is the cell width bounded by this control's available width.
        // Why:      Even in the narrowest list pane the cell never asks for more width than the row has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cellWidth = Math.min(baseCellWidth, maxWidth);
        // ```
        /** `cellWidth` is the cell width bounded by this control's available width. */
        val cellWidth: Dp = minOf(baseCellWidth, maxWidth)
        // What:     `gapPx` is the 8 dp gap between control parts in pixels for the custom layout.
        // Why:      The layout places children by pixel measurements.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gapPx = dpToPx(8);
        // ```
        /** `gapPx` is the 8 dp gap between control parts in pixels for the custom layout. */
        val gapPx: Int = with(density) { TRACK_LEVEL_MEMORY_CONTROL_GAP.roundToPx() }
        Layout(
            content = {
                memoryStepButton(
                    description = smallerDescription,
                    enabled = smallerTarget != null,
                    icon = SETTINGS_STEPPER_MINUS_ICON,
                    onClick = { step(larger = false) },
                    modifier = Modifier.testTag(TRACK_LEVEL_MEMORY_MINUS_TAG),
                )
                memoryNumberCell(
                    editing = editing,
                    draft = draft,
                    shownText = shownText,
                    cellWidth = cellWidth,
                    wordSpaceWidth = wordSpaceWidth,
                    numberFocusRequester = numberFocusRequester,
                    fieldFocusRequester = fieldFocusRequester,
                    onBeginEditing = { selectOld -> beginEditing(text = shownText, selectOld = selectOld) },
                    onDraftChange = { next -> draft = next },
                    onEnter = { exitEditing(applyDraft = true, returnFocus = true) },
                    onEscape = { cancelEditing() },
                    onFocusLost = { exitEditing(applyDraft = true, returnFocus = false) },
                    onRestStartEditingWithDigit = { digit -> beginEditing(text = digit, selectOld = false) },
                    onRestStep = { larger -> step(larger = larger) },
                )
                memoryStepButton(
                    description = largerDescription,
                    enabled = largerTarget != null,
                    icon = SETTINGS_STEPPER_PLUS_ICON,
                    onClick = { step(larger = true) },
                    modifier = Modifier.testTag(TRACK_LEVEL_MEMORY_PLUS_TAG),
                )
            },
            modifier = Modifier.fillMaxWidth(),
        ) { measurables, constraints ->
            // What:     `minusPlaceable`, `numberPlaceable` and `plusPlaceable` are the three children measured at
            //           their own sizes.
            // Why:      The layout needs each width to choose one row or a stacked arrangement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [minus, number, plus] = measurables.map((m) => m.measure(Constraints()));
            // ```
            /** `minusPlaceable`, `numberPlaceable` and `plusPlaceable` are the three children measured at */
            val minusPlaceable = measurables[0].measure(constraints = androidx.compose.ui.unit.Constraints())
            /** `minusPlaceable`, `numberPlaceable` and `plusPlaceable` are the three children measured at */
            val numberPlaceable = measurables[1].measure(constraints = androidx.compose.ui.unit.Constraints())
            /** `minusPlaceable`, `numberPlaceable` and `plusPlaceable` are the three children measured at */
            val plusPlaceable = measurables[2].measure(constraints = androidx.compose.ui.unit.Constraints())
            // What:     `rowWidth` is the width all three need side by side with the two gaps.
            // Why:      The control chooses the compact row exactly when its available width holds it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rowWidth = minus.width + gap + number.width + gap + plus.width;
            // ```
            /** `rowWidth` is the width all three need side by side with the two gaps. */
            val rowWidth: Int = minusPlaceable.width + gapPx + numberPlaceable.width + gapPx + plusPlaceable.width
            // What:     `stacked` says whether the buttons move under the number cell.
            // Why:      A narrow list pane or a large font stacks the control instead of cutting or overlapping it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stacked = rowWidth > constraints.maxWidth;
            // ```
            /** `stacked` says whether the buttons move under the number cell. */
            val stacked: Boolean = rowWidth > constraints.maxWidth
            if (!stacked) {
                // What:     `rowHeight` is the tallest child's height, which centers the two 48 dp buttons.
                // Why:      A taller number cell at a large font size keeps the row aligned.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rowHeight = Math.max(minus.height, Math.max(number.height, plus.height));
                // ```
                /** `rowHeight` is the tallest child's height, which centers the two 48 dp buttons. */
                val rowHeight: Int = maxOf(minusPlaceable.height, numberPlaceable.height, plusPlaceable.height)
                layout(width = constraints.maxWidth, height = rowHeight) {
                    /** `rowHeight` is the tallest child's height, which centers the two 48 dp buttons. */
                    val minusY: Int = (rowHeight - minusPlaceable.height) / 2
                    /** `rowHeight` is the tallest child's height, which centers the two 48 dp buttons. */
                    val numberY: Int = (rowHeight - numberPlaceable.height) / 2
                    /** `rowHeight` is the tallest child's height, which centers the two 48 dp buttons. */
                    val plusY: Int = (rowHeight - plusPlaceable.height) / 2
                    minusPlaceable.placeRelative(x = 0, y = minusY)
                    numberPlaceable.placeRelative(x = minusPlaceable.width + gapPx, y = numberY)
                    plusPlaceable.placeRelative(
                        x = minusPlaceable.width + gapPx + numberPlaceable.width + gapPx,
                        y = plusY,
                    )
                }
            } else {
                // What:     `totalHeight` is the number cell above the button row with one gap between.
                // Why:      The stacked layout reserves the height both rows need.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const totalHeight = number.height + gap + Math.max(minus.height, plus.height);
                // ```
                /** `totalHeight` is the number cell above the button row with one gap between. */
                val totalHeight: Int =
                    numberPlaceable.height + gapPx + maxOf(minusPlaceable.height, plusPlaceable.height)
                layout(width = constraints.maxWidth, height = totalHeight) {
                    /** `totalHeight` is the number cell above the button row with one gap between. */
                    val buttonsY: Int = numberPlaceable.height + gapPx
                    numberPlaceable.placeRelative(x = 0, y = 0)
                    minusPlaceable.placeRelative(x = 0, y = buttonsY)
                    plusPlaceable.placeRelative(x = minusPlaceable.width + gapPx, y = buttonsY)
                }
            }
        }
    }
    trackLevelMemoryReset(
        limit = limit,
        onReset = {
            if (editing) {
                cancelEditing()
            }
            onChoose(TrackLevelMemoryLimit.Automatic)
        },
    )
    }
}

// What:     `@Composable private fun memoryStepButton(...)` draws one 48 dp step button.
// Why:      The minus and plus buttons share one target size, shape, focus ring, disabled look and spoken role.
//
// In TS you'd write (pseudocode):
// ```ts
// function StepButton(props: { description; enabled; icon; onClick; modifier }): UIElement;
// ```
/**
 * Draws one step button: a 48 dp target with a filled circle when enabled and an outlined circle when disabled.
 *
 * @param description what TalkBack reads, naming the action and the size it leads to.
 * @param enabled false at the end of the range, when the button draws outlined and does nothing.
 * @param icon the embedded minus or plus glyph.
 * @param onClick runs the step when the button is enabled.
 * @param modifier test tag and other caller modifiers.
 */
@Composable
private fun memoryStepButton(
    description: String,
    enabled: Boolean,
    icon: ImageVector,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    // What:     `shape` is the circular shape of the button's circle, ripple and focus ring.
    // Why:      The clip and the ring follow the same round edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = CircleShape;
    // ```
    /** `shape` is the circular shape of the button's circle, ripple and focus ring. */
    val shape = CircleShape
    // What:     `fill` is the enabled button's secondary-container fill, transparent when disabled.
    // Why:      The fill's presence shows the enabled state beside the glyph's color.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fill = enabled ? secondaryContainer : Color.Transparent;
    // ```
    /** `fill` is the enabled button's secondary-container fill, transparent when disabled. */
    val fill: Color = if (enabled) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent
    // What:     `outline` is the disabled button's border color, transparent when enabled.
    // Why:      The border's presence is the second visible channel of the disabled state (CXD).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outline = enabled ? Color.Transparent : outlineVariant;
    // ```
    /** `outline` is the disabled button's border color, transparent when enabled. */
    val outline: Color = if (enabled) Color.Transparent else MaterialTheme.colorScheme.outlineVariant
    // What:     `tint` is the glyph's color: on-secondary-container when enabled and faded on-surface when disabled.
    // Why:      The glyph color is the third channel of the enabled state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tint = enabled ? onSecondaryContainer : onSurface.copy({ alpha: 0.38 });
    // ```
    /** `tint` is the glyph's color: on-secondary-container when enabled and faded on-surface when disabled. */
    val tint: Color = if (enabled) {
        MaterialTheme.colorScheme.onSecondaryContainer
    } else {
        MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
    }
    Box(
        modifier = modifier
            .size(TRACK_LEVEL_MEMORY_TOUCH_TARGET)
            .focusRing(shape)
            .clip(shape)
            .background(fill)
            .border(width = 1.dp, color = outline, shape = shape)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = icon,
            contentDescription = description,
            modifier = Modifier.size(SETTINGS_ICON_GLYPH_DP.dp),
            tint = tint,
        )
    }
}

// What:     `@Composable private fun memoryNumberCell(...)` draws the outlined number and MB unit.
// Why:      At rest it is a focusable target that starts typing; while typing it is a digit-only text field.
//
// In TS you'd write (pseudocode):
// ```ts
// function NumberCell(props: { editing; draft; shownText; cellWidth; ... }): UIElement;
// ```
/**
 * Draws the outlined number cell: the value and its MB unit at rest, or the editable digit field while typing.
 *
 * @param editing true while the number is being typed.
 * @param draft the editing field's text and selection.
 * @param shownText the applied number as digits, shown at rest and restored on Escape.
 * @param cellWidth width of the cell, sized to the widest allowed value at the current font scale.
 * @param wordSpaceWidth width of one ordinary word space in the number's text style.
 * @param numberFocusRequester focuses the number target at rest.
 * @param fieldFocusRequester focuses the editing field.
 * @param onBeginEditing starts typing, selecting the old number when the flag is true.
 * @param onDraftChange receives each accepted digit-only change.
 * @param onEnter applies the draft on Enter or Done.
 * @param onEscape cancels typing and restores the old number.
 * @param onFocusLost applies the draft when keyboard focus leaves the field.
 * @param onRestStartEditingWithDigit starts typing with a typed digit replacing the old number.
 * @param onRestStep steps the limit with Left or Right on the focused number at rest.
 */
@Composable
private fun memoryNumberCell(
    editing: Boolean,
    draft: TextFieldValue,
    shownText: String,
    cellWidth: Dp,
    wordSpaceWidth: Dp,
    numberFocusRequester: FocusRequester,
    fieldFocusRequester: FocusRequester,
    onBeginEditing: (Boolean) -> Unit,
    onDraftChange: (TextFieldValue) -> Unit,
    onEnter: () -> Unit,
    onEscape: () -> Unit,
    onFocusLost: () -> Unit,
    onRestStartEditingWithDigit: (String) -> Unit,
    onRestStep: (Boolean) -> Unit,
) {
    // What:     `shape` is the number cell's rounded corner shape.
    // Why:      The outline and the focus ring follow the cell's own corners.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = RoundedCornerShape(4.dp);
    // ```
    /** `shape` is the number cell's rounded corner shape. */
    val shape = RoundedCornerShape(TRACK_LEVEL_MEMORY_NUMBER_RADIUS)
    // What:     `outlineColor` is the primary role while editing and the outline role at rest.
    // Why:      The outline is visible at rest and gains the accent while the field is active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outlineColor = editing ? primary : outline;
    // ```
    /** `outlineColor` is the primary role while editing and the outline role at rest. */
    val outlineColor: Color = if (editing) {
        MaterialTheme.colorScheme.primary
    } else {
        MaterialTheme.colorScheme.outline
    }
    // What:     `outlineWidth` is 2 dp while editing and 1 dp at rest.
    // Why:      The active field's outline is visibly stronger without changing the cell's size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outlineWidth = editing ? 2.dp : 1.dp;
    // ```
    /** `outlineWidth` is 2 dp while editing and 1 dp at rest. */
    val outlineWidth: Dp = if (editing) 2.dp else 1.dp
    // What:     `spokenValue` is the number TalkBack reads, the draft while typing or the shown number at rest.
    // Why:      D144 makes TalkBack read the number with its name, value and unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spokenValue = draft.text === "" ? shownText : draft.text;
    // ```
    /** `spokenValue` is the number TalkBack reads, the draft while typing or the shown number at rest. */
    val spokenValue: String = if (editing && draft.text.isNotEmpty()) draft.text else shownText
    // What:     `numberLabel` is the number target's spoken name, value and unit.
    // Why:      TalkBack reads the setting's name, the value and MB as one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numberLabel = `${TRACK_LEVEL_MEMORY_SETTING_TITLE}, ${spokenValue} ${TRACK_LEVEL_MEMORY_UNIT}`;
    // ```
    /** `numberLabel` is the number target's spoken name, value and unit. */
    val numberLabel: String =
        "$TRACK_LEVEL_MEMORY_SETTING_TITLE, $spokenValue $TRACK_LEVEL_MEMORY_UNIT"
    // What:     `cellDensity` converts the draft's measured width to pixels and dp for the editing field.
    // Why:      The field takes only its own text width, so the number and unit sit centred together as a pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cellDensity = useDensity();
    // ```
    /** `cellDensity` converts the draft's measured width for the editing field. */
    val cellDensity = LocalDensity.current
    // What:     `cellTextMeasurer` measures the draft digits in the number's text style.
    // Why:      The field's width follows the current draft so one digit and the widest number both centre with MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cellTextMeasurer = useTextMeasurer();
    // ```
    /** `cellTextMeasurer` measures the draft digits in the number's text style. */
    val cellTextMeasurer = rememberTextMeasurer()
    // What:     `cellNumberStyle` is the body-large style the editing field draws with.
    // Why:      Measuring the draft with the same style gives the field's exact rendered text width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cellNumberStyle = MaterialTheme.typography.bodyLarge;
    // ```
    /** `cellNumberStyle` is the body-large style the editing field draws with. */
    val cellNumberStyle = MaterialTheme.typography.bodyLarge
    // What:     `draftWidthPx` is the measured width of the draft text in pixels, or a space when it is empty.
    // Why:      An empty draft still needs a caret-sized field, and a typed digit gives the field its own width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const draftWidthPx = cellTextMeasurer.measure(draft.text || " ", cellNumberStyle).size.width;
    // ```
    /** `draftWidthPx` is the measured width of the draft text in pixels. */
    val draftWidthPx: Int = remember(draft.text, cellNumberStyle, cellDensity) {
        cellTextMeasurer.measure(
            text = AnnotatedString(if (draft.text.isEmpty()) " " else draft.text),
            style = cellNumberStyle,
        ).size.width
    }
    // What:     `draftWidth` is the editing field's width in dp.
    // Why:      Narrowing the field to the digits lets the Row centre the number and unit as one pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const draftWidth = pxToDp(draftWidthPx);
    // ```
    /** `draftWidth` is the editing field's width in dp. */
    val draftWidth: Dp = with(cellDensity) { draftWidthPx.toDp() }
    // What:     `cellModifier` carries the shared width, height, ring and outline of all cell states.
    // Why:      The cell keeps the same 48 dp target and outline at rest and while editing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cellModifier = Modifier.width(cellWidth).defaultMinSize(minHeight = 48)
    //   .focusRing(shape).clip(shape).border(outlineWidth, outlineColor, shape).padding(8.dp);
    // ```
    /** `cellModifier` carries the shared width, height, ring and outline of all cell states. */
    val restModifier: Modifier = if (editing) {
        Modifier
    } else {
        Modifier
            .semantics { contentDescription = numberLabel }
            .focusRequester(numberFocusRequester)
            .onPreviewKeyEvent { event ->
                if (event.type != KeyEventType.KeyDown) {
                    return@onPreviewKeyEvent false
                }
                if (event.isCtrlPressed || event.isAltPressed || event.isMetaPressed) {
                    return@onPreviewKeyEvent false
                }
                // What:     `keyCode` is the Android key code of the pressed key.
                // Why:      The digit keys are recognized by the same range the host keyboard uses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const keyCode = event.nativeKeyEvent.keyCode;
                // ```
                /** `keyCode` is the Android key code of the pressed key. */
                val keyCode: Int = event.key.nativeKeyCode
                if (keyCode in AndroidKeyEvent.KEYCODE_0..AndroidKeyEvent.KEYCODE_9) {
                    // What:     `digit` is the character of the pressed digit key.
                    // Why:      Typing a digit starts editing with that digit in place of the old selected number.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const digit = String.fromCharCode(keyCode - KEYCODE_0 + 48);
                    // ```
                    /** `digit` is the character of the pressed digit key. */
                    val digit: String = ('0' + (keyCode - AndroidKeyEvent.KEYCODE_0)).toString()
                    onRestStartEditingWithDigit(digit)
                    return@onPreviewKeyEvent true
                }
                if (event.key == Key.Enter || event.key == Key.NumPadEnter || event.key == Key.Spacebar) {
                    onBeginEditing(true)
                    return@onPreviewKeyEvent true
                }
                if (event.key == Key.DirectionLeft) {
                    onRestStep(false)
                    return@onPreviewKeyEvent true
                }
                if (event.key == Key.DirectionRight) {
                    onRestStep(true)
                    return@onPreviewKeyEvent true
                }
                false
            }
            .clickable(onClick = { onBeginEditing(true) })
    }
    Row(
        modifier = Modifier
            .width(cellWidth)
            .defaultMinSize(minHeight = TRACK_LEVEL_MEMORY_TOUCH_TARGET)
            .testTag(TRACK_LEVEL_MEMORY_NUMBER_TAG)
            .focusRing(shape)
            .clip(shape)
            .border(width = outlineWidth, color = outlineColor, shape = shape)
            .then(restModifier)
            .padding(horizontal = TRACK_LEVEL_MEMORY_NUMBER_PADDING),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (editing) {
            /** True once this editing field held focus, so its first unfocused frame does not end editing. */
            var fieldHadFocus: Boolean by remember { mutableStateOf(false) }
            BasicTextField(
                value = draft,
                onValueChange = { next ->
                    if (isTrackLevelMemoryDigits(next.text)) {
                        onDraftChange(next)
                    }
                },
                modifier = Modifier
                    .width(draftWidth)
                    .focusRequester(fieldFocusRequester)
                    .onFocusChanged { focusState ->
                        if (focusState.isFocused) {
                            fieldHadFocus = true
                        } else if (fieldHadFocus) {
                            fieldHadFocus = false
                            onFocusLost()
                        }
                    }
                    .onPreviewKeyEvent { event ->
                        if (event.type != KeyEventType.KeyDown) {
                            return@onPreviewKeyEvent false
                        }
                        if (event.key == Key.Escape) {
                            onEscape()
                            return@onPreviewKeyEvent true
                        }
                        if (event.key == Key.Enter || event.key == Key.NumPadEnter) {
                            onEnter()
                            return@onPreviewKeyEvent true
                        }
                        false
                    }
                    .semantics { contentDescription = numberLabel }
                    .testTag(TRACK_LEVEL_MEMORY_FIELD_TAG),
                singleLine = true,
                textStyle = MaterialTheme.typography.bodyLarge.copy(
                    color = MaterialTheme.colorScheme.onSurface,
                    textAlign = TextAlign.Center,
                ),
                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                keyboardOptions = KeyboardOptions(
                    keyboardType = androidx.compose.ui.text.input.KeyboardType.Number,
                    imeAction = androidx.compose.ui.text.input.ImeAction.Done,
                ),
                keyboardActions = KeyboardActions(onDone = { onEnter() }),
            )
        } else {
            Text(
                text = shownText,
                color = MaterialTheme.colorScheme.onSurface,
                style = MaterialTheme.typography.bodyLarge,
            )
        }
        Spacer(modifier = Modifier.width(wordSpaceWidth))
        Text(
            text = TRACK_LEVEL_MEMORY_UNIT,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            style = MaterialTheme.typography.bodyLarge,
        )
    }
}

// What:     `@Composable private fun trackLevelMemoryReset(...)` draws the Reset to Automatic button.
// Why:      D144 makes the reset active only while a size was chosen and return the setting to Automatic.
//
// In TS you'd write (pseudocode):
// ```ts
// function Reset(props: { limit; onChoose }): UIElement;
// ```
/**
 * Draws the Reset to Automatic button, enabled only when [limit] is a chosen size.
 *
 * @param limit the current memory limit choice; Automatic disables the button.
 * @param onReset runs when the enabled button is pressed, canceling a draft and choosing Automatic.
 */
@Composable
private fun trackLevelMemoryReset(
    limit: TrackLevelMemoryLimit,
    onReset: () -> Unit,
) {
    // What:     `canReset` is true while a size was chosen and false while Automatic holds.
    // Why:      D144 makes the reset active only when a size was chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const canReset = limit.kind !== "automatic";
    // ```
    /** `canReset` is true while a size was chosen and false while Automatic holds. */
    val canReset: Boolean = limit != TrackLevelMemoryLimit.Automatic
    TextButton(
        onClick = onReset,
        enabled = canReset,
        modifier = Modifier
            .testTag(TRACK_LEVEL_MEMORY_RESET_TAG)
            .defaultMinSize(minHeight = TRACK_LEVEL_MEMORY_TOUCH_TARGET)
            .focusRing(CircleShape),
        contentPadding = PaddingValues(horizontal = 0.dp, vertical = 8.dp),
    ) {
        Text(
            text = TRACK_LEVEL_MEMORY_RESET_LABEL,
            style = MaterialTheme.typography.labelLarge,
        )
    }
}
