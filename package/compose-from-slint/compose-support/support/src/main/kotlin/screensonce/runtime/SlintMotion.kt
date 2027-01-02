// What: the Compose runtime for Slint's `animate` blocks, states, `Timer` elements and `animation-tick()`.
// Why: generated screens must show the same interpolated values at the same times as Slint, without
// recomposing a running animation, and must stop cleanly when the screen leaves composition.
package screensonce.runtime

// What: `Composable`, `CompositionLocalProvider`, `DisposableEffect`, `LaunchedEffect`, `MutableState`,
// `mutableStateOf` and `remember` let the runtime drive one frame loop per screen and hold its state.
// Why: a screen's animations and timers need a frame clock tied to the composition, which cancels on leave.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect, useRef, useState } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
// What: `Brush`, `Color` and `SolidColor` are Compose's paint values, so animated brushes and colours interpolate
// into values Compose draws.
// Why: Slint animates fills and colours as well as lengths and floats.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush, Color, SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `kotlin.math` helpers implement the easing curves Slint accepts.
// Why: cubic bezier solving, elastic and bounce curves need rounding, powers, sine and absolute values.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as math from 'std/math';
// ```
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.round
import kotlin.math.roundToInt
import kotlin.math.sin

// What: `enum class SlintEasingKind` names the easing families the runtime evaluates.
// Why: Slint's easing values are cubic beziers, elastic curves or bounce curves, and each has its own formula.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintEasingKind = 'cubic' | 'easeInElastic' | 'easeOutElastic' | 'easeInOutElastic' | 'easeInBounce' | 'easeOutBounce' | 'easeInOutBounce';
// ```
enum class SlintEasingKind {
    // A cubic-bezier control curve.
    CubicBezier,
    // Elastic ease-in.
    EaseInElastic,
    // Elastic ease-out.
    EaseOutElastic,
    // Elastic ease-in-out.
    EaseInOutElastic,
    // Bounce ease-in.
    EaseInBounce,
    // Bounce ease-out.
    EaseOutBounce,
    // Bounce ease-in-out.
    EaseInOutBounce,
}

