// The seek row's live position and duration: sampled from the controller only while a track can advance and the
// screen is visible, and read at once whenever a pause, a seek, a song change or coming back makes the shown value
// wrong.

// What:     `package dev.monochromatic.musicplayer` places this composable beside the host that calls it.
// Why:      `playerHost` is in this package and calls `rememberPlaybackProgress` without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Composable` marks the progress reader as a Compose function.
// Why:      Its remembered state and effects follow the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// // A React hook or component.
// ```
import androidx.compose.runtime.Composable

// What:     `DisposableEffect` adds and removes the lifecycle observer.
// Why:      The visible flag must follow the screen's stop and start events.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => { const off = lifecycle.subscribe(onChange); return off; }, [owner]);
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `LaunchedEffect` runs the poll loop keyed on the track and visibility state.
// Why:      Changing any key cancels the old loop and reads the new place at once.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => { /* read once, then poll while playing */ }, [controller, hasTrack, playing, visible, track, turn]);
// ```
import androidx.compose.runtime.LaunchedEffect

// What:     `getValue`, `setValue`, `mutableStateOf` and `remember` hold the visible flag and the two doubles.
// Why:      Compose draws a new value when any of them changes.
//
// In TS you'd write (pseudocode):
// ```ts
// const [visible, setVisible] = useState(initial); const value = useRef(0.0);
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

// What:     `Lifecycle` names the STARTED state at which the screen counts as visible.
// Why:      A stopped activity keeps its composition while nobody sees the seek row.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.visibilityState === "visible"
// ```
import androidx.lifecycle.Lifecycle

// What:     `LifecycleOwner` is the screen whose lifecycle the reader observes.
// Why:      The helper takes any owner so a test can supply one without an activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { LifecycleOwner } from "androidx/lifecycle";
// ```
import androidx.lifecycle.LifecycleOwner

// What:     `LifecycleEventObserver` tells the composition about every lifecycle event.
// Why:      The visible flag updates when the screen stops or starts.
//
// In TS you'd write (pseudocode):
// ```ts
// const observer = (event) => setVisible(owner.lifecycle.currentState.isAtLeast("started"));
// ```
import androidx.lifecycle.LifecycleEventObserver

// What:     `LocalLifecycleOwner` supplies the activity's lifecycle to the composition.
// Why:      The progress reader asks whether the screen that owns it is visible.
//
// In TS you'd write (pseudocode):
// ```ts
// const owner = useContext(LifecycleContext);
// ```
import androidx.lifecycle.compose.LocalLifecycleOwner

// What:     `delay` waits one poll interval between questions.
// Why:      The engine is not asked faster than the shared cadence.
//
// In TS you'd write (pseudocode):
// ```ts
// await new Promise((resolve) => setTimeout(resolve, POSITION_POLL_MS));
// ```
import kotlinx.coroutines.delay

// What:     `POSITION_POLL_MS: Long = 200L` is the cadence of the seek bar's engine question, in milliseconds.
// Why:      It is 5 Hz, the shared cadence the desktop emits at; `Long` matches `delay`'s parameter.
//
// In TS you'd write (pseudocode):
// ```ts
// const POSITION_POLL_MS = 200;
// ```
private const val POSITION_POLL_MS: Long = 200L

/** Holds live seek position and duration sampled from current controller. */
internal data class PlaybackProgress(
    /** Stores elapsed playback seconds. */
    val position: Double,
    /** Stores current track duration seconds. */
    val duration: Double,
)

// What:     `private fun isScreenVisible(owner: LifecycleOwner): Boolean` tests whether the screen is at least STARTED.
// Why:      STARTED is when a screen is visible to the person; a stopped activity is backgrounded.
//
// In TS you'd write (pseudocode):
// ```ts
// const isScreenVisible = (owner) => owner.lifecycle.currentState >= "started";
// ```
private fun isScreenVisible(owner: LifecycleOwner): Boolean =
    owner.lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)

// What:     `private fun rememberScreenVisible(): Boolean` returns the screen's visibility as Compose state.
// Why:      The poll loop must stop when the screen leaves view and read once when it returns.
//
// In TS you'd write (pseudocode):
// ```ts
// function useScreenVisible() { const owner = useLifecycleOwner(); const [v, setV] = useState(isScreenVisible(owner)); useEffect(...); return v; }
// ```
@Composable
private fun rememberScreenVisible(): Boolean {
    /** Lifecycle owner of the screen that hosts this composition. */
    val owner = LocalLifecycleOwner.current
    /** Whether the screen is visible now, replaced on every lifecycle event. */
    var visible: Boolean by remember(owner) { mutableStateOf(isScreenVisible(owner)) }
    DisposableEffect(owner) {
        /** Observer that updates the visible flag as the screen starts and stops. */
        val observer = LifecycleEventObserver { _, _ -> visible = isScreenVisible(owner) }
        owner.lifecycle.addObserver(observer)
        onDispose { owner.lifecycle.removeObserver(observer) }
    }
    return visible
}

/**
 * Returns Compose-observable playback progress retargeted when controller, track, playing state, seek or visibility
 * changes.
 *
 * The time belongs to a track, so it goes with the track: while none is selected both values are zero from the very
 * composition that shows the selection gone, not from the next poll of the engine. A paused or hidden screen asks the
 * engine nothing; it reads once when the pause, seek, song change or return makes the shown value stale.
 */
@Composable
internal fun rememberPlaybackProgress(controller: PlayerController): PlaybackProgress {
    /** Snapshot the reader keys its changes on. */
    val state = controller.uiState
    /** True while a track is selected, which is the only time there is a time to show. */
    val hasTrack: Boolean = state.currentIndex != null
    /** Whether the loaded track is advancing, which is the only time the place moves. */
    val playing: Boolean = state.playing
    /** Identity of the selected track, so a change of song reads the new place at once. */
    val track = state.currentIndex
    /** Counter bumped by seeks and loads, so the new place shows before the next interval. */
    val turn: Int = controller.playbackTurn
    /** Whether the screen is visible to the person. */
    val visible: Boolean = rememberScreenVisible()
    /** Holds live playback position, reset at once when the selected track goes. */
    var position: Double by remember(controller, hasTrack) { mutableDoubleStateOf(0.0) }
    /** Holds live track duration, reset at once when the selected track goes. */
    var duration: Double by remember(controller, hasTrack) { mutableDoubleStateOf(0.0) }
    LaunchedEffect(controller, hasTrack, playing, visible, track, turn) {
        if (!hasTrack) {
            position = 0.0
            duration = 0.0
            return@LaunchedEffect
        }
        if (!visible) {
            return@LaunchedEffect
        }
        position = controller.positionSec()
        duration = controller.durationSec()
        if (!playing) {
            return@LaunchedEffect
        }
        while (true) {
            delay(POSITION_POLL_MS)
            position = controller.positionSec()
            duration = controller.durationSec()
        }
    }
    return PlaybackProgress(position = position, duration = duration)
}
