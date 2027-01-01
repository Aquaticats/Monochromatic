// What:     `package dev.monochromatic.musicplayer` places this file beside the other player composables.
// Why:      The player screen draws the message without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.layout.Arrangement` brings in how a row or column spaces its children.
// Why:      The two buttons keep a fixed gap, side by side or wrapped.
//
// In TS you'd write (pseudocode):
// ```ts
// const gap = 'column-gap';
// ```
import androidx.compose.foundation.layout.Arrangement
// What:     `import androidx.compose.foundation.layout.Box` brings in a container that stacks children; here each
//           holds one block that may hop the hinge.
// Why:      A hop moves one whole block.
//
// In TS you'd write (pseudocode):
// ```ts
// <div />
// ```
import androidx.compose.foundation.layout.Box
// What:     `import androidx.compose.foundation.layout.BoxWithConstraints` brings in a box whose content can read the
//           room it was given.
// Why:      An area too short for pinned buttons scrolls as a whole.
//
// In TS you'd write (pseudocode):
// ```ts
// const { height } = useElementSize(ref);
// ```
import androidx.compose.foundation.layout.BoxWithConstraints
// What:     `import androidx.compose.foundation.layout.Column` brings in a container that lays children out top to
//           bottom, a flexbox column.
// Why:      Words above, buttons below.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ flexDirection: 'column' }} />
// ```
import androidx.compose.foundation.layout.Column
// What:     `import androidx.compose.foundation.layout.ExperimentalLayoutApi` brings in the marker a caller opts
//           into for layout composables that may still change.
// Why:      `FlowRow` carries it in this Compose version.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent
// ```
import androidx.compose.foundation.layout.ExperimentalLayoutApi
// What:     `import androidx.compose.foundation.layout.FlowRow` brings in a row that wraps to the next line when
//           its children do not fit, `flex-wrap: wrap`.
// Why:      The buttons stand beside each other and wrap at large text.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ flexWrap: 'wrap' }} />
// ```
import androidx.compose.foundation.layout.FlowRow
// What:     `import androidx.compose.foundation.layout.Row` brings in a container that lays children out side by side.
// Why:      The loading spinner stands beside its words.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ display: 'flex' }} />
// ```
import androidx.compose.foundation.layout.Row
// What:     `import androidx.compose.foundation.layout.WindowInsets` brings in the strips of the window that the
//           system draws over.
// Why:      The unfolded pane reaches the navigation bar.
//
// In TS you'd write (pseudocode):
// ```ts
// const insets = 'env(safe-area-inset-bottom)';
// ```
import androidx.compose.foundation.layout.WindowInsets
// What:     `import androidx.compose.foundation.layout.fillMaxSize` brings in the modifier that takes all the room
//           the parent offers.
// Why:      The pane takes the place of the track list.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { width: '100%', height: '100%' };
// ```
import androidx.compose.foundation.layout.fillMaxSize
// What:     `import androidx.compose.foundation.layout.heightIn` brings in the modifier that bounds a height from
//           below or above.
// Why:      A button keeps at least the touch target.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { minHeight: 48 };
// ```
import androidx.compose.foundation.layout.heightIn
// What:     `import androidx.compose.foundation.layout.navigationBars` brings in the inset of the system navigation
//           bar.
// Why:      Only the pane that reaches the screen edge pads it.
//
// In TS you'd write (pseudocode):
// ```ts
// const bar = 'env(safe-area-inset-bottom)';
// ```
import androidx.compose.foundation.layout.navigationBars
// What:     `import androidx.compose.foundation.layout.padding` brings in the modifier that insets content.
// Why:      The words stand where a row title would.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { padding: 16 };
// ```
import androidx.compose.foundation.layout.padding
// What:     `import androidx.compose.foundation.layout.size` brings in the modifier that fixes width and height.
// Why:      The spinner is small.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { width: 20, height: 20 };
// ```
import androidx.compose.foundation.layout.size
// What:     `import androidx.compose.foundation.layout.windowInsetsPadding` brings in the modifier that pads by a
//           system inset.
// Why:      Used with the navigation bar inset.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { paddingBottom: insets };
// ```
import androidx.compose.foundation.layout.windowInsetsPadding
// What:     `import androidx.compose.foundation.rememberScrollState` brings in the holder of a scroll position that
//           survives redraws.
// Why:      The message scrolls when the text is large and the pane is short.
//
// In TS you'd write (pseudocode):
// ```ts
// const ref = useRef(0);
// ```
import androidx.compose.foundation.rememberScrollState
// What:     `import androidx.compose.foundation.shape.CircleShape` brings in the fully rounded outline.
// Why:      The focus ring follows the pill of a button.
//
// In TS you'd write (pseudocode):
// ```ts
// const radius = '9999px';
// ```
import androidx.compose.foundation.shape.CircleShape
// What:     `import androidx.compose.foundation.verticalScroll` brings in the modifier that lets a column scroll.
// Why:      Nothing is out of reach at large text.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { overflowY: 'auto' };
// ```
import androidx.compose.foundation.verticalScroll
// What:     `import androidx.compose.material3.Button` brings in the filled Material button.
// Why:      It is the action that leads on.
//
// In TS you'd write (pseudocode):
// ```ts
// <button />
// ```
import androidx.compose.material3.Button
// What:     `import androidx.compose.material3.CircularProgressIndicator` brings in the spinning progress ring.
// Why:      It shows that the library is being read.
//
// In TS you'd write (pseudocode):
// ```ts
// <progress />
// ```
import androidx.compose.material3.CircularProgressIndicator
// What:     `import androidx.compose.material3.MaterialTheme` brings in the reader of the active theme.
// Why:      The words take the player's own text sizes and inks.
//
// In TS you'd write (pseudocode):
// ```ts
// const theme = useTheme();
// ```
import androidx.compose.material3.MaterialTheme
// What:     `import androidx.compose.material3.OutlinedButton` brings in the outlined Material button.
// Why:      It is the second way on.
//
// In TS you'd write (pseudocode):
// ```ts
// <button className="outlined" />
// ```
import androidx.compose.material3.OutlinedButton
// What:     `import androidx.compose.material3.Text` brings in the text element.
// Why:      It draws the words.
//
// In TS you'd write (pseudocode):
// ```ts
// <span />
// ```
import androidx.compose.material3.Text
// What:     `import androidx.compose.runtime.Composable` brings in the marker of a function that draws UI.
// Why:      Every drawing function carries it.
//
// In TS you'd write (pseudocode):
// ```ts
// // a component function
// ```
import androidx.compose.runtime.Composable
// What:     `import androidx.compose.runtime.LaunchedEffect` brings in an effect that runs when its keys change.
// Why:      It times the loading notice and hands TalkBack the words.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => {}, [key]);
// ```
import androidx.compose.runtime.LaunchedEffect
// What:     `import androidx.compose.runtime.SideEffect` brings in an effect that runs after every successful redraw.
// Why:      It forgets hinge blocks that are no longer drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => {});
// ```
import androidx.compose.runtime.SideEffect
// What:     `import androidx.compose.runtime.derivedStateOf` brings in a value computed from other state that
//           redraws only when the result changes.
// Why:      The hinge strip changes rarely.
//
// In TS you'd write (pseudocode):
// ```ts
// const v = useMemo(compute, [deps]);
// ```
import androidx.compose.runtime.derivedStateOf
// What:     `import androidx.compose.runtime.getValue` brings in the operator that lets `by` read a state holder as
//           a plain value.
// Why:      The `by` declarations below need it.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent
// ```
import androidx.compose.runtime.getValue
// What:     `import androidx.compose.runtime.mutableStateOf` brings in a holder whose change redraws its readers.
// Why:      The spoken words and the loading flag are state.
//
// In TS you'd write (pseudocode):
// ```ts
// const [v, setV] = useState(init);
// ```
import androidx.compose.runtime.mutableStateOf
// What:     `import androidx.compose.runtime.remember` brings in keeping a value across redraws.
// Why:      State must outlive one redraw.
//
// In TS you'd write (pseudocode):
// ```ts
// const v = useRef(init);
// ```
import androidx.compose.runtime.remember
// What:     `import androidx.compose.runtime.setValue` brings in the operator that lets `by` write a state holder.
// Why:      The effects write the holders.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent
// ```
import androidx.compose.runtime.setValue
// What:     `import androidx.compose.ui.Modifier` brings in the chain of layout and behaviour settings of an element.
// Why:      The caller places the pane.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = {};
// ```
import androidx.compose.ui.Modifier
// What:     `import androidx.compose.ui.platform.LocalDensity` brings in the pixels per dp and the font scale of
//           the screen.
// Why:      Line heights in sp become dp here.
//
// In TS you'd write (pseudocode):
// ```ts
// const ratio = window.devicePixelRatio;
// ```
import androidx.compose.ui.platform.LocalDensity
// What:     `import androidx.compose.ui.platform.testTag` brings in a name a test finds an element by.
// Why:      Tests read the bounds of the list area.
//
// In TS you'd write (pseudocode):
// ```ts
// <div data-testid="x" />
// ```
import androidx.compose.ui.platform.testTag
// What:     `import androidx.compose.ui.semantics.LiveRegionMode` brings in how urgently a screen reader speaks a
//           change: `Polite` waits for a pause.
// Why:      The message must not cut off other speech.
//
// In TS you'd write (pseudocode):
// ```ts
// 'polite'
// ```
import androidx.compose.ui.semantics.LiveRegionMode
// What:     `import androidx.compose.ui.semantics.clearAndSetSemantics` brings in the modifier that replaces what a
//           screen reader learns from a subtree.
// Why:      The headline and sentence are one thing to TalkBack.
//
// In TS you'd write (pseudocode):
// ```ts
// <div aria-label="x"><span aria-hidden /></div>
// ```
import androidx.compose.ui.semantics.clearAndSetSemantics
// What:     `import androidx.compose.ui.semantics.contentDescription` brings in the spoken name of an element.
// Why:      It holds the whole message.
//
// In TS you'd write (pseudocode):
// ```ts
// ariaLabel
// ```
import androidx.compose.ui.semantics.contentDescription
// What:     `import androidx.compose.ui.semantics.heading` brings in the mark of a heading.
// Why:      TalkBack can jump to the message.
//
// In TS you'd write (pseudocode):
// ```ts
// <h2 />
// ```
import androidx.compose.ui.semantics.heading
// What:     `import androidx.compose.ui.semantics.liveRegion` brings in the mark of an element whose changes are
//           spoken.
// Why:      The message is read when it comes.
//
// In TS you'd write (pseudocode):
// ```ts
// ariaLive
// ```
import androidx.compose.ui.semantics.liveRegion
// What:     `import androidx.compose.ui.text.TextMeasurer` names Compose's measure cache for laying out text without
//           drawing it.
// Why:      The shared headline's Rust shaping is not present on Android, so the pane balances its lines here.
//
// In TS you'd write (pseudocode):
// ```ts
// type TextMeasurer = { measure(text: string, style: TextStyle): TextLayoutResult };
// ```
import androidx.compose.ui.text.TextMeasurer
// What:     `import androidx.compose.ui.text.TextStyle` names the text style a measurement lays out.
// Why:      The measured headline must use the same font, size and weight the generated Text draws with.
//
// In TS you'd write (pseudocode):
// ```ts
// type TextStyle = { fontFamily: FontFamily; fontSize: TextUnit; fontWeight: FontWeight };
// ```
import androidx.compose.ui.text.TextStyle
// What:     `import androidx.compose.ui.text.rememberTextMeasurer` brings the remembered text measure cache.
// Why:      Balancing a headline measures its lines with Compose's own line breaker (D150).
//
// In TS you'd write (pseudocode):
// ```ts
// const measurer = useTextMeasurer();
// ```
import androidx.compose.ui.text.rememberTextMeasurer
// What:     `import androidx.compose.ui.text.style.LineBreak` brings in how a paragraph chooses its line breaks;
//           `Heading` evens the line lengths.
// Why:      A headline on two lines breaks into about equal ones (D150).
//
// In TS you'd write (pseudocode):
// ```ts
// const style = { textWrap: 'balance' };
// ```
import androidx.compose.ui.text.style.LineBreak
// What:     `import androidx.compose.ui.text.style.TextOverflow` brings in how text too long for its box is cut.
// Why:      Measuring the headline cuts nothing; the long text wraps onto its balanced lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const overflow = 'clip';
// ```
import androidx.compose.ui.text.style.TextOverflow
// What:     `import androidx.compose.ui.unit.Density` names the window's pixel density and system text scale together.
// Why:      The balanced headline is measured at the same density and text size the generated Text draws with.
//
// In TS you'd write (pseudocode):
// ```ts
// type Density = { density: number; fontScale: number };
// ```
import androidx.compose.ui.unit.Density
// What:     `import androidx.compose.ui.unit.Constraints` bounds the width a measured headline may take.
// Why:      The balanced break depends on the room the pane gives the words.
//
// In TS you'd write (pseudocode):
// ```ts
// type Constraints = { maxWidth: number | undefined };
// ```
import androidx.compose.ui.unit.Constraints
// What:     `import androidx.compose.ui.unit.Dp` brings in the length unit that is independent of pixel density.
// Why:      Insets are written in it.
//
// In TS you'd write (pseudocode):
// ```ts
// type Dp = number;
// ```
import androidx.compose.ui.unit.Dp
// What:     `import androidx.compose.ui.unit.dp` brings in the suffix that makes a number a length.
// Why:      Insets are written in it.
//
// In TS you'd write (pseudocode):
// ```ts
// const px = (n: number) => n;
// ```
import androidx.compose.ui.unit.dp
// What:     `import androidx.compose.ui.unit.sp` brings in the scaled-pixel suffix for text sizes.
// Why:      The measured headline uses the same scaled size the generated Text draws.
//
// In TS you'd write (pseudocode):
// ```ts
// const size = '16sp';
// ```
import androidx.compose.ui.unit.sp
// What:     `import androidx.compose.ui.platform.LocalLayoutDirection` reads whether the window reads right to left.
// Why:      The shared pane's left and right insets are physical, while the pane clearance is at the reading start.
//
// In TS you'd write (pseudocode):
// ```ts
// const direction = useContext(LayoutDirection);
// ```
import androidx.compose.ui.platform.LocalLayoutDirection
// What:     `import androidx.compose.ui.unit.LayoutDirection` names the two reading directions.
// Why:      It maps the start and end clearance onto the shared pane's physical left and right insets.
//
// In TS you'd write (pseudocode):
// ```ts
// type LayoutDirection = 'ltr' | 'rtl';
// ```
import androidx.compose.ui.unit.LayoutDirection
// What:     `import dev.monochromatic.musicplayer.generated.FirstRunPane` is the shared first-start composable.
// Why:      The Android app draws the shared FirstRunPane from the desktop's Slint file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FirstRunPane } from './generated/FirstRunPane';
// ```
import dev.monochromatic.musicplayer.generated.FirstRunPane
// What:     `import dev.monochromatic.musicplayer.generated.FirstRunPaneState` holds its written properties and callbacks.
// Why:      The route copies the message, loading words and insets into that record after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FirstRunPaneState } from './generated/FirstRunPane';
// ```
import dev.monochromatic.musicplayer.generated.FirstRunPaneState
// What:     `import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL` brings in the label of the action that
//           asks for music access.
// Why:      It tells the two actions apart.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ALLOW_ACCESS_LABEL } from './core/FirstRunState';
// ```
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL
// What:     `import dev.monochromatic.musicplayer.core.FirstRunCopy` brings in the words of one state.
// Why:      The pane draws them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FirstRunCopy } from './core/FirstRunState';
// ```
import dev.monochromatic.musicplayer.core.FirstRunCopy
// What:     `import dev.monochromatic.musicplayer.core.FirstRunState` brings in the name of one state.
// Why:      The words depend on it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FirstRunState } from './core/FirstRunState';
// ```
import dev.monochromatic.musicplayer.core.FirstRunState
// What:     `import dev.monochromatic.musicplayer.core.TabletopBand` brings in the strip the hinge covers in
//           tabletop posture.
// Why:      No text may stand in it (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TabletopBand } from './core/TabletopRowHop';
// ```
import dev.monochromatic.musicplayer.core.TabletopBand
// What:     `import dev.monochromatic.musicplayer.core.TabletopRowHop` brings in the shift that carries a block
//           past the hinge.
// Why:      The blocks of the message hop whole.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TabletopRowHop } from './core/TabletopRowHop';
// ```
import dev.monochromatic.musicplayer.core.TabletopRowHop
// What:     `import dev.monochromatic.musicplayer.core.firstRunCopy` brings in the function that returns the words
//           of a state.
// Why:      The words have one source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { firstRunCopy } from './core/FirstRunState';
// ```
import dev.monochromatic.musicplayer.core.firstRunCopy
// What:     `import dev.monochromatic.musicplayer.core.tieShortWords` brings in the rule that keeps a short word on the
//           line of the word after it.
// Why:      Headline and sentence are drawn through it, the one place for every state's words.
//
// In TS you'd write (pseudocode):
// ```ts
// import { tieShortWords } from './core/ShortWords';
// ```
import dev.monochromatic.musicplayer.core.tieShortWords
// What:     `import kotlinx.coroutines.delay` brings in the suspending wait.
// Why:      A fast load shows no notice.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise((done) => setTimeout(done, ms));
// ```
import kotlinx.coroutines.delay

