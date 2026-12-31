package screensonce.runtime

// What: `import androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state.
// Why: `Prop` holds its stored value in Compose state, so the keyword `by` needs this extension.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.mutableStateOf` creates a Compose state cell whose reads are
// tracked by Compose, so a change redraws only what reads it.
// Why: a `.slint` property that changes must make only the elements that read it draw again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.ImageBitmap` is a decoded picture Compose can draw.
// Why: the host's picture loader answers one, or null when it has none.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ImageBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.ImageBitmap` brings the `by` delegate operator for writing Compose
// state.
// Why: `Prop.value = x` must write through Compose state so readers are notified.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.ImageBitmap` is a decoded picture Compose can draw.
// Why: the host's picture loader answers one, or null when it has none.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ImageBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.ImageBitmap

// What: `interface HostAnswers` holds what the device running the screen offers, filled in by each app.
// Why: the plan says a shared screen asks what the device offers and never which system it runs on; an
// answer of "not here" is the default here, leaving the rest of the screen whole.
//
// In TS you'd write (pseudocode):
// ```ts
// interface HostAnswers {
//   readonly textScale?: number; readonly rightToLeft?: boolean; readonly reducedMotion?: boolean;
// }
// ```
interface HostAnswers {
    // What: `val textScale: Float` is the system's text-size multiplier, 1 for the default size.
    // Why: texts follow the system size (D205), so the support text multiplies font sizes by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly textScale?: number;
    // ```
    val textScale: Float get() = 1f

    // What: `val rightToLeft: Boolean` is true when the device reads right to left.
    // Why: the plan mirrors the layout for right-to-left languages from the device answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly rightToLeft?: boolean;
    // ```
    val rightToLeft: Boolean get() = false

    // What: `val reducedMotion: Boolean` is true when the system asks for less motion.
    // Why: `SlintInternal.reduced-motion` reads it; an animation can then show its end state at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly reducedMotion?: boolean;
    // ```
    val reducedMotion: Boolean get() = false

    // What: `val image: (String) -> ImageBitmap?` loads a picture file by name, or answers null.
    // Why: the host app knows where its pictures live; a screen with no loader still draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly image?: (name: string) => ImageBitmap | undefined;
    // ```
    val image: (String) -> ImageBitmap? get() = { null }
}

// What: `class SlintContext` is the one value every generated composable receives: the platform answers.
// Why: a generated screen takes the device's answers from one place, so a desktop app or a test can pass
// made-up answers.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintContext { constructor(public host: HostAnswers = {}) {} }
// ```
class SlintContext(
    // What: `val host: HostAnswers = object : HostAnswers {}` is the device's answers, defaulting to the
    // all-"not here" object.
    // Why: a screen with no host given still draws, with the plain defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly host: HostAnswers = {};
    // ```
    val host: HostAnswers = object : HostAnswers {},
) {
    // What: `val reducedMotion: Boolean get() = host.reducedMotion` forwards the device's answer.
    // Why: generated code calls `ctx.reducedMotion` for `SlintInternal.reduced-motion`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get reducedMotion() { return this.host.reducedMotion; }
    // ```
    val reducedMotion: Boolean get() = host.reducedMotion

    // What: `val scaleFactor: Float get() = host.textScale` forwards the device's text size multiplier.
    // Why: `GetWindowScaleFactor()` reads it in generated expressions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get scaleFactor() { return this.host.textScale; }
    // ```
    val scaleFactor: Float get() = host.textScale

    // What: `val defaultFontSize: Float get() = 14f` is the default text size in logical pixels.
    // Why: `GetWindowDefaultFontSize()` reads it; Slint's default font size is 14 logical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly defaultFontSize = 14;
    // ```
    val defaultFontSize: Float get() = 14f
}