// What: `class SlintEasing` is one Slint easing value.
// Why: generated code names an easing curve on a `SlintAnimationSpec` and the runtime turns progress into a curve.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintEasing { constructor(public kind: SlintEasingKind, public a = 0, public b = 0, public c = 1, public d = 1) {} }
// ```
class SlintEasing private constructor(
    // Which formula evaluates this curve.
    private val kind: SlintEasingKind,
    // First cubic-bezier control point's x coordinate.
    private val a: Float,
    // First cubic-bezier control point's y coordinate.
    private val b: Float,
    // Second cubic-bezier control point's x coordinate.
    private val c: Float,
    // Second cubic-bezier control point's y coordinate.
    private val d: Float,
) {
    // What: `fun transform(value)` turns linear progress in 0..1 into curved progress.
    // Why: Slint applies the named curve to each animation frame's progress.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // transform(value: number): number { ... }
    // ```
    fun transform(value: Float): Float {
        // Clamp outside the expected range so extrapolation stays finite.
        val progress: Float = value.coerceIn(0f, 1f)
        // Pick the formula for this curve family.
        return when (kind) {
            // Cubic bezier curves solve x(t) = progress and evaluate y(t).
            SlintEasingKind.CubicBezier -> return cubicBezierValue(a, b, c, d, progress)
            // Elastic curves follow the standard formula with a full oscillation over the range.
            SlintEasingKind.EaseInElastic -> {
                if (progress == 0f) return 0f
                if (progress == 1f) return 1f
                val c4 = 2f * PI.toFloat() / 3f
                return -(2f.pow(10f * progress - 10f)) * sin((progress * 10f - 10.75f) * c4)
            }
            // Elastic ease-out starts with an overshoot and settles at one.
            SlintEasingKind.EaseOutElastic -> {
                if (progress == 0f) return 0f
                if (progress == 1f) return 1f
                val c4 = 2f * PI.toFloat() / 3f
                return 2f.pow(-10f * progress) * sin((progress * 10f - 0.75f) * c4) + 1f
            }
            // Elastic ease-in-out mirrors the two elastic halves around the midpoint.
            SlintEasingKind.EaseInOutElastic -> {
                if (progress == 0f) return 0f
                if (progress == 1f) return 1f
                val c5 = 2f * PI.toFloat() / 4.5f
                if (progress < 0.5f) {
                    return -(2f.pow(20f * progress - 10f) * sin((20f * progress - 11.125f) * c5)) / 2f
                }
                return (2f.pow(-20f * progress + 10f) * sin((20f * progress - 11.125f) * c5)) / 2f + 1f
            }
            // Bounce curves use the standard four-piece parabola.
            SlintEasingKind.EaseInBounce -> return 1f - bounceOut(1f - progress)
            // Bounce ease-out.
            SlintEasingKind.EaseOutBounce -> return bounceOut(progress)
            // Bounce ease-in-out mirrors the bounce around the midpoint.
            SlintEasingKind.EaseInOutBounce -> {
                if (progress < 0.5f) return (1f - bounceOut(1f - 2f * progress)) / 2f
                return (1f + bounceOut(2f * progress - 1f)) / 2f
            }
        }
    }

    companion object {
        // What: `val Linear` is Slint's default linear curve.
        // Why: an animation without a written easing uses it.
        val Linear: SlintEasing = cubicBezier(0f, 0f, 1f, 1f)

        // What: `fun cubicBezier(a, b, c, d)` builds a cubic-bezier easing curve.
        // Why: `cubic-bezier(...)` in a `.slint` file and Slint's named curves both map here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function cubicBezier(a: number, b: number, c: number, d: number): SlintEasing { ... }
        // ```
        fun cubicBezier(a: Float, b: Float, c: Float, d: Float): SlintEasing =
            SlintEasing(SlintEasingKind.CubicBezier, a, b, c, d)

        // What: `val Ease` is Slint's named `ease` curve.
        // Why: the player's menu and overlays name `ease-out`; the other named curves follow the same table.
        val Ease: SlintEasing = cubicBezier(0.25f, 0.1f, 0.25f, 1f)
        // Slint's `ease-in` curve.
        val EaseIn: SlintEasing = cubicBezier(0.42f, 0f, 1f, 1f)
        // Slint's `ease-out` curve.
        val EaseOut: SlintEasing = cubicBezier(0f, 0f, 0.58f, 1f)
        // Slint's `ease-in-out` curve.
        val EaseInOut: SlintEasing = cubicBezier(0.42f, 0f, 0.58f, 1f)
        // The named quad curves.
        val EaseInQuad: SlintEasing = cubicBezier(0.11f, 0f, 0.5f, 0f)
        val EaseOutQuad: SlintEasing = cubicBezier(0.5f, 1f, 0.89f, 1f)
        val EaseInOutQuad: SlintEasing = cubicBezier(0.45f, 0f, 0.55f, 1f)
        // The named quart curves.
        val EaseInQuart: SlintEasing = cubicBezier(0.5f, 0f, 0.75f, 0f)
        val EaseOutQuart: SlintEasing = cubicBezier(0.25f, 1f, 0.5f, 1f)
        val EaseInOutQuart: SlintEasing = cubicBezier(0.76f, 0f, 0.24f, 1f)
        // The named quint curves.
        val EaseInQuint: SlintEasing = cubicBezier(0.64f, 0f, 0.78f, 0f)
        val EaseOutQuint: SlintEasing = cubicBezier(0.22f, 1f, 0.36f, 1f)
        val EaseInOutQuint: SlintEasing = cubicBezier(0.83f, 0f, 0.17f, 1f)
        // The named expo curves.
        val EaseInExpo: SlintEasing = cubicBezier(0.7f, 0f, 0.84f, 0f)
        val EaseOutExpo: SlintEasing = cubicBezier(0.16f, 1f, 0.3f, 1f)
        val EaseInOutExpo: SlintEasing = cubicBezier(0.87f, 0f, 0.13f, 1f)
        // The named back curves overshoot their range.
        val EaseInBack: SlintEasing = cubicBezier(0.36f, 0f, 0.66f, -0.56f)
        val EaseOutBack: SlintEasing = cubicBezier(0.34f, 1.56f, 0.64f, 1f)
        val EaseInOutBack: SlintEasing = cubicBezier(0.68f, -0.6f, 0.32f, 1.6f)
        // The named sine curves.
        val EaseInSine: SlintEasing = cubicBezier(0.12f, 0f, 0.39f, 0f)
        val EaseOutSine: SlintEasing = cubicBezier(0.61f, 1f, 0.88f, 1f)
        val EaseInOutSine: SlintEasing = cubicBezier(0.37f, 0f, 0.63f, 1f)
        // The named circ curves.
        val EaseInCirc: SlintEasing = cubicBezier(0.55f, 0f, 1f, 0.45f)
        val EaseOutCirc: SlintEasing = cubicBezier(0f, 0.55f, 0.45f, 1f)
        val EaseInOutCirc: SlintEasing = cubicBezier(0.85f, 0f, 0.15f, 1f)
        // Elastic families.
        val EaseInElastic: SlintEasing = SlintEasing(SlintEasingKind.EaseInElastic, 0f, 0f, 1f, 1f)
        val EaseOutElastic: SlintEasing = SlintEasing(SlintEasingKind.EaseOutElastic, 0f, 0f, 1f, 1f)
        val EaseInOutElastic: SlintEasing = SlintEasing(SlintEasingKind.EaseInOutElastic, 0f, 0f, 1f, 1f)
        // Bounce families.
        val EaseInBounce: SlintEasing = SlintEasing(SlintEasingKind.EaseInBounce, 0f, 0f, 1f, 1f)
        val EaseOutBounce: SlintEasing = SlintEasing(SlintEasingKind.EaseOutBounce, 0f, 0f, 1f, 1f)
        val EaseInOutBounce: SlintEasing = SlintEasing(SlintEasingKind.EaseInOutBounce, 0f, 0f, 1f, 1f)

        // What: `fun bounceOut(value)` is the standard bounce ease-out curve.
        // Why: both bounce ease-out and the two mirrored bounce curves share it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function bounceOut(value: number): number { ... }
        // ```
        private fun bounceOut(value: Float): Float {
            // The standard four-segment bounce with its constants.
            val n1 = 7.5625f
            val d1 = 2.75f
            if (value < 1f / d1) return n1 * value * value
            if (value < 2f / d1) {
                val shifted = value - 1.5f / d1
                return n1 * shifted * shifted + 0.75f
            }
            if (value < 2.5f / d1) {
                val shifted = value - 2.25f / d1
                return n1 * shifted * shifted + 0.9375f
            }
            val shifted = value - 2.625f / d1
            return n1 * shifted * shifted + 0.984375f
        }

        // What: `fun cubicBezierValue(a,b,c,d,progress)` solves x(t) = progress for a cubic bezier and returns y(t).
        // Why: CSS and Slint define cubic-bezier easings by their parametric curve, so x needs a root solve.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function cubicBezierValue(a: number, b: number, c: number, d: number, x: number): number { ... }
        // ```
        private fun cubicBezierValue(a: Float, b: Float, c: Float, d: Float, progress: Float): Float {
            // Slint treats a curve whose two x controls both leave [0,1] as linear.
            if ((a < 0f || a > 1f) && (c < 0f || c > 1f)) return progress
            // Evaluate the x polynomial at parameter t.
            fun xAt(t: Float): Float {
                val inv = 1f - t
                return 3f * inv * inv * t * a + 3f * inv * t * t * c + t * t * t
            }
            // Evaluate the x derivative used by Newton's method.
            fun dxAt(t: Float): Float {
                val inv = 1f - t
                return 3f * inv * inv * a + 6f * inv * t * (c - a) + 3f * t * t * (1f - c)
            }
            // Find t with a few Newton steps, falling back to bisection when the derivative is small.
            var t = progress
            repeat(8) {
                val error = xAt(t) - progress
                if (abs(error) <= 0.0001f) return yAt(t, b, d)
                val derivative = dxAt(t)
                if (abs(derivative) <= 0.000001f) return bisectBezier(progress, b, d, ::xAt)
                t = (t - error / derivative).coerceIn(0f, 1f)
            }
            return bisectBezier(progress, b, d, ::xAt)
        }

        // What: `fun bisectBezier(x, b, d, xAt)` finds the parameter by binary search when Newton stalls.
        // Why: some control points make the derivative zero near the solution.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function bisectBezier(x: number, b: number, d: number, xAt: (t: number) => number): number { ... }
        // ```
        private fun bisectBezier(
            progress: Float,
            b: Float,
            d: Float,
            xAt: (Float) -> Float,
        ): Float {
            // Bracket [0,1] and narrow it until the x error is small.
            var low = 0f
            var high = 1f
            var t = 0.5f
            repeat(20) {
                val x = xAt(t)
                if (abs(x - progress) < 0.0001f) return yAt(t, b, d)
                if (progress > x) low = t else high = t
                t = (low + high) * 0.5f
            }
            return yAt(t, b, d)
        }

        // What: `fun yAt(t, b, d)` evaluates the cubic bezier's y polynomial at parameter t.
        // Why: once x(t) matches progress, y(t) is the eased value returned to the animation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function yAt(t: number, b: number, d: number): number { ... }
        // ```
        private fun yAt(
            t: Float,
            b: Float,
            d: Float,
        ): Float {
            val inv = 1f - t
            return 3f * inv * inv * t * b + 3f * inv * t * t * d + t * t * t
        }
    }
}

