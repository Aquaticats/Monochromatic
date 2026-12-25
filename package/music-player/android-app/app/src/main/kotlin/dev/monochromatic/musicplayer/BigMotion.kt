//! Whether the system lets big movements move, as the round button's travel is one (D172).
//!
//! Android has three scales, for windows, for transitions and for animators. With any of the first two at zero the
//! big movement goes and the small animations stay; with the animators' at zero everything goes, the small ones
//! through Compose itself. The setting `Remove animations` sets all three to zero.
package dev.monochromatic.musicplayer

// What:     `ContentObserver` is called when a stored system value changes; `Handler(Looper.getMainLooper())` says
//           on which thread, the one that draws. `DisposableEffect` registers on entry and unregisters on leaving,
//           like React's `useEffect` with a cleanup.
// Why:      A scale can change while the app runs.
//
// In TS you'd write (pseudocode):
// ```ts
// const media = matchMedia('(prefers-reduced-motion: reduce)'); media.addEventListener('change', update);
// ```
import android.content.ContentResolver
import android.database.ContentObserver
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.util.Log
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext

/** Tag of the log lines about the system's motion scales. */
private const val BIG_MOTION_LOG_TAG: String = "BigMotion"

/** The system's scales any of which, at zero, takes the big movement away. */
private val MOTION_SCALES: List<String> = listOf(
    Settings.Global.WINDOW_ANIMATION_SCALE,
    Settings.Global.TRANSITION_ANIMATION_SCALE,
    Settings.Global.ANIMATOR_DURATION_SCALE,
)

/** Whether no scale is zero now. */
private fun bigMotionOn(resolver: ContentResolver): Boolean =
    MOTION_SCALES.all { scale -> Settings.Global.getFloat(resolver, scale, 1f) != 0f }

/**
 * Returns whether big movements move, following the three scales while the caller is composed.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function useBigMotion(): boolean
 * ```
 */
@Composable
internal fun rememberBigMotion(): State<Boolean> {
    /** Where the scales are read from. */
    val resolver: ContentResolver = LocalContext.current.contentResolver
    /** The answer as last read. */
    val on: MutableState<Boolean> = remember(resolver) { mutableStateOf(bigMotionOn(resolver)) }
    DisposableEffect(resolver) {
        /** Reads all three again when one of them changes. */
        val observer: ContentObserver = object : ContentObserver(Handler(Looper.getMainLooper())) {
            /** Reads the three scales again. */
            override fun onChange(selfChange: Boolean) {
                on.value = bigMotionOn(resolver)
                Log.i(BIG_MOTION_LOG_TAG, "a motion scale changed, big movements move=${on.value}")
            }
        }
        MOTION_SCALES.forEach { scale ->
            resolver.registerContentObserver(Settings.Global.getUriFor(scale), false, observer)
        }
        // A scale may have changed between the first reading and the registration.
        on.value = bigMotionOn(resolver)
        onDispose { resolver.unregisterContentObserver(observer) }
    }
    return on
}
