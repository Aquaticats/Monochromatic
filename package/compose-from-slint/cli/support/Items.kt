package screensonce.runtime

// What: `import androidx.compose.runtime.State` names the read-only holder of a value Compose readers observe.
// Why: each element's cached layout budget is kept as a State so unchanged inputs reuse it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { State } from '@compose/runtime';
// ```
import androidx.compose.runtime.State

// What: `import androidx.compose.runtime.MutableState` names the writable Compose state holder.
// Why: an assigned size cell is created only when a binding first reads that size.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MutableState } from '@compose/runtime';
// ```
import androidx.compose.runtime.MutableState
// What: `import androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state reads.
// Why: the text measurer and resolved font family are observed Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.mutableStateOf` creates Compose state with its initial value.
// Why: the text measurer and resolved font family are observed Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue` brings the write delegate operator for Compose state writes.
// Why: the composable installs a new measurer and resolved font family into Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.Brush` is a fill: a solid colour or a gradient.
// Why: rectangle backgrounds and text colours are brushes in Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` is Compose's 32-bit ARGB colour.
// Why: border colours and default colours are Compose colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` wraps one colour as a brush.
// Why: a rectangle's default background is a transparent solid brush.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor
// What: `import androidx.compose.ui.text.font.FontFamily` types the host-resolved font family.
// Why: a text state keeps the family the host built with its variation axes for checking and drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily
// What: `androidx.compose.ui.text.style.TextAlign` names the horizontal alignment a max-lines layout uses.
// Why: a cached natural or wrapped layout must be keyed by the alignment that places its lines.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextAlign
// What: `androidx.compose.ui.unit.Constraints` carries the unbounded width sentinel for text layout caches.
// Why: base info and drawing share a cached layout only when both ask for the same pixel width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
// What: `androidx.compose.ui.unit.Density` holds the pixel density and font scale a text layout uses.
// Why: a max-lines layout is shared only when the layout info and the drawing use the same density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
// What: `kotlin.math.roundToInt` converts a logical width to the whole pixel width Compose lays out at.
// Why: base info and drawing must produce the same width key for their shared layout.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.round
// ```
import kotlin.math.roundToInt

// What: `class Img(name, naturalWidth, naturalHeight)` names a picture the host can load and its source size.
// Why: a Slint `image` property holds a picture reference whose natural size a layout counts before drawing it;
// `Img.NONE` is the absent picture.
//
// In TS you'd write (pseudocode):
// ```ts
// class Img { constructor(public name: string, public naturalWidth = 0, public naturalHeight = 0) {} static NONE = new Img(''); }
// ```
class Img(
    // File name of the picture, or empty for none.
    val name: String,
    // What: `val naturalWidth` is the source picture's width in logical pixels from its file.
    // Why: Slint's `Image` reports its source width as preferred width before the picture is drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // naturalWidth = 0;
    // ```
    val naturalWidth: Float = 0f,
    // What: `val naturalHeight` is the source picture's height in logical pixels from its file.
    // Why: a vertical layout scales this height by the width it assigns to the picture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // naturalHeight = 0;
    // ```
    val naturalHeight: Float = 0f,
) {
    companion object {
        // The absent picture.
        val NONE = Img("")
    }
}

// What: `private class SlintLayoutPlace(initialX, initialY)` holds the place one layout child last received.
// Why: only an element whose x or y is read allocates this state and its Compose state, so an unread element
// writes nothing and allocates no place state at all.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintLayoutPlace {
//   lastX: number; lastY: number; position: MutableState<{ x: number; y: number }>;
//   constructor(x: number, y: number) { this.lastX = x; this.lastY = y; this.position = mutableStateOf({ x, y }); }
// }
// ```
private class SlintLayoutPlace(
    // The last x written to the state, so an unchanged place writes nothing.
    var lastX: Float,
    // The last y written to the state, so an unchanged place writes nothing.
    var lastY: Float,
) {
    // The Compose state holding the place both x and y reads observe.
    // Counted so an opening measurement sees every place cell it creates.
    val position = slintMutableStateOf(LogicalPosition(lastX, lastY))
}

