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

// What: `object SlintLayoutPass` numbers one synchronous layout pass across nested elements.
// Why: reading the same element's layout info several times in one pass must compute it once, not once per level.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintLayoutPass = { depth: 0, nextId: 0, currentId: 0, run(block) { ... } };
// ```
internal object SlintLayoutPass {
    // What: `private var depth: Int = 0` counts nested pass scopes so only the outermost starts a new pass.
    // Why: a nested layout measure runs inside its parent's pass and must keep that pass's cached sizes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let depth = 0;
    // ```
    private var depth: Int = 0

    // What: `private var nextId: Int = 0` makes every top-level pass's number differ from earlier ones.
    // Why: an element's cached layout info must never match a later pass by number alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nextId = 0;
    // ```
    private var nextId: Int = 0

    // What: `var currentId: Int = 0` is the number of the running pass, or zero outside one.
    // Why: each element keeps the pass number beside its cached layout info to know whether it still applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let currentId = 0;
    // ```
    var currentId: Int = 0
        private set

    // What: `fun run(block)` runs one block in a layout pass, reusing the enclosing pass when there is one.
    // Why: one top-level size query, or one layout measure, computes every nested element's layout info once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function run(block) {
    //   if (depth > 0) return block();
    //   nextId += 1;
    //   if (nextId === 0) nextId = 1;
    //   currentId = nextId;
    //   depth = 1;
    //   try { return block(); } finally { depth = 0; currentId = 0; }
    // }
    // ```
    fun <T> run(block: () -> T): T {
        // A nested call keeps the enclosing pass and its cached sizes.
        if (depth > 0) {
            return block()
        }
        // Advance to a pass number no live cache still holds.
        nextId += 1
        if (nextId == 0) {
            nextId = 1
        }
        currentId = nextId
        depth = 1
        try {
            return block()
        } finally {
            depth = 0
            currentId = 0
        }
    }
}

// What: `class LayoutInfoCache` remembers one element's horizontal and vertical layout info for one pass.
// Why: a layout asks a child for the same budget again and again, and each answer walked the whole nested tree.
//
// In TS you'd write (pseudocode):
// ```ts
// class LayoutInfoCache {
//   private layoutH?: LayoutInfo; private layoutHKey = { pass: 0, bits: 0 };
//   private layoutV?: LayoutInfo; private layoutVKey = { pass: 0, bits: 0 };
//   private fixedH?: LayoutInfo; private fixedHKey = { pass: 0, bits: 0 };
//   private fixedV?: LayoutInfo; private fixedVKey = { pass: 0, bits: 0 };
//   layoutHorizontal(pass, ownHeight, compute) { ... }
//   layoutVertical(pass, assignedWidth, compute) { ... }
//   fixedHorizontal(pass, ownHeight, compute) { ... }
//   fixedVertical(pass, assignedWidth, compute) { ... }
// }
// ```
internal class LayoutInfoCache {
    // The horizontal content budget last computed, its pass number and its own-height bits.
    private var horizontalLayout: LayoutInfo? = null
    private var horizontalLayoutPass: Int = 0
    private var horizontalLayoutParameter: Int = 0
    // The vertical content budget last computed, its pass number and its assigned-width bits.
    private var verticalLayout: LayoutInfo? = null
    private var verticalLayoutPass: Int = 0
    private var verticalLayoutParameter: Int = 0
    // The horizontal budget with the element's own fixed size last computed, its pass and height bits.
    private var horizontalFixed: LayoutInfo? = null
    private var horizontalFixedPass: Int = 0
    private var horizontalFixedParameter: Int = 0
    // The vertical budget with the element's own fixed size last computed, its pass and width bits.
    private var verticalFixed: LayoutInfo? = null
    private var verticalFixedPass: Int = 0
    private var verticalFixedParameter: Int = 0