// What: `class Prop<T>(initial: T)` is one Slint property: either a stored value or a binding recomputed
// from what it reads.
// Why: a `.slint` property becomes Compose snapshot state, so a change makes only the drawing, text or
// layout that reads it run again.
//
// In TS you'd write (pseudocode):
// ```ts
// class Prop<T> {
//   private stored: T; private binding?: () => T;
//   constructor(initial: T) { this.stored = initial; }
//   get value(): T { return this.binding ? this.binding() : this.stored; }
//   set value(v: T) { this.binding = undefined; this.stored = v; }
//   init(v: T) { this.binding = undefined; this.stored = v; }
//   bind(compute: () => T) { this.binding = compute; }
//   set(v: T) { this.binding = undefined; this.stored = v; }
// }
// ```
class Prop<T>(
    // What: `initial: T` is the value the property has before any binding or write.
    // Why: Slint properties always have a default, so a reader never sees an unset property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // initial: T
    // ```
    initial: T,
) {
    // What: `private var stored: T by mutableStateOf(initial)` is the value held in Compose state.
    // Why: Compose tracks reads of state inside `drawBehind`, `layout` and composable bodies, so only
    // those run again when the value changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private stored = mutableStateOf(initial);
    // ```
    private var stored: T by mutableStateOf(initial)

    // What: `private var binding: (() -> T)? = null` holds the recomputing binding when the file bound
    // this property to an expression, or `null` when the value is stored.
    // Why: a binding must re-run whenever a property it reads changes, which Compose does when the read
    // happens inside the getter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private binding?: () => T;
    // ```
    private var binding: (() -> T)? = null

    // What: `var value: T` reads the binding or the stored value, and writing it clears the binding.
    // Why: generated code reads `prop.value`; writing a property in a callback stores the new value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get value(): T { return this.binding ? this.binding() : this.stored; }
    // set value(newValue: T) { this.binding = undefined; this.stored = newValue; }
    // ```
    var value: T
        // `get()` runs on every read, inside whatever Compose phase is reading.
        get() = binding?.invoke() ?: stored
        // `set(newValue)` stores the value and ends any binding, as writing a bound Slint property does.
        set(newValue) {
            // `binding = null` removes the recomputing expression.
            binding = null
            // `stored = newValue` writes the value into Compose state.
            stored = newValue
        }

    // What: `fun init(initial: T)` installs a constant value written in the `.slint` file.
    // Why: a constant binding in the file is evaluated once, not recomputed on every read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // init(initial: T) { this.binding = undefined; this.stored = initial; }
    // ```
    fun init(initial: T) {
        // A constant replaces any binding.
        binding = null
        // The constant becomes the stored value.
        stored = initial
    }

    // What: `fun bind(compute: () -> T)` installs an expression the property recomputes when read.
    // Why: a `.slint` binding such as `width: root.w * 2` must follow `root.w`; Compose tracks the
    // reads that happen inside `compute`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bind(compute: () => T) { this.binding = compute; }
    // ```
    fun bind(compute: () -> T) {
        // The closure becomes the source of this property's value.
        binding = compute
    }

    // What: `fun set(newValue: T)` writes a property from a callback or a state change.
    // Why: Slint's `something = value` assignment becomes `.set(...)` in generated code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // set(newValue: T) { this.binding = undefined; this.stored = newValue; }
    // ```
    fun set(newValue: T) {
        // Writing ends a binding, as Slint does.
        binding = null
        // The new value goes into Compose state.
        stored = newValue
    }
}

// What: `class Cb<F>(var f: F? = null)` holds one Slint callback's handler.
// Why: a callback may be unset; generated code calls `cb.f?.invoke(...)` and the host app fills `f` in.
//
// In TS you'd write (pseudocode):
// ```ts
// class Cb<F extends Function> { f?: F; constructor(f?: F) { this.f = f; } }
// ```
class Cb<F>(
    // What: `var f: F? = null` is the installed handler, or `null` when nothing listens.
    // Why: a callback with no handler does nothing, as in Slint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // f?: F = undefined;
    // ```
    var f: F? = null,
)