/** Test tag of the area where the tracks would be while there are none. */
internal const val TRACK_LIST_PLACEHOLDER_TAG: String = "track-list-placeholder"

/** Text of the loading notice shown while a library load runs longer than [LOADING_NOTICE_DELAY_MS]. */
internal const val LOADING_NOTICE_TEXT: String = "Loading your library…"

/**
 * Wait before the app says that it is loading: the loading notice, and the waiting circle on a row whose track is
 * being opened. A launch whose media index answer arrives first, and a file that opens at once, never show it.
 *
 * On the owner's Pixel 6 the media index answered in about 0.1 s and the first frame came after 500 to 650 ms, while
 * the folder walk took about 10 s for 4,414 tracks
 * (`doc/planning/music-player-starts-a-track-at-its-saved-level-without-waiting.md`).
 */
internal const val LOADING_NOTICE_DELAY_MS: Long = 500L

/** Smallest width and height of each button's hit area. */
private val MIN_TARGET: Dp = 48.dp

/** Inset of a track title from its pane's edge, which the words and buttons share. */
private val TITLE_INSET: Dp = 16.dp

/** Space above a track row's title inside its row. */
private val TITLE_TOP: Dp = 12.dp

/** Gap between the headline and the sentence under it. */
private val WORDS_GAP: Dp = 12.dp