// What: `open class ItemState` holds the properties every Slint element has: place, size, visibility,
// opacity, accessibility and the assigned Compose size.
// Why: every element state extends it, so the drawing helpers read those properties uniformly.
//
// In TS you'd write (pseudocode):
// ```ts
// class ItemState {
//   x = new Prop(0); y = new Prop(0); width = new Prop(0); height = new Prop(0);
//   visible = new Prop(true); opacity = new Prop(1);
//   accessibleRole = new Prop<AccessibleRole | null>(null);
//   assignedWidth = mutableStateOf(0); assignedHeight = mutableStateOf(0);
//   infoH() { ... } infoV(width) { ... }
// }
// ```
open class ItemState : SlintLayoutInfoSource {
    // Left edge relative to the parent, in logical pixels.
    val x = Prop(0f)
    // Top edge relative to the parent, in logical pixels.
    val y = Prop(0f)
    // Width in logical pixels.
    val width = Prop(0f)
    // Height in logical pixels.
    val height = Prop(0f)
    // What: `var widthFillsParent` marks a layout child whose width binding follows its parent's cross size.
    // Why: a layout solves that child's width itself, so reading that binding back as its fixed width would cap the
    // parent's cross axis at an old assigned size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // widthFillsParent = false;
    // ```
    var widthFillsParent: Boolean = false
    // What: `var heightFillsParent` marks a layout child whose height binding follows its parent's cross size.
    // Why: a layout solves that child's height itself, so reading that binding back as its fixed height would cap the
    // parent's cross axis at an old assigned size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // heightFillsParent = false;
    // ```
    var heightFillsParent: Boolean = false
    // What: `val minWidth` is the written `min-width` of this element, or NaN when the source wrote none.
    // Why: a parent layout keeps the cell at least this wide and its own info reports the limit.
    val minWidth = Prop(Float.NaN)
    // What: `val maxWidth` is the written `max-width`, or NaN when the source wrote none.
    // Why: a growing layout stops the cell at this width and shares the rest with its siblings.
    val maxWidth = Prop(Float.NaN)
    // What: `val preferredWidth` is the written `preferred-width`, or NaN when the source wrote none.
    // Why: the cell's own preferred width becomes this value when the source asks for one.
    val preferredWidth = Prop(Float.NaN)
    // What: `val minHeight` is the written `min-height`, or NaN when the source wrote none.
    // Why: a column keeps the cell at least this tall, and a text with no written height grows with it.
    val minHeight = Prop(Float.NaN)
    // What: `val maxHeight` is the written `max-height`, or NaN when the source wrote none.
    // Why: a growing column stops the cell at this height and keeps leftover room free.
    val maxHeight = Prop(Float.NaN)
    // What: `val preferredHeight` is the written `preferred-height`, or NaN when the source wrote none.
    // Why: a cell asks for this height before the layout solves its main axis.
    val preferredHeight = Prop(Float.NaN)
    // What: `val horizontalStretch` is the written `horizontal-stretch`, or NaN when the source wrote none.
    // Why: a row shares spare width by this weight, and an explicit 0 refuses growth.
    val horizontalStretch = Prop(Float.NaN)
    // What: `val verticalStretch` is the written `vertical-stretch`, or NaN when the source wrote none.
    // Why: a column shares spare height by this weight, and an explicit 0 refuses growth.
    val verticalStretch = Prop(Float.NaN)
    // What: `val crossAxisSelfAlignment` is the cell's written `cross-axis-self-alignment`, defaulting to auto.
    // Why: the cell overrides its container's cross placement only when this is not auto.
    val crossAxisSelfAlignment = Prop(CrossAxisAlignment.Auto)
    // What: `val widthPercent` is a percent `width` binding like 100%, or NaN when the width is a length or absent.
    // Why: the layout solver resolves a percent against the parent's finite content width.
    val widthPercent = Prop(Float.NaN)
    // What: `val heightPercent` is a percent `height` binding like 100%, or NaN when the height is a length or absent.
    // Why: the layout solver resolves a percent against the parent's finite content height.
    val heightPercent = Prop(Float.NaN)
    // What: `val layoutOrder` is the written `layout-order` of this element in a box layout.
    // Why: a box layout sorts cells by it while screen-reader order stays declaration order.
    val layoutOrder = Prop(0)
    // What: `val slintTestId` is the written element id used as a test tag.
    // Why: the conformance bench and UI tests find the drawn element by its written `.slint` name.
    val slintTestId = Prop("")
    // Whether the element is drawn, answers touches and is read aloud.
    // Its binding is kept in a derived state, so a scope that reads it keeps its wake-up when another component's groups move.
    val visible = Prop(true, cachedBinding = true)
    // Opacity from 0 to 1.
    val opacity = Prop(1f)
    // What a screen reader announces the element as, or null for the element's natural role.
    val accessibleRole = Prop<AccessibleRole?>(null)
    // The name a screen reader reads.
    val accessibleLabel = Prop<String?>(null)
    // A longer description.
    val accessibleDescription = Prop<String?>(null)
    // The current value read aloud.
    val accessibleValue = Prop<String?>(null)
    // Smallest value the read-aloud value may take.
    val accessibleValueMinimum = Prop<Float?>(null)
    // Largest value the read-aloud value may take.
    val accessibleValueMaximum = Prop<Float?>(null)
    // Step one increment or decrement moves the value by.
    val accessibleValueStep = Prop<Float?>(null)
    // Whether a checkable element is checked.
    val accessibleChecked = Prop<Boolean?>(null)
    // Whether the element can be checked; null when the source did not say.
    val accessibleCheckable = Prop<Boolean?>(null)
    // Whether the element accepts input; every element starts enabled.
    val accessibleEnabled = Prop(true)
    // Whether an expandable element is open; null when the source did not say.
    val accessibleExpanded = Prop<Boolean?>(null)
    // Whether the element has an expand action; null when the source did not say.
    val accessibleExpandable = Prop<Boolean?>(null)
    // Place of the element in its list, from zero; null when the source did not say.
    val accessibleItemIndex = Prop<Int?>(null)
    // Number of items in the list the element belongs to; null when the source did not say.
    val accessibleItemCount = Prop<Int?>(null)
    // Whether a selectable item is selected; null when the source did not say.
    val accessibleItemSelected = Prop<Boolean?>(null)
    // Whether an item can be selected; null when the source did not say.
    val accessibleItemSelectable = Prop<Boolean?>(null)
    // Item index inside the list that should receive delegated focus.
    val accessibleDelegateFocus = Prop<Int?>(null)
    // How urgently a change of this element is announced; null when not a live region.
    val accessibleLiveRegion = Prop<AccessibleLiveness?>(null)
    // Whether a text input is read-only; null when the source did not say.
    val accessibleReadOnly = Prop<Boolean?>(null)
    // Placeholder text of a text input.
    val accessiblePlaceholderText = Prop<String?>(null)
    // Whether a hidden TextInput below this element speaks this element's accessibility semantics.
    var accessibleHandedToTextInput: Boolean = false
    // What the screen reader's default action runs.
    val actionDefault = Cb<() -> Unit>()
    // What raising the value does.
    val actionIncrement = Cb<() -> Unit>()
    // What lowering the value does.
    val actionDecrement = Cb<() -> Unit>()
    // What setting a value does.
    val actionSetValue = Cb<(String) -> Unit>()
    // What opening an expandable element does.
    val actionExpand = Cb<() -> Unit>()
    // The last width Compose assigned before any binding read that width, NaN before the first measure: NaN lets a child
    // bound to a component root's width fill the first layout's constraints, where zero would lock the root to zero in an
    // unbounded parent such as a lazy list.
    private var assignedWidthValue: Float = Float.NaN
    // The last height Compose assigned before any binding read that height, NaN before the first measure: NaN lets the
    // content set the first measure's height.
    private var assignedHeightValue: Float = Float.NaN
    // The Compose cell of the assigned width, created only when a binding reads it.
    private var assignedWidthState: MutableState<Float>? = null
    // The Compose cell of the assigned height, created only when a binding reads it.
    private var assignedHeightState: MutableState<Float>? = null
    // What: `var assignedWidth` reads the width Compose assigned to this element, in logical pixels.
    // Why: a binding that reads its parent's width subscribes to one cell only for the elements that read it.
    var assignedWidth: Float
        get() {
            // Create the cell on first read so its reader follows later layout writes.
            val state = assignedWidthState ?: slintMutableStateOf(assignedWidthValue).also {
                assignedWidthState = it
            }
            // Count the Compose state read recorded by this width read.
            SlintMeasurement.recordStateRead()
            // What:     The written width when Compose has not measured this element yet.
            // Why:      a parent binding reads a component's height for width before that component's own
            //           composable runs, and Slint already has the width the caller or layout gave it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (Number.isNaN(this.assignedWidthValue)) {
            //   const written = this.width.value;
            //   if (Number.isFinite(written) && written > 0) return written;
            // }
            // ```
            if (assignedWidthValue.isNaN()) {
                val written = width.value
                if (written.isFinite() && written > 0f) {
                    return written
                }
            }
            return state.value
        }
        set(newValue) {
            assignedWidthValue = newValue
            // A layout write reaches readers only when somebody read this width.
            val state = assignedWidthState
            if (state != null) {
                state.value = newValue
            }
        }
    // What: `var assignedHeight` reads the height Compose assigned to this element, in logical pixels.
    // Why: a binding that reads its parent's height subscribes to one cell only for the elements that read it.
    var assignedHeight: Float
        get() {
            // Create the cell on first read so its reader follows later layout writes.
            val state = assignedHeightState ?: slintMutableStateOf(assignedHeightValue).also {
                assignedHeightState = it
            }
            // Count the Compose state read recorded by this height read.
            SlintMeasurement.recordStateRead()
            return state.value
        }
        set(newValue) {
            assignedHeightValue = newValue
            // A layout write reaches readers only when somebody read this height.
            val state = assignedHeightState
            if (state != null) {
                state.value = newValue
            }
        }
    // What: `offerWidth(offered)` takes a width known before Compose measured this element, and only until it has.
    // Why: a child reads a number on the first drawing. Written again after the measure, the exact length and the one
    // rounded to whole pixels would replace each other with every composition, and the screen would never come to rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // offerWidth(offered: number): void { if (Number.isNaN(this.#assignedWidth)) this.assignedWidth = offered; }
    // ```
    fun offerWidth(offered: Float) {
        if (assignedWidthValue.isNaN()) assignedWidth = offered
    }
    // What: `offerHeight(offered)` is the same for the height.
    // Why: see `offerWidth`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // offerHeight(offered: number): void { if (Number.isNaN(this.#assignedHeight)) this.assignedHeight = offered; }
    // ```
    fun offerHeight(offered: Float) {
        if (assignedHeightValue.isNaN()) assignedHeight = offered
    }
    // What: `private var layoutPlace` holds the place state once a layout places this element, or null while none
    // has.
    // Why: one nullable reference costs an unread element no state allocation, and a read element gets one shared
    // state for both coordinates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let layoutPlace: SlintLayoutPlace | undefined = undefined;
    // ```
    private var layoutPlace: SlintLayoutPlace? = null
    // What: `fun readPlace()` allocates the one place state for an element whose bindings read its x or y.
    // Why: a getter that read a plain null field would not recompose when the layout first wrote a place,
    // so a reader allocates its state before composition and an unread element allocates nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function readPlace(): void { if (!layoutPlace) layoutPlace = new SlintLayoutPlace(NaN, NaN); }
    // ```
    fun readPlace() {
        if (layoutPlace == null) {
            layoutPlace = SlintLayoutPlace(Float.NaN, Float.NaN)
        }
    }
    // What: `val placedX` reads the x the layout gave this element, or its written x before a layout places it.
    // Why: generated expressions reading `x` use this one read, so a layout child and a free element both read right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get placedX(): number {
    //   const place = layoutPlace; if (!place) return this.x.value;
    //   const position = place.position.value; return Number.isNaN(position.x) ? this.x.value : position.x;
    // }
    // ```
    val placedX: Float
        get() {
            val place = layoutPlace ?: return x.value
            val position = place.position.value
            return if (position.x.isNaN()) x.value else position.x
        }
    // What: `val placedY` reads the y the layout gave this element, or its written y before a layout places it.
    // Why: generated expressions reading `y` use this one read, so a layout child and a free element both read right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get placedY(): number {
    //   const place = layoutPlace; if (!place) return this.y.value;
    //   const position = place.position.value; return Number.isNaN(position.y) ? this.y.value : position.y;
    // }
    // ```
    val placedY: Float
        get() {
            val place = layoutPlace ?: return y.value
            val position = place.position.value
            return if (position.y.isNaN()) y.value else position.y
        }
    // What: `fun placeFromLayout(newX, newY)` records the place a layout gave this element, writing only when the
    // place changed.
    // Why: a layout child's x and y read the layout's place, and a still layout writes no state again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function placeFromLayout(newX: number, newY: number): void {
    //   const place = layoutPlace;
    //   if (!place) { layoutPlace = new SlintLayoutPlace(newX, newY); return; }
    //   if (place.lastX === newX && place.lastY === newY) return;
    //   place.lastX = newX; place.lastY = newY; place.position.value = { x: newX, y: newY };
    // }
    // ```
    fun placeFromLayout(newX: Float, newY: Float) {
        // The first placement allocates the state one time for a reader element.
        val existing = layoutPlace
        if (existing == null) {
            layoutPlace = SlintLayoutPlace(newX, newY)
            return
        }
        // An unchanged place writes nothing, so a still layout invalidates no reader.
        if (newX == existing.lastX && newY == existing.lastY) {
            return
        }
        // Record both axes in one state write so x and y readers see the same place.
        existing.lastX = newX
        existing.lastY = newY
        existing.position.value = LogicalPosition(newX, newY)
    }
    // What: `var tracksAbsolutePosition: Boolean = false` says whether this element's written code reads its window place.
    // Why: recording every element's place on every layout pass cost work that no screen without `absolute-position` uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let tracksAbsolutePosition = false;
    // ```
    var tracksAbsolutePosition: Boolean = false
        set(newValue) {
            // A place reader's three properties need Compose state cells before the layout writes them.
            if (newValue) {
                absoluteX.makeLive()
                absoluteY.makeLive()
                absolutePosition.makeLive()
            }
            field = newValue
        }
    // What: `val absoluteX` is this element's left edge in the window in logical pixels.
    // Why: Slint's `absolute-position.x` places a menu at a touch area's pointer in the window.
    val absoluteX = Prop(0f)
    // What: `val absoluteY` is this element's top edge in the window in logical pixels.
    // Why: Slint's `absolute-position.y` joins a touch area's `mouse-y` into a window position.
    val absoluteY = Prop(0f)
    // What: `val absolutePosition` is this element's whole window place in logical pixels.
    // Why: a changed `absolute-position` handler needs one property whose change carries both coordinates.
    val absolutePosition = Prop(LogicalPosition(0f, 0f))
    // What: `open fun focus()` is overridden by a focusable element or a component with forward-focus.
    // Why: generated `.focus()` calls name any element's state object, and only an accepting scope takes the keyboard.
    open fun focus() {
    }
    // What: `open fun clearFocus()` is overridden by a focusable element or a component with forward-focus.
    // Why: generated `.clear-focus()` calls clear the keyboard only when the named scope holds it.
    open fun clearFocus() {
    }
    // What: `var stateInfo: SlintStateMachine?` holds this element's state machine when the source wrote `states [ ]`.
    // Why: the selected state and the previous one choose property overrides and transition animations.
    // A null field costs one reference and is only allocated for elements that declare states.
    var stateInfo: SlintStateMachine? = null
    // What: `var slintTextMetrics: SlintTextMetrics?` is the measurer the composable installed for this state and its rows.
    // Why: a layout size read outside the row's own composable needs the same font metrics the row draws with.
    internal var slintTextMetrics: SlintTextMetrics? = null
    // What: `private var sizesHOfOnePass: SlintSizesOfOnePass?` remembers the horizontal sizes of the pass that goes on.
    // Why: a layout inside passes the height it was asked with to its own children, so each height has its own answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sizesHOfOnePass: SlintSizesOfOnePass | undefined = undefined;
    // ```
    private var sizesHOfOnePass: SlintSizesOfOnePass? = null
    // What: `private var sizesVOfOnePass: SlintSizesOfOnePass?` remembers the vertical sizes of the pass that goes on.
    // Why: a height-for-width layout asks for several assigned widths, and each one must compute once.
    private var sizesVOfOnePass: SlintSizesOfOnePass? = null

