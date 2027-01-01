// The Android side of the Memory for track levels page (D144, D217): shows the generated MemoryPage over the player's
// saved limit, sends each step, typed number and reset back to the host, and keeps the generated page in step.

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

// What:     `import androidx.compose.foundation.layout.imePadding` lifts the page above the software keyboard.
// Why:      The typed number and its step buttons stay visible while the keyboard is open.
//
// In TS you'd write (pseudocode):
// ```ts
// paddingBottom: keyboardHeight
// ```
import androidx.compose.foundation.layout.imePadding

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
// Why:      The page's properties and callbacks are copied after composition, never while it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(fn)
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.mutableStateOf` holds the limit a callback just chose.
// Why:      A draft applied and the step after it run before recomposition, so the step must read the new choice.
//
// In TS you'd write (pseudocode):
// ```ts
// const latestLimit = useRef(limit);
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.remember` keeps the generated page state across redraws.
// Why:      Typed drafts, focus and picker state survive a change of fold or text size while the page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// const page = useMemo(() => new MemoryPageState(), []);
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
// Why:      TalkBack names the pane when it moves into the memory page.
//
// In TS you'd write (pseudocode):
// ```ts
// aria-label="Memory for track levels"
// ```
import androidx.compose.ui.semantics.paneTitle

// What:     `import androidx.compose.ui.semantics.semantics` attaches that pane title.
// Why:      The page frame is one named region.
//
// In TS you'd write (pseudocode):
// ```ts
// semantics({ paneTitle: "Memory for track levels" })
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

// What:     `import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_BACK_DESCRIPTION` names the Back target's
//           words.
// Why:      TalkBack says "Back to Settings" on the narrow page's Back arrow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TRACK_LEVEL_MEMORY_BACK_DESCRIPTION } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_BACK_DESCRIPTION

// What:     `import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_MIN_MB` is the smallest limit.
// Why:      The generated page's range starts at the one-megabyte floor.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TRACK_LEVEL_MEMORY_MIN_MB } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_MIN_MB

// What:     `import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE` names the page and row.
// Why:      The Settings row, the page title, the stepper label and TalkBack's pane name share one string.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TRACK_LEVEL_MEMORY_SETTING_TITLE } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE

// What:     `import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit` is the choice the page edits.
// Why:      The route takes the current choice and hands each changed choice to the host.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackLevelMemoryLimit } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.clampTrackLevelMemoryLimitMb` clamps a typed size.
// Why:      A typed number outside the device's range becomes the nearest allowed size before the host sees it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clampTrackLevelMemoryLimitMb } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.clampTrackLevelMemoryLimitMb

// What:     `import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb` gives the shown number.
// Why:      The number at rest shows Automatic's size while Automatic holds the setting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { effectiveTrackLevelMemoryLimitMb } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb

// What:     `import dev.monochromatic.musicplayer.core.memoryRangeMaxMb` is the largest allowed size.
// Why:      The page's range and maximum value follow the device's memory.
//
// In TS you'd write (pseudocode):
// ```ts
// import { memoryRangeMaxMb } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.memoryRangeMaxMb

// What:     `import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit` gives a button press's target.
// Why:      Minus and plus move to the next smaller or larger power of two in MB and stop at the range ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import { stepTrackLevelMemoryLimit } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryResetLine` words the reset row's line.
// Why:      The generated reset row shows whether Automatic holds or what the reset restores.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackLevelMemoryResetLine } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.trackLevelMemoryResetLine

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription` speaks a button's action.
// Why:      Each step button says what it does and the size it leads to, or the boundary it cannot pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackLevelMemoryStepDescription } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription

// What:     `import dev.monochromatic.musicplayer.core.trackLevelMemoryStepMb` gives the announced step.
// Why:      The generated stepper reports one increment that follows its power-of-two targets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackLevelMemoryStepMb } from './core/TrackLevelMemoryLimit';
// ```
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepMb

// What:     `import dev.monochromatic.musicplayer.generated.MemoryPage` is the Compose page the build writes.
// Why:      The Android app shows the shared page from the desktop's `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MemoryPage } from './generated/MemoryPage';
// ```
import dev.monochromatic.musicplayer.generated.MemoryPage

