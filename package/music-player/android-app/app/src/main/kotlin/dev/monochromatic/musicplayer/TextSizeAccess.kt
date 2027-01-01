// The Android side of the Text size page (D215): shows the generated TextSizePage over the player's saved sizes, sends
// each stepper, typed number and reset back to the host, and keeps the generated TextSize global in step.

// What:     `package dev.monochromatic.musicplayer` places this wrapper beside the page and the other Android
//           wrappers.
// Why:      The generated page lives in `.generated`, and the wrapper applies the app's theme, insets and fold.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.activity.compose.BackHandler` intercepts Android's system Back while a number is typed.
// Why:      Back while typing puts the old number back and stays on the page, as the memory setting does today.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BackHandler } from 'androidx/activity/compose';
// ```
import androidx.activity.compose.BackHandler

// What:     `import androidx.compose.foundation.background` fills the frame behind the generated page.
// Why:      The frame paints the player's canvas behind the system bars.
//
// In TS you'd write (pseudocode):
// ```ts
// style={{ background }}
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Box` stacks or spaces the page's frame.
// Why:      The status-bar spacer and the navigation-bar padding surround the generated page.
//
// In TS you'd write (pseudocode):
// ```ts
// <div>
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.Column` stacks the status-bar spacer, header and page.
// Why:      The page sits between the system bars.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ flexDirection: "column" }}>
// ```
import androidx.compose.foundation.layout.Column

// What:     `import androidx.compose.foundation.layout.WindowInsets` names the system bar insets.
// Why:      The frame keeps the generated page clear of the status and navigation bars.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-top)
// ```
import androidx.compose.foundation.layout.WindowInsets

// What:     `import androidx.compose.foundation.layout.fillMaxSize` makes the frame fill its pane.
// Why:      In a wide Settings window the page fills the right pane; narrow it fills the window.
//
// In TS you'd write (pseudocode):
// ```ts
// height: "100%", width: "100%"
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` makes the status-bar spacer span the frame.
// Why:      The spacer keeps its height across the whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// width: "100%"
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.navigationBars` names the navigation-bar inset.
// Why:      The last control stays above the navigation bar.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-bottom)
// ```
import androidx.compose.foundation.layout.navigationBars

// What:     `import androidx.compose.foundation.layout.statusBars` names the status-bar inset.
// Why:      The page starts below the clock and icons.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-top)
// ```
import androidx.compose.foundation.layout.statusBars

// What:     `import androidx.compose.foundation.layout.windowInsetsPadding` applies the navigation-bar inset.
// Why:      The page's box keeps the last control above the system bar.
//
// In TS you'd write (pseudocode):
// ```ts
// paddingBottom: inset
// ```
import androidx.compose.foundation.layout.windowInsetsPadding

// What:     `import androidx.compose.foundation.layout.windowInsetsTopHeight` gives the spacer the status bar height.
// Why:      The page starts below the clock and icons.
//
// In TS you'd write (pseudocode):
// ```ts
// height: inset
// ```
import androidx.compose.foundation.layout.windowInsetsTopHeight

// What:     `import androidx.compose.runtime.Composable` marks the route as a drawn function.
// Why:      The route composes the generated page while its destination is open.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React component
// ```
import androidx.compose.runtime.Composable
// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies a value to the generated page below.
// Why:      The route tells the generated focus host whether it fills the window or sits in the wide right pane.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.runtime.DisposableEffect` runs the holder cleanup when the page leaves.
// Why:      Leaving the page drops the holder's pointer so a Settings row press commits nothing stale.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => cleanup, [page]);
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.SideEffect` runs a block after every successful draw.
// Why:      The page's properties, callbacks and the TextSize global are copied after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(fn)
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.remember` keeps the generated page state across redraws.
// Why:      Typed drafts, focus and picker state survive a change of sizes or fold while the page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// const page = useMemo(() => new TextSizePageState(), []);
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.Modifier` carries the route's outer padding and fill.
// Why:      The caller gives the page its pane inset in wide Settings.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from 'compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.semantics.paneTitle` gives the page its spoken region name.
// Why:      TalkBack names the pane when it moves into the Text size page.
//
// In TS you'd write (pseudocode):
// ```ts
// aria-label="Text size"
// ```
import androidx.compose.ui.semantics.paneTitle