    // What: `open fun applyTextMetrics` installs the composition's text measurer on this state and everything below it.
    // Why: the generated state classes override it to reach their child states and row states before a layout asks sizes.
    open fun applyTextMetrics(slintMetrics: SlintTextMetrics) {
        slintTextMetrics = slintMetrics
    }

    // What: `open fun syncSlintScopes` makes this state's nested `if` and `for` instances match their models.
    // Why: derived state classes with nested scopes override it, while leaf element states need no work.
    open fun syncSlintScopes() {
    }

    // What: `layoutChildrenHSuppliers` holds the generated lambdas that name this element's horizontal child budgets.
    // Why: a non-layout element takes its minimum, maximum, preferred size and stretch from the children it sizes
    // from, as Slint merges them, while a layout state already sums its own cells and leaves this list empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layoutChildrenHSuppliers: (() => ItemState[])[] = [];
    // ```
    private val layoutChildrenHSuppliers = ArrayList<() -> List<ItemState>>()

    // What: `layoutChildrenVSuppliers` holds the generated lambdas that name this element's vertical child budgets.
    // Why: heights depend on assigned widths, so the vertical supplier is read separately from the horizontal one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layoutChildrenVSuppliers: (() => ItemState[])[] = [];
    // ```
    private val layoutChildrenVSuppliers = ArrayList<() -> List<ItemState>>()

    // What: `fun addLayoutChildrenH(supplier)` records one generated horizontal child-budget supplier.
    // Why: the generator calls this in a state's init so element stores stay independent and no list is shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function addLayoutChildrenH(supplier: () => ItemState[]): void { layoutChildrenHSuppliers.push(supplier); }
    // ```
    fun addLayoutChildrenH(supplier: () -> List<ItemState>) {
        layoutChildrenHSuppliers.add(supplier)
    }

