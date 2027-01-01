package dev.monochromatic.composeslints.screens.support

// What: `import androidx.compose.foundation.layout.Box` is Compose's plain layout container.
// Why: a layout cell holds one child in a box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box

// What: `import androidx.compose.foundation.layout.Column` stacks children vertically.
// Why: the smallest stand-in for SlintVerticalLayout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Column } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Column

// What: `import androidx.compose.foundation.layout.Row` places children side by side.
// Why: the smallest stand-in for SlintHorizontalLayout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Row } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Row

// What: `import androidx.compose.foundation.layout.size` fixes a cell's size.
// Why: a hidden cell keeps its box for the test stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { size } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.size
// What: `LazyColumn`, `items`, `rememberLazyListState` and `LazyListState` are the list stand-in for a generated ListView.
// Why: the generated list calls SlintListView, whose real keyed list lives in compose-support.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, items } from '@compose/foundation/lazy';
// ```
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
// What: `remember` keeps the stand-in list state across recompositions.
// Why: a generated rememberSlintListViewState call must return one stable state per composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember

// What: `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why: the layout stand-in composables are called from generated Kotlin.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.ui.Modifier` configures a composable.
// Why: the hidden cell gets a zero-size modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.unit.dp` converts logical pixels to Compose density pixels.
// Why: the hidden cell uses a zero dp size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `class HorizontalLayoutState` is the smallest stand-in for the layout support's row state.
// Why: generated OpenPill binds padding, spacing, alignment and width on its pill-row state.
//
// In TS you'd write (pseudocode):
// ```ts
// class HorizontalLayoutState extends SlintRootState { paddingLeft = new Prop(0); ... }
// ```
open class HorizontalLayoutState : SlintRootState() {
    // Padding before the first cell.
    val paddingLeft = Prop(0f)
    // Padding after the last cell.
    val paddingRight = Prop(0f)
    // Gap between cells.
    val spacing = Prop(0f)
    // Cross-axis alignment.
    val crossAxisAlignment = Prop(CrossAxisAlignment.Auto)

    // What: `override fun infoV(assignedWidth)` reports the row's own height.
    // Why: generated pill height asks pill-row for its preferred height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(assignedWidth: number): Info { return { min: 0, preferred: 40 }; }
    // ```
    override fun infoV(assignedWidth: Float): Info {
        // The pill's row is at least its 40 px pill height in this stand-in.
        return Info(min = 40f, preferred = 40f)
    }
}

// What: `class VerticalLayoutState` is the smallest stand-in for the layout support's column state.
// Why: generated Kotlin may name a VerticalLayoutState even when no example uses one.
//
// In TS you'd write (pseudocode):
// ```ts
// class VerticalLayoutState extends SlintRootState { paddingTop = new Prop(0); ... }
// ```
open class VerticalLayoutState : SlintRootState() {
    // Padding before the first cell.
    val paddingTop = Prop(0f)
    // Padding after the last cell.
    val paddingBottom = Prop(0f)
    // Gap between cells.
    val spacing = Prop(0f)
    // Cross-axis alignment.
    val crossAxisAlignment = Prop(CrossAxisAlignment.Auto)
}

// What: `@Composable fun SlintHorizontalLayout(state, content)` places cells in a row.
// Why: this stand-in lets generated OpenPill compile and draw in the test without the real layout solver.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintHorizontalLayout(state, content) { Row { content() } }
// ```
@Composable
fun SlintHorizontalLayout(
    state: HorizontalLayoutState,
    content: @Composable () -> Unit,
) {
    // A plain Compose row holds the cells.
    Row {
        content()
    }
}

// What: `@Composable fun SlintVerticalLayout(state, content)` places cells in a column.
// Why: this stand-in lets generated Kotlin compile for vertical layouts too.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintVerticalLayout(state, content) { Column { content() } }
// ```
@Composable
fun SlintVerticalLayout(
    state: VerticalLayoutState,
    content: @Composable () -> Unit,
) {
    // A plain Compose column holds the cells.
    Column {
        content()
    }
}

// What: `@Composable fun Cell(visible, content)` is one layout cell.
// Why: generated Kotlin wraps each layout child in Cell and passes its visibility.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Cell(visible = true, content) { if (visible) Box { content() } else Box(Modifier.size(0.dp)) }
// ```
@Composable
fun Cell(
    visible: Boolean = true,
    content: @Composable () -> Unit,
) {
    // A visible cell draws its child; a hidden cell keeps a zero-size box.
    if (visible) {
        Box {
            content()
        }
    } else {
        Box(modifier = Modifier.size(0.dp))
    }
}