// What:     `import androidx.compose.ui.semantics.semantics` attaches that pane title.
// Why:      The page frame is one named region.
//
// In TS you'd write (pseudocode):
// ```ts
// semantics({ paneTitle: "Text size" })
// ```
import androidx.compose.ui.semantics.semantics

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the fold report the page draws with.
// Why:      Lying folds move rows clear and an upright fold keeps the header clear.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from './core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.TEXT_SIZE_BACK_DESCRIPTION` names the Back target's words.
// Why:      TalkBack says "Back to Settings" on the narrow page's Back arrow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TEXT_SIZE_BACK_DESCRIPTION } from './core/TextSizeSetting';
// ```
import dev.monochromatic.musicplayer.core.TEXT_SIZE_BACK_DESCRIPTION

// What:     `import dev.monochromatic.musicplayer.core.TEXT_SIZE_TITLE` names the page's title and pane region.
// Why:      The Settings row, the page title and TalkBack's pane name share one string.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TEXT_SIZE_TITLE } from './core/TextSizeSetting';
// ```
import dev.monochromatic.musicplayer.core.TEXT_SIZE_TITLE

// What:     `import dev.monochromatic.musicplayer.core.TextSizeElement` maps the page's row index to its element.
// Why:      Each callback reports the row number from the generated page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextSizeElement } from './core/TextSizeSetting';
// ```
import dev.monochromatic.musicplayer.core.TextSizeElement

// What:     `import dev.monochromatic.musicplayer.core.TextSizes` is the four-size value the host saves.
// Why:      The route starts from the saved sizes and hands every change back as one whole value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextSizes } from './core/TextSizeSetting';
// ```
import dev.monochromatic.musicplayer.core.TextSizes

// What:     `import dev.monochromatic.musicplayer.generated.TextSize` is the generated `.slint` TextSize global.
// Why:      The generated page's four rows read their values and limits from this global.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextSize } from './generated/TextSize';
// ```
import dev.monochromatic.musicplayer.generated.TextSize

// What:     `import dev.monochromatic.musicplayer.generated.TextSizePage` is the Compose page the build writes.
// Why:      The Android app shows the shared page from the desktop's `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextSizePage } from './generated/TextSizePage';
// ```
import dev.monochromatic.musicplayer.generated.TextSizePage

// What:     `import dev.monochromatic.musicplayer.generated.TextSizePageState` holds the page's properties.
// Why:      The route sets the embedded flag, header words, callbacks and default state on that record.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextSizePageState } from './generated/TextSizePage';
// ```
import dev.monochromatic.musicplayer.generated.TextSizePageState
// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow` names the
//           host's window decision.
// Why:      A wide pane hands Tab back to the Settings list, while a narrow page keeps Slint's wrapping.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintFocusWholeWindow } from './generated/support/SlintFocusHost';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow

/** Holds the open Text size page's state so the host can apply its draft before switching rows. */
internal class TextSizeAccess {
    /** The page state while the Text size page stands, or null when it is closed. */
    var page: TextSizePageState? = null

    /** Applies any open number field's draft before another Settings row replaces the page. */
    fun commitEditing() {
        page?.commitNumberEditing()
    }
}

// What:     `@Composable internal fun textSizeRoute(...)` draws the generated Text size page in the Android frame.
// Why:      One route serves the narrow full page with Back and the wide Settings right pane without it, as the
//           Permissions route does, and copies the four sizes into the generated TextSize global.
//
// In TS you'd write (pseudocode):
// ```ts
// function textSizeRoute({ sizes, onSizesChange, onBack, modifier, fold, holder }) {
//   return <Frame><TextSizePage state={page}/></Frame>;
// }
// ```
/**
 * Draws the generated Text size page over the app's saved [sizes], reporting each change to [onSizesChange].
 *
 * @param onBack leaves the page for Settings, or null while the page fills the wide Settings right pane
 * @param modifier outer padding of the Settings editor pane
 * @param fold the window's fold report
 * @param holder shares the open page state with the host so leaving by another row applies an open draft
 */
