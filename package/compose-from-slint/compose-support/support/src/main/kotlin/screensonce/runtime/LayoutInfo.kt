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
