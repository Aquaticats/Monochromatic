package screensonce.runtime

// What: `import androidx.compose.runtime.Composable` marks the generated list view composable.
// Why: generated screens call SlintListViewElement from inside their composable tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.foundation.layout.fillMaxSize` makes the list fill its written place.
// Why: a Slint ListView takes the height and width of its placed box, not the height of its rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize
// What: `import androidx.compose.ui.Modifier` configures the list node.
// Why: generated placement and accessibility pass their modifier to the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `class ListViewProperty<T>` is one ListView property that reads and writes the live list state.
// Why: content-y, viewport-y and visible-height are projections of the Compose lazy list, not stored values.
//
// In TS you'd write (pseudocode):
// ```ts
// class ListViewProperty<T> {
//   private binding?: () => T;
//   constructor(private read: () => T, private write: (v: T) => void) {}
//   get value(): T { return this.binding ? this.binding() : this.read(); }
//   set value(v: T) { this.binding = undefined; this.write(v); }
//   bind(compute: () => T) { this.binding = compute; }
//   set(v: T) { this.binding = undefined; this.write(v); }
// }
// ```
class ListViewProperty<T>(
    // What: `read` reads the current value from the list state.
    // Why: generated bindings read surface properties as `.value`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private read: () => T
    // ```
    private val read: () -> T,
    // What: `write` moves the list or stores the value.
    // Why: assignments to content-y and viewport-y scroll the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private write: (v: T) => void
    // ```
    private val write: (T) -> Unit,
) {
    // What: `private var binding` holds a written binding expression, or null when the list itself supplies the value.
    // Why: a Slint binding on content-y or viewport-y evaluates instead of the live projection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private binding?: () => T = undefined;
    // ```
    private var binding: (() -> T)? = null

    // What: `var value` reads the binding or the list and writes through to the list.
    // Why: generated code reads `.value` and assigns through `.set`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get value(): T { return this.binding ? this.binding() : this.read(); }
    // set value(newValue: T) { this.binding = undefined; this.write(newValue); }
    // ```
    var value: T
        // A binding replaces the live list read.
        get() = binding?.invoke() ?: read()
        // Writing clears the binding and moves the list.
        set(newValue) {
            binding = null
            write(newValue)
        }

    // What: `fun bind(compute)` installs a written binding expression.
    // Why: generated state init installs a binding once instead of writing during composition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bind(compute: () => T) { this.binding = compute; }
    // ```
    fun bind(compute: () -> T) {
        binding = compute
    }

    // What: `fun set(newValue)` writes the value from a callback or state init.
    // Why: Slint's `list.content-y = value` becomes `.set(value)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // set(newValue: T) { this.binding = undefined; this.write(newValue); }
    // ```
    fun set(newValue: T) {
        binding = null
        write(newValue)
    }

    // What: `fun linkTwoWay(other)` links this list property with a generated `Prop`.
    // Why: a `.slint` `results.content-y <=> root.scroll-y` keeps both sides one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkTwoWay(other: Prop<T>) { other.linkTwoWay(this); }
    // ```
    fun linkTwoWay(other: Prop<T>) {
        other.linkTwoWay(this)
    }
}