    // What: `fun addLayoutChildrenV(supplier)` records one generated vertical child-budget supplier.
    // Why: the vertical merge reads the same child states at the width this element was assigned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function addLayoutChildrenV(supplier: () => ItemState[]): void { layoutChildrenVSuppliers.push(supplier); }
    // ```
    fun addLayoutChildrenV(supplier: () -> List<ItemState>) {
        layoutChildrenVSuppliers.add(supplier)
    }

    // What: `protected open fun baseInfoH(ownHeight)` answers the element kind's untouched horizontal budget.
    // Why: subclasses like text and layouts override this while the common constraints merge in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoH(ownHeight = NaN): LayoutInfo { return new LayoutInfo({ min: 0, preferred: 0, max: Infinity, stretch: 1 }); }
    // ```
    protected open fun baseInfoH(ownHeight: Float): LayoutInfo =
        LayoutInfo(min = 0f, preferred = 0f, max = Float.POSITIVE_INFINITY, stretch = 1f)

    // What: `protected open fun baseInfoV(assignedWidth)` answers the element kind's untouched vertical budget.
    // Why: subclasses like text and layouts override this while the common constraints merge in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoV(assignedWidth: number): LayoutInfo { return new LayoutInfo({ min: 0, preferred: 0, max: Infinity, stretch: 1 }); }
    // ```
    protected open fun baseInfoV(assignedWidth: Float): LayoutInfo =
        LayoutInfo(min = 0f, preferred = 0f, max = Float.POSITIVE_INFINITY, stretch = 1f)

    // What: `protected open val layoutInfoAppliesOwnConstraints` says whether this element's layout info starts
    // with its written constraints before its children merge.
    // Why: Slint merges written constraints into a non-layout element's layout info, while a layout element's
    // own layout info is its box result and its written constraints apply only when a parent layout reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // protected get layoutInfoAppliesOwnConstraints(): boolean { return true; }
    // ```
    protected open val layoutInfoAppliesOwnConstraints: Boolean get() = true

    // What: `fun layoutInfoH(ownHeight)` answers Slint's horizontal layout-info value of this element.
    // Why: its written constraints merge first and its children's budgets merge after them, while its own written
    // width stays out, so a parent non-layout element and an unbound `preferred-width` read see Slint's value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // layoutInfoH(ownHeight = NaN): LayoutInfo {
    //   let info = withHorizontalConstraints(baseInfoH(ownHeight), false);
    //   for (const supplier of layoutChildrenHSuppliers) for (const child of supplier()) info = mergeLayoutInfo(info, child.layoutInfoH(ownHeight));
    //   return info;
    // }
    // ```
    fun layoutInfoH(ownHeight: Float = Float.NaN): LayoutInfo {
        // A test may ask for every size to be worked out anew.
        if (!SlintPropEvaluations.keepsLayoutInfo) return computeLayoutInfoH(ownHeight)
        // A part being composed asks outside of any pass, so its question is a pass of its own.
        if (SlintLayoutReads.currentPass == 0) {
            return SlintLayoutReads.inItsOwnPass { layoutInfoHOfThisPass(ownHeight) }
        }
        return layoutInfoHOfThisPass(ownHeight)
    }

    // What: `private fun layoutInfoHOfThisPass(ownHeight)` answers the size this pass has worked out already, or works it out.
    // Why: the elements around this one ask several times in a pass, and every answer asks all elements inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #layoutInfoHOfThisPass(ownHeight: number): LayoutInfo { return this.#sizesH.find(ownHeight) ?? this.#sizesH.keep(ownHeight, this.#computeLayoutInfoH(ownHeight)); }
    // ```
    private fun layoutInfoHOfThisPass(ownHeight: Float): LayoutInfo {
        val sizes = sizesHOfOnePass ?: SlintSizesOfOnePass().also { sizesHOfOnePass = it }
        val known = sizes.find(ownHeight)
        if (known != null) return known
        val info = computeLayoutInfoH(ownHeight)
        sizes.keep(ownHeight, info)
        return info
    }

    // What: `private fun computeLayoutInfoH(ownHeight)` calculates one horizontal content budget.
    // Why: each pass over the sizes calls it once for each size offered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function computeLayoutInfoH(ownHeight: number): LayoutInfo { ... }
    // ```
    private fun computeLayoutInfoH(ownHeight: Float): LayoutInfo {
        if (SlintPropEvaluations.enabled) SlintPropEvaluations.recordLayoutHorizontal(this)
        var info = if (layoutInfoAppliesOwnConstraints) {
            withHorizontalConstraints(baseInfoH(ownHeight), includeFixedSize = false)
        } else {
            baseInfoH(ownHeight)
        }
        for (supplier in layoutChildrenHSuppliers) {
            for (child in supplier()) {
                info = mergeLayoutInfo(info, child.layoutInfoH(ownHeight))
            }
        }
        return info
    }

    // What: `fun layoutInfoV(assignedWidth)` answers Slint's vertical layout-info value of this element.
    // Why: a height-for-width child is measured at the assigned width before its budget merges into this element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // layoutInfoV(assignedWidth: number): LayoutInfo {
    //   let info = withVerticalConstraints(baseInfoV(assignedWidth), false);
    //   for (const supplier of layoutChildrenVSuppliers) for (const child of supplier()) info = mergeLayoutInfo(info, child.layoutInfoV(assignedWidth));
    //   return info;
    // }
    // ```
    fun layoutInfoV(assignedWidth: Float): LayoutInfo {
        // A test may ask for every size to be worked out anew.
        if (!SlintPropEvaluations.keepsLayoutInfo) return computeLayoutInfoV(assignedWidth)
        // A part being composed asks outside of any pass, so its question is a pass of its own.
        if (SlintLayoutReads.currentPass == 0) {
            return SlintLayoutReads.inItsOwnPass { layoutInfoVOfThisPass(assignedWidth) }
        }
        return layoutInfoVOfThisPass(assignedWidth)
    }

    // What: `private fun layoutInfoVOfThisPass(assignedWidth)` answers the size this pass has worked out already, or works it out.
    // Why: the elements around this one ask several times in a pass, and every answer asks all elements inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #layoutInfoVOfThisPass(assignedWidth: number): LayoutInfo { return this.#sizesV.find(assignedWidth) ?? this.#sizesV.keep(assignedWidth, this.#computeLayoutInfoV(assignedWidth)); }
    // ```
    private fun layoutInfoVOfThisPass(assignedWidth: Float): LayoutInfo {
        val sizes = sizesVOfOnePass ?: SlintSizesOfOnePass().also { sizesVOfOnePass = it }
        val known = sizes.find(assignedWidth)
        if (known != null) return known
        val info = computeLayoutInfoV(assignedWidth)
        sizes.keep(assignedWidth, info)
        return info
    }

    // What: `private fun computeLayoutInfoV(assignedWidth)` calculates one vertical content budget.
    // Why: each pass over the sizes calls it once for each size offered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function computeLayoutInfoV(assignedWidth: number): LayoutInfo { ... }
    // ```
    private fun computeLayoutInfoV(assignedWidth: Float): LayoutInfo {
        if (SlintPropEvaluations.enabled) SlintPropEvaluations.recordLayoutVertical(this)
        var info = if (layoutInfoAppliesOwnConstraints) {
            withVerticalConstraints(baseInfoV(assignedWidth), includeFixedSize = false)
        } else {
            baseInfoV(assignedWidth)
        }
        for (supplier in layoutChildrenVSuppliers) {
            for (child in supplier()) {
                info = mergeLayoutInfo(info, child.layoutInfoV(assignedWidth))
            }
        }
        return info
    }