/** Gap above the buttons, twice the gap between the headline and the sentence. */
private val BUTTONS_GAP: Dp = 24.dp

/** Space under the buttons, which also holds their focus rings. */
private val BOTTOM_GAP: Dp = 8.dp

/** Gap between two buttons, side by side or wrapped. */
private val BUTTON_SPACING: Dp = 8.dp

// What:     `data class TrackListMessage(...)` is one message with the actions of its buttons; `() -> Unit` is a
//           callback that returns nothing and `?` allows null.
// Why:      The pane reports presses and never asks for a permission or opens a picker itself.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackListMessage = { copy: FirstRunCopy; onPrimary(): void; onSecondary: (() => void) | null };
// ```
/** The words shown where the tracks would be, and what their buttons do. */
data class TrackListMessage(
    /** Headline, sentence and button labels. */
    val copy: FirstRunCopy,
    /** Runs the filled button. */
    val onPrimary: () -> Unit,
    /** Runs the outlined button, or null when the state has none. */
    val onSecondary: (() -> Unit)?,
)

// What:     `data class TrackListPlaceholder(...)` says what stands in the list area while there is no track.
// Why:      A load still running and a finished empty library look different.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackListPlaceholder = { message: TrackListMessage | null; loading: boolean };
// ```
/** What stands in the list area while the player has no track. */
data class TrackListPlaceholder(
    /** Message to show, or null while none is decided. */
    val message: TrackListMessage?,
    /** True while the open library is still being read. */
    val loading: Boolean,
)

