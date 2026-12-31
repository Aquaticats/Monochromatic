// What: the flexbox enums for direction, wrapping and cross-axis line alignment.
// Why: generated screens name Slint's flex-direction, flex-wrap and cross-axis-line-alignment properties with
// these types, and the solver switches on them.
package screensonce.runtime

// What: `enum class FlexDirection` is Slint's flex-direction: row, row-reverse, column or column-reverse.
// Why: the two axes and the two main-axis flow directions choose which layout dimension is main and which edge is start.
//
// In TS you'd write (pseudocode):
// ```ts
// enum FlexDirection { Row, RowReverse, Column, ColumnReverse }
// ```
enum class FlexDirection {
    // Items flow left to right.
    Row,
    // Items flow right to left.
    RowReverse,
    // Items flow top to bottom.
    Column,
    // Items flow bottom to top.
    ColumnReverse,
}

// What: `enum class FlexWrap` is Slint's flex-wrap: no-wrap, wrap or wrap-reverse.
// Why: wrapping breaks a line when the next item would exceed the content main size, and wrap-reverse flips line order.
//
// In TS you'd write (pseudocode):
// ```ts
// enum FlexWrap { NoWrap, Wrap, WrapReverse }
// ```
enum class FlexWrap {
    // All items share one line and shrink when needed.
    NoWrap,
    // Items wrap onto new lines toward the cross end.
    Wrap,
    // Items wrap onto new lines toward the cross start.
    WrapReverse,
}

// What: `enum class FlexLineAlignment` is Slint's cross-axis-line-alignment: how wrapped lines fill the cross axis.
// Why: stretch grows every line, while the other values place lines like justify-content places items.
//
// In TS you'd write (pseudocode):
// ```ts
// enum FlexLineAlignment { Start, Center, End, SpaceBetween, SpaceAround, SpaceEvenly, Stretch }
// ```
enum class FlexLineAlignment {
    // Lines start at the cross start edge.
    Start,
    // Lines are centered in the spare cross room.
    Center,
    // Lines end at the cross end edge.
    End,
    // Spare cross room is divided between the lines.
    SpaceBetween,
    // Spare cross room is divided with half a share at each cross end.
    SpaceAround,
    // Spare cross room is divided evenly before, between and after lines.
    SpaceEvenly,
    // Lines grow equally into spare cross room.
    Stretch,
}

// What: `FlexDirection.isHorizontal` is true for the two row directions.
// Why: the solver branches on which dimension is the main axis.
//
// In TS you'd write (pseudocode):
// ```ts
// const isHorizontal = direction === FlexDirection.Row || direction === FlexDirection.RowReverse;
// ```
internal val FlexDirection.isHorizontal: Boolean
    get() = this == FlexDirection.Row || this == FlexDirection.RowReverse

// What: `FlexDirection.isMainReverse` is true for row-reverse and column-reverse.
// Why: a reversed main axis places the first item from the opposite edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const isMainReverse = direction === FlexDirection.RowReverse || direction === FlexDirection.ColumnReverse;
// ```
internal val FlexDirection.isMainReverse: Boolean
    get() = this == FlexDirection.RowReverse || this == FlexDirection.ColumnReverse