    // What: `fun layoutHorizontal(pass, ownHeight, compute)` caches `layoutInfoH` for one pass and height.
    // Why: a parent asks a child's content budget before assigning its width and again when solving its row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // layoutHorizontal(pass, ownHeight, compute) { ... }
    // ```
    fun layoutHorizontal(
        pass: Int,
        ownHeight: Float,
        compute: () -> LayoutInfo,
    ): LayoutInfo {
        // Outside a pass there is no shared lifetime to reuse.
        if (pass == 0) {
            return compute()
        }
        // The own height as raw bits lets NaN compare equal to itself.
        val parameter = java.lang.Float.floatToRawIntBits(ownHeight)
        // Return the cached answer when it belongs to this pass and height.
        val cached = horizontalLayout
        if (cached != null && horizontalLayoutPass == pass && horizontalLayoutParameter == parameter) {
            return cached
        }
        // Compute the answer once and remember it for the rest of this pass.
        val computed = compute()
        horizontalLayout = computed
        horizontalLayoutPass = pass
        horizontalLayoutParameter = parameter
        return computed
    }

    // What: `fun layoutVertical(pass, assignedWidth, compute)` caches `layoutInfoV` for one pass and width.
    // Why: a column asks a child's height for the same width from several levels and solve steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // layoutVertical(pass, assignedWidth, compute) { ... }
    // ```
    fun layoutVertical(
        pass: Int,
        assignedWidth: Float,
        compute: () -> LayoutInfo,
    ): LayoutInfo {
        // Outside a pass there is no shared lifetime to reuse.
        if (pass == 0) {
            return compute()
        }
        // The assigned width as raw bits lets NaN compare equal to itself.
        val parameter = java.lang.Float.floatToRawIntBits(assignedWidth)
        // Return the cached answer when it belongs to this pass and width.
        val cached = verticalLayout
        if (cached != null && verticalLayoutPass == pass && verticalLayoutParameter == parameter) {
            return cached
        }
        // Compute the answer once and remember it for the rest of this pass.
        val computed = compute()
        verticalLayout = computed
        verticalLayoutPass = pass
        verticalLayoutParameter = parameter
        return computed
    }

    // What: `fun fixedHorizontal(pass, ownHeight, compute)` caches `infoH` with the element's own fixed size.
    // Why: a parent cell reads the same child's horizontal budget repeatedly, including the child's width binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixedHorizontal(pass, ownHeight, compute) { ... }
    // ```
    fun fixedHorizontal(
        pass: Int,
        ownHeight: Float,
        compute: () -> LayoutInfo,
    ): LayoutInfo {
        // Outside a pass there is no shared lifetime to reuse.
        if (pass == 0) {
            return compute()
        }
        // The own height as raw bits lets NaN compare equal to itself.
        val parameter = java.lang.Float.floatToRawIntBits(ownHeight)
        // Return the cached answer when it belongs to this pass and height.
        val cached = horizontalFixed
        if (cached != null && horizontalFixedPass == pass && horizontalFixedParameter == parameter) {
            return cached
        }
        // Compute the answer once and remember it for the rest of this pass.
        val computed = compute()
        horizontalFixed = computed
        horizontalFixedPass = pass
        horizontalFixedParameter = parameter
        return computed
    }

    // What: `fun fixedVertical(pass, assignedWidth, compute)` caches `infoV` with the element's own fixed size.
    // Why: a parent column reads the same child's vertical budget repeatedly, including the child's height binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixedVertical(pass, assignedWidth, compute) { ... }
    // ```
    fun fixedVertical(
        pass: Int,
        assignedWidth: Float,
        compute: () -> LayoutInfo,
    ): LayoutInfo {
        // Outside a pass there is no shared lifetime to reuse.
        if (pass == 0) {
            return compute()
        }
        // The assigned width as raw bits lets NaN compare equal to itself.
        val parameter = java.lang.Float.floatToRawIntBits(assignedWidth)
        // Return the cached answer when it belongs to this pass and width.
        val cached = verticalFixed
        if (cached != null && verticalFixedPass == pass && verticalFixedParameter == parameter) {
            return cached
        }
        // Compute the answer once and remember it for the rest of this pass.
        val computed = compute()
        verticalFixed = computed
        verticalFixedPass = pass
        verticalFixedParameter = parameter
        return computed
    }
}