// What:     `fun trackListMessage(...)` builds the message of one state. `if (...) a else b` is an expression,
//           like a ternary.
// Why:      The filled button of the two states without access asks for access; every other one opens a folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackListMessage(state, folderName, onAllowAccess, onOpenFolder): TrackListMessage
// ```
/**
 * Returns the message of one state with its buttons wired.
 *
 * @param state state the open source is in
 * @param folderName name of the held folder, required by the two folder states
 * @param onAllowAccess performs the action of the Allow access button
 * @param onOpenFolder opens the folder picker
 * @return the words and the actions
 */
internal fun trackListMessage(
    state: FirstRunState,
    folderName: String?,
    onAllowAccess: () -> Unit,
    onOpenFolder: () -> Unit,
): TrackListMessage {
    /** Words of the state. */
    val copy: FirstRunCopy = firstRunCopy(state = state, folderName = folderName)
    return TrackListMessage(
        copy = copy,
        onPrimary = if (copy.primaryAction == ALLOW_ACCESS_LABEL) onAllowAccess else onOpenFolder,
        onSecondary = if (copy.secondaryAction == null) null else onOpenFolder,
    )
}

/**
 * Returns what a screen reader says for a message.
 *
 * @param copy words of the message
 * @return headline and sentence as one text
 */
