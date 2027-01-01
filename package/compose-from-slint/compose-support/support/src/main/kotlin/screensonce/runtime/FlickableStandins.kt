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
// What: `Modifier`, `semantics`, `contentDescription`, `role`, `clearAndSetSemantics`, `testTag` and `SemanticsProperties` attach screen-reader data and test tags.
// Why: the Flickable view applies authored semantics, an explicit none and the written test tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, contentDescription, role, semantics, testTag } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.clearAndSetSemantics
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
    // The written element id used as a test tag.
    val slintTestId = Prop("")
}

// What: `fun Modifier.slintTestTag(state)` attaches the element's written id as a test tag when one is present.
// Why: the Flickable and ScrollView views find each drawn element by the id written in the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintTestTag(state: ItemState): Modifier { const id = state.slintTestId.value; return id === '' ? this : this.testTag(id); }
// ```
fun Modifier.slintTestTag(state: ItemState): Modifier {
    // The written element id, or empty when the element has none.
    val id = state.slintTestId.value
    // Elements without a written id add no test tag.
    if (id.isEmpty()) return this
    // Attach the id as Compose's test tag.
    return this.testTag(id)
}

// What: `fun Modifier.slintSemantics(state)` attaches authored role and label semantics.
// Why: the Flickable view applies the same screen-reader fields generated screens set.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintSemantics(state: ItemState): Modifier { return this.semantics { role = ...; contentDescription = ...; } }
// ```
fun Modifier.slintSemantics(state: ItemState): Modifier {
    // An explicit none removes the element and its children from the accessibility tree.
    if (state.accessibleRole.value == AccessibleRole.None) {
        // The written element id stays a test tag even when the element clears its semantics.
        val testId = state.slintTestId.value
        // Keep the tag inside the clear block because a cleared node loses a tag applied after it.
        return this.clearAndSetSemantics {
            // Attach the id only when the source wrote one.
            if (testId.isNotEmpty()) this[SemanticsProperties.TestTag] = testId
        }
    }
    return this.semantics {
        if (state.accessibleRole.value == AccessibleRole.List) role = Role.Button
        state.accessibleLabel.value?.let { contentDescription = it }
    }
}
