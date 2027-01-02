// What: the six numbers Slint's layout solver reads from an element: minimum, preferred, maximum, minimum percent,
// maximum percent and stretch.
// Why: every support view and generated element answers layout questions with this pure record, never by asking
// Compose to measure a child first.
package screensonce.runtime

// What: `data class LayoutInfo` is an immutable record of one element's horizontal or vertical layout budget.
// Why: layouts compare the six fields and merge them without holding a Compose Measurable, so a parent can solve
// sizes before measuring children once.
//
// In TS you'd write (pseudocode):
// ```ts
// type LayoutInfo = { min: number; preferred: number; max: number; minPercent: number; maxPercent: number; stretch: number };
// ```
data class LayoutInfo(
    // What: `val min: Float` is the smallest length the element accepts, in logical pixels.
    // Why: the solver never shrinks a cell below it, so a row overflows its box instead of squeezing the cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // min: number;
    // ```
    val min: Float = 0f,
    // What: `val preferred: Float` is the length the element asks for before extra room is shared.
    // Why: a non-stretching layout places cells at their preferred bounded size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // preferred: number;
    // ```
    val preferred: Float = 0f,
    // What: `val max: Float` is the largest length the element accepts, or infinity for unbounded.
    // Why: a stretch loop stops a cell at its maximum and redistributes the remaining room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // max: number;
    // ```
    val max: Float = Float.POSITIVE_INFINITY,
    // What: `val minPercent: Float` is an optional minimum as a percentage of the parent's content basis.
    // Why: a `width: 50%` binding resolves only when the basis is finite and known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // minPercent: number;
    // ```
    val minPercent: Float = 0f,
    // What: `val maxPercent: Float` is an optional maximum as a percentage of the parent's content basis.
    // Why: the default 100 caps a cell at the available content when the basis is known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // maxPercent: number;
    // ```
    val maxPercent: Float = 100f,
    // What: `val stretch: Float` is the cell's share weight along the parent's main axis when room grows.
    // Why: a stretching layout gives spare room in proportion to these weights, falling back to equal shares when
    // every open cell has zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stretch: number;
    // ```
    val stretch: Float = 0f,
)

// What: `fun mergeLayoutInfo(first, second)` combines two element budgets as Slint merges a non-layout element
// with one child it takes its size from.
// Why: a rectangle with children reports the largest child minimum and preferred size, the smallest child
// maximum and the smallest stretch, so its parent layout sees the room its children need and allow.
//
// In TS you'd write (pseudocode):
// ```ts
// function mergeLayoutInfo(first: LayoutInfo, second: LayoutInfo): LayoutInfo {
//   return new LayoutInfo(
//     Math.max(first.min, second.min),
//     Math.max(first.preferred, second.preferred),
//     Math.min(first.max, second.max),
//     Math.max(first.minPercent, second.minPercent),
//     Math.min(first.maxPercent, second.maxPercent),
//     Math.min(first.stretch, second.stretch),
//   );
// }
// ```
fun mergeLayoutInfo(first: LayoutInfo, second: LayoutInfo): LayoutInfo = LayoutInfo(
    min = maxOf(first.min, second.min),
    preferred = maxOf(first.preferred, second.preferred),
    max = minOf(first.max, second.max),
    minPercent = maxOf(first.minPercent, second.minPercent),
    maxPercent = minOf(first.maxPercent, second.maxPercent),
    stretch = minOf(first.stretch, second.stretch),
)

// What: `interface SlintLayoutInfoSource` is the pair of pure size-info functions every element state and support
// builtin answers.
// Why: a parent layout calls `infoH` and `infoV` on any child without knowing whether it is a text, a rectangle or
// another box.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SlintLayoutInfoSource { infoH(ownHeight?: number): LayoutInfo; infoV(assignedWidth: number): LayoutInfo }
// ```
interface SlintLayoutInfoSource {
    // What: `fun infoH(ownHeight: Float = Float.NaN): LayoutInfo` returns the horizontal budget, with the element's
    // own settled height when one is known.
    // Why: a horizontal layout asks children for their horizontal info before assigning heights.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoH(ownHeight?: number): LayoutInfo;
    // ```
    fun infoH(ownHeight: Float = Float.NaN): LayoutInfo

    // What: `fun infoV(assignedWidth: Float): LayoutInfo` returns the vertical budget when the parent assigned a
    // width.
    // Why: wrapped text height depends on the width the layout solved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(assignedWidth: number): LayoutInfo;
    // ```
    fun infoV(assignedWidth: Float): LayoutInfo
}

// What: `object SlintLayoutInfoEvaluation` counts layout-info work nesting on the current thread.
// Why: a nested layout info is worked out directly inside the outer one, and a layout being measured asks
// for its cells' info directly, so every state read is observed by the reader that depends on it.
//
// In TS you'd write (pseudocode):
// ```ts
// const depth = { value: 0 };
// ```
internal object SlintLayoutInfoEvaluation {
    // What: `private val depth` holds how many layout-info solves are active on this thread.
    // Why: a nested call must bypass the kept derived size and read its states directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const depth = new ThreadLocal<number>(() => 0);
    // ```
    private val depth: ThreadLocal<Int> = ThreadLocal.withInitial { 0 }

    // What: `fun isNested()` says whether a layout-info solve is already running on this thread.
    // Why: nested solves read states directly instead of reading a child's kept derived size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function isNested(): boolean { return depth.get() > 0; }
    // ```
    fun isNested(): Boolean = depth.get() > 0

    // What: `fun enter()` marks one more active layout-info solve on this thread.
    // Why: layout measurement needs its cell reads observed against the states they depend on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function enter() { depth.set(depth.get() + 1); }
    // ```
    fun enter() {
        depth.set(depth.get() + 1)
    }

    // What: `fun leave()` ends one active layout-info solve on this thread.
    // Why: the nesting count returns to what it was before the solve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function leave() { depth.set(depth.get() - 1); }
    // ```
    fun leave() {
        depth.set(depth.get() - 1)
    }
}