    // What: `override fun infoH(ownHeight)` merges the written horizontal constraints over this element's layout info.
    // Why: a parent layout solves widths by asking this pure function, never by measuring Compose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoH(ownHeight = NaN): LayoutInfo { return withHorizontalConstraints(layoutInfoH(ownHeight), true); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo =
        withHorizontalConstraints(layoutInfoH(ownHeight), includeFixedSize = true)

    // What: `override fun infoV(assignedWidth)` merges the written vertical constraints over this element's layout info.
    // Why: a parent layout solves heights after widths, through this pure function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // infoV(assignedWidth: number): LayoutInfo { return withVerticalConstraints(layoutInfoV(assignedWidth), true); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo =
        withVerticalConstraints(layoutInfoV(assignedWidth), includeFixedSize = true)

    // What: `fun intrinsicInfoH(ownHeight)` answers the element's horizontal budget without its own width binding.
    // Why: Slint's `preferred-width` is the content's preferred width, not the element's own written width, so a
    // width bound to a child's `preferred-width` must not read its own width back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // intrinsicInfoH(ownHeight = NaN): LayoutInfo { return layoutInfoH(ownHeight); }
    // ```
    fun intrinsicInfoH(ownHeight: Float = Float.NaN): LayoutInfo = layoutInfoH(ownHeight)

    // What: `fun intrinsicInfoV(assignedWidth)` answers the element's vertical budget without its own height binding.
    // Why: Slint's `preferred-height` is the content's preferred height, not the element's own written height, so a
    // row whose height follows its content does not read its own height back through the content's height binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // intrinsicInfoV(assignedWidth: number): LayoutInfo { return layoutInfoV(assignedWidth); }
    // ```
    fun intrinsicInfoV(assignedWidth: Float): LayoutInfo = layoutInfoV(assignedWidth)

    // What: `private fun withHorizontalConstraints(info, includeFixedSize)` applies the written horizontal constraints.
    // Why: layout cells also honour the element's own width, while `preferred-width` reads leave it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function withHorizontalConstraints(info: LayoutInfo, includeFixedSize: boolean): LayoutInfo { ... }
    // ```
    private fun withHorizontalConstraints(
        info: LayoutInfo,
        // Whether the element's own written width becomes its fixed horizontal bounds.
        includeFixedSize: Boolean,
    ): LayoutInfo {
        // Start from the untouched info of this element kind.
        var min = info.min
        var preferred = info.preferred
        var max = info.max
        var minPercent = info.minPercent
        var maxPercent = info.maxPercent
        var stretch = info.stretch
        // A written fixed width sets all three absolute bounds when the caller asks for placement size.
        if (includeFixedSize && !widthFillsParent) {
            val fixed = width.value
            if (fixed > 0f) {
                min = fixed
                preferred = fixed
                max = fixed
            }
        }
        // Each explicit constraint overrides its own field when the source wrote one.
        val explicitMin = minWidth.value
        if (!explicitMin.isNaN()) min = explicitMin
        val explicitMax = maxWidth.value
        if (!explicitMax.isNaN()) max = explicitMax
        val explicitPreferred = preferredWidth.value
        if (!explicitPreferred.isNaN()) preferred = explicitPreferred
        // A written stretch shares room in the parent cell; a preferred-size read leaves it out so a stretch
        // binding that asks this element's own preferred width does not read itself back.
        if (includeFixedSize) {
            val explicitStretch = horizontalStretch.value
            if (!explicitStretch.isNaN()) stretch = explicitStretch
        }
        // A percent width sets both percent bounds and leaves the absolute preferred size alone.
        // The percent boundary belongs to the cell read, not to the element's own layout info.
        if (includeFixedSize) {
            val percent = widthPercent.value
            if (!percent.isNaN()) {
                minPercent = percent
                maxPercent = percent
            }
        }
        return LayoutInfo(min, preferred, max, minPercent, maxPercent, stretch)
    }

    // What: `private fun withVerticalConstraints(info, includeFixedSize)` applies the written vertical constraints.
    // Why: layout cells also honour the element's own height, while `preferred-height` reads leave it out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function withVerticalConstraints(info: LayoutInfo, includeFixedSize: boolean): LayoutInfo { ... }
    // ```
    private fun withVerticalConstraints(
        info: LayoutInfo,
        // Whether the element's own written height becomes its fixed vertical bounds.
        includeFixedSize: Boolean,
    ): LayoutInfo {
        // Start from the untouched info of this element kind.
        var min = info.min
        var preferred = info.preferred
        var max = info.max
        var minPercent = info.minPercent
        var maxPercent = info.maxPercent
        var stretch = info.stretch
        // A written fixed height sets all three absolute bounds when the caller asks for placement size.
        if (includeFixedSize && !heightFillsParent) {
            val fixed = height.value
            if (fixed > 0f) {
                min = fixed
                preferred = fixed
                max = fixed
            }
        }
        // Each explicit constraint overrides its own field when the source wrote one.
        val explicitMin = minHeight.value
        if (!explicitMin.isNaN()) min = explicitMin
        val explicitMax = maxHeight.value
        if (!explicitMax.isNaN()) max = explicitMax
        val explicitPreferred = preferredHeight.value
        if (!explicitPreferred.isNaN()) preferred = explicitPreferred
        // A written stretch shares room in the parent cell; a preferred-size read leaves it out so a stretch
        // binding that asks this element's own preferred height does not read itself back.
        if (includeFixedSize) {
            val explicitStretch = verticalStretch.value
            if (!explicitStretch.isNaN()) stretch = explicitStretch
        }
        // A percent height sets both percent bounds and leaves the absolute preferred size alone.
        // The percent boundary belongs to the cell read, not to the element's own layout info.
        if (includeFixedSize) {
            val percent = heightPercent.value
            if (!percent.isNaN()) {
                minPercent = percent
                maxPercent = percent
            }
        }
        return LayoutInfo(min, preferred, max, minPercent, maxPercent, stretch)
    }
}

// What: `open class SlintRootState : RectangleState()` is the base of a component whose root is a Window,
// Rectangle or another plain item.
// Why: every drawn root carries a background, clip and window settings; components inherit from it.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintRootState extends RectangleState { clip = ...; title = ...; }
// ```
open class SlintRootState : RectangleState() {
    // The window's title.
    val title = Prop("")
    // The window's default text size.
    val defaultFontSize = Prop(14f)
    // The window's default font family name, empty when the window writes none.
    val defaultFontFamily = Prop("")
    // The window's default OpenType variation settings, empty when the window writes none.
    val defaultFontVariations = Prop<List<String>>(emptyList())
    // The window's icon picture. Android has no window icon, so this stays undrawn.
    val icon = Prop<Img>(Img.NONE)
}

// What: `open class RectangleState : ItemState()` is a rectangle with fill, border and corner radii.
// Why: rectangles draw fills and outlines and hold children.
//
// In TS you'd write (pseudocode):
// ```ts
// class RectangleState extends ItemState { background = new Prop(NO_BRUSH); borderRadius = ...; }
// ```
open class RectangleState : ItemState() {
    // Fill brush of the rectangle.
    val background = Prop<Brush>(SolidColor(Color.Transparent))
    // Border brush, SolidColor for every written colour.
    val borderColor = Prop<Brush>(SolidColor(Color.Transparent))
    // Border width in logical pixels.
    val borderWidth = Prop(0f)
    // Corner radius of all four corners.
    val borderRadius = Prop(0f)
    // Top-left corner radius.
    val borderTopLeftRadius = Prop(0f)
    // Top-right corner radius.
    val borderTopRightRadius = Prop(0f)
    // Bottom-left corner radius.
    val borderBottomLeftRadius = Prop(0f)
    // Bottom-right corner radius.
    val borderBottomRightRadius = Prop(0f)
    // Whether children are clipped to the rounded outline.
    val clip = Prop(false)
    // Blur radius of the drop shadow in logical pixels; zero draws no blur.
    val dropShadowBlur = Prop(0f)
    // Horizontal offset of the drop shadow in logical pixels.
    val dropShadowOffsetX = Prop(0f)
    // Vertical offset of the drop shadow in logical pixels.
    val dropShadowOffsetY = Prop(0f)
    // Colour and alpha of the drop shadow.
    val dropShadowColor = Prop(Color.Transparent)
}

