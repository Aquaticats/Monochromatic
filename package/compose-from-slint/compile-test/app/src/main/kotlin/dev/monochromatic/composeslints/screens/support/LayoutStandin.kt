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
