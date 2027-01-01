// What: layout info for a plain rectangle: its builtin default is preferred zero and stretch one, merged with the
// width, height, min, max, preferred and percent constraints written on it.
// Why: a rectangle cell in a box reports its budget through the same pure pair of functions as text and boxes.
package screensonce.runtime

// What: `fun rectangleInfoH` merges a rectangle's horizontal constraints over its builtin zero-preferred info.
// Why: a row asks this to solve a rectangle cell's width before measuring the rectangle once.
//
// In TS you'd write (pseudocode):
// ```ts
// function rectangleInfoH(width?, minWidth?, maxWidth?, preferredWidth?, horizontalStretch?, widthPercent?): LayoutInfo
// ```
fun rectangleInfoH(
    // A fixed width from the source, or NaN when absent.
    width: Float = Float.NaN,
    // An explicit minimum width, or NaN when absent.
    minWidth: Float = Float.NaN,
    // An explicit maximum width, or NaN when absent.
    maxWidth: Float = Float.NaN,
    // An explicit preferred width, or NaN when absent.
    preferredWidth: Float = Float.NaN,
    // A horizontal stretch weight, or NaN to keep the builtin one.
    horizontalStretch: Float = Float.NaN,
    // A percent width, or NaN when absent.
    widthPercent: Float = Float.NaN,
): LayoutInfo {
    // What: `info` starts from the builtin's constant empty layout info.
    // Why: Slint 1.19.1's Rectangle has constant layout info preferred 0 and stretch 1, before source constraints merge on top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let info = new LayoutInfo();
    // ```
    var min = 0f
    var preferred = 0f
    var max = Float.POSITIVE_INFINITY
    var minPercent = 0f
    var maxPercent = 100f
    var stretch = 1f
    if (!width.isNaN()) {
        // A fixed width sets all three absolute bounds to that length.
        min = width
        preferred = width
        max = width
    }
    if (!minWidth.isNaN()) min = minWidth
    if (!maxWidth.isNaN()) max = maxWidth
    if (!preferredWidth.isNaN()) preferred = preferredWidth
    if (!widthPercent.isNaN()) {
        // A percent width adds percent bounds and leaves preferred untouched.
        minPercent = widthPercent
        maxPercent = widthPercent
    }
    if (!horizontalStretch.isNaN()) stretch = horizontalStretch
    return LayoutInfo(
        min = min,
        preferred = preferred,
        max = max,
        minPercent = minPercent,
        maxPercent = maxPercent,
        stretch = stretch,
    )
}

// What: `fun rectangleInfoV` merges a rectangle's vertical constraints over its builtin zero-preferred info.
// Why: a column asks this to solve a rectangle cell's height before measuring the rectangle once.
//
// In TS you'd write (pseudocode):
// ```ts
// function rectangleInfoV(height?, minHeight?, maxHeight?, preferredHeight?, verticalStretch?, heightPercent?): LayoutInfo
// ```
fun rectangleInfoV(
    // A fixed height from the source, or NaN when absent.
    height: Float = Float.NaN,
    // An explicit minimum height, or NaN when absent.
    minHeight: Float = Float.NaN,
    // An explicit maximum height, or NaN when absent.
    maxHeight: Float = Float.NaN,
    // An explicit preferred height, or NaN when absent.
    preferredHeight: Float = Float.NaN,
    // A vertical stretch weight, or NaN to keep the builtin one.
    verticalStretch: Float = Float.NaN,
    // A percent height, or NaN when absent.
    heightPercent: Float = Float.NaN,
): LayoutInfo {
    var min = 0f
    var preferred = 0f
    var max = Float.POSITIVE_INFINITY
    var minPercent = 0f
    var maxPercent = 100f
    var stretch = 1f
    if (!height.isNaN()) {
        min = height
        preferred = height
        max = height
    }
    if (!minHeight.isNaN()) min = minHeight
    if (!maxHeight.isNaN()) max = maxHeight
    if (!preferredHeight.isNaN()) preferred = preferredHeight
    if (!heightPercent.isNaN()) {
        minPercent = heightPercent
        maxPercent = heightPercent
    }
    if (!verticalStretch.isNaN()) stretch = verticalStretch
    return LayoutInfo(
        min = min,
        preferred = preferred,
        max = max,
        minPercent = minPercent,
        maxPercent = maxPercent,
        stretch = stretch,
    )
}

// What: `class SlintRectangle` is one rectangle's pure layout-info source built from its written constraints.
// Why: generated rectangle states and test screens pass it to a Cell or a nested box without drawing anything.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintRectangle {
//   constructor(width?, height?, minWidth?, ...) {}
//   infoH(ownHeight?) { return rectangleInfoH(...); }
//   infoV(assignedWidth) { return rectangleInfoV(...); }
// }
// ```
class SlintRectangle(
    // Fixed width, or NaN.
    private val width: Float = Float.NaN,
    // Fixed height, or NaN.
    private val height: Float = Float.NaN,
    // Minimum width, or NaN.
    private val minWidth: Float = Float.NaN,
    // Maximum width, or NaN.
    private val maxWidth: Float = Float.NaN,
    // Preferred width, or NaN.
    private val preferredWidth: Float = Float.NaN,
    // Minimum height, or NaN.
    private val minHeight: Float = Float.NaN,
    // Maximum height, or NaN.
    private val maxHeight: Float = Float.NaN,
    // Preferred height, or NaN.
    private val preferredHeight: Float = Float.NaN,
    // Horizontal stretch weight, or NaN.
    private val horizontalStretch: Float = Float.NaN,
    // Vertical stretch weight, or NaN.
    private val verticalStretch: Float = Float.NaN,
    // Percent width, or NaN.
    private val widthPercent: Float = Float.NaN,
    // Percent height, or NaN.
    private val heightPercent: Float = Float.NaN,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` answers the rectangle's horizontal budget.
    // Why: a rectangle's width does not depend on height, so `ownHeight` is ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?: number): LayoutInfo { return rectangleInfoH(width, minWidth, ...); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo =
        rectangleInfoH(width, minWidth, maxWidth, preferredWidth, horizontalStretch, widthPercent)

    // What: `override fun infoV(assignedWidth)` answers the rectangle's vertical budget.
    // Why: a rectangle's height does not depend on the assigned width either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return rectangleInfoV(height, minHeight, ...); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo =
        rectangleInfoV(height, minHeight, maxHeight, preferredHeight, verticalStretch, heightPercent)
}