// What: `data class PlainTextKey` names everything the size of a text without a line limit depends on. `data` makes two of
// them equal when every field is.
// Why: a pass over the sizes asks for it again and again, and only different inputs are worth laying the text out again.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlainTextKey = { metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, maxLines, fontFamily, overflow, lineHeightFactor, offeredBits };
// ```
private data class PlainTextKey(
    // The shared text measurer, density and base style.
    val metrics: SlintTextMetrics,
    // The characters drawn.
    val text: String,
    // The font size in sp at the default text scale.
    val fontSize: Float,
    // The font weight from 100 to 900.
    val fontWeight: Int,
    // Extra letter spacing in sp.
    val letterSpacing: Float,
    // Whether the text wraps at word boundaries.
    val wrap: Boolean,
    // Whether the text draws in the italic face.
    val fontItalic: Boolean,
    // Most lines to show; zero or less shows every line.
    val maxLines: Int,
    // The host-resolved family with its variation axes, or null for the base style's family.
    val fontFamily: FontFamily?,
    // How text too long for its box is cut.
    val overflow: TextOverflow,
    // Slint's line-height-factor.
    val lineHeightFactor: Float,
    // The width offered, as raw bits.
    val offeredBits: Int,
)

// What: `class MeasuredPlainText` holds one measured size beside everything it depends on.
// Why: the two belong together, and one field for both cannot get out of step.
//
// In TS you'd write (pseudocode):
// ```ts
// type MeasuredPlainText = { asked: PlainTextKey; info: LayoutInfo };
// ```
private class MeasuredPlainText(
    // What the size depends on.
    val asked: PlainTextKey,
    // The size.
    val info: LayoutInfo,
)

// What: `data class NaturalTextKey` names the inputs of one natural-width text layout.
// Why: a text state computes the same natural layout once for horizontal info and for a one-line drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// type NaturalTextKey = { metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, fontFamily, overflow, lineHeightFactor, textAlign };
// ```
private data class NaturalTextKey(
    // The shared text measurer, density and base style.
    val metrics: SlintTextMetrics,
    // The characters drawn.
    val text: String,
    // The font size in sp at the default text scale.
    val fontSize: Float,
    // The font weight from 100 to 900.
    val fontWeight: Int,
    // Extra letter spacing in sp.
    val letterSpacing: Float,
    // Whether the text wraps at word boundaries.
    val wrap: Boolean,
    // Whether the text draws in the italic face.
    val fontItalic: Boolean,
    // The host-resolved family with its variation axes, or null for the base style's family.
    val fontFamily: FontFamily?,
    // How text too long for its box is cut.
    val overflow: TextOverflow,
    // Slint's line-height-factor.
    val lineHeightFactor: Float,
    // Horizontal alignment inside a measured cell.
    val textAlign: TextAlign,
)

// What: `data class WrappedTextKey` names the inputs of one max-lines layout at a pixel width.
// Why: the height info and the drawing share one wrapped layout only when text, style and width agree.
//
// In TS you'd write (pseudocode):
// ```ts
// type WrappedTextKey = { metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, maxLines, fontFamily, lineHeightFactor, textAlign, widthPx, softWrap };
// ```
private data class WrappedTextKey(
    // The shared text measurer, density and base style.
    val metrics: SlintTextMetrics,
    // The characters drawn.
    val text: String,
    // The font size in sp at the default text scale.
    val fontSize: Float,
    // The font weight from 100 to 900.
    val fontWeight: Int,
    // Extra letter spacing in sp.
    val letterSpacing: Float,
    // Whether the text wraps at word boundaries.
    val wrap: Boolean,
    // Whether the text draws in the italic face.
    val fontItalic: Boolean,
    // Most lines the element may keep.
    val maxLines: Int,
    // The host-resolved family with its variation axes, or null for the base style's family.
    val fontFamily: FontFamily?,
    // Slint's line-height-factor.
    val lineHeightFactor: Float,
    // Horizontal alignment inside the measured cell.
    val textAlign: TextAlign,
    // The assigned cell width in pixels, or Constraints.Infinity when unbounded.
    val widthPx: Int,
    // Whether the text wraps at word boundaries for this layout.
    val softWrap: Boolean,
    // The pixel density the layout is converted with.
    val densityValue: Float,
    // The font scale the layout is converted with.
    val fontScale: Float,
)

// What: `class TextState : ItemState()` is a text element with its characters and font.
// Why: texts draw their characters and measure their preferred size from the text and font.
//
// In TS you'd write (pseudocode):
// ```ts
// class TextState extends ItemState { text = new Prop(''); fontSize = new Prop(14); ... }
// ```
open class TextState : ItemState() {
    // What: `var metrics: SlintTextMetrics?` is the measurer the drawn text uses, installed by the composable.
    // Why: text layout info must measure the same font and density Compose draws with.
    // It is observed: a layout keeps the sizes it worked out until something they read changes,
    // and a measurer that arrives late, or a new one after the text size changed, must make them be worked out again.
    var metrics: SlintTextMetrics? by mutableStateOf(null)

    // What: `override fun applyTextMetrics` installs the measurer on this text state.
    // Why: a text inside a conditional or repeated row measured before its composable still measures with real metrics.
    override fun applyTextMetrics(slintMetrics: SlintTextMetrics) {
        super.applyTextMetrics(slintMetrics)
        metrics = slintMetrics
    }
    // The characters drawn.
    val text = Prop("")
    // Text colour as a brush, or null for Material 3's default on-surface colour.
    val color = Prop<Brush?>(null)
    // Font size in logical pixels.
    val fontSize = Prop(14f)
    // Font weight (400 regular, 700 bold).
    val fontWeight = Prop(400)
    // Whether the text is italic.
    val fontItalic = Prop(false)
    // Extra spacing between letters in logical pixels.
    val letterSpacing = Prop(0f)
    // The written font family name, empty to use the enclosing window's default.
    val fontFamily = Prop("")
    // The written OpenType variation settings, empty to use the enclosing window's default.
    val fontVariations = Prop<List<String>>(emptyList())
    // The family the text composable installed, or null before it ran.
    private var installedFontFamily: FontFamily? by mutableStateOf(null)
    // What: `var resolvedFontFamily` reads the family this text is drawn with.
    // Why: a parent layout measures this text before its composable runs, and that measurement must use the
    // drawn font instead of the metrics base style's family. Once the composable has installed the family, no
    // measurement asks for it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get resolvedFontFamily(): FontFamily | null {
    //   return this.installedFontFamily ?? this.metrics?.resolve(this.fontFamily, this.fontVariations) ?? null;
    // }
    // ```
    var resolvedFontFamily: FontFamily?
        get() = installedFontFamily ?: metrics?.fontFamilyResolver(fontFamily.value, fontVariations.value)
        set(value) {
            installedFontFamily = value
        }
    // Horizontal alignment inside the text's box.
    val horizontalAlignment = Prop(HorizontalAlignment.Left)
    // Vertical alignment inside the text's box.
    val verticalAlignment = Prop(VerticalAlignment.Top)
    // Whether the text wraps at word boundaries.
    val wrap = Prop(TextWrap.NoWrap)
    // How text too long for its box is cut.
    val overflow = Prop(TextOverflow.Clip)
    // Line height multiplier.
    val lineHeightFactor = Prop(1f)
    // Most lines to show; zero or less shows every line.
    val maxLines = Prop(0)