// What: `enum class AnimationDirection` is Slint's animation direction property.
// Why: an animation can play forward, backward or alternate on repeated iterations.
//
// In TS you'd write (pseudocode):
// ```ts
// enum AnimationDirection { Normal, Reverse, Alternate, AlternateReverse }
// ```
enum class AnimationDirection {
    // Always from the old value to the new one.
    Normal,
    // Always from the new value to the old one.
    Reverse,
    // Forward on even iterations and backward on odd ones.
    Alternate,
    // Backward on even iterations and forward on odd ones.
    AlternateReverse,
}

// What: `data class SlintAnimationSpec` is the evaluated `animate` block for one change.
// Why: durations, delays, easing and direction can be expressions, so they are evaluated when the target changes.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintAnimationSpec = { duration: number; delay: number; easing: SlintEasing; iterationCount: number; direction: AnimationDirection; enabled: boolean };
// ```
data class SlintAnimationSpec(
    // Total length of one iteration in milliseconds.
    val duration: Float = 0f,
    // Time before the animation moves in milliseconds.
    val delay: Float = 0f,
    // Curve applied to progress inside one iteration.
    val easing: SlintEasing = SlintEasing.Linear,
    // Number of iterations; negative repeats forever, 0 jumps to the target.
    val iterationCount: Float = 1f,
    // Direction of iterations.
    val direction: AnimationDirection = AnimationDirection.Normal,
    // Whether animation runs at all; false jumps to the target.
    val enabled: Boolean = true,
)

// What: `data class SlintAnimationSample` is one computed animation value and whether the animation is done.
// Why: the animation track needs both the value to show and whether it can stop requesting frames.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintAnimationSample<T> = { value: T; finished: boolean };
// ```
data class SlintAnimationSample<T>(
    // Value to display at the sampled instant.
    val value: T,
    // True once the animation has no more frames to show.
    val finished: Boolean,
)

// What: `fun slintInterpolate(from, to, progress)` interpolates two Slint property values.
// Why: animations animate lengths, floats, ints, colours and brushes, and each type rounds as Slint does.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintInterpolate(from: unknown, to: unknown, progress: number): unknown { ... }
// ```
fun slintInterpolate(
    from: Any?,
    to: Any?,
    progress: Float,
): Any? {
    // Floats and lengths are linear in floating point.
    if (from is Float && to is Float) return from + progress * (to - from)
    // Ints round to nearest, as Slint's integer interpolation does.
    if (from is Int && to is Int) return from + (progress * (to - from)).roundToInt()
    // Colors interpolate each channel in 8-bit space and round like Slint stores them.
    if (from is Color && to is Color) {
        return Color(
            red = interpolateChannel(from.red, to.red, progress),
            green = interpolateChannel(from.green, to.green, progress),
            blue = interpolateChannel(from.blue, to.blue, progress),
            alpha = interpolateChannel(from.alpha, to.alpha, progress),
        )
    }
    // Solid brushes interpolate their solid colour; other brushes fall back to the nearest end.
    if (from is SolidColor && to is SolidColor) {
        return SolidColor(slintInterpolate(from.value, to.value, progress) as Color)
    }
    // For values without an interpolation rule, snap at the midpoint.
    return if (progress < 0.5f) from else to
}