internal fun spokenMessage(copy: FirstRunCopy): String = copy.title + "\n" + copy.body

/**
 * Breaks a headline into the lines the pane gives it, evenly as the desktop's `EvenHeadline` does (D150).
 *
 * @param measurer Compose's measure cache for laying out text without drawing it
 * @param text headline as written
 * @param style font, size and weight the generated headline draws with
 * @param roomPx width the headline may take, in pixels
 * @param density window density and system text scale
 * @return the headline with a newline at each balanced break, or [text] unchanged when it fits on one line
 */
private fun balancedHeadline(
    measurer: TextMeasurer,
    text: String,
    style: TextStyle,
    roomPx: Int,
    density: Density,
): String {
    if (text.isEmpty() || roomPx <= 0) {
        return text
    }
    /** Laid-out headline at the pane's width. */
    val laidOut = measurer.measure(
        text = text,
        style = style,
        overflow = TextOverflow.Clip,
        softWrap = true,
        maxLines = Int.MAX_VALUE,
        constraints = Constraints(maxWidth = roomPx),
        density = density,
    )
    if (laidOut.lineCount <= 1) {
        return text
    }
    /** The lines the balanced layout chose, without the spaces at their soft breaks. */
    val lines: List<String> = (0 until laidOut.lineCount).map { line ->
        text.substring(laidOut.getLineStart(line), laidOut.getLineEnd(line, visibleEnd = true)).trimEnd()
    }
    return lines.joinToString(separator = "\n")
}

