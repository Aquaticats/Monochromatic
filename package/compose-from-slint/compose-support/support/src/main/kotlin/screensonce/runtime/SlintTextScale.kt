// What: a host's generated-text scale: what Android's own text curve makes of each base size, and the generated
// area's density without a second font scale.
// Why: generated screens read font sizes, line heights, row heights and insets from one Sp table, so the table must
// carry the outer scale and the inner density must leave Compose's sp at one.
package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the host area composable.
// Why: the area provides a composition local and runs its side effect after composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.CompositionLocalProvider` supplies the inner density to the generated screen.
// Why: every generated text and layout below the area reads the inner density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.runtime.SideEffect` writes the Sp table after a successful composition.
// Why: Compose state must not be written while composing the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// ```
import androidx.compose.runtime.SideEffect

// What: `import androidx.compose.ui.platform.LocalDensity` reads the device density and font scale.
// Why: the outer density turns each base sp size into the length Android's own curve makes of it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What: `import androidx.compose.ui.unit.Density` builds the inner density with the same pixel density and font scale one.
// Why: the generated screen's sp values are already scaled lengths and must not be scaled a second time.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density

// What: `import androidx.compose.ui.unit.sp` builds one base size in scaled pixels.
// Why: `sp.toDp()` with the outer density applies Android's own text curve to each base size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.sp

// What: `fun slintSpAt(density, from)` returns what Android's own text curve makes of every base size in `from`.
// Why: the generated Sp table's `to` side must hold outer-scale lengths so line heights, rows and insets grow with the
// letters; Android grows small text more than large text.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSpAt(density: Density, from: number[]): number[] {
//   return from.map((base) => withDensity(density, () => sp(base).toDp().value));
// }
// ```
fun slintSpAt(
    // The device density and system font scale outside the generated area.
    density: Density,
    // The base sizes of the generated Sp table.
    from: List<Float>,
): List<Float> = from.map { base ->
    // What: `with(density) { base.sp.toDp().value }` converts one base size through the density's own curve.
    // Why: the outer density uses Android's text curve, not a linear font scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withDensity(density, () => sp(base).toDp().value);
    // ```
    with(density) { base.sp.toDp().value }
}

// What: `@Composable fun SlintTextScaleArea(density, table, applyTable, content)` sets the generated Sp table from
// the host and draws `content` under a density whose font scale is one.
// Why: one place supplies both halves of the text-scale contract to the app and the bench, so nothing is enlarged twice.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintTextScaleArea({ density, table, applyTable, children }) {
//   useEffect(() => applyTable(table), [table]);
//   return <LocalDensity.Provider value={{ density: density.density, fontScale: 1 }}>{children}</LocalDensity.Provider>;
// }
// ```
@Composable
fun SlintTextScaleArea(
    // The device density and system font scale outside the generated area.
    density: Density,
    // The lengths the generated Sp table's `to` side holds at this scale.
    table: List<Float>,
    // Writes the table into the generated Sp global after composition.
    applyTable: (List<Float>) -> Unit,
    // The generated screen drawn at outer-scale lengths and font scale one.
    content: @Composable () -> Unit,
) {
    // What: `SideEffect { applyTable(table) }` writes the table after every successful composition.
    // Why: a system text-size change recomposes this area and the generated screen follows at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => applyTable(table), [table]);
    // ```
    SideEffect { applyTable(table) }
    // What: `Density(density.density, 1f)` keeps the pixel density and removes the system font scale.
    // Why: the generated sp values already hold the scaled length, so Compose must not scale them again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = { density: density.density, fontScale: 1 };
    // ```
    val inner: Density = Density(density.density, 1f)
    // Draw the generated screen under the inner density.
    CompositionLocalProvider(LocalDensity provides inner) {
        content()
    }
}
