// What:     `package dev.monochromatic.musicplayer` places the composition counter beside the host it measures.
// Why:      The scroll test counts compositions of the host and its parts without charging ordinary screens.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.ui.Modifier` carries the test's counting nodes on the window root.
// Why:      The test counts measure and draw passes that reach the window outside its list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What:     `import androidx.compose.ui.draw.drawWithContent` wraps the root's draw pass and counts it.
// Why:      A draw reaching the window root means what stands outside the list is drawn again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawWithContent } from '@compose/ui';
// ```
import androidx.compose.ui.draw.drawWithContent
// What:     `import androidx.compose.ui.layout.layout` wraps the root's measure pass and counts it.
// Why:      A measure reaching the window root means what stands outside the list is measured again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui';
// ```
import androidx.compose.ui.layout.layout

/**
 * What:     `object CompositionTestHook` counts composition, measure and draw work while one measured scroll step runs.
 * Why:      A branch on a disabled flag keeps normal compositions untouched while a test reads exact counts.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const CompositionTestHook = {
 *   enabled: false, counts: new Map(), record(name) {}, reset() {}, stop() {}, count(name) {}, snapshot() {},
 * };
 * ```
 */
internal object CompositionTestHook {
    /**
     * What:     `var enabled: Boolean = false` turns counting on only while a test measures one step.
     * Why:      The host checks this flag at each composition entry and does no work when it is off.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let enabled = false;
     * ```
     */
    var enabled: Boolean = false

    /**
     * What:     `private val counts: MutableMap<String, Int> = LinkedHashMap()` records one count per named body.
     * Why:      A stable order lets the printed table list parts the same way every run.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const counts = new Map<string, number>();
     * ```
     */
    private val counts: MutableMap<String, Int> = LinkedHashMap()

    /**
     * What:     `fun record(name: String)` adds one composition of the body named [name].
     * Why:      Every counted body calls this at its top, and only a measured run keeps the count.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function record(name: string): void { if (!enabled) return; counts.set(name, (counts.get(name) ?? 0) + 1); }
     * ```
     */
    fun record(name: String) {
        if (!enabled) {
            return
        }
        counts[name] = (counts[name] ?: 0) + 1
    }

    /**
     * What:     `fun reset()` clears the counts and turns counting on.
     * Why:      Each measured step starts from zero so its table holds only that step's work.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function reset(): void { counts.clear(); enabled = true; }
     * ```
     */
    fun reset() {
        counts.clear()
        enabled = true
    }

    /**
     * What:     `fun stop()` turns counting off.
     * Why:      The test's own waits and assertions after a step must not add to its counts.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function stop(): void { enabled = false; }
     * ```
     */
    fun stop() {
        enabled = false
    }

    /**
     * What:     `fun count(name: String): Int` returns the count of one named body.
     * Why:      A rule names one body, such as a row, and checks its exact count.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function count(name: string): number { return counts.get(name) ?? 0; }
     * ```
     */
    fun count(name: String): Int = counts[name] ?: 0

    /**
     * What:     `fun snapshot(): Map<String, Int>` returns the counts of the last measured run.
     * Why:      The test prints the whole table once before any rule checks a row of it.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function snapshot(): Record<string, number> { return Object.fromEntries(counts); }
     * ```
     */
    fun snapshot(): Map<String, Int> = counts.toMap()
}

/**
 * What:     `fun Modifier.compositionTestCounted(label)` adds one measure and one draw check to a node.
 * Why:      The window root records a measure and a draw for every pass, and the check costs one branch when a test
 *           is not measuring.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function compositionTestCounted(modifier: Modifier, label: string): Modifier {
 *   return modifier.layout((m, c) => { record(label + ':measure'); return m.measure(c); })
 *     .drawWithContent((scope) => { record(label + ':draw'); scope.drawContent(); });
 * }
 * ```
 */
internal fun Modifier.compositionTestCounted(label: String): Modifier = this
    .layout { measurable, constraints ->
        CompositionTestHook.record("$label:measure")
        /** The child measured under the incoming constraints. */
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    }
    .drawWithContent {
        CompositionTestHook.record("$label:draw")
        drawContent()
    }