// What:     `@OptIn(...) @Composable fun trackListPlaceholder(...)` draws the area; `@OptIn` accepts that
//           `FlowRow` may still change.
// Why:      It stands where the track list stands, so the header and the controls keep their places.
//
// In TS you'd write (pseudocode):
// ```ts
// function TrackListPlaceholderArea(props: { placeholder; reachesScreenEdge: boolean }): UIElement
// ```
/**
 * Draws the list area of a player without tracks: the message and its buttons, or the loading notice.
 *
 * The headline starts where the first track's title would.
 * The words scroll above the buttons when the area is too short for
 * them; in an area too short even for that, words and buttons scroll together, the headline first.
 *
 * @param placeholder message and load state to draw
 * @param reachesScreenEdge true when the area ends at the window's bottom edge, whose navigation bar it then clears
 * @param modifier places the area where the track list would stand
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun trackListPlaceholderHandWritten(
    placeholder: TrackListPlaceholder,
    reachesScreenEdge: Boolean,
    modifier: Modifier = Modifier,
) {
    /** Message to draw, or null. */
    val message: TrackListMessage? = placeholder.message
    // What:     `var spoken by remember { mutableStateOf("") }` is state that starts empty;
    //           `LaunchedEffect(words)` fills it after the first drawing.
    // Why:      A screen reader speaks a live region when its words change, so they arrive one step after the
    //           element; the same words are never set twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [spoken, setSpoken] = useState('');
    // useEffect(() => setSpoken(words), [words]);
    // ```
    /** Words the element holds, filled one step after it is drawn. */
    var spoken: String by remember { mutableStateOf("") }
    /** Words a screen reader should hear now. */
    val words: String = if (message == null) "" else spokenMessage(message.copy)
    LaunchedEffect(words) { spoken = words }
    /** True while nothing but the running load can be said. */
    val reading: Boolean = message == null && placeholder.loading
    /** Whether the load has lasted long enough to be worth naming. */
    var loadingShown: Boolean by remember { mutableStateOf(false) }
    LaunchedEffect(reading) {
        loadingShown = false
        if (reading) {
            delay(LOADING_NOTICE_DELAY_MS)
            loadingShown = true
        }
    }
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val band: TabletopBand? = LocalTabletopBand.current
    /** Where the blocks laid out, from which the strip at the hinge follows. */
    val textHop = remember { TabletopChildHop() }
    /** The strip opened at the hinge. */
    val hop: TabletopRowHop by remember(textHop, band) { derivedStateOf { textHop.hop(band = band) } }
    SideEffect {
        textHop.retain(children = if (message == null) emptySet() else setOf(TITLE_BLOCK, BODY_BLOCK, BUTTON_BLOCK))
    }
    // What:     `with(LocalDensity.current) { ... }` runs the block with the density in scope, which `toDp()`
    //           needs to turn a text size into a length.
    // Why:      The first line of the headline is centred on the line of the first track title, at every text
    //           size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = Math.max(0, titleTop + (bodyLineHeight - headlineLineHeight) / 2);
    // ```
    /** Space above the headline that centres its first line on the line of a first track title. */
    val top: Dp = with(LocalDensity.current) {
        (
            TITLE_TOP + (
                MaterialTheme.typography.bodyLarge.lineHeight.toDp() -
                    MaterialTheme.typography.titleLarge.lineHeight.toDp()
                ) / 2
            ).coerceAtLeast(0.dp)
    }
    /** Room the round button takes at the window's bottom, or nothing where it does not stand. */
    val clearance: Dp = deckButtonClearance()
    /** Padding that keeps the area clear of the button or the navigation bar. */
    val edge: Modifier = if (clearance > 0.dp) {
        // The round button floats over the window's bottom, and its clearance holds the system bar's height too.
        Modifier.padding(bottom = clearance)
    } else if (reachesScreenEdge) {
        Modifier.windowInsetsPadding(WindowInsets.navigationBars)
    } else {
        Modifier
    }
    /** Least height that leaves the headline its two lines above buttons that may wrap into two rows. */
    val leastPinned: Dp = with(LocalDensity.current) {
        /** Height of one button, which grows with its label at large text sizes. */
        val button: Dp = maxOf(
            MIN_TARGET,
            MaterialTheme.typography.labelLarge.lineHeight.toDp() + BUTTON_SPACING + BUTTON_SPACING,
        )
        MaterialTheme.typography.titleLarge.lineHeight.toDp() * 2 + BUTTONS_GAP + button * 2 + BUTTON_SPACING
    }
    BoxWithConstraints(
        modifier = modifier
            .testTag(TRACK_LIST_PLACEHOLDER_TAG)
            .fillMaxSize()
            .then(edge)
            .padding(start = paneStartInset(TITLE_INSET), end = paneEndInset(TITLE_INSET)),
    ) {
        /** Whether the buttons stay in view under scrolling words; a shorter area scrolls as a whole instead. */
        // In tabletop posture the area always scrolls as a whole: a block that hops moves past its own place, and a
        // scrolling box of the words alone would cut it off.
        val pinned: Boolean = band == null && maxHeight >= leastPinned
        /** Room under the last block for the strip the hop opens. */
        val hopRoom: Dp = with(LocalDensity.current) { hop.heightPx.toDp() }
        /** The column that scrolls as a whole, or stands still while the words scroll by themselves. */
        val whole: Modifier = if (pinned) {
            Modifier
        } else {
            Modifier.verticalScroll(rememberScrollState()).padding(bottom = hopRoom)
        }
        Column(modifier = whole) {
            // What:     `weight(1f, fill = false)` lets the words take up to the room the buttons leave, and no more
            //           than they need.
            // Why:      Short words keep the buttons right under them; long words scroll above buttons that stay in
            //           view.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const style = { flex: '0 1 auto', overflowY: 'auto' };
            // ```
            /** Where the words stand: scrolling above pinned buttons, or as part of the area that scrolls. */
            val wordsPlace: Modifier = if (pinned) {
                Modifier.weight(weight = 1f, fill = false).verticalScroll(rememberScrollState())
            } else {
                Modifier
            }
            Column(modifier = wordsPlace.padding(top = top)) {
                // What:     `clearAndSetSemantics { ... }` replaces what a screen reader learns from this subtree
                //           with the block's own words.
                // Why:      The headline and the sentence are read once, as one thing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // <div aria-live="polite" aria-label={spoken}><h2 aria-hidden />...</div>
                // ```
                Column(
                    verticalArrangement = Arrangement.spacedBy(WORDS_GAP),
                    modifier = Modifier.clearAndSetSemantics {
                        liveRegion = LiveRegionMode.Polite
                        if (spoken.isNotEmpty()) {
                            contentDescription = spoken
                            heading()
                        }
                    },
                ) {
                    if (message != null) {
                        Box(modifier = Modifier.tabletopRowOffset(child = TITLE_BLOCK, hop = hop)) {
                            Text(
                                text = tieShortWords(message.copy.title),
                                color = MaterialTheme.colorScheme.onSurface,
                                style = MaterialTheme.typography.titleLarge.copy(lineBreak = LineBreak.Heading),
                                modifier = Modifier.tabletopChildBounds(TITLE_BLOCK, textHop, drawnUnder = hop),
                            )
                        }
                        Box(modifier = Modifier.tabletopRowOffset(child = BODY_BLOCK, hop = hop)) {
                            Text(
                                text = tieShortWords(message.copy.body),
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                style = MaterialTheme.typography.bodyLarge,
                                modifier = Modifier.tabletopChildBounds(BODY_BLOCK, textHop, drawnUnder = hop),
                            )
                        }
                    }
                }
                if (loadingShown && reading) {
                    loadingNotice()
                }
            }
            if (message != null) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(BUTTON_SPACING),
                    verticalArrangement = Arrangement.spacedBy(BUTTON_SPACING),
                    modifier = Modifier
                        .tabletopRowOffset(child = BUTTON_BLOCK, hop = hop)
                        .padding(top = BUTTONS_GAP, bottom = BOTTOM_GAP)
                        .tabletopChildBounds(BUTTON_BLOCK, textHop, drawnUnder = hop),
                ) {
                    Button(
                        onClick = message.onPrimary,
                        modifier = Modifier.heightIn(min = MIN_TARGET).focusRing(CircleShape),
                    ) {
                        Text(message.copy.primaryAction)
                    }
                    // What:     `val second = ...; if (label != null && second != null)` copies the two nullable
                    //           values into locals, which Kotlin then treats as non-null inside the branch.
                    // Why:      Only the states without access have a second button.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (label !== null && second !== null) { ... }
                    // ```
                    /** Label of the second button, or null. */
                    val label: String? = message.copy.secondaryAction
                    /** Action of the second button, or null. */
                    val second: (() -> Unit)? = message.onSecondary
                    if (label != null && second != null) {
                        OutlinedButton(
                            onClick = second,
                            modifier = Modifier.heightIn(min = MIN_TARGET).focusRing(CircleShape),
                        ) {
                            Text(label)
                        }
                    }
                }
            }
        }
    }
}