    // Width of a text without a line limit, as it was measured last.
    private var plainWidth: MeasuredPlainText? = null

    // Height of such a text, as it was measured last.
    private var plainHeight: MeasuredPlainText? = null

    // The height measured before that: a text is asked once without a width and once with its real one.
    private var plainHeightBefore: MeasuredPlainText? = null

    // What: `private fun plainTextKey(installed, offered)` reads everything the size of a text without a line limit
    // depends on. `toRawBits()` turns the offer into a whole number, because `NaN` is not equal to itself.
    // Why: laying a text out is the dearest step of working out a size, and every pass over the sizes asks for it. Equal
    // inputs give an equal size, and reading them here also tells Compose what the asking layout depends on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #plainTextKey(installed: SlintTextMetrics, offered: number): PlainTextKey { ... }
    // ```
    private fun plainTextKey(
        installed: SlintTextMetrics,
        offered: Float,
    ): PlainTextKey = PlainTextKey(
        metrics = installed,
        text = text.value,
        fontSize = fontSize.value,
        fontWeight = fontWeight.value,
        letterSpacing = letterSpacing.value,
        wrap = wrap.value != TextWrap.NoWrap,
        fontItalic = fontItalic.value,
        maxLines = maxLines.value,
        fontFamily = resolvedFontFamily,
        overflow = overflow.value,
        lineHeightFactor = lineHeightFactor.value,
        offeredBits = offered.toRawBits(),
    )

    // What: `private var naturalTextKey` names the inputs of the cached natural layout.
    // Why: a horizontal budget is asked more than once with different heights, and the natural layout is the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let naturalTextKey: NaturalTextKey | null = null;
    // ```
    private var naturalTextKey: NaturalTextKey? = null

    // What: `private var naturalText` caches the natural-width layout that serves width, height and drawing.
    // Why: laying a text out twice at its natural width builds a second layout the row never needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let naturalText: SlintNaturalText | null = null;
    // ```
    private var naturalText: SlintNaturalText? = null

    // What: `private var wrappedTextKey` names the inputs of the cached max-lines layout.
    // Why: a text's height info and its drawing ask for the same layout at the assigned width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wrappedTextKey: WrappedTextKey | null = null;
    // ```
    private var wrappedTextKey: WrappedTextKey? = null

    // What: `private var wrappedText` caches the max-lines layout and its kept height.
    // Why: the height asked by the layout and the drawing share this one layout result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wrappedText: SlintWrappedText | null = null;
    // ```
    private var wrappedText: SlintWrappedText? = null

    // What: `private val drawsMaxLinesElided` says this text uses Slint's wrap-then-elide rule.
    // Why: only such a text needs the shared full layout and the cut plan, while plain texts keep their path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drawsMaxLinesElided = () => maxLines.value > 0 && overflow.value === TextOverflow.Elide;
    // ```
    private val drawsMaxLinesElided: Boolean
        get() = maxLines.value > 0 && overflow.value == TextOverflow.Elide

    // What: `private fun maxLinesNatural(installed)` returns one cached natural layout for a max-lines text.
    // Why: a row asks a text's horizontal info more than once, and all asks share one layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function maxLinesNatural(installed: SlintTextMetrics): SlintNaturalText { ... }
    // ```
    private fun maxLinesNatural(installed: SlintTextMetrics): SlintNaturalText {
        // The horizontal alignment the max-lines drawing uses.
        val alignment = slintTextAlign(horizontalAlignment.value)
        // The family the text draws with, resolved once for the key and measurement.
        val family = resolvedFontFamily
        // The inputs that determine the natural layout.
        val key = NaturalTextKey(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
            fontItalic = fontItalic.value,
            fontFamily = family,
            overflow = overflow.value,
            lineHeightFactor = lineHeightFactor.value,
            textAlign = alignment,
        )
        // Return the kept layout while its inputs stay equal.
        val kept = naturalText
        if (kept != null && key == naturalTextKey) {
            return kept
        }
        // Measure the natural layout once for these inputs.
        val measured = measureNaturalText(
            metrics = installed,
            text = text.value,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
            fontItalic = fontItalic.value,
            fontFamily = family,
            overflow = overflow.value,
            lineHeightFactor = lineHeightFactor.value,
            textAlign = alignment,
        )
        naturalTextKey = key
        naturalText = measured
        return measured
    }

    // What: `internal fun maxLinesTextLayout(installed, widthPx, softWrap, origin)` returns the shared max-lines layout.
    // Why: the layout's height info and the drawn cut plan come from one layout at the assigned width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function maxLinesTextLayout(installed, widthPx, softWrap, origin): SlintWrappedText { ... }
    // ```
    internal fun maxLinesTextLayout(
        installed: SlintTextMetrics,
        text: String,
        widthPx: Int,
        softWrap: Boolean,
        origin: String,
        density: Density = installed.density,
    ): SlintWrappedText {
        // The horizontal alignment the max-lines drawing uses.
        val alignment = slintTextAlign(horizontalAlignment.value)
        // The family the text draws with, resolved once for the key and measurement.
        val family = resolvedFontFamily
        // The characters of this text.
        val characters = text
        // The inputs that determine the wrapped layout for the drawing.
        val key = WrappedTextKey(
            metrics = installed,
            text = characters,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
            fontItalic = fontItalic.value,
            maxLines = maxLines.value,
            fontFamily = family,
            lineHeightFactor = lineHeightFactor.value,
            textAlign = alignment,
            widthPx = widthPx,
            softWrap = softWrap,
            densityValue = density.density,
            fontScale = density.fontScale,
        )
        // Return the kept layout while its inputs stay equal.
        val kept = wrappedText
        if (kept != null && key == wrappedTextKey) {
            return kept
        }
        // The inputs that would have named the natural layout for this text.
        val naturalKey = NaturalTextKey(
            metrics = installed,
            text = characters,
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            wrap = wrap.value != TextWrap.NoWrap,
            fontItalic = fontItalic.value,
            fontFamily = family,
            overflow = overflow.value,
            lineHeightFactor = lineHeightFactor.value,
            textAlign = alignment,
        )
        // The natural layout already measured for the horizontal info, when one exists.
        val natural = naturalText
        // What: `canReuseNatural` says a one-line text that fits can draw and report height from its natural layout.
        // Why: a short text needs no second layout at the cell width, while a wrapped or aligned text still does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const canReuseNatural = characters !== '' && !characters.includes('\n') && startAligned && maxLines.value > 0;
        // ```
        val startAligned = horizontalAlignment.value == HorizontalAlignment.Left ||
            horizontalAlignment.value == HorizontalAlignment.Start
        val canReuseNatural = characters.isNotEmpty() &&
            !characters.contains('\n') &&
            !characters.contains('\r') &&
            startAligned &&
            maxLines.value > 0
        if (
            canReuseNatural &&
            natural != null &&
            naturalKey == naturalTextKey &&
            density.density == installed.density.density &&
            density.fontScale == installed.density.fontScale &&
            natural.layout.lineCount == 1 &&
            (widthPx == Constraints.Infinity || natural.layout.size.width <= widthPx)
        ) {
            // The number of lines this element keeps from the one-line natural layout.
            val keptLineCount = minOf(maxLines.value, natural.layout.lineCount)
            // The height budget of the natural layout capped at the kept lines.
            val info = maxLinesHeightInfo(
                metrics = installed,
                layout = natural.layout,
                keptLineCount = keptLineCount,
                fontSize = fontSize.value,
                fontWeight = fontWeight.value,
                fontItalic = fontItalic.value,
                fontFamily = family,
                lineHeightFactor = lineHeightFactor.value,
            )
            // The shared result carrying the natural layout and its vertical budget.
            val reused = SlintWrappedText(layout = natural.layout, info = info)
            wrappedTextKey = key
            wrappedText = reused
            return reused
        }
        // The style the measurer lays the whole text out with, including alignment.
        val style = installed.textStyle(
            fontSize = fontSize.value,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            fontItalic = fontItalic.value,
            fontFamily = family,
            lineHeightFactor = lineHeightFactor.value,
        ).copy(textAlign = alignment)
        // Measure every line at the assigned width so the drawing can plan its cut.
        val measured = measureMaxLinesText(
            metrics = installed,
            text = characters,
            fontSize = fontSize.value,
            widthPx = widthPx,
            fontWeight = fontWeight.value,
            letterSpacing = letterSpacing.value,
            softWrap = softWrap,
            fontItalic = fontItalic.value,
            maxLines = maxLines.value,
            fontFamily = family,
            lineHeightFactor = lineHeightFactor.value,
            style = style,
            origin = origin,
            density = density,
        )
        wrappedTextKey = key
        wrappedText = measured
        return measured
    }

