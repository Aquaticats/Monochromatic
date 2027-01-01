// What: a host's generated-text scale: what Android's own text curve makes of each base size, and the generated
// area's density without a second font scale.
// Why: generated screens read font sizes, line heights, row heights and insets from one Sp table, so the table must
// carry the outer scale and the inner density must leave Compose's sp at one.
package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the host area composable.
// Why: the area provides a composition local and hands the host's sizes on before the screen reads them.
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

// What: `import androidx.compose.runtime.remember` keeps a value between compositions until a named input changes.
// Why: the table is handed on once for each change and not with every composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo } from 'react';
// ```
import androidx.compose.runtime.remember

// What: `import androidx.compose.runtime.snapshots.Snapshot` is Compose's record of which state was read and written.
// Why: handing the table on must not count as reading it here.
//
// In TS you'd write (pseudocode):
// ```ts
// // Nothing like it: React does not record reads.
// ```
import androidx.compose.runtime.snapshots.Snapshot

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
//   useMemo(() => applyTable(table), [table]);
//   return <LocalDensity.Provider value={{ density: density.density, fontScale: 1 }}>{children}</LocalDensity.Provider>;
// }
// ```
@Composable
fun SlintTextScaleArea(
    // The device density and system font scale outside the generated area.
    density: Density,
    // The lengths the generated Sp table's `to` side holds at this scale.
    table: List<Float>,
    // Writes the table into the generated Sp global before the screen reads it.
    applyTable: (List<Float>) -> Unit,
    // The generated screen drawn at outer-scale lengths and font scale one.
    content: @Composable () -> Unit,
) {
    // What: `remember(table, density.density) { ... }` runs its block in the first composition and again when the sizes or
    // the pixel density changed. The block hands the table on and answers `Density(density.density, 1f)`, which keeps the
    // pixel density and removes the system font scale.
    // Why: the table is there before `content()` reads it, so the first layout already has the right sizes. Written after
    // the composition, every screen was laid out twice, and a row could keep the height of the first pass. The generated
    // sp values already hold the scaled length, so Compose must not scale them again.
    // Gotcha: writing a generated property also counts up its version, which reads the version first. Read and written in
    // the same composition it would ask for the next one without end; `Snapshot.withoutReadObservation` keeps that read
    // out of Compose's record, and `remember` keeps the write to real changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = useMemo(() => {
    //   applyTable(table);
    //   return { density: density.density, fontScale: 1 };
    // }, [table, density.density]);
    // ```
    val inner: Density = remember(table, density.density) {
        Snapshot.withoutReadObservation { applyTable(table) }
        Density(density.density, 1f)
    }
    // Draw the generated screen under the inner density.
    CompositionLocalProvider(LocalDensity provides inner) {
        content()
    }
}
