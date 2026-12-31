// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.runtime.*
import androidx.compose.runtime.snapshots.SnapshotStateObserver
import androidx.compose.ui.graphics.Color
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.Channel

/** One Slint property. It holds either a plain value or a lazily evaluated binding; setting it drops the binding, as in Slint. */
class Prop<T>(default: T) {
    private val own = mutableStateOf<Any?>(default, ValuePolicy)
    private var other: Prop<T>? = null
    /** Set for `animate x { … }`: how a change of this property moves from the old value to the new one. */
    var anim: (() -> PropertyAnimation)? = null
    private var tween: Tween<T>? = null

    @Suppress("UNCHECKED_CAST")
    private val target: T get() = own.value.let { if (it is Bound) it.state.value as T else it as T }

    val value: T get() {
        other?.let { return it.value }
        val spec = anim ?: return target
        val t = tween ?: Tween<T>().also { tween = it }
        return t.at(target, spec)
    }
    fun set(v: T) { val o = other; if (o != null) o.set(v) else own.value = v }
    fun init(v: T) = set(v)
    fun bind(f: () -> T) { val o = other; if (o != null) o.bind(f) else own.value = Bound(derivedStateOf(ValuePolicy) { f() }) }
    /** Two-way binding: from here on both names are one property. */
    fun link(p: Prop<T>) { var root = p; while (true) root = root.other ?: break; if (root !== this) other = root }

    private class Bound(val state: State<Any?>)
}

private object ValuePolicy : SnapshotMutationPolicy<Any?> {
    override fun equivalent(a: Any?, b: Any?) = if (a is FloatArray && b is FloatArray) a.contentEquals(b) else a == b
}

/** A callback slot. The .slint file or the host puts the function in. */
class Cb<F> { var f: F? by mutableStateOf(null) }

// ---- animation: Slint evaluates an animated property against one shared clock, so this does too ----

object Clock {
    private val tick = mutableLongStateOf(0L)
    private var running = 0L
    private val wake = Channel<Unit>(Channel.CONFLATED)
    /** The time of the current frame. Whoever reads it is read again on the next frame. */
    fun read(): Long { running = System.nanoTime(); wake.trySend(Unit); return tick.longValue }
    suspend fun run() { while (true) { wake.receive(); withFrameMillis { tick.longValue = it } } }
}

private class Tween<T> {
    private var from: T? = null
    private var to: T? = null
    private var known = false
    private var start = NONE
    private var moving = false
    private var last: T? = null

    fun at(goal: T, spec: () -> PropertyAnimation): T {
        if (!known) { known = true; to = goal; last = goal; return goal }
        if (goal != to) {
            val a = spec()
            to = goal
            if (!a.enabled || a.duration <= 0) { moving = false; last = goal; return goal }
            from = last; start = NONE; moving = true
        }
        if (!moving) return goal
        val a = spec()
        val now = Clock.read()
        if (start == NONE) { start = now; return last!! }
        val t = (now - start - a.delay).toFloat() / a.duration
        if (t >= 1f) { moving = false; last = goal; return goal }
        val v = mix(from!!, goal, a.easing(t.coerceAtLeast(0f)))
        last = v
        return v
    }
    @Suppress("UNCHECKED_CAST")
    private fun mix(a: T, b: T, t: Float): T = when (a) {
        is Float -> a + ((b as Float) - a) * t
        is Int -> (a + ((b as Int) - a) * t).toInt()
        is Color -> lerpColor(a, b as Color, t)
        is androidx.compose.ui.graphics.SolidColor -> androidx.compose.ui.graphics.SolidColor(lerpColor(a.value, (b as androidx.compose.ui.graphics.Brush).color(), t))
        else -> if (t < 1f) a else b
    } as T
    private companion object { const val NONE = Long.MIN_VALUE }
}

/** Slint mixes colours with premultiplied alpha in sRGB. */
private fun lerpColor(a: Color, b: Color, t: Float): Color {
    val al = a.alpha + (b.alpha - a.alpha) * t
    if (al <= 0f) return Color.Transparent
    fun c(x: Float, y: Float) = ((x * a.alpha + (y * b.alpha - x * a.alpha) * t) / al).coerceIn(0f, 1f)
    return Color(c(a.red, b.red), c(a.green, b.green), c(a.blue, b.blue), al)
}

data class PropertyAnimation(
    val angle_interpolation: E_AngleInterpolation = E_AngleInterpolation.Linear, val delay: Int = 0, val direction: E_AnimationDirection = E_AnimationDirection.Normal,
    val duration: Int = 0, val easing: Easing = LINEAR, val enabled: Boolean = true, val iteration_count: Float = 1f,
)
typealias Easing = (Float) -> Float
val LINEAR: Easing = { it }
fun cubic(a: Float, b: Float, c: Float, d: Float): Easing { val e = androidx.compose.animation.core.CubicBezierEasing(a, b, c, d); return { e.transform(it) } }

// ---- what runs while an element exists: `changed x => {}` handlers and timers ----

class Timer(val interval: () -> Float, val running: () -> Boolean, val triggered: () -> Unit) {
    internal val again = mutableIntStateOf(0)
    fun restart() { again.intValue++ }
}

/** The change handlers and timers of one element. Handlers run after the frame's changes are in, never in the middle of one. */
class Running(private val scope: CoroutineScope, private val queue: ChangeQueue) {
    private val watches = ArrayList<ChangeQueue.Watch>()
    private val jobs = ArrayList<Job>()
    fun <T> onChange(read: () -> T, run: () -> Unit) { watches += queue.watch(read, run) }
    fun timer(t: Timer) {
        var job: Job? = null
        val sync = {
            job?.cancel()
            job = if (!t.running()) null else scope.launch { while (true) { delay(t.interval().toLong().coerceAtLeast(1)); t.triggered() } }.also { jobs += it }
        }
        watches += queue.watch({ Triple(t.running(), t.interval(), t.again.intValue) }) { sync() }
        sync()
    }
    fun stop() { watches.forEach(queue::drop); watches.clear(); jobs.forEach { it.cancel() }; jobs.clear() }
}

class ChangeQueue(private val scope: CoroutineScope) {
    inner class Watch(val read: () -> Any?, val run: () -> Unit) { var last: Any? = null; var dirty = false }
    private val dirty = LinkedHashSet<Watch>()
    private val wake = Channel<Unit>(Channel.CONFLATED)
    private val observer = SnapshotStateObserver { it() }
    private val onChanged: (Watch) -> Unit = { dirty += it; wake.trySend(Unit) }
    fun watch(read: () -> Any?, run: () -> Unit) = Watch(read, run).also { observe(it) }
    private fun observe(w: Watch) { observer.observeReads(w, onChanged) { w.last = w.read() } }
    fun drop(w: Watch) { observer.clear(w); dirty -= w }
    fun start() { observer.start(); scope.launch { while (true) { wake.receive(); drain() } } }
    fun stop() { observer.stop(); observer.clear() }
    private fun drain() {
        repeat(10) {
            if (dirty.isEmpty()) return
            val now = dirty.toList(); dirty.clear()
            for (w in now) { val old = w.last; observe(w); if (w.last != old) w.run() }
            androidx.compose.runtime.snapshots.Snapshot.sendApplyNotifications()
        }
    }
}