// What:     `import dev.monochromatic.musicplayer.generated.MemoryPageState` holds the page's properties.
// Why:      The route sets the label, value, limits, descriptions and callbacks on that record.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MemoryPageState } from './generated/MemoryPage';
// ```
import dev.monochromatic.musicplayer.generated.MemoryPageState

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow` names the host's
//           window decision.
// Why:      A wide pane hands Tab back to the Settings list, while a narrow page keeps Slint's wrapping.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintFocusWholeWindow } from './generated/support/SlintFocusHost';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow

/** Holds the open Memory for track levels page's state so the host can apply its draft before switching rows. */
internal class MemoryAccess {
    /** The page state while the memory page stands, or null when it is closed. */
    var page: MemoryPageState? = null

    /** Applies any open number field's draft before another Settings row replaces the page. */
    fun commitEditing() {
        page?.commitNumberEditing()
    }
}

// What:     `@Composable internal fun memoryRoute(...)` draws the generated Memory for track levels page in the
//           Android frame.
// Why:      One route serves the narrow full page with Back and the wide Settings right pane without it, as the
//           Text size route does.
//
// In TS you'd write (pseudocode):
// ```ts
// function memoryRoute({ limit, deviceMemoryMb, onChoose, onBack, modifier, fold, holder }) {
//   return <Frame><MemoryPage state={page}/></Frame>;
// }
// ```
/**
 * Draws the generated Memory for track levels page over [limit], reporting each change to [onChoose].
 *
 * @param limit the current memory limit choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes.
 * @param onChoose called with each changed choice the page produces.
 * @param onBack leaves the page for Settings, or null while the page fills the wide Settings right pane.
 * @param modifier outer padding of the Settings editor pane.
 * @param fold the window's fold report.
 * @param holder shares the open page state with the host so leaving by another row applies an open draft.
 */