/** Place of the headline among the blocks that may hop the hinge. */
private const val TITLE_BLOCK: Int = 0

/** Place of the sentence, which follows the headline. */
private const val BODY_BLOCK: Int = 1

/** Place of the buttons, which follow the sentence. */
private const val BUTTON_BLOCK: Int = 2

/**
 * Temporary switch that draws the hand-written pane for the comparison pictures and the opening timing.
 *
 * It is removed with the hand-written drawing once the pictures and the timing are taken.
 */
internal var firstRunHandWrittenForPictures: Boolean = false

/** Draws the spinner and the loading line. */
@Composable
private fun loadingNotice() {
    Row(horizontalArrangement = Arrangement.spacedBy(WORDS_GAP)) {
        CircularProgressIndicator(modifier = Modifier.size(20.dp))
        Text(text = LOADING_NOTICE_TEXT, style = MaterialTheme.typography.bodyLarge)
    }
}

/**
 * Draws the list area of a player without tracks through the generated FirstRunPane.
 *
 * The message, the loading notice and their buttons come from the desktop's `first_run.slint`.
 *
 * @param placeholder message and load state to draw
 * @param reachesScreenEdge true when the area ends at the window's bottom edge, whose navigation bar it then clears
 * @param modifier places the area where the track list would stand
 */
