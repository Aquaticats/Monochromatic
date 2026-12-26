// The seek row's live position and duration: sampled from the controller only while the screen is visible, with the
// first composition reading the engine at once so a restored track shows its place and length without a zero frame.

// What:     `package dev.monochromatic.musicplayer` places this composable beside the host that calls it.
// Why:      `playerHost` is in this package and calls `rememberPlaybackProgress` without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Composable` marks the progress reader as a Compose function.
// Why:      Its remembered state and effect follow the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// // A React hook or component.
// ```
import androidx.compose.runtime.Composable

// What:     `LaunchedEffect` runs the poll loop tied to the controller and the selected-track flag.
// Why:      The loop ends when the composition leaves or the selected track goes.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => { /* poll while selected */ }, [controller, hasTrack]);
// ```
import androidx.compose.runtime.LaunchedEffect

// What:     `getValue`, `setValue`, `mutableDoubleStateOf` and `remember` hold the two doubles.
// Why:      Compose draws a new value when either changes, and remembers it across recompositions.
//
// In TS you'd write (pseudocode):
// ```ts
// const [value] = useState(0.0);
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableDoubleStateOf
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

// What:     `LocalLifecycleOwner` supplies the activity's lifecycle to the composition.
// Why:      The poll loop runs only while that lifecycle is at least STARTED.
//
// In TS you'd write (pseudocode):
// ```ts
// const owner = useContext(LifecycleContext);
// ```
import androidx.lifecycle.compose.LocalLifecycleOwner

// What:     `repeatOnLifecycle` runs its block while the lifecycle is at least the given state.
// Why:      Leaving the screen cancels the block and asking stops; returning launches it again and reads at once.
//
// In TS you'd write (pseudocode):
// ```ts
// while (visible) { await poll(); }
// ```
import androidx.lifecycle.repeatOnLifecycle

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
/** Milliseconds between two questions for the place and the length. */
private const val POSITION_POLL_MS: Long = 200L

/** Holds live seek position and duration sampled from current controller. */
internal data class PlaybackProgress(
    /** Stores elapsed playback seconds. */
    val position: Double,
    /** Stores current track duration seconds. */
    val duration: Double,
)

/**
 * Returns Compose-observable playback progress retargeted when controller changes.
 *
 * The time belongs to a track, so it goes with the track: while none is selected both values are zero from the very
 * composition that shows the selection gone, not from the next poll of the engine. Both values are read at once on the
 * first composition too, so a track already selected never shows zeros first.
 *
 * A visible screen keeps asking the engine every interval while a track is selected, paused or not: a file restored
 * paused reports its length only after it has opened, and a paused seek reaches the worker after the frame, so each
 * of those values arrives on a later poll. Only a hidden screen stops asking, and coming back reads at once.
 */
@Composable
internal fun rememberPlaybackProgress(controller: PlayerController): PlaybackProgress {
    /** True while a track is selected, which is the only time there is a time to show. */
    val hasTrack: Boolean = controller.uiState.currentIndex != null
    /** Lifecycle owner of the screen that hosts this composition. */
    val lifecycleOwner = LocalLifecycleOwner.current
    /** Holds live playback position, read at once when a track appears or goes. */
    var position: Double by remember(controller, hasTrack) {
        mutableDoubleStateOf(if (hasTrack) controller.positionSec() else 0.0)
    }
    /** Holds live track duration, read at once when a track appears or goes. */
    var duration: Double by remember(controller, hasTrack) {
        mutableDoubleStateOf(if (hasTrack) controller.durationSec() else 0.0)
    }
    LaunchedEffect(controller, hasTrack, lifecycleOwner) {
        lifecycleOwner.repeatOnLifecycle(Lifecycle.State.STARTED) {
            while (hasTrack) {
                position = controller.positionSec()
                duration = controller.durationSec()
                delay(POSITION_POLL_MS)
            }
        }
    }
    return PlaybackProgress(position = position, duration = duration)
}