@Composable
internal fun memoryRoute(
    limit: TrackLevelMemoryLimit,
    deviceMemoryMb: Int,
    onChoose: (TrackLevelMemoryLimit) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
    fold: CreaseState = rememberCrease(),
    holder: MemoryAccess = remember { MemoryAccess() },
) {
    /** True when the page sits in the wide Settings right pane and has no Back target. */
    val isEmbedded: Boolean = onBack == null
    /** The whole-MB number the page shows at rest. */
    val shownMb: Int = effectiveTrackLevelMemoryLimitMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    /** True while a chosen size holds the setting, which enables the reset row. */
    val memoryChosen: Boolean = limit != TrackLevelMemoryLimit.Automatic
    /** The line under the reset title for the current choice. */
    val resetLine: String = trackLevelMemoryResetLine(limit = limit, deviceMemoryMb = deviceMemoryMb)
    /** Choice the minus button leads to, or null at the one-megabyte floor. */
    val smallerTarget: TrackLevelMemoryLimit? =
        stepTrackLevelMemoryLimit(limit = limit, larger = false, deviceMemoryMb = deviceMemoryMb)
    /** Choice the plus button leads to, or null at the device's memory. */
    val largerTarget: TrackLevelMemoryLimit? =
        stepTrackLevelMemoryLimit(limit = limit, larger = true, deviceMemoryMb = deviceMemoryMb)
    /** Whole-MB size the minus button leads to, or null at the floor. */
    val smallerMb: Int? = (smallerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    /** Whole-MB size the plus button leads to, or null at the top. */
    val largerMb: Int? = (largerTarget as? TrackLevelMemoryLimit.Chosen)?.megabytes
    /** Spoken description of the minus button. */
    val decreaseDescription: String =
        trackLevelMemoryStepDescription(larger = false, targetMb = smallerMb, deviceMemoryMb = deviceMemoryMb)
    /** Spoken description of the plus button. */
    val increaseDescription: String =
        trackLevelMemoryStepDescription(larger = true, targetMb = largerMb, deviceMemoryMb = deviceMemoryMb)
    /** Whether the minus button can move. */
    val canDecrease: Boolean = smallerTarget != null
    /** Whether the plus button can move. */
    val canIncrease: Boolean = largerTarget != null
    /** Largest whole-MB size the device allows. */
    val maximumMb: Int = memoryRangeMaxMb(deviceMemoryMb = deviceMemoryMb)
    /** Step a screen reader reports for one increment. */
    val stepMb: Int = trackLevelMemoryStepMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    /** Choice last handed to the host, so a step right after a typed draft reads it before recomposition. */
    val latestLimit = remember { mutableStateOf(limit) }
    /** Hands one changed choice to the host and keeps it for the callbacks that follow in the same event. */
    fun choose(next: TrackLevelMemoryLimit) {
        latestLimit.value = next
        onChoose(next)
    }
    /** Moves the limit one power of two in [direction], -1 for smaller and 1 for larger. */
    fun stepLimit(direction: Int) {
        /** Choice the pressed direction leads to from the latest choice, or null at a range end. */
        val target: TrackLevelMemoryLimit? = stepTrackLevelMemoryLimit(
            limit = latestLimit.value,
            larger = direction > 0,
            deviceMemoryMb = deviceMemoryMb,
        )
        if (target != null) {
            choose(target)
        }
    }
    /** Chooses [valueMb] as a whole-MB size held inside this device's range. */
    fun setLimit(valueMb: Int) {
        choose(
            TrackLevelMemoryLimit.Chosen(
                megabytes = clampTrackLevelMemoryLimitMb(megabytes = valueMb, deviceMemoryMb = deviceMemoryMb),
            ),
        )
    }
    /** Puts the setting back to Automatic. */
    fun resetLimit() {
        choose(TrackLevelMemoryLimit.Automatic)
    }
    /** The generated page's state, kept across redraws. */
    val page: MemoryPageState = remember {
        MemoryPageState().apply {
            embedded.value = isEmbedded
            // The Android detail pages keep their embedded header title 16 dp in, as the other pages do.
            header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
            backSpokenName.value = TRACK_LEVEL_MEMORY_BACK_DESCRIPTION
            // The hand-written Android row kept Tab on the number at rest until a key opened it.
            tabStartsEditing.value = false
            label.value = TRACK_LEVEL_MEMORY_SETTING_TITLE
            value.value = shownMb
            minimum.value = TRACK_LEVEL_MEMORY_MIN_MB
            maximum.value = maximumMb
            step.value = stepMb
            this.decreaseDescription.value = decreaseDescription
            this.increaseDescription.value = increaseDescription
            this.canDecrease.value = canDecrease
            this.canIncrease.value = canIncrease
            this.memoryChosen.value = memoryChosen
            this.resetLine.value = resetLine
            back.f = { onBack?.invoke() }
            stepMemory.f = { direction -> stepLimit(direction) }
            setMemory.f = { valueMb -> setLimit(valueMb) }
            resetMemory.f = { resetLimit() }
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
    /** True while the number field is being typed. */
    val editing: Boolean = page.numberEditing.value
    // What:     `BackHandler(enabled = editing)` receives system Back before the host's route Back handler.
    // Why:      Back while typing restores the old number and stays on the page, as D144 requires.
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
        latestLimit.value = limit
        if (page.embedded.value != isEmbedded) page.embedded.value = isEmbedded
        if (page.header.embeddedStartInset.value != DESTINATION_SIDE_INSET.value) {
            page.header.embeddedStartInset.value = DESTINATION_SIDE_INSET.value
        }
        if (page.backSpokenName.value != TRACK_LEVEL_MEMORY_BACK_DESCRIPTION) {
            page.backSpokenName.value = TRACK_LEVEL_MEMORY_BACK_DESCRIPTION
        }
        if (page.tabStartsEditing.value) page.tabStartsEditing.value = false
        if (page.label.value != TRACK_LEVEL_MEMORY_SETTING_TITLE) {
            page.label.value = TRACK_LEVEL_MEMORY_SETTING_TITLE
        }
        if (page.value.value != shownMb) page.value.value = shownMb
        if (page.minimum.value != TRACK_LEVEL_MEMORY_MIN_MB) page.minimum.value = TRACK_LEVEL_MEMORY_MIN_MB
        if (page.maximum.value != maximumMb) page.maximum.value = maximumMb
        if (page.step.value != stepMb) page.step.value = stepMb
        if (page.decreaseDescription.value != decreaseDescription) {
            page.decreaseDescription.value = decreaseDescription
        }
        if (page.increaseDescription.value != increaseDescription) {
            page.increaseDescription.value = increaseDescription
        }
        if (page.canDecrease.value != canDecrease) page.canDecrease.value = canDecrease
        if (page.canIncrease.value != canIncrease) page.canIncrease.value = canIncrease
        if (page.memoryChosen.value != memoryChosen) page.memoryChosen.value = memoryChosen
        if (page.resetLine.value != resetLine) page.resetLine.value = resetLine
        page.back.f = { onBack?.invoke() }
        page.stepMemory.f = { direction -> stepLimit(direction) }
        page.setMemory.f = { valueMb -> setLimit(valueMb) }
        page.resetMemory.f = { resetLimit() }
    }
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme()))
            .semantics { paneTitle = TRACK_LEVEL_MEMORY_SETTING_TITLE },
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        Box(
            modifier = Modifier.weight(1f).fillMaxWidth().imePadding()
                .windowInsetsPadding(WindowInsets.navigationBars),
        ) {
            CompositionLocalProvider(LocalSlintFocusWholeWindow provides !isEmbedded) {
                generatedScreenHost(fold = fold) {
                    MemoryPage(page, Modifier.fillMaxSize())
                }
            }
        }
    }
}
