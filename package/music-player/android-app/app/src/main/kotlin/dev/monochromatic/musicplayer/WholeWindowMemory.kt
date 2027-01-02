// What:     `package dev.monochromatic.musicplayer` places the window's Memory for track levels page beside the host.
// Why:      The generated page edits one whole-MB limit the host keeps and applies.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect, useRef } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_MIN_MB
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.clampTrackLevelMemoryLimitMb
import dev.monochromatic.musicplayer.core.effectiveTrackLevelMemoryLimitMb
import dev.monochromatic.musicplayer.core.memoryRangeMaxMb
import dev.monochromatic.musicplayer.core.stepTrackLevelMemoryLimit
import dev.monochromatic.musicplayer.core.trackLevelMemoryResetLine
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepDescription
import dev.monochromatic.musicplayer.core.trackLevelMemoryStepMb
import dev.monochromatic.musicplayer.core.trackLevelMemorySupportingLine

// What:     `fun wholeWindowMemory(window, limit, deviceMemoryMb, onChoose, settingsIsWide, onGo)` hands the saved
//           limit
//           over, sends each changed choice to the host, and writes the Settings row's supporting line.
// Why:      One host owns the limit; the page's stepper, reset row and the Settings row all read it from here.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowMemory(window, limit, deviceMemoryMb, onChoose, settingsIsWide, onGo): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands [limit] and [deviceMemoryMb] to [window] and sends the Memory page's changes to [onChoose]. */
@Composable
internal fun wholeWindowMemory(
    // The generated window.
    window: WholeWindow,
    // The current memory limit choice.
    limit: TrackLevelMemoryLimit,
    // The device's total memory in whole megabytes.
    deviceMemoryMb: Int,
    // Receives each changed choice.
    onChoose: (TrackLevelMemoryLimit) -> Unit,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    CompositionTestHook.record("wholeWindowMemory")
    // What:     `var latestLimit by remember { mutableStateOf(limit) }` holds the choice last handed to the host.
    // Why:      A typed draft applied and the step after it run before recomposition, so the step must read the new
    //           choice; the hand-written Android page kept the same record for that reason (D144).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const latestLimit = useRef(limit);
    // ```
    /** Choice last handed to the host, so a step right after a typed draft reads it before recomposition. */
    var latestLimit: TrackLevelMemoryLimit by remember { mutableStateOf(limit) }
    /** Hands one changed choice to the host and keeps it for the callbacks that follow in the same event. */
    fun choose(next: TrackLevelMemoryLimit) {
        latestLimit = next
        onChoose(next)
    }
    /** Moves the limit one power of two in [direction], -1 for smaller and 1 for larger. */
    fun stepLimit(direction: Int) {
        /** Choice the pressed direction leads to from the latest choice, or null at a range end. */
        val target: TrackLevelMemoryLimit? = stepTrackLevelMemoryLimit(
            limit = latestLimit,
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
    // Read the limit during composition so the values below follow it.
    /** Whole-MB number the page shows at rest. */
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
    handToWindow("memory") {
        latestLimit = limit
        window.state.pageBackSpokenName.setIfChanged(TRACK_LEVEL_MEMORY_BACK_DESCRIPTION)
        window.state.memoryLabel.setIfChanged(TRACK_LEVEL_MEMORY_SETTING_TITLE)
        window.state.memorySummary.setIfChanged(
            trackLevelMemorySupportingLine(limit = limit, deviceMemoryMb = deviceMemoryMb),
        )
        window.state.memoryValue.setIfChanged(shownMb)
        window.state.memoryMinimum.setIfChanged(TRACK_LEVEL_MEMORY_MIN_MB)
        window.state.memoryMaximum.setIfChanged(maximumMb)
        window.state.memoryStep.setIfChanged(stepMb)
        window.state.memoryDecreaseDescription.setIfChanged(decreaseDescription)
        window.state.memoryIncreaseDescription.setIfChanged(increaseDescription)
        window.state.memoryCanDecrease.setIfChanged(canDecrease)
        window.state.memoryCanIncrease.setIfChanged(canIncrease)
        window.state.memoryChosen.setIfChanged(memoryChosen)
        window.state.memoryResetLine.setIfChanged(resetLine)
        // The hand-written Android row kept Tab on the number at rest until a key opened it.
        window.state.memoryTabStartsEditing.setIfChanged(false)
        window.state.settingsStepMemory.f = { direction -> stepLimit(direction) }
        window.state.settingsSetMemory.f = { valueMb -> setLimit(valueMb) }
        window.state.settingsResetMemory.f = { resetLimit() }
        window.state.memoryBack.f = {
            if (settingsIsWide) {
                closeWideSettingsFromSubPage(window = window, onGo = onGo)
            } else {
                window.state.settingsStartOnMemory.setIfChanged(true)
                onGo(PlayerRoute.Settings)
            }
        }
    }
}