// What: `fun interpolateChannel(from, to, progress)` interpolates one 0..1 colour channel in 8-bit steps.
// Why: Slint stores colours as 8-bit channels and quantizes them as its `color.rs` `round` does, so a half step
// truncates down instead of up.
//
// In TS you'd write (pseudocode):
// ```ts
// function interpolateChannel(from: number, to: number, progress: number): number { ... }
// ```
private fun interpolateChannel(
    from: Float,
    to: Float,
    progress: Float,
): Float {
    // Move in 8-bit units, adding a half only above the midpoint as Slint's quantize does.
    val bytes = from * 255f + progress * (to * 255f - from * 255f)
    val fraction = bytes - floor(bytes)
    val quantized = if (fraction > 0.5f) bytes + 0.5f else bytes
    return quantized.toInt().coerceIn(0, 255) / 255f
}

// What: `class SlintAnimationState<T>` computes one transition from a value to another at a given instant.
// Why: keeping the arithmetic pure lets tests compare every sampled time against Slint's clock directly.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintAnimationState<T> {
//   constructor(private from: T, private to: T, private spec: SlintAnimationSpec, private startNanos: number) {}
//   valueAt(nowNanos: number): SlintAnimationSample<T> { ... }
// }
// ```
class SlintAnimationState<T>(
    // Value the animation started from.
    private val from: T,
    // Target value the animation moves to.
    private val to: T,
    // Evaluated animation settings for this run.
    private val spec: SlintAnimationSpec,
    // Frame time in nanoseconds when the animation started.
    private val startNanos: Long,
) {
    // What: `fun valueAt(nowNanos)` computes the shown value at one frame instant.
    // Why: each frame or test sample asks for the value at its own time without mutating the animation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // valueAt(nowNanos: number): SlintAnimationSample<T> { ... }
    // ```
    fun valueAt(nowNanos: Long): SlintAnimationSample<T> {
        // A disabled or zero-length animation jumps to its target.
        if (!spec.enabled || spec.duration <= 0f || spec.iterationCount == 0f) {
            return SlintAnimationSample(to, true)
        }
        // Time since start in whole milliseconds, as Slint's clock counts.
        val elapsedMs = ((nowNanos - startNanos) / 1_000_000L).coerceAtLeast(0L)
        // Delay happens before the first iteration.
        val delayMs = spec.delay.toLong().coerceAtLeast(0L)
        if (elapsedMs < delayMs) {
            // During delay the reverse directions already show the target.
            return SlintAnimationSample(if (reversed(0L)) to else from, false)
        }
        // Time inside the animated part.
        val activeMs = elapsedMs - delayMs
        // Duration in whole milliseconds.
        val durationMs = spec.duration.toLong().coerceAtLeast(1L)
        // Infinite iteration count never finishes.
        if (spec.iterationCount < 0f) {
            val iteration = activeMs / durationMs
            val localMs = activeMs % durationMs
            return SlintAnimationSample(interpolated(iteration, localMs, durationMs), false)
        }
        // Total animated time; fractional iteration counts cut the last iteration short.
        val totalMs = spec.iterationCount.toDouble() * durationMs.toDouble()
        if (activeMs.toDouble() < totalMs) {
            val iteration = activeMs / durationMs
            val localMs = activeMs % durationMs
            return SlintAnimationSample(interpolated(iteration, localMs, durationMs), false)
        }
        // Finished: the final value depends on the last iteration the animation ran.
        val lastIteration = ceil(spec.iterationCount.toDouble()).toLong().coerceAtLeast(1L) - 1L
        val finishedIteration = minOf((activeMs / durationMs).coerceAtLeast(1L) - 1L, lastIteration)
        return SlintAnimationSample(if (reversed(finishedIteration)) from else to, true)
    }

    // What: `fun interpolated(iteration, localMs, durationMs)` computes the value during one iteration.
    // Why: direction flips progress and easing curves transform it before interpolation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // interpolated(iteration: number, localMs: number, durationMs: number): T { ... }
    // ```
    private fun interpolated(
        iteration: Long,
        localMs: Long,
        durationMs: Long,
    ): T {
        // Linear progress through this iteration.
        var progress = (localMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f)
        // Reverse directions flip the progress.
        if (reversed(iteration)) progress = 1f - progress
        // Apply the curve, then interpolate between the endpoints.
        val eased = spec.easing.transform(progress)
        @Suppress("UNCHECKED_CAST")
        return slintInterpolate(from, to, eased) as T
    }

    // What: `fun reversed(iteration)` says whether this iteration runs backwards.
    // Why: the four animation directions choose per-direction and per-iteration reversal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reversed(iteration: number): boolean { ... }
    // ```
    private fun reversed(iteration: Long): Boolean {
        return when (spec.direction) {
            AnimationDirection.Normal -> false
            AnimationDirection.Reverse -> true
            AnimationDirection.Alternate -> iteration % 2L == 1L
            AnimationDirection.AlternateReverse -> iteration % 2L == 0L
        }
    }
}

// What: `data class SlintTrackedValue<T>` is one computed binding value together with the runtime objects it read.
// Why: animated bindings and state selection notice a changed dependency at the instant it changes.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintTrackedValue<T> = { value: T; dependencies: Set<unknown> };
// ```
data class SlintTrackedValue<T>(
    // The computed value.
    val value: T,
    // Runtime props or state machines read while computing it.
    val dependencies: Set<Any>,
)