@Composable
internal fun textSizeRoute(
    sizes: TextSizes,
    onSizesChange: (TextSizes) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
    fold: CreaseState = rememberCrease(),
    holder: TextSizeAccess = remember { TextSizeAccess() },
) {
    /** True when the page sits in the wide Settings right pane and has no Back target. */
    val isEmbedded: Boolean = onBack == null
    /** Whether all four sizes are at their defaults, which the Reset row draws and says. */
    val sizesAreDefault: Boolean = sizes.isDefault()
    /** The generated page's state, kept across redraws. */
    val page: TextSizePageState = remember {
        TextSizePageState().apply {
            embedded.value = isEmbedded
            // The Android detail pages keep their embedded header title 16 dp in, as Permissions does.
            header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
            header.backSpokenName.value = TEXT_SIZE_BACK_DESCRIPTION
            textSizesDefault.value = sizesAreDefault
            back.f = { onBack?.invoke() }
            stepTextSize.f = { index, step ->
                TextSizeElement.fromIndex(index)?.let { element ->
                    onSizesChange(sizes.stepped(element, step))
                }
            }
            setTextSize.f = { index, value ->
                TextSizeElement.fromIndex(index)?.let { element ->
                    onSizesChange(sizes.with(element, value))
                }
            }
            resetTextSizes.f = { onSizesChange(TextSizes.Default) }
        }
    }
    DisposableEffect(page, holder) {
        holder.page = page
        onDispose {
            if (holder.page === page) {
                holder.page = null
            }
        }
    }
    // Read the editing flag during composition so Android's Back handler follows it.
    /** True while one row's number field is being typed. */
    val editing: Boolean = page.numberEditing.value
    // What:     `BackHandler(enabled = editing)` receives system Back before the host's route Back handler.
    // Why:      Back while typing restores the old number and stays on the page, as the memory setting does (D144).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useBackHandler(editing, () => page.cancelNumberEditing());
    // ```
    BackHandler(enabled = editing) {
        page.cancelNumberEditing()
    }
    SideEffect {
        // Copy what changed after composition, never while it runs.
        if (page.embedded.value != isEmbedded) page.embedded.value = isEmbedded
        if (page.header.embeddedStartInset.value != DESTINATION_SIDE_INSET.value) {
            page.header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
        }
        if (page.header.backSpokenName.value != TEXT_SIZE_BACK_DESCRIPTION) {
            page.header.backSpokenName.value = TEXT_SIZE_BACK_DESCRIPTION
        }
        if (page.textSizesDefault.value != sizesAreDefault) {
            page.textSizesDefault.value = sizesAreDefault
        }
        // The generated page's rows read the four base sizes from the shared TextSize global.
        if (TextSize.paneTitle.value != sizes.paneTitleSp.toFloat()) {
            TextSize.paneTitle.value = sizes.paneTitleSp.toFloat()
        }
        if (TextSize.groupHeading.value != sizes.groupHeadingSp.toFloat()) {
            TextSize.groupHeading.value = sizes.groupHeadingSp.toFloat()
        }
        if (TextSize.folderName.value != sizes.folderNameSp.toFloat()) {
            TextSize.folderName.value = sizes.folderNameSp.toFloat()
        }
        if (TextSize.trackTitle.value != sizes.trackTitleSp.toFloat()) {
            TextSize.trackTitle.value = sizes.trackTitleSp.toFloat()
        }
        page.back.f = { onBack?.invoke() }
        page.stepTextSize.f = { index, step ->
            TextSizeElement.fromIndex(index)?.let { element ->
                onSizesChange(sizes.stepped(element, step))
            }
        }
        page.setTextSize.f = { index, value ->
            TextSizeElement.fromIndex(index)?.let { element ->
                onSizesChange(sizes.with(element, value))
            }
        }
        page.resetTextSizes.f = { onSizesChange(TextSizes.Default) }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme()))
            .semantics { paneTitle = TEXT_SIZE_TITLE },
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(modifier = Modifier.weight(1f).fillMaxWidth().windowInsetsPadding(WindowInsets.navigationBars)) {
            // The embedded wide page is an area beside the Settings list, while the narrow page is the whole window.
            CompositionLocalProvider(LocalSlintFocusWholeWindow provides !isEmbedded) {
                generatedScreenHost(fold = fold) {
                    TextSizePage(page, Modifier.fillMaxSize())
                }
            }
        }
    }
}