// What: `enum class ScrollBarPolicy` is the stand-in of Slint's scroll bar policy.
// Why: generated ListView bindings name ScrollBarPolicy.always-off and its siblings.
//
// In TS you'd write (pseudocode):
// ```ts
// enum ScrollBarPolicy { AsNeeded, AlwaysOff, AlwaysOn }
// ```
enum class ScrollBarPolicy {
    // Show the bar when the content scrolls.
    AsNeeded,
    // Never show the bar.
    AlwaysOff,
    // Always show the bar.
    AlwaysOn,
}

// What: `enum class SlintScrollBehavior` is the stand-in of the scroll behavior argument.
// Why: generated ensure-row-visible calls name SlintScrollBehavior.Instant and its siblings.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintScrollBehavior { Instant, Animated, Smooth }
// ```
enum class SlintScrollBehavior {
    // Jump at once.
    Instant,
    // Animate to the row.
    Animated,
    // Animate to the row.
    Smooth,
}

// What: `class SlintListViewState` is the stand-in of the list support's live scroll state.
// Why: ListViewElementState reads and writes it without needing the real LazyColumn geometry in this compile test.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintListViewState { contentY = 0; rowCount = 0; ensureRowVisible(row) { this.ensuredRow = row; } }
// ```
class SlintListViewState {
    // The remembered Compose lazy list state.
    val listState: LazyListState = LazyListState()
    // How many rows the list has.
    var rowCount: Int = 0
    // The row height the stand-in assumes for its content-y arithmetic.
    var rowHeight: Float = 40f
    // The current content offset.
    var contentY: Float = 0f
    // The total content height.
    val contentHeight: Float get() = rowCount * rowHeight
    // The list's viewport width.
    var viewportWidth: Float = 0f
    // The list's content width.
    val contentWidth: Float get() = viewportWidth
    // The list's viewport height.
    var visibleHeight: Float = 0f
    // The list's visible width.
    val visibleWidth: Float get() = viewportWidth
    // The last row ensureRowVisible asked to reveal.
    var ensuredRow: Int = -1
    // The last behavior passed to ensureRowVisible.
    var ensuredBehavior: SlintScrollBehavior? = null

    // What: `scrollToContentY(y, behavior)` records a content offset write.
    // Why: generated callbacks write content-y and the compile test reads the new offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scrollToContentY(y: number, behavior = Instant) { this.contentY = y; }
    // ```
    fun scrollToContentY(
        y: Float,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        contentY = y
    }

    // What: `ensureRowVisible(row, behavior)` records the revealed row.
    // Why: generated ensure-row-visible calls reach the stand-in and the compile test asserts them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureRowVisible(row: number, behavior = Instant) { this.ensuredRow = row; this.ensuredBehavior = behavior; }
    // ```
    fun ensureRowVisible(
        row: Int,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        ensuredRow = row
        ensuredBehavior = behavior
    }
}

// What: `@Composable fun rememberSlintListViewState` returns one remembered stand-in list state.
// Why: generated scope composables call it before attaching the state to a ListView element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintListViewState(initialRowHeight = NaN, initialIndex = 0, initialOffset = 0): SlintListViewState
// ```
@Composable
fun rememberSlintListViewState(
    initialRowHeight: Float = Float.NaN,
    initialFirstVisibleItemIndex: Int = 0,
    initialFirstVisibleItemScrollOffset: Int = 0,
): SlintListViewState {
    // One state per composition of the list.
    val state = remember { SlintListViewState() }
    if (!initialRowHeight.isNaN()) {
        state.rowHeight = initialRowHeight
    }
    return state
}

// What: `@Composable fun SlintListView` draws the stand-in keyed LazyColumn.
// Why: generated screens call SlintListViewElement with the real support API names.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintListView(state, count, modifier, key, contentType, verticalScrollbarPolicy, horizontalScrollbarPolicy, row)
// ```
@Composable
fun SlintListView(
    state: SlintListViewState,
    count: Int,
    modifier: Modifier = Modifier,
    key: ((Int) -> Any)? = null,
    contentType: ((Int) -> Any)? = null,
    verticalScrollbarPolicy: ScrollBarPolicy = ScrollBarPolicy.AsNeeded,
    horizontalScrollbarPolicy: ScrollBarPolicy = ScrollBarPolicy.AsNeeded,
    row: @Composable (Int) -> Unit,
) {
    // Remember how many rows the list was asked to draw.
    state.rowCount = count
    // Draw the keyed lazy list.
    Box(modifier = modifier) {
        LazyColumn(state = state.listState) {
            items(
                count = count,
                key = key ?: { index -> index },
                contentType = contentType ?: { 0 },
            ) { index ->
                row(index)
            }
        }
    }
}