    // What: `override fun baseInfoH(ownHeight)` measures the text's horizontal preferred width with Compose's measurer.
    // Why: a parent layout solves the label's width without asking Compose to measure the Text, and an elided text's
    // minimum width is its dots so the cell may shrink to the room its parent leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoH(ownHeight = NaN): LayoutInfo { return textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, overflow); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo {
        // Fall back to an approximate width when no composable has installed metrics yet.
        val installed = metrics ?: return LayoutInfo(
            min = text.value.length * fontSize.value * 0.6f,
            preferred = text.value.length * fontSize.value * 0.6f,
        )
        // A max-lines text keeps one natural layout across its repeated horizontal asks.
        if (drawsMaxLinesElided) {
            return maxLinesNatural(installed).info
        }
        // A width does not depend on the offer, so every width is kept under "nothing offered".
        val asked = plainTextKey(installed, Float.NaN)
        plainWidth?.let { kept -> if (kept.asked == asked) return kept.info }
        val info = textInfoH(
            metrics = installed,
            text = asked.text,
            fontSize = asked.fontSize,
            fontWeight = asked.fontWeight,
            letterSpacing = asked.letterSpacing,
            wrap = asked.wrap,
            fontItalic = asked.fontItalic,
            fontFamily = asked.fontFamily,
            overflow = asked.overflow,
        )
        plainWidth = MeasuredPlainText(asked, info)
        return info
    }

    // What: `override fun baseInfoV(assignedWidth)` measures the text's height at the width its parent assigned.
    // Why: wrapped text's height changes with width, so a layout asks before measuring the cell once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoV(assignedWidth: number): LayoutInfo { return textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap); }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo {
        // Fall back to one line when no composable has installed metrics yet.
        val installed = metrics ?: return LayoutInfo(
            min = fontSize.value * lineHeightFactor.value,
            preferred = fontSize.value * lineHeightFactor.value,
        )
        // A max-lines text shares one layout between this height answer and its drawing.
        if (drawsMaxLinesElided) {
            // The assigned cell width in whole pixels, or infinity when unbounded.
            val widthPx = if (assignedWidth.isFinite() && assignedWidth >= 0f) {
                (assignedWidth * installed.density.density).roundToInt()
            } else {
                Constraints.Infinity
            }
            return maxLinesTextLayout(
                installed = installed,
                text = text.value,
                widthPx = widthPx,
                softWrap = wrap.value != TextWrap.NoWrap,
                origin = "height",
            ).info
        }
        val asked = plainTextKey(installed, assignedWidth)
        plainHeight?.let { kept -> if (kept.asked == asked) return kept.info }
        plainHeightBefore?.let { kept -> if (kept.asked == asked) return kept.info }
        val info = textInfoV(
            metrics = installed,
            text = asked.text,
            fontSize = asked.fontSize,
            assignedWidth = assignedWidth,
            fontWeight = asked.fontWeight,
            letterSpacing = asked.letterSpacing,
            wrap = asked.wrap,
            fontItalic = asked.fontItalic,
            maxLines = asked.maxLines,
            fontFamily = asked.fontFamily,
            lineHeightFactor = asked.lineHeightFactor,
        )
        plainHeightBefore = plainHeight
        plainHeight = MeasuredPlainText(asked, info)
        return info
    }
}

// What: `class ImageState : ItemState()` is a picture element.
// Why: pictures draw their image with a fit mode.
//
// In TS you'd write (pseudocode):
// ```ts
// class ImageState extends ItemState { source = new Prop(Img.NONE); imageFit = new Prop(ImageFit.Contain); }
// ```
open class ImageState : ItemState() {
    // The picture to draw.
    val source = Prop<Img>(Img.NONE)
    // How the picture fills its box.
    val imageFit = Prop(ImageFit.Contain)

    // What: `override fun baseInfoH(ownHeight)` answers the picture's horizontal budget from its source size.
    // Why: Slint's `Image` prefers its source width, keeps least size zero and has zero stretch before drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoH(ownHeight = NaN): LayoutInfo { return new LayoutInfo({ min: 0, preferred: source.naturalWidth, stretch: 0 }); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo {
        // The current picture and its source dimensions.
        val image = source.value
        // A missing or zero-area source asks for no preferred width.
        val preferred = if (image.naturalWidth <= 0f || image.naturalHeight <= 0f) 0f else image.naturalWidth
        return LayoutInfo(
            min = 0f,
            preferred = preferred,
            max = Float.POSITIVE_INFINITY,
            minPercent = 0f,
            maxPercent = 100f,
            stretch = 0f,
        )
    }

    // What: `override fun baseInfoV(assignedWidth)` answers the picture's vertical budget at a width.
    // Why: Slint's `Image` keeps its source aspect ratio, scaling the source height by the width its layout assigns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoV(assignedWidth): LayoutInfo {
    //   const w = assignedWidth >= 0 ? assignedWidth : width.value;
    //   return new LayoutInfo({ min: 0, preferred: source.naturalHeight * w / source.naturalWidth, stretch: 0 });
    // }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo {
        // The current picture and its source dimensions.
        val image = source.value
        // A missing or zero-area source asks for no preferred height.
        val preferred = if (image.naturalWidth <= 0f || image.naturalHeight <= 0f) {
            0f
        } else {
            // A layout's width wins when known; otherwise the picture's own written width is the basis.
            val basisWidth = if (assignedWidth >= 0f) assignedWidth else width.value
            image.naturalHeight * basisWidth / image.naturalWidth
        }
        return LayoutInfo(
            min = 0f,
            preferred = preferred,
            max = Float.POSITIVE_INFINITY,
            minPercent = 0f,
            maxPercent = 100f,
            stretch = 0f,
        )
    }
}

// What: `class EmptyState : ItemState()` is an empty element with no drawing of its own.
// Why: plain placeholders keep their children in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// class EmptyState extends ItemState {}
// ```
open class EmptyState : ItemState()