// What: `interface SlintFrameListener` is one active animation, `animation-tick()` reader or timer waiting for frames.
// Why: the runtime updates each active piece on every frame and releases it when it finishes.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SlintFrameListener { onFrame(nowNanos: number): void }
// ```
interface SlintFrameListener {
    // Called on each frame while the listener is active.
    fun onFrame(nowNanos: Long)
}

// What: `object SlintMotionRuntime` owns the frame clock shared by one screen's animations.
// Why: Compose delivers frame times through `withFrameNanos`; one clock lets every animated value read the same time.
//
// In TS you'd write (pseudocode):
// ```ts
// const motionRuntime = { nowNanos: 0, active: false, listeners: new Set(), ... };
// ```
object SlintMotionRuntime {
    // Whether the system asks for motion to stand still; generated animation specs turn this into `enabled = false`.
    var reducedMotion: Boolean = false

    // Last frame time in nanoseconds, read by timers and `animation-tick()`.
    internal var nowNanos: Long = 0L

    // Spacing between the last two observed frames, used to place a timer start on the frame its change applies.
    internal var lastFrameIntervalNanos: Long = 0L

    // One frame at sixty frames a second, in nanoseconds: the step before any frame pairing was observed.
    internal const val NOMINAL_FRAME_NANOS: Long = 16_000_000L

    // Frames a restarted loop needs before its first tick reaches a listener: the frame that launches the
    // loop effect and the next frame its awaiter resumes on.
    internal const val FRAME_REGISTRATION_LAG_FRAMES: Long = 2L

    // Compose state mirror of the frame time so draw and layout readers invalidate on each frame.
    private val frameTime: MutableState<Long> = mutableStateOf(0L)

    // Compose state saying whether any animation needs frames.
    private val hasActiveFrameUsers: MutableState<Boolean> = mutableStateOf(false)

    // Active frame listeners; copied on each tick because a listener may add or remove one.
    private val listeners: LinkedHashSet<SlintFrameListener> = LinkedHashSet()

    // Whether any expression asked for `animation-tick()`, which keeps frames coming while composed.
    private var tickRequested: Boolean = false

    // Top-level hosts sharing this runtime; the clock resets only when the last one leaves composition.
    private var activeHostCount: Int = 0

    // What: `val nowNanosState` gives animated values the current frame time as Compose state.
    // Why: reading it inside placement or drawing invalidates only that phase when the clock ticks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nowNanosState = frameTime;
    // ```
    internal val nowNanosState: MutableState<Long> get() = frameTime

    // What: `val active` tells the host whether the frame loop should run.
    // Why: the host starts one `withFrameNanos` loop while animations are active and stops it when idle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get active(): boolean { return hasActiveFrameUsers.value; }
    // ```
    val active: Boolean get() = hasActiveFrameUsers.value

    // What: `fun acquire(listener)` adds an animation that needs frames.
    // Why: the frame loop must run until every active animation finishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function acquire(listener: SlintFrameListener): void { listeners.add(listener); hasActiveFrameUsers.value = true; }
    // ```
    fun acquire(listener: SlintFrameListener) {
        listeners.add(listener)
        hasActiveFrameUsers.value = true
    }

    // What: `fun release(listener)` removes a finished animation.
    // Why: with no listeners the host stops requesting frames, so an idle screen draws nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function release(listener: SlintFrameListener): void { listeners.delete(listener); hasActiveFrameUsers.value = listeners.isNotEmpty() || tickRequested; }
    // ```
    fun release(listener: SlintFrameListener) {
        listeners.remove(listener)
        hasActiveFrameUsers.value = listeners.isNotEmpty() || tickRequested
    }

    // What: `fun listensTo(listener)` says whether a listener is still registered for frames.
    // Why: a track whose listener was cleared with a gone host re-registers when its screen is shown again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function listensTo(listener: SlintFrameListener): boolean { return listeners.has(listener); }
    // ```
    internal fun listensTo(listener: SlintFrameListener): Boolean = listeners.contains(listener)

    // What: `fun hostEntered()` counts a top-level host joining this shared runtime.
    // Why: a host that composes beside another must not clear the other's running animations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function hostEntered(): void { activeHostCount += 1; }
    // ```
    internal fun hostEntered() {
        activeHostCount += 1
    }

    // What: `fun hasHosts()` says whether any top-level host is composed now.
    // Why: a retained animation must not register while no host exists to draw its frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function hasHosts(): boolean { return activeHostCount > 0; }
    // ```
    internal fun hasHosts(): Boolean = activeHostCount > 0

    // What: `fun hostLeft()` counts a top-level host leaving and clears the clock when none remain.
    // Why: an earlier gone host's listeners must not keep frames going, while a live host beside it keeps its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function hostLeft(): void { activeHostCount = Math.max(0, activeHostCount - 1); if (activeHostCount === 0) reset(); }
    // ```
    internal fun hostLeft() {
        if (activeHostCount > 0) activeHostCount -= 1
        if (activeHostCount == 0) reset()
    }

    // What: `fun observeFrame(nanos)` records a frame time for timers without invalidating Compose state.
    // Why: a timer's frame does not change any painted value, so it should not schedule a redraw by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function observeFrame(nanos: number): void { nowNanos = nanos; }
    // ```
    internal fun observeFrame(nanos: Long) {
        if (nanos > nowNanos) {
            lastFrameIntervalNanos = nanos - nowNanos
            nowNanos = nanos
        }
    }