// What: `open class ListViewElementState` holds one Slint ListView element's properties over the runtime list state.
// Why: generated bindings read and write content-y, content-height, visible-height, viewport-width and the two scroll bar policies.
//
// In TS you'd write (pseudocode):
// ```ts
// class ListViewElementState extends ItemState {
//   runtime?: SlintListViewState;
//   contentY = new ListViewProperty(...); ...
// }
// ```
open class ListViewElementState : ItemState() {
    // What: `override fun baseInfoH(ownHeight)` answers the list's horizontal budget from Slint's ScrollView style.
    // Why: the list does not grow with its rows; its style gives it a least width of 50 and stretch one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoH(ownHeight = NaN): LayoutInfo { return new LayoutInfo({ min: 50, preferred: 0, stretch: 1 }); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo = LayoutInfo(
        min = 50f,
        preferred = 0f,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 1f,
    )

    // What: `override fun baseInfoV(assignedWidth)` answers the list's vertical budget from Slint's ScrollView style.
    // Why: its rows scroll inside the viewport, so the list asks for a least height of 50 rather than their total height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoV(assignedWidth): LayoutInfo { return new LayoutInfo({ min: 50, preferred: 0, stretch: 1 }); }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo = LayoutInfo(
        min = 50f,
        preferred = 0f,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 1f,
    )

    // What: `internal var runtimeState` is the Compose list state the composable attached.
    // Why: property reads and scroll calls reach the list's live state through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runtime?: SlintListViewState = undefined;
    // ```
    internal var runtimeState: SlintListViewState? = null

    // What: `private var pendingContentY` holds a content-y write made before the composable attached the list.
    // Why: an init assignment before the first composition still moves the list once it exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private pendingContentY: number | undefined = undefined;
    // ```
    private var pendingContentY: Float? = null

    // What: `private var storedContentY` holds a content-y write before attachment or the last written value.
    // Why: reading content-y before the list is measured answers the written offset instead of zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private storedContentY = 0;
    // ```
    private var storedContentY: Float = 0f

    // What: `val verticalScrollbarPolicy` is the written vertical-scrollbar-policy, default as-needed.
    // Why: Slint's ListView default shows its vertical bar only while the content scrolls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verticalScrollbarPolicy = new Prop(ScrollBarPolicy.AsNeeded);
    // ```
    val verticalScrollbarPolicy = Prop(ScrollBarPolicy.AsNeeded)

    // What: `val horizontalScrollbarPolicy` is the written horizontal-scrollbar-policy, default as-needed.
    // Why: generated lists pass it to the list view even though a vertical list never scrolls sideways.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const horizontalScrollbarPolicy = new Prop(ScrollBarPolicy.AsNeeded);
    // ```
    val horizontalScrollbarPolicy = Prop(ScrollBarPolicy.AsNeeded)

    // What: `fun attach(runtime)` connects this element to the Compose list state of its composition.
    // Why: generated composables create the runtime state and attach it before any binding reads the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attach(runtime: SlintListViewState) { this.runtimeState = runtime; if (this.pendingContentY !== undefined) runtime.scrollToContentY(this.pendingContentY); }
    // ```
    fun attach(runtime: SlintListViewState) {
        runtimeState = runtime
        val pending = pendingContentY
        if (pending != null) {
            pendingContentY = null
            runtime.scrollToContentY(pending)
        }
    }

    // What: `val contentY` reads and writes Slint's content-y projection of the list.
    // Why: scroll bars and page functions read it and write a new offset to move the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contentY = new ListViewProperty(() => runtime?.contentY ?? storedContentY, (v) => { storedContentY = v; runtime?.scrollToContentY(v); });
    // ```
    val contentY = ListViewProperty<Float>(
        read = {
            // What: a stored offset that is not a number reads as the top.
            // Why: before the first measure an init expression can read an assigned height that is not a number yet.
            runtimeState?.contentY ?: (if (storedContentY.isFinite()) storedContentY else 0f)
        },
        write = { value ->
            storedContentY = value
            val runtime = runtimeState
            if (runtime != null) {
                runtime.scrollToContentY(value)
            } else {
                pendingContentY = value
            }
        },
    )

    // What: `val viewportY` reads and writes Slint's deprecated viewport-y alias of content-y.
    // Why: a written binding on viewport-y moves and reads the same list offset as content-y.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const viewportY = new ListViewProperty(() => contentY.value, (v) => contentY.set(v));
    // ```
    val viewportY = ListViewProperty<Float>(
        read = { contentY.value },
        write = { value -> contentY.set(value) },
    )

    // What: `val contentHeight` reads Slint's content-height projection of the measured rows.
    // Why: the scroll bar's range and the End key read the total content height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contentHeight = new ListViewProperty(() => runtime?.contentHeight ?? 0, () => {});
    // ```
    val contentHeight = ListViewProperty<Float>(
        read = { runtimeState?.contentHeight ?: 0f },
        write = { },
    )

    // What: `val contentWidth` reads Slint's content-width projection.
    // Why: a row reads the list's width to size its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contentWidth = new ListViewProperty(() => runtime?.contentWidth ?? width.value, () => {});
    // ```
    val contentWidth = ListViewProperty<Float>(
        read = {
            // What: a width that is not a number before the first measure counts as zero content width.
            // Why: a row compares and divides it, and an unmeasured assigned width is not a number.
            val fallback = width.value
            runtimeState?.contentWidth ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )

    // What: `val viewportWidth` reads Slint's deprecated viewport-width alias of content-width.
    // Why: a screen written against the older Slint name reads the same width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const viewportWidth = new ListViewProperty(() => runtime?.viewportWidth ?? width.value, () => {});
    // ```
    val viewportWidth = ListViewProperty<Float>(
        read = {
            // What: a width that is not a number before the first measure counts as zero viewport width.
            // Why: a screen compares it, and an unmeasured assigned width is not a number.
            val fallback = width.value
            runtimeState?.viewportWidth ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )

    // What: `val visibleHeight` reads Slint's visible-height: the list's own viewport height.
    // Why: search.slint reads results.visible-height to keep the ringed row inside the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visibleHeight = new ListViewProperty(() => runtime?.visibleHeight ?? height.value, () => {});
    // ```
    val visibleHeight = ListViewProperty<Float>(
        read = {
            // What: a height that is not a number before the first measure counts as zero visible height.
            // Why: a screen compares it, and an unmeasured assigned height is not a number.
            val fallback = height.value
            runtimeState?.visibleHeight ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )

    // What: `val visibleWidth` reads Slint's visible-width: the list viewport's own width.
    // Why: a list layout can compare its content width with the width the listener sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visibleWidth = new ListViewProperty(() => runtime?.visibleWidth ?? width.value, () => {});
    // ```
    val visibleWidth = ListViewProperty<Float>(
        read = {
            // What: a width that is not a number before the first measure counts as zero visible width.
            // Why: a screen compares it, and an unmeasured assigned width is not a number.
            val fallback = width.value
            runtimeState?.visibleWidth ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )

    // What: `fun ensureRowVisible(row, behavior)` reveals one row as ListView's ensure-row-visible does.
    // Why: search.slint calls results.ensure-row-visible to keep the ringed result on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureRowVisible(row: number, behavior: SlintScrollBehavior) { this.runtimeState?.ensureRowVisible(row, behavior); }
    // ```
    fun ensureRowVisible(
        row: Int,
        behavior: SlintScrollBehavior,
    ) {
        runtimeState?.ensureRowVisible(row, behavior)
    }
}

// What: `@Composable fun SlintListViewElement` draws one generated Slint ListView element.
// Why: generated screens call it with the element's state, its row count and its row composable.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintListViewElement(element, count, modifier, verticalScrollbarPolicy, horizontalScrollbarPolicy, row) {
//   if (!element.visible.value) return;
//   SlintListView(state = element.runtimeState, count, modifier, verticalScrollbarPolicy, horizontalScrollbarPolicy, row);
// }
// ```
@Composable
fun SlintListViewElement(
    // What: `element` holds the written ListView properties and its attached Compose list state.
    // Why: placement, visibility, accessibility, scroll positions and policies all live on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // element: ListViewElementState
    // ```
    element: ListViewElementState,
    // What: `count` is the model size as one number, never a list of row objects.
    // Why: a million-row model stays a number in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // count: number
    // ```
    count: Int,
    // What: `modifier` carries the written size and semantics.
    // Why: the generated place wrapper passes its geometry through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // modifier: Modifier = Modifier
    // ```
    modifier: Modifier = Modifier,
    // What: `verticalScrollbarPolicy` is the written vertical-scrollbar-policy value.
    // Why: generated screens pass the bound policy so the list shows or hides its bar as Slint does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // verticalScrollbarPolicy: ScrollBarPolicy = element.verticalScrollbarPolicy.value
    // ```
    verticalScrollbarPolicy: ScrollBarPolicy = element.verticalScrollbarPolicy.value,
    // What: `horizontalScrollbarPolicy` is the written horizontal-scrollbar-policy value.
    // Why: generated screens pass the bound policy so the list's signature matches Slint's properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // horizontalScrollbarPolicy: ScrollBarPolicy = element.horizontalScrollbarPolicy.value
    // ```
    horizontalScrollbarPolicy: ScrollBarPolicy = element.horizontalScrollbarPolicy.value,
    // What: `row` draws one row's composable for the list to call.
    // Why: the generated row scope owns its own remembered state and bindings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // row: @Composable (index: number) => void
    // ```
    row: @Composable (Int) -> Unit,
) {
    // A hidden list draws nothing and takes no space of its own.
    if (!element.visible.value) {
        return
    }
    // The runtime list state was attached before this call by the generated scope composable.
    val runtime = element.runtimeState
    if (runtime == null) {
        return
    }
    // The list fills its written box before authored semantics, an explicit none and the written test tag apply.
    // Record the assigned width and height so a row or binding reading list.width sees the layout's size.
    val sizedModifier = modifier.fillMaxSize().slintAssignedSize(element)
    // Authored semantics, an explicit none and the written test tag share the same list node.
    val semanticsModifier = sizedModifier.slintSemantics(element).slintTestTag(element)
    // Draw the lazy list with the written scroll bar policies and no row keys, as Slint rows have none.
    SlintListView(
        state = runtime,
        count = count,
        modifier = semanticsModifier,
        verticalScrollbarPolicy = verticalScrollbarPolicy,
        horizontalScrollbarPolicy = horizontalScrollbarPolicy,
    ) { index ->
        row(index)
    }
}