@Composable
internal fun trackListPlaceholder(
    placeholder: TrackListPlaceholder,
    reachesScreenEdge: Boolean,
    modifier: Modifier = Modifier,
) {
    if (firstRunHandWrittenForPictures) {
        trackListPlaceholderHandWritten(
            placeholder = placeholder,
            reachesScreenEdge = reachesScreenEdge,
            modifier = modifier,
        )
        return
    }
    /** Message to draw, or null. */
    val message: TrackListMessage? = placeholder.message
    /** True while nothing but the running load can be said. */
    val reading: Boolean = message == null && placeholder.loading
    /** Whether the load lasted long enough to be worth naming. */
    var loadingShown: Boolean by remember { mutableStateOf(false) }
    LaunchedEffect(reading) {
        loadingShown = false
        if (reading) {
            delay(LOADING_NOTICE_DELAY_MS)
            loadingShown = true
        }
    }
    /** Room the round button takes at the window's bottom, or nothing where it does not stand. */
    val clearance: Dp = deckButtonClearance()
    /** Padding that keeps the area clear of the round button or the navigation bar. */
    val edge: Modifier = if (clearance > 0.dp) {
        Modifier.padding(bottom = clearance)
    } else if (reachesScreenEdge) {
        Modifier.windowInsetsPadding(WindowInsets.navigationBars)
    } else {
        Modifier
    }
    /** Reading direction of the window, which decides which physical edge the pane clearance is on. */
    val direction: LayoutDirection = LocalLayoutDirection.current
    /** Inset at the pane's reading start. */
    val startInset: Dp = paneStartInset(TITLE_INSET)
    /** Inset at the pane's reading end. */
    val endInset: Dp = paneEndInset(TITLE_INSET)
    /** Inset on the physical left edge the shared pane pads. */
    val leftInset: Dp = if (direction == LayoutDirection.Rtl) endInset else startInset
    /** Inset on the physical right edge the shared pane pads. */
    val rightInset: Dp = if (direction == LayoutDirection.Rtl) startInset else endInset
    /** Words of the message, or empty when none is decided. */
    val title: String = message?.copy?.title ?: ""
    /** Sentence of the message, or empty when none is decided. */
    val body: String = message?.copy?.body ?: ""
    /** Words a screen reader hears for the message, with the spaces as written. */
    val spokenLabel: String = if (message == null) "" else spokenMessage(message.copy)
    /** Label of the filled button, or empty for none. */
    val primaryLabel: String = message?.copy?.primaryAction ?: ""
    /** Label of the outlined button, or empty for none. */
    val secondaryLabel: String = message?.copy?.secondaryAction ?: ""
    /** Loading words while the notice shows, or empty. */
    val loadingLabel: String = if (reading && loadingShown) LOADING_NOTICE_TEXT else ""
    /** Window density and system text scale, which the measured headline uses. */
    val density = LocalDensity.current
    /** Space above the message that centres the headline's first line on the first track title's line. */
    val wordsTop: Dp = with(density) {
        (
            TITLE_TOP + (
                MaterialTheme.typography.bodyLarge.lineHeight.toDp() -
                    MaterialTheme.typography.titleLarge.lineHeight.toDp()
                ) / 2
            ).coerceAtLeast(0.dp)
    }
    /** Compose's measure cache for the balanced headline. */
    val measurer: TextMeasurer = rememberTextMeasurer()
    /** Base size of the headline in the shared pane, which its optical size follows. */
    val titleFontSize: Float = MaterialTheme.typography.titleLarge.fontSize.value
    /** Font family the shared headline draws with, at the optical size its text scale gives. */
    val titleFamily = remember(density, titleFontSize) {
        robotoFlexFamily(
            axes = listOf("opsz" to with(density) { titleFontSize.sp.toDp().value }, "GRAD" to 0f),
        )
    }
    /** Style the shared headline draws with, except the balanced line break Compose gives it here. */
    val titleStyle: TextStyle = MaterialTheme.typography.titleLarge.copy(
        fontFamily = titleFamily,
        letterSpacing = 0.sp,
        lineBreak = LineBreak.Heading,
    )
    /** The generated pane's state, kept across redraws, turns and fold changes. */
    val page: FirstRunPaneState = remember {
        FirstRunPaneState().apply {
            this.title.value = title
            this.body.value = body
            this.spokenLabel.value = spokenLabel
            this.primaryLabel.value = primaryLabel
            this.secondaryLabel.value = secondaryLabel
            this.loadingLabel.value = loadingLabel
            this.leftInset.value = leftInset.value
            this.rightInset.value = rightInset.value
            this.wordsTop.value = wordsTop.value
            this.bottomInset.value = 0f
            primary.f = { message?.onPrimary?.invoke() }
            secondary.f = { message?.onSecondary?.invoke() }
        }
    }
    BoxWithConstraints(
        modifier = modifier
            .testTag(TRACK_LIST_PLACEHOLDER_TAG)
            .fillMaxSize()
            .then(edge),
    ) {
        /** Width the words may take inside the pane's insets, in pixels. */
        val roomPx: Int = with(density) { (maxWidth - leftInset - rightInset).roundToPx() }
        /** Headline drawn with short words tied and its lines broken evenly (D150). */
        val drawnTitle: String = remember(title, roomPx, density, titleStyle) {
            balancedHeadline(
                measurer = measurer,
                text = tieShortWords(title),
                style = titleStyle,
                roomPx = roomPx,
                density = density,
            )
        }
        /** Sentence drawn with short words tied, so no line ends in a word of one or two letters. */
        val drawnBody: String = remember(body) { tieShortWords(body) }
        SideEffect {
            // Copy what changed after composition, never while it runs.
            if (page.title.value != drawnTitle) page.title.value = drawnTitle
            if (page.body.value != drawnBody) page.body.value = drawnBody
            if (page.spokenLabel.value != spokenLabel) page.spokenLabel.value = spokenLabel
            if (page.primaryLabel.value != primaryLabel) page.primaryLabel.value = primaryLabel
            if (page.secondaryLabel.value != secondaryLabel) page.secondaryLabel.value = secondaryLabel
            if (page.loadingLabel.value != loadingLabel) page.loadingLabel.value = loadingLabel
            if (page.leftInset.value != leftInset.value) page.leftInset.value = leftInset.value
            if (page.rightInset.value != rightInset.value) page.rightInset.value = rightInset.value
            if (page.wordsTop.value != wordsTop.value) page.wordsTop.value = wordsTop.value
            if (page.bottomInset.value != 0f) page.bottomInset.value = 0f
            page.primary.f = { message?.onPrimary?.invoke() }
            page.secondary.f = { message?.onSecondary?.invoke() }
        }
        generatedScreenHost {
            FirstRunPane(page, Modifier.fillMaxSize())
        }
    }
}