    // What: `fun tick(nanos)` advances the shared frame clock and notifies active animations.
    // Why: one frame time is delivered to every animated value and listener in the same frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function tick(nanos: number): void { nowNanos = nanos; frameTime.value = nanos; for (const l of [...listeners]) l.onFrame(nanos); }
    // ```
    internal fun tick(nanos: Long) {
        if (nanos > nowNanos) {
            lastFrameIntervalNanos = nanos - nowNanos
        }
        nowNanos = nanos
        frameTime.value = nanos
        val snapshot = listeners.toList()
        for (listener in snapshot) listener.onFrame(nanos)
    }

    // What: `fun animationTickMs()` implements Slint's `animation-tick()` in milliseconds.
    // Why: the builtin returns elapsed milliseconds and keeps the screen's frame loop active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function animationTickMs(): number { tickRequested = true; hasActiveFrameUsers.value = true; frameTime.value; return nowNanos / 1_000_000; }
    // ```
    fun animationTickMs(): Float {
        tickRequested = true
        hasActiveFrameUsers.value = listeners.isNotEmpty() || tickRequested
        // Read the frame state so callers invalidate when it changes.
        frameTime.value
        return (nowNanos / 1_000_000L).toFloat()
    }

    // What: `fun reset()` clears the clock when the last top-level host leaves composition.
    // Why: a later screen starts at time zero with no stale active listeners.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function reset(): void { listeners.clear(); tickRequested = false; nowNanos = 0; frameTime.value = 0; hasActiveFrameUsers.value = false; }
    // ```
    internal fun reset() {
        listeners.clear()
        tickRequested = false
        nowNanos = 0L
        lastFrameIntervalNanos = 0L
        frameTime.value = 0L
        hasActiveFrameUsers.value = false
    }
}

// What: `val LocalSlintMotionHost` says whether an enclosing `SlintMotionHost` already drives the frame loop.
// Why: every generated component's `SlintComponent` wraps its content, and nested wrappers must not start a second loop.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintMotionHost = createContext(false);
// ```
private val LocalSlintMotionHost = compositionLocalOf<Boolean> { false }

// What: `@Composable fun SlintMotionHost(reducedMotion, content)` runs the screen's frame loop while animations need it.
// Why: one place starts `withFrameNanos`, stops when idle, and cancels the loop when the screen leaves composition.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintMotionHost(props: { reducedMotion?: boolean; children?: any }): any { ... }
// ```
@Composable
fun SlintMotionHost(
    reducedMotion: Boolean = false,
    content: @Composable () -> Unit,
) {
    // Inside an already wrapped screen the outer host owns the loop and the setting.
    if (LocalSlintMotionHost.current) {
        content()
        return
    }
    // Remember the previous setting to restore it on disposal.
    val previousReducedMotion = SlintMotionRuntime.reducedMotion
    SlintMotionRuntime.reducedMotion = reducedMotion
    // Count this host before content composes, so an animation a retained screen reads knows a host exists.
    remember { SlintMotionRuntime.hostEntered() }
    // Count the local this host provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(1)
    CompositionLocalProvider(LocalSlintMotionHost provides true) {
        content()
    }
    // Read the active flag after content so an animation-tick read in this composition starts the loop at once.
    val active = SlintMotionRuntime.active
    LaunchedEffect(active) {
        if (!active) return@LaunchedEffect
        while (true) {
            withFrameNanos { nanos ->
                SlintMotionRuntime.tick(nanos)
            }
        }
    }
    DisposableEffect(Unit) {
        onDispose {
            SlintMotionRuntime.reducedMotion = previousReducedMotion
            SlintMotionRuntime.hostLeft()
        }
    }
}

// What: `class SlintStateMachine` remembers the selected state, the one before it and when that changed.
// Why: state transitions choose their animation by direction and state, which needs both the current and previous state.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintStateMachine { currentState = 0; previousState = 0; changeTimeNanos = 0; updateSelection(newState, nowNanos) {} }
// ```
class SlintStateMachine {
    // Currently selected state number, zero for no state.
    var currentState: Int by mutableStateOf(0)
    // Previously selected state number.
    var previousState: Int by mutableStateOf(0)
    // Frame time when the selection last changed.
    var changeTimeNanos: Long = 0L
    // Keeps the dependency listener alive that re-evaluates the state selection when its conditions change.
    var selectionBinding: Any? = null

    // What: `fun updateSelection(newState, nowNanos)` changes the selected state and records the old one.
    // Why: transitions read the previous state to know which state is being left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updateSelection(newState: number, nowNanos: number): void { if (newState !== currentState) { previousState = currentState; currentState = newState; changeTimeNanos = nowNanos; } }
    // ```
    fun updateSelection(
        newState: Int,
        nowNanos: Long,
    ) {
        if (newState == currentState) return
        previousState = currentState
        currentState = newState
        changeTimeNanos = nowNanos
    }
}

