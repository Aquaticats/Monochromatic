package screensonce.runtime

// What: the smallest item state, property and accessibility types the Flickable numeric tests need.
// Why: this package's main runtime holds layout and scroll support while generated app output supplies the full
// item states; the Flickable numeric tests draw those states directly, so this module needs the same names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin support file used only by the compose-support numeric tests
// ```

// What: `androidx.compose.runtime.getValue` brings the Compose state read delegate.
// Why: `Prop` stores its value in Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
// What: `mutableStateOf` creates Compose state.
// Why: a changed property notifies its readers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `setValue` brings the Compose state write delegate.
// Why: a property setter writes Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation
// ```
import androidx.compose.runtime.setValue
// What: `Modifier`, `semantics`, `contentDescription` and `role` attach screen-reader data.
// Why: the Flickable view applies authored semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, contentDescription, role, semantics } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics

// What: `object SlintChangeQueue` runs queued changed checks immediately in this test-only stand-in.
// Why: the shared Flickable property types name this queue, while generated output supplies the real one.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintChangeQueue = { schedule(change: () => void) { change(); } };
// ```
object SlintChangeQueue {
    // Runs one queued changed check.
    fun schedule(change: () -> Unit) {
        change()
    }
}

// What: `class Prop<T>` is one stored or bound property in Compose state.
// Why: the Flickable element state and tests use the same property API as generated screens.
//
// In TS you'd write (pseudocode):
// ```ts
// class Prop<T> { value: T; bind(f: () => T): void; set(v: T): void; }
// ```
class Prop<T>(
    // The starting value.
    initial: T,
) {
    // The stored value in Compose state.
    private var stored: T by mutableStateOf(initial)
    // The recomputing binding, or null.
    private var binding: (() -> T)? by mutableStateOf(null)

    // The current value.
    var value: T
        get() = binding?.invoke() ?: stored
        set(newValue) {
            binding = null
            stored = newValue
        }

    // Installs a recomputing binding.
    fun bind(compute: () -> T) {
        binding = compute
    }

    // Writes a new stored value.
    fun set(newValue: T) {
        binding = null
        stored = newValue
    }
}

// What: `open class ItemState` holds the item fields Flickable element states extend.
// Why: the Flickable support reads visibility, size, the scroll size and accessibility properties.
//
// In TS you'd write (pseudocode):
// ```ts
// class ItemState { width = new Prop(0); height = new Prop(0); visible = new Prop(true); ... }
// ```
open class ItemState {
    // Left edge in logical pixels.
    val x = Prop(0f)
    // Top edge in logical pixels.
    val y = Prop(0f)
    // Width in logical pixels.
    val width = Prop(0f)
    // Height in logical pixels.
    val height = Prop(0f)
    // Whether the element draws.
    val visible = Prop(true)
    // Opacity from 0 to 1.
    val opacity = Prop(1f)
    // What a screen reader announces the element as.
    val accessibleRole = Prop<AccessibleRole?>(null)
    // The name a screen reader reads.
    val accessibleLabel = Prop<String?>(null)
    // A longer description.
    val accessibleDescription = Prop<String?>(null)
    // The current value read aloud.
    val accessibleValue = Prop<String?>(null)
    // Whether a checkable element is checked.
    val accessibleChecked = Prop<Boolean?>(null)
    // Width Compose assigned in logical pixels.
    var assignedWidth: Float by mutableStateOf(0f)
    // Height Compose assigned in logical pixels.
    var assignedHeight: Float by mutableStateOf(0f)
    // The written element id used as a test tag.
    val slintTestId = Prop("")
}

/** Records the size Compose assigned to the element in logical pixels. */
@Composable
fun Modifier.slintAssignedSize(state: ItemState): Modifier {
    val density = LocalDensity.current
    return this.onSizeChanged { size ->
        state.assignedWidth = size.width / density.density
        state.assignedHeight = size.height / density.density
    }
}

/** Attaches the element id as a test tag when one is written. */
fun Modifier.slintTestTag(state: ItemState): Modifier {
    val id = state.slintTestId.value
    return if (id.isEmpty()) this else this.testTag(id)
}

// What: `fun Modifier.slintSemantics(state)` attaches authored role and label semantics.
// Why: the Flickable view applies the same screen-reader fields generated screens set.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSemantics(state: ItemState): Modifier { return this.semantics { role = ...; contentDescription = ...; } }
// ```
fun Modifier.slintSemantics(state: ItemState): Modifier {
    if (state.accessibleRole.value == AccessibleRole.None) return this
    return this.semantics {
        if (state.accessibleRole.value == AccessibleRole.List) role = Role.Button
        state.accessibleLabel.value?.let { contentDescription = it }
    }
}
