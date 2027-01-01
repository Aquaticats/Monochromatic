// What: carries the host's compose-state accent answer to generated bindings and changed handlers.
// Why: `SlintInternal.accent-color` is read in plain lambdas as well as composition, so a local read is not enough.
package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the root bridge composable.
// Why: the bridge reads the host answer from the composition local at the screen root.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.CompositionLocalProvider` blocks nested bridges.
// Why: only the outermost generated component reads the host accent state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.runtime.compositionLocalOf` builds the marker local.
// Why: an inner component knows an outer bridge already mirrors the host accent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from '@compose/runtime';
// ```
import androidx.compose.runtime.compositionLocalOf

// What: `import androidx.compose.runtime.getValue` brings the read delegate for Compose state.
// Why: reading `SlintHostAnswers.accentColor` must subscribe plain lambdas to the mirrored accent.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.mutableStateOf` creates the mirrored accent state cell.
// Why: a changed host accent must invalidate the draw and binding readers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue` brings the write delegate for Compose state.
// Why: mirroring a changed host answer assigns the state cell.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.Color` is the accent colour type.
// Why: the host answer and the support mirror share Slint's colour type.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `object SlintHostAnswers` is the Compose state mirror of the host accent answer.
// Why: generated bindings and changed handlers outside composition read `SlintHostAnswers.accentColor`.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintHostAnswers = { accentColor: Color.Transparent };
// ```
object SlintHostAnswers {
    // What: `var accentColor: Color by mutableStateOf(Color.Transparent)` is the mirrored accent.
    // Why: transparent is Slint's answer without an accent, and a change redraws every reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // accentColor: Color = Color.Transparent;
    // ```
    var accentColor: Color by mutableStateOf(Color.Transparent)
}

// What: `val LocalSlintHostAnswersHost` marks a subtree already bridged by an outer component.
// Why: a nested component must not subscribe to the host accent answer a second time.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintHostAnswersHost = createContext(false);
// ```
private val LocalSlintHostAnswersHost = compositionLocalOf<Boolean> { false }

// What: `@Composable fun SlintHostAnswersHost(content)` mirrors the root host accent answer for generated reads.
// Why: `HostAnswers.accentColor` lives in the composition local while generated properties read plain Kotlin values.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintHostAnswersHost(content) { const host = useContext(SlintContext); state.accentColor = host.accentColor; return content(); }
// ```
@Composable
fun SlintHostAnswersHost(content: @Composable () -> Unit) {
    // A nested component uses the bridge its outer screen already installed.
    if (LocalSlintHostAnswersHost.current) {
        content()
        return
    }
    // Read the host answer at the root so a changed system accent invalidates this screen.
    val host = LocalSlintContext.current.host
    SlintHostAnswers.accentColor = host.accentColor
    // Count the local this bridge provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(1)
    CompositionLocalProvider(LocalSlintHostAnswersHost provides true) {
        content()
    }
}