// What: `class SlintAnimatedValue<T>` owns one generated property's animation track.
// Why: reading a generated property returns the interpolated value at the frame time, starting an animation when the target changes.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintAnimatedValue<T> {
//   constructor(initial: T, compute: () => T, spec: () => SlintAnimationSpec) { ... }
//   read(): T { ... }
//   dependencyChanged(nowNanos: number): void { ... }
// }
// ```
class SlintAnimatedValue<T>(
    // Called to read the binding's target value while recording the props it reads.
    private val trackCompute: (() -> T) -> SlintTrackedValue<T>,
    // Called when the target changes to evaluate duration, delay and easing.
    private val spec: () -> SlintAnimationSpec,
    // Registers this track for changes of the props it read.
    private val registerDependencies: (Set<Any>) -> Unit,
) : SlintFrameListener {
    // The plain binding computation once a generated binding initializes this track.
    private var compute: () -> T = { error("an animated binding reads before it is initialized") }
    // Value the binding currently aims at.
    private var target: T? = null
    // Whether target has been computed at least once.
    private var hasTarget: Boolean = false
    // Running animation, or null when the value sits at its target.
    private var animation: SlintAnimationState<T>? = null
    // Last value the animation showed, used as the next animation's start.
    private var lastValue: T? = null
    // Whether the target is being recomputed, guarding a dependency cycle.
    private var evaluating: Boolean = false
    // Whether the running animation was started while no frame loop read the clock, so it anchors on its first
    // frame instead of the stale clock time.
    private var anchorsOnFirstFrame: Boolean = false
    // The value the pending animation starts from.
    private var pendingFrom: T? = null
    // The animation settings evaluated when the target changed.
    private var pendingSpec: SlintAnimationSpec? = null
    // The clock time held when the pending animation started: no start time can precede it.
    private var pendingEarliestNanos: Long = 0L
    // The frame spacing held when the pending animation started, before the next tick replaces it.
    private var pendingFrameStepNanos: Long = 0L

    // What: `fun initialize(compute)` computes the first target without animating.
    // Why: the first evaluation installs the binding's value, as Slint does before any change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // initialize(compute: () => T): void { this.compute = compute; const initial = this.evaluateTarget(); this.target = initial; this.lastValue = initial; this.hasTarget = true; }
    // ```
    fun initialize(compute: () -> T) {
        if (hasTarget) return
        this.compute = compute
        // Evaluate once to learn the initial target and its dependencies.
        val initial = evaluateTarget()
        target = initial
        lastValue = initial
        hasTarget = true
    }

    // What: `fun read()` returns the current animated value.
    // Why: a draw or placement reads this each frame; the value moves only when the target changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // read(): T { const now = SlintMotionRuntime.nowNanos; this.refreshTarget(now); return this.valueAt(now); }
    // ```
    fun read(): T {
        // Evaluate the binding and refresh its tracked dependencies.
        val tracked = trackCompute(compute)
        registerDependencies(tracked.dependencies)
        val oldTarget = target
        if (!hasTarget) {
            target = tracked.value
            lastValue = tracked.value
            hasTarget = true
        } else if (tracked.value != oldTarget) {
            startAnimation(tracked.value, SlintMotionRuntime.nowNanos)
        }
        // A running animation whose listener a gone host cleared registers again when its screen returns.
        if (animation != null && SlintMotionRuntime.hasHosts()) acquire()
        return valueAt(SlintMotionRuntime.nowNanos)
    }

    // What: `fun dependencyChanged(nowNanos)` re-evaluates immediately when a generated prop it reads changes.
    // Why: Slint anchors an animation to the instant its target changed, even before the next frame reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dependencyChanged(nowNanos: number): void { if (evaluating) return; const next = this.evaluateTarget(); if (!hasTarget) { ... } else if (next !== target) this.startAnimation(next, nowNanos); }
    // ```
    fun dependencyChanged(nowNanos: Long) {
        if (evaluating) return
        evaluating = true
        val next = evaluateTarget()
        evaluating = false
        if (!hasTarget) {
            target = next
            lastValue = next
            hasTarget = true
            return
        }
        if (next != target) startAnimation(next, nowNanos)
    }

    // What: `fun setConstantValue(newValue)` turns an animated binding into a constant target and animates to it.
    // Why: assigning a Slint property that has an `animate` block starts that animation from the shown value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setConstantValue(newValue: T): void { this.compute = () => newValue; this.dependencyChanged(SlintMotionRuntime.nowNanos); }
    // ```
    fun setConstantValue(newValue: T) {
        // The binding is replaced by the assigned constant, as Slint removes a bound property on assignment.
        compute = { newValue }
        // Start the animation at the write instant.
        dependencyChanged(SlintMotionRuntime.nowNanos)
    }

    // What: `override fun onFrame(nowNanos)` anchors or advances the animation and notices its finish.
    // Why: once finished it releases the frame loop so an idle screen stops drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onFrame(nowNanos: number): void { this.anchorIfNeeded(nowNanos); const a = this.animation; if (a == null) return; const s = a.valueAt(nowNanos); lastValue = s.value; if (s.finished) { animation = null; release(); } }
    // ```
    override fun onFrame(nowNanos: Long) {
        // Give a pending animation the start time its first frame implies.
        anchorPending(nowNanos)
        val currentAnimation = animation ?: return
        val sample = currentAnimation.valueAt(nowNanos)
        lastValue = sample.value
        if (sample.finished) {
            animation = null
            release()
        }
    }

    // What: `private fun anchorPending(nowNanos)` gives a pending animation its start time from the first frame.
    // Why: a clock with no frame loop holds an old frame time, while the loop needs frames before its first tick
    // reaches this listener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function anchorPending(nowNanos: number): void { if (!this.anchorsOnFirstFrame) return; this.anchorsOnFirstFrame = false; const from = this.pendingFrom as T; const spec = this.pendingSpec as SlintAnimationSpec; const start = nowNanos - (SlintMotionRuntime.lastFrameIntervalNanos > 0 ? SlintMotionRuntime.lastFrameIntervalNanos : SlintMotionRuntime.NOMINAL_FRAME_NANOS) * SlintMotionRuntime.FRAME_REGISTRATION_LAG_FRAMES; this.animation = new SlintAnimationState(from, this.target as T, spec, start); this.awaitingFrame = null; }
    // ```
    private fun anchorPending(nowNanos: Long) {
        // A confirmed start needs no anchor.
        if (!anchorsOnFirstFrame) return
        anchorsOnFirstFrame = false
        val from = pendingFrom
        val spec = pendingSpec
        val nextTarget = target
        if (from == null || spec == null || nextTarget == null) return
        val frameStep = if (pendingFrameStepNanos > 0L) {
            pendingFrameStepNanos
        } else {
            SlintMotionRuntime.NOMINAL_FRAME_NANOS
        }
        val startNanos = maxOf(pendingEarliestNanos, nowNanos - frameStep * SlintMotionRuntime.FRAME_REGISTRATION_LAG_FRAMES)
        animation = SlintAnimationState(from, nextTarget, spec, startNanos)
        pendingFrom = null
        pendingSpec = null
    }

    // What: `fun evaluateTarget()` evaluates the binding and records the props it read.
    // Why: a prop change must start the animation at that instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // evaluateTarget(): T { let value: T; const deps = new Set<Any>(); value = recordDependencies(() => { ... }); registerDependencies(deps); return value; }
    // ```
    private fun evaluateTarget(): T {
        val tracked = trackCompute(compute)
        registerDependencies(tracked.dependencies)
        return tracked.value
    }

    // What: `fun startAnimation(nextTarget, nowNanos)` begins an animation from the current shown value.
    // Why: retargeting mid-way starts from where the value is, as Slint does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startAnimation(nextTarget: T, nowNanos: number): void { const from = this.valueAt(nowNanos); const animationSpec = spec(); this.target = nextTarget; this.lastValue = from; if (!animationSpec.enabled || animationSpec.duration <= 0f || animationSpec.iterationCount == 0f) { this.animation = null; this.lastValue = nextTarget; release(); return; } this.animation = new SlintAnimationState(from, nextTarget, animationSpec, nowNanos); this.lastValue = nextTarget; acquire(); }
    // ```
    private fun startAnimation(
        nextTarget: T,
        nowNanos: Long,
    ) {
        val from = valueAt(nowNanos)
        val animationSpec = spec()
        target = nextTarget
        if (!animationSpec.enabled || animationSpec.duration <= 0f || animationSpec.iterationCount == 0f) {
            animation = null
            anchorsOnFirstFrame = false
            lastValue = nextTarget
            release()
            return
        }
        // When no frame loop was reading the clock, the clock holds an old frame time: keep the start value and
        // anchor the animation on its first frame instead.
        if (!SlintMotionRuntime.active) {
            anchorsOnFirstFrame = true
            pendingFrom = from
            pendingSpec = animationSpec
            pendingEarliestNanos = nowNanos
            pendingFrameStepNanos = SlintMotionRuntime.lastFrameIntervalNanos
            animation = null
            acquire()
            return
        }
        anchorsOnFirstFrame = false
        animation = SlintAnimationState(from, nextTarget, animationSpec, nowNanos)
        acquire()
    }

    // What: `fun valueAt(nowNanos)` returns the value to show at one instant.
    // Why: a finished animation returns its final value once, then the target takes over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // valueAt(nowNanos: number): T { const a = this.animation; if (a == null) return (target ?? lastValue) as T; const sample = a.valueAt(nowNanos); lastValue = sample.value; if (sample.finished) { animation = null; release(); } return sample.value; }
    // ```
    private fun valueAt(nowNanos: Long): T {
        // What:     `SlintMotionRuntime.nowNanosState.value` is read only while this track has an animation or waits
        //           for its first frame.
        // Why:      Reading it subscribes the caller to every frame tick of the whole runtime, so an idle animated
        //           property read during composition would recompose its component whenever any other animation,
        //           such as a menu fading in, draws frames, even though its value stays the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (animation !== null || anchorsOnFirstFrame) frameTime.value;
        // ```
        if (animation != null || anchorsOnFirstFrame) {
            SlintMotionRuntime.nowNanosState.value
        }
        // A pending animation shows its start value until its first frame arrives.
        if (anchorsOnFirstFrame) {
            val pending = pendingFrom
            if (pending != null) return pending
            @Suppress("UNCHECKED_CAST")
            return lastValue as T
        }
        val currentAnimation = animation
        if (currentAnimation == null) {
            @Suppress("UNCHECKED_CAST")
            return lastValue as T
        }
        val sample = currentAnimation.valueAt(nowNanos)
        lastValue = sample.value
        if (sample.finished) {
            animation = null
            release()
        }
        return sample.value
    }

    // What: `fun acquire()` adds this track to the frame clock when it is not already registered.
    // Why: an active animation needs frames until it finishes, and a reset clears the runtime's registration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // acquire(): void { if (SlintMotionRuntime.listensTo(this)) return; SlintMotionRuntime.acquire(this); }
    // ```
    private fun acquire() {
        if (SlintMotionRuntime.listensTo(this)) return
        SlintMotionRuntime.acquire(this)
    }

    // What: `fun release()` removes this track from the frame clock when it is registered.
    // Why: finished animations must leave the screen idle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(): void { if (!SlintMotionRuntime.listensTo(this)) return; SlintMotionRuntime.release(this); }
    // ```
    private fun release() {
        if (!SlintMotionRuntime.listensTo(this)) return
        SlintMotionRuntime.release(this)
    }
}
